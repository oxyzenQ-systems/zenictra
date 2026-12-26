// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
//! The window's own keyboard — the shared virtual-keyboard grammar every typed lane rides
//! (night-cybercryo-2, the owner's new simple layout): the grid's cells, the block's
//! lines, the lanes' grammars and caps.

use super::sheet_lines::{Line, cell_w};
use super::*;

// ── the shared virtual-keyboard grammar (night-cybercryo-2) ──────
//
// The owner's new simple layout, verbatim: every typed lane rides
// the SAME block — a guide comment naming the flow, the input
// field "[your input is ..x]" (click to focus; a physical key
// never lands in it unless the cursor stands inside the window —
// the independence law), the always-visible cell grid (letters,
// digits, symbols, space — "already there before it is clicked",
// never a pop-up), the debug indicator ("none all fine" / the
// collision's own word), the two verbs, and — keys lane only —
// the confirm button. The glyph lane is the STRICT grammar: only
// what the lane's cells carry can land (a..z 0..9 symbols for the
// keys and session lanes; # a-f 0-9 for the color lane), so a
// "$" typed on the physical row never enters the buffer.

/// The letters row, a..z (the grid's first line).
pub(crate) const KEYBOARD_LETTERS: [char; 26] = [
    'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'p', 'q', 'r', 's',
    't', 'u', 'v', 'w', 'x', 'y', 'z',
];
/// The digits row (the owner's own sketch, verbatim: "0 1 2 3 4 5
/// 6 7 8 9 10" — eleven cells, 0 first, the owner's naming).
pub(crate) const KEYBOARD_DIGITS: [char; 11] =
    ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9', '0'];
/// The symbols row — the ten no-shift symbols, in the owner's own
/// order (` - = [ ] \\ ; ' , . /`), the keys domain's own set.
pub(crate) const KEYBOARD_SYMBOLS: [char; 10] =
    ['-', '=', '[', ']', '\\', ';', '\'', ',', '.', '/'];

/// Build the shared keyboard block onto the lines: the guide, the
/// field, the grid, the debug row, and the two verbs. The lane
/// names the grammar (the cells the grid carries, the cap, the
/// refusal words); the verbs are the caller's own pair. Pure —
/// the same law the keys, session and color lanes paint.
#[allow(clippy::too_many_arguments)]
pub(super) fn kbd_block(
    lines: &mut Vec<Line>,
    view: &WindowView,
    lane: KbdLane,
    guide: &str,
    verb_word: &str,
    verb_action: SheetAction,
    del_verb: &str,
    del_action: SheetAction,
) {
    let kbd = view.kbd_form.as_ref().filter(|f| f.lane == lane);
    // The grammar's own cells and cap (the lane's law — the hex
    // lane carries the # a-f 0-9 cells, the other two the full
    // domain grammar).
    let (cells, cap) = kbd_cells_and_cap(lane);
    // The guide (the owner's comment line, verbatim placement).
    lines.push(Line::Label("# virtual keyboard".to_string()));
    lines.push(Line::Label(guide.to_string()));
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
    let input_field = format!("[your input is ..{input_word}]");
    lines.push(Line::Row(vec![SheetCell {
        rect: (0, 0, cell_w(&input_field), SHEET_ROW_H),
        word: input_field,
        fill: None,
        dimmed: false,
        blink: kbd_blink(KbdField::Input),
        action: SheetAction::FocusKbdInput,
    }]));
    // The grid: whole and always visible (never a pop-up), the
    // space button riding its own row.
    let mut row_cells: Vec<SheetCell> = Vec::with_capacity(cells.len());
    for ch in cells {
        let word = if ch == ' ' {
            "space".to_string()
        } else {
            ch.to_string()
        };
        row_cells.push(SheetCell {
            rect: (0, 0, cell_w(&word), SHEET_ROW_H),
            word,
            fill: None,
            dimmed: false,
            blink: None,
            action: SheetAction::KbdPress(ch),
        });
    }
    lines.push(Line::Row(row_cells));
    // The debug indicator: "none all fine" while nothing stands,
    // the refusal's own word while one does.
    let debug_word = kbd
        .and_then(|f| f.refusal_word.clone())
        .unwrap_or_else(|| "none all fine".to_string());
    lines.push(Line::Label(format!("debug: {debug_word}")));
    // The verbs: the caller's own pair (verify / del for the keys
    // lane, add-session / del-session, add-colors / del-colors) —
    // the second verb the lane's own delete (the session lane
    // deletes the active session, the color lane frees the active
    // slot), both dimming on an empty state their own law names.
    lines.push(Line::Row(vec![
        SheetCell {
            rect: (0, 0, cell_w(verb_word), SHEET_ROW_H),
            word: verb_word.to_string(),
            fill: None,
            dimmed: kbd.is_none_or(|f| f.buffer.is_empty()),
            blink: None,
            action: verb_action,
        },
        SheetCell {
            rect: (0, 0, cell_w(del_verb), SHEET_ROW_H),
            word: del_verb.to_string(),
            fill: None,
            dimmed: if del_action == SheetAction::KbdDel {
                kbd.is_none_or(|f| f.buffer.is_empty())
            } else {
                // The session lane's own dim law: no active session,
                // no delete. The color lane's: the default color
                // never drops.
                match del_action {
                    SheetAction::DelSession => view.active_session.is_none(),
                    SheetAction::DropColor => view.colors.len() <= 1,
                    _ => false,
                }
            },
            blink: None,
            action: del_action,
        },
    ]));
    // The keys lane alone carries the confirm button (the bind's
    // own judge); the session and color lanes commit on their own
    // verbs. The cap is the lane's own law (kept honest by the
    // builder's caller: the buffer never outgrows it).
    if lane == KbdLane::Keys {
        lines.push(Line::Row(vec![SheetCell {
            rect: (0, 0, cell_w("confirm"), SHEET_ROW_H),
            word: "confirm".to_string(),
            fill: None,
            dimmed: kbd.is_none_or(|f| f.buffer.is_empty()),
            blink: None,
            action: SheetAction::KbdConfirm,
        }]));
    }
    let _ = cap;
}

/// The lane's own grid cells and buffer cap — the grammar each
/// typed lane admits. Keys and session lanes ride the full domain
/// grammar (a..z, 0..9, the ten symbols, the space); the color
/// lane rides the hex grammar (#, a-f, 0-9). Pure; the tests pin
/// every lane's cells and cap against this one law.
pub(crate) fn kbd_cells_and_cap(lane: KbdLane) -> (Vec<char>, usize) {
    match lane {
        KbdLane::Keys => {
            let mut cells: Vec<char> = KEYBOARD_LETTERS.to_vec();
            cells.extend(KEYBOARD_DIGITS);
            cells.extend(KEYBOARD_SYMBOLS);
            cells.push(' ');
            (cells, EDIT_BUFFER_CAP)
        }
        KbdLane::Session => {
            let mut cells: Vec<char> = KEYBOARD_LETTERS.to_vec();
            cells.extend(KEYBOARD_DIGITS);
            cells.extend(KEYBOARD_SYMBOLS);
            cells.push(' ');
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
