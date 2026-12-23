// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

// Tests for the embedded 5x7 font (src/overlay/font.rs).

use super::*;

#[test]
fn the_banner_lines_render_their_ink() {
    // The owner's header (night-cybergym-3): every ink-carrying
    // character of the banner's two text lines owns a glyph — the
    // window's header rows paint these exact words, and a missing
    // glyph would silently drop the punctuation from the owner's
    // own banner.
    for line in [
        "zenictra, A realtime setup.",
        "Copyright (c) 2026 rezky_nightky (oxyzenQ)",
    ] {
        for c in line.chars().filter(|c| *c != ' ') {
            assert!(glyph(c).is_some(), "{c:?} from {line:?} needs a glyph");
        }
    }
}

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
fn lowercase_answers_the_lowercase_table() {
    // night-masterclass-1: a bubble bound to `b` renders the
    // LOWERCASE shape — the owner's UX law. Case no longer folds.
    for c in 'a'..='z' {
        assert_ne!(
            glyph(c),
            glyph(c.to_ascii_uppercase()),
            "{c} must render its lowercase shape, not the uppercase one"
        );
    }
}

#[test]
fn non_letters_answer_none() {
    // night-masterzen-2: the digits ARE ink now (the ZXQ-77 input
    // strip paints hex colors and session names) — and the compactness
    // round's deferred lanes added the HASH (the hex strip types
    // the format's own prefix, #rrggbb). The refusal set is
    // everything past letters, digits, and the hash.
    for c in '0'..='9' {
        assert!(glyph(c).is_some(), "{c:?} must carry a glyph");
    }
    for c in 'a'..='z' {
        assert!(glyph(c).is_some(), "{c:?} must carry a glyph");
    }
    for c in 'A'..='Z' {
        assert!(glyph(c).is_some(), "{c:?} must carry a glyph");
    }
    assert!(
        glyph('#').is_some(),
        "the hash is the strip's own prefix cell"
    );
    // night-compact-1: the compact sheet's six marks — the
    // brackets carry the [x] active mark and the [+]/[-]
    // steppers, the colon separates a row's label from its live
    // value, the dot writes the fade decimal. The marks are ink
    // now: the sheet's first shape wrote "size-" and "size+" and
    // both pills painted the identical word "size" (the missing
    // glyphs rendered as nothing — the owner's duplicate look).
    for c in ['[', ']', '+', '-', ':', '.'] {
        assert!(glyph(c).is_some(), "{c:?} must carry a glyph");
    }
    // night-cybergym-3, the 50-key domain: the six no-shift symbols
    // the domain added (= \ ; ' , /) plus the banner's punctuation
    // (, ( )) — every glyph a symbol-keyed bubble or the window's
    // header line paints with.
    for c in ['=', '\\', ';', '\'', ',', '/', '(', ')', '_'] {
        assert!(glyph(c).is_some(), "{c:?} must carry a glyph");
    }
    for c in ['=', '\\', ';', '\'', ',', '/', '(', ')', '_'] {
        let g = glyph(c).expect("the mark");
        assert_eq!(g.len(), 7, "{c:?} carries seven rows");
        assert!(g.iter().any(|row| *row != 0), "{c:?} paints ink");
        assert!(
            g.iter().all(|row| row & !0b1_1111 == 0),
            "{c:?} stays inside the 5-bit domain"
        );
    }
    for c in ['!', ' ', '\n', '@'] {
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
    for c in 'a'..='z' {
        let g = glyph(c).expect("covered by the first test");
        let lit: u32 = g.iter().map(|row| row.count_ones()).sum();
        assert!(lit > 0, "lowercase {c} renders nothing");
        for row in g {
            assert_eq!(
                row & !0b01_1111,
                0,
                "lowercase {c} has a row wider than 5 bits"
            );
        }
    }
}

#[test]
fn the_glyphs_are_pairwise_distinct() {
    // 26 letters must not collapse onto fewer shapes (a copy-paste
    // error in the table would fail here) — both tables.
    for table in ["uppercase", "lowercase"] {
        let range = if table == "uppercase" {
            'A'..='Z'
        } else {
            'a'..='z'
        };
        let mut seen = std::collections::HashSet::new();
        for c in range {
            assert!(
                seen.insert(glyph(c).unwrap()),
                "{table} {c} duplicates a glyph"
            );
        }
        assert_eq!(seen.len(), 26, "{table} table collapsed");
    }
}
