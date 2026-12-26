// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

// Tests for the oQs smooth twin (src/overlay/font.rs) — the derived
// face's own laws: the no-removal upsample, the diagonal bridges,
// the coverage ink law, and the grids the eye reads
// (night-cybercryo-22). The source face's pins stay in font_tests.

use super::*;
#[test]
#[ignore = "the local visual preview lane — the smooth twin's grids to stdout for the eye"]
fn smooth_grids_preview() {
    for word in ["9g", "oq", "ecsa", "z#", "/\\()", "left"] {
        let glyphs: Vec<[u16; 14]> = word
            .chars()
            .filter_map(|c| match c {
                '\\' => Some(smooth_rows(arrow_glyph(ArrowKind::Left))),
                _ => smooth_glyph(c),
            })
            .collect();
        println!("== {word} ==");
        for r in 0..14 {
            let line: String = glyphs
                .iter()
                .map(|g| {
                    (0..10)
                        .map(|c| if g[r] & (1 << (9 - c)) != 0 { '#' } else { '.' })
                        .collect::<String>()
                })
                .collect::<Vec<_>>()
                .join("  ");
            println!("{line}");
        }
    }
}

#[test]
fn the_smooth_twin_keeps_every_source_pixel_and_adds_bridges_only() {
    // night-cybercryo-22's derivation laws, over the WHOLE glyph
    // domain: (1) no removal — every source set bit upsamples to a
    // full 2x2 block the twin keeps; (2) no invention — the twin
    // sets nothing outside the source's blocks plus the diagonal
    // notches (a notch pixel sits adjacent to its pair's blocks and
    // never alone); (3) the domain agreement — the twin answers
    // Some exactly where the face does.
    for c in ('a'..='z').chain('0'..='9').chain([
        '#', '[', ']', '+', '-', ':', '.', '=', '\\', ';', '\'', ',', '/', '(', ')', '_',
    ]) {
        let Some(rows) = oqs_glyph(c) else {
            panic!("{c} lost its glyph");
        };
        let Some(twin) = smooth_glyph(c) else {
            panic!("{c} lost its smooth twin");
        };
        // (1) no removal.
        for r in 0..7 {
            for c2 in 0..5 {
                if rows[r] & (1 << (4 - c2)) != 0 {
                    let block = 0b11u16 << (8 - 2 * c2);
                    assert_eq!(
                        twin[2 * r] & block,
                        block,
                        "{c} row {r} col {c2}: the upper block lost a pixel"
                    );
                    assert_eq!(
                        twin[2 * r + 1] & block,
                        block,
                        "{c} row {r} col {c2}: the lower block lost a pixel"
                    );
                }
            }
        }
        // (2) no invention: every set twin pixel maps into a set
        // source cell (the block's own cell or a diagonal pair's
        // neighbor cell).
        let set = |r: usize, c2: usize| rows[r] & (1 << (4 - c2)) != 0;
        for (r, row) in twin.iter().enumerate() {
            for cc in 0..10usize {
                if row & (1 << (9 - cc)) != 0 {
                    let (sr, sc) = (r / 2, cc / 2);
                    let near = set(sr, sc)
                        || (sr > 0 && set(sr - 1, sc))
                        || (sr < 6 && set(sr + 1, sc))
                        || (sc > 0 && set(sr, sc - 1))
                        || (sc < 4 && set(sr, sc + 1));
                    assert!(
                        near,
                        "{c} twin ({r},{cc}) invents ink away from its source cell"
                    );
                }
            }
        }
    }
    for c in ['$', '@', '!', '~'] {
        assert!(oqs_glyph(c).is_none(), "{c} answers none");
        assert!(smooth_glyph(c).is_none(), "{c}'s twin answers none too");
    }
}

#[test]
fn the_smooth_twin_connects_the_curves_and_keeps_the_line() {
    // The owner's complaint, pinned: the curved letters read as
    // CONTINUOUS strokes on the twin — the o's shoulders carry the
    // bridge pixels their source diagonal pairs name — while the
    // straight stems stay where the source put them (the twin adds
    // no ink to a wall's inner air).
    let o = smooth_glyph('o').expect("the o twin");
    // The x-height o's top bar rides derived rows 4-5 (the source's
    // blank rows 0-1 kept blank); the shoulder pairs (2,1)-(3,0) and
    // (2,3)-(3,4) bridge the derived pixels (5,1)/(6,2) and
    // (5,8)/(6,7) — the shoulders read as one stroke.
    assert_eq!(o[4] & 0b0011111100, 0b0011111100, "the bar rides whole");
    assert!(o[5] & (1 << 8) != 0, "the o's left shoulder bridges");
    assert!(o[6] & (1 << 7) != 0, "the o's left shoulder lands");
    assert!(o[5] & (1 << 1) != 0, "the o's right shoulder bridges");
    assert!(o[6] & (1 << 2) != 0, "the o's right shoulder lands");
    // The wall keeps its own air: row 7 is the walls alone.
    assert_eq!(o[7] & 0b1100000000, 0b1100000000, "the wall rides whole");
    assert_eq!(o[7] & 0b0011111100, 0, "the wall's inner air stays air");
    // The owner's pair, re-measured on the twin: the 9's tail stands
    // (its last derived row keeps the straight rim's columns 8-9 and
    // nothing left of column 7), the g's under-sweep reaches the
    // left edge its source rows name.
    let nine = smooth_glyph('9').expect("the 9 twin");
    let g = smooth_glyph('g').expect("the g twin");
    // The twin's bits run MSB-left: col 8-9 are the LOW bits.
    assert_eq!(
        nine[13] & 0b0000000011,
        0b0000000011,
        "the 9's rim lands whole"
    );
    assert_eq!(nine[13] & 0b1111111100, 0, "the 9's tail stands straight");
    assert_eq!(
        g[13] & 0b1111111100,
        0b1111111100,
        "the g's sweep reaches left"
    );
}

#[test]
fn the_smooth_coverage_law_names_its_own_values() {
    // The ink law: (set orthogonal neighbors + 1) / 5 — an interior
    // pixel full, a straight edge 0.8, a rounded corner 0.6, a
    // stroke end 0.4. Pinned on the o's own pixels.
    let o = smooth_glyph('o').expect("the o twin");
    assert_eq!(
        smooth_coverage(&o, 6, 1),
        1.0,
        "a bridged corner's interior"
    );
    assert_eq!(smooth_coverage(&o, 4, 3), 0.8, "a straight bar's edge");
    assert_eq!(smooth_coverage(&o, 4, 2), 0.6, "a bar's rounded end");
    // A stroke end: the apostrophe's bottom block answers its own
    // pair and the row above — 0.6. (The law's 0.4 and 0.2 rungs
    // stay defined; the upsample's 2x2 blocks never leave a set
    // pixel alone, so no real glyph reaches them.)
    let quote = smooth_glyph('\'').expect("the apostrophe twin");
    assert_eq!(
        smooth_coverage(&quote, 5, 4),
        0.6,
        "a stroke end's soft ink"
    );
}
