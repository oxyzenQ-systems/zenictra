// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The whole-dispatch harness group's MODEL (night-frontier-Z17): the
//! books, the wires' event kinds, the read and write sets, and the
//! step — the dispatch's own order (pointer_button.rs) through the
//! product's own pure laws. The proofs ride this model in
//! kani_dispatch.rs; one concern one file, the 600-line cap's pure
//! split (the file's docstring carries the law and its scope).
//!
//! The arms the Z15 model already rode (the edit lane's Select,
//! Attach, Drop, the release's settle) are its documented law; the
//! play arms and the modal's cell writes are over-approximated: a
//! press the open window consumes may write the lane's books, its
//! own door and the pending toggle to ANY value (every real cell
//! action's writes are a subset), and the console's door toggles.

use crate::keys::Key;
use crate::overlay::pass_through::{echo_window_closes, echo_window_opens};
use crate::overlay::scene::{Press, echo_drop, modal_consumes, press_verdict, touch_lane};

/// The bubble identity the model rides: the first four letters, the
/// verdict's only input about a bubble.
pub(super) const HITS: u8 = 4;

pub(super) fn any_hit() -> Option<Key> {
    let index: u8 = kani::any();
    if index < HITS {
        Some(Key::Char((b'a' + index) as char))
    } else {
        None
    }
}

// ── The event kinds and their wires ──────────────────────────────────────

pub(super) const POINTER_LEFT_DOWN: u8 = 0;
pub(super) const POINTER_LEFT_UP: u8 = 1;
pub(super) const POINTER_RIGHT_DOWN: u8 = 2;
pub(super) const TOUCH_DOWN: u8 = 3;
pub(super) const TOUCH_UP: u8 = 4;
pub(super) const KEY_DOWN: u8 = 5;
pub(super) const KEY_UP: u8 = 6;
pub(super) const DRAIN_OPEN: u8 = 7;
pub(super) const DRAIN_CLOSE: u8 = 8;
pub(super) const MODE_FLIP: u8 = 9;
pub(super) const KINDS: u8 = 10;

/// The wire an event kind rides: 0 the pointer, 1 the touch, 2 the
/// keyboard, 3 the player's replay drain, 4 the player's mode flip.
pub(super) fn wire(kind: u8) -> u8 {
    match kind {
        POINTER_LEFT_DOWN | POINTER_LEFT_UP | POINTER_RIGHT_DOWN => 0,
        TOUCH_DOWN | TOUCH_UP => 1,
        KEY_DOWN | KEY_UP => 2,
        DRAIN_OPEN | DRAIN_CLOSE => 3,
        _ => 4,
    }
}

pub(super) fn is_left(kind: u8) -> bool {
    matches!(
        kind,
        POINTER_LEFT_DOWN | POINTER_LEFT_UP | TOUCH_DOWN | TOUCH_UP
    )
}

pub(super) fn is_down(kind: u8) -> bool {
    matches!(
        kind,
        POINTER_LEFT_DOWN | POINTER_RIGHT_DOWN | TOUCH_DOWN | KEY_DOWN
    )
}

// ── The books, their masks ────────────────────────────────────────────────

pub(super) const B_TOUCH: u16 = 1 << 0;
pub(super) const B_TARGET_HELD: u16 = 1 << 1;
pub(super) const B_OTHERS_HELD: u16 = 1 << 2;
pub(super) const B_CARRYING: u16 = 1 << 3;
pub(super) const B_SELECTED: u16 = 1 << 4;
pub(super) const B_PASS_THROUGH: u16 = 1 << 5;
pub(super) const B_ECHO_WINDOW: u16 = 1 << 6;
pub(super) const B_MENU_OPEN: u16 = 1 << 7;
pub(super) const B_EDIT_MODE: u16 = 1 << 8;
pub(super) const B_EDIT_PENDING: u16 = 1 << 9;
pub(super) const B_REPLAYING: u16 = 1 << 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Books {
    pub(super) touch: Option<i32>,
    pub(super) target_held: bool,
    pub(super) others_held: usize,
    pub(super) carrying: bool,
    pub(super) selected: Option<Key>,
    pub(super) pass_through: bool,
    pub(super) echo_window: Option<(u32, u32)>,
    pub(super) menu_open: bool,
    pub(super) edit_mode: bool,
    pub(super) edit_toggle_pending: bool,
    pub(super) replaying: bool,
}

pub(super) fn any_books() -> Books {
    let others_held: usize = kani::any();
    kani::assume(others_held <= 3);
    Books {
        touch: kani::any(),
        target_held: kani::any(),
        others_held,
        carrying: kani::any(),
        selected: any_hit(),
        pass_through: kani::any(),
        echo_window: match kani::any::<bool>() {
            true => Some((kani::any(), kani::any())),
            false => None,
        },
        menu_open: kani::any(),
        edit_mode: kani::any(),
        edit_toggle_pending: kani::any(),
        replaying: kani::any(),
    }
}

/// Every book outside `mask` identical between two states (the
/// write-faithfulness witness).
pub(super) fn unchanged_outside(before: Books, after: Books, mask: u16) -> bool {
    (mask & B_TOUCH != 0 || before.touch == after.touch)
        && (mask & B_TARGET_HELD != 0 || before.target_held == after.target_held)
        && (mask & B_OTHERS_HELD != 0 || before.others_held == after.others_held)
        && (mask & B_CARRYING != 0 || before.carrying == after.carrying)
        && (mask & B_SELECTED != 0 || before.selected == after.selected)
        && (mask & B_PASS_THROUGH != 0 || before.pass_through == after.pass_through)
        && (mask & B_ECHO_WINDOW != 0 || before.echo_window == after.echo_window)
        && (mask & B_MENU_OPEN != 0 || before.menu_open == after.menu_open)
        && (mask & B_EDIT_MODE != 0 || before.edit_mode == after.edit_mode)
        && (mask & B_EDIT_PENDING != 0 || before.edit_toggle_pending == after.edit_toggle_pending)
        && (mask & B_REPLAYING != 0 || before.replaying == after.replaying)
}

/// Every book inside `mask` equal between two states (the
/// read-faithfulness witness's premise).
pub(super) fn equal_on(a: Books, b: Books, mask: u16) -> bool {
    unchanged_outside(a, b, !mask & 0x7FF)
}

/// The read sets: the books an event's whole effect (its reach
/// verdict and what it writes) depends on. The button events read
/// the replay drain's books (the echo nets), the modal's door (the
/// consume law) and the mode (which arm answers); the touch events
/// also read the adoption book (their lane rule).
pub(super) fn reads(kind: u8) -> u16 {
    match kind {
        POINTER_LEFT_DOWN | POINTER_LEFT_UP => {
            B_PASS_THROUGH | B_ECHO_WINDOW | B_MENU_OPEN | B_EDIT_MODE
        }
        POINTER_RIGHT_DOWN => B_PASS_THROUGH | B_ECHO_WINDOW,
        TOUCH_DOWN | TOUCH_UP => {
            B_TOUCH | B_PASS_THROUGH | B_ECHO_WINDOW | B_MENU_OPEN | B_EDIT_MODE
        }
        DRAIN_CLOSE => B_ECHO_WINDOW,
        _ => 0,
    }
}

/// The write sets, over-approximated upward (every real write a
/// subset): a button press the open window consumes may write the
/// lane's books, the door and the pending toggle (the cell actions'
/// documented writes: a deletion clears a selection and a carry, the
/// float and save doors queue the toggle and close the window); the
/// edit lane's arms write the carry and the selection; the play arms
/// write `replaying` and, through the console's door, `menu_open`.
pub(super) fn writes(kind: u8) -> u16 {
    match kind {
        POINTER_LEFT_DOWN => B_CARRYING | B_SELECTED | B_MENU_OPEN | B_EDIT_PENDING | B_REPLAYING,
        POINTER_LEFT_UP => B_CARRYING | B_REPLAYING,
        POINTER_RIGHT_DOWN => B_EDIT_PENDING,
        TOUCH_DOWN => {
            B_TOUCH | B_CARRYING | B_SELECTED | B_MENU_OPEN | B_EDIT_PENDING | B_REPLAYING
        }
        TOUCH_UP => B_TOUCH | B_CARRYING | B_REPLAYING,
        KEY_DOWN | KEY_UP => B_TARGET_HELD,
        DRAIN_OPEN | DRAIN_CLOSE => B_PASS_THROUGH | B_ECHO_WINDOW,
        _ => B_EDIT_MODE | B_MENU_OPEN | B_EDIT_PENDING | B_REPLAYING,
    }
}

/// One event's own data, never a book: where the pointer stood
/// against the window's rects and the console, the kernel's stamp
/// on the button event, the bubble under it, the finger's id, the
/// player's clocks, and the over-approximated cell writes.
#[derive(Clone, Copy)]
pub(super) struct Event {
    pub(super) inside_menu: bool,
    pub(super) on_console: bool,
    pub(super) stamp_ms: u32,
    pub(super) hit: Option<Key>,
    pub(super) id: i32,
    pub(super) now_ms: u32,
    pub(super) right_fires: bool,
    pub(super) cell_selected: Option<Key>,
    pub(super) cell_carrying: bool,
    pub(super) cell_menu_open: bool,
    pub(super) cell_pending: bool,
    pub(super) flip_edit: bool,
}

pub(super) fn any_event() -> Event {
    Event {
        inside_menu: kani::any(),
        on_console: kani::any(),
        stamp_ms: kani::any(),
        hit: any_hit(),
        id: kani::any(),
        now_ms: kani::any(),
        right_fires: kani::any(),
        cell_selected: any_hit(),
        cell_carrying: kani::any(),
        cell_menu_open: kani::any(),
        cell_pending: kani::any(),
        flip_edit: kani::any(),
    }
}

// ── The arms (Z15's model, verbatim) ─────────────────────────────────────

/// One press reaching the shared lane: the product's own verdict
/// decides, and the arms move the books as the dispatch's edit lane
/// does.
pub(super) fn lane_press(books: Books, hit: Option<Key>) -> Books {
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
pub(super) fn lane_release(books: Books) -> Books {
    Books {
        carrying: false,
        ..books
    }
}

// ── The step ──────────────────────────────────────────────────────────────

/// One event of any wire against the books, through the product's
/// own laws, in the dispatch's own order (pointer_button.rs): the
/// echo nets first, the edit gesture's own wire, the modal's block,
/// then the arms by the mode. Answers the books after and whether
/// the event reached the bubble lane. The key wire rides the
/// player's legal-action discipline (evdev never double-downs).
pub(super) fn step(books: Books, kind: u8, ev: &Event) -> (Books, bool) {
    match kind {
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
        DRAIN_OPEN => {
            // The player's drain opens the pass-through window and
            // records the echo window around the synthetic press.
            let echo_window = Some(echo_window_opens(ev.now_ms));
            (
                Books {
                    pass_through: true,
                    echo_window,
                    ..books
                },
                false,
            )
        }
        DRAIN_CLOSE => {
            // The synthetic release: the window closes, the echo
            // window's far edge reaches past the release's stamp.
            let echo_window = match books.echo_window {
                Some(window) => Some(echo_window_closes(window, ev.now_ms)),
                None => None,
            };
            (
                Books {
                    pass_through: false,
                    echo_window,
                    ..books
                },
                false,
            )
        }
        MODE_FLIP => {
            // The player's flip (api.rs set_edit_mode): any live
            // gesture disarms, the mode follows the player's word,
            // the window closes.
            (
                Books {
                    replaying: false,
                    edit_mode: ev.flip_edit,
                    menu_open: false,
                    edit_toggle_pending: false,
                    ..books
                },
                false,
            )
        }
        POINTER_RIGHT_DOWN => {
            // The edit gesture's own wire: dropped by the echo nets
            // like every button event, never reaching the lane; the
            // pure cadence decides the pending toggle.
            if echo_drop(
                books.pass_through,
                books.echo_window,
                false,
                true,
                ev.stamp_ms,
            ) {
                return (books, false);
            }
            let mut after = books;
            if ev.right_fires {
                after.edit_toggle_pending = true;
            }
            (after, false)
        }
        _ => {
            // The left button's events, the pointer's and the adopted
            // finger's: the touch lane's rule first (the adoption
            // book), then the shared button lane.
            let (touch, reaches_as_finger) = match kind {
                TOUCH_DOWN => touch_lane(books.touch, ev.id, true),
                TOUCH_UP => touch_lane(books.touch, ev.id, false),
                _ => (books.touch, true),
            };
            let mut after = Books { touch, ..books };
            if !reaches_as_finger {
                return (after, false);
            }
            if echo_drop(
                after.pass_through,
                after.echo_window,
                is_left(kind),
                is_down(kind),
                ev.stamp_ms,
            ) {
                return (after, false);
            }
            if after.menu_open {
                // The open window disarms any live gesture on every
                // button event, and consumes an event inside its
                // rects. Only PRESSES resolve the menu (the
                // dispatch's own guard): a press's cell action
                // writes the books (the over-approximation named in
                // the module doc); a release inside the rects is
                // swallowed with no book moved (the window lane's
                // settles park the window's own books, outside this
                // model).
                after.replaying = false;
                if modal_consumes(after.menu_open, ev.inside_menu) {
                    if is_down(kind) {
                        after.selected = ev.cell_selected;
                        after.carrying = ev.cell_carrying;
                        after.menu_open = ev.cell_menu_open;
                        after.edit_toggle_pending = ev.cell_pending;
                    }
                    return (after, false);
                }
            }
            if after.edit_mode {
                let reached = if is_down(kind) {
                    lane_press(after, ev.hit)
                } else {
                    lane_release(after)
                };
                return (reached, true);
            }
            // The play arms: the console's door toggles the window;
            // a press elsewhere opens a recording; every release
            // closes it (the hand-off or the disarm).
            if is_down(kind) {
                if ev.on_console {
                    after.menu_open = !after.menu_open;
                } else {
                    after.replaying = true;
                }
            } else {
                after.replaying = false;
            }
            (after, false)
        }
    }
}

// ── The boundary cells' fixtures ──────────────────────────────────────

pub(super) fn quiet() -> Books {
    Books {
        touch: None,
        target_held: false,
        others_held: 0,
        carrying: false,
        selected: None,
        pass_through: false,
        echo_window: None,
        menu_open: false,
        edit_mode: true,
        edit_toggle_pending: false,
        replaying: false,
    }
}

pub(super) fn plain_event() -> Event {
    Event {
        inside_menu: false,
        on_console: false,
        stamp_ms: 1_000,
        hit: Some(Key::Char('a')),
        id: 7,
        now_ms: 1_000,
        right_fires: false,
        cell_selected: None,
        cell_carrying: false,
        cell_menu_open: false,
        cell_pending: false,
        flip_edit: false,
    }
}
