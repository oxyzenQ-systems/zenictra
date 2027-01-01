// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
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

#[test]
fn the_cover_rises_under_a_resize_and_never_under_a_move() {
    // night-cybermaster-4's follow-up (the owner's resize ask): a
    // freeze engaged while a RESIZE carry is held covers the panel;
    // a move's confirm never does. The cover holds for as long as
    // the freeze holds - the release lag included, the carry long
    // gone - and is down whenever the window is not frozen.
    let cover = super::window_drag::cover_step;
    assert!(
        !cover(false, false, false, true),
        "a window that never froze is never covered"
    );
    assert!(
        cover(false, false, true, true),
        "the freeze engaging under a resize covers"
    );
    assert!(
        !cover(false, false, true, false),
        "the freeze engaging under a move never covers"
    );
    assert!(
        cover(true, true, true, false),
        "the cover holds through the lag with the carry gone"
    );
    assert!(
        !cover(false, true, true, false),
        "a cover the window never raised stays down"
    );
    assert!(
        !cover(true, true, false, true),
        "the window living again lifts the cover"
    );
    assert!(
        !cover(true, false, false, true),
        "a cover with no freeze behind it is down"
    );
}

#[test]
fn a_resizes_life_under_the_two_hundred_clocks() {
    // The whole life, step by step, on the owner's two clocks: the
    // press starts the confirm; inside the window nothing froze and
    // nothing covered; past it the freeze engages and - the resize
    // carry still held - the cover rises; the release records the
    // lag and the cover holds through it; past the lag the window
    // lives and the cover lifts. The same life under a MOVE never
    // covers.
    let (freeze, cover) = (
        super::window_drag::freeze_step,
        super::window_drag::cover_step,
    );
    for resizing in [true, false] {
        // The press, then 199 ms of hold.
        let (frozen, release) = freeze(false, Some(past(199)), None);
        assert!(
            !frozen && release.is_none(),
            "inside the confirm window: nothing froze"
        );
        assert!(
            !cover(false, false, frozen, resizing),
            "and nothing covered"
        );
        // 201 ms of hold: the confirm.
        let (frozen, release) = freeze(frozen, Some(past(201)), release);
        let _ = release;
        assert!(frozen, "past the confirm the resize freezes like a move");
        let covered = cover(false, false, frozen, resizing);
        assert_eq!(
            covered, resizing,
            "the cover rises under a resize and never under a move (resizing {resizing})"
        );
        // The release at once: the settle records the lag's clock.
        let (frozen, release) = freeze(frozen, None, Some(past(0)));
        assert!(
            frozen && release.is_some(),
            "the release holds the freeze through the lag"
        );
        assert_eq!(
            cover(covered, true, frozen, false),
            resizing,
            "the cover holds through the lag, the carry gone"
        );
        // 199 ms of lag.
        let (frozen, _release) = freeze(frozen, None, Some(past(199)));
        assert!(frozen, "the lag holds");
        assert_eq!(
            cover(covered, true, frozen, false),
            resizing,
            "the cover holds to the lag's end"
        );
        // 201 ms of lag: the window lives again.
        let (frozen, release) = freeze(frozen, None, Some(past(201)));
        assert!(
            !frozen && release.is_none(),
            "past the lag the window lives"
        );
        assert!(!cover(covered, true, frozen, false), "and the cover lifts");
    }
}
