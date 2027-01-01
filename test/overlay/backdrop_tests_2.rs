// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The backdrop lane's pins, part two: the long-horizon stars —
//! night-cafe-5's own candidate, ONE line since night-cafe-6 (the
//! owner's review: "I want ONE horizontal line, big size, exactly
//! at the center position, and not just a plain line but a glowing,
//! shining effect"). The pure laws (the exact center, the bow,
//! the core, the halo, the ink), the rendered stage (one glowing line
//! on bytes, alone and worn by the window), and the pick. Split from
//! part one at the file cap (the 600-LOC law).

// Part one's own law: the parent's glob, the only import shape both
// bins' mounts resolve identically (crate-absolute paths die in the
// spike; the parent's private use'd names die explicit).

use super::*;

#[test]
fn the_horizon_sits_at_the_exact_center_and_bows_at_the_wings() {
    // night-cafe-6, the owner's words: "exactly at the center
    // position" and "the line's far left and right ends curve
    // downward" — the line's center is the stage's VERTICAL CENTER at
    // the center column (an odd height lands a pixel row dead on
    // it, an even one splits it between the two middle rows), and
    // it bows DOWNWARD by exactly [`HORIZON_SAG`] at the far left
    // and right — the planet's limb seen edge-on. Pure.
    for sh in [281_i32, 280, 53, 1] {
        let center = horizon_line_y(sh, 0.0);
        assert_eq!(
            center,
            f64::from(sh) / 2.0,
            "sh {sh}: the line's center is the stage's exact vertical center"
        );
        // The pixel-center truth: the midline is a whole pixel's
        // center on an odd stage (the ridge lands on one row) and
        // half a pixel off the nearest center on an even one (the
        // two middle rows share it symmetrically) — never further.
        let nearest = (center - 0.5).round() + 0.5;
        assert!(
            (center - nearest).abs() <= 0.5 + 1e-9,
            "sh {sh}: the midline sits on a pixel center or exactly between two"
        );
    }
    // Flat at the center: the parabola's derivative is zero there.
    let center = horizon_line_y(281, 0.0);
    let (left, right) = (horizon_line_y(281, -1.0), horizon_line_y(281, 1.0));
    assert_eq!(left, center + HORIZON_SAG, "the far-left wing bows down");
    assert_eq!(right, center + HORIZON_SAG, "the far-right wing bows down");
    assert_eq!(left, right, "the bow is symmetric");
    // Monotone: the bow deepens with the distance from center, and
    // the two wings are the same curve mirrored.
    for x_norm in [0.25_f64, 0.5, 0.75] {
        let sag = horizon_line_y(281, x_norm) - center;
        assert!(
            sag > 0.0 && sag < HORIZON_SAG,
            "the bow deepens monotonically: center {center} < {x_norm} ({sag}) < wing {HORIZON_SAG}"
        );
        assert_eq!(
            sag,
            HORIZON_SAG * x_norm * x_norm,
            "the parabola is the bow"
        );
    }
    // The sag is a whole number of pixel rows: the two wings' ridges
    // land on whole rows beside the center's, never half a row off.
    assert_eq!(
        HORIZON_SAG,
        HORIZON_SAG.round(),
        "the sag lands the wing's ridge on a pixel row"
    );
}

#[test]
fn the_core_is_big_and_the_halo_is_a_whisper() {
    // night-cafe-6, the shape's own law, PURE over the distance to
    // the line's center: the weight is exactly 1.0 on the center and
    // across the flat top of the core ("big size"), falls across
    // the anti-alias band to the halo alone at the core's half-width
    // (the join is smooth — both shapes carry zero slope there), and
    // the halo is a Gaussian skirt at its own peak, never above
    // [`HORIZON_GLOW_PEAK`] ("never too loud"), dying toward
    // zero far from the line. Never negative, never above one.
    let flat = HORIZON_CORE_HALF - HORIZON_CORE_AA;
    let w = |d: f64| horizon_weight(100.0 + d, 0.0, 200);
    assert_eq!(w(0.0), 1.0, "the center is the full weight");
    assert_eq!(w(flat), 1.0, "the flat top's end is still the full weight");
    assert_eq!(w(-flat), 1.0, "and symmetric above the line");
    // The fall across the anti-alias band: monotone, the raised
    // cosine's own mid value at the band's middle.
    let mid = w(flat + HORIZON_CORE_AA / 2.0);
    assert!(
        mid < 1.0 && mid > w(HORIZON_CORE_HALF),
        "the band falls monotonically"
    );
    // Beyond the core: the halo alone, byte-close to the pure glow.
    for d in [HORIZON_CORE_HALF, HORIZON_CORE_HALF + 0.5, 10.0, 30.0] {
        let (got, want) = (
            w(d),
            HORIZON_GLOW_PEAK * (-(d / HORIZON_GLOW_SIGMA) * (d / HORIZON_GLOW_SIGMA)).exp(),
        );
        assert!(
            (got - want).abs() < 1e-12,
            "beyond the core the weight is the halo alone at {d}: {got} vs {want}"
        );
        assert!(
            got <= HORIZON_GLOW_PEAK,
            "the halo never tops its peak: {got} at {d}"
        );
    }
    // The smooth join: the step off the core's edge is the halo's
    // own tiny slope, never a drop — the weight just inside the
    // half-width sits a hair above the weight just outside it.
    let (inside, outside) = (w(HORIZON_CORE_HALF - 0.01), w(HORIZON_CORE_HALF + 0.01));
    assert!(
        inside >= outside && inside - outside < 0.005,
        "the core meets the halo smoothly: {inside} -> {outside}"
    );
    // Monotone away from the line, symmetric about it.
    let mut last = 1.0;
    for step in 1..120 {
        let d = f64::from(step) * 0.5;
        let (down, up) = (w(d), w(-d));
        assert_eq!(down, up, "the shape is symmetric about the line at {d}");
        assert!(
            down <= last + 1e-12,
            "monotone falling away at {d}: {down} after {last}"
        );
        last = down;
    }
    // The whisper's reach: the halo still reads past the dither's
    // own amplitude at one and a half sigmas and is a vanishing
    // breath at two and a half — the stage far from the line is the
    // panel's black. (A Gaussian dies by its cube in the oklab LUT:
    // the read is the LUT's bytes below, this is the weight's law.)
    let reach = w(1.5 * HORIZON_GLOW_SIGMA);
    let gone = w(2.5 * HORIZON_GLOW_SIGMA);
    assert!(
        reach > 1.0 / 64.0 && gone < 1.0 / 200.0,
        "the halo reads to one and a half sigmas and dies to a breath: {reach}, {gone}"
    );
    // The big-size law, stated beside the pin that reads it: the
    // core's full extent is wider than the furniture bars' 4 px and
    // the halo never reaches the machinery's brightness. A doc-law
    // (clippy refuses constant assertions) — the relations are the
    // law, checked before the binary ever exists.
    const {
        assert!(
            2.0 * HORIZON_CORE_HALF > 4.0,
            "the core outgrows the 4 px furniture bars"
        );
        assert!(
            HORIZON_CORE_AA > 0.0 && HORIZON_CORE_AA < HORIZON_CORE_HALF,
            "the anti-alias band lies inside the core's half-width"
        );
        assert!(
            HORIZON_GLOW_PEAK < 0.5 && HORIZON_GLOW_PEAK > 0.0,
            "the halo is a whisper: under half the core"
        );
    }
}

#[test]
fn the_mid_ink_is_the_live_color_at_its_luminance() {
    // night-cafe-6: the core's color is the live color's MID twin —
    // the backdrop's own byte-scaling law at the horizon's luminance
    // (the brand purple reads #542A7B), the same for a theme's start
    // and a custom color; black is no light, white a grey breath.
    // The variant's ink resolves from the live color alone: the
    // horizon and (night-cafe-7) the two star fields wear the mid twin
    // — a full star reads as a pinprick above the ambient — the two
    // washes the 30% ambient twin night-cafe-1 pinned.
    let purple = Rgb::parse("#a855f7").expect("the brand purple parses");
    assert_eq!(
        mid_ink(purple),
        Rgb {
            r: 0x54,
            g: 0x2A,
            b: 0x7B
        },
        "the brand purple's mid twin"
    );
    for variant in [
        WindowBackdrop::LongHorizonStars,
        WindowBackdrop::StillSky,
        WindowBackdrop::SettlingDust,
    ] {
        assert_eq!(
            backdrop_ink(variant, purple),
            mid_ink(purple),
            "{variant:?} wears the mid twin"
        );
    }
    // night-cafe-8: the blackhole's ring twin - the live color at 75%,
    // #A855F7 -> (126, 63, 185): a thin ring has no area to compete
    // with the plates, and the hero wants its light.
    let ring = Rgb {
        r: 126,
        g: 63,
        b: 185,
    };
    assert_eq!(ring_ink(purple), ring, "the brand purple's ring twin");
    assert_eq!(
        backdrop_ink(WindowBackdrop::BlackHole, purple),
        ring,
        "the blackhole wears the ring twin"
    );
    for variant in [WindowBackdrop::AuroraVault, WindowBackdrop::NebulaVignette] {
        assert_eq!(
            backdrop_ink(variant, purple),
            BACKDROP_INK,
            "the candidates keep the ambient twin"
        );
    }
    assert_eq!(
        mid_ink(Rgb { r: 0, g: 0, b: 0 }),
        Rgb { r: 0, g: 0, b: 0 },
        "a black color is no light"
    );
    assert_eq!(
        mid_ink(Rgb {
            r: 255,
            g: 255,
            b: 255
        }),
        Rgb {
            r: 0x7F,
            g: 0x7F,
            b: 0x7F
        },
        "a white color is a grey breath"
    );
    // Brighter than the ambient twin, under the live color: the glow
    // reads as light beside the ambient and never competes with the
    // cells' plates. Every theme follows its own color.
    for theme in crate::settings::AdcTheme::ALL {
        let color = theme.pair().0;
        let (mid, ambient) = (mid_ink(color), ambient_ink(color));
        assert!(
            mid.b >= ambient.b && mid.b <= color.b,
            "{theme:?}: the mid twin sits between the ambient twin and the live color"
        );
    }
}

#[cfg(not(miri))]
#[test]
fn the_long_horizon_renders_one_glowing_line_at_the_center() {
    // night-cafe-6, rendered ALONE (the painter on a blank stage, no
    // machinery to answer for it): one bright ridge at the stage's
    // exact center column, its bytes the ink itself (the LUT's last
    // entry), the wing's ridge a whole sag lower, the halo falling
    // monotonically away from the line on both sides and dying to a
    // vanishing breath at the stage's far rows — the big line and its
    // glow, nothing else.
    let (w, h) = (554_i32, 281_i32);
    let stage = (0, 0, w, h);
    let mut px = vec![0u32; (w * h) as usize];
    let purple = Rgb::parse("#a855f7").expect("the brand purple parses");
    let ink = backdrop_ink(WindowBackdrop::LongHorizonStars, purple);
    paint_window_backdrop(
        &mut px,
        w,
        h,
        stage,
        &[],
        WindowBackdrop::LongHorizonStars,
        ink,
        1.0,
        HorizonRoll::FLAT,
    );
    let sum = |p: u32| -> u32 { ((p >> 16) & 0xFF) + ((p >> 8) & 0xFF) + (p & 0xFF) };
    let at = |x: i32, y: i32| px[(y * w + x) as usize];
    let center_x = w / 2;
    let ridge = f64::from(h) / 2.0; // the exact center, pixel row 140
    assert_eq!(
        ridge, 140.5,
        "an odd stage lands the ridge on its center pixel row"
    );
    let ridge_row = (ridge - 0.5) as i32;
    // The ridge IS the ink: the flat top's full weight reads the
    // LUT's last entry — exactly on a pixel whose ordered dither
    // leans bright or zero, and within the dither's ONE-LEVEL whisper
    // (its -1/64 at the saturated top walks one LUT entry down) on
    // the pixels where it leans dark: a 4x4 checker of one byte in
    // 123, invisible by the dither's own pinned law.
    let ink_px = premultiplied(ink, 1.0);
    let mut exact = 0;
    // The flat top at EVERY column follows the bow: the rows within
    // one of the line's nearest row there are a distance under
    // 1.5 px from its center (inside the flat top, which runs to
    // [`HORIZON_CORE_HALF`] - [`HORIZON_CORE_AA`]).
    let x_norm_of = |x: i32| {
        ((f64::from(x) + 0.5 - f64::from(w) / 2.0) / (f64::from(w) / 2.0)).clamp(-1.0, 1.0)
    };
    for x in 0..w {
        let row = (horizon_line_y(h, x_norm_of(x)) - 0.5).round() as i32;
        for y in (row - 1)..=(row + 1) {
            let p = at(x, y);
            let near = |p: u32| -> bool {
                [16, 8, 0].iter().all(|s| {
                    let (a, b) = (((p >> s) & 0xFF), ((ink_px >> s) & 0xFF));
                    a == b || a + 1 == b
                })
            };
            assert!(
                near(p),
                "the flat top at ({x},{y}) is the ink within one level: {p:08x} vs {ink_px:08x}"
            );
            if p == ink_px {
                exact += 1;
            }
        }
    }
    assert!(
        exact > 0,
        "the ink itself reads on the flat top's bright dither"
    );
    assert!(
        (horizon_line_y(h, x_norm_of(0)) - horizon_line_y(h, x_norm_of(w / 2)) - HORIZON_SAG).abs()
            < 0.1,
        "the far-left column's line sits the sag below the center column's"
    );

    // The brightest row of the center column is the ridge's, and
    // nothing above it or below it outshines it.
    let mut brightest = (0_u32, 0_i32);
    for y in 0..h {
        let b = sum(at(center_x, y));
        if b > brightest.0 {
            brightest = (b, y);
        }
    }
    let flat_rows = (HORIZON_CORE_HALF - HORIZON_CORE_AA).floor() as i32;
    assert!(
        (brightest.1 - ridge_row).abs() <= flat_rows,
        "the column's brightest row ({}) lies on the flat top about the ridge row {ridge_row} ({} total)",
        brightest.1,
        brightest.0
    );
    // The bow on bytes: the wing column's brightest row sits the
    // whole sag lower than the center's (x_norm ~ -0.98 at the pad's
    // inner column; the sag lands within a pixel of its law).
    let wing_x = 4;
    let x_norm = (f64::from(wing_x) + 0.5 - f64::from(w) / 2.0) / (f64::from(w) / 2.0);
    let wing_row = (horizon_line_y(h, x_norm) - 0.5).round() as i32;
    let mut wing_brightest = (0_u32, 0_i32);
    for y in 0..h {
        let b = sum(at(wing_x, y));
        if b > wing_brightest.0 {
            wing_brightest = (b, y);
        }
    }
    assert!(
        (wing_brightest.1 - wing_row).abs() <= flat_rows,
        "the wing's brightest row ({}) lies on the flat top about the law's row {wing_row}",
        wing_brightest.1
    );
    assert_eq!(
        wing_row - ridge_row,
        (horizon_line_y(h, x_norm) - f64::from(h) / 2.0).round() as i32,
        "the wing's ridge sits the bow's sag below the center's (a hair under the full sag: the wing column is not the stage's last)"
    );
    // The halo: falling monotonically away from the ridge on both
    // sides (sampled past the dither's whisper), and the far rows a
    // vanishing breath — never a lit sky, never void of light near
    // the line.
    let halo = |d: i32| sum(at(center_x, ridge_row + d));
    assert!(
        halo(8) > halo(20),
        "the halo falls: {} then {}",
        halo(8),
        halo(20)
    );
    assert!(
        halo(20) > halo(40),
        "and falls again: {} then {}",
        halo(20),
        halo(40)
    );
    // The glow's read: the oklab LUT walks the weight to bytes by a
    // near-cubic, so the skirt reads to about thirty rows and is a
    // vanishing breath past forty (measured on this stage: row 30
    // reads (1,0,2), row 38 the first black).
    assert!(
        halo(30) > 0,
        "the glow still reads thirty rows out: {}",
        halo(30)
    );
    assert!(
        halo(30) > halo(45),
        "and breathes out: {} then {}",
        halo(30),
        halo(45)
    );
    assert!(
        sum(at(center_x, 2)) <= 3 && sum(at(center_x, h - 3)) <= 3,
        "the stage's far rows are a vanishing breath: {} / {}",
        sum(at(center_x, 2)),
        sum(at(center_x, h - 3))
    );
    for d in [8, 20, 40] {
        assert!(
            (halo(d) as i64 - halo(-d) as i64).abs() <= 1,
            "the halo is symmetric about the line at {d}: {} vs {}",
            halo(d),
            halo(-d)
        );
    }
    // Outside the stage: untouched.
    let mut canvas = vec![0xFF_12_34_56u32; ((w + 4) * (h + 4)) as usize];
    paint_window_backdrop(
        &mut canvas,
        w + 4,
        h + 4,
        (2, 2, w, h),
        &[],
        WindowBackdrop::LongHorizonStars,
        ink,
        1.0,
        HorizonRoll::FLAT,
    );
    assert_eq!(
        canvas[0], 0xFF_12_34_56,
        "outside the stage's bounds stays untouched"
    );
}

#[cfg(not(miri))]
#[test]
fn the_horizon_paints_its_ridge_on_the_viewports_stage() {
    // night-cafe-6, rendered on the real frame; night-cafe-7: the
    // horizon left the pick on the owner's review ("ugly - a weird
    // collision with the grey border line") and the pin went
    // VARIANT-EXPLICIT: the law is proven on the horizon's own solo
    // stage at the window's seat — the very stage the frame copies
    // its spans from (the same painter, the cells' rects as the
    // exclusions). The ridge sits at the law's rows in the panel's pad
    // column (machinery never paints the pads), brightest at the line
    // and falling away above it — while the header tier and the
    // footer band stay untouched (the stage never leaves the
    // viewport's own band). The FRAME is proven to wear the ACTIVE
    // pick — whichever the owner's word made it — by the next pin.
    let (w, h) = (1920, 1200);
    let s = testkit::style();
    let view = testkit::window_view();
    let (panel, _grip, cells, _labels) = window_surface_centered(&view, w, h);
    let (viewport_top, viewport_bottom) = window_viewport(panel);
    let sh = viewport_bottom - viewport_top;
    let horizon = WindowBackdrop::LongHorizonStars;
    let ink = backdrop_ink(horizon, s.gradient_start);
    let mut stage = vec![0u32; (w * h) as usize];
    let exclusions: Vec<(i32, i32, i32, i32)> = cells.iter().map(|c| c.rect).collect();
    paint_window_backdrop(
        &mut stage,
        w,
        h,
        (panel.0, viewport_top, panel.2, sh),
        &exclusions,
        horizon,
        ink,
        // render_scene paints the window at FULL opacity (the fade
        // row is a bubble property, never the window's).
        1.0,
        HorizonRoll::FLAT,
    );
    let brightness = |x: i32, y: i32| -> u32 {
        let v = stage[(y * w + x) as usize];
        ((v >> 16 & 0xFF) + ((v >> 8) & 0xFF) + (v & 0xFF)) as u32
    };
    // The left pad's inner column (x = panel.0 + 4): the content's
    // cells, labels and rule bars all start at the pad's own edge
    // (x + SHEET_PAD), so the pad answers for the backdrop alone.
    let wing_x = panel.0 + 4;
    let sw = panel.2;
    let x_norm = ((f64::from(wing_x - panel.0) + 0.5 - f64::from(sw) / 2.0)
        / (f64::from(sw) / 2.0))
        .clamp(-1.0, 1.0);
    // The law's ridge row: the pixel row whose center sits nearest
    // the bowed line's center at this column.
    let ridge_y = viewport_top + (horizon_line_y(sh, x_norm) - 0.5).round() as i32;
    // The predicted row reads the ridge — the ink itself within the
    // dither's whisper — and outshines its own halo a dozen rows
    // either side (the glow falls on BOTH sides of the line).
    let ridge = brightness(wing_x, ridge_y);
    let ink_px = premultiplied(ink, 1.0);
    let ink_sum = ((ink_px >> 16) & 0xFF) + ((ink_px >> 8) & 0xFF) + (ink_px & 0xFF);
    assert!(
        ridge + 3 >= ink_sum && ridge <= ink_sum,
        "the ridge reads the ink within the whisper at row {ridge_y}: {ridge} vs {ink_sum}"
    );
    assert!(
        ridge > brightness(wing_x, ridge_y - 12),
        "the ridge outshines its own halo above it"
    );
    assert!(
        ridge > brightness(wing_x, ridge_y + 12),
        "the ridge outshines its own halo below it"
    );
    assert!(
        brightness(wing_x, ridge_y - 12) > brightness(wing_x, ridge_y - 40),
        "the halo falls away above the line"
    );
    // The column's brightest row inside the viewport lies within the
    // flat top's span around the predicted ridge (the dither may tip
    // a neighbor row by one level, never a row outside the top).
    let mut brightest = (0_u32, 0_i32);
    for y in viewport_top..viewport_bottom {
        let b = brightness(wing_x, y);
        if b > brightest.0 {
            brightest = (b, y);
        }
    }
    let flat = (HORIZON_CORE_HALF - HORIZON_CORE_AA).floor() as i32;
    assert!(
        (brightest.1 - ridge_y).abs() <= flat + 1,
        "the pad column's brightest row ({} at {}) lies on the flat top about row {ridge_y}",
        brightest.0,
        brightest.1
    );
    // The ridge sits at the viewport's middle, the stage's exact
    // center law: the wing's sag is a whole number of rows.
    let center_y = viewport_top + (f64::from(sh) / 2.0 - 0.5).round() as i32;
    assert_eq!(
        ridge_y - center_y,
        (HORIZON_SAG * x_norm * x_norm).round() as i32,
        "the wing's ridge sits the bow's sag below the center's row"
    );
    // The header tier and the footer band: UNTOUCHED by the stage (the
    // solo buffer's own zero — the painter never leaves the band).
    for y in [
        panel.1 + 6,
        panel.1 + 60,
        viewport_top - 1,
        viewport_bottom,
        viewport_bottom + 1,
        panel.1 + panel.3 - 6,
    ] {
        assert_eq!(
            stage[(y * w + wing_x) as usize],
            0,
            "the stage never leaves the viewport's band: row {y} untouched"
        );
    }
}

#[test]
fn the_active_pick_is_a_named_candidate() {
    // night-cafe-5: the third candidate joined the named set, and
    // the owner's pick moved to it; night-cafe-6 keeps the pick, the
    // look now ONE line.
    assert!(
        WINDOW_BACKDROP == WindowBackdrop::AuroraVault
            || WINDOW_BACKDROP == WindowBackdrop::NebulaVignette
            || WINDOW_BACKDROP == WindowBackdrop::LongHorizonStars
            || WINDOW_BACKDROP == WindowBackdrop::StillSky
            || WINDOW_BACKDROP == WindowBackdrop::SettlingDust
            || WINDOW_BACKDROP == WindowBackdrop::BlackHole
    );
    // night-cafe-7: the horizon's review ("ugly - a weird collision
    // with the grey border line") retired it as the pick; two star
    // fields were offered and the owner named the still sky.
    // night-cafe-8: the still sky rated 5/10 and the owner named the
    // blackhole ("this one is rare").
    assert_eq!(
        WINDOW_BACKDROP,
        WindowBackdrop::BlackHole,
        "the owner's named pick: the blackhole"
    );
}
