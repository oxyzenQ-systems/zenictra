// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! adaptive-oQs-v7's freeze pins (night-cafe-9, the owner's method):
//! the confirm engages only past its window, the release lag holds
//! the freeze past the release, a quick hold never froze at all, and
//! the two numbers are the owner's own — the pure state machine the
//! clock lane reads, the rim's arm gates on.

/// A press instant `ms` in the past (the confirm's own clock,
/// started by the grip press and read by the tick).
fn past(ms: u64) -> std::time::Instant {
    std::time::Instant::now() - std::time::Duration::from_millis(ms)
}

#[test]
fn the_confirm_engages_only_past_its_window() {
    // A hold inside the confirm window (199 ms of the 200) is still
    // a click in waiting: the freeze does not engage.
    let (frozen, release) = super::window_drag::freeze_step(false, Some(past(199)), None);
    assert!(!frozen, "a hold inside the confirm window never freezes");
    assert!(release.is_none(), "a confirm in waiting records no release");
    // The same hold one tick past the window: the move intent is
    // confirmed — the freeze engages, the rim's clock stops.
    let (frozen, release) = super::window_drag::freeze_step(false, Some(past(201)), None);
    assert!(frozen, "a hold past the confirm window IS the move intent");
    assert!(release.is_none(), "the confirm's engage records no release");
}

#[test]
fn the_release_lag_holds_the_freeze() {
    // The frozen window's release: inside the lag the freeze rides
    // (the owner's word — not an instant unfreeze, it waits); past
    // the lag the window lives again and the spent clock clears.
    let (frozen, release) = super::window_drag::freeze_step(true, None, Some(past(199)));
    assert!(frozen, "the freeze holds through the release lag");
    assert!(release.is_some(), "the lag's clock rides until spent");
    let (frozen, release) = super::window_drag::freeze_step(true, None, Some(past(201)));
    assert!(!frozen, "past the lag the window lives again");
    assert!(release.is_none(), "the spent lag clears its own clock");
}

#[test]
fn the_quick_release_never_freezes() {
    // The settle clears the confirm clock (a release inside the
    // window is a click): a cleared clock engages nothing, ever —
    // the freeze cannot ghost a drag that never confirmed.
    let (frozen, release) = super::window_drag::freeze_step(false, None, None);
    assert!(!frozen, "no confirm clock, no freeze");
    assert!(release.is_none());
}

#[test]
fn the_confirm_and_the_lag_are_the_owners_two_hundred() {
    // The owner's numbers, pinned (adaptive-oQs-v7, night-cafe-9):
    // the confirm 200, the release lag 200.
    assert_eq!(
        super::window_drag::DRAG_FREEZE_CONFIRM_MS,
        200,
        "the confirm is the owner's 200"
    );
    assert_eq!(
        super::window_drag::DRAG_UNFREEZE_LAG_MS,
        200,
        "the release lag is the owner's 200"
    );
}

#[test]
fn the_freeze_survives_a_confirm_clock_the_lag_ignores() {
    // While frozen, the confirm clock's shape is beside the point
    // (the settle cleared it at the release): the lag alone moves
    // the verdict — the machine never re-reads a stale confirm.
    let (frozen, _) = super::window_drag::freeze_step(true, Some(past(10_000)), Some(past(1)));
    assert!(
        frozen,
        "a fresh release inside the lag holds the freeze whatever the old confirm says"
    );
}
