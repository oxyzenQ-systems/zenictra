// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
//! The window's own keyboard — the typed lanes' shared form and judges, the add lane's spawn placement.

use super::*;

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

// =============================================================================
// The window's own keyboard (night-cybercryo-2, the owner's redesign)
// =============================================================================
//
// The owner's contract, verbatim: the typed-entry strips retire —
// "key-x is not just an indicator but indicator + button that can be
// clicked, and the virtual keyboard is already always there below
// it, ready to use, not popping up on demand". Every typed lane
// (the keys page, the session page, the color page) rides the SAME
// grammar: a guide comment, the input field ("[your input is ..b]"),
// the always-visible cell grid (the strict glyph law — only what
// the lane's cells carry can land, so a "$" on the physical row
// never enters), the debug indicator ("none all fine" / the
// refusal's own word), and the two verbs. The physical keyboard
// feeds the SAME buffer while the cursor stands inside the window
// (the independence law: outside it, the apps below own the keys).

/// Which typed lane the keyboard serves (night-cybercryo-2): the
/// keys page (the rebind), the session page (the save), or the
/// color page (the hex).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KbdLane {
    /// The keys lane: the buffer names the new key for the
    /// selected row (a..z, 0..9, the symbols — one glyph, or an
    /// arrow's word from the physical keyboard).
    Keys,
    /// The session lane: the buffer names the session to save
    /// (the full grammar, the space NOT included — the owner's
    /// night-kafein-1 law: the grid carries no space cell, so a
    /// name is one word of letters, digits, and symbols).
    Session,
    /// The color lane: the buffer names the custom color (# plus
    /// the hex digits, "#rrggbb", the format contract the store's
    /// own Rgb::parse judges).
    Color,
}

/// The form's one field — the input field (the single field the
/// shared grammar carries; the enum keeps the refusal law's shape).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KbdField {
    /// The input field — the buffer's own home.
    Input,
}

/// The standing refusal's color — ONE color since
/// night-cybercryo-21 (the owner's law: "indicator kalo salah
/// input itu blink yellow"): every wrong input blinks the same
/// muted yellow, the invalid key and the taken key alike. The
/// two-color pair (red the invalid, yellow the taken) retired with
/// the round; the enum keeps the field's shape so the view, the
/// paint and the pins read one named color.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditBlink {
    /// The wrong input — the yellow blip.
    Yellow,
}

/// The refusal blink's cadence, whole milliseconds (the blip's own
/// pace, ~2.5 Hz — the eye catches it, the repaint stays cheap).
pub const EDIT_BLINK_MS: u64 = 400;
/// The keyboard buffer's hard cap (the keys lane: the longest
/// legal word is five letters; the session and color lanes carry
/// their own caps from the store — the tests pin each lane's own).
pub const EDIT_BUFFER_CAP: usize = 8;

/// The standing refusal on the field: the color the blip paints and
/// the word the debug indicator prints.
#[derive(Debug, Clone, PartialEq)]
pub struct KbdRefusal {
    /// The field the refusal stands on.
    pub field: KbdField,
    /// The blip's color (the one yellow since night-cybercryo-21).
    pub blink: EditBlink,
    /// The verbose word (the terminal prints what the blip rides).
    pub word: String,
}

/// The live keyboard state the scene carries while a lane holds a
/// typed buffer (the player's key lane hands every domain key into
/// it while the cursor stands inside the window).
#[derive(Debug, Clone, PartialEq)]
pub struct KbdForm {
    /// The lane whose buffer this form carries.
    pub lane: KbdLane,
    /// The typed buffer ("" paints the bare placeholder).
    pub buffer: String,
    /// The standing refusal (the blip rides until a clean commit
    /// resolves it); None while no verdict stands.
    pub refusal: Option<KbdRefusal>,
    /// The blink's phase — the tick flips it while a refusal stands.
    pub blink_on: bool,
    /// The blink's last flip (the cadence clock).
    pub blink_last_flip: std::time::Instant,
}

impl KbdForm {
    /// A fresh, empty form of one lane.
    pub fn new(lane: KbdLane) -> Self {
        let now = std::time::Instant::now();
        Self {
            lane,
            buffer: String::new(),
            refusal: None,
            blink_on: false,
            blink_last_flip: now,
        }
    }

    /// The lane's own buffer cap (the store's laws: 24 for a
    /// session name, 7 for the color, the keys lane's own 8).
    pub fn cap(&self) -> usize {
        match self.lane {
            KbdLane::Keys => EDIT_BUFFER_CAP,
            KbdLane::Session => crate::settings::SESSION_NAME_MAX,
            KbdLane::Color => 7,
        }
    }

    /// One glyph press — the STRICT grammar's gate: the char lands
    /// only if the lane's own cells carry it (the owner's filter
    /// law: "if the user inputs via physical keyboard a value like
    /// `$` it never enters, because it is filtered to only the
    /// no-shift symbols"). A cell past the cap is the no-op the cap
    /// names (the strip never crashes on input — the owner's law).
    pub fn press(&mut self, ch: char) {
        self.refusal = None;
        let (cells, _) = kbd_cells_and_cap(self.lane);
        if cells.contains(&ch) && self.buffer.chars().count() < self.cap() {
            self.buffer.push(ch);
        }
    }

    /// The del button (the owner's wrong-input eraser): the buffer
    /// empties WHOLE — one press, one clean slate, the refusal
    /// clearing with it ("delete if wrong input").
    pub fn clear(&mut self) {
        self.buffer.clear();
        self.refusal = None;
    }

    /// Stand a refusal on the field (night-cybercryo-21): the word
    /// the debug indicator paints and the one yellow the blip
    /// wears, whatever the verdict kind. The buffer keeps its word
    /// (the eye reads what it typed); only a clean verdict clears it.
    pub fn refuse(&mut self, word: String) {
        self.refusal = Some(KbdRefusal {
            field: KbdField::Input,
            blink: EditBlink::Yellow,
            word,
        });
    }

    /// The arrow word landing whole (night-cybercryo-21): the keys
    /// lane's buffer BECOMES the arrow's spelling (no word contains
    /// an arrow; the buffer IS the word) — the virtual arrow cells
    /// and the physical stroke ride the same law.
    pub fn press_arrow(&mut self, arrow: crate::keys::Arrow) {
        if self.lane != KbdLane::Keys {
            return;
        }
        self.refusal = None;
        self.buffer = arrow.as_str().to_string();
    }
}

/// The commit verdicts' refusal words (the owner's own messages,
/// verbatim where the owner spelled them).
pub mod verdicts {
    /// The wrong color format (the owner's exact words).
    pub const WRONG_FORMAT: &str = "wrong format colors";
    /// The color-slot law, refused politely.
    pub const SLOTS_FULL: &str = "slots full remove one";
    /// The name band.
    pub const NAME_BAND: &str = "name is 1..=24 chars";
    /// The session-slot law.
    pub const SESSIONS_FULL: &str = "sessions full delete 1";
    /// The duplicate session name (the owner's own words).
    pub const DUPLICATE_SESSION: &str = "duplicate name session found";
    /// The duplicate custom color (the owner's own words).
    pub const DUPLICATE_COLOR: &str = "duplicate colors";
}

/// The keys lane's confirm verdict — PURE over the buffer and the
/// layout (the decision pinned, the orchestration thin).
#[derive(Debug, Clone, PartialEq)]
pub enum KbdConfirmVerdict {
    /// The number field names no live bubble — the red blip rides
    /// the field (the selected row stands out of range).
    BadNumber(String),
    /// The buffer names no domain key — the red blip.
    InvalidKey(String),
    /// The buffer names a key another bubble already owns — the
    /// yellow blip, in the owner's own words: "b is already use
    /// for key-2" (the row that owns it named).
    Collision(String),
    /// The buffer names the target's own key — the correct input
    /// that was already correct: nothing changes on the confirm,
    /// the indicator still names the row that owns it (the same
    /// word the collision wears — the selected row IS its owner).
    SameKey(String),
    /// The rebind: the selected row's key becomes `to`, live.
    Bind { no: usize, to: crate::keys::Key },
}

/// The keys lane's whole judge, PURE (the tests pin every law):
/// the selected row must stand (a live bubble), and the buffer
/// must name one of the 50-key domain's spellings — a single
/// character or an arrow's word — and the key it names must be
/// free. Every refusal word is the word the verbose lane prints
/// and the blip rides.
pub fn kbd_confirm_judge(
    no: usize,
    buffer: &str,
    bubble_keys: &[crate::keys::Key],
) -> KbdConfirmVerdict {
    if bubble_keys.is_empty() {
        return KbdConfirmVerdict::BadNumber("no bubble stands — add one first".to_string());
    }
    if no < 1 || no > bubble_keys.len() {
        return KbdConfirmVerdict::BadNumber(format!(
            "row {no} does not stand (1..={})",
            bubble_keys.len()
        ));
    }
    let target = bubble_keys[no - 1];
    let typed = buffer.trim();
    if typed.is_empty() {
        return KbdConfirmVerdict::InvalidKey(
            "the input field is empty — type the new key".to_string(),
        );
    }
    let key = match crate::keys::Key::parse(typed) {
        Ok(key) => key,
        Err(_) => {
            return KbdConfirmVerdict::InvalidKey(format!("`{typed}` is not a domain key"));
        }
    };
    if key == target {
        return KbdConfirmVerdict::SameKey(already_use_word(key, no));
    }
    if let Some(index) = bubble_keys.iter().position(|k| *k == key) {
        return KbdConfirmVerdict::Collision(already_use_word(key, index + 1));
    }
    KbdConfirmVerdict::Bind { no, to: key }
}

/// The taken key's own word (night-cybercryo-21, the owner's
/// spelling, verbatim: "debug: b is already use for key-2") — the
/// key and the row that owns it. Pure.
#[must_use]
pub fn already_use_word(key: crate::keys::Key, row: usize) -> String {
    format!("{key} is already use for key-{row}")
}

/// The session lane's commit verdict — PURE over the buffer and
/// the store's sessions.
#[derive(Debug, Clone, PartialEq)]
pub enum SessionVerdict {
    /// The refusal word (the field paints it on the debug row).
    Refuse(&'static str),
    /// The save: the LIVE layout under the typed name (a
    /// same-named session re-saves in place — the owner's own law).
    Save { name: String },
}

/// The session lane's judge, PURE: the name band (1..=24 chars,
/// not all spaces), the duplicate law (the owner's redesign: a
/// same-named session REFUSES on the debug indicator now — "debug:
/// duplicate name session found" — the re-save lane retired with
/// the del-session verb owning the cleanup), and the slot law.
pub fn session_commit_judge(buffer: &str, sessions: &[crate::settings::Session]) -> SessionVerdict {
    let trimmed = buffer.trim();
    let len = buffer.chars().count();
    if trimmed.is_empty() || len == 0 || len > crate::settings::SESSION_NAME_MAX {
        return SessionVerdict::Refuse(verdicts::NAME_BAND);
    }
    if sessions.iter().any(|s| s.name == trimmed) {
        return SessionVerdict::Refuse(verdicts::DUPLICATE_SESSION);
    }
    if sessions.len() >= crate::settings::SESSION_SLOTS_MAX {
        return SessionVerdict::Refuse(verdicts::SESSIONS_FULL);
    }
    SessionVerdict::Save {
        name: trimmed.to_string(),
    }
}

/// The color lane's commit verdict — PURE over the buffer and the
/// saved slots.
#[derive(Debug, Clone, PartialEq)]
pub enum ColorVerdict {
    /// The refusal word (the debug indicator paints it).
    Refuse(&'static str),
    /// The apply: the color lands realtime, the slot saving when
    /// the law allows.
    Apply {
        color: crate::config::Rgb,
        push_slot: bool,
        refusal: Option<&'static str>,
    },
}

/// The color lane's judge, PURE: the store's own Rgb::parse is the
/// format contract (# required, exactly six hex digits — "#ffff" is
/// a refusal, never a crash), a saved duplicate refuses ("debug:
/// duplicate colors"), and a full slot list names the law while
/// the color still applies realtime.
pub fn color_commit_judge(buffer: &str, colors: &[crate::config::Rgb]) -> ColorVerdict {
    let Ok(color) = crate::config::Rgb::parse(buffer) else {
        return ColorVerdict::Refuse(verdicts::WRONG_FORMAT);
    };
    if colors.contains(&color) {
        return ColorVerdict::Refuse(verdicts::DUPLICATE_COLOR);
    }
    if colors.len() >= crate::settings::COLOR_SLOTS_MAX {
        return ColorVerdict::Apply {
            color,
            push_slot: false,
            refusal: Some(verdicts::SLOTS_FULL),
        };
    }
    ColorVerdict::Apply {
        color,
        push_slot: true,
        refusal: None,
    }
}
