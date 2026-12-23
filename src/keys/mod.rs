// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The evdev keycode table — the 50-key domain (night-cybergym-3, the
//! owner's key law). One `Key` answers one physical key; the player
//! renders whatever the tap's filter admits, and this table is the
//! single source both sides share.
//!
//! # The domain (exactly 50 keys — the owner's 50-bubble ceiling)
//!
//! - the letters `a`..=`z` (26),
//! - the digits `1`..=`9` and `0` (the owner's "1 to 10" — ten keys,
//!   the evdev digit row),
//! - the ten no-shift symbols `- = [ ] \ ; ' , . /` (the symbols a US
//!   layout types without Shift — the owner's PUBG lane: "=" for the
//!   medkit reload, "-" for the mic mute),
//! - the four arrows, `up` `down` `left` `right` — REAL arrow keys
//!   (night-cybergym-3: the default movement pad is arrow-keyed, so
//!   an arrow bubble fires on the arrow key itself and injects its
//!   real arrow event; the letters stay free for the owner's binds).
//!
//! # What the domain refuses (the owner's design contract)
//!
//! shift, esc, F1-F10, prt sc, poweroff, delete, tab, capslock, ctrl,
//! fn, super/windows, alt, space, enter, backspace — none of them is
//! a bubble key, none of them reaches the player. The kernel filter
//! (`src/ebpf/filter.rs`) enforces the same set in-kernel; the two
//! tables cannot drift (the tests pin them against each other).
//!
//! # The evdev layout (linux/input-event-codes.h)
//!
//! Not one range — five islands: the digit row 2..=13, the top letter
//! row 16..=25 with `[` `]` at its right end, the home row 30..=40
//! carrying `;` and `'`, the bottom row 43..=53 carrying `\` `,` `.`
//! `/`, and the four arrow keys 103/105/106/108.

use std::fmt;

/// One of the four arrow keys — a first-class domain member, not a
/// letter in disguise (night-cybergym-3: the old default faked the
/// movement pad onto the WASD letters; the arrows are their own keys
/// now, and the letters belong to the owner).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Arrow {
    Up,
    Down,
    Left,
    Right,
}

impl Arrow {
    /// The file spelling (the same word the settings' inject lane
    /// uses — one grammar, one vocabulary).
    pub const fn as_str(self) -> &'static str {
        match self {
            Arrow::Up => "up",
            Arrow::Down => "down",
            Arrow::Left => "left",
            Arrow::Right => "right",
        }
    }

    /// Parse the file spelling.
    pub fn parse(text: &str) -> Result<Self, String> {
        match text {
            "up" => Ok(Arrow::Up),
            "down" => Ok(Arrow::Down),
            "left" => Ok(Arrow::Left),
            "right" => Ok(Arrow::Right),
            _ => Err(format!("`{text}` — an arrow is up | down | left | right")),
        }
    }

    /// The kernel's key code for this arrow (the injector's ABI).
    pub const fn keycode(self) -> u32 {
        match self {
            Arrow::Up => 103,
            Arrow::Down => 108,
            Arrow::Left => 105,
            Arrow::Right => 106,
        }
    }
}

/// One bubble key: a character key (letter, digit, or no-shift
/// symbol) or one of the four arrows. This is the WHOLE trigger
/// vocabulary — `parse` refuses everything else with the domain
/// named, so a config file cannot smuggle a key the filter would
/// never admit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Key {
    /// A letter `a`..=`z`, a digit, or one of the ten no-shift
    /// symbols.
    Char(char),
    /// One of the four arrow keys.
    Arrow(Arrow),
}

/// The ten no-shift symbols, in evdev row order — the owner's key
/// law (`-=[]\;',./`, the symbols a US layout types without Shift).
pub const SYMBOLS: [char; 10] = ['-', '=', '[', ']', '\\', ';', '\'', ',', '.', '/'];

/// The key the character names, if the character is in the domain.
pub fn key_for_char(c: char) -> Option<Key> {
    if c.is_ascii_lowercase() || c.is_ascii_digit() || SYMBOLS.contains(&c) {
        Some(Key::Char(c))
    } else {
        None
    }
}

impl Key {
    /// Parse the file spelling: one character (`"a"`, `"7"`, `"-"`)
    /// or one arrow word (`"left"`). Everything else is refused with
    /// the domain named — the honest one-line fix.
    pub fn parse(text: &str) -> Result<Self, String> {
        if text.chars().count() == 1
            && let Some(key) = key_for_char(text.chars().next().expect("one char"))
        {
            return Ok(key);
        }
        if let Ok(arrow) = Arrow::parse(text) {
            return Ok(Key::Arrow(arrow));
        }
        Err(format!(
            "`{text}` — a key is one of a..z, 0..9, one of the no-shift symbols \
             -=[]\\;',./, or up | down | left | right"
        ))
    }

    /// The file spelling (the inverse of [`Key::parse`]).
    pub fn file_spelling(self) -> String {
        match self {
            Key::Char(c) => c.to_string(),
            Key::Arrow(arrow) => arrow.as_str().to_string(),
        }
    }

    /// True for the four arrow keys.
    pub const fn is_arrow(self) -> bool {
        matches!(self, Key::Arrow(_))
    }

    /// The arrow, for an arrow key.
    pub const fn arrow(self) -> Option<Arrow> {
        match self {
            Key::Arrow(arrow) => Some(arrow),
            Key::Char(_) => None,
        }
    }

    /// The character, for a character key.
    pub const fn as_char(self) -> Option<char> {
        match self {
            Key::Char(c) => Some(c),
            Key::Arrow(_) => None,
        }
    }

    /// The kernel's key code — the evdev ABI the ring record and the
    /// injector share.
    pub const fn keycode(self) -> u32 {
        match self {
            Key::Char(c) => keycode_for_char(c),
            Key::Arrow(arrow) => arrow.keycode(),
        }
    }
}

/// The evdev code for a domain character. The rows
/// (linux/input-event-codes.h):
/// - 2..=11 the digit row `1234567890`,
/// - 12 `-`, 13 `=`,
/// - 16..=25 the top letter row `qwertyuiop`, 26 `[`, 27 `]`,
/// - 30..=38 the home row `asdfghjkl`, 39 `;`, 40 `'`,
/// - 43 `\`, 44..=50 the bottom row `zxcvbnm`, 51 `,`, 52 `.`, 53 `/`.
const fn keycode_for_char(c: char) -> u32 {
    const TOP: &str = "qwertyuiop";
    const HOME: &str = "asdfghjkl";
    const BOTTOM: &str = "zxcvbnm";
    const DIGITS: &str = "1234567890";
    // char_indices in const context is not available; the tables are
    // small and ASCII, so the walk is a plain byte scan.
    let bytes = TOP.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == c as u8 {
            return 16 + i as u32;
        }
        i += 1;
    }
    let bytes = HOME.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == c as u8 {
            return 30 + i as u32;
        }
        i += 1;
    }
    let bytes = BOTTOM.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == c as u8 {
            return 44 + i as u32;
        }
        i += 1;
    }
    let bytes = DIGITS.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == c as u8 {
            return 2 + i as u32;
        }
        i += 1;
    }
    match c {
        '-' => 12,
        '=' => 13,
        '[' => 26,
        ']' => 27,
        ';' => 39,
        '\'' => 40,
        '\\' => 43,
        ',' => 51,
        '.' => 52,
        '/' => 53,
        _ => 0,
    }
}

/// The key an evdev keycode names, `None` for everything outside the
/// 50-key domain. The pure inverse of [`Key::keycode`] — the tests
/// pin the round trip over the whole domain.
pub fn key_for_keycode(code: u32) -> Option<Key> {
    const TOP: &str = "qwertyuiop";
    const HOME: &str = "asdfghjkl";
    const BOTTOM: &str = "zxcvbnm";
    const DIGITS: &str = "1234567890";
    let letter_from = |row: &str, base: u32| -> Option<char> {
        if (base..base + row.len() as u32).contains(&code) {
            row.chars().nth((code - base) as usize)
        } else {
            None
        }
    };
    if let Some(c) = letter_from(DIGITS, 2) {
        return Some(Key::Char(c));
    }
    if let Some(c) = letter_from(TOP, 16) {
        return Some(Key::Char(c));
    }
    if let Some(c) = letter_from(HOME, 30) {
        return Some(Key::Char(c));
    }
    if let Some(c) = letter_from(BOTTOM, 44) {
        return Some(Key::Char(c));
    }
    let symbol = match code {
        12 => '-',
        13 => '=',
        26 => '[',
        27 => ']',
        39 => ';',
        40 => '\'',
        43 => '\\',
        51 => ',',
        52 => '.',
        53 => '/',
        _ => return arrow_for_keycode(code).map(Key::Arrow),
    };
    Some(Key::Char(symbol))
}

/// The arrow an evdev keycode names, `None` for everything else.
pub fn arrow_for_keycode(code: u32) -> Option<Arrow> {
    match code {
        103 => Some(Arrow::Up),
        108 => Some(Arrow::Down),
        105 => Some(Arrow::Left),
        106 => Some(Arrow::Right),
        _ => None,
    }
}

/// The whole domain in bind order (the add lane's "next free key"
/// walks this): the 26 letters, the ten digits, the ten symbols, the
/// four arrows — exactly 50, the bubble ceiling's own arithmetic.
pub fn domain() -> Vec<Key> {
    let mut keys: Vec<Key> = ('a'..='z').map(Key::Char).collect();
    keys.extend("1234567890".chars().map(Key::Char));
    keys.extend(SYMBOLS.iter().copied().map(Key::Char));
    keys.extend([Arrow::Up, Arrow::Down, Arrow::Left, Arrow::Right].map(Key::Arrow));
    keys
}

/// The number of keys in the domain — the bubble ceiling's twin (the
/// config's `MAX_BUBBLES` law, pinned against this constant by the
/// keys tests).
pub const DOMAIN_SIZE: usize = 50;

impl fmt::Display for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.file_spelling())
    }
}

impl fmt::Display for Arrow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
#[path = "../../test/keys_tests.rs"]
mod tests;
