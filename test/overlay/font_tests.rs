// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

// Tests for the embedded 5x7 font (src/overlay/font.rs).

use super::*;

#[test]
fn every_letter_answers_a_glyph() {
    for c in 'a'..='z' {
        assert!(glyph(c).is_some(), "lowercase {c} has a glyph");
    }
    for c in 'A'..='Z' {
        assert!(glyph(c).is_some(), "uppercase {c} has a glyph");
    }
}

#[test]
fn case_folds_to_the_same_glyph() {
    assert_eq!(glyph('a'), glyph('A'));
    assert_eq!(glyph('z'), glyph('Z'));
}

#[test]
fn non_letters_answer_none() {
    for c in ['1', '!', ' ', '\n', '@'] {
        assert!(glyph(c).is_none(), "{c:?} must not carry a glyph");
    }
}

#[test]
fn every_glyph_is_non_empty_and_in_domain() {
    // Each glyph: 7 rows, at least one lit pixel, and every row inside
    // the 5-bit domain (the renderer's masking contract).
    for c in 'A'..='Z' {
        let g = glyph(c).expect("covered by the first test");
        let lit: u32 = g.iter().map(|row| row.count_ones()).sum();
        assert!(lit > 0, "{c} renders nothing");
        for row in g {
            assert_eq!(row & !0b01_1111, 0, "{c} has a row wider than 5 bits");
        }
    }
}

#[test]
fn the_glyphs_are_pairwise_distinct() {
    // 26 letters must not collapse onto fewer shapes (a copy-paste
    // error in the table would fail here).
    let mut seen = std::collections::HashSet::new();
    for c in 'A'..='Z' {
        assert!(seen.insert(glyph(c).unwrap()), "{c} duplicates a glyph");
    }
    assert_eq!(seen.len(), 26);
}
