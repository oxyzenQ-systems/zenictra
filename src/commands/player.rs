// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The player — the M2 orchestration core: observed key events flow
//! from the kernel ring buffer into the scene (press feedback) and
//! into the virtual touchscreen (the touch lane, zenictra-v3S — every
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
//! replays and the arrow-key lane in play mode (the v3S split:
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
//! The one-button law, RETIRED FOR PLAY MODE (zenictra-v3S,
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
use std::io::Write as _;
use std::os::fd::{AsFd as _, AsRawFd as _, BorrowedFd};

use aya::maps::{Array, MapData, RingBuf};
use nix::poll::{PollFd, PollFlags, PollTimeout, poll};

use crate::config::Config;
use crate::ebpf::loader::{KeyRingEvent, control};
use crate::inject::Injector;
use crate::keys;
use crate::mtouch::MultiTouch;
use crate::overlay::pass_through::{PRESS_SETTLE_MS, Step, schedule, wait_expired};
use crate::overlay::scene::{BubbleError, PointerReplay, Scene};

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
    // player — "hanya ctrl+c yang bisa input lainnya ngak bisa"):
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
        letter_line: false,
        replay_wait: None,
    };
    let Some(pipe) = WakePipe::new() else {
        // A pipe(2) refusal is an exotic sandbox. The player still
        // runs — the poll gains a 100 ms cap and a verdict check on
        // every wake as the shutdown lane.
        eprintln!(
            "zenictra: the signal wake pipe is unavailable — Ctrl+C stops the \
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
    // The handlers go back to default before the exit path runs, so
    // the cleanup writes below can be interrupted the normal way.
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
    /// The virtual touchscreen (zenictra-v3S): every play-mode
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
    /// The held hold-keys (zenictra-v3S: the keys whose touch slots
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
    /// The letter line's open flag (night-cybergym-17, the owner's
    /// messy-log report; the discipline re-cut in night-cafe): the
    /// depth lane's letters write without a trailing newline, so a
    /// banner that lands after them glues onto the same line
    /// ("whoazenictra: the o-flash landed"). The flag says a letter
    /// line stands open; the NEXT banner closes it first with the
    /// newline that ends it. Every banner and every marker ends its
    /// own line, so letters always start at column 0, space-separated.
    /// Pure bookkeeping, one field, no locking — the player is the
    /// only thread that ever prints.
    letter_line: bool,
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

/// Close the open letter line (night-cybergym-17): a banner that
/// lands while the depth lane's letters occupy a line writes the
/// newline FIRST, so the banner never glues onto the letters' line
/// (the owner's "whoazenictra: the o-flash landed"). The flag drops
/// with the close — the next letter run opens its own fresh line.
fn close_letter_line(session: &mut Session<'_>) {
    if session.letter_line {
        use std::io::Write as _;
        let _ = std::io::stdout().write_all(b"\n");
        session.letter_line = false;
        let _ = std::io::stdout().flush();
    }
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

/// The core poll loop. `wake` is Some(pipe read end) in the
/// forever-block shape, None in the capped shape. The fd layout:
/// [ring, wake?, compositor socket] — the wake slot is index 1 when
/// present, the compositor slot is always last.
/// Read the tap's overflow ledger
/// (`dropped`, night-masterzen-4) and resync when it grew. A
/// ring-full drop is silent on the event stream — the tap could
/// not enqueue the record — so this counter is the ONLY witness.
/// The first read seeds the baseline (a take-over player must not
/// resync on the crashed player's history); every growth after
/// that means an event is MISSING, and a missing release leaks the
/// held button — the exact shape of the owner's tornado. Nothing
/// held can be trusted once an event is lost: the button lifts,
/// every held arrow lifts, the books clear. A visible hiccup,
/// never a stuck desktop.
fn check_overflow_ledger(
    control: &mut Array<MapData, u32>,
    ledger: &mut Array<MapData, u64>,
    seen: &mut Option<u64>,
    session: &mut Session<'_>,
) {
    let Ok(count) = ledger.get(&0, 0) else {
        return;
    };
    let grew = match *seen {
        None => {
            *seen = Some(count);
            false
        }
        Some(prev) if count > prev => true,
        _ => false,
    };
    if grew {
        let lost = count - seen.unwrap_or(0);
        *seen = Some(count);
        resync_held_state(control, session, lost);
    }
}

/// Lift EVERYTHING the player holds (night-masterzen-4, the
/// anti-tornado resync): the shared button and every held arrow,
/// with their press feedback cleared. Best-effort writes — a
/// failed release is named by the wire itself (the next press
/// re-establishes state), and the books clear regardless.
fn resync_held_state(control: &mut Array<MapData, u32>, session: &mut Session<'_>, lost: u64) {
    // The touch lane lifts atomically (the lift-all frame drops
    // every slot in one report) — the books follow.
    if let Err(e) = session.touch.lift_all() {
        eprintln!("zenictra: the touch lift-all failed: {e}");
    }
    for key in session
        .held
        .iter()
        .copied()
        .collect::<Vec<crate::keys::Key>>()
    {
        let _ = session.scene.set_pressed(key, false);
    }
    session.held.clear();
    let held_arrows: Vec<(crate::keys::Key, u16)> =
        session.held_arrows.iter().map(|(k, v)| (*k, *v)).collect();
    session.held_arrows.clear();
    for (key, code) in held_arrows {
        let _ = arrow_release(control, session.injector, code);
        let _ = session.scene.set_pressed(key, false);
    }
    eprintln!(
        "zenictra: the tap overflowed ({lost} event(s) lost) — nothing held can be \
         trusted; every touch, the button, and every held arrow lifted (the anti-tornado resync)"
    );
}

/// Swap the input region for the pass-through window and wait until
/// the compositor APPLIED it (night-cybergym-18). The swap writes a
/// commit; the client buffers commits until a flush, and a commit
/// the compositor never saw is a region that never changed. The sync
/// roundtrip that follows is the proof it changed: the compositor
/// answers the sync only after processing the commit before it.
fn swap_region(session: &mut Session<'_>, empty: bool, lane: &str) {
    let swapped = if empty {
        session.scene.begin_pass_through()
    } else {
        session.scene.end_pass_through()
    };
    if let Err(e) = swapped {
        eprintln!("zenictra: the pass-through {lane} failed: {e}");
        return;
    }
    if let Err(e) = session.scene.sync_region() {
        eprintln!("zenictra: the pass-through {lane} sync failed: {e}");
    }
}

/// The synthetic press of one replayed gesture. The echo window opens
/// on the clock reading taken JUST BEFORE the write — the kernel
/// stamps the event with the same clock as it passes the write down,
/// so the stamp the echo comes home with lands inside the window.
/// Answers whether the button went down.
fn replay_press(session: &mut Session<'_>, aim: Option<(i32, i32)>) -> bool {
    let stamp = crate::inject::monotonic_ms();
    session.scene.note_echo_press(stamp);
    let pressed = match aim {
        Some((x, y)) => session.injector.press(x, y),
        None => session.injector.press_here(),
    };
    match pressed {
        Ok(()) => true,
        Err(e) => {
            eprintln!("zenictra: the pass-through press failed: {e}");
            false
        }
    }
}

/// Play one gesture's schedule on the wire, step by step, in order.
fn play_schedule(session: &mut Session<'_>, steps: &[Step]) {
    let mut pressed = false;
    for step in steps {
        match *step {
            Step::OpenWindow => swap_region(session, true, "window"),
            Step::PressHere(..) => pressed = replay_press(session, None),
            Step::PressAt(x, y) => pressed = replay_press(session, Some((x, y))),
            // night-cybergym-8: a replayed motion is the PURE move
            // (Injector::motion) — the settle belongs to the press,
            // never to the walk (a settle per motion serialized a
            // long drag seconds behind the physical gesture).
            Step::Motion(x, y) => {
                if let Err(e) = session.injector.motion(x, y) {
                    eprintln!("zenictra: the pass-through walk failed: {e}");
                }
            }
            Step::Settle => crate::inject::pause_ns(PRESS_SETTLE_MS * 1_000_000),
            Step::CloseWindow => swap_region(session, false, "restore"),
            Step::Release => {
                // A press that never went down has no release to
                // send (a lone up is a shape no hand produces).
                if !pressed {
                    continue;
                }
                let stamp = crate::inject::monotonic_ms();
                session.scene.note_echo_release(stamp);
                if let Err(first) = session.injector.release() {
                    // A down with no up is the wedge itself: one
                    // retry, then the failure is named as it stands.
                    if let Err(second) = session.injector.release() {
                        eprintln!(
                            "zenictra: the pass-through release failed twice ({first}, then \
                             {second}) — the button may stand down on the virtual pointer"
                        );
                    }
                }
            }
        }
    }
}

/// Drain the pass-through lane (night-cybergym-18): every closed
/// gesture the scene handed is played on the pure schedule
/// `overlay::pass_through` builds — the empty region APPLIED before
/// the press, the press in place when the pointer still stands where
/// the gesture pressed, the region RESTORED before the release.
///
/// The quiet lane: a held bubble key is a touch point down on the
/// seat, and kwin freezes the pointer focus for as long as one
/// stands — the empty region could not move the focus off the
/// overlay, so the synthetic press would echo home instead of
/// reaching the app (the owner's tornado while a key was held). The
/// gesture waits for the key to lift and plays then; past
/// `WAIT_MAX_MS` it is dropped.
fn drain_pointer_replays(session: &mut Session<'_>) {
    if session.scene.has_pointer_replays() && !session.held.is_empty() {
        let since = *session
            .replay_wait
            .get_or_insert_with(std::time::Instant::now);
        let waited_ms = u64::try_from(since.elapsed().as_millis()).unwrap_or(u64::MAX);
        if wait_expired(waited_ms) {
            let dropped = session.scene.drop_pointer_replays();
            session.replay_wait = None;
            eprintln!(
                "zenictra: {dropped} replay event(s) dropped — a bubble key stayed held for \
                 {waited_ms} ms and the lane never went quiet"
            );
        }
    } else {
        session.replay_wait = None;
        let queue = session.scene.take_pointer_replays();
        let mut rest = queue.as_slice();
        while !rest.is_empty() {
            let Some(end) = rest
                .iter()
                .position(|step| matches!(step, PointerReplay::Release))
            else {
                eprintln!(
                    "zenictra: a replay gesture without a closing release was refused — nothing \
                     rode the wire"
                );
                break;
            };
            let (gesture, tail) = rest.split_at(end + 1);
            rest = tail;
            let pointer_moved = match gesture.first() {
                Some(PointerReplay::Press(x, y)) | Some(PointerReplay::PressHere(x, y)) => {
                    !session.scene.pointer_stands_at(*x, *y)
                }
                _ => true,
            };
            match schedule(gesture, pointer_moved) {
                Some(steps) => play_schedule(session, &steps),
                None => eprintln!(
                    "zenictra: a malformed replay gesture ({} event(s)) was refused — nothing \
                     rode the wire",
                    gesture.len()
                ),
            }
        }
    }
    let drops = session.scene.take_echo_drops();
    if drops > 0 && session.verbose {
        close_letter_line(session);
        println!(
            "zenictra: the echo law dropped {drops} press(es) — the overlay's own synthetic \
             press coming home"
        );
        let _ = std::io::stdout().flush();
    }
}

#[allow(clippy::too_many_arguments)]
fn poll_loop(
    control: &mut Array<MapData, u32>,
    events: &mut RingBuf<MapData>,
    dropped: &mut Option<Array<MapData, u64>>,
    session: &mut Session<'_>,
    wl_fd: i32,
    my_pid: u32,
    wake: Option<&std::os::fd::OwnedFd>,
    dropped_seen: &mut Option<u64>,
    // The terminal guard's drain lane (night-cybergym-14): Some
    // while the guard holds a TTY stdin and the fd still lives —
    // the loop polls it and drains the bytes there. The flag marks
    // a dead lane (an EOF'd stdin stops polling, never a shutdown);
    // the fd is the raw stdin number (owned by std, outlives the
    // loop). The wake write fd is the Ctrl+C forward's own lane
    // (the same pipe the signal handler rides).
    mut stdin_lane: Option<(std::os::fd::RawFd, bool)>,
    stdin_wake_fd: std::os::fd::RawFd,
) -> ExitReason {
    loop {
        // Drain everything available first. A short record is
        // skipped, never failed — the tap stays truthful.
        if let Some(ledger) = dropped.as_mut() {
            check_overflow_ledger(control, ledger, dropped_seen, session);
        }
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
            match handle_key_event(control, session, raw.keycode, raw.value) {
                Ok(()) => {}
                Err(BubbleError::Closed) | Err(BubbleError::Disconnected(_)) => {
                    return ExitReason::DisplayGone;
                }
                // The setup-class errors cannot occur post-connect.
                Err(e) => {
                    eprintln!("zenictra: the scene errored: {e} — stopping the player");
                    return ExitReason::DisplayGone;
                }
            }
        }

        // The edit-key lane's clock (night-cybergym-5): settles the
        // buffer whose 3-second pause expired, flips the refusal
        // blink, and queues the verbose notices — the drain prints
        // them here, the terminal's own honest lane beside the blip.
        session.scene.tick();
        // The region resync (night-cybergym-10, the owner's live
        // bug: after an edit session the cursor could reach nothing
        // while the bubbles still answered — a stale whole-output
        // grab where the play lane's click-through should stand).
        // The Wayland input region has no read back; every tick the
        // law's rects re-derive from the current state and reassert
        // on a difference, so a lane that ever misses its reapply
        // (or whose commit never flushed past an idle compositor)
        // cannot hold a stale region longer than one loop iteration.
        // Fresh region: zero Wayland traffic, the compare alone.
        session.scene.resync_region();
        for notice in session.scene.take_edit_notices() {
            close_letter_line(session);
            println!("zenictra: {notice}");
            let _ = std::io::stdout().flush();
        }
        // The welcome's landing (night-cybergym-8): one line, once —
        // the banner the measuring batteries wait for (their windows
        // open on the landed, quiet player; the birthing one is a
        // bounded startup). night-cybergym-11: the line is the
        // OPENING's own words — the birth's historical line or the
        // ambient mode's own name, every one ending in "the world
        // stands" (the batteries' stable marker).
        if let Some(landing) = session.scene.take_birth_landed() {
            close_letter_line(session);
            println!("zenictra: {landing}");
            let _ = std::io::stdout().flush();
        }

        // The carry lane's output: every completed drop persists to
        // the config file; the oxyzenQ-77ADC sheet's realtime changes
        // persist to the ONE sealed file (hash + verify, the store's
        // own law) — the two writes the player ever makes, plus the
        // bubble-edit lane's writes (a deleted bubble leaves, a
        // loaded session's layout lands — the deferred lanes gone
        // live, the same immediate-save law a drop rides).
        persist_drops(session);
        persist_adc(session);
        persist_bubble_edits(session);

        // The ring gesture's verdict (night-masterzen-1): three
        // right-clicks on the bubbles' rings toggle the edit mode —
        // the scene counts, the session toggles.
        if session.scene.take_edit_toggle()
            && let Err(e) = toggle_edit(control, session)
        {
            eprintln!("zenictra: the edit toggle errored: {e}");
            return ExitReason::DisplayGone;
        }

        // The pass-through lane (night-cybergym-18): a real gesture
        // that landed on a ring is replayed on the virtual pointer
        // for the app below, on the pure schedule the drain plays
        // step by step — see `drain_pointer_replays`.
        drain_pointer_replays(session);

        // The compositor's own state: a closed surface ends the
        // player (the scene cannot come back).
        if session.scene.is_closed() {
            return ExitReason::DisplayGone;
        }

        // Block until the ring rings, a signal wakes, or the
        // compositor speaks. With the wake pipe this is a FOREVER
        // BLOCK (no timer). Without the pipe (pipe(2) refused — an
        // exotic sandbox) the 100 ms cap stays as the shutdown lane.
        let mut fds: Vec<PollFd> = Vec::with_capacity(4);
        fds.push(PollFd::new(events.as_fd(), PollFlags::POLLIN));
        let wake_idx = wake.is_some() as usize;
        if let Some(wake) = wake {
            // The wake fd is the live pipe read end the caller's
            // WakePipe owns (it outlives the loop) — polled through
            // its AsFd impl, never a borrowed raw number.
            fds.push(PollFd::new(wake.as_fd(), PollFlags::POLLIN));
        }
        // The terminal guard's stdin slot (night-cybergym-14): the
        // drain lives HERE, in the loop's own poll — no thread, no
        // new syscall (read(2) already rides the on verb's closed
        // set; the allowlist battery caught the first shape's
        // clone/prctl). A dead lane (stdin EOF) never polls again.
        let stdin_idx = if let Some((fd, dead)) = stdin_lane
            && !dead
        {
            // SAFETY: the process' own stdin fd — the guard engaged
            // on it, the loop borrows the raw number for the poll
            // slot only (the fd is std's, it outlives the loop).
            let borrowed: BorrowedFd<'_> = unsafe { BorrowedFd::borrow_raw(fd) };
            fds.push(PollFd::new(borrowed, PollFlags::POLLIN));
            Some(fds.len() - 1)
        } else {
            None
        };
        // SAFETY: the compositor fd is the live connection socket the
        // Scene owns (it outlives the loop).
        let wl_borrowed: BorrowedFd<'_> = unsafe { BorrowedFd::borrow_raw(wl_fd) };
        fds.push(PollFd::new(wl_borrowed, PollFlags::POLLIN));
        let wl_idx = fds.len() - 1;

        // The scene's own clocks (night-cybergym-5's edit-key blink;
        // night-cybergym-8's black-hole birth): while an edit refusal
        // blinks or the welcome's frames animate, the poll wakes on
        // the earliest lane's own deadline — neither the blip nor
        // the birth ever depends on the compositor speaking. With no
        // clock living, the shape is the old law: a FOREVER block
        // with the wake pipe, the 100 ms cap without it.
        let edit_wake = session.scene.wake_ms().map(|ms| {
            let clamped = ms.clamp(1, u16::MAX as u64) as u16;
            PollTimeout::from(clamped)
        });
        // A replay gesture ready to play never waits for the
        // compositor to speak (night-cybergym-18): the hand-off lands
        // at the END of a loop pass, in the socket read, and a
        // forever-blocked poll would hold the click until the pointer
        // next moved. A gesture waiting on the quiet lane is NOT
        // ready — its wake is the key's own release on the ring.
        let replay_ready = session.scene.has_pointer_replays() && session.held.is_empty();
        let timeout = if let Some(edit) = edit_wake {
            edit
        } else if replay_ready {
            PollTimeout::from(0u16)
        } else if wake.is_some() {
            PollTimeout::NONE
        } else {
            PollTimeout::from(100u16)
        };
        match poll(&mut fds, timeout) {
            Ok(_) => {
                match wake {
                    Some(wake) => {
                        if fds[wake_idx]
                            .revents()
                            .is_some_and(|f| f.intersects(PollFlags::POLLIN))
                        {
                            // Drain the wake bytes — each byte is the
                            // signal's number. A termination signal
                            // exits outright; off's bell defers to
                            // the control map (the authority there).
                            let mut byte = [0u8; 8];
                            // SAFETY: a plain read(2) on the pipe read end
                            // this loop's caller owns.
                            let n = unsafe {
                                libc::read(
                                    wake.as_raw_fd(),
                                    byte.as_mut_ptr() as *mut libc::c_void,
                                    byte.len(),
                                )
                            };
                            let n = usize::try_from(n).unwrap_or(0).min(byte.len());
                            if wake_is_termination(&byte[..n]) {
                                return ExitReason::Terminated;
                            }
                            if let Some(reason) = read_verdict(control, my_pid) {
                                return reason;
                            }
                        }
                    }
                    // The capped shape (no wake pipe): a timer or an event
                    // woke the poll — re-check the verdict on EVERY wake
                    // (the timer is the shutdown lane).
                    None => {
                        if let Some(reason) = read_verdict(control, my_pid) {
                            return reason;
                        }
                    }
                }
                // The terminal guard's drain (night-cybergym-14): the
                // stdin slot fired — swallow the bytes (the game
                // keys the terminal delivered are eaten, the
                // terminal stays clean), and the ONE live key
                // forwards: a Ctrl+C byte (0x03, ISIG off) rides the
                // wake pipe's write end as the SIGINT byte — the
                // next loop-top wake drain reads it and the
                // termination family answers it exactly as the
                // kernel's own SIGINT (allowlist-clean: write(2)).
                if let Some(stdin_idx) = stdin_idx
                    && fds[stdin_idx]
                        .revents()
                        .is_some_and(|f| f.intersects(PollFlags::POLLIN))
                {
                    let (n, ctrl_c) = crate::commands::terminal::drain_bytes();
                    if ctrl_c {
                        let byte = libc::SIGINT as u8;
                        // SAFETY: write(2) on the wake pipe's live
                        // write end — the same lane the signal
                        // handler writes, one byte.
                        unsafe {
                            libc::write(
                                stdin_wake_fd,
                                &byte as *const u8 as *const libc::c_void,
                                1,
                            );
                        }
                    }
                    if n == 0
                        && let Some((_, dead)) = stdin_lane.as_mut()
                    {
                        // EOF (a closed stdin) — the lane is dead,
                        // never a shutdown: the fd leaves the poll
                        // set and the loop runs on.
                        *dead = true;
                    }
                } // The compositor slot: configure/closed/pointer events
                // (a carry's motion stream rides this slot). The wake
                // slot above may have fired in the same poll — this
                // read is independent of it.
                if fds[wl_idx]
                    .revents()
                    .is_some_and(|f| f.intersects(PollFlags::POLLIN))
                    && session.scene.read_socket().is_err()
                {
                    return ExitReason::DisplayGone;
                }
                // A pointer wake may have completed a carry — persist
                // it before the next block.
                persist_drops(session);
                // The ring slot (index 0) — the loop top drains it.
            }
            Err(nix::errno::Errno::EINTR) => {
                // With the wake pipe, SA_RESTART re-runs the poll and
                // the byte the handler wrote answers it — loop. Without
                // the pipe there is no byte, and a signal that
                // interrupted the poll IS the exit lane.
                if wake.is_none() {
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

/// The key event's lane decision — pure, so the suite pins the law
/// and the handler only carries the IO. The laws:
/// - a domain key while an edit-key row stands ARMED (the window
///   open, night-cybergym-5) is the TYPED-INPUT lane: the down half
///   feeds the row's buffer (letters build words; digits, symbols,
///   and arrows settle at once), the up half and autorepeat are
///   silence — the typing owns the keyboard while a row waits for
///   its key, in either mode,
/// - a domain key outside the edit mode is the injection lane (the
///   down half injects, the up half releases the hold),
/// - a domain key INSIDE the edit mode rides the edit mode's own
///   scope (night-cybergym-4, the separation law): in the KEYS
///   scope (the desktop gesture's Full twin) it is the rebind lane
///   (the owner's night-masterclass-1 law, widened by
///   night-cybergym-3: press `b` while a bubble is selected and
///   that bubble becomes `b`; press an ARROW and the bubble becomes
///   that arrow's button — key and inject both the arrow) — a press
///   there would otherwise teleport the absolute pointer onto the
///   bubble and the carry lane would grab it (the phantom-drag
///   crossfire the old silence law was written against; rebind
///   injects nothing). In the FLOAT scope (the
///   setup-float-position door, the desktop gesture) the keyboard
///   is SILENT — positioning never rewrites a key, and a game key
///   pressed mid-drag stays a game key,
/// - anything else the tap admits is the honest drift mark (the
///   domain is the 50-key law since night-cybergym-3; a non-domain
///   keycode reaching the ring is filter/test drift by definition).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum KeyLane {
    /// The typed-input lane (a key's down half while an edit-key
    /// row stands armed — night-cybergym-5).
    EditInput,
    /// The injection lane (a key's down/up halves in play mode).
    Inject,
    /// The rebind lane (a key's down half in the edit mode's KEYS
    /// scope, when a bubble is selected for rebinding).
    Rebind,
    /// The event is heard but drives nothing.
    Silent,
    /// An observed-domain stranger — the honest drift mark.
    Drift,
}

/// Classify one observed key event into its lane. Four caller
/// facts: `edit_input_armed` (the window holds an armed edit-key
/// row — night-cybergym-5, the typing owns the keyboard),
/// `edit_mode` (the mode is up), `rebind_armed` (the mode's scope
/// is Keys — the separation law; the Float door never arms the
/// rebind), and `held_touch` (night-cybergym-8: THIS key's down
/// half already injected — a touch is held on its slot or an arrow
/// key is held down). The laws, in precedence order:
///
/// - **The held-release law (night-cybergym-8, the anti-tornado
///   class)**: the UP half of a key whose finger is still down
///   ALWAYS rides the injection lane, whatever lane owns the
///   keyboard — a swallowed release leaves the virtual finger
///   held forever (the ghost contact that pins the compositor's
///   cursor at a bubble's position and fights the physical
///   mouse: the owner's live tornado report). A lane change may
///   own every NEW stroke; it never inherits a held finger.
/// - the armed row outranks every other lane (the down half
///   feeds the buffer; the up half of an UNHELD stroke is
///   silence — a typed stroke is one press);
/// - play mode injects; the edit mode's FLOAT scope is total
///   keyboard silence; its KEYS scope rides the rebind lane on
///   the down half.
fn lane_for(
    edit_input_armed: bool,
    edit_mode: bool,
    rebind_armed: bool,
    in_domain: bool,
    value: u32,
    held_touch: bool,
) -> KeyLane {
    if in_domain {
        if held_touch && value == 0 {
            return KeyLane::Inject;
        }
        if edit_input_armed {
            return match value {
                // The down half feeds the row; the up half and
                // autorepeat are silence (a typed stroke is one
                // press).
                1 => KeyLane::EditInput,
                _ => KeyLane::Silent,
            };
        }
        if edit_mode {
            return match (rebind_armed, value) {
                // The down half rides the rebind lane; the up half
                // and autorepeat are silence (a rebind is one
                // press).
                (true, 1) => KeyLane::Rebind,
                _ => KeyLane::Silent,
            };
        }
        return match value {
            // The down and the up halves both ride the injection
            // lane; autorepeat (value 2) dies here.
            0 | 1 => KeyLane::Inject,
            _ => KeyLane::Silent,
        };
    }
    KeyLane::Drift
}

/// The arrow a bubble injects, as the kernel's key code — `None` for
/// a pointer bubble. Pure, the ABI translation living beside its
/// lane (the config names the semantics, the injector's constants
/// the codes).
fn arrow_code(inject: crate::config::BubbleInject) -> Option<u16> {
    use crate::config::BubbleInject as B;
    match inject {
        B::Pointer => None,
        B::ArrowUp => Some(crate::inject::KEY_UP),
        B::ArrowDown => Some(crate::inject::KEY_DOWN),
        B::ArrowLeft => Some(crate::inject::KEY_LEFT),
        B::ArrowRight => Some(crate::inject::KEY_RIGHT),
    }
}

/// Arm the echo-suppression slot for an arrow injection
/// (night-cybergym-3, the 50-key law): the tap probes
/// input_event(), and uinput's write path IS input_event()
/// (drivers/input/misc/uinput.c — the injected event re-enters the
/// probe), so the arrow we are about to inject would be observed,
/// published, and re-injected forever. The slot is armed BEFORE the
/// write — uinput calls input_event inside write(2), so the arm is
/// always visible to the probe — and cleared after
/// ([`arrow_echo_clear`]). Best-effort by design here: the startup
/// probe in `on` already refused the stale-pin shape (a control map
/// without the slot), so a failure at this depth is a transient
/// write hiccup that prints and plays on.
fn arrow_echo_arm(control: &mut Array<MapData, u32>, code: u16) {
    let armed = u32::from(code);
    if let Err(e) = control.set(control::ECHO_SUPPRESS, &armed, 0) {
        eprintln!("zenictra: arming the arrow echo slot failed: {e}");
    }
}

/// Clear the echo-suppression slot after the injection's write
/// returned (see [`arrow_echo_arm`] for the law).
fn arrow_echo_clear(control: &mut Array<MapData, u32>) {
    let zero: u32 = 0;
    if let Err(e) = control.set(control::ECHO_SUPPRESS, &zero, 0) {
        eprintln!("zenictra: clearing the arrow echo slot failed: {e}");
    }
}

/// Press one arrow key under the echo law (arm, write, clear).
/// The error type is the injector's own (its Display already names
/// the wire); the callers print it verbatim.
fn arrow_press(
    control: &mut Array<MapData, u32>,
    injector: &Injector,
    code: u16,
) -> Result<(), crate::inject::InjectError> {
    arrow_echo_arm(control, code);
    let outcome = injector.press_key(code);
    arrow_echo_clear(control);
    outcome
}

/// Release one arrow key under the echo law (arm, write, clear).
fn arrow_release(
    control: &mut Array<MapData, u32>,
    injector: &Injector,
    code: u16,
) -> Result<(), crate::inject::InjectError> {
    arrow_echo_arm(control, code);
    let outcome = injector.release_key(code);
    arrow_echo_clear(control);
    outcome
}

/// Toggle the edit mode — the overlay's own lanes ring it (the
/// console bubble's settings window, the ring gesture; the retired
/// terminal verb's SIGUSR2 lane died with the verb,
/// night-masterzen-1). The mode flips the input
/// region (play: click-through; edit: the bubbles' own boxes attach
/// and carry) and brightens the rings.
fn toggle_edit(
    control: &mut Array<MapData, u32>,
    session: &mut Session<'_>,
) -> Result<(), BubbleError> {
    session.edit_mode = !session.edit_mode;
    if session.edit_mode {
        // The door's own ask (night-cybergym-4, the separation
        // law): the window's row named the scope when it queued the
        // toggle — setup-float-position walks the FLOAT door,
        // edit-bubble-keys the KEYS door; the desktop gesture's
        // default is Float. The scene's lane gates read the same
        // answer (one law, two consumers).
        session.edit_scope = session.scene.take_edit_scope_next();
        session.scene.set_edit_scope(session.edit_scope);
        // The grab law, announced where the session already speaks —
        // the hint names the door the owner actually walked through
        // (the two powers never share a hint: the separation the
        // owner asked for, printed as the law it runs). The hint
        // prints BEFORE the mode marker on purpose: the marker must
        // stay the toggle's LAST print — the proof battery's marker
        // reader keeps a 16-char tail of the stdout stream, and a
        // marker followed by a long line falls out of that window
        // the moment the pipe coalesces both flushes (the Proof
        // lane caught exactly that: the [set] wait timed out, the
        // session stayed in edit mode, and the burst below it went
        // silent under the edit lane).
        match session.edit_scope {
            crate::overlay::scene::EditScope::Float => println!(
                "zenictra: set-master (positioning) — press a bubble to select it (green \
                 ring), press the selected bubble and hold to drag it (release drops it — \
                 the release ALWAYS settles, the carry never outlives the button), and \
                 the set-master console is draggable chrome (click it for the options, \
                 hold and move it to park it anywhere — the menu follows). The keyboard \
                 is silent in this mode — keys never rebind here (the edit-bubble-keys \
                 door owns that power)"
            ),
            crate::overlay::scene::EditScope::Keys => println!(
                "zenictra: set-master (bubble keys) — press a bubble to select it (green \
                 ring), press a free key to rebind the selected bubble, press an ARROW \
                 key to make it that arrow's button (the icon and the function both \
                 real), press a free key with nothing selected to add a bubble (up to \
                 50 — a..z, 0..9, the no-shift symbols, the arrows). The bubbles do \
                 not drag in this mode — setup-float-position owns that power"
            ),
            crate::overlay::scene::EditScope::Full => println!(
                "zenictra: set-master — press a bubble to select it (green ring), press \
                 the selected bubble and hold to drag it (release drops it — the release \
                 ALWAYS settles, the carry never outlives the button), press a free key \
                 to rebind the selected bubble, press an ARROW key to make it that \
                 arrow's button (the icon and the function both real), press a free key \
                 with nothing selected to add a bubble (up to 50 — a..z, 0..9, the \
                 no-shift symbols, the arrows), and the set-master console is draggable \
                 chrome (click it for the options, hold and move it to park it anywhere \
                 — the menu follows)"
            ),
        }
        let _ = std::io::stdout().flush();
    }
    if session.edit_mode && !session.held.is_empty() {
        // No held touch may survive into the edit lane (the v3S
        // shape of the old held-button law): the touches lift
        // ATOMICALLY (the lift-all frame drops every slot in one
        // report) and the carry lane receives a clean pointer and a
        // clean screen — a held finger would fight every carry and
        // every click.
        if let Err(e) = session.touch.lift_all() {
            eprintln!("zenictra: the touch lift on entering edit failed: {e}");
        }
        session.held.clear();
    }
    if session.edit_mode && !session.held_arrows.is_empty() {
        // The same law for the arrow keys: a stuck arrow would walk
        // the character forever while the owner edits bubbles.
        for (key, code) in session.held_arrows.clone() {
            if let Err(e) = arrow_release(control, session.injector, code) {
                eprintln!("zenictra: the arrow release for '{key}' failed: {e}");
            }
        }
        session.held_arrows.clear();
    }
    if !session.edit_mode {
        // Leaving the edit mode is the settle lane: a bubble still
        // mid-carry parks where it stands and its settled place
        // joins the drops the loop-top persists (the owner's law —
        // the edit exit saves), and any pending rebind edits land in
        // the config file in the same settle write. The settle
        // print rides BEFORE the mode marker (the same law the entry
        // hint rides: the marker must stay the toggle's LAST print —
        // the proof battery's marker reader keeps a 16-char tail of
        // the stdout stream, and any line printed after the marker
        // pushes it out of that window).
        session.scene.settle_carry();
        persist_drops(session);
        // The line discipline (night-cafe): the settle print below
        // closes any open letter line first.
        close_letter_line(session);
        match crate::settings::save_unified(&*session.config, &session.scene.settings_snapshot()) {
            Ok(()) => println!("zenictra: the set-master session saved"),
            Err(e) => eprintln!(
                "zenictra: the set-master session save failed: {e} — the changes stay \
                 for this session only"
            ),
        }
        let _ = std::io::stdout().flush();
    }
    close_letter_line(session);
    println!("[{}]", if session.edit_mode { "set" } else { "play" });
    let _ = std::io::stdout().flush();
    session.scene.set_edit(session.edit_mode)?;
    Ok(())
}

/// Handle one observed key event: route it through [`lane_for`] —
/// the touch lane (every bubble presses its own multitouch slot in
/// play mode) and the press feedback (the scene brightens the
/// bubble while its key is down). The edit mode itself no longer
/// rides a key: the console's settings window and the ring gesture ring
/// [`toggle_edit`] through the scene's own verdict lane. The terminal print stays as the diagnostic lane.
/// Injection failures print and the player stays up; scene failures
/// are the shutdown lane (the caller maps them to
/// [`ExitReason::DisplayGone`]).
///
/// night-cybergym-8, the held-release law: the UP half of a key
/// whose finger is still down (a held touch or a held arrow)
/// ALWAYS rides the injection lane — the owner's live tornado
/// report traced to a gate key's release swallowed by the typed-
/// input lane: the ghost contact held its bubble's position
/// forever, the compositor's cursor fought the physical mouse, and
/// the BTN_TOUCH book desynced so badly even the anti-tornado
/// resync's early-return skipped the sweep. A lane change may own
/// every NEW stroke; it never inherits a held finger.
fn handle_key_event(
    control: &mut Array<MapData, u32>,
    session: &mut Session<'_>,
    keycode: u32,
    value: u32,
) -> Result<(), BubbleError> {
    let key = keys::key_for_keycode(keycode);
    // night-cybergym-5, the armed edit-key row: while a row waits
    // for its key, the typing owns the keyboard — the armed fact
    // feeds the pure classifier FIRST (it outranks the inject and
    // the rebind lanes in either mode).
    let edit_armed = session.scene.edit_input_armed();
    // The separation law (night-cybergym-4): the rebind lane rides
    // the Keys and Full scopes — the Float door (the positioning
    // mode) keeps the keyboard silent, so a game key pressed
    // mid-positioning never rewrites a bubble. Pure fact into the
    // pure classifier. The held-touch fact (night-cybergym-8):
    // this key's down half already injected — its up half must
    // lift, whatever lane owns the keyboard now.
    let rebind_armed = session.edit_mode
        && matches!(
            session.edit_scope,
            crate::overlay::scene::EditScope::Keys | crate::overlay::scene::EditScope::Full
        );
    let held_touch =
        key.is_some_and(|k| session.held.contains(&k) || session.held_arrows.contains_key(&k));
    match lane_for(
        edit_armed,
        session.edit_mode,
        rebind_armed,
        key.is_some(),
        value,
        held_touch,
    ) {
        KeyLane::Silent => Ok(()),
        KeyLane::EditInput => {
            // lane_for guarantees: a domain key, the down edge, while
            // a row stands armed (pinned by the lane tests).
            let key = key.expect("the typed-input lane implies a domain key");
            session.scene.edit_input_press(key)
        }
        KeyLane::Drift => {
            // An observed-domain keycode with no key is filter or
            // test drift — print the honest marker, never a lie.
            close_letter_line(session);
            println!("[{keycode}]");
            let _ = std::io::stdout().flush();
            Ok(())
        }
        KeyLane::Rebind => {
            // lane_for guarantees: a domain key, inside the edit
            // mode, value 1 (the down edge — pinned by the lane
            // tests).
            let key = key.expect("the rebind lane implies a domain key");
            rebind_lane(session, key)
        }
        KeyLane::Inject => {
            // lane_for guarantees: a domain key, outside the edit
            // mode, value 0 or 1 (pinned by the lane tests).
            let key = key.expect("the inject lane implies a domain key");
            inject_lane(control, session, key, value)
        }
    }
}

/// The rebind lane (edit mode, a domain key's down half). The
/// rebind target: the carried bubble, else the selection (the last
/// bubble pressed in the edit mode — it stands until the owner
/// selects another, presses the empty scene, or leaves the mode;
/// there is no clock on it). No target: the ADD lane (the deferred
/// lanes gone live — the owner's ask: "user can add upto 50 key or
/// delete upto 0"): a FREE key spawns its bubble at the output's
/// center (the cascade law); a taken key names its owner honestly.
///
/// night-cybergym-3, the arrow lane: pressing an ARROW on the
/// selected bubble makes it that arrow's BUTTON — the key and the
/// inject both the arrow, the icon the arrow's glyph, the function
/// the real arrow event (the owner's ask: "press the right arrow
/// and the bubble becomes ->"). The letters never collide with the
/// arrows: the default pad is arrow-keyed, so a fresh install's
/// a..z answer nobody but the owner.
fn rebind_lane(session: &mut Session<'_>, key: crate::keys::Key) -> Result<(), BubbleError> {
    // The line discipline (night-cafe): the lane prints banners, and a
    // letter line open from the inject lane must close before the
    // first one — one close here covers every branch's prints.
    close_letter_line(session);
    let Some(target) = session.scene.selected_key() else {
        // The ADD lane: a free key spawns its bubble.
        if session.config.slot_for_key(key).is_some() {
            println!(
                "zenictra: key '{key}' already owns a bubble — select that bubble to \
                 rebind it, or pick a free key"
            );
            let _ = std::io::stdout().flush();
            return Ok(());
        }
        // The guards first (the key free, the list under the 50-key
        // law), then the scene's live spawn (the repaint and the
        // input region follow; the inject is the key's own default —
        // an arrow key spawns the arrow button), then the config's
        // row — the two lists never drift.
        if session.config.bubbles.len() >= crate::config::MAX_BUBBLES {
            println!(
                "zenictra: {} bubbles — the ceiling is {} (the owner's spec); \
                 delete one first",
                session.config.bubbles.len(),
                crate::config::MAX_BUBBLES
            );
            let _ = std::io::stdout().flush();
            return Ok(());
        }
        match session.scene.spawn_bubble(key) {
            Ok((x, y)) => {
                // The scene placed it; the config's row follows,
                // saved on the spot (the same immediate lane a drop
                // rides).
                let bubble = crate::config::Bubble {
                    key,
                    x,
                    y,
                    inject: crate::config::default_inject_for(key),
                };
                match session.config.add_bubble(bubble) {
                    Ok(()) => match session.config.save() {
                        Ok(()) => {
                            println!("zenictra: bubble '{key}' added at ({x}, {y}) — drag it home")
                        }
                        Err(e) => eprintln!(
                            "zenictra: the add-save failed: {e} — '{key}' lives for this \
                             session only"
                        ),
                    },
                    Err(e) => eprintln!("zenictra: {e}"),
                }
            }
            Err(e) => eprintln!("zenictra: the add failed: {e}"),
        }
        let _ = std::io::stdout().flush();
        return Ok(());
    };
    match key {
        crate::keys::Key::Arrow(arrow) => {
            // The arrow retarget: the bubble becomes the arrow's own
            // button — key and inject both the arrow.
            let to = crate::keys::Key::Arrow(arrow);
            if target == to {
                println!("zenictra: bubble '{target}' is already the {arrow} arrow button");
                let _ = std::io::stdout().flush();
                return Ok(());
            }
            let inject = crate::config::inject_for_arrow(arrow);
            match session.config.retarget_arrow(target, arrow) {
                Ok(()) => {
                    println!(
                        "zenictra: bubble '{target}' is now the {arrow} arrow button — \
                         the arrow key holds it, the arrow event is real"
                    );
                    let _ = std::io::stdout().flush();
                    // The scene's live bubble list follows the
                    // config: the next repaint renders the arrow
                    // glyph at the same place. A scene failure here
                    // is the shutdown lane like every other scene
                    // write.
                    session.scene.rebind_bubble(target, to, inject)
                }
                Err(e) => {
                    // A collision (another bubble already owns the
                    // arrow key) refuses without touching anything.
                    println!("zenictra: {e}");
                    let _ = std::io::stdout().flush();
                    Ok(())
                }
            }
        }
        key @ crate::keys::Key::Char(_) => {
            if target == key {
                println!("zenictra: bubble '{target}' already answers to '{key}'");
                let _ = std::io::stdout().flush();
                return Ok(());
            }
            // The inject rides unchanged (the function stays; the
            // trigger moves) — read from the config before the
            // rebind moves the row.
            let inject = session
                .config
                .bubble_for_key(target)
                .map(|bubble| bubble.inject)
                .unwrap_or(crate::config::BubbleInject::Pointer);
            match session.config.rebind(target, key) {
                Ok(()) => {
                    println!("zenictra: bubble '{target}' is now bound to '{key}'");
                    let _ = std::io::stdout().flush();
                    // The scene's live bubble list follows the
                    // config: the next repaint renders the new key's
                    // glyph at the same place.
                    session.scene.rebind_bubble(target, key, inject)
                }
                Err(e) => {
                    // A collision (another bubble already answers to
                    // the key) refuses without touching anything.
                    println!("zenictra: {e}");
                    let _ = std::io::stdout().flush();
                    Ok(())
                }
            }
        }
    }
}

/// The injection lane (play mode, a domain key's down/up halves).
/// The arrow injects ride the echo law ([`arrow_press`] /
/// [`arrow_release`]); the pointer injects press the bubble's OWN
/// multitouch slot (zenictra-v3S); the press feedback rides both.
fn inject_lane(
    control: &mut Array<MapData, u32>,
    session: &mut Session<'_>,
    key: crate::keys::Key,
    value: u32,
) -> Result<(), BubbleError> {
    if value == 1 {
        // The down half: the injection plus the press feedback.
        // The click lands at the bubble's CENTER (the
        // click-center law, night-masterclass-1): the owner
        // aims with the visible circle — a corner click missed
        // the X button by half the bubble, the center click
        // lands where the eye aims.
        //
        // The letter is the DIAGNOSTIC lane, and diagnostics live in
        // the depth lane (night-cybergym-16, the owner's report: a
        // PUBG session's a s d w q r holds dirtied the clean-mode
        // foreground terminal with a stream of letters — "di
        // foreground terminal yang run zenictra itu kotor banget bro
        // penuh word itu"). The clean `on` terminal now stays silent
        // while the keys play; `on -v` keeps every letter (the proof
        // batteries' letter instruments ride the depth lane's own
        // spawn). The guard's Ctrl+C law is untouched — the one live
        // byte still answers.
        if session.verbose {
            // night-cafe, the line discipline: every banner and every
            // marker ends its own line, so the letters always start at
            // column 0 — no blank line opens before them, none glues
            // onto the line before them. Tokens ride space-separated,
            // so a run reads "a b up down" and never "aabaupupdown".
            if session.letter_line {
                print!(" ");
            } else {
                session.letter_line = true;
            }
            print!("{key}");
            let _ = std::io::stdout().flush();
        }
        if let Some(slot) = session.config.slot_for_key(key) {
            let (bubble_x, bubble_y, bubble_inject) = {
                let bubble = session
                    .config
                    .bubbles
                    .get(slot)
                    .expect("slot_for_key found the bubble in this list");
                (bubble.x, bubble.y, bubble.inject)
            };
            if let Some(code) = arrow_code(bubble_inject) {
                // The arrow-bubble lane (night-masterzen-1): the
                // key press injects a real ARROW key, not a
                // touch — the FPS movement pad. Keys are
                // independent: a held arrow rides its keydown,
                // two held arrows walk a diagonal. The arrow
                // lane still rides the pointer device (the v3S
                // split: keys are the pointer's, touches are
                // the touchscreen's). (night-cybergym-3: the
                // arrow tap — press, pause, release off one
                // keydown — died with the tap mode; arrows
                // hold, full stop.)
                //
                // The echo law (night-cybergym-3, the 50-key law):
                // uinput's write path re-enters input_event() —
                // the tap's own probe — so the injection rides
                // the suppression slot (see [`arrow_press`]) or
                // the player would chase its own echo forever.
                if let Err(e) = arrow_press(control, session.injector, code) {
                    // Not a shutdown lane: the write hiccup names
                    // itself and the session continues.
                    eprintln!("zenictra: the arrow key for '{key}' failed: {e}");
                } else {
                    session.held_arrows.insert(key, code);
                }
            } else {
                // The touch lane (zenictra-v3S): the bubble's OWN
                // slot takes the touch at the bubble's CENTER
                // (the click-center law, night-masterclass-1 —
                // the eye aims at the circle, the touch lands
                // at its center). No aim, no settle, no motion
                // frame: the touch lands where it lives, so no
                // swipe can be read from the wire and the aim
                // never jumps (the owner's Free Fire law). The
                // retired one-button/drag-walk branch used to
                // walk the one pointer here — the touchscreen
                // made it obsolete: every bubble is its own
                // finger.
                let (cx, cy) = crate::overlay::scene::click_center(
                    bubble_x,
                    bubble_y,
                    session.config.global.size_px,
                );
                // night-cybergym-3: hold is the only touch
                // behavior — the tap twin (down, the 40 ms
                // schedule pause, up) retired with the mode.
                // The key holds the finger down, realtime;
                // the keyup lifts it below.
                let result = session.touch.press(slot, cx, cy).map(|()| {
                    session.held.insert(key);
                });
                if let Err(e) = result {
                    // Not a shutdown lane: the write hiccup names
                    // itself and the session continues.
                    eprintln!("zenictra: the touch for '{key}' failed: {e}");
                }
            }
            session.scene.set_pressed(key, true)?;
        }
    } else {
        // The up half: every bubble lifts its OWN touch slot
        // (the v3S law: every bubble's keyup lifts its own
        // finger — the one-button "last held key" law is
        // retired, two held bubbles are two touches and the
        // first to lift never disturbs the other), arrows
        // release their key (independent, no shared law, the
        // echo law riding), every bubble drops its press
        // feedback.
        if let Some(slot) = session.config.slot_for_key(key) {
            let bubble_inject = {
                let bubble = session
                    .config
                    .bubbles
                    .get(slot)
                    .expect("slot_for_key found the bubble in this list");
                bubble.inject
            };
            if let Some(code) = arrow_code(bubble_inject) {
                if session.held_arrows.remove(&key) == Some(code)
                    && let Err(e) = arrow_release(control, session.injector, code)
                {
                    eprintln!("zenictra: the arrow release failed: {e}");
                }
            } else {
                session.held.remove(&key);
                if let Err(e) = session.touch.lift(slot) {
                    eprintln!("zenictra: the touch lift for '{key}' failed: {e}");
                }
            }
        }
        session.scene.set_pressed(key, false)?;
    }
    Ok(())
}

/// Persist the completed carries: the scene hands out (key, x, y)
/// drops, the config takes the positions, the file is regenerated.
/// A failed save is not fatal — the live session keeps the new
/// position; the file keeps the old one, and the refusal names it.
/// The console bubble's drop rides the same lane
/// (night-masterzen-3): one drop, one save, one banner.
/// The oxyzenQ-77ADC persist lane (night-masterzen-2; the ONE writer since
/// night-cybergym-3): the sheet's dirty settings land in the
/// unified zenictra.toml — BOTH halves serialized, the whole file
/// sealed, atomic write, read back, verify — and the oxyzenQ-77ADC
/// profile retunes the injector's spin tail realtime. A failed save
/// prints and the live session keeps its changes (the same honesty
/// the drag-save lane carries).
/// Every setting that moved between two snapshots, named old to new
/// (night-cybergym-12, the honest ledger): the engine above all — the
/// owner changed the scheduler from the sheet and the terminal said
/// nothing ("verbose bohong"). Pure over the settings model, so the
/// vocabulary is pinned without a terminal.
fn setting_changes(
    old: &crate::settings::Settings,
    new: &crate::settings::Settings,
) -> Vec<String> {
    let mut out = Vec::new();
    if old.engine != new.engine {
        out.push(format!(
            "engine {} -> {} (spin tail {} us -> {} us)",
            old.engine.as_str(),
            new.engine.as_str(),
            old.engine.spin_us(),
            new.engine.spin_us()
        ));
    }
    if old.style != new.style {
        out.push(format!(
            "style {} -> {}",
            old.style.as_str(),
            new.style.as_str()
        ));
    }
    if old.theme != new.theme {
        out.push(format!(
            "theme {} -> {}",
            old.theme.as_str(),
            new.theme.as_str()
        ));
    }
    if old.opening != new.opening {
        out.push(format!(
            "opening {} -> {}",
            old.opening.as_str(),
            new.opening.as_str()
        ));
    }
    if old.motion != new.motion {
        out.push(format!(
            "bubble animation {} -> {}",
            old.motion.as_str(),
            new.motion.as_str()
        ));
    }
    if old.size_px != new.size_px {
        out.push(format!("size {} px -> {} px", old.size_px, new.size_px));
    }
    if old.opacity != new.opacity {
        out.push(format!("fade {:.1} -> {:.1}", old.opacity, new.opacity));
    }
    if old.color != new.color {
        out.push(format!(
            "color {} -> {}",
            old.color.to_hex(),
            new.color.to_hex()
        ));
    }
    if old.colors != new.colors {
        out.push(format!(
            "color slots {} -> {}",
            old.colors.len(),
            new.colors.len()
        ));
    }
    if old.canvas != new.canvas {
        out.push(format!(
            "canvas {}x{} -> {}x{}",
            old.canvas.0, old.canvas.1, new.canvas.0, new.canvas.1
        ));
    }
    if old.canvases != new.canvases {
        out.push(format!(
            "canvas presets {} -> {}",
            old.canvases.len(),
            new.canvases.len()
        ));
    }
    out
}

fn persist_adc(session: &mut Session<'_>) {
    if let Some(changed) = session.scene.take_adc_change() {
        crate::inject::set_spin_tail_ns(session.scene.adc_engine().spin_us() * 1_000);
        // The honest ledger (night-cybergym-12): every changed field,
        // old to new — the verbose lane only, one line a change, the
        // terminal's own answer to the click the sheet just took.
        if session.verbose {
            for change in setting_changes(&session.last_settings, &changed) {
                close_letter_line(session);
                println!("zenictra: setting — {change}");
            }
            let _ = std::io::stdout().flush();
        }
        session.last_settings = changed.clone();
        if let Err(e) = crate::settings::save_unified(&*session.config, &changed) {
            eprintln!(
                "zenictra: the settings save failed: {e} — the changes stay live for \
                 this session only"
            );
        }
    }
}

fn persist_drops(session: &mut Session<'_>) {
    // night-cybergym-3, the ONE writer: every drag-save writes the
    // WHOLE estate (the bubbles, the chrome, the settings) under
    // one seal — there is no second file to drift from.
    for (key, x, y) in session.scene.take_drops() {
        // The line discipline (night-cafe): the drop banners close any
        // open letter line before the first one.
        close_letter_line(session);
        if session.config.set_position(key, x, y) {
            match crate::settings::save_unified(
                &*session.config,
                &session.scene.settings_snapshot(),
            ) {
                Ok(()) => println!("zenictra: bubble '{key}' saved at ({x}, {y})"),
                Err(e) => eprintln!(
                    "zenictra: the drag-save failed: {e} — '{key}' stays at the new \
                     place for this session only"
                ),
            }
        }
    }
    if let Some((x, y)) = session.scene.take_console_drop() {
        session.config.set_console(x, y);
        match crate::settings::save_unified(&*session.config, &session.scene.settings_snapshot()) {
            Ok(()) => println!("zenictra: the console bubble saved at ({x}, {y})"),
            Err(e) => eprintln!(
                "zenictra: the console save failed: {e} — it stays at the new place \
                 for this session only"
            ),
        }
    }
    // The set-master window's park (night-cybergym-3, the
    // drag-by-header law): the same one-save lane a console drop
    // rides. The scene half (settle_window -> window_drop) and the
    // config half (set_window) have existed since the grip landed —
    // but the player never DRAINED the queue, so the park lived for
    // the session only and the window returned to the canvas's
    // center on the next `on` (the exact half-wired gimmick the
    // completion pass exists to kill). One park, one save, one
    // banner — the window's own words.
    if let Some((x, y)) = session.scene.take_window_drop() {
        session.config.set_window(x, y);
        match crate::settings::save_unified(&*session.config, &session.scene.settings_snapshot()) {
            Ok(()) => println!("zenictra: the set-master window saved at ({x}, {y})"),
            Err(e) => eprintln!(
                "zenictra: the window save failed: {e} — it stays at the new place \
                 for this session only"
            ),
        }
    }
}

/// The bubble-edit persist lane (the deferred lanes gone live): the
/// del pill's key leaves the config, the browser's loaded layout
/// becomes the config's bubbles — each its own immediate save, the
/// same law a drop rides (a failed save names itself; the live
/// scene keeps its state either way).
fn persist_bubble_edits(session: &mut Session<'_>) {
    if let Some(key) = session.scene.take_deleted_bubble()
        && session.config.remove_bubble(key)
    {
        match crate::settings::save_unified(&*session.config, &session.scene.settings_snapshot()) {
            Ok(()) => println!("zenictra: bubble '{key}' removed — the config follows"),
            Err(e) => eprintln!(
                "zenictra: the remove-save failed: {e} — '{key}' stays out only \
                 for this session"
            ),
        }
    }
    if let Some(layout) = session.scene.take_loaded_layout() {
        let count = layout.len();
        // The load's own name (night-cybergym-12, the honest ledger):
        // the old banner said only "the session loaded" — four loads in
        // a row read as one lying line. The pill's name answers here.
        let name = session
            .scene
            .take_loaded_name()
            .map(|n| format!("'{n}' "))
            .unwrap_or_default();
        match session.config.set_layout(layout) {
            Ok(()) => {
                match crate::settings::save_unified(
                    &*session.config,
                    &session.scene.settings_snapshot(),
                ) {
                    Ok(()) => {
                        println!(
                            "zenictra: the session {name}loaded — {count} bubbles, the \
                                      config follows"
                        )
                    }
                    Err(e) => eprintln!(
                        "zenictra: the load-save failed: {e} — the layout lives for \
                             this session only"
                    ),
                }
            }
            Err(e) => eprintln!("zenictra: the load refused: {e}"),
        }
    }
    // The window's layout edit (night-masterzen-3): an add-bubble, a
    // del-bubble, or a save-setup — the whole live layout, the same
    // lane a session load rides, its own honest name.
    if let Some(layout) = session.scene.take_layout_edit() {
        close_letter_line(session);
        let count = layout.len();
        match session.config.set_layout(layout) {
            Ok(()) => {
                match crate::settings::save_unified(
                    &*session.config,
                    &session.scene.settings_snapshot(),
                ) {
                    Ok(()) => {
                        close_letter_line(session);
                        println!(
                            "zenictra: the setup saved — {count} bubbles, the \
                                      config follows"
                        )
                    }
                    Err(e) => eprintln!(
                        "zenictra: the setup-save failed: {e} — the layout lives for \
                             this session only"
                    ),
                }
            }
            Err(e) => eprintln!("zenictra: the setup refused: {e}"),
        }
    }
}

#[cfg(test)]
#[path = "../../test/commands/player_tests.rs"]
mod tests;
