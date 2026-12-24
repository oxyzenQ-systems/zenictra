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
    // night-masterzen-2: the digits ARE ink now (the oxyzenQ-77ADC input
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

// ── night-cybergym-4, the oxyzenQ-systems title face ─────────────
// The KRYPTON glyphs — the brand face the banner's first line
// wears.

#[test]
fn the_znq_face_is_the_crystal_cut_of_the_classic() {
    // The generation law (night-cybergym-4): every KRYPTON glyph
    // is the classic glyph MINUS cut pixels, never plus — the face
    // is a SUBSET of the classic ink, so the two tables can never
    // drift apart in shape, only in their corners. The cut letters
    // carry at least one cut; the round letters keep their curves.
    let cut_letters = [
        'a', 'b', 'd', 'e', 'f', 'g', 'h', 'i', 'k', 'l', 'm', 'n', 'p', 'q', 'r', 't', 'u', 'x',
        'y', 'z',
    ];
    let uncut_letters = ['c', 'j', 'o', 's', 'v', 'w'];
    for c in 'a'..='z' {
        let classic = glyph(c).expect("the classic glyph");
        let krypton = znq_glyph(c).expect("the title glyph");
        for row in 0..7 {
            assert_eq!(
                krypton[row] & classic[row],
                krypton[row],
                "the {c} cut stays inside the classic ink (row {row})"
            );
        }
        if cut_letters.contains(&c) {
            assert_ne!(
                krypton, classic,
                "the cut letter {c} carries its crystal cut"
            );
        }
        if uncut_letters.contains(&c) {
            assert_eq!(
                krypton, classic,
                "the round letter {c} keeps its classic curve"
            );
        }
    }
    // The brand word wears the face: its letters are a mix of cut
    // and classic glyphs, the crystals reading at a glance.
    for c in "zenictra".chars() {
        assert!(znq_glyph(c).is_some(), "the brand word covers {c}");
    }
}

#[test]
fn the_znq_face_answers_letters_and_falls_back_for_the_round_estate() {
    // The face law (night-cybergym-8, the znQ face — the whole
    // overlay's table): the lowercase letters ride the ZNQ table,
    // and the FIGURES wear their own cuts — the chamfered digits
    // (1, 2, 3, 4, 5, 7 — a five-wide bar chamfered at both ends,
    // the 1's tapered base) and the chamfered marks (#, +, -, =, _).
    // The round estate keeps the CLASSIC shapes (crystal cuts land
    // where crystal cuts read): the round digits (0, 6, 8, 9), the
    // uncut marks, the punctuation, the uppercase the [Q] console
    // engraves.
    for c in [
        'a', 'b', 'd', 'e', 'f', 'g', 'h', 'i', 'k', 'l', 'm', 'n', 'p', 'q', 'r', 't', 'u', 'x',
        'y', 'z',
    ] {
        assert_ne!(
            znq_glyph(c),
            glyph(c),
            "the cut letter {c} rides the znQ face"
        );
    }
    for c in ['c', 'j', 'o', 's', 'v', 'w'] {
        assert_eq!(
            znq_glyph(c),
            glyph(c),
            "the round letter {c} falls back to the classic table"
        );
    }
    for c in ['1', '2', '3', '4', '5', '7'] {
        assert_ne!(
            znq_glyph(c),
            glyph(c),
            "the chamfered digit {c} rides the znQ face"
        );
    }
    for c in ['0', '6', '8', '9'] {
        assert_eq!(
            znq_glyph(c),
            glyph(c),
            "the round digit {c} falls back to the classic table"
        );
    }
    for c in ['#', '+', '-', '=', '_'] {
        assert_ne!(
            znq_glyph(c),
            glyph(c),
            "the bar figure {c} rides the chamfered znQ face"
        );
    }
    for c in [',', '.', '(', ')', '[', ']', ':', '/', '\\', ';', '\''] {
        assert_eq!(
            znq_glyph(c),
            glyph(c),
            "the mark {c} rides the classic table"
        );
    }
    assert_eq!(
        znq_glyph('A'),
        glyph('A'),
        "the uppercase rides the classic table"
    );
}

#[test]
fn every_znq_figure_is_the_crystal_cut_of_the_classic() {
    // The figures carry the letters' own generation law (night-
    // cybergym-8): every znQ figure is the classic glyph MINUS cut
    // pixels, never plus — a subset of the classic ink, so the
    // face's digits and marks can never drift apart in shape from
    // the table every other surface still reads.
    for c in ['1', '2', '3', '4', '5', '7', '#', '+', '-', '=', '_'] {
        let classic = glyph(c).expect("the classic figure");
        let znq = znq_glyph(c).expect("the znQ figure");
        for row in 0..7 {
            assert_eq!(
                znq[row] & classic[row],
                znq[row],
                "the {c} cut stays inside the classic ink (row {row})"
            );
        }
        assert_ne!(znq, classic, "the figure {c} carries its cut");
        assert!(
            znq.iter().any(|row| *row != 0),
            "the figure {c} keeps its ink"
        );
    }
}

#[test]
fn every_znq_glyph_is_non_empty_and_in_domain() {
    // The table's own health: every glyph non-empty, every row in
    // the 5-bit domain — the same law the classic table rides.
    for c in 'a'..='z' {
        let g = znq_glyph(c).expect("the title glyph");
        assert!(g.iter().any(|row| *row != 0), "the {c} glyph carries ink");
        for row in &g {
            assert!(*row <= 0b11111, "the {c} glyph stays in the 5-bit domain");
        }
    }
}

// ── night-cybergym-6, KRYPTON DEEP — the two glyph repairs the
// audit's vision model misreads priced ──────────────────────────

#[test]
fn the_g_rides_a_descender_hook_the_nine_cannot_wear() {
    // The audit's vision model read the 5x7 `g` as `9` at label
    // scale — the old tail (a 3-px hook under the bowl) read as
    // 9's closed bottom. The repaired tail rides the wide left
    // under-swing the y's own bottom wears (the descender family's
    // language), while 9's bottom stays the thin diagonal it
    // always was. The pins: the hook row carries at least 3 px
    // against 9's 2, and the two glyphs' bottom rows differ.
    let g = glyph('g').expect("the g");
    let nine = glyph('9').expect("the 9");
    let y = glyph('y').expect("the y");
    assert!(
        g[6].count_ones() >= 3,
        "the g's descender hook sweeps wide (the y's own language)"
    );
    assert!(
        y[6].count_ones() >= 3,
        "the y keeps the descender family's wide hook"
    );
    assert!(
        nine[6].count_ones() <= 2,
        "the 9's bottom stays the thin diagonal"
    );
    assert_ne!(g[6], nine[6], "the two bottoms cannot read as one");
}

#[test]
fn the_q_s_tail_breaks_the_ring() {
    // The audit's vision model read the `Q` as `0` at label scale —
    // the old tail (a 1-px diagonal hugging the rim) vanished at
    // label size. The repaired tail BREAKS the ring: a 2-px stroke
    // through a 2-px notch at the bottom-right corner. The pins:
    // the Q and the O differ BOTH ways by at least 2 px — a tail
    // the closed ring does not carry, and a rim opening the ring
    // does not own — while the 0 and the O keep their rims whole
    // (the closed rings stay closed, the slash's own housing).
    let q = glyph('Q').expect("the Q");
    let o = glyph('O').expect("the O");
    let zero = glyph('0').expect("the 0");
    let (mut tail, mut notch) = (0u32, 0u32);
    for row in 0..7 {
        tail += (q[row] & !o[row]).count_ones();
        notch += (o[row] & !q[row]).count_ones();
    }
    assert!(tail >= 2, "the Q carries a tail at least 2 px strong");
    assert!(notch >= 2, "the Q's ring opens where the tail crosses");
    assert_eq!(q[5] & 0b00001, 0, "the right rim opens below the tail");
    for row in 1..6 {
        assert_ne!(o[row] & 0b10001, 0, "the O keeps its rims whole");
        assert_ne!(zero[row] & 0b10001, 0, "the 0 keeps its rims whole");
    }
}
