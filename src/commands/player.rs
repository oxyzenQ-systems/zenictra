// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The player — the M2 orchestration core: observed key events flow
//! from the kernel ring buffer into the scene (press feedback) and
//! into the virtual touchscreen (the touch lane, oQs-ZADC — every
//! bubble presses its OWN slot at the bubble's CENTER: tap mode is
//! one touch down and up on a paced schedule, hold mode is down on
//! keydown and up on keyup, and N bubbles are N simultaneous,
//! independent touches); the overlay's own lanes toggle the edit
//! mode (the console bubble's settings window, the ring gesture — in: a
//! press selects
//! a bubble, a press on the selected
//! bubble attaches it to the pointer under the implicit grab, the
//! release after a move drops it, a letter press rebinds the
//! selection; out: the settle lane persists every carry and rebind). While the edit mode is up the touch lane
//! is silent — every active touch lifts (the books drop atomically),
//! the carry lane owns the pointer; a letter press there
//! rebinds instead of injecting (a press would otherwise teleport
//! the absolute pointer onto the bubble and the two pointers would
//! fight). The virtual pointer still carries the ring pass-through
//! replays and the arrow-key lane in play mode (the oQs-ZADC split:
//! two virtual devices, one grant — see [`crate::mtouch`]).
//!
//! The loop (the zylaxion bridge shape, plus the compositor socket):
//! block in a FOREVER poll(2) over [the ring fd, the signal wake
//! pipe, the compositor's socket] — the zero-CPU shape while idle
//! CPU. The ring wakes on a key record; the wake pipe wakes
//! on SIGINT/SIGTERM/SIGUSR1 (the self-pipe lane: a signal
//! handler may only write a byte, and the poll wakes); the
//! compositor socket wakes on configure/closed/pointer events.
//!
//! SIGUSR1 is `off`'s bell: after it, the gate reads 0 and the player
//! exits through its own cleanup lane (the caller — `on` — owns the
//! cleanup writes). SIGINT/SIGTERM take the same exit. The former
//! SIGUSR2 bell (`zenictra edit`'s terminal toggle,
//! night-masterclass-5) is RETIRED with the verb itself
//! (night-masterzen-1): the edit mode's only entries are the
//! overlay's own lanes — the console bubble's settings window and the
//! ring gesture — so no signal lane and no terminal verb remains to
//! reach it. A broken
//! display-server connection (compositor closed the surface, socket
//! died, protocol error) exits through [`ExitReason::DisplayGone`]
//! — the task's "shutdown on display server disconnect" lane.
//!
//! The one-button law, RETIRED FOR PLAY MODE (oQs-ZADC,
//! night-cyberblade-2): the play mode's bubbles ride the virtual
//! touchscreen, where every bubble owns a touch slot — two held
//! bubbles are two touches on one screen, exactly the phone shape,
//! with no shared button and no drag walk (the old law's ghosts
//! stay documented for the POINTER lane, where they still hold:
//! the pass-through replay is one gesture by nature, and the edit
//! mode is a single carried bubble). The old law, for the record:
//! the virtual pointer carries ONE button, so overlapping hold
//! gestures shared it — the button lifted when the LAST held key
//! lifted, and ANY bubble keydown while the button was already
//! down was a PURE AIM (the drag walk, night-masterclass-5, widened
//! in night-masterzen-3 to the tap bubbles: the raw shape stayed a
//! human drag — one down, motions, one up — because a second BTN
//! down while the drag held the button was the double-down an
//! engine choked on; the owner's knight stuck on its second move
//! until a real click reset the game). The aim-jump accident the
//! old lane could not escape: a second bubble's press had to WALK
//! the one pointer to the new bubble first, and a game read that
//! walk as a swipe — the owner's Free Fire aim snapped toward the
//! last bubble. The touch lane retires it by construction: a touch
//! needs no motion frame at all.

use std::collections::{BTreeMap, BTreeSet};
use std::os::fd::AsRawFd as _;
use std::sync::atomic::{AtomicBool, Ordering};

use aya::maps::{Array, MapData, RingBuf};

use crate::config::Config;
use crate::inject::Injector;
use crate::mtouch::MultiTouch;
use crate::overlay::scene::Scene;
/// The terminal's ONE writer (night-cybercryo-1, the compact-output
/// law — the owner's report: the verbose lines zig-zagged, glued onto
/// typed letters and started mid-column in a small or a large
/// terminal). Every line the player writes to the terminal goes
/// through `say!` (a notice, stdout), `fail!` (an error, stderr) or
/// `mark!` (a battery marker, stdout, verbatim). Each one closes the
/// open letter line FIRST — the newline lands before the line, so a
/// notice never glues onto the letters (`whoazenictra: …`) and
/// always starts at column 0. The flag is a process-wide static: the
/// error paths that have no `Session` in hand ride the same door,
/// and a stderr line lands the same way as a stdout one.
///
/// night-cybergym-17 opened this law; its flag lived on the session,
/// so a save banner written from a path that never called the close
/// (the drop lanes, the remove lane) still glued. The close now
/// belongs to the writer itself — there is no path that can forget it.
static LETTER_LINE_OPEN: AtomicBool = AtomicBool::new(false);

/// Close the open letter line: the newline first, the flag dropped —
/// the next letter run opens its own fresh line.
pub(crate) fn close_letter_line() {
    if LETTER_LINE_OPEN.swap(false, Ordering::SeqCst) {
        crate::output::print_stdout_raw("\n");
    }
}

// Every stdout emitter below rides the broken-pipe-safe writer
// (night-oQs-1): these run while the gate is OPEN, and a raw
// println! on a dead reader (`zenictra on | head`) panicked, unwound
// through the loop, and skipped the caller's cleanup — the gate
// left open, the pid slot stale, the config left 0444. The bytes
// are unchanged; only the panic is gone.

/// A notice on stdout — `zenictra: ` at column 0, one line.
macro_rules! say {
    ($($arg:tt)*) => {{
        crate::commands::player::close_letter_line();
        crate::output::print_stdout_line(&format!("zenictra: {}", format!($($arg)*)));
    }};
}

/// An error on stderr — `zenictra: ` at column 0, one line.
macro_rules! fail {
    ($($arg:tt)*) => {{
        crate::commands::player::close_letter_line();
        eprintln!("zenictra: {}", format!($($arg)*));
    }};
}

/// A battery marker on stdout, verbatim (the `[set]` / `[play]`
/// toggles, the drift code, the landing banner — the proof batteries
/// and the supermassive witnesses wait on these bytes).
macro_rules! mark {
    ($($arg:tt)*) => {{
        crate::commands::player::close_letter_line();
        crate::output::print_stdout_line(&format!($($arg)*));
    }};
}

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
    /// The display-server connection broke or the compositor closed
    /// the layer surface.
    DisplayGone,
}

impl core::fmt::Display for ExitReason {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            ExitReason::Terminated => write!(f, "terminated"),
            ExitReason::GateClosed => write!(f, "gate closed by `off`"),
            ExitReason::Replaced => write!(f, "replaced by another player"),
            ExitReason::DisplayGone => write!(f, "the display server went away"),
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

/// The wake bytes' verdict: a termination signal — SIGINT, the
/// terminal's own Ctrl+C, or SIGTERM — exits OUTRIGHT, never mind
/// the control map; every other wake byte is off's bell (SIGUSR1),
/// and there the map is the authority (a bare bell with the gate
/// open is a spurious wake). Pure so the suite pins the law.
///
/// The byte used to be anonymous: every wake drained one byte and
/// read the map alone, and for SIGINT the map still held gate=1 with
/// our own pid — the verdict answered None and the loop ran on. The
/// owner had to open a second terminal for `off`, whose SIGUSR1
/// worked only because `off` flips the gate BEFORE it rings the
/// bell. The signal's number is the byte now (night-masterclass-4).
pub fn wake_is_termination(wake_bytes: &[u8]) -> bool {
    wake_bytes.contains(&(libc::SIGINT as u8)) || wake_bytes.contains(&(libc::SIGTERM as u8))
}

/// The signal wake lane: a pipe the handler writes one byte into.
/// Built before the handlers install. The pipe OWNS its descriptors:
/// storing the raw numbers (letting the OwnedFds close at new()'s
/// return) dangles them — a recycled fd number (the bubble's memfd,
/// say) then answers poll(2) as always-ready and the handler's byte
/// lands in a stranger — the spin the first live CI runs caught
/// (state R, stime-dominated, the wake never processed).
struct WakePipe {
    read_fd: std::os::fd::OwnedFd,
    write_fd: std::os::fd::OwnedFd,
}

impl WakePipe {
    fn new() -> Option<Self> {
        let (read_fd, write_fd) =
            nix::unistd::pipe2(nix::fcntl::OFlag::O_CLOEXEC | nix::fcntl::OFlag::O_NONBLOCK)
                .ok()?;
        Some(Self { read_fd, write_fd })
    }
}

// The write half, published for the signal handlers. A one-shot
// player: the static lives exactly as long as the process lane that
// uses it, and the handler only ever calls write(2) — the one
// async-signal-safe thing it needs.
static WAKE_WRITE_FD: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(-1);

extern "C" fn signal_handler(sig: libc::c_int) {
    // SAFETY: write(2) is async-signal-safe; the fd is a live pipe
    // write end published below, and a full pipe (impossible — one
    // byte per signal with a 64 KiB pipe) would simply drop the byte
    // while the poll still wakes on the earlier one. The byte IS the
    // signal's number: the loop reads it to tell the terminal's own
    // stop (SIGINT/SIGTERM — exit outright) from off's bell
    // (SIGUSR1 — the control map stays the authority there).
    unsafe {
        let fd = WAKE_WRITE_FD.load(std::sync::atomic::Ordering::Relaxed);
        if fd >= 0 {
            let byte = sig as u8;
            let _ = libc::write(fd, &byte as *const u8 as *const libc::c_void, 1);
        }
    }
}

/// Install the wake handlers: SIGINT, SIGTERM (termination) and
/// SIGUSR1 (off's bell) all write the wake byte — the signal's own
/// number. The former SIGUSR2 edit bell is retired with the verb
/// (night-masterzen-1): the mode's entries are the overlay's own
/// lanes, no signal lane exists anymore.
fn install_handlers(pipe: &WakePipe) {
    WAKE_WRITE_FD.store(
        pipe.write_fd.as_raw_fd(),
        std::sync::atomic::Ordering::Relaxed,
    );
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

/// Run the player loop until a signal, `off`, or the display server
/// ends it. Returns the exit reason the caller prints. Every scene
/// error inside the loop maps to [`ExitReason::DisplayGone`] — the
/// renderer's failure is the shutdown lane, and the caller's cleanup
/// (the gate close, the pid clear) still runs. Injection errors are
/// NOT shutdown lanes: they print and the player stays up (a
/// transient write hiccup must not kill a session).
#[allow(clippy::too_many_arguments)]
pub fn run(
    control: &mut Array<MapData, u32>,
    events: &mut RingBuf<MapData>,
    dropped: &mut Option<Array<MapData, u64>>,
    scene: &mut Scene,
    injector: &Injector,
    touch: &MultiTouch,
    config: &mut Config,
    my_pid: u32,
    verbose: bool,
) -> ExitReason {
    // The foreground terminal guard (night-cybergym-14, the owner's
    // ask: the game keys must not dirty the terminal that runs the
    // player — "only ctrl+c can be an input, nothing else can"):
    // a TTY stdin goes raw for the session (no echo, no line
    // discipline), the POLL LOOP drains the bytes (no thread —
    // the allowlist battery caught the first shape's clone/prctl
    // and the closed set is the law), and Ctrl+C — the one live
    // byte — forwards through the WAKE PIPE as the SIGINT byte
    // the loop's termination family answers. A non-TTY stdin (the
    // batteries, the runners) is a no-op; the guard's drop
    // restores the terminal whatever the exit reason. The guard
    // lives to the function's end — the terminal is restored
    // after the exit resync, on every path.
    let _terminal_guard = crate::commands::terminal::TerminalGuard::engage();
    // The drain lane: Some((fd, stdin_dead)) while the guard holds
    // the terminal and stdin still lives (a read of 0 closes the
    // lane — a piped stdin's EOF is not a shutdown), None when the
    // guard never engaged (a non-TTY stdin: the batteries' letter
    // instruments keep their echo lane and the loop never polls
    // stdin at all).
    let stdin_lane: Option<(std::os::fd::RawFd, bool)> = _terminal_guard
        .as_ref()
        .map(|_guard| (crate::commands::terminal::TerminalGuard::stdin_fd(), false));
    // The compositor socket's raw fd, stable for the connection's
    // lifetime — polled beside the ring and the wake pipe.
    let wl_fd = scene.socket_fd().as_raw_fd();
    // The diff base the honest setting ledger prints against
    // (night-cybergym-12): taken BEFORE the scene moves into the
    // session (the borrow checker's own ordering law).
    let last_settings = scene.settings_snapshot();
    let mut session = Session {
        scene,
        injector,
        touch,
        config,
        edit_mode: false,
        edit_scope: crate::overlay::scene::EditScope::Float,
        held: BTreeSet::new(),
        held_arrows: BTreeMap::new(),
        // night-cybergym-12: the diff base the honest setting ledger
        // prints against, and the verbose lane's own flag.
        last_settings,
        verbose,
        replay_wait: None,
    };
    let Some(pipe) = WakePipe::new() else {
        // A pipe(2) refusal is an exotic sandbox. The player still
        // runs — the poll gains a 100 ms cap and a verdict check on
        // every wake as the shutdown lane.
        fail!(
            "the signal wake pipe is unavailable — Ctrl+C stops the \
             player within 100 ms"
        );
        // The guard's own Ctrl+C forward rides the wake pipe — no
        // pipe, no forward; the terminal's ISIG is off while the
        // guard stands, so the raw 0x03 would be a swallowed byte.
        // The honest fallback: restore the terminal's signals by
        // dropping the guard early (the discipline's clean-exit
        // lane) and let the 100 ms cap answer the kernel's own
        // SIGINT as ever.
        drop(_terminal_guard);
        return poll_loop(
            control,
            events,
            dropped,
            &mut session,
            wl_fd,
            my_pid,
            None,
            &mut None,
            None,
            -1,
        );
    };
    install_handlers(&pipe);
    // The guard's Ctrl+C forward writes through the wake pipe's
    // write end — the same lane the signal handler rides, one byte,
    // `write(2)` (allowlist-clean).
    let stdin_wake_fd = pipe.write_fd.as_raw_fd();
    let mut dropped_seen: Option<u64> = None;
    let reason = poll_loop(
        control,
        events,
        dropped,
        &mut session,
        wl_fd,
        my_pid,
        Some(&pipe.read_fd),
        &mut dropped_seen,
        stdin_lane,
        stdin_wake_fd,
    );
    // The wake fd is closed first (night-oQs-1, the comment corrected:
    // the handlers themselves stay installed through the exit path —
    // a second Ctrl+C during the cleanup is absorbed on purpose, so
    // the resync below always runs whole; a cleanup that truly hangs
    // is ended from another terminal, and the kernel releases a
    // uinput device's buttons when the device's fd closes).
    WAKE_WRITE_FD.store(-1, std::sync::atomic::Ordering::Relaxed);
    // THE EXIT RESYNC (night-masterzen-4, the anti-tornado law):
    // whatever the reason — Ctrl+C mid-hold, `off` with a key down,
    // a compositor death — the desktop NEVER inherits a held finger
    // or a walked arrow. The player's exit is a full release on both
    // virtual devices (and a device's own death releases its own
    // button besides — the Drop teardown).
    if !session.held.is_empty() {
        let _ = session.touch.lift_all();
    }
    let held_arrows: Vec<(crate::keys::Key, u16)> =
        session.held_arrows.iter().map(|(k, v)| (*k, *v)).collect();
    session.held_arrows.clear();
    for (_, code) in held_arrows {
        let _ = injector.release_key(code);
    }
    reason
}

/// The player's live state, bundled: the lanes it drives (scene,
/// injector, touchscreen, config) and the session-local bookkeeping
/// (the edit flag, the held hold-keys, the held arrow keys).
struct Session<'a> {
    scene: &'a mut Scene,
    injector: &'a Injector,
    /// The virtual touchscreen (oQs-ZADC): every play-mode
    /// pointer bubble presses its own touch slot.
    touch: &'a MultiTouch,
    config: &'a mut Config,
    /// The edit mode (the overlay's own lanes toggle it — the
    /// console's settings window and the ring gesture; the input region
    /// and the ring color ride it).
    edit_mode: bool,
    /// The edit mode's SCOPE (night-cybergym-4, the separation
    /// law): Float (the positioning door) keeps the keyboard
    /// silent; Keys (the key-editing door) arms the rebind lane;
    /// Full (the desktop cadence's door) keeps the classic dual
    /// mode — drag AND the keyboard rebind, the flow the proof
    /// battery pins.
    edit_scope: crate::overlay::scene::EditScope,
    /// The held hold-keys (oQs-ZADC: the keys whose touch slots
    /// are down — the book the exit resync, the edit-entry lift, and
    /// the overflow lift-all read; every bubble lifts its OWN slot
    /// now, the old one-button counting law is retired). Any domain
    /// key since night-cybergym-3 (letters, digits, symbols, arrows).
    held: BTreeSet<crate::keys::Key>,
    /// The held arrow injections (night-masterzen-1, widened by
    /// night-cybergym-3): the key whose bubble holds each arrow,
    /// mapped to its key code. Unlike the button, arrow keys are
    /// independent — two held arrows walk a diagonal — so the
    /// bookkeeping is per key, not a shared set.
    held_arrows: BTreeMap<crate::keys::Key, u16>,
    /// The last persisted settings snapshot (night-cybergym-12): the
    /// diff base the honest setting ledger prints against — every
    /// change the sheet makes lands here old-to-new, the engine above
    /// all (the owner's report: the scheduler change never reached the
    /// terminal).
    last_settings: crate::settings::Settings,
    /// The verbose lane's flag (night-cybergym-12): the setting-change
    /// ledger answers only `zenictra on -v`; bare `on` stays clean.
    verbose: bool,
    /// The quiet lane's clock (night-cybergym-18): Some since the
    /// moment a closed replay gesture first found a bubble key held.
    /// A held key is a touch point down on the seat, and kwin
    /// freezes the pointer focus for as long as one stands — a
    /// synthetic press played then echoes home instead of reaching
    /// the app. The gesture waits for the key to lift; past
    /// `WAIT_MAX_MS` it is dropped (a click landing seconds late,
    /// where the pointer no longer is, is worse than no click).
    replay_wait: Option<std::time::Instant>,
}

// The three split children (night-cybercryo-3, the 600-LOC law's
// remedy): the feed (the loop's lanes: read, overflow ledger, resync,
// region swap, replay press, play schedule, drain, the poll loop),
// the lanes (the key/touch verdict surface: lane_for, the arrows,
// toggle_edit, handle_key_event, rebind, inject), the persist (the
// settle writes: setting_changes and the adc/drops/bubble persist).
// The say!/fail!/mark! macros above reach every child (textual
// scoping); the names are unchanged at every call site.
#[path = "player_feed.rs"]
mod feed;

#[path = "player_lanes.rs"]
mod lanes;

#[path = "player_persist.rs"]
mod persist;

#[path = "player_rebind.rs"]
mod rebind;

use feed::poll_loop;

// The tests' reach (night-cybercryo-3 split): the suite pins the moved
// lanes by name — re-exported test-only, the call sites unchanged.
#[cfg(test)]
pub(crate) use lanes::{KeyLane, lane_for};
#[cfg(test)]
pub(crate) use persist::setting_changes;
// The boot's pristine-pad lane (night-cybermaster-5): `on` reaches
// it before the player loop ever runs, so it rides every build.
pub(crate) use persist::space_pristine_pad;

#[cfg(test)]
#[path = "../../test/commands/player_tests.rs"]
mod tests;
