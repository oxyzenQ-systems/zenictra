// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The backdrop's pins, part five: the blackhole (night-cafe-8, the
//! owner's named pick after the still sky's 5/10) — the pure law at
//! the stage's center, the hole black on black, the ring hugging the
//! horizon, the glow leaning, the ink the mid twin, the rendered
//! stage exactly the law, the pick named, and the window's own seat
//! under it.

use super::*;

/// The stage the pins read: the shipped 554x281 viewport.
const STAGE_SIZE: (i32, i32) = (554, 281);

#[test]
fn the_blackhole_is_a_pure_function_of_the_pixels_place() {
    // The owner's word: "the center circle, the hole, black matching
    // the default black background; the circle/ring around it and the
    // event horizon dynamic, following the theme."
    let (sw, sh) = STAGE_SIZE;
    let hole = hole_radius(sw, sh);
    assert!(
        (hole - HOLE_SHARE * 281.0).abs() < 1e-9,
        "the hole is a share of the stage's SHORT side: {hole}"
    );
    assert!(
        (hole_radius(300, 600) - HOLE_SHARE * 300.0).abs() < 1e-9,
        "whichever side is short"
    );
    assert_eq!(hole_radius(0, 10), 0.0, "no stage, no hole");
    assert_eq!(
        blackhole_weight(10, 10, 0, 10),
        0.0,
        "no hole: every pixel black"
    );
    // The stage's center (277, 140.5): the hole is black to within a
    // pixel of its edge; the ring's light rises over that pixel, peaks
    // at the horizon's own radius and falls outward over its width.
    let law = |x: i32, y: i32| blackhole_weight(x, y, sw, sh);
    assert_eq!(law(277, 140), 0.0, "the center is black");
    assert_eq!(law(277 + 40, 140), 0.0, "forty pixels out, still the hole");
    assert_eq!(law(277 - 40, 140), 0.0, "and to the left");
    assert_eq!(law(277, 140 + 40), 0.0, "and above");
    assert_eq!(law(277, 140 - 40), 0.0, "and below");
    // The radial profile to the RIGHT of the center along row 140:
    // the pixel centers sit at d = px + 0.5 - 277.
    let d_of = |px: i32| f64::from(px) + 0.5 - 277.0;
    // the last pixel whose CENTER sits inside the ramp's start
    let inner_edge = 277 + ((hole - RING_INNER) - 0.5).floor() as i32;
    assert!(
        d_of(inner_edge) <= hole - RING_INNER && law(inner_edge, 140) == 0.0,
        "the last pixel inside the ramp's start is black: d {}",
        d_of(inner_edge)
    );
    let mut peak = (0.0_f64, 0_i32);
    for px in 277..sw {
        let w = law(px, 140);
        if w > peak.0 {
            peak = (w, px);
        }
    }
    assert!(
        (peak.0 - (0.5 + 0.5 * (std::f64::consts::PI * 0.3 / RING_WIDTH).cos())).abs() < 1e-9
            && peak.1 == 333,
        "the ring peaks at the horizon's radius on this row (d 56.5 vs the hole {hole}): {peak:?}"
    );
    assert!(
        (peak.0 - 0.98).abs() < 0.01,
        "the ring's peak reads near its full light: {peak:?}"
    );
    // d 55.5: a third of the way up the one-pixel ramp.
    assert!(
        law(277 + 55, 140) > 0.1 && law(277 + 55, 140) < 0.3,
        "the ramp's first lit pixel: a whisper of the ring, never a step ({})",
        law(277 + 55, 140)
    );
    // Past the ring the glow decays monotonically outward, and it
    // LEANS: the approaching side (the stage's right) glows brighter
    // than the far side at the same radius by the lean's own ratio.
    let mut last = f64::INFINITY;
    for px in (277 + 62)..sw {
        let w = law(px, 140);
        assert!(
            w <= last + 1e-12,
            "the glow decays outward: {w} after {last}"
        );
        last = w;
    }
    let near = law(277 + 80, 140);
    let far = law(277 - 81, 140);
    assert!(
        ((near / far) - (1.0 + HORIZON_LEAN) / (1.0 - HORIZON_LEAN)).abs() < 1e-9,
        "the glow leans toward its approaching side: {near} vs {far}"
    );
    assert!(
        near > 0.0 && near < HORIZON_PEAK,
        "the glow never reaches its peak past the ring ({near})"
    );
    let e_fold = law(277 + 80 + HORIZON_REACH as i32, 140);
    assert!(
        ((near / e_fold) - std::f64::consts::E).abs() < 1e-9,
        "the glow's e-fold is its reach: {near} -> {e_fold}"
    );
    // Symmetric in y (the lean is the x axis's alone), bounded, and
    // black far from the hole: the stage's corners are the void.
    for k in 1..=60 {
        let (x, y) = (277 + 70, 140);
        assert!(
            (law(x, y + k) - law(x, y - k)).abs() < 1e-12,
            "symmetric about the stage's middle row at k {k}"
        );
    }
    assert_eq!(law(0, 0), 0.0, "the corner is the void");
    assert_eq!(law(sw - 1, sh - 1), 0.0, "and the far corner");
    for y in 0..sh {
        for x in 0..sw {
            let w = law(x, y);
            assert!(
                (0.0..=1.0).contains(&w),
                "never negative, never above one at ({x},{y}): {w}"
            );
        }
    }
    // The ink: the live color's RING twin, a quarter short of the
    // plates' own light (brighter than the star fields' mid twin).
    let purple = Rgb::parse("#a855f7").expect("the brand purple parses");
    assert_eq!(
        backdrop_ink(WindowBackdrop::BlackHole, purple),
        ring_ink(purple),
        "the blackhole wears the ring twin"
    );
    assert!(
        ring_ink(purple).r > mid_ink(purple).r && ring_ink(purple).r < purple.r,
        "the ring twin sits between the mid twin and the live color"
    );
}

#[cfg(not(miri))]
#[test]
fn the_blackhole_renders_exactly_its_law_on_a_black_stage() {
    // Rendered on the shipped stage: every pixel the LUT at the
    // law's weight — the hole and the void the painter's own opaque
    // black, the ring at the ink — and an exclusion never written.
    let (w, h) = STAGE_SIZE;
    let purple = Rgb::parse("#a855f7").expect("the brand purple parses");
    let variant = WindowBackdrop::BlackHole;
    let ink = backdrop_ink(variant, purple);
    let lut = backdrop_lut_for(ink);
    let sentinel = 0x5A_A5_12_34;
    let exclusion = (0, 0, 60, 40);
    let mut px = vec![sentinel; (w * h) as usize];
    paint_window_backdrop(&mut px, w, h, (0, 0, w, h), &[exclusion], variant, ink, 1.0);
    let black = premultiplied(BLACK, 1.0);
    let ink_px = premultiplied(ink, 1.0);
    let (mut lit, mut ring, mut hole_black, mut brightest) = (0, 0, 0, 0u32);
    for y in 0..h {
        for x in 0..w {
            let inside = (0..60).contains(&x) && (0..40).contains(&y);
            let pixel = px[(y * w + x) as usize];
            if inside {
                assert_eq!(pixel, sentinel, "the exclusion survives at ({x},{y})");
                continue;
            }
            let w_law = blackhole_weight(x, y, w, h);
            assert_eq!(
                pixel,
                premultiplied(ink_at(w_law, &lut), 1.0),
                "the law at ({x},{y}) (w {w_law:.3})"
            );
            if w_law > 0.0 {
                lit += 1;
            } else {
                assert_eq!(
                    pixel, black,
                    "the hole and the void are the painter's black"
                );
                let d = ((x as f64) + 0.5 - f64::from(w) / 2.0)
                    .hypot(f64::from(y) + 0.5 - f64::from(h) / 2.0);
                if d < hole_radius(w, h) - RING_INNER {
                    hole_black += 1;
                }
            }
            if w_law >= 0.9 {
                ring += 1;
                let d = ((x as f64) + 0.5 - f64::from(w) / 2.0)
                    .hypot(f64::from(y) + 0.5 - f64::from(h) / 2.0);
                assert!(
                    (d - hole_radius(w, h)).abs() <= 1.0,
                    "the ring hugs the horizon: d {d}"
                );
            }
            let v = pixel;
            brightest = brightest.max(((v >> 16) & 0xFF) + ((v >> 8) & 0xFF) + (v & 0xFF));
        }
    }
    assert!(lit > 2_000, "the blackhole lights the stage ({lit} pixels)");
    // The horizon's circumference is 353 px; the pixel grid counts
    // the ring's 0.9+ band at 422 on this stage (measured, pinned).
    assert!(
        (300..=520).contains(&ring),
        "the ring is a thin closed loop of about the horizon's circumference ({ring} pixels at 0.9+)"
    );
    assert!(
        hole_black > 9_000,
        "the hole is a black disk, not a point ({hole_black} black pixels inside)"
    );
    let ink_sum = (u32::from(ink.r) + u32::from(ink.g) + u32::from(ink.b)) * 9 / 10;
    assert!(
        brightest >= ink_sum,
        "the brightest stage pixel is the ring's own ink ({brightest} vs {ink_sum})"
    );
    let _ = ink_px;
}

#[test]
fn the_blackhole_is_the_active_pick() {
    // night-cafe-8: the still sky's 5/10 and the owner's named pick.
    assert_eq!(
        WINDOW_BACKDROP,
        WindowBackdrop::BlackHole,
        "the owner's named pick: the blackhole"
    );
    // The LUT's last entry is the ink itself: the ring's full weight
    // reads the mid twin, never brighter.
    let purple = Rgb::parse("#a855f7").expect("the brand purple parses");
    let ink = backdrop_ink(WindowBackdrop::BlackHole, purple);
    let lut = backdrop_lut_for(ink);
    assert_eq!(ink_at(1.0, &lut), ink, "weight one is the ink");
    assert_eq!(ink_at(0.0, &lut), BLACK, "weight zero is black");
}

#[cfg(not(miri))]
#[test]
fn the_blackhole_paints_the_viewports_stage_and_yields_to_the_cells() {
    // The window's own seat under the pick: the solo stage at the
    // real viewport lights EXACTLY the law's lit pixels that fall
    // outside the cells' rects — counted from the rects themselves —
    // and the cells' rects stay untouched (the frame's black-backed
    // plates show through).
    let (w, h) = (1920, 1200);
    let s = testkit::style();
    let view = testkit::window_view();
    let (panel, _grip, cells, _labels) = window_surface_centered(&view, w, h);
    let (viewport_top, viewport_bottom) = window_viewport(panel);
    let sh = viewport_bottom - viewport_top;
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
        WINDOW_BACKDROP,
        backdrop_ink(WINDOW_BACKDROP, s.gradient_start),
        1.0,
    );
    let lit_solo = (viewport_top..viewport_bottom)
        .flat_map(|y| (panel.0..panel.0 + panel.2).map(move |x| (x, y)))
        .filter(|&(x, y)| solo[(y * w + x) as usize] & 0xFF_FF_FF != 0)
        .count();
    // A lit pixel is one the LUT lights (the glow's far tail reads
    // black) — the same resolution the paint rides.
    let ink = backdrop_ink(WINDOW_BACKDROP, s.gradient_start);
    let lut = backdrop_lut_for(ink);
    let lit = |x: i32, y: i32| ink_at(blackhole_weight(x, y, panel.2, sh), &lut) != BLACK;
    let mut expected = 0;
    for y in 0..sh {
        for x in 0..panel.2 {
            if lit(x, y) {
                expected += 1;
            }
        }
    }
    let under_cell = |x: i32, y: i32| {
        let (lx, ly) = (x + panel.0, y + viewport_top);
        cells.iter().any(|c| {
            let (cx, cy, cw, ch) = c.rect;
            (cx..cx + cw).contains(&lx) && (cy..cy + ch).contains(&ly)
        })
    };
    let caught = (0..sh)
        .flat_map(|y| (0..panel.2).map(move |x| (x, y)))
        .filter(|&(x, y)| lit(x, y) && under_cell(x, y))
        .count();
    assert!(lit_solo > 0, "the blackhole lights the viewport");
    assert_eq!(
        lit_solo,
        expected - caught,
        "exactly the law's lit pixels outside the cells' rects light the viewport"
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
