// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

// Tests for the oQs krypton coverage (src/overlay/font.rs) — the
// derived rendering law's own pins: the scale-1 equivalence, the
// sharpness of the aligned strokes, the rounded corners, the
// contained footprint, the ink law's band, and the 9-vs-g pair the
// owner named (night-caffeine-2). The source face's pins stay in
// font_tests.

use super::*;

/// The whole glyph domain the overlay paints, as one char slice.
const DOMAIN: &[char] = &[
    'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'p', 'q', 'r', 's',
    't', 'u', 'v', 'w', 'x', 'y', 'z', '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', '#', '[',
    ']', '+', '-', ':', '.', '=', '\\', ';', '\'', ',', '/', '(', ')', '_',
];

/// The rendered-byte criterion: an alpha is FULL exactly when the
/// paint's own rounding lands 255 — the same arithmetic the blit's
/// premultiplied byte rides.
fn is_full(a: f64) -> bool {
    (a * 255.0).round() >= 255.0
}

/// ...and BARE when the byte lands 0.
fn is_bare(a: f64) -> bool {
    (a * 255.0).round() <= 0.0
}

#[test]
#[cfg_attr(
    miri,
    ignore = "the scale-one law walks the WHOLE 50-glyph domain's field under the interpreter - measured past 9 min on the CI evening fleet (night-caffeine-5's third run, the glyph-fields seat's grind after its four fast oks, unfinished at the wall) while its native lane runs the same assertions in under a second - the estate pin's own precedent: the named-ignore carries its measured price, the native lanes own the pin"
)]
fn the_scale_one_face_keeps_the_classic_bits() {
    // The scale-1 law, over the WHOLE glyph domain: every INK cell's
    // center sits a full radius inside its own disk — full ink,
    // exactly the classic bit; and a cell with NO ink in its 3x3
    // neighborhood is bare (the strokes and bridges reach only the
    // adjacent cells). Between those two poles — a blank cell beside
    // a bridge — the law may pay a faint fraction: the honest edge
    // of the hairline, stated here so nothing reads as a surprise.
    for c in DOMAIN {
        let rows = oqs_glyph(*c).unwrap_or_else(|| panic!("{c} lost its glyph"));
        for r in 0..7i64 {
            for col in 0..5i64 {
                let bit = ink_at(&rows, r, col);
                let (x, y) = (f64::from(col as u32) + 0.5, f64::from(r as u32) + 0.5);
                let alpha = krypton_pixel_alpha(&rows, x, y, 1);
                if bit {
                    assert!(
                        is_full(alpha),
                        "{c} ink cell ({r},{col}) lost its full bit at scale 1 ({alpha})"
                    );
                }
                let lonely =
                    (r - 1..=r + 1).all(|rr| (col - 1..=col + 1).all(|cc| !ink_at(&rows, rr, cc)));
                if lonely {
                    assert!(
                        is_bare(alpha),
                        "{c} cell ({r},{col}) has no ink near yet paints ({alpha})"
                    );
                }
            }
        }
    }
}

/// The ink bit at a cell, grid-safe (outside the 5x7 is blank).
fn ink_at(rows: &[u8; 8], r: i64, c: i64) -> bool {
    (0..7).contains(&r) && (0..5).contains(&c) && rows[r as usize] & (1 << (4 - c as usize)) != 0
}

#[test]
fn the_aligned_strokes_render_pixel_exact_at_every_scale() {
    // The sharpness law: a straight edge's field is linear, and a
    // linear field is blur-invariant — so the stem's sides land
    // exactly on the device grid and the neighboring pixels
    // saturate both ways, at every scale, odd and even alike. The
    // l's stem (one column, every row) pins it on its MIDDLE rows
    // (away from the rounded ends, the corner law's own estate).
    let l = oqs_glyph('l').expect("the l glyph");
    for scale in 1..=8 {
        let sf = f64::from(scale);
        // The stem spans device columns [2*scale, 3*scale); the
        // middle source rows 2..=5 keep away from both ends.
        for r in (2 * scale)..(6 * scale) {
            for px in 0..(5 * scale) {
                let x = (f64::from(px) + 0.5) / sf;
                let y = (f64::from(r) + 0.5) / sf;
                let alpha = krypton_pixel_alpha(&l, x, y, scale);
                let in_stem = (2 * scale..3 * scale).contains(&px);
                if in_stem {
                    assert!(
                        is_full(alpha),
                        "l stem pixel {px},{r} at scale {scale} softened (alpha {alpha})"
                    );
                }
            }
        }
        // The columns flanking the stem's straight sides stay bare —
        // the stem never bleeds, at any scale.
        for r in (2 * scale)..(6 * scale) {
            for &(out_col, why) in &[(2 * scale - 1, "left"), (3 * scale, "right")] {
                let x = (f64::from(out_col) + 0.5) / sf;
                let y = (f64::from(r) + 0.5) / sf;
                assert!(
                    is_bare(krypton_pixel_alpha(&l, x, y, scale)),
                    "l stem bled {why} at scale {scale}"
                );
            }
        }
    }
}

#[test]
fn the_band_pays_the_fraction_the_crossing_earns() {
    // The ink law's own shape on a straight edge: the transition
    // band is one device pixel centered on the stroke's edge — the
    // center ON the edge earns half, a half-pixel either way
    // saturates. Pinned across the l's left edge at a spread of
    // scales (the edge sits at source x = 2).
    let l = oqs_glyph('l').expect("the l glyph");
    for scale in 2..=6 {
        let sf = f64::from(scale);
        // The stem is column 2: its left edge sits at x = 2, the ink
        // to the RIGHT of it.
        let at = |x: f64| krypton_pixel_alpha(&l, x, 3.5, scale);
        let half = at(2.0);
        assert!(
            (half - 0.5).abs() < 0.02,
            "the edge center earns half at scale {scale} (got {half})"
        );
        assert!(
            is_full(at(2.0 + 0.5 / sf)),
            "half a pixel inside saturates at scale {scale}"
        );
        assert!(
            is_bare(at(2.0 - 0.5 / sf)),
            "half a pixel outside is bare at scale {scale}"
        );
        // Monotone across the left edge: walking INTO the stem (the
        // left half, before the midline at 2.5) never dims.
        let mut prev = -1.0;
        for step in -40..=20 {
            let x = 2.0 + f64::from(step) / 40.0;
            let a = at(x);
            assert!(a >= prev - 1e-9, "alpha fell walking into the stem at {x}");
            prev = a;
        }
    }
}

#[test]
#[cfg_attr(
    miri,
    ignore = "the curves' continuous coverage walks the glyph field grid at every scale under the interpreter - measured past 8 min on the CI evening fleet (night-caffeine-5's run, the seat's grind from the last ok to the wall) while its native lane runs the same assertions in under a second - the estate pin's own precedent: the named-ignore carries its measured price, the native lanes own the pin"
)]
fn the_curves_earn_continuous_coverage() {
    // The smoothness law: the staircase corners ride the blurred
    // field — their device pixels carry fractional alpha, CONTINUOUS
    // values, not the twin's five rungs. The o's top-left shoulder
    // (the source pair (2,1)-(3,0), the diagonal the owner's eye
    // named) pins it at scale 2.
    let o = oqs_glyph('o').expect("the o glyph");
    let mut fractional = 0;
    let mut non_rung = 0;
    for py in 0..14 {
        for px in 0..10 {
            let x = (f64::from(px) + 0.5) / 2.0;
            let y = (f64::from(py) + 0.5) / 2.0;
            let a = krypton_pixel_alpha(&o, x, y, 2);
            if a > 0.0 && a < 1.0 {
                fractional += 1;
                if ((a * 5.0).round() / 5.0 - a).abs() > 1e-9 {
                    non_rung += 1;
                }
            }
        }
    }
    assert!(
        fractional > 0,
        "the o's staircase corners must earn fractional coverage at scale 2"
    );
    assert!(
        non_rung > 0,
        "the coverage must be continuous, not the twin's five rungs"
    );
}

#[test]
#[cfg_attr(
    miri,
    ignore = "the corners' rounding walk crosses the glyph field grid at every scale under the interpreter - measured past 10 min on the CI evening fleet (night-caffeine-5's second run, the glyph-fields seat's grind after its two fast oks, unfinished at the wall) while its native lane runs the same assertions in under a second - the estate pin's own precedent: the named-ignore carries its measured price, the native lanes own the pin"
)]
fn the_corners_round_inward_never_spilling() {
    // The corner law: the blur rounds the CONVEX corners and fills
    // the concave notches, and a straight edge never moves — so the
    // ink stays inside the glyph's TABLE rows at every scale. A
    // pixel center a half-pixel or more outside the table paints
    // nothing, whatever the glyph (night-cafe-2: the table carries
    // eight rows - the classic seven and the descender row - and a
    // glyph that leaves the descender row blank is bare below the
    // classic cell as it always was).
    for c in DOMAIN {
        let rows = oqs_glyph(*c).expect("the glyph");
        let below = if rows[7] == 0 { 7.0 } else { 8.0 };
        for scale in 1..=8 {
            let sf = f64::from(scale);
            for &(x, y) in &[
                (-0.5 / sf, 3.5),
                (5.0 + 0.5 / sf, 3.5),
                (2.5, -0.5 / sf),
                (2.5, below + 0.5 / sf),
            ] {
                assert!(
                    is_bare(krypton_pixel_alpha(&rows, x, y, scale)),
                    "{c} spilled outside the cell at scale {scale} near ({x},{y})"
                );
            }
        }
    }
}

#[test]
fn the_nine_and_the_g_stay_apart_on_the_field() {
    // The owner's pair, re-measured on the field: the 9's tail
    // stands straight to the baseline while the g's under-sweep
    // reaches left — and at the small scales the owner reads, each
    // glyph keeps its full interior (the distinction the rebuilt
    // tables carry, rendered without losing a stroke).
    let nine = oqs_glyph('9').expect("the 9 glyph");
    let g = oqs_glyph('g').expect("the g glyph");
    // The tail law, on the source rows (night-cafe-2, the descender
    // row): 9's last inked row is the baseline's right rim alone and
    // its descender row is bare; g's bowl closes on the baseline's
    // row and its wide left sweep rides the DESCENDER row - the row
    // a 9 never wears.
    assert_eq!(
        nine[6], 0b00001,
        "the 9's tail stands straight to the baseline"
    );
    assert_eq!(nine[7], 0b00000, "the 9 never wears the descender row");
    assert_eq!(g[6], 0b00011, "the g's stem lands on the baseline");
    assert_eq!(g[7], 0b11110, "the g's sweep rides the descender row");
    // The rendered masks at scale 2 keep their whole letters.
    for c in ['9', 'g'] {
        let rows = oqs_glyph(c).expect("the glyph");
        let mut full = 0;
        for py in 0..16 {
            for px in 0..10 {
                let x = (f64::from(px) + 0.5) / 2.0;
                let y = (f64::from(py) + 0.5) / 2.0;
                if is_full(krypton_pixel_alpha(&rows, x, y, 2)) {
                    full += 1;
                }
            }
        }
        assert!(
            full > 20,
            "{c} keeps its whole letter at scale 2 ({full} full px)"
        );
    }
}

#[test]
fn the_field_answers_none_where_the_face_answers_none() {
    // The domain agreement: the face's None chars carry no field to
    // render (the key-domain agreement keeps holding on the field's
    // own API surface — the blit asks the FACE, never the field).
    for c in ['$', '@', '!', '~', ' '] {
        assert!(oqs_glyph(c).is_none(), "{c} answers none");
    }
}

#[test]
#[ignore = "the local visual preview lane — the field's glyphs to stdout for the eye"]
fn field_grids_preview() {
    // The alpha grids at the reading scale (2) and the brand scale
    // (8): every pixel as one of ten shades, the curves' ramps
    // visible in the characters themselves.
    for (word, scale) in [("9g", 2), ("oq", 2), ("ecsa", 2), ("9g", 8), ("oQs", 8)] {
        let glyphs: Vec<[u8; 8]> = word.chars().filter_map(oqs_glyph).collect();
        println!("== {word} at scale {scale} ==");
        for r in 0..7 * scale {
            let mut line = String::new();
            for g in &glyphs {
                for c in 0..5 * scale {
                    let x = (f64::from(c) + 0.5) / f64::from(scale);
                    let y = (f64::from(r) + 0.5) / f64::from(scale);
                    let a = krypton_pixel_alpha(g, x, y, scale);
                    let shade = " .:-=+*#%@"
                        .chars()
                        .nth((a * 9.0).round() as usize)
                        .unwrap();
                    line.push(shade);
                }
                line.push_str("  ");
            }
            println!("{line}");
        }
    }
}
