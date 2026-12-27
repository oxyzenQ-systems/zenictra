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
