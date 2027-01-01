// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The backdrop lane's pins, part four: the star fields — night-cafe-7's
//! two candidates for the owner's pick, the still sky and the
//! settling dust. The pure laws (a pure hash of the pixel, the even
//! sky, the graded dust) and the rendered stage (points on a black
//! stage, exactly the law, yielding to the cells, never outside the
//! viewport). Split at the file cap (the 600-LOC law).

// Part one's own law: the parent's glob, the only import shape both
// bins' mounts resolve identically (crate-absolute paths die in the
// spike; the parent's private use'd names die explicit).

use super::*;

const STAGE: (i32, i32, i32, i32) = (0, 0, 554, 281);

/// One star-field law: a pure function of a stage-local pixel (the
/// dust's reads the shipped stage's height through a named item).
type StarLaw = fn(i32, i32) -> f64;

/// The two laws as named items over the shipped stage (an array of
/// closures capturing a height would be two types).
fn sky_law(x: i32, y: i32) -> f64 {
    sky_weight(x, y)
}
fn dust_law(x: i32, y: i32) -> f64 {
    dust_weight(x, y, STAGE.3)
}

fn stars_of(
    field: impl Fn(i32, i32) -> f64,
    (x0, y0, x1, y1): (i32, i32, i32, i32),
) -> Vec<(i32, i32, f64)> {
    (y0..y1)
        .flat_map(|y| (x0..x1).map(move |x| (x, y)))
        .filter_map(|(x, y)| {
            let w = field(x, y);
            (w > 0.0).then_some((x, y, w))
        })
        .collect()
}

#[test]
fn the_still_sky_is_a_pure_function_of_the_pixel() {
    // night-cafe-7, the still sky (the owner's named pick): a star
    // where the hash of the pixel's place says so — one in SKY_DEN — carrying a magnitude in the
    // sky's band, the void exactly zero. Pure: the same pixel answers
    // the same weight twice, and the answer reads the pixel's place
    // and nothing else (no stage size in the signature).
    let stars = stars_of(sky_weight, (0, 0, 554, 281));
    let expected = 554.0 * 281.0 / f64::from(SKY_DEN);
    assert!(
        stars.len() as f64 >= expected * 0.8 && stars.len() as f64 <= expected * 1.2,
        "the sky carries about one star per SKY_DEN pixels: {} against {expected}",
        stars.len()
    );
    for (x, y, w) in &stars {
        assert!(
            (SKY_MAG_FLOOR..=1.0).contains(w),
            "a star's magnitude rides the sky's band: {w}"
        );
        assert_eq!(sky_weight(*x, *y), *w, "pure: the same pixel answers twice");
    }
    let (min, max) = (
        stars.iter().map(|s| s.2).fold(f64::INFINITY, f64::min),
        stars.iter().map(|s| s.2).fold(f64::NEG_INFINITY, f64::max),
    );
    assert!(
        min <= SKY_MAG_FLOOR + 0.05 && max >= 0.95,
        "the magnitudes spread evenly: {min} .. {max}"
    );
    // Even: the top and the bottom half share the stars near the
    // middle — no gradient hides in the field (the settling dust is
    // the graded candidate).
    let top = stars.iter().filter(|s| s.1 < 140).count();
    let share = top as f64 / stars.len() as f64;
    assert!(
        (0.4..=0.6).contains(&share),
        "the still sky is even top to bottom: {share}"
    );
    // The luminosity law: few bright, many faint — under a sixth of
    // the stars read above 0.9 of the ink, more than a third sit under
    // half the law's own draw (the floor plus a quarter of its span at
    // the square power) — the field reads as a sky, never as even
    // noise (the first cut's even draw).
    let bright = stars.iter().filter(|s| s.2 >= 0.9).count();
    let half_draw = 0.5_f64.powf(SKY_MAG_POWER);
    let faint = stars
        .iter()
        .filter(|s| s.2 <= SKY_MAG_FLOOR + (1.0 - SKY_MAG_FLOOR) * half_draw)
        .count();
    assert!(
        (bright as f64 / stars.len() as f64) < 1.0 / 6.0,
        "few stars read bright: {bright} of {}",
        stars.len()
    );
    assert!(
        (faint as f64 / stars.len() as f64) > 1.0 / 3.0,
        "many stars read faint: {faint} of {}",
        stars.len()
    );
    // The void is exactly zero, never a whisper: a non-star pixel is
    // byte-black by the law, before the painter reads it.
    for (x, y) in [(0, 0), (1, 1), (276, 140), (553, 280)] {
        if stars.iter().any(|s| s.0 == x && s.1 == y) {
            continue;
        }
        assert_eq!(
            sky_weight(x, y),
            0.0,
            "the void is exactly zero at ({x},{y})"
        );
    }
    // Stability under a resize, by construction: the field reads the
    // pixel's place and nothing else — the same pixel answers the same
    // star whatever the stage grows to (no size in the signature).
    for (x, y) in [(10, 10), (300, 200), (553, 280)] {
        assert_eq!(
            sky_weight(x, y),
            sky_weight(x, y),
            "the field is a function of the place"
        );
    }
}

#[test]
fn the_settling_dust_grades_from_the_sky_to_the_floor() {
    // night-cafe-7, the settling dust (the second candidate, not the
    // pick): the sky's own stars at the ceiling, denser toward the
    // floor — a gradient made of points. Pure.
    let sh = 281;
    // At the ceiling the dust IS the sky (DUST_TOP over SKY_DEN: the
    // same presence test on the same hash).
    for x in 0..554 {
        let sky = sky_weight(x, 0);
        let dust = dust_weight(x, 0, sh);
        assert_eq!(
            sky > 0.0,
            dust > 0.0,
            "the ceiling row carries the sky's own stars at x {x}"
        );
        if sky > 0.0 {
            assert_eq!(sky, dust, "the ceiling's star keeps its magnitude");
        }
    }
    // The density rises toward the floor, band by band.
    let band = |y0: i32, y1: i32| stars_of(|x, y| dust_weight(x, y, sh), (0, y0, 554, y1)).len();
    let (top, middle, bottom) = (band(0, 94), band(94, 188), band(188, 281));
    assert!(
        top < middle && middle < bottom,
        "the dust settles: {top} then {middle} then {bottom} motes"
    );
    // The very last row carries DUST_FLOOR over SKY_DEN of the hash:
    // its presence count sits near the law's fraction.
    let last = stars_of(|x, y| dust_weight(x, y, sh), (0, 280, 554, 281)).len();
    let expected = 554.0 * f64::from(DUST_FLOOR) / f64::from(SKY_DEN);
    assert!(
        (last as f64 - expected).abs() <= expected * 0.5 + 2.0,
        "the floor row's density is the law's: {last} against {expected}"
    );
    // A mote carries the sky's magnitudes; the void is exactly zero.
    for (_, _, w) in stars_of(|x, y| dust_weight(x, y, sh), (0, 0, 554, 281)) {
        assert!(
            (SKY_MAG_FLOOR..=1.0).contains(&w),
            "a mote rides the sky's band: {w}"
        );
    }
    // The grade reads the stage's height: the same pixel grades
    // differently on a stage twice as tall.
    let tall = dust_weight(100, 200, sh * 2);
    let short = dust_weight(100, 200, sh);
    assert!(
        tall <= short,
        "a deeper pixel (by its own stage's measure) is no likelier to carry dust"
    );
}

#[cfg(not(miri))]
#[test]
fn the_star_fields_render_on_a_black_stage_and_yield_to_the_cells() {
    // night-cafe-7, rendered: each field paints EXACTLY its law —
    // every star the law names, at the law's color (the LUT at the
    // star's weight, no dither), every other pixel byte-black — and
    // yields to the machinery's rects: nothing lights inside an
    // exclusion. The two candidates, the same instrument.
    let (w, h) = (554, 281);
    let purple = Rgb::parse("#a855f7").expect("the brand purple parses");
    let ink = backdrop_ink(WindowBackdrop::StillSky, purple);
    let lut = backdrop_lut_for(ink);
    let laws: [(WindowBackdrop, StarLaw); 2] = [
        (WindowBackdrop::StillSky, sky_law),
        (WindowBackdrop::SettlingDust, dust_law),
    ];
    for (variant, law) in laws {
        let stars = stars_of(law, (0, 0, w, h));
        assert!(!stars.is_empty(), "{variant:?} lights the stage");
        // The exclusion: a machinery rect (a cell's own) keeps its
        // black-backed stage.
        let exclusion = (100, 100, 120, 26);
        // The buffer starts as a SENTINEL word: the exclusion must keep
        // its bytes UNTOUCHED (the painter never writes a machinery
        // rect — the frame's own black-backed plate shows through).
        let sentinel = 0x5A_A5_12_34;
        let mut px = vec![sentinel; (w * h) as usize];
        paint_window_backdrop(
            &mut px,
            w,
            h,
            STAGE,
            &[exclusion],
            variant,
            ink,
            1.0,
            HorizonRoll::FLAT,
        );
        let mut lit = 0;
        for y in 0..h {
            for x in 0..w {
                let pixel = px[(y * w + x) as usize];
                let inside = (exclusion.0..exclusion.0 + exclusion.2).contains(&x)
                    && (exclusion.1..exclusion.1 + exclusion.3).contains(&y);
                let star = law(x, y);
                if star > 0.0 && !inside {
                    lit += 1;
                    assert_eq!(
                        pixel,
                        premultiplied(ink_at(star, &lut), 1.0),
                        "{variant:?}: the star at ({x},{y}) paints the LUT at its own weight"
                    );
                } else if inside {
                    // The exclusion keeps its bytes untouched — the
                    // sentinel survives whole.
                    assert_eq!(
                        pixel, sentinel,
                        "{variant:?}: the exclusion is never written at ({x},{y})"
                    );
                } else {
                    // The void is the painter's own OPAQUE black (the
                    // stage is copied whole over the frame) — never a
                    // lit byte.
                    assert_eq!(
                        pixel,
                        premultiplied(BLACK, 1.0),
                        "{variant:?}: the void stays the painter's black at ({x},{y})"
                    );
                }
            }
        }
        let expected = stars
            .iter()
            .filter(|s| !(100..220).contains(&s.0) || !(100..126).contains(&s.1))
            .count();
        assert_eq!(
            lit, expected,
            "{variant:?}: exactly the law's stars outside the exclusion paint"
        );
    }
}

#[cfg(not(miri))]
#[test]
fn the_star_field_paints_the_viewports_stage_and_yields_to_the_cells() {
    // night-cafe-7, the window's own seat under the ACTIVE pick: the
    // solo stage at the real viewport (the very stage the frame copies
    // its spans from) lights EXACTLY the law's stars that fall outside
    // the cells' rects — counted from the rects themselves — and the
    // cells' rects stay untouched (the frame's black-backed plates
    // show through). The frame's wearing of this stage is the active
    // pick's own pin (part two). night-cafe-8: the star fields stay
    // implemented candidates one word away, so the pin reads EACH of
    // them at the seat (the pick moved to the blackhole — part five).
    for pick in [WindowBackdrop::StillSky, WindowBackdrop::SettlingDust] {
        let (w, h) = (1920, 1200);
        let s = testkit::style();
        let view = testkit::window_view();
        let (panel, _grip, cells, _labels) = window_surface_centered(&view, w, h);
        let (viewport_top, viewport_bottom) = window_viewport(panel);
        let mut solo = vec![0u32; (w * h) as usize];
        let exclusions: Vec<(i32, i32, i32, i32)> = cells.iter().map(|c| c.rect).collect();
        paint_window_backdrop(
            &mut solo,
            w,
            h,
            (
                panel.0,
                viewport_top,
                panel.2,
                viewport_bottom - viewport_top,
            ),
            &exclusions,
            pick,
            backdrop_ink(pick, s.gradient_start),
            1.0,
            HorizonRoll::FLAT,
        );
        let sh = viewport_bottom - viewport_top;
        // A lit pixel reads by its OWN channels (the void is the painter's
        // opaque black, never a zero word).
        let lit_solo = (viewport_top..viewport_bottom)
            .flat_map(|y| (panel.0..panel.0 + panel.2).map(move |x| (x, y)))
            .filter(|&(x, y)| solo[(y * w + x) as usize] & 0xFF_FF_FF != 0)
            .count();
        let stars = stars_of(
            |x, y| match pick {
                WindowBackdrop::StillSky => sky_weight(x, y),
                WindowBackdrop::SettlingDust => dust_weight(x, y, sh),
                _ => 0.0,
            },
            (0, 0, panel.2, sh),
        );
        assert!(lit_solo > 0, "the field lights the viewport");
        // The cells' rects catch the stars that fall under them — counted
        // from the rects themselves (the stage-local star carried to its
        // window seat), never searched: exactly the law's stars outside the
        // rects light the solo stage, and the rects stay the buffer's zero.
        let under_cell = |x: i32, y: i32| {
            let (lx, ly) = (x + panel.0, y + viewport_top);
            cells.iter().any(|c| {
                let (cx, cy, cw, ch) = c.rect;
                (cx..cx + cw).contains(&lx) && (cy..cy + ch).contains(&ly)
            })
        };
        let caught = stars.iter().filter(|s| under_cell(s.0, s.1)).count();
        assert_eq!(
            lit_solo,
            stars.len() - caught,
            "exactly the stars outside the cells' rects light the viewport"
        );
        for c in &cells {
            let (cx, cy, cw, ch) = c.rect;
            for y in cy.max(viewport_top)..(cy + ch).min(viewport_bottom) {
                for x in cx..cx + cw {
                    assert_eq!(
                        solo[(y * w + x) as usize],
                        0,
                        "the cell '{}' keeps its rect untouched at ({x},{y})",
                        c.word
                    );
                }
            }
        }
    }
}
