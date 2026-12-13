// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR Commercial

//! The terminal player — the M0 rendering lane: observed keydowns
//! printed to the terminal as they arrive from the kernel ring
//! buffer.
//!
//! The loop (the zylaxion bridge shape, minus the audio machinery):
//! block in a FOREVER poll(2) over [the ring fd, the signal wake
//! pipe] — no timer, no busy-wait, zero idle CPU. The ring wakes on
//! a keydown record; the wake pipe wakes on SIGINT/SIGTERM/SIGUSR1
//! (the self-pipe lane: a signal handler may only write a byte, and
//! the poll wakes).
//!
//! SIGUSR1 is `off`'s bell: after it, the gate reads 0 and the player
//! exits through its own cleanup lane (the caller — `on` — owns the
//! cleanup writes). SIGINT/SIGTERM take the same exit: the loop
//! returns, `on` closes the gate and clears the pid slot.

use std::io::Write as _;
use std::os::fd::{AsFd as _, BorrowedFd};

use aya::maps::{Array, MapData, RingBuf};
use nix::poll::{PollFd, PollFlags, PollTimeout, poll};

use crate::ebpf::loader::{KeyRingEvent, control};
use crate::keys;

/// True when `pid` names a live process (kill(pid, 0) — the
/// permission-neutral liveness probe; EPERM means alive too).
/// Pid 0 is never a player: kill(0, ...) addresses the PROCESS GROUP
/// in POSIX, not a process — the explicit refusal keeps the probe a
/// pid question, not a process-group one.
pub fn pid_is_alive(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    let Some(pid) = i32::try_from(pid).ok().map(nix::unistd::Pid::from_raw) else {
        return false;
    };
    match nix::sys::signal::kill(pid, None) {
        Ok(()) => true,
        Err(nix::errno::Errno::EPERM) => true,
        Err(_) => false,
    }
}

/// Why the player loop returned — the honest exit reason `on` prints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExitReason {
    /// A termination signal arrived (SIGINT or SIGTERM).
    Terminated,
    /// The gate read 0 — `off` from another terminal.
    GateClosed,
    /// The pid slot names another process — this player was replaced.
    Replaced,
}

impl core::fmt::Display for ExitReason {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            ExitReason::Terminated => write!(f, "terminated"),
            ExitReason::GateClosed => write!(f, "gate closed by `off`"),
            ExitReason::Replaced => write!(f, "replaced by another player"),
        }
    }
}

/// The exit verdict read off the control map after a signal wake:
/// `Some(reason)` when the loop must return, `None` when the wake was
/// spurious (the gate still holds and the slot still names us).
///
/// Pure over the two slots so the test tree pins the decision.
pub fn exit_verdict(gate: u32, pid_slot: u32, my_pid: u32) -> Option<ExitReason> {
    if gate != 1 {
        return Some(ExitReason::GateClosed);
    }
    if pid_slot != my_pid {
        return Some(ExitReason::Replaced);
    }
    None
}

/// The signal wake lane: a pipe the handler writes one byte into.
/// Built before the handlers install; the fds leak into the process
/// (a one-shot player — the process exits after the loop).
struct WakePipe {
    read_fd: i32,
    write_fd: i32,
}

impl WakePipe {
    fn new() -> Option<Self> {
        let Ok((read_fd, write_fd)) =
            nix::unistd::pipe2(nix::fcntl::OFlag::O_CLOEXEC | nix::fcntl::OFlag::O_NONBLOCK)
        else {
            return None;
        };
        Some(Self {
            read_fd: read_fd.as_raw_fd(),
            write_fd: write_fd.as_raw_fd(),
        })
    }
}

use std::os::fd::AsRawFd as _;

// The write half, published for the signal handlers. A one-shot
// player: the static lives exactly as long as the process lane that
// uses it, and the handler only ever calls write(2) — the one
// async-signal-safe thing it needs.
static WAKE_WRITE_FD: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(-1);

extern "C" fn signal_handler(_sig: libc::c_int) {
    // SAFETY: write(2) is async-signal-safe; the fd is a live pipe
    // write end published below, and a full pipe (impossible — one
    // byte per signal with a 64 KiB pipe) would simply drop the byte
    // while the poll still wakes on the earlier one.
    unsafe {
        let fd = WAKE_WRITE_FD.load(std::sync::atomic::Ordering::Relaxed);
        if fd >= 0 {
            let byte = 1u8;
            let _ = libc::write(fd, &byte as *const u8 as *const libc::c_void, 1);
        }
    }
}

/// Install the wake handlers: SIGINT, SIGTERM (termination) and
/// SIGUSR1 (off's bell) all write the wake byte.
fn install_handlers(pipe: &WakePipe) {
    WAKE_WRITE_FD.store(pipe.write_fd, std::sync::atomic::Ordering::Relaxed);
    let action = nix::sys::signal::SigAction::new(
        nix::sys::signal::SigHandler::Handler(signal_handler),
        nix::sys::signal::SaFlags::SA_RESTART,
        nix::sys::signal::SigSet::empty(),
    );
    for sig in [libc::SIGINT, libc::SIGTERM, libc::SIGUSR1] {
        let sig = nix::sys::signal::Signal::try_from(sig).expect("a known signal number");
        unsafe {
            // SAFETY: the handler is an extern "C" fn writing one byte
            // to a pipe — the async-signal-safe shape; SigSet::empty
            // masks nothing during handling.
            nix::sys::signal::sigaction(sig, &action).expect("installing the wake handler");
        }
    }
}

/// Run the player loop until a signal or `off` ends it. Returns the
/// exit reason the caller prints.
///
/// The loop's one IO subtlety: the gate re-check happens ONLY on a
/// signal wake. A `off` whose SIGUSR1 is lost leaves this player
/// alive-but-silent (the gate is closed; nothing arrives) until the
/// next signal — the honest M0 posture, documented here so the
/// hardening pass can name it when it tightens the lane.
pub fn run(
    control: &mut Array<MapData, u32>,
    events: &mut RingBuf<MapData>,
    my_pid: u32,
) -> ExitReason {
    let Some(pipe) = WakePipe::new() else {
        // A pipe(2) refusal is an exotic sandbox. The player still
        // runs — the poll gains a 100 ms cap and a verdict check on
        // every wake as the shutdown lane.
        eprintln!(
            "zenictra: the signal wake pipe is unavailable — Ctrl+C stops the \
                   player within 100 ms"
        );
        return poll_loop(control, events, my_pid, None);
    };
    install_handlers(&pipe);
    let reason = poll_loop(control, events, my_pid, Some(pipe.read_fd));
    // The handlers go back to default before the exit path runs, so
    // the cleanup writes below can be interrupted the normal way.
    WAKE_WRITE_FD.store(-1, std::sync::atomic::Ordering::Relaxed);
    reason
}

/// Read the control plane and hand back the exit verdict, if any.
/// An unreadable control plane (the tap was detached mid-flight)
/// exits — the safe direction.
fn read_verdict(control: &mut Array<MapData, u32>, my_pid: u32) -> Option<ExitReason> {
    match (
        control.get(&control::ENABLED, 0),
        control.get(&control::PLAYER_PID, 0),
    ) {
        (Ok(gate), Ok(pid_slot)) => exit_verdict(gate, pid_slot, my_pid),
        _ => Some(ExitReason::GateClosed),
    }
}

/// The core poll loop. `wake_fd` is Some(pipe read end) in the
/// forever-block shape, None in the capped shape.
fn poll_loop(
    control: &mut Array<MapData, u32>,
    events: &mut RingBuf<MapData>,
    my_pid: u32,
    wake_fd: Option<i32>,
) -> ExitReason {
    loop {
        // Drain everything available first. A short record is
        // skipped, never failed — the tap stays truthful.
        while let Some(item) = events.next() {
            if item.len() < std::mem::size_of::<KeyRingEvent>() {
                continue;
            }
            // aya hands out 8-byte-aligned ring records (the ringbuf
            // consumer pages are aligned); the cast below relies on
            // it. The length check above guards the size half of the
            // contract — this asserts the alignment half in debug
            // builds and compiles out on the release hot path.
            debug_assert!(
                (item.as_ptr() as usize).is_multiple_of(std::mem::align_of::<KeyRingEvent>())
            );
            // SAFETY: the record is read through a reference built
            // from the ringbuf item's own bytes: the length was
            // bounds-checked above, the alignment is the ringbuf
            // contract the debug_assert names, and the item outlives
            // the read.
            let raw = unsafe { &*(item.as_ptr() as *const KeyRingEvent) };
            print_event(raw.keycode, raw.value);
        }

        // Block until the ring rings or a signal wakes. With the wake
        // pipe this is a FOREVER BLOCK (no timer; the process's
        // teardown writes one byte and the poll wakes). Without the
        // pipe (pipe(2) refused — an exotic sandbox) the 100 ms cap
        // stays as the shutdown lane.
        let mut fds: Vec<PollFd> = Vec::with_capacity(2);
        fds.push(PollFd::new(events.as_fd(), PollFlags::POLLIN));
        if let Some(fd) = wake_fd {
            let borrowed: BorrowedFd<'_> = unsafe { BorrowedFd::borrow_raw(fd) };
            fds.push(PollFd::new(borrowed, PollFlags::POLLIN));
        }
        let timeout = if wake_fd.is_some() {
            PollTimeout::NONE
        } else {
            PollTimeout::from(100u16)
        };
        match poll(&mut fds, timeout) {
            Ok(_) => {
                // The capped shape (no wake pipe): a timer or an event
                // woke the poll — re-check the verdict on EVERY wake
                // (the timer is the shutdown lane), then loop; the
                // loop top drains whatever events arrived.
                if wake_fd.is_none() {
                    if let Some(reason) = read_verdict(control, my_pid) {
                        return reason;
                    }
                    continue;
                }
                if fds.len() > 1
                    && fds[1]
                        .revents()
                        .is_some_and(|f| f.intersects(PollFlags::POLLIN))
                {
                    // Drain the wake byte, then read the control map —
                    // the map is the authority, the signal is only the
                    // bell.
                    let mut byte = [0u8; 8];
                    // SAFETY: a plain read(2) on the pipe read end
                    // (wake_fd is this poll slot's fd, still live).
                    unsafe {
                        let _ = libc::read(
                            wake_fd.expect("the wake fd accompanies the wake slot"),
                            byte.as_mut_ptr() as *mut libc::c_void,
                            byte.len(),
                        );
                    }
                    if let Some(reason) = read_verdict(control, my_pid) {
                        return reason;
                    }
                }
                // Otherwise the events slot answered — the loop top
                // drains it.
            }
            Err(nix::errno::Errno::EINTR) => {
                // With the wake pipe, SA_RESTART re-runs the poll and
                // the byte the handler wrote answers it — loop. Without
                // the pipe there is no byte, and a signal that
                // interrupted the poll IS the exit lane.
                if wake_fd.is_none() {
                    return ExitReason::Terminated;
                }
            }
            Err(e) => {
                eprintln!("zenictra: ring buffer poll error: {e} — retrying");
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
        }
    }
}

/// Print one observed event: the letter inline (typing-like), F8 as
/// its marker. Keydowns only — the kernel already filtered the rest.
fn print_event(keycode: u32, value: u32) {
    if value != 1 {
        return;
    }
    if let Some(letter) = keys::letter_for_keycode(keycode) {
        print!("{letter}");
    } else if keys::is_f8(keycode) {
        print!("[F8]");
    } else {
        // An observed-domain keycode with no letter and not F8 is a
        // filter/test drift — print the honest marker, never a lie.
        print!("[{keycode}]");
    }
    let _ = std::io::stdout().flush();
}

#[cfg(test)]
#[path = "../../test/commands/player_tests.rs"]
mod tests;
