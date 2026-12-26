// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

// The zero-warning law is UNCONDITIONAL - every build of this target
// (the #[path]-included zenictra sources it exercises included)
// fails on the first warning. The gate lives in the crate root, not
// in the environment.
#![deny(warnings)]

//! Fuzz target: the evdev keycode table (night-independent-2; the
//! 50-key domain since night-cybergym-3).
//!
//! The player renders whatever key the tap's filter admits, and the
//! keycode rides in from the kernel as an arbitrary u32 - a hostile
//! or corrupted event stream can feed any number. The table must
//! answer Some or None, never a panic, and its two admitted facts
//! must hold for the whole input space:
//!
//! - F1 (59) is never a key (it left the observation domain in
//!   night-masterclass-5, when the edit mode moved to the terminal
//!   lane - the table answers None for it),
//! - every CHARACTER key the table answers has a glyph in the
//!   embedded font (the player can render what the table admits).
//!
//! The source is path-included, not copied (see fuzz/Cargo.toml for
//! the full rationale): the harness compiles the same bytes the
//! binary ships, so the guarantee the lane proves is the guarantee
//! the binary carries.

#![no_main]

// The include law pulls the whole files; the allows ride the HARNESS
// modules (never the shipped sources). dead_code covers the surfaces
// the scene alone consumes; unused_imports covers the font's
// re-exports the same way (the arrow vocabulary rides beside the
// tables for the scene's sake - the standalone harness build reads
// it as unused). The font rides beside the keys table because the
// renderability law spans both: the key the table admits must have a
// glyph the renderer can draw.
#[allow(dead_code, unused_imports)]
#[path = "../../src/overlay/font.rs"]
mod font;
#[allow(dead_code)]
#[path = "../../src/keys/mod.rs"]
mod keys;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    // The keycode: four little-endian bytes, the wire shape the ring
    // buffer's records carry. Shorter inputs are not keycodes.
    let [a, b, c, d, ..] = data else {
        return;
    };
    let code = u32::from_le_bytes([*a, *b, *c, *d]);

    // The contract: Some or None, never a panic.
    let key = keys::key_for_keycode(code);

    // The F1 law: the edit mode rides the overlay's own lanes now,
    // so F1 is just another non-domain key - the table must answer
    // None for it.
    if code == 59 {
        assert!(
            key.is_none(),
            "F1 answered a key - it left the domain in night-masterclass-5"
        );
    }

    // The renderability law: every CHARACTER key the table admits
    // has a glyph the player can draw (an arrow key paints the
    // font's own arrow glyph - a law the font's table pins).
    if let Some(keys::Key::Char(c)) = key {
        assert!(
            font::glyph(c).is_some(),
            "key_for_keycode admitted '{c}' for code {code} but the font has no glyph for it"
        );
    }

    // The keycode law: the key the table answered carries a keycode
    // that maps back to itself (the ABI round trip the injector and
    // the echo lane ride).
    if let Some(key) = key {
        assert_eq!(
            keys::key_for_keycode(key.keycode()),
            Some(key),
            "the keycode round trip lost {key:?}"
        );
    }
});
