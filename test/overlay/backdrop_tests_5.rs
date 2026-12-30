// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The backdrop's pins, part five: the blackhole (night-cafe-8, the
//! owner's named pick after the still sky's 5/10) — the pure law at
//! the stage's center, the hole black on black, the ring hugging the
//! horizon, the glow leaning, the ink the mid twin, the rendered
//! stage exactly the law, the pick named, and the window's own seat
//! under it. night-cybermaster-4 adds the see-saw's pins: the event
//! horizon's line pivots around a ring that never moves, the rest
//! line is level, the field off the line is the pre-see-saw law
//! byte for byte, and the paint reads the frame's attitude.

use super::*;

/// The blackhole's law as it stood BEFORE the see-saw (night-cafe-8:
/// the ring and the leaning glow alone), an independent replica the
/// pins compare the live law against wherever the line is absent.
fn pre_seesaw_law(x: i32, y: i32, sw: i32, sh: i32) -> f64 {
    let dx = f64::from(x) + 0.5 - f64::from(sw) / 2.0;
    let dy = f64::from(y) + 0.5 - f64::from(sh) / 2.0;
    let d = (dx * dx + dy * dy).sqrt();
    ring_glow(d, dx, hole_radius(sw, sh))
}

/// The ring and the leaning glow at a radius, for a pixel whose
/// offset along the glow's axis is `axis` (dx on the rest line; the
/// tilted axis's u under a roll - the glow's lean rides the line's
/// axis).
fn ring_glow(d: f64, axis: f64, hole: f64) -> f64 {
    if d <= hole - RING_INNER {
        return 0.0;
    }
    let ring = if d <= hole {
        0.5 + 0.5 * (std::f64::consts::PI * (d - hole) / RING_INNER).cos()
    } else if d < hole + RING_WIDTH {
        0.5 + 0.5 * (std::f64::consts::PI * (d - hole) / RING_WIDTH).cos()
    } else {
        0.0
    };
    let reach = d - hole - RING_WIDTH;
    let glow = if d <= hole || reach > 5.0 * HORIZON_REACH {
        0.0
    } else {
        HORIZON_PEAK * (-reach / HORIZON_REACH).exp() * (1.0 + HORIZON_LEAN * axis / d)
    };
    ring.max(glow).clamp(0.0, 1.0)
}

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
        blackhole_weight(10, 10, 0, 10, HorizonRoll::FLAT),
        0.0,
        "no hole: every pixel black"
    );
    // The stage's center (277, 140.5): the hole is black to within a
    // pixel of its edge; the ring's light rises over that pixel, peaks
    // at the horizon's own radius and falls outward over its width.
    // The profile is read DOWN the stage's middle column, across the
    // rest line (night-cybermaster-4: along the line's own axis the
    // event horizon's arms leave the ring and meet its light there;
    // the ring's own law reads clean across the axis).
    let law = |x: i32, y: i32| blackhole_weight(x, y, sw, sh, HorizonRoll::FLAT);
    assert_eq!(law(277, 140), 0.0, "the center is black");
    assert_eq!(law(277 + 40, 140), 0.0, "forty pixels out, still the hole");
    assert_eq!(law(277 - 40, 140), 0.0, "and to the left");
    assert_eq!(law(277, 140 + 40), 0.0, "and above");
    assert_eq!(law(277, 140 - 40), 0.0, "and below");
    // The column's pixel centers sit at dy = k (the stage's center
    // is its half-sum, 140.5): d = sqrt(k^2 + 0.25).
    let d_of = |k: i32| ((f64::from(k)).powi(2) + 0.25).sqrt();
    // the last pixel whose CENTER sits inside the ramp's start
    let inner_edge = ((hole - RING_INNER).powi(2) - 0.25).sqrt().floor() as i32;
    assert!(
        d_of(inner_edge) <= hole - RING_INNER && law(277, 140 + inner_edge) == 0.0,
        "the last pixel inside the ramp's start is black: d {}",
        d_of(inner_edge)
    );
    let mut peak = (0.0_f64, 0_i32);
    for k in 0..sh {
        let w = law(277, 140 + k);
        if w > peak.0 {
            peak = (w, k);
        }
    }
    let peak_d = d_of(peak.1);
    assert!(
        (peak.0 - (0.5 + 0.5 * (std::f64::consts::PI * (peak_d - hole) / RING_WIDTH).cos())).abs()
            < 1e-9
            && (peak_d - hole).abs() < 1.0,
        "the ring peaks at the horizon's radius down this column (d {peak_d} vs the hole {hole}): {peak:?}"
    );
    // The inner ramp's first lit pixel: d 55.5 on the rest line's row
    // (inside the hole the line is nothing, the ramp the ring's own) -
    // a third of the way up the one-pixel ramp, never a step.
    assert!(
        law(277 + 55, 140) > 0.1 && law(277 + 55, 140) < 0.3,
        "the ramp's first lit pixel: a whisper of the ring, never a step ({})",
        law(277 + 55, 140)
    );
    // Past the ring the glow decays monotonically outward.
    let mut last = f64::INFINITY;
    for k in 62..sh {
        let w = law(277, 140 + k);
        assert!(
            w <= last + 1e-12,
            "the glow decays outward: {w} after {last}"
        );
        last = w;
    }
    // The glow LEANS: a row a hundred pixels below the rest line (the
    // line's halo is absent there) reads the approaching side brighter
    // than the far side at the same radius by the lean's own ratio.
    let (near, far) = (law(277 + 80, 240), law(277 - 81, 240));
    let lean_at = 1.0 + HORIZON_LEAN * 80.5 / (80.5_f64.powi(2) + 100.0_f64.powi(2)).sqrt();
    assert!(
        ((near / far) - lean_at / (2.0 - lean_at)).abs() < 1e-9,
        "the glow leans toward its approaching side: {near} vs {far}"
    );
    assert!(
        near > 0.0 && near < HORIZON_PEAK,
        "the glow never reaches its peak past the ring ({near})"
    );
    let e_fold = law(277 + 80 + HORIZON_REACH as i32, 240);
    // Off the line the law is the pre-see-saw law byte for byte.
    for y in 0..sh {
        for x in 0..sw {
            let across = (f64::from(y) + 0.5 - f64::from(sh) / 2.0).abs();
            if across > 6.0 * LINE_HALO_HALF {
                assert_eq!(
                    law(x, y),
                    pre_seesaw_law(x, y, sw, sh),
                    "off the line at ({x},{y}) the law is the pre-see-saw law"
                );
            }
        }
    }
    let _ = e_fold;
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
    paint_window_backdrop(
        &mut px,
        w,
        h,
        (0, 0, w, h),
        &[exclusion],
        variant,
        ink,
        1.0,
        HorizonRoll::FLAT,
    );
    let black = premultiplied(BLACK, 1.0);
    let ink_px = premultiplied(ink, 1.0);
    let (mut lit, mut ring, mut roots, mut hole_black, mut brightest) = (0, 0, 0, 0, 0u32);
    for y in 0..h {
        for x in 0..w {
            let inside = (0..60).contains(&x) && (0..40).contains(&y);
            let pixel = px[(y * w + x) as usize];
            if inside {
                assert_eq!(pixel, sentinel, "the exclusion survives at ({x},{y})");
                continue;
            }
            let w_law = blackhole_weight(x, y, w, h, HorizonRoll::FLAT);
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
                let d = ((x as f64) + 0.5 - f64::from(w) / 2.0)
                    .hypot(f64::from(y) + 0.5 - f64::from(h) / 2.0);
                if (d - hole_radius(w, h)).abs() <= 1.0 {
                    ring += 1;
                } else {
                    // night-cybermaster-4: the full-light set grows by
                    // the approaching arm's ROOT alone - on the rest
                    // line's axis, outside the ring, where the line
                    // meets the ring's light and never rises past it.
                    let dx = x as f64 + 0.5 - f64::from(w) / 2.0;
                    let dy = y as f64 + 0.5 - f64::from(h) / 2.0;
                    assert!(
                        dy.abs() <= 2.5 && dx >= hole_radius(w, h) - 1.0,
                        "a full-light pixel off the horizon is the approaching arm's root: ({x},{y})"
                    );
                    roots += 1;
                }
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
        (1..=200).contains(&roots),
        "the approaching arm's root meets the ring's light ({roots} pixels at 0.9+ off the horizon)"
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
        HorizonRoll::FLAT,
    );
    let lit_solo = (viewport_top..viewport_bottom)
        .flat_map(|y| (panel.0..panel.0 + panel.2).map(move |x| (x, y)))
        .filter(|&(x, y)| solo[(y * w + x) as usize] & 0xFF_FF_FF != 0)
        .count();
    // A lit pixel is one the LUT lights (the glow's far tail reads
    // black) — the same resolution the paint rides.
    let ink = backdrop_ink(WINDOW_BACKDROP, s.gradient_start);
    let lut = backdrop_lut_for(ink);
    let lit = |x: i32, y: i32| {
        ink_at(blackhole_weight(x, y, panel.2, sh, HorizonRoll::FLAT), &lut) != BLACK
    };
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

/// The event horizon's line alone, an independent replica of the law
/// in `window_fields.rs` (the arms' exponential, the eased void cut,
/// the core and its halo, the lean) for a pixel outside the hole.
fn line_replica(d: f64, u: f64, v: f64, hole: f64) -> f64 {
    if d <= hole || v.abs() > 6.0 * LINE_HALO_HALF {
        return 0.0;
    }
    let e_fold = LINE_REACH_SHARE * hole;
    let reach = (u.abs() - hole).max(0.0);
    let cut = if reach <= 4.0 * e_fold {
        1.0
    } else if reach < 5.0 * e_fold {
        let t = reach / e_fold - 4.0;
        1.0 - t * t * (3.0 - 2.0 * t)
    } else {
        return 0.0;
    };
    let core = v / LINE_CORE_HALF;
    let halo = v / LINE_HALO_HALF;
    let across = (-(core * core)).exp() + LINE_HALO_SHARE * (-(halo * halo)).exp();
    LINE_PEAK * cut * (-reach / e_fold).exp() * across * (1.0 + HORIZON_LEAN * u / d)
}

/// The brightness of a premultiplied pixel: its channels' sum.
fn light(pixel: u32) -> u32 {
    ((pixel >> 16) & 0xFF) + ((pixel >> 8) & 0xFF) + (pixel & 0xFF)
}

#[test]
fn the_line_pivots_around_a_still_ring() {
    // night-cybermaster-4, the owner's ask: the ring never moves, the
    // event horizon's line does - a lever around the hole. The rest
    // line is level (the field mirrors about the stage's middle row),
    // the hole and the ring's inner ramp weigh the same at EVERY
    // attitude (a circle has none), a tilt carries the light from the
    // rest line's axis to the tilted one, the approaching arm is the
    // brighter, the arms end on nothing before the stage's edge, and
    // the whole field on the axis is the law's replica exactly.
    let (sw, sh) = STAGE_SIZE;
    let hole = hole_radius(sw, sh);
    let flat = HorizonRoll::FLAT;
    let sixty = HorizonRoll::from_angle(60.0_f64.to_radians());
    let law = |x: i32, y: i32, roll: HorizonRoll| blackhole_weight(x, y, sw, sh, roll);
    for y in 0..sh {
        for x in 0..sw {
            assert_eq!(
                law(x, y, flat),
                law(x, sh - 1 - y, flat),
                "the rest line is level: ({x},{y}) mirrors about the middle row"
            );
        }
    }
    let rolls = [
        flat,
        HorizonRoll::from_angle(30.0_f64.to_radians()),
        HorizonRoll::from_angle(-45.0_f64.to_radians()),
        sixty,
    ];
    let mut black_inside = 0;
    for y in 0..sh {
        for x in 0..sw {
            let dx = f64::from(x) + 0.5 - f64::from(sw) / 2.0;
            let dy = f64::from(y) + 0.5 - f64::from(sh) / 2.0;
            let d = (dx * dx + dy * dy).sqrt();
            if d <= hole {
                let w = law(x, y, flat);
                for roll in &rolls[1..] {
                    assert_eq!(law(x, y, *roll), w, "the ring has no attitude at ({x},{y})");
                }
                if d <= hole - RING_INNER {
                    assert_eq!(w, 0.0, "the hole is black at every attitude");
                    black_inside += 1;
                }
            }
        }
    }
    assert!(
        black_inside > 9_000,
        "the hole is a disk ({black_inside} pixels)"
    );
    // A tilt carries the light: the rest line's axis dims, the tilted
    // axis lights (a pixel on the 60-degree axis, u = 80).
    let (tx, ty) = (277 + 40, 140 + 69);
    assert!(
        law(277 + 80, 140, flat) > law(277 + 80, 140, sixty) + 0.1,
        "the rest line's axis dims under the tilt: {} vs {}",
        law(277 + 80, 140, flat),
        law(277 + 80, 140, sixty)
    );
    assert!(
        law(tx, ty, sixty) > law(tx, ty, flat) + 0.1,
        "the tilted axis lights: {} vs {}",
        law(tx, ty, sixty),
        law(tx, ty, flat)
    );
    assert!(
        law(277 + 80, 140, flat) > law(277 - 81, 140, flat),
        "the approaching arm is the brighter at the rest line"
    );
    // The whole law on and off the axis, at rest and tilted, is the
    // two replicas' maximum - the ring and glow exactly as before,
    // the line exactly its own law.
    for roll in [flat, sixty] {
        for y in 0..sh {
            for x in 0..sw {
                let dx = f64::from(x) + 0.5 - f64::from(sw) / 2.0;
                let dy = f64::from(y) + 0.5 - f64::from(sh) / 2.0;
                let d = (dx * dx + dy * dy).sqrt();
                let u = dx * roll.cos + dy * roll.sin;
                let v = dy * roll.cos - dx * roll.sin;
                let expected = ring_glow(d, u, hole)
                    .max(line_replica(d, u, v, hole))
                    .clamp(0.0, 1.0);
                assert!(
                    (law(x, y, roll) - expected).abs() < 1.0e-12,
                    "the law at ({x},{y}) under {:?}: {} vs {}",
                    roll,
                    law(x, y, roll),
                    expected
                );
            }
        }
    }
    // The arms end on nothing: on a wide stage whose glow is gone
    // past the arms, the line is present three e-folds out, fading
    // through the fifth, and exactly zero past it.
    let (bw, bh) = (1000, 500);
    let big_hole = hole_radius(bw, bh);
    let e_fold = LINE_REACH_SHARE * big_hole;
    let on_axis = |dx: f64| blackhole_weight(500 + dx as i32, 250, bw, bh, flat);
    let at = |folds: f64| on_axis(big_hole + folds * e_fold + 0.5);
    assert!(
        at(3.0) > 0.05,
        "the arm is present three e-folds out: {}",
        at(3.0)
    );
    assert!(
        at(4.0) > at(4.5) && at(4.5) > at(4.9),
        "the fifth fold eases the cut"
    );
    assert!(
        at(4.9) > 0.0,
        "and never steps: still a whisper before the end"
    );
    assert_eq!(
        at(5.5),
        0.0,
        "past the fifth fold the arm is exactly nothing"
    );
    assert_eq!(
        on_axis(490.0),
        0.0,
        "the stage's edge on the axis is the void"
    );
}

#[cfg(not(miri))]
#[test]
fn the_paint_reads_the_frames_attitude() {
    // The paint is pure in the attitude: the same attitude paints
    // byte for byte (the stage cache keys on it, so a hold and a
    // frozen drag's paced paints copy one stage), another attitude
    // paints another stage, the light moves from the rest line's
    // axis to the tilted one - and a rotation-free field never
    // notices a sweep.
    let (sw, sh) = STAGE_SIZE;
    let purple = Rgb::parse("#a855f7").expect("the brand purple parses");
    let render = |variant: WindowBackdrop, roll: HorizonRoll| {
        let ink = backdrop_ink(variant, purple);
        let mut px = vec![0u32; (sw * sh) as usize];
        paint_window_backdrop(
            &mut px,
            sw,
            sh,
            (0, 0, sw, sh),
            &[],
            variant,
            ink,
            1.0,
            roll,
        );
        px
    };
    let flat = HorizonRoll::FLAT;
    let sixty = HorizonRoll::from_angle(60.0_f64.to_radians());
    let (a, b, c) = (
        render(WindowBackdrop::BlackHole, flat),
        render(WindowBackdrop::BlackHole, flat),
        render(WindowBackdrop::BlackHole, sixty),
    );
    assert_eq!(a, b, "the same attitude paints byte for byte");
    assert_ne!(a, c, "a tilted attitude paints another stage");
    let idx = |x: i32, y: i32| (y * sw + x) as usize;
    assert!(
        light(a[idx(357, 140)]) > light(c[idx(357, 140)]),
        "the rest line's axis dims under the tilt in the paint"
    );
    assert!(
        light(c[idx(317, 209)]) > light(a[idx(317, 209)]),
        "the tilted axis lights in the paint"
    );
    assert_eq!(
        render(WindowBackdrop::StillSky, flat),
        render(WindowBackdrop::StillSky, sixty),
        "a rotation-free field never rebuilds for a sweep"
    );
}
