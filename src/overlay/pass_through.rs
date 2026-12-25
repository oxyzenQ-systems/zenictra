// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The pass-through lane's schedule, pure (night-cybergym-18).
//!
//! A play-mode left gesture that lands on a bubble's ring is replayed
//! on the virtual pointer so the app below receives it. The replay is
//! a conversation with the compositor, and a conversation has an
//! order. This module owns that order as data: [`schedule`] turns one
//! closed gesture into the steps the player performs, so the suite
//! can play the steps against a modelled compositor and prove the
//! laws before any seat is involved.
//!
//! The order, and why each edge of it exists:
//!
//! - **The empty region is APPLIED before the synthetic press
//!   exists.** A Wayland client buffers its requests until a flush;
//!   a commit that was never flushed is a commit the compositor never
//!   saw. A press sent while the compositor still holds the ring
//!   region hits THIS surface — the overlay is handed its own press
//!   back (the echo), and a replay armed on the echo is a loop.
//!   [`Step::OpenWindow`] therefore rides a sync roundtrip: the
//!   compositor answers the sync only after it processed the commit
//!   that preceded it.
//! - **A click carries no synthetic motion.** The pointer already
//!   stands where the gesture pressed; an aim there would only tug
//!   the cursor. [`Step::PressHere`] is the button alone. A drag
//!   rides the aim instead ([`Step::PressAt`]): the grab-jitter law
//!   (night-masterzen-1) still precedes a drag's down — two motion
//!   frames ahead of it are the shape the reverse-drag report needed
//!   — and a drag moves the cursor anyway. A gesture whose pointer
//!   has since moved (it waited on a quiet lane, or the pointer left
//!   the ring) and a gesture born on the touchscreen (the pointer
//!   never was there) aim as well, click or drag.
//! - **The region RETURNS before the synthetic release.** The app
//!   below holds the implicit grab from the press to the release, so
//!   the restored region cannot steal the release — and the moment
//!   the release lands the compositor re-evaluates the pointer focus,
//!   finds the ring under the pointer, and hands the focus (and the
//!   finger cursor) straight back. Releasing INSIDE the empty window
//!   left the focus on the app until the pointer next moved: the
//!   owner's "sometimes an arrow" cursor.
//! - **The press settles before the region returns.** The press
//!   arrives on the compositor's input fd and the region commit on
//!   its Wayland socket: no wire order exists between the two, only
//!   time. [`Step::Settle`] is that time.
//! - **An echo is recognized by its stamp.** Should the compositor
//!   still hand our own press back — a stalled compositor reading the
//!   region commit first, a focus frozen by a held touch — the event
//!   carries the kernel's own clock reading of our write, which
//!   [`echo_identity`] matches against the window the player recorded
//!   around the injection. A press inside that window is never a
//!   player's.

use crate::overlay::scene::PointerReplay;

/// The pause between the synthetic press and the region's return, in
/// whole milliseconds — the compositor's own read of the press.
pub const PRESS_SETTLE_MS: u64 = 15;

/// How far the echo window reaches past the synthetic press and
/// release stamps, in whole milliseconds. The stamp of an echoed
/// press is the kernel's reading at (or just after) the player's own
/// write, so it lands inside the window with room to spare; a second
/// REAL press inside the window would need a hand clicking faster
/// than the gesture that opened the window.
pub const ECHO_SLOP_MS: u32 = 5;

/// How long a closed gesture waits for a quiet lane before it is
/// dropped, in whole milliseconds. A click is worth a short wait for
/// a bubble key to lift; it is worth no long wait — a click landing
/// seconds late, where the pointer no longer is, is worse than a
/// click that never lands.
pub const WAIT_MAX_MS: u64 = 200;

/// One thing the player does on the wire for a replayed gesture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Empty the input region, flush, and wait until the compositor
    /// applied the empty region (a sync roundtrip).
    OpenWindow,
    /// BTN_LEFT down with no motion: the pointer already stands where
    /// the gesture pressed.
    PressHere(i32, i32),
    /// Aim at (x, y), then BTN_LEFT down.
    PressAt(i32, i32),
    /// One recorded motion of a held drag.
    Motion(i32, i32),
    /// Let the compositor process the press before the region
    /// returns ([`PRESS_SETTLE_MS`]).
    Settle,
    /// Restore the input region, flush, and wait until the compositor
    /// applied it — the app below keeps the grab until the release.
    CloseWindow,
    /// BTN_LEFT up.
    Release,
}

/// The schedule for one CLOSED gesture, or `None` for a shape that is
/// not a closed gesture (no leading press, no closing release, or an
/// event between the two that is not a motion). The player refuses
/// the `None` — a half gesture on the wire is the orphaned press.
///
/// `pointer_moved` says the pointer no longer stands where the gesture
/// pressed — the gesture waited on a quiet lane and the hand went on,
/// or the pointer left the ring since. The press then aims at the
/// recorded position instead of landing in place. A gesture born on
/// the touchscreen always aims, whatever the flag says, and so does
/// every drag: only a click whose pointer still stands where it
/// pressed goes down with no motion on the wire.
#[must_use]
pub fn schedule(gesture: &[PointerReplay], pointer_moved: bool) -> Option<Vec<Step>> {
    let (first, rest) = gesture.split_first()?;
    let (last, middle) = rest.split_last()?;
    if !matches!(last, PointerReplay::Release) {
        return None;
    }
    let mut steps = vec![Step::OpenWindow];
    let walks = middle
        .iter()
        .any(|step| matches!(step, PointerReplay::Motion(..)));
    match first {
        PointerReplay::Press(x, y) => steps.push(Step::PressAt(*x, *y)),
        PointerReplay::PressHere(x, y) => steps.push(if pointer_moved || walks {
            Step::PressAt(*x, *y)
        } else {
            Step::PressHere(*x, *y)
        }),
        _ => return None,
    }
    for step in middle {
        match *step {
            PointerReplay::Motion(x, y) => steps.push(Step::Motion(x, y)),
            _ => return None,
        }
    }
    steps.push(Step::Settle);
    steps.push(Step::CloseWindow);
    steps.push(Step::Release);
    Some(steps)
}

/// The echo window a synthetic press opens: from just before the
/// press's own stamp to the same distance after it.
#[must_use]
pub fn echo_window_opens(press_ms: u32) -> (u32, u32) {
    (
        press_ms.wrapping_sub(ECHO_SLOP_MS),
        press_ms.wrapping_add(ECHO_SLOP_MS),
    )
}

/// The echo window the synthetic release closes: the opening edge
/// stands, the closing edge reaches past the release's own stamp.
#[must_use]
pub fn echo_window_closes(window: (u32, u32), release_ms: u32) -> (u32, u32) {
    (window.0, release_ms.wrapping_add(ECHO_SLOP_MS))
}

/// The echo identity, pure: true when an event's stamp lies inside
/// the window the player recorded around its own injection. The
/// stamps are the kernel's monotonic milliseconds as a `u32`, which
/// wraps every 49.7 days, so the comparison rides wrapping
/// arithmetic — a window that straddles the wrap still matches.
#[must_use]
pub fn echo_identity(window: Option<(u32, u32)>, time_ms: u32) -> bool {
    let Some((start, end)) = window else {
        return false;
    };
    time_ms.wrapping_sub(start) <= end.wrapping_sub(start)
}

/// The quiet lane's patience, pure: a gesture that waited this long
/// for a held bubble key to lift is dropped.
#[must_use]
pub fn wait_expired(waited_ms: u64) -> bool {
    waited_ms >= WAIT_MAX_MS
}

#[cfg(test)]
#[path = "../../test/overlay/pass_through_tests.rs"]
mod tests;
