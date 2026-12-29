// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The Kani lane's three-wire harness group (night-frontier-Z15): the
//! confluence law over the input resolution's BOOKS. Three wires
//! reach the overlay — the pointer's button, the touchscreen's
//! adopted finger, the keyboard — and the law answers the one
//! question a serialized event loop leaves open: can the ORDER in
//! which the wires' events interleave change what the player's state
//! becomes, beyond the order the shared lane itself judges?
//!
//! The answer, proven here and named in its two halves:
//!
//! - **The books commute.** Each wire writes its own book alone —
//!   the touch wire the adoption book (`touch_lane`, the product's
//!   own rule: the book after and the reach verdict in one answer),
//!   the keyboard its held book, the shared lane the edit lane's
//!   carry and selection (`press_verdict`, the product's own
//!   verdict). Two events from DIFFERENT wires that do not both
//!   reach the shared lane leave every book identical in either
//!   order — the local diamond, quantified over the whole state and
//!   every event kind. No wire's event hides in another wire's book:
//!   the interleaving cannot breed a divergence the lane never saw.
//! - **The lane serializes, by design.** Two events that both reach
//!   the shared lane — the pointer's press and the adopted finger's
//!   press — are judged in the order the lane receives them, and two
//!   presses on different bubbles select different bubbles in the
//!   two orders. That is the "one verdict, two surfaces" law itself
//!   (RULES.md): the surfaces share ONE lane, so their events
//!   serialize there; the diamond harness hands that pair to a
//!   concrete cell that pins the divergence instead of denying it.
//!   A confluence claim over the lane would be theater; this is the
//!   honest boundary of the proof.
//!
//! Scope, stated: the model's TRANSITIONS are the product's pure
//! laws (`touch_lane`, `press_verdict`); the arms' effects on the
//! books (a Select moves the selection, an Attach stands the carry,
//!   a Drop parks it, a release settles it) are the documented law
//!   of the edit lane's bubble arms, read off the dispatch. The play
//!   mode's replay arms, the modal windows, and the echo filter were
//!   outside this model when it landed — night-frontier-Z17 brought
//!   them in (kani_dispatch_model.rs, kani_dispatch.rs: their verdicts
//!   made pure in the product, the diamond completed over every wire,
//!   the boundary stated as a law; this file's diamond stays the
//!   three-wire special case). The
//!   reach laws ride the WHOLE id space (every `Option<i32>` book
//!   against every `i32` id); the diamond rides the whole state of
//!   the three books against every pair of event kinds, the bubble
//!   identity bounded to four letters (the verdict reads identity
//!   and nothing else).
//!
//! One concern one file: kani_proofs.rs proves the key-domain laws,
//! kani_frame.rs the ring and touch-frame laws, this file the
//! three-wire confluence law. The harnesses run under `cargo kani`
//! (.github/workflows/kani.yml); `cfg(kani)` keeps them invisible to
//! every build, test, and lint lane.

use crate::keys::Key;
use crate::overlay::scene::{Press, press_verdict, touch_lane};

/// The bubble identity the model rides: the first four letters, the
/// verdict's only input about a bubble.
const HITS: u8 = 4;

fn any_hit() -> Option<Key> {
    let index: u8 = kani::any();
    if index < HITS {
        Some(Key::Char((b'a' + index) as char))
    } else {
        None
    }
}

/// The three wires' books. Each is written by its own wire alone —
/// the law the diamond proves: `touch` by the touch wire, the key
/// book (`target_held`, `others_held` — the Z1 books abstraction:
/// the books never read a slot's identity, only its held bit) by the
/// keyboard, the edit lane's `carrying` and `selected` by whatever
/// reaches the shared lane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Books {
    touch: Option<i32>,
    target_held: bool,
    others_held: usize,
    carrying: bool,
    selected: Option<Key>,
}

fn any_books() -> Books {
    let others_held: usize = kani::any();
    kani::assume(others_held <= 3);
    Books {
        touch: kani::any(),
        target_held: kani::any(),
        others_held,
        carrying: kani::any(),
        selected: any_hit(),
    }
}

const POINTER_PRESS: u8 = 0;
const POINTER_RELEASE: u8 = 1;
const TOUCH_DOWN: u8 = 2;
const TOUCH_UP: u8 = 3;
const KEY_DOWN: u8 = 4;
const KEY_UP: u8 = 5;
const KINDS: u8 = 6;

/// The wire an event kind rides: 0 the pointer, 1 the touch, 2 the
/// keyboard.
fn wire(kind: u8) -> u8 {
    kind / 2
}

/// One press reaching the shared lane: the product's own verdict
/// decides, and the arms move the books as the dispatch's edit lane
/// does — the selection follows a Select, the carry stands on an
/// Attach, a Drop parks it.
fn lane_press(books: Books, hit: Option<Key>) -> Books {
    let mut after = books;
    match press_verdict(books.carrying, books.selected, hit) {
        Press::Select(selection) => after.selected = selection,
        Press::Attach => after.carrying = true,
        Press::Drop => after.carrying = false,
    }
    after
}

/// One release reaching the shared lane: the release always settles
/// the carry where it stands.
fn lane_release(books: Books) -> Books {
    Books {
        carrying: false,
        ..books
    }
}

/// One event of any wire against the books, through the product's own
/// laws. Answers the books after and whether the event reached the
/// shared lane (a pointer event always does; a touch event only as
/// the adopted finger; a key event never does). The key wire rides
/// the player's legal-action discipline (evdev never double-downs):
/// the illegal shape is a no-op, never a book change.
fn step(books: Books, kind: u8, id: i32, hit: Option<Key>) -> (Books, bool) {
    match kind {
        POINTER_PRESS => (lane_press(books, hit), true),
        POINTER_RELEASE => (lane_release(books), true),
        TOUCH_DOWN => {
            let (touch, reaches) = touch_lane(books.touch, id, true);
            let after = Books { touch, ..books };
            (
                if reaches {
                    lane_press(after, hit)
                } else {
                    after
                },
                reaches,
            )
        }
        TOUCH_UP => {
            let (touch, reaches) = touch_lane(books.touch, id, false);
            let after = Books { touch, ..books };
            (if reaches { lane_release(after) } else { after }, reaches)
        }
        KEY_DOWN => {
            let mut after = books;
            if !after.target_held {
                after.target_held = true;
            }
            (after, false)
        }
        KEY_UP => {
            let mut after = books;
            if after.target_held {
                after.target_held = false;
            }
            (after, false)
        }
        _ => unreachable!("the kind tag is bounded by KINDS"),
    }
}

/// The reach law, a Down over the WHOLE id space (every adoption
/// book against every finger id): the book after is the adoption
/// law's own answer, the press reaches the lane exactly as the
/// adopted finger after the adoption, a second finger neither steals
/// nor reaches, and the empty book adopts and reaches.
#[kani::proof]
fn a_touch_down_reaches_the_lane_only_as_the_adopted_finger() {
    let book: Option<i32> = kani::any();
    let id: i32 = kani::any();
    let (after, reaches) = touch_lane(book, id, true);
    assert_eq!(
        after,
        book.or(Some(id)),
        "the book after is the adoption law"
    );
    assert_eq!(
        reaches,
        after == Some(id),
        "the reach verdict reads the book after"
    );
    if let Some(other) = book
        && other != id
    {
        assert_eq!(after, book, "a second finger never steals the lane");
        assert!(!reaches, "a second finger never reaches the lane");
    }
    if book.is_none() {
        assert_eq!(after, Some(id), "the empty book adopts this finger");
        assert!(reaches, "the first finger presses the lane");
    }
}

/// The reach law, an Up over the WHOLE id space: the book after is
/// the adoption law's own answer, the release reaches the lane
/// exactly as the adopted finger before the lift, that lift frees
/// the book, and any other lift leaves the book whole.
#[kani::proof]
fn a_touch_up_reaches_the_lane_only_as_the_adopted_finger() {
    let book: Option<i32> = kani::any();
    let id: i32 = kani::any();
    let (after, reaches) = touch_lane(book, id, false);
    assert_eq!(
        after,
        if book == Some(id) { None } else { book },
        "the book after is the adoption law"
    );
    assert_eq!(
        reaches,
        book == Some(id),
        "the reach verdict reads the book before"
    );
    if reaches {
        assert_eq!(after, None, "the adopted finger's lift frees the book");
    } else {
        assert_eq!(after, book, "any other lift leaves the book whole");
    }
}

/// The local diamond (the Church-Rosser step) over the three wires:
/// for ANY state of the books and ANY two events of DIFFERENT wires,
/// if they do not both reach the shared lane the two orders leave
/// every book identical, and each event's reach verdict is the same
/// in both orders (a reach verdict reads the adoption book, which
/// only the touch wire writes). The pair that meets on the lane is
/// handed to the concrete cell below — the lane serializes it.
#[kani::proof]
fn the_cross_wire_diamond_leaves_every_book_identical() {
    let books = any_books();
    let first: u8 = kani::any();
    let second: u8 = kani::any();
    kani::assume(first < KINDS && second < KINDS);
    let id: i32 = kani::any();
    let first_hit = any_hit();
    let second_hit = any_hit();
    if wire(first) == wire(second) {
        return;
    }
    let (after_first, first_reaches) = step(books, first, id, first_hit);
    let (both_orders_a, second_reaches_again) = step(after_first, second, id, second_hit);
    let (after_second, second_reaches) = step(books, second, id, second_hit);
    let (both_orders_b, first_reaches_again) = step(after_second, first, id, first_hit);
    assert_eq!(
        first_reaches, first_reaches_again,
        "a reach verdict reads only the adoption book"
    );
    assert_eq!(
        second_reaches, second_reaches_again,
        "a reach verdict reads only the adoption book"
    );
    if first_reaches && second_reaches {
        // The shared lane serializes this pair by design.
        return;
    }
    assert_eq!(
        both_orders_a, both_orders_b,
        "cross-wire events that do not both reach the lane commute on every book"
    );
}

/// The named boundary: two presses that both reach the shared lane
/// are judged in the order the lane receives them. The pointer
/// pressing bubble a and the adopted finger pressing bubble b select
/// different bubbles in the two orders — one verdict, two surfaces,
/// the lane a single serialized stream. Pinned as a cell so no later
/// claim of lane confluence can stand.
#[kani::proof]
fn the_shared_lane_serializes_two_presses_by_design() {
    let empty = Books {
        touch: None,
        target_held: false,
        others_held: 0,
        carrying: false,
        selected: None,
    };
    let a = Some(Key::Char('a'));
    let b = Some(Key::Char('b'));
    let pointer_then_finger = lane_press(lane_press(empty, a), b);
    let finger_then_pointer = lane_press(lane_press(empty, b), a);
    assert_eq!(pointer_then_finger.selected, b, "the last press selects");
    assert_eq!(finger_then_pointer.selected, a, "the last press selects");
    assert_ne!(
        pointer_then_finger, finger_then_pointer,
        "the lane serializes: the order it judges is the order it receives"
    );
}
