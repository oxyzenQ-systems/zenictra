// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

// The zero-warning law is UNCONDITIONAL - every build of this target
// (the #[path]-included zenictra sources it exercises included)
// fails on the first warning. The gate lives in the crate root, not
// in the environment.
#![deny(warnings)]

//! Fuzz target: the evdev keycode table (night-independent-2).
//!
//! The player renders whatever letter the tap's filter admits, and
//! the keycode rides in from the kernel as an arbitrary u32 - a
//! hostile or corrupted event stream can feed any number. The table
//! must answer Some or None, never a panic, and its three admitted
//! facts must hold for the whole input space:
//!
//! - `is_f1` is exactly the code-59 test (no off-by-one drift),
//! - F1 itself is never a letter (the edit key and the letter rows
//!   are disjoint domains),
//! - every letter the table answers has a glyph in the embedded font
//!   (the player can render what the table admits).
//!
//! The source is path-included, not copied (see fuzz/Cargo.toml for
//! the full rationale): the harness compiles the same bytes the
//! binary ships, so the guarantee the lane proves is the guarantee
//! the binary carries.

#![no_main]

// The include law pulls the whole files; the allows ride the HARNESS
// modules (never the shipped sources). The font rides beside the keys
// table because the renderability law spans both: the letter the
// table admits must have a glyph the renderer can draw.
#[allow(dead_code)]
#[path = "../../src/keys.rs"]
mod keys;
#[allow(dead_code)]
#[path = "../../src/overlay/font.rs"]
mod font;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    // The keycode: four little-endian bytes, the wire shape the ring
    // buffer's records carry. Shorter inputs are not keycodes.
    let [a, b, c, d, ..] = data else {
        return;
    };
    let code = u32::from_le_bytes([*a, *b, *c, *d]);

    // The contract: Some or None, never a panic.
    let letter = keys::letter_for_keycode(code);

    // The F1 coherence law: is_f1 is exactly the code-59 test, and
    // the edit key never renders as a letter.
    assert_eq!(
        keys::is_f1(code),
        code == 59,
        "is_f1 drifted from the code-59 test for code {code}"
    );
    if code == 59 {
        assert!(
            letter.is_none(),
            "F1 answered a letter - the edit key and the letter rows are disjoint domains"
        );
    }

    // The renderability law: every letter the table admits has a
    // glyph the player can draw.
    if let Some(c) = letter {
        assert!(
            font::glyph(c).is_some(),
            "letter_for_keycode admitted '{c}' for code {code} but the font has no glyph for it"
        );
    }
});
