// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

// Tests for the embedded 5x7 font (src/overlay/font.rs).

use super::*;

#[test]
fn the_banner_lines_render_their_ink() {
    // The owner's header (night-cybergym-3; the copyright line
    // retired at night-caffeine-2, the author's name riding the
    // version footer instead): every ink-carrying character of the
    // banner's text owns a glyph — the window's header row paints
    // this exact word, and a missing glyph would silently drop the
    // punctuation from the owner's own banner.
    for line in ["zenictra set-master control"] {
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
        assert_eq!(g.len(), 8, "{c:?} carries the table's eight rows");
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

// ── the oQs face — oxyzenQ-systems oQs, the whole overlay's table ─

#[test]
fn the_oqs_face_is_the_crystal_cut_of_the_classic() {
    // The generation law: every oQs glyph is the classic glyph
    // MINUS cut pixels, never plus — the face is a SUBSET of the
    // classic ink, so the two tables can never drift apart in shape,
    // only in their corners. Four letters carry a chamfer (the
    // legibility law of night-cybercryo-1: a cut lands only where it
    // costs no stroke a pixel — c's mouth, the m and n shoulders,
    // z's bars); every other letter rides the classic glyph as it
    // is.
    let cut_letters = ['c', 'm', 'n', 'z'];
    for c in 'a'..='z' {
        let classic = glyph(c).expect("the classic glyph");
        let oqs = oqs_glyph(c).expect("the face's glyph");
        for row in 0..7 {
            assert_eq!(
                oqs[row] & classic[row],
                oqs[row],
                "the {c} cut stays inside the classic ink (row {row})"
            );
        }
        if cut_letters.contains(&c) {
            assert_ne!(oqs, classic, "the cut letter {c} carries its chamfer");
        } else {
            assert_eq!(oqs, classic, "the letter {c} keeps the classic line");
        }
    }
    // The brand word wears the face: "zenictra" carries the cut z.
    for c in "zenictra".chars() {
        assert!(oqs_glyph(c).is_some(), "the brand word covers {c}");
    }
    assert_ne!(oqs_glyph('z'), glyph('z'), "the brand word's z is cut");
}

#[test]
fn the_oqs_letters_stand_on_their_line() {
    // The legibility law (night-cybercryo-1): the first face's cut
    // took the ascender crowns and the baseline feet off thirteen
    // letters (b d f h i k l m n p q r x stood a row short) and the
    // letters floated — the owner's "hard to read". The rebuilt face
    // pins the classic line: an ascender letter inks row 0 and row
    // 6, an x-height letter inks row 2 and row 6, a descender
    // letter still reaches row 6.
    for c in "bdfhkl".chars() {
        let g = oqs_glyph(c).expect("the face's glyph");
        assert_ne!(g[0], 0, "the ascender {c} crowns at row 0");
        assert_ne!(g[6], 0, "the ascender {c} stands on the baseline");
    }
    for c in "acemnorsuvwxz".chars() {
        let g = oqs_glyph(c).expect("the face's glyph");
        assert_eq!(g[0], 0, "the x-height {c} owns no crown");
        assert_eq!(g[1], 0, "the x-height {c} owns no ascender");
        assert_ne!(g[2], 0, "the x-height {c} tops out at row 2");
        assert_ne!(g[6], 0, "the x-height {c} stands on the baseline");
    }
    for c in "gpqy".chars() {
        let g = oqs_glyph(c).expect("the face's glyph");
        assert_ne!(g[6], 0, "the descender {c} reaches the last row");
    }
}

#[test]
fn the_stems_whole_the_first_face_broke() {
    // night-cybercryo-1, the audit's three broken letters of the
    // first face: e carried a lone corner pixel at its top right
    // (the crossbar's chamfer cut the pixel the corner hangs on),
    // f's stem top was gone, u's right foot stood off. The rebuilt
    // face pins the stroke pixels themselves.
    let e = oqs_glyph('e').expect("the e");
    assert_eq!(
        e[4], 0b11111,
        "the e's crossbar reaches its top-right corner"
    );
    let f = oqs_glyph('f').expect("the f");
    assert_ne!(f[1] & 0b01000, 0, "the f's stem rises into its hook");
    assert_ne!(f[6], 0, "the f's stem stands on the baseline");
    let u = oqs_glyph('u').expect("the u");
    assert_eq!(
        u[5] & 0b00011,
        0b00011,
        "the u's right stem reaches its bowl"
    );
    for c in ['h', 'n', 'r', 'i', 'x', 'm'] {
        let g = oqs_glyph(c).expect("the face's glyph");
        assert_ne!(g[6], 0, "the {c} stands on the baseline");
    }
}

#[test]
fn the_painted_g_stands_apart_from_the_nine() {
    // The owner's pair, named again at night-cafe-2: the 5x7 cell
    // was pushed to its measured limit (a wide under-swing, a
    // straight 9, the pins holding the two "8 px apart") and the
    // owner still read them as one glyph - the proof that the CELL
    // was the limit, not the shapes. The table carries a descender
    // row now: the g's bowl is x-height (rows 2-5, where o, c and e
    // live) and its wide sweep rides row 7 - BELOW the baseline -
    // while the 9's bowl rides the cap line and its stem ends ON
    // the baseline with the descender row bare. The pins: the two
    // tables (classic and oQs) agree on the g, the painted g is the
    // descender g, and the shapes sit at least 12 px apart on every
    // alignment a label can show (direct, and each shifted one row
    // against the other).
    let g = oqs_glyph('g').expect("the g");
    let classic = glyph('g').expect("the classic g");
    assert_eq!(g, classic, "the painted g is the classic g");
    assert_eq!(g[7], 0b11110, "the g's wide sweep rides the descender row");
    assert_eq!(g[6], 0b00011, "the g's stem lands on the baseline");
    assert_eq!(g[1], 0, "the g's bowl is x-height - the cap line is bare");
    let nine = oqs_glyph('9').expect("the nine");
    assert_eq!(nine[7], 0, "the 9 never wears the descender row");
    let d = |a: [u8; 8], b: [u8; 8]| (0..8).map(|r| (a[r] ^ b[r]).count_ones()).sum::<u32>();
    let up = (0..7)
        .map(|r| (g[r + 1] ^ nine[r]).count_ones())
        .sum::<u32>();
    let down = (0..7)
        .map(|r| (g[r] ^ nine[r + 1]).count_ones())
        .sum::<u32>();
    let least = d(g, nine).min(up).min(down);
    assert!(
        least >= 12,
        "the g and the 9 are {least} px apart, 12 wanted"
    );
}

#[test]
fn the_one_stands_on_its_base() {
    // The first face's 1 wore a tapered base — no foot — and read as
    // l and i at label scale (three pixels apart). The rebuilt figure
    // keeps the base whole and chamfers the flag's free end instead:
    // a subset of the classic ink, apart from l and i by 4 px.
    let one = oqs_glyph('1').expect("the 1");
    let classic = glyph('1').expect("the classic 1");
    for row in 0..7 {
        assert_eq!(
            one[row] & classic[row],
            one[row],
            "the 1 stays inside the classic ink"
        );
    }
    assert_eq!(one[6], 0b01110, "the 1 stands on its base");
    assert_ne!(one, classic, "the 1 carries its chamfer (the flag)");
    let l = oqs_glyph('l').expect("the l");
    let i = oqs_glyph('i').expect("the i");
    let d = |a: [u8; 8], b: [u8; 8]| (0..7).map(|r| (a[r] ^ b[r]).count_ones()).sum::<u32>();
    assert!(d(one, l) >= 4, "the 1 and the l are {} px apart", d(one, l));
    assert!(d(one, i) >= 3, "the 1 and the i are {} px apart", d(one, i));
}

#[test]
fn the_oqs_face_answers_letters_and_falls_back_for_the_round_estate() {
    // The face law (night-cybergym-8, the oQs face — the whole
    // overlay's table): the lowercase letters ride the OQS table,
    // and the FIGURES wear their own cuts — the chamfered digits
    // (1, 2, 3, 4, 5, 7 — a five-wide bar chamfered at both ends,
    // the 1's flag) and the chamfered marks (#, +, -, =, _). The
    // round estate keeps the CLASSIC shapes (crystal cuts land
    // where crystal cuts read): the round digits (0, 6, 8, 9), the
    // uncut marks, the punctuation, the uppercase the oQs console
    // engraves.
    for c in ['c', 'm', 'n', 'z'] {
        assert_ne!(
            oqs_glyph(c),
            glyph(c),
            "the cut letter {c} rides the oQs face"
        );
    }
    for c in ['1', '2', '3', '4', '5', '7'] {
        assert_ne!(
            oqs_glyph(c),
            glyph(c),
            "the chamfered digit {c} rides the oQs face"
        );
    }
    for c in ['0', '6', '8', '9'] {
        assert_eq!(
            oqs_glyph(c),
            glyph(c),
            "the round digit {c} falls back to the classic table"
        );
    }
    for c in ['#', '+', '-', '=', '_'] {
        assert_ne!(
            oqs_glyph(c),
            glyph(c),
            "the bar figure {c} rides the chamfered oQs face"
        );
    }
    for c in [',', '.', '(', ')', '[', ']', ':', '/', '\\', ';', '\''] {
        assert_eq!(
            oqs_glyph(c),
            glyph(c),
            "the mark {c} rides the classic table"
        );
    }
    assert_eq!(
        oqs_glyph('A'),
        glyph('A'),
        "the uppercase rides the classic table"
    );
}

#[test]
fn every_oqs_figure_is_the_crystal_cut_of_the_classic() {
    // The figures carry the letters' own generation law (night-
    // cybergym-8): every oQs figure is the classic glyph MINUS cut
    // pixels, never plus — a subset of the classic ink, so the
    // face's digits and marks can never drift apart in shape from
    // the table every other surface still reads.
    for c in ['1', '2', '3', '4', '5', '7', '#', '+', '-', '=', '_'] {
        let classic = glyph(c).expect("the classic figure");
        let oqs = oqs_glyph(c).expect("the oQs figure");
        for row in 0..7 {
            assert_eq!(
                oqs[row] & classic[row],
                oqs[row],
                "the {c} cut stays inside the classic ink (row {row})"
            );
        }
        assert_ne!(oqs, classic, "the figure {c} carries its cut");
        assert!(
            oqs.iter().any(|row| *row != 0),
            "the figure {c} keeps its ink"
        );
    }
}

#[test]
fn every_oqs_glyph_is_non_empty_and_in_domain() {
    // The table's own health: every glyph non-empty, every row in
    // the 5-bit domain — the same law the classic table rides.
    for c in 'a'..='z' {
        let g = oqs_glyph(c).expect("the face's glyph");
        assert!(g.iter().any(|row| *row != 0), "the {c} glyph carries ink");
        for row in &g {
            assert!(*row <= 0b11111, "the {c} glyph stays in the 5-bit domain");
        }
    }
}

// ── night-cybergym-6, oQs DEEP — the two glyph repairs the
// audit's vision model misreads priced ──────────────────────────

#[test]
fn the_g_rides_a_descender_hook_the_nine_cannot_wear() {
    // The descender family (night-cafe-2): g, j, p, q and y carry
    // ink BELOW the baseline - the row the classic 5x7 cell never
    // had - and every other glyph leaves it bare, so a digit, a
    // capital or a mark can never wear a descender's shape.
    for c in ['g', 'j', 'p', 'q', 'y'] {
        let g = glyph(c).expect("the descender letter");
        let face = oqs_glyph(c).expect("the face's descender letter");
        assert_ne!(g[7], 0, "{c} wears the descender row");
        assert_eq!(g, face, "{c} wears one shape in both tables");
        let nine = glyph('9').expect("the 9");
        assert_ne!(g[7], nine[7], "the {c}'s bottom is not the 9's bottom");
    }
    let nine = glyph('9').expect("the 9");
    assert_eq!(nine[7], 0, "the 9's descender row is bare");
    assert!(
        nine[6].count_ones() <= 2,
        "the 9's bottom stays the thin straight stem"
    );
    // Every letter that is not a descender letter keeps row 7 bare.
    for c in 'a'..='z' {
        if "gjpqy".contains(c) {
            continue;
        }
        let g = glyph(c).expect("the letter");
        assert_eq!(g[7], 0, "{c} never wears the descender row");
    }
    for c in 'A'..='Z' {
        assert_eq!(
            glyph(c).expect("the capital")[7],
            0,
            "{c} never wears the descender row"
        );
    }
    for c in '0'..='9' {
        assert_eq!(
            glyph(c).expect("the digit")[7],
            0,
            "{c} never wears the descender row"
        );
    }
}

#[test]
fn the_nine_wears_a_straight_tail_the_hook_cannot_confuse() {
    // night-cybercryo-11, the owner's pair named again: the first
    // face's 9 ended in a left curl — bowl plus curl, one row off
    // g's own shape, and the eye read `9` as `g` at label scale. The
    // rebuilt tail stands STRAIGHT: the bowl's right rim runs to the
    // baseline, three stem rows, no curl — the descender a hook
    // cannot wear. The q stays apart on the direct comparison (same
    // baseline, the only way one label meets one glyph): the crown
    // row is the 9's own, the way the 1's crown keeps it off l.
    let nine = glyph('9').expect("the 9");
    let g = oqs_glyph('g').expect("the g");
    let q = oqs_glyph('q').expect("the q");
    assert_eq!(nine[4], 0b00001, "the stem rides the right rim");
    assert_eq!(nine[5], 0b00001, "the stem runs straight");
    assert_eq!(nine[6], 0b00001, "the tail lands on the baseline, no curl");
    let d = |a: [u8; 8], b: [u8; 8]| (0..7).map(|r| (a[r] ^ b[r]).count_ones()).sum::<u32>();
    assert!(
        d(nine, g) >= 8,
        "the 9 and the g are {} px apart, 8 wanted",
        d(nine, g)
    );
    assert!(
        d(nine, q) >= 4,
        "the 9 and the q are {} px apart",
        d(nine, q)
    );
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
