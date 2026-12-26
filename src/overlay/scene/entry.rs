// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
//! The typed-entry lane — the strips' cells and geometry, the commit verdicts, the edit form and its pure judge.

use super::*;

/// One entry strip cell, px wide (one glyph plus its margins).
pub const STRIP_CELL_W: i32 = 36;
/// One entry strip cell, px tall (the pill's own height).
pub const STRIP_CELL_H: i32 = 30;
/// The gap between strip cells, px.
pub const STRIP_CELL_GAP: i32 = 4;
/// The cells per strip row (the strip's width is this many cells:
/// 8x36 + 7x4 = 316 px, wide enough for the three 96-px action
/// pills plus their gaps).
pub const STRIP_COLS: usize = 8;

/// Which strip stands open (the two typed-entry lanes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    /// The hex color strip: the cells # 0-9 a-f, the buffer capped
    /// at 7 (#rrggbb), the commit parsed by the store's own
    /// Rgb::parse — the format contract stays the file's.
    Hex,
    /// The session-name strip: the cells a-z 0-9 space, the buffer
    /// capped at the store's SESSION_NAME_MAX (24).
    Name,
}

/// The strip's cells, in click order (pure — the strip paints and
/// hit-tests this list).
pub fn entry_cells(kind: EntryKind) -> Vec<char> {
    match kind {
        EntryKind::Hex => {
            let mut cells = vec!['#'];
            cells.extend('0'..='9');
            cells.extend('a'..='f');
            cells
        }
        EntryKind::Name => {
            let mut cells: Vec<char> = ('a'..='z').collect();
            cells.extend('0'..='9');
            cells.push(' ');
            cells
        }
    }
}

/// The buffer cap per lane (the store's own laws: 7 for the color
/// (#rrggbb), SESSION_NAME_MAX for the name).
pub fn entry_cap(kind: EntryKind) -> usize {
    match kind {
        EntryKind::Hex => 7,
        EntryKind::Name => crate::settings::SESSION_NAME_MAX,
    }
}

/// The strip's whole painted surface: the field's box, the cell
/// boxes (with the char each paints), and the three action pills.
/// Owned rects — the paint and the hit-test read the same build.
#[derive(Debug, Clone, PartialEq)]
pub struct StripSurface {
    /// The whole strip's bounds — field, grid and pills as one box
    /// (the input region's claim while the strip stands,
    /// night-cybercryo-2).
    pub bounds: (i32, i32, i32, i32),
    /// The field: the buffer's (or the verdict's) word box.
    pub field: (i32, i32, i32, i32),
    /// The cells: (box, char) in click order.
    pub cells: Vec<((i32, i32, i32, i32), char)>,
    /// The action pills: ok / del / exit, left to right.
    pub actions: [(i32, i32, i32, i32); 3],
}

/// Build the strip's surface for one entry kind: the field on top,
/// the cell grid below it, the three action pills at the bottom.
/// The placement is the menu stack's own law — below the console
/// when the output has room, flipped above it when it does not,
/// clamped at the output's edges — so the strip follows the parked
/// console the same way every pill stack does.
pub fn strip_surface(
    console: (i32, i32),
    size: i32,
    width: i32,
    height: i32,
    kind: EntryKind,
) -> StripSurface {
    let cells = entry_cells(kind);
    let rows = cells.len().div_ceil(STRIP_COLS);
    let grid_w = (STRIP_COLS as i32 * STRIP_CELL_W) + ((STRIP_COLS as i32 - 1) * STRIP_CELL_GAP);
    let actions_w = 3 * MENU_PILL_W + 2 * MENU_PILL_GAP;
    let surface_w = grid_w.max(actions_w);
    let field_h = MENU_PILL_H;
    let stack = field_h
        + MENU_PILL_GAP
        + (rows as i32 * STRIP_CELL_H)
        + ((rows as i32 - 1).max(0) * STRIP_CELL_GAP)
        + MENU_PILL_GAP
        + MENU_PILL_H;
    let x = (console.0 + size - surface_w).clamp(0, (width - surface_w).max(0));
    let below = console.1 + size + MENU_PILL_GAP;
    let y = if height - below >= stack {
        below
    } else {
        (console.1 - MENU_PILL_GAP - stack).max(0)
    };
    let field = (x, y, surface_w, field_h);
    let mut cell_rects = Vec::with_capacity(cells.len());
    for (i, ch) in cells.iter().enumerate() {
        let row = i / STRIP_COLS;
        let col = (i % STRIP_COLS) as i32;
        let cx = x + col * (STRIP_CELL_W + STRIP_CELL_GAP);
        let cy = y + field_h + MENU_PILL_GAP + (row as i32 * (STRIP_CELL_H + STRIP_CELL_GAP));
        cell_rects.push(((cx, cy, STRIP_CELL_W, STRIP_CELL_H), *ch));
    }
    let actions_y = y + stack - MENU_PILL_H;
    let mut actions = [(0, 0, 0, 0); 3];
    for (pill, ax) in actions
        .iter_mut()
        .zip((0..3).map(|i| x + i * (MENU_PILL_W + MENU_PILL_GAP)))
    {
        *pill = (ax, actions_y, MENU_PILL_W, MENU_PILL_H);
    }
    StripSurface {
        bounds: (x, y, surface_w, stack),
        field,
        cells: cell_rects,
        actions,
    }
}

/// The add lane's placement, PURE over the live bubbles (the
/// deferred lanes gone live): the output's center, cascading one
/// step (size + 8) down-right per bubble already parked at the
/// candidate place — the owner drags it home, the carry law —
/// clamped to the output's edges.
pub fn spawn_position(
    bubbles: &[crate::config::Bubble],
    width: i32,
    height: i32,
    size: i32,
) -> (i32, i32) {
    let step = size + 8;
    let mut x = (width - size) / 2;
    let mut y = (height - size) / 2;
    let mut cascade = 0;
    while bubbles.iter().any(|b| b.x == x && b.y == y) && cascade < bubbles.len() {
        x = (x + step).min((width - size).max(0));
        y = (y + step).min((height - size).max(0));
        cascade += 1;
    }
    (x, y)
}

/// The typed-entry state the scene carries while a strip stands
/// open: the kind, the buffer, and the verdict word (None while the
/// field paints the buffer; Some while it names the refusal — the
/// owner's own words, cleared by the next cell press).
#[derive(Debug, Clone, PartialEq)]
pub struct EntryState {
    /// Which strip is open.
    pub kind: EntryKind,
    /// The typed text so far.
    pub buffer: String,
    /// The refusal word the field paints (None = the buffer).
    pub verdict: Option<String>,
}

impl EntryState {
    /// A fresh, empty strip of one kind.
    pub fn new(kind: EntryKind) -> Self {
        Self {
            kind,
            buffer: String::new(),
            verdict: None,
        }
    }

    /// One cell press: the verdict clears (a new stroke answers a
    /// stale refusal), the char lands under the lane's cap. A cell
    /// past the cap is the no-op the cap names (the field keeps
    /// painting the buffer; the strip never crashes on input — the
    /// owner's law).
    pub fn press(&mut self, ch: char) {
        self.verdict = None;
        if self.buffer.chars().count() < entry_cap(self.kind) {
            self.buffer.push(ch);
        }
    }

    /// The backspace: the verdict clears, the last char lifts.
    pub fn backspace(&mut self) {
        self.verdict = None;
        self.buffer.pop();
    }

    /// The field's word: the verdict when one stands, else the
    /// buffer (an empty buffer paints the placeholder that names
    /// the lane's format).
    pub fn field_word(&self) -> &str {
        if let Some(word) = &self.verdict {
            return word;
        }
        match self.buffer.as_str() {
            "" => match self.kind {
                EntryKind::Hex => "#rrggbb",
                EntryKind::Name => "session name",
            },
            other => other,
        }
    }
}

/// The verdict words (the owner's own message, verbatim — the
/// words the field paints).
pub mod verdicts {
    /// The wrong color format (the owner's exact words).
    pub const WRONG_FORMAT: &str = "wrong format colors";
    /// The ten-slot law, refused politely.
    pub const SLOTS_FULL: &str = "slots full remove one";
    /// The name band.
    pub const NAME_BAND: &str = "name is 1..=24 chars";
    /// The session-slot law.
    pub const SESSIONS_FULL: &str = "sessions full delete 1";
}

/// The commit's own verdict — PURE over the buffer and the store's
/// laws (the repo's own discipline: the decision pinned, the
/// orchestration thin). The strip's ok action matches on this.
#[derive(Debug, Clone, PartialEq)]
pub enum CommitVerdict {
    /// The refusal word: the field paints it, the strip stays open
    /// (no crash — the owner's law, the indicator on the input
    /// field).
    Refuse(&'static str),
    /// The hex commit: apply the color realtime; push the saved
    /// slot when there is room (a full ten with a NEW color still
    /// applies, and the verdict names the slot law while it stays).
    ApplyHex {
        color: crate::config::Rgb,
        push_slot: bool,
        stay_open: Option<&'static str>,
    },
    /// The name commit: save (or re-save) this session name.
    SaveSession { name: String },
}

/// The commit's whole law, pure over the typed buffer: the store's
/// own judges (Rgb::parse's format contract, the name band, the
/// ten-slot ceilings) — the same grammar the file carries, the
/// same words the field paints.
pub fn entry_commit(
    kind: EntryKind,
    buffer: &str,
    colors: &[crate::config::Rgb],
    sessions: &[crate::settings::Session],
) -> CommitVerdict {
    match kind {
        EntryKind::Hex => match crate::config::Rgb::parse(buffer) {
            // The owner's contract, verbatim: a wrong color code
            // format rejects with "wrong format colors" — the store's
            // own Rgb::parse is the judge (the # required, exactly six
            // hex digits; "#ffff" is a refusal, never a crash).
            Err(_) => CommitVerdict::Refuse(verdicts::WRONG_FORMAT),
            Ok(color) => {
                // The saved slots: at most ten (the owner's law —
                // full means one removed first); a color already
                // saved needs no second slot.
                if colors.contains(&color) {
                    CommitVerdict::ApplyHex {
                        color,
                        push_slot: false,
                        stay_open: None,
                    }
                } else if colors.len() >= crate::settings::COLOR_SLOTS_MAX {
                    // Full: the color still applies (realtime), the
                    // verdict names the slot law while the strip
                    // stays open.
                    CommitVerdict::ApplyHex {
                        color,
                        push_slot: false,
                        stay_open: Some(verdicts::SLOTS_FULL),
                    }
                } else {
                    CommitVerdict::ApplyHex {
                        color,
                        push_slot: true,
                        stay_open: None,
                    }
                }
            }
        },
        EntryKind::Name => {
            // The name laws: 1..=24 chars (the store's own band),
            // not all spaces; a same-named session's layout updates
            // in place (the re-save), ten slots the ceiling (a slot
            // freed first, the refusal names it).
            let trimmed = buffer.trim();
            let len = buffer.chars().count();
            if trimmed.is_empty() || len == 0 || len > crate::settings::SESSION_NAME_MAX {
                return CommitVerdict::Refuse(verdicts::NAME_BAND);
            }
            let full = sessions.len() >= crate::settings::SESSION_SLOTS_MAX
                && !sessions.iter().any(|s| s.name == trimmed);
            if full {
                return CommitVerdict::Refuse(verdicts::SESSIONS_FULL);
            }
            CommitVerdict::SaveSession {
                name: trimmed.to_string(),
            }
        }
    }
}

// =============================================================================
// The oxyzenQ-77ADC edit form (night-cybergym-7, the owner's redesign)
// =============================================================================
//
// The owner's contract, verbatim: the edit-key rows and the
// 3-second settle retired with the manager-era lane; the edit
// section is a FORM now — "bubble-to-edit-no: 1" (which bubble the
// change aims at), "current-key-use: a" (the readonly indicator,
// updating realtime as the number is typed), and "change-key-to: v"
// (the new key) — with a CONFIRM button that judges on the click,
// realtime, no delay to wait out. The verdicts wear their own
// colors (the owner's two-color law): an invalid input blinks the
// field RED, a key another bubble already owns blinks it YELLOW
// (the collision), and a correct confirm applies silently —
// "when the input is right, nothing — just fine realtime work". The
// blink stands until a correct confirm resolves it ("the blink goes
// away once I enter a correct input"), and the verbose lane prints
// the same words the blink rides.

/// The refusal blink's cadence, whole milliseconds (the blip's own
/// pace, ~2.5 Hz — the eye catches it, the repaint stays cheap).
pub const EDIT_BLINK_MS: u64 = 400;
/// The key field's hard cap (the longest legal word is five
/// letters; a runaway buffer is a runaway typo, refused at the
/// confirm like any other stranger).
pub const EDIT_BUFFER_CAP: usize = 8;
/// The number field's cap (two digits — the 50-bubble ceiling never
/// needs a third).
pub const EDIT_NUMBER_CAP: usize = 2;

/// The form's fields — which one the keyboard feeds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditField {
    /// bubble-to-edit-no: the number being typed.
    No,
    /// change-key-to: the key being typed.
    Key,
}

/// The standing refusal's color (the owner's two-verdict law).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditBlink {
    /// The invalid input — the red blip.
    Red,
    /// The taken key (the collision) — the yellow blip.
    Yellow,
}

/// The standing refusal on one field: the color the blip paints and
/// the word the verbose lane prints.
#[derive(Debug, Clone, PartialEq)]
pub struct EditRefusal {
    /// The field the refusal stands on.
    pub field: EditField,
    /// The blip's color.
    pub blink: EditBlink,
    /// The verbose word (the terminal prints what the blip rides).
    pub word: String,
}

/// The live form state the scene carries while a field stands
/// focused (the player's key lane hands every domain key here).
#[derive(Debug, Clone, PartialEq)]
pub struct EditForm {
    /// The focused field — the one the keyboard feeds.
    pub focus: EditField,
    /// The number field's typed digits ("" = the placeholder's own
    /// default, bubble 1).
    pub no_buffer: String,
    /// The key field's typed word ("" = the placeholder "v").
    pub key_buffer: String,
    /// The standing refusal (the blip rides until a correct confirm
    /// resolves it); None while no verdict stands.
    pub refusal: Option<EditRefusal>,
    /// The blink's phase — the tick flips it while a refusal stands.
    pub blink_on: bool,
    /// The blink's last flip (the cadence clock).
    pub blink_last_flip: std::time::Instant,
}

impl EditForm {
    /// Focus a field: the form is ONE state — the buffers and any
    /// standing refusal carry across the field switch (switching
    /// fields is not a new answer). A first focus starts fresh.
    pub(super) fn focus(field: EditField, previous: Option<Self>) -> Self {
        if let Some(mut form) = previous {
            form.focus = field;
            return form;
        }
        let now = std::time::Instant::now();
        Self {
            focus: field,
            no_buffer: String::new(),
            key_buffer: String::new(),
            refusal: None,
            blink_on: false,
            blink_last_flip: now,
        }
    }
}

/// The confirm's verdict — PURE over the form's buffers and the
/// layout (the decision pinned, the orchestration thin).
#[derive(Debug, Clone, PartialEq)]
pub enum ConfirmVerdict {
    /// The number field names no live bubble — the red blip rides
    /// the number field.
    BadNumber(String),
    /// The key field names no domain key — the red blip rides the
    /// key field.
    InvalidKey(String),
    /// The key field names a key another bubble already owns — the
    /// yellow blip (the collision's own color).
    Collision(String),
    /// The key field names the target's own key — the correct input
    /// that was already correct: nothing changes, the blink
    /// clears, the verbose lane still names it.
    SameKey(String),
    /// The rebind: bubble no. `no`'s key becomes `to`, live.
    Bind { no: usize, to: crate::keys::Key },
}

/// The confirm's whole judge, PURE (the tests pin every law): the
/// number field names a live bubble (the empty buffer rides the
/// placeholder's own default, bubble 1), the key field names one of
/// the 50-key domain's spellings — a single character or an arrow's
/// word — and the key it names must be free. Every refusal word is
/// the word the verbose lane prints and the blip rides.
pub fn edit_confirm_judge(
    no_buffer: &str,
    key_buffer: &str,
    bubble_keys: &[crate::keys::Key],
) -> ConfirmVerdict {
    if bubble_keys.is_empty() {
        return ConfirmVerdict::BadNumber("no bubble stands — add one first".to_string());
    }
    let typed_no = no_buffer.trim();
    let no = if typed_no.is_empty() {
        1
    } else {
        match typed_no.parse::<usize>() {
            Ok(no) => no,
            Err(_) => {
                return ConfirmVerdict::BadNumber(format!(
                    "`{typed_no}` is not a bubble number — 1..={}",
                    bubble_keys.len()
                ));
            }
        }
    };
    if no < 1 || no > bubble_keys.len() {
        return ConfirmVerdict::BadNumber(format!(
            "bubble no. {no} does not stand — the layout holds 1..={}",
            bubble_keys.len()
        ));
    }
    let target = bubble_keys[no - 1];
    let typed = key_buffer.trim();
    if typed.is_empty() {
        return ConfirmVerdict::InvalidKey("the key field is empty — type the new key".to_string());
    }
    let key = match crate::keys::Key::parse(typed) {
        Ok(key) => key,
        Err(_) => {
            return ConfirmVerdict::InvalidKey(format!(
                "`{typed}` is not a key — a..z, 0..9, the no-shift symbols, or \
                 up | down | left | right"
            ));
        }
    };
    if key == target {
        return ConfirmVerdict::SameKey(format!("bubble no. {no} already answers to '{target}'"));
    }
    if bubble_keys.contains(&key) {
        return ConfirmVerdict::Collision(format!(
            "key '{key}' already owns a bubble — pick a free key"
        ));
    }
    ConfirmVerdict::Bind { no, to: key }
}
