// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The backdrop candidates' own pins (night-caffeine-3): the two
//! light laws — the aurora's eased pooling and the nebula's radial
//! breath — the dither's bound, and the rendered panel's own facts
//! (the header stays black, the ink reads above the light, the
//! silhouette holds). Pure: buffers, no compositor.

use super::*;

/// AuroraVault: the light pools toward the base, never ahead of it.
#[test]
fn the_aurora_deepens_monotonically() {
    assert_eq!(aurora_weight(0.0), 0.0);
    assert_eq!(aurora_weight(1.0), 1.0);
    let mut prev = 0.0;
    for step in 1..=10 {
        let w = aurora_weight(f64::from(step) / 10.0);
        assert!(
            w >= prev,
            "the aurora never lightens upward: step {step} read {w} after {prev}"
        );
        prev = w;
    }
}

/// NebulaVignette: the glow peaks at the center, dies at the
/// radius, and rides the ease-out family (the halfway ring reads
/// past half light — the breath's own shape).
#[test]
fn the_nebula_breathes_from_the_center() {
    assert_eq!(nebula_weight(0.0, 0.0, 100.0), 1.0);
    assert_eq!(nebula_weight(100.0, 0.0, 100.0), 0.0);
    let half = nebula_weight(50.0, 0.0, 100.0);
    assert!(
        half > 0.5,
        "the ease-out breath reads past half light at the halfway ring: {half}"
    );
    assert_eq!(
        nebula_weight(0.0, 0.0, 0.0),
        0.0,
        "a zero radius sheds no light"
    );
}

/// The ordered dither stays inside +-1/64 of the weight — the
/// banding never steps, the ink never washes.
#[test]
fn the_dither_stays_whisper_quiet() {
    let mut peak: f64 = 0.0;
    for y in 0..16 {
        for x in 0..16 {
            peak = peak.max(bayer_dither(x, y).abs());
        }
    }
    assert!(
        peak <= 0.5 / 64.0 + f64::EPSILON,
        "the dither's loudest voice is a whisper: {peak}"
    );
}

/// AuroraVault, rendered: the header tier stays BYTE-black, the
/// body's base carries the purple's own lead (blue > red >= green),
/// and the silhouette keeps the outside untouched.
#[test]
fn the_aurora_keeps_the_header_black_and_pools_the_base() {
    let (w, h) = (240_i32, 320_i32);
    let panel = (20, 20, 200, 280);
    let mut px = vec![0xFF_00_00_00; (w * h) as usize];
    paint_window_backdrop(&mut px, w, h, panel, &[], WindowBackdrop::AuroraVault, 1.0);
    let read = |x: i32, y: i32| px[(y * w + x) as usize];
    let header_y = panel.1 + 8;
    let mid_x = panel.0 + panel.2 / 2;
    assert_eq!(
        read(mid_x, header_y),
        0xFF_00_00_00,
        "the stage's top rows stay byte-black (the pooled light's slow start)"
    );
    let base_y = panel.1 + panel.3 - 12;
    let base = read(mid_x, base_y);
    let (r, g, b) = ((base >> 16) & 0xFF, (base >> 8) & 0xFF, base & 0xFF);
    assert!(b > 0, "the base is lit: {base:08x}");
    assert!(
        b > r && r >= g,
        "the light is the purple's own lead (b {b} > r {r} >= g {g})"
    );
    assert_eq!(
        read(panel.0 - 1, panel.1 + 10),
        0xFF_00_00_00,
        "outside the stage's bounds stays untouched"
    );
}

/// NebulaVignette, rendered: the body's center breathes more light
/// than the body's base corner, and the panel's far corner stays a
/// black vault.
#[test]
fn the_nebula_renders_the_vault_and_the_breath() {
    let (w, h) = (240_i32, 320_i32);
    let panel = (20, 20, 200, 280);
    let mut px = vec![0xFF_00_00_00; (w * h) as usize];
    paint_window_backdrop(
        &mut px,
        w,
        h,
        panel,
        &[],
        WindowBackdrop::NebulaVignette,
        1.0,
    );
    let read = |x: i32, y: i32| px[(y * w + x) as usize];
    // The unpicked engine stays proven through the same pin —
    // STRONG-light-equal and BLACK-equal, never byte-equal: the two
    // engines' whole point is different BRIGHTNESS ladders (oklab's
    // perceptual fade vs the gamma ramp), and at the glow's faint
    // boundary the two ladders straddle the 8-bit floor differently
    // (oklab's darker fade rounds a weight the gamma ramp still
    // shows). The contract that holds: where one engine reads
    // VISIBLE light (say blue >= 8, comfortably past quantization
    // ties) both read some light, and where one reads pure black
    // deep past the radius both read black — the silhouette's
    // shape, not its sub-visible skirt.
    let mut gx = vec![0xFF_00_00_00; (w * h) as usize];
    paint_window_backdrop_with(
        &mut gx,
        w,
        h,
        panel,
        &[],
        WindowBackdrop::NebulaVignette,
        BackdropColor::GammaRamp,
        1.0,
    );
    let blue_of = |p: u32| (p >> 8) & 0xFF;
    for index in 0..px.len() {
        let (o, g) = (blue_of(px[index]), blue_of(gx[index]));
        assert!(
            !(o >= 8 && g == 0),
            "a pixel visibly lit in oklab is never black in gamma at {index}"
        );
        assert!(
            !(g >= 8 && o == 0),
            "a pixel visibly lit in gamma is never black in oklab at {index}"
        );
    }
    let mid_x = panel.0 + panel.2 / 2;
    // The breath's seat: the glow centers on the BODY, not the panel.
    let center_y = panel.1 + 200;
    let blue = |x: i32, y: i32| (read(x, y) >> 8) & 0xFF;
    // The vault: a body point beyond the glow's radius stays pure
    // black (the light dies at the radius, by the ease's own law).
    let far = read(panel.0 + 4, panel.1 + 12);
    let (fr, fg, fb) = ((far >> 16) & 0xFF, (far >> 8) & 0xFF, far & 0xFF);
    assert!(
        fb == 0 && fg == 0 && fr == 0,
        "the vault's far corner stays pure black: {far:08x}"
    );
    assert!(
        blue(mid_x, center_y) > blue(mid_x, panel.1 + panel.3 - 8),
        "the center breathes more light than the base: {} vs {}",
        blue(mid_x, center_y),
        blue(mid_x, panel.1 + panel.3 - 8)
    );
}

/// The active pick carries a variant — the owner's flip is one
/// word, both candidates always render from the same law.
#[test]
fn the_active_pick_is_a_named_candidate() {
    assert!(
        WINDOW_BACKDROP == WindowBackdrop::AuroraVault
            || WINDOW_BACKDROP == WindowBackdrop::NebulaVignette
    );
}

/// night-caffeine-3's viewport law: the light yields to the
/// machinery — an exclusion rect (a cell's or a label's own stage)
/// keeps its untouched black, the pins over the scrim unmoved.
#[test]
fn the_light_yields_to_the_machinerys_rects() {
    let (w, h) = (240_i32, 320_i32);
    let stage = (20, 20, 200, 280);
    // A cell-sized rect deep inside the stage, where the aurora's
    // light would otherwise pool hardest.
    let cell_rect = (100, 240, 40, 16);
    let mut px = vec![0xFF_00_00_00; (w * h) as usize];
    paint_window_backdrop(
        &mut px,
        w,
        h,
        stage,
        &[cell_rect],
        WindowBackdrop::AuroraVault,
        1.0,
    );
    let read = |x: i32, y: i32| px[(y * w + x) as usize];
    // Inside the rect: untouched (the ink's own black-backed stage).
    assert_eq!(
        read(cell_rect.0 + 20, cell_rect.1 + 8),
        0xFF_00_00_00,
        "the machinery's rect keeps its own black stage"
    );
    // Just outside the same rect, same row: the light reads.
    let outside = read(cell_rect.0 - 12, cell_rect.1 + 8);
    let (r, g, b) = (
        (outside >> 16) & 0xFF,
        (outside >> 8) & 0xFF,
        outside & 0xFF,
    );
    assert!(
        b > 0,
        "the light reads right beside the machinery: {outside:08x} (r {r} g {g} b {b})"
    );
}

/// The oklab engine's own pins (night-caffeine-3, the cosmostrix
/// craft): the ramp runs pure black at zero, the ink at one, the
/// lightness MONOTONIC between (a fade that never brightens), and
/// the hue's ORDER holds everywhere — the oklab interpolation keeps
/// the purple's own lead (b > r >= g) through the whole band, the
/// branding the owner asked for where the gamma ramp drains toward
/// grey.
#[test]
fn the_oklab_ramp_fades_pure_and_keeps_the_hue() {
    assert_eq!(
        oklab_ink_at(0.0),
        Rgb { r: 0, g: 0, b: 0 },
        "the ramp's zero is pure black"
    );
    assert_eq!(
        oklab_ink_at(1.0),
        Rgb {
            r: 0x32,
            g: 0x19,
            b: 0x4A
        },
        "the ramp's one is the ink itself (the round trip is identity at the ends)"
    );
    let mut prev_l = 0.0f64;
    for step in 0..=64 {
        let w = f64::from(step) / 64.0;
        let ink = oklab_ink_at(w);
        // The sRGB lightness proxy (Rec.709 luma): monotonic, never
        // brightening as the weight rises.
        let l = f64::from(ink.r) * 0.2126 + f64::from(ink.g) * 0.7152 + f64::from(ink.b) * 0.0722;
        assert!(
            l >= prev_l,
            "the fade never brightens: w {w} read {l} after {prev_l}"
        );
        prev_l = l;
        // The hue's order: the purple's own lead at every weight
        // where the channels sit far enough apart for the order to
        // MEAN something — the near-black 8-bit ties (a 1-1-1 pixel)
        // are the grid's own rounding, not a hue shift.
        if ink.b > 1 && ink.r + ink.g > 2 {
            assert!(
                ink.b > ink.r && ink.r >= ink.g,
                "the purple's own lead holds at w {w}: r {} g {} b {}",
                ink.r,
                ink.g,
                ink.b
            );
        }
    }
}

/// The LUT's law: the oklab ramp sampled at 256 weights, entry
/// zero the pure black, the last entry the ink, and the per-pixel
/// lookup agrees with the pure function at every sampled weight
/// (the LUT never becomes a second truth).
#[test]
fn the_lut_is_the_ramp() {
    let lut = backdrop_lut();
    assert_eq!(
        lut[0],
        Rgb { r: 0, g: 0, b: 0 },
        "entry 0 is the pure black"
    );
    assert_eq!(
        lut[255],
        Rgb {
            r: 0x32,
            g: 0x19,
            b: 0x4A
        },
        "the last entry is the ink"
    );
    for (step, entry) in lut.iter().enumerate() {
        let w = step as f64 / 255.0;
        assert_eq!(
            *entry,
            oklab_ink_at(w),
            "the LUT and the pure function agree at w {w}"
        );
    }
    // The ink_at door reads the LUT at the sampled weights.
    for step in 0..=255usize {
        let w = step as f64 / 255.0;
        assert_eq!(
            ink_at(w, BackdropColor::OklabPerceptual),
            oklab_ink_at(w),
            "the engine's door answers the pure function at w {w}"
        );
    }
}

/// The gamma engine stays honest: its own ramp is the original
/// law (ink * weight), kept for the flip-back and the comparison.
#[test]
fn the_gamma_ramp_keeps_the_original_law() {
    assert_eq!(
        gamma_ink_at(1.0),
        Rgb {
            r: 0x32,
            g: 0x19,
            b: 0x4A
        },
        "the gamma ramp's one is the ink"
    );
    assert_eq!(gamma_ink_at(0.0), Rgb { r: 0, g: 0, b: 0 });
    assert_eq!(
        gamma_ink_at(0.5),
        Rgb {
            r: 0x32 / 2,
            g: 0x19 / 2,
            b: 0x4A / 2
        },
        "the gamma ramp is the linear ink scale (the original law)"
    );
}
