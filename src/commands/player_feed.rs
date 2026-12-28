// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The player's FEED half (night-cybercryo-3, the 600-LOC split): the poll loop's own lanes moved whole from player.rs — the ring verdict, the overflow ledger, the held-state resync, the region swap, the replay press, the play schedule, the replay drain, and the poll(2) loop itself. One concern one file: player.rs owns the session and the entry, this file owns the loop.

use crate::ebpf::loader::{KeyRingEvent, control};
use crate::overlay::pass_through::{PRESS_SETTLE_MS, Step, schedule, wait_expired};
use crate::overlay::scene::{BubbleError, PointerReplay};
use aya::maps::{Array, MapData, RingBuf};
use nix::poll::{PollFd, PollFlags, PollTimeout, poll};
use std::os::fd::{AsFd as _, AsRawFd as _, BorrowedFd};

use super::lanes::{arrow_release, handle_key_event, toggle_edit};
use super::persist::{persist_adc, persist_bubble_edits, persist_drops};
use super::{ExitReason, Session, exit_verdict, wake_is_termination};

/// Read the control plane and hand back the exit verdict, if any.
/// An unreadable control plane (the tap was detached mid-flight)
/// exits — the safe direction.
pub(super) fn read_verdict(control: &mut Array<MapData, u32>, my_pid: u32) -> Option<ExitReason> {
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
pub(super) fn check_overflow_ledger(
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
pub(super) fn resync_held_state(
    control: &mut Array<MapData, u32>,
    session: &mut Session<'_>,
    lost: u64,
) {
    // The touch lane lifts atomically (the lift-all frame drops
    // every slot in one report) — the books follow.
    if let Err(e) = session.touch.lift_all() {
        fail!("the touch lift-all failed: {e}");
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
    fail!(
        "the tap overflowed ({lost} event(s) lost) — nothing held can be \
         trusted; every touch, the button, and every held arrow lifted (the anti-tornado resync)"
    );
}

/// Swap the input region for the pass-through window and wait until
/// the compositor APPLIED it (night-cybergym-18). The swap writes a
/// commit; the client buffers commits until a flush, and a commit
/// the compositor never saw is a region that never changed. The sync
/// roundtrip that follows is the proof it changed: the compositor
/// answers the sync only after processing the commit before it.
pub(super) fn swap_region(session: &mut Session<'_>, empty: bool, lane: &str) {
    let swapped = if empty {
        session.scene.begin_pass_through()
    } else {
        session.scene.end_pass_through()
    };
    if let Err(e) = swapped {
        fail!("the pass-through {lane} failed: {e}");
        return;
    }
    if let Err(e) = session.scene.sync_region() {
        fail!("the pass-through {lane} sync failed: {e}");
    }
}

/// The synthetic press of one replayed gesture. The echo window opens
/// on the clock reading taken JUST BEFORE the write — the kernel
/// stamps the event with the same clock as it passes the write down,
/// so the stamp the echo comes home with lands inside the window.
/// Answers whether the button went down.
pub(super) fn replay_press(session: &mut Session<'_>, aim: Option<(i32, i32)>) -> bool {
    let stamp = crate::inject::monotonic_ms();
    session.scene.note_echo_press(stamp);
    let pressed = match aim {
        Some((x, y)) => session.injector.press(x, y),
        None => session.injector.press_here(),
    };
    match pressed {
        Ok(()) => true,
        Err(e) => {
            fail!("the pass-through press failed: {e}");
            false
        }
    }
}

/// Play one gesture's schedule on the wire, step by step, in order.
pub(super) fn play_schedule(session: &mut Session<'_>, steps: &[Step]) {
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
                    fail!("the pass-through walk failed: {e}");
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
                        fail!(
                            "the pass-through release failed twice ({first}, then \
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
pub(super) fn drain_pointer_replays(session: &mut Session<'_>) {
    if session.scene.has_pointer_replays() && !session.held.is_empty() {
        let since = *session
            .replay_wait
            .get_or_insert_with(std::time::Instant::now);
        let waited_ms = u64::try_from(since.elapsed().as_millis()).unwrap_or(u64::MAX);
        if wait_expired(waited_ms) {
            let dropped = session.scene.drop_pointer_replays();
            session.replay_wait = None;
            fail!(
                "{dropped} replay event(s) dropped — a bubble key stayed held for \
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
                fail!(
                    "a replay gesture without a closing release was refused — nothing \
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
                None => fail!(
                    "a malformed replay gesture ({} event(s)) was refused — nothing \
                     rode the wire",
                    gesture.len()
                ),
            }
        }
    }
    let drops = session.scene.take_echo_drops();
    if drops > 0 && session.verbose {
        say!(
            "the echo law dropped {drops} press(es) — the overlay's own synthetic \
             press coming home"
        );
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn poll_loop(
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
    // The deferred exit (night-cafe-3): the CLI `off` verdict does
    // not return at once — the goodbye word plays first (the
    // owner's ask: the opening cinematic shows twice, start to
    // turn-off), the loop running on until the scene closes at the
    // word's bound, and THEN the saved verdict returns. None while
    // no goodbye runs.
    let mut pending_exit: Option<ExitReason> = None;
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
                    fail!("the scene errored: {e} — stopping the player");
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
            say!("{notice}");
        }
        // The welcome's landing (night-cybergym-8): one line, once —
        // the banner the measuring batteries wait for (their windows
        // open on the landed, quiet player; the birthing one is a
        // bounded startup). night-cybergym-11: the line is the
        // OPENING's own words — the birth's historical line or the
        // ambient mode's own name, every one ending in "the world
        // stands" (the batteries' stable marker).
        if let Some(landing) = session.scene.take_birth_landed() {
            say!("{landing}");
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
            fail!("the edit toggle errored: {e}");
            return ExitReason::DisplayGone;
        }

        // The pass-through lane (night-cybergym-18): a real gesture
        // that landed on a ring is replayed on the virtual pointer
        // for the app below, on the pure schedule the drain plays
        // step by step — see `drain_pointer_replays`.
        drain_pointer_replays(session);

        // The compositor's own state: a closed surface ends the
        // player (the scene cannot come back) — the deferred `off`
        // verdict returns here once the goodbye word has landed
        // (night-cafe-3), the GUI turn-off and every display-gone
        // lane keeping their own reason.
        if session.scene.is_closed() {
            return pending_exit.unwrap_or(ExitReason::DisplayGone);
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
                                // night-cafe-3: the gate-closed
                                // verdict (the CLI `off`) plays the
                                // goodbye word before it returns —
                                // the deferred exit; a replacement
                                // outranks the goodbye (the new
                                // player owns the screen at once).
                                if matches!(reason, ExitReason::GateClosed) {
                                    session.scene.begin_farewell();
                                    pending_exit.get_or_insert(reason);
                                } else {
                                    return reason;
                                }
                            }
                        }
                    }
                    // The capped shape (no wake pipe): a timer or an event
                    // woke the poll — re-check the verdict on EVERY wake
                    // (the timer is the shutdown lane). The gate-closed
                    // verdict defers through the goodbye word here too
                    // (night-cafe-3); the re-wakes re-read it harmlessly
                    // (the farewell arms once, the saved verdict once).
                    None => {
                        if let Some(reason) = read_verdict(control, my_pid) {
                            if matches!(reason, ExitReason::GateClosed) {
                                session.scene.begin_farewell();
                                pending_exit.get_or_insert(reason);
                            } else {
                                return reason;
                            }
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
                fail!("ring buffer poll error: {e} — retrying");
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
        }
    }
}
