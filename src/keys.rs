// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The evdev keycode table — the letters the player renders, keyed by
//! the keycodes the tap's filter admits. The letter rows are the
//! evdev layout (linux/input-event-codes.h): three contiguous rows,
//! not one range.

/// True when `code` is KEY_F1 (59) — the only non-letter the M0
/// observation domain carries (the edit-mode key).
pub fn is_f1(code: u32) -> bool {
    code == 59
}

/// The letter for an evdev keycode, `None` for everything else.
///
/// The rows (linux/input-event-codes.h):
/// - 16..=25 — the top row: `qwertyuiop`,
/// - 30..=38 — the home row: `asdfghjkl`,
/// - 44..=50 — the bottom row: `zxcvbnm`.
pub fn letter_for_keycode(code: u32) -> Option<char> {
    const TOP: &str = "qwertyuiop";
    const HOME: &str = "asdfghjkl";
    const BOTTOM: &str = "zxcvbnm";
    let rows = [(16u32, TOP), (30, HOME), (44, BOTTOM)];
    for (base, letters) in rows {
        if (base..base + letters.len() as u32).contains(&code) {
            return letters.chars().nth((code - base) as usize);
        }
    }
    None
}

#[cfg(test)]
#[path = "../test/keys_tests.rs"]
mod tests;
