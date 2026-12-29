// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The whole-dispatch harness group (night-frontier-Z17): the
//! confluence law's COMPLETENESS. The Z15 diamond (kani_wire.rs)
//! proved the three wires' books commute and named its scope: the
//! play mode's replay arms, the modal window, and the echo filter
//! were "outside the model". This group brings them in — the model is
//! kani_dispatch_model.rs, its transitions the product's own pure
//! laws — and states the diamond's boundary as a LAW rather than a
//! list.
//!
//! The law proven, whole-state and over every cross-wire pair: two
//! events of DIFFERENT wires leave every book identical in either
//! order — and their reach verdicts equal — whenever their write
//! sets are disjoint and neither reads a book the other writes. The
//! boundary is exactly the complement, and it is the design: two
//! presses that both reach the lane serialize there (Z15's named
//! boundary is the special case of overlapping writes); a left
//! press's reach reads the replay drain's books (the echo nets) and
//! the modal's door — the loop judges in the order it receives, and
//! that order IS the law (a press inside the pass-through window is
//! an echo, the same press outside is the player's). The
//! faithfulness of the read and write sets is itself proven (the
//! reach reads only its named books, the step writes only its named
//! books), so the boundary is sound against the model, and concrete
//! cells pin every boundary class's divergence so no later claim of
//! confluence over them can stand.
//!
//! One concern one file: kani_proofs.rs proves the key-domain laws,
//! kani_frame.rs the ring and touch-frame laws, kani_wire.rs the
//! three-wire diamond, this file and its model its completion. The
//! harnesses run under `cargo kani` (.github/workflows/kani.yml, the
//! whole-dispatch leg of its own — every family its own runner and
//! cap); `cfg(kani)` keeps them invisible to every build, test, and
//! lint lane.

use super::dispatch_model::*;
use crate::keys::Key;
use crate::overlay::pass_through::{
    ECHO_SLOP_MS, echo_identity, echo_window_closes, echo_window_opens,
};
use crate::overlay::scene::{PointerReplay, deferred_handoff, echo_drop, modal_consumes};

// ── The whole-space laws of the new arms ─────────────────────────────────

/// The two echo nets, whole-space: a LEFT Button(down) is dropped
/// exactly when its stamp lies inside the echo window or the
/// pass-through flag stands; the RIGHT button and every release are
/// never the echo's; with the flag down and no window recorded
/// nothing is dropped; with the flag up a LEFT down is dropped
/// whatever the window and the stamp say.
#[kani::proof]
fn the_echo_nets_drop_exactly_the_left_down_inside_them() {
    let pass_through: bool = kani::any();
    let echo_window: Option<(u32, u32)> = match kani::any::<bool>() {
        true => Some((kani::any(), kani::any())),
        false => None,
    };
    let is_left: bool = kani::any();
    let is_down: bool = kani::any();
    let stamp_ms: u32 = kani::any();
    let dropped = echo_drop(pass_through, echo_window, is_left, is_down, stamp_ms);
    if dropped {
        assert!(is_left && is_down, "only a LEFT down is ever the echo");
    }
    if is_left && is_down && pass_through {
        assert!(
            dropped,
            "the flag up: a LEFT down is dropped whatever the window"
        );
    }
    if is_left && is_down {
        assert_eq!(
            dropped,
            pass_through || echo_identity(echo_window, stamp_ms),
            "the stamp net OR the flag net, nothing else"
        );
    }
    if !is_left || !is_down {
        assert!(!dropped, "a RIGHT button or a release is never the echo");
    }
}

/// The echo window's own arithmetic, whole-space: the press the
/// window opens around is matched, its near edge included and the
/// slop beyond the far edge not; a release closes the window's far
/// edge past its own stamp; a window never recorded matches nothing
/// — the wrap included (the stamps are u32 monotonic milliseconds); a
/// release before the opening edge is no release of this gesture (a
/// stamp before the window's own start matches nothing, named).
#[kani::proof]
fn the_echo_window_brackets_the_synthetic_press() {
    let press_ms: u32 = kani::any();
    let window = echo_window_opens(press_ms);
    assert_eq!(window.0, press_ms.wrapping_sub(ECHO_SLOP_MS));
    assert_eq!(window.1, press_ms.wrapping_add(ECHO_SLOP_MS));
    assert!(
        echo_identity(Some(window), press_ms),
        "the press's own stamp matches"
    );
    assert!(
        echo_identity(Some(window), press_ms.wrapping_add(ECHO_SLOP_MS)),
        "the far edge is inside"
    );
    assert!(
        echo_identity(Some(window), press_ms.wrapping_sub(ECHO_SLOP_MS)),
        "the near edge is inside"
    );
    assert!(
        !echo_identity(Some(window), press_ms.wrapping_add(ECHO_SLOP_MS + 1)),
        "one past the far edge is outside"
    );
    assert!(
        !echo_identity(Some(window), press_ms.wrapping_sub(ECHO_SLOP_MS + 1)),
        "one before the near edge is outside"
    );
    // A real release FOLLOWS its press, and a held gesture stays under
    // the u32 wrap with the slop to spare (a 49.7-day press is no
    // gesture): the premise is the order the player's own drain rides
    // — the window opens around the synthetic press, the release lands
    // after it, and the closing edge never wraps past the opening one.
    let held: u32 = kani::any();
    kani::assume(held < u32::MAX - 2 * ECHO_SLOP_MS);
    let release_ms = press_ms.wrapping_add(held);
    let closed = echo_window_closes(window, release_ms);
    assert_eq!(closed.0, window.0, "the opening edge stands");
    assert_eq!(
        closed.1,
        release_ms.wrapping_add(ECHO_SLOP_MS),
        "the closing edge reaches the slop past the release"
    );
    assert!(
        echo_identity(Some(closed), release_ms),
        "the release's own stamp matches"
    );
    assert!(
        !echo_identity(Some(closed), release_ms.wrapping_add(ECHO_SLOP_MS + 1)),
        "one past the closing edge is outside"
    );
    assert!(
        !echo_identity(Some(closed), window.0.wrapping_sub(1)),
        "a stamp before the opening edge matches nothing"
    );
    assert!(
        !echo_identity(None, press_ms),
        "no window recorded, nothing matched"
    );
}

/// The deferral hand-off, whole-space over a recorded gesture: an
/// open gesture (the real button still held) hands NOTHING to the
/// player's queue; a closed one hands its whole recorded shape —
/// every event, in order, none invented, none dropped. Every length
/// its own branch (a concrete length keeps the Vec model small where
/// a symbolic capacity splits the heap); the content stays whole-space
/// — every coordinate, every shape, every position.
#[kani::proof]
fn the_replay_arm_hands_a_recorded_gesture_only_when_its_release_closes_it() {
    for len in 0..=3usize {
        let mut buffer: Vec<PointerReplay> = Vec::new();
        let mut tag: Vec<(i32, i32, u8)> = Vec::new();
        for _ in 0..len {
            let x: i32 = kani::any();
            let y: i32 = kani::any();
            let shape: u8 = kani::any();
            kani::assume(shape <= 2);
            buffer.push(match shape {
                0 => PointerReplay::Press(x, y),
                1 => PointerReplay::Motion(x, y),
                _ => PointerReplay::Release,
            });
            tag.push((x, y, shape));
        }
        let open = deferred_handoff(&buffer, false);
        assert!(open.is_empty(), "an open gesture hands nothing");
        let closed = deferred_handoff(&buffer, true);
        assert_eq!(
            closed.len(),
            len,
            "the closed gesture hands its whole shape"
        );
        for i in 0..len {
            let expected = match tag[i].2 {
                0 => PointerReplay::Press(tag[i].0, tag[i].1),
                1 => PointerReplay::Motion(tag[i].0, tag[i].1),
                _ => PointerReplay::Release,
            };
            assert_eq!(closed[i], expected, "every event in its recorded order");
        }
    }
}

/// The modal's consume law, whole-space: an open window consumes a
/// press exactly inside its rects, a closed one consumes nothing,
/// and the reach of a left press to the bubble lanes follows the
/// dispatch's own chain — dropped by the echo nets, or consumed
/// inside an open window, or answered by the mode's arms; the edit
/// arms reach, the play arms never do. The mutual exclusion the
/// modal IS: an inside press fires a cell and never the lane, an
/// outside press is the arms' own verdict while the window stands.
#[kani::proof]
fn the_open_window_consumes_exactly_the_press_inside_its_rects() {
    let menu_open: bool = kani::any();
    let inside: bool = kani::any();
    assert_eq!(
        modal_consumes(menu_open, inside),
        menu_open && inside,
        "the consume law is the conjunction"
    );
    let books = any_books();
    let ev = any_event();
    let (_, inside_reached) = step(
        books,
        POINTER_LEFT_DOWN,
        &Event {
            inside_menu: true,
            ..ev
        },
    );
    let (_, outside_reached) = step(
        books,
        POINTER_LEFT_DOWN,
        &Event {
            inside_menu: false,
            ..ev
        },
    );
    let dropped = echo_drop(
        books.pass_through,
        books.echo_window,
        true,
        true,
        ev.stamp_ms,
    );
    // The outside press is the arms' verdict exactly: never through
    // the echo nets, the lane only in the edit mode (the play arms
    // never reach it) — the open window stops nothing outside it.
    assert_eq!(
        outside_reached,
        !dropped && books.edit_mode,
        "an outside press rides the arms whatever the window holds"
    );
    if books.menu_open {
        assert!(
            !inside_reached,
            "an inside press never reaches the lane while the window stands"
        );
        assert!(
            !dropped || !outside_reached,
            "an echo is dropped either way"
        );
    } else {
        assert_eq!(
            inside_reached, outside_reached,
            "a closed window consumes nothing: inside and outside are the same press"
        );
    }
    if inside_reached {
        assert!(
            !books.menu_open && !dropped && books.edit_mode,
            "nothing reaches the lane through an open window's inside, an echo net, or the play arms"
        );
    }
}

// ── The faithfulness of the sets ─────────────────────────────────────────

/// The read sets are honest: for every kind, two states equal on
/// its named read books answer the same reach verdict to the same
/// event — no event's reach reads a book its set does not name.
#[kani::proof]
fn the_reach_of_every_event_reads_only_its_named_books() {
    let kind: u8 = kani::any();
    kani::assume(kind < KINDS);
    let a = any_books();
    let b = any_books();
    let ev = any_event();
    kani::assume(equal_on(a, b, reads(kind)));
    let (_after_a, reach_a) = step(a, kind, &ev);
    let (_after_b, reach_b) = step(b, kind, &ev);
    assert_eq!(
        reach_a, reach_b,
        "the reach verdict is a function of the named books"
    );
}

/// The write sets are honest: for every kind, no book outside its
/// named write set moves.
#[kani::proof]
fn every_event_writes_only_its_named_books() {
    let kind: u8 = kani::any();
    kani::assume(kind < KINDS);
    let books = any_books();
    let ev = any_event();
    let (after, _reached) = step(books, kind, &ev);
    assert!(
        unchanged_outside(books, after, writes(kind)),
        "no book outside the named write set moves"
    );
}

// ── The diamond, completed ───────────────────────────────────────────────

/// The completed diamond, whole-state over every cross-wire pair:
/// two events of DIFFERENT wires whose write sets are disjoint and
/// that read no book the other writes leave every book identical in
/// either order, and their reach verdicts are equal. Z15's three
/// wires are the special case; the replay drain, the mode flip, the
/// edit gesture's wire, the modal's door and the echo nets ride the
/// same law, and the boundary is the complement, named.
#[kani::proof]
fn cross_wire_events_commute_unless_one_reads_what_the_other_writes() {
    let books = any_books();
    let first: u8 = kani::any();
    let second: u8 = kani::any();
    kani::assume(first < KINDS && second < KINDS);
    let first_ev = any_event();
    let second_ev = any_event();
    if wire(first) == wire(second) {
        return;
    }
    if writes(first) & writes(second) != 0
        || reads(first) & writes(second) != 0
        || reads(second) & writes(first) != 0
    {
        // The named boundary: both write one book, or one reads what
        // the other writes — the loop judges in the order it
        // receives.
        return;
    }
    let (after_first, first_reaches) = step(books, first, &first_ev);
    let (both_orders_a, second_reaches_again) = step(after_first, second, &second_ev);
    let (after_second, second_reaches) = step(books, second, &second_ev);
    let (both_orders_b, first_reaches_again) = step(after_second, first, &first_ev);
    assert_eq!(
        first_reaches, first_reaches_again,
        "the first's reach is the same in both orders"
    );
    assert_eq!(
        second_reaches, second_reaches_again,
        "the second's reach is the same in both orders"
    );
    assert_eq!(
        both_orders_a, both_orders_b,
        "disjoint writes and no cross reads: every book commutes"
    );
}

// ── The boundary cells (the divergence pinned, never denied) ─────────────

/// The echo boundary: the same left press is the player's before
/// the drain opens the window and an echo after it — the two orders
/// of the press and the drain's open differ in reach and in every
/// book the press would have moved.
#[kani::proof]
fn the_echo_boundary_judges_the_same_press_by_its_order() {
    let books = quiet();
    let ev = plain_event();
    let (press_then_drain, press_reached) = step(books, POINTER_LEFT_DOWN, &ev);
    let (press_then_drain, _) = step(press_then_drain, DRAIN_OPEN, &ev);
    let (drain_then_press, _) = step(books, DRAIN_OPEN, &ev);
    let (drain_then_press, echoed_reached) = step(drain_then_press, POINTER_LEFT_DOWN, &ev);
    assert!(press_reached, "before the window the press is the player's");
    assert!(
        !echoed_reached,
        "inside the window the same press is the echo"
    );
    assert_eq!(
        drain_then_press,
        Books {
            pass_through: true,
            echo_window: press_then_drain.echo_window,
            ..books
        },
        "the echo moved nothing but left the window open"
    );
    assert_ne!(
        press_then_drain.selected, drain_then_press.selected,
        "the two orders diverge"
    );
}

/// The modal boundary: the same left press fires a cell while the
/// window stands and reaches the lane after the player's flip
/// closed it — the door's order judges the press.
#[kani::proof]
fn the_modal_boundary_judges_the_same_press_by_the_door() {
    let books = Books {
        menu_open: true,
        ..quiet()
    };
    let ev = Event {
        inside_menu: true,
        cell_menu_open: true,
        cell_selected: None,
        ..plain_event()
    };
    let (press_then_flip, press_reached) = step(books, POINTER_LEFT_DOWN, &ev);
    let (press_then_flip, _) = step(
        press_then_flip,
        MODE_FLIP,
        &Event {
            flip_edit: true,
            ..ev
        },
    );
    let (flip_then_press, _) = step(
        books,
        MODE_FLIP,
        &Event {
            flip_edit: true,
            ..ev
        },
    );
    let (flip_then_flip, flip_reached) = step(flip_then_press, POINTER_LEFT_DOWN, &ev);
    assert!(
        !press_reached,
        "inside the open window the press is the cell's"
    );
    assert!(
        flip_reached,
        "the window closed, the same press reaches the lane"
    );
    assert_eq!(
        flip_then_flip.selected,
        Some(Key::Char('a')),
        "the lane selected the pressed bubble"
    );
    assert_ne!(press_then_flip, flip_then_flip, "the two orders diverge");
}

/// The mode boundary: in the edit mode a left press is the lane's,
/// in the play mode the same press opens a recording — the flip's
/// order judges the press.
#[kani::proof]
fn the_mode_boundary_judges_the_same_press_by_the_mode() {
    let books = quiet();
    let ev = plain_event();
    let (press_then_flip, press_reached) = step(books, POINTER_LEFT_DOWN, &ev);
    let (press_then_flip, _) = step(
        press_then_flip,
        MODE_FLIP,
        &Event {
            flip_edit: false,
            ..ev
        },
    );
    let (flip_then_press, _) = step(
        books,
        MODE_FLIP,
        &Event {
            flip_edit: false,
            ..ev
        },
    );
    let (flip_then_flip, play_reached) = step(flip_then_press, POINTER_LEFT_DOWN, &ev);
    assert!(
        press_reached && !play_reached,
        "the edit lane answered, then the play arm"
    );
    assert!(
        flip_then_flip.replaying && flip_then_flip.selected.is_none(),
        "the play arm opened a recording"
    );
    assert_ne!(press_then_flip, flip_then_flip, "the two orders diverge");
}
