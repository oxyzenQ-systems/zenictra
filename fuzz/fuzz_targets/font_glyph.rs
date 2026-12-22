// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

// The zero-warning law is UNCONDITIONAL - every build of this target
// (the #[path]-included zenictra sources it exercises included)
// fails on the first warning. The gate lives in the crate root, not
// in the environment.
#![deny(warnings)]

//! Fuzz target: the embedded 5x7 glyph table (night-independent-2).
//!
//! The bubble renders whatever `char` the keycode table resolves to,
//! and a hostile event stream can steer that lookup - but the font
//! must answer Some or None, never a panic, and its rows must stay
//! inside the 5-bit pixel domain the renderer's blit assumes. A row
//! byte outside the low 5 bits would smear outside the glyph box and
//! corrupt the bubble's ring border - the exact corruption this
//! target exists to catch.
//!
//! The source is path-included, not copied (see fuzz/Cargo.toml for
//! the full rationale): the harness compiles the same bytes the
//! binary ships, so the guarantee the lane proves is the guarantee
//! the binary carries.

#![no_main]

// The include law pulls the whole file; the allow rides the HARNESS
// module (never the shipped source).
#[allow(dead_code)]
#[path = "../../src/overlay/font.rs"]
mod font;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    // The codepoint: four little-endian bytes, decoded through the
    // same char gate a real render path would pass through.
    let [a, b, c, d, ..] = data else {
        return;
    };
    let raw = u32::from_le_bytes([*a, *b, *c, *d]);
    let Some(c) = char::from_u32(raw) else {
        return;
    };

    // The contract: Some or None, never a panic.
    let rows = font::glyph(c);

    // The domain law: the table answers exactly the ASCII letters
    // (lowercase and uppercase alike), the ten digits, the hash
    // (U+0023) — the digits joined with night-masterzen-2 (the
    // ZXQ-77 input strip paints hex colors and session names), the
    // hash with the compactness round (the hex strip types the
    // format's own prefix, #rrggbb) — and the six marks with
    // night-compact-1 (the compact sheet's own symbols: the
    // brackets carry the [x] active mark and the [+]/[-]
    // steppers, the colon separates a row's label from its live
    // value, the dot writes the fade decimal).
    let mark = matches!(c, '[' | ']' | '+' | '-' | ':' | '.');
    assert_eq!(
        rows.is_some(),
        c.is_ascii_alphanumeric() || c == '#' || mark,
        "glyph admission drifted from the ASCII-letter-digit-hash-and-mark domain for \
         U+{raw:04X}"
    );

    // The 5-bit row law: every admitted glyph's rows stay inside the
    // pixel domain the renderer's blit assumes (the low 5 bits, MSB
    // left - bit 5 and above must be empty).
    if let Some(rows) = rows {
        assert_eq!(rows.len(), font::GLYPH_H as usize);
        for (i, row) in rows.iter().enumerate() {
            assert_eq!(
                row & 0b1110_0000,
                0,
                "glyph '{c}' row {i} uses bits outside the 5-bit pixel domain: {row:#010b}"
            );
        }
    }
});
