// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
//! The window's own keyboard — the shared virtual-keyboard grammar every typed lane rides
//! (night-cybercryo-2, the owner's new simple layout; night-cybercryo-21's arm / judge / commit flow): the grid's cells, the block's
//! lines, the lanes' grammars and caps.

use super::sheet_lines::{Line, cell_w};
use super::*;

// ── the shared virtual-keyboard grammar (night-cybercryo-2) ──────
//
// The owner's new simple layout, verbatim: every typed lane rides
// the SAME block — a guide comment naming the flow, the input
// field "your input: x" (click to focus; a physical key
// never lands in it unless the cursor stands inside the window —
// the independence law), the always-visible cell grid (letters,
// digits, symbols, the arrows — "already there before it
// is clicked", never a pop-up), the debug indicator ("none all
// fine" / the refusal's own word, judging LIVE on every stroke
// since night-cybercryo-21), and the lane's verbs. The guide is
// one to three comment lines (night-cybermaster-5: the owner's
// second and third where a lane has more steps to name — the
// color lane's arm verb rides its own line). The glyph lane
// is the STRICT grammar: only what the lane's cells carry can
// land (a..z 0..9 the symbols and the four arrows for the keys
// lane, the same without the arrows for the session lane; # a-f
// 0-9 for the color lane), so a "$" typed on the physical row
// never enters the buffer. The space is NOT a cell anywhere
// (night-kafein-1, the owner's law: "total remove support key
// space") — the keys domain refuses it, the filter refuses it,
// and the grid carries no button for it.
//
// night-cybercryo-21, the owner's corrected flow: the lane's ARM
// verb opens the keyboard (add-session / add-color; the keys
// lane's arm is the key-x row itself), the debug indicator judges
// the buffer as it is typed, and the COMMIT verb lands the change
// only when the indicator reads fine (confirm / save-session /
// save-color). The old verify button retired: the indicator IS
// the double-check now, live.

/// The letters row, a..z (the grid's first line).
pub(crate) const KEYBOARD_LETTERS: [char; 26] = [
    'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'p', 'q', 'r', 's',
    't', 'u', 'v', 'w', 'x', 'y', 'z',
];
/// The digits row (the owner's own sketch: "0 1 2 3 4 5 6 7 8 9
/// 10" — ten cells, 0 first; the sketch's trailing "10" COUNTS the
/// row, it names no eleventh key — the domain has no `10` spelling,
/// and the old table's duplicate `0` painted a second zero the eye
/// read as a stray. Fixed night-cybercryo-21).
pub(crate) const KEYBOARD_DIGITS: [char; 10] = ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9'];
/// The symbols row — the ten no-shift symbols, in the owner's own
/// order (` - = [ ] \\ ; ' , . /`), the keys domain's own set.
pub(crate) const KEYBOARD_SYMBOLS: [char; 10] =
    ['-', '=', '[', ']', '\\', ';', '\'', ',', '.', '/'];
/// The arrows row (night-cybercryo-21, the owner's "do not forget
/// the arrow left, up, down, right") — the keys lane's four word
/// cells, the same spellings a physical arrow stroke lands.
pub(crate) const KEYBOARD_ARROWS: [crate::keys::Arrow; 4] = [
    crate::keys::Arrow::Left,
    crate::keys::Arrow::Up,
    crate::keys::Arrow::Down,
    crate::keys::Arrow::Right,
];

/// Build the shared keyboard block onto the lines: the guide, the
/// field, the grid, the debug row, and the verbs. The lane names
/// the grammar (the cells the grid carries, the cap, the refusal
/// words); the guides and the verbs are the caller's own (one or
/// two guide lines, two or three verbs, in the caller's order).
/// Pure — the same law the keys, session and color lanes paint.
pub(super) fn kbd_block(
    lines: &mut Vec<Line>,
    view: &WindowView,
    lane: KbdLane,
    guides: &[&str],
    verbs: &[(&str, SheetAction)],
) {
    let kbd = view.kbd_form.as_ref().filter(|f| f.lane == lane);
    // The grammar's own cells and cap (the lane's law — the hex
    // lane carries the # a-f 0-9 cells, the other two the full
    // domain grammar).
    let (cells, cap) = kbd_cells_and_cap(lane);
    // The guide (the owner's comment lines, verbatim placement:
    // the block's own name, then the lane's flow).
    lines.push(Line::Label("// virtual keyboard".to_string()));
    for guide in guides {
        lines.push(Line::Label(guide.to_string()));
    }
    // The input field: the buffer the lane holds, the blink on a
    // standing refusal.
    let input_word = kbd
        .map(|f| f.buffer.clone())
        .filter(|buffer| !buffer.is_empty())
        .unwrap_or_default();
    let kbd_blink = |field: KbdField| {
        kbd.and_then(|f| {
            let (refused_field, blink) = f.refusal?;
            (refused_field == field && f.blink_on).then_some(blink)
        })
    };
    // night-cafe-4, the owner's rename: the field reads plainly —
    // "your input: b" while a buffer stands, "your input:" while
    // none does (the trailing space trimmed so the empty field's
    // box never pays for a ghost glyph). The old bracketed
    // "[your input is ..x]" wording retired whole.
    let input_field = format!("your input: {input_word}").trim_end().to_string();
    lines.push(Line::Row(vec![SheetCell {
        rect: (0, 0, cell_w(&input_field), SHEET_ROW_H),
        word: input_field,
        fill: None,
        dimmed: false,
        blink: kbd_blink(KbdField::Input),
        active: false,
        action: SheetAction::FocusKbdInput,
    }]));
    // The grid: whole and always visible (never a pop-up), the
    // keys lane's four arrows after the char cells (their words,
    // the physical stroke's own). No space button rides any lane
    // (night-kafein-1).
    let mut row_cells: Vec<SheetCell> = Vec::with_capacity(cells.len());
    for ch in cells {
        let word = ch.to_string();
        row_cells.push(SheetCell {
            rect: (0, 0, cell_w(&word), SHEET_ROW_H),
            word,
            fill: None,
            dimmed: false,
            blink: None,
            active: false,
            action: SheetAction::KbdPress(ch),
        });
    }
    if lane == KbdLane::Keys {
        for arrow in KEYBOARD_ARROWS {
            let word = arrow.as_str().to_string();
            row_cells.push(SheetCell {
                rect: (0, 0, cell_w(&word), SHEET_ROW_H),
                word,
                fill: None,
                dimmed: false,
                blink: None,
                active: false,
                action: SheetAction::KbdPressArrow(arrow),
            });
        }
    }
    lines.push(Line::Row(row_cells));
    // The debug indicator (night-cybercryo-21: the LIVE judge's own
    // row — the refusal's word while one stands, "none all fine"
    // while none does; the word blinks the refusal's yellow on the
    // row itself, beside the field's own box).
    let debug_word = kbd
        .and_then(|f| f.refusal_word.clone())
        .unwrap_or_else(|| "none all fine".to_string());
    lines.push(Line::Debug(format!("debug: {debug_word}")));
    // The verbs: the caller's own row (confirm / del for the keys
    // lane; add-session / del-session / save-session; add-color /
    // del-color / save-color — the owner's order since
    // night-cybermaster-5), each dimming on the empty state
    // its own law names — the commit verbs and the buffer eraser
    // on an empty buffer, the session and color deleters when
    // there is nothing to delete (no typed buffer AND no active
    // estate), the arm verbs never.
    let typed = kbd.is_some_and(|f| !f.buffer.is_empty());
    let verb_cells: Vec<SheetCell> = verbs
        .iter()
        .map(|(word, action)| {
            let dimmed = match action {
                SheetAction::KbdConfirm | SheetAction::SaveSession | SheetAction::SaveColors => {
                    !typed
                }
                SheetAction::KbdDel => !typed,
                SheetAction::DelSession => !typed && view.active_session.is_none(),
                SheetAction::DropColor => !typed && view.colors.len() <= 1,
                _ => false,
            };
            SheetCell {
                rect: (0, 0, cell_w(word), SHEET_ROW_H),
                word: word.to_string(),
                fill: None,
                dimmed,
                blink: None,
                active: false,
                action: action.clone(),
            }
        })
        .collect();
    lines.push(Line::Row(verb_cells));
    let _ = cap;
}

/// The lane's own grid cells and buffer cap — the grammar each
/// typed lane admits. Keys and session lanes ride the full domain
/// grammar (a..z, 0..9, the ten symbols — NO space, the owner's
/// night-kafein-1 law); the color lane rides the hex grammar (#,
/// a-f, 0-9). Pure; the tests pin every lane's cells and cap
/// against this one law.
pub(crate) fn kbd_cells_and_cap(lane: KbdLane) -> (Vec<char>, usize) {
    match lane {
        KbdLane::Keys => {
            let mut cells: Vec<char> = KEYBOARD_LETTERS.to_vec();
            cells.extend(KEYBOARD_DIGITS);
            cells.extend(KEYBOARD_SYMBOLS);
            (cells, EDIT_BUFFER_CAP)
        }
        KbdLane::Session => {
            let mut cells: Vec<char> = KEYBOARD_LETTERS.to_vec();
            cells.extend(KEYBOARD_DIGITS);
            cells.extend(KEYBOARD_SYMBOLS);
            (cells, crate::settings::SESSION_NAME_MAX)
        }
        KbdLane::Color => {
            let mut cells = vec!['#'];
            cells.extend('a'..='f');
            cells.extend(KEYBOARD_DIGITS);
            (cells, 7)
        }
    }
}
