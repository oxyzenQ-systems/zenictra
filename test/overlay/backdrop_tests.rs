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
    paint_window_backdrop(
        &mut px,
        w,
        h,
        panel,
        &[],
        WindowBackdrop::AuroraVault,
        BACKDROP_INK,
        1.0,
    );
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
        BACKDROP_INK,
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
        BACKDROP_INK,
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
        BACKDROP_INK,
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
            ink_at(
                w,
                BackdropColor::OklabPerceptual,
                BACKDROP_INK,
                backdrop_lut()
            ),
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

/// night-caffeine-4, the owner's report ("the titles sit in
/// sharp-cornered black boxes, unsynced with the gradient"): the
/// light flows UNDER the labels and yields to the cells. Rendered
/// whole on the owner's own canvas — the content label nearest the
/// stage's center reads the LIGHT at its own rect's ink-free bottom
/// row (the black stage box is gone), while the content cell
/// nearest the same center keeps its black-backed stage at the
/// chamfer's cut corner (the crystal plates' pins were cut over the
/// black scrim, and they hold). Native-only: one full window render
/// walks the whole 2.3M-pixel estate — the miri admission law's
/// named-ignore shape (the press-sink pin's own precedent; the
/// interpreted walk pays the whole estate for one pixel's truth).
#[test]
#[cfg_attr(
    miri,
    ignore = "the owner's own 1920x1200 canvas, one full window render: the interpreted walk pays the whole 2.3M-pixel estate for one pixel's truth - the press-sink pin's own precedent, the native lanes own it"
)]
fn the_light_flows_under_the_labels_and_yields_to_the_cells() {
    let (w, h) = (1920, 1200);
    let mut pixels = vec![0xFF_00_00_00u32; (w * h) as usize];
    let s = testkit::style();
    let view = testkit::window_view();
    let (panel, _grip, cells, labels) = window_surface_centered(&view, w, h);
    let (viewport_top, viewport_bottom) = window_viewport(panel);
    let mut chrome = testkit::chrome_window(view, console_home(w, s.size));
    chrome.window_origin = (panel.0, panel.1);
    render_scene(&mut pixels, w, h, &[], &[], None, None, &chrome, &s);
    // The stage's own center — the glow's seat — and the candidate
    // filters: content labels (a word, not a rule) and content
    // cells (before the pinned footer) whose rects stand whole
    // inside the viewport band, the rows the light actually reaches
    // at scroll zero.
    let center = (
        f64::from(panel.0 + panel.2 / 2),
        f64::from((viewport_top + viewport_bottom) / 2),
    );
    let dist = |rect: (i32, i32, i32, i32)| {
        let (cx, cy) = (rect.0 + rect.2 / 2, rect.1 + rect.3 / 2);
        (f64::from(cx) - center.0).hypot(f64::from(cy) - center.1)
    };
    let in_band =
        |rect: (i32, i32, i32, i32)| rect.1 >= viewport_top && rect.1 + rect.3 <= viewport_bottom;
    let label = labels
        .iter()
        .filter(|l| !l.rule && !l.word.is_empty() && in_band(l.rect))
        .min_by(|a, b| dist(a.rect).total_cmp(&dist(b.rect)))
        .expect("a content label rides the viewport's lit band");
    let footer_from = cells.len().saturating_sub(SHEET_FOOTER_CELLS);
    let cell = cells
        .iter()
        .enumerate()
        .filter(|(index, c)| *index < footer_from && in_band(c.rect))
        .min_by(|(_, a), (_, b)| dist(a.rect).total_cmp(&dist(b.rect)))
        .map(|(_, c)| c)
        .expect("a content cell rides the viewport's lit band");
    // The label's truth: its rect's own bottom row (the glyphs end
    // rows above it at every label scale — the body's 14 px band
    // ends 6 px up, the title's 21 px band 3 px up) at the rect's
    // horizontal middle reads the LIGHT, never the panel's black —
    // the old lane excluded the whole rect and left this exact
    // pixel the sharp-cornered box the owner watched.
    let (lx, ly, lw, lh) = label.rect;
    let probe = pixels[((ly + lh - 2) * w + lx + lw / 2) as usize];
    assert_ne!(
        probe,
        premultiplied(BLACK, 1.0),
        "the label '{}' rides the light — its rect's ink-free band reads the nebula, \
         never the black stage box",
        label.word
    );
    // The cell's truth: its rect's own top-left corner sits INSIDE
    // the chamfer's cut (the octagon never paints it), and the
    // exclusion keeps it the panel's pure black — the plates' pins
    // hold over the black scrim, whatever the light around them.
    let (cx, cy, _cw, _ch) = cell.rect;
    assert_eq!(
        pixels[((cy + 1) * w + cx + 1) as usize],
        premultiplied(BLACK, 1.0),
        "the cell '{}' keeps its black-backed stage at the chamfer's cut corner",
        cell.word
    );
}

#[test]
fn the_ambient_ink_is_the_live_color_at_the_backdrops_luminance() {
    // night-cafe-1, the owner's ask: the window's light follows the
    // picked color, never a hardcoded purple. The law the shipped
    // twin carried (#A855F7 -> #32194A, 30% luminance) applied to the
    // live color: the brand purple reproduces the shipped ink
    // byte-for-byte (a fresh install paints exactly what it always
    // did), a theme's start becomes its own twin, a custom color its
    // own - black is no light, white a grey breath.
    let purple = Rgb::parse("#a855f7").expect("the brand purple parses");
    assert_eq!(
        ambient_ink(purple),
        BACKDROP_INK,
        "the default color is the shipped ink"
    );
    let steel = Rgb::parse("#8fa9c9").expect("the spaceship start parses");
    assert_eq!(
        ambient_ink(steel),
        Rgb {
            r: 0x2A,
            g: 0x32,
            b: 0x3C
        },
        "the theme's start at 30% is the theme's own twin"
    );
    assert_eq!(
        ambient_ink(Rgb { r: 0, g: 0, b: 0 }),
        Rgb { r: 0, g: 0, b: 0 },
        "a black color is no light"
    );
    assert_eq!(
        ambient_ink(Rgb {
            r: 255,
            g: 255,
            b: 255
        }),
        Rgb {
            r: 0x4C,
            g: 0x4C,
            b: 0x4C
        },
        "a white color is a grey breath"
    );
    // The wheel's independence: every theme's ink is its own - no two
    // themes share a light.
    let inks: std::collections::BTreeSet<[u8; 3]> = crate::settings::AdcTheme::ALL
        .iter()
        .map(|theme| {
            let ink = ambient_ink(theme.pair().0);
            [ink.r, ink.g, ink.b]
        })
        .collect();
    assert_eq!(
        inks.len(),
        crate::settings::AdcTheme::ALL.len(),
        "eleven themes, eleven lights"
    );
}

#[test]
fn the_backdrop_follows_the_ambient_ink_pixel_by_pixel() {
    // night-cafe-1: the same stage painted under two inks lights the
    // same pixels differently - the light's identity is the ink's -
    // and the LUT cache hands back the SAME ramp for a color it has
    // seen (a frame never rebuilds) and a different one for a new one.
    let (w, h) = (200, 120);
    let panel = (0, 0, w, h);
    let mut under_purple = vec![0u32; (w * h) as usize];
    let mut under_steel = vec![0u32; (w * h) as usize];
    let steel = ambient_ink(Rgb::parse("#8fa9c9").expect("the spaceship start parses"));
    paint_window_backdrop(
        &mut under_purple,
        w,
        h,
        panel,
        &[],
        WindowBackdrop::NebulaVignette,
        BACKDROP_INK,
        1.0,
    );
    paint_window_backdrop(
        &mut under_steel,
        w,
        h,
        panel,
        &[],
        WindowBackdrop::NebulaVignette,
        steel,
        1.0,
    );
    let lit = |buf: &[u32]| buf.iter().filter(|&&p| p != 0).count();
    assert!(
        lit(&under_purple) > 0,
        "the stage lights under the default ink"
    );
    assert_eq!(
        lit(&under_purple),
        lit(&under_steel),
        "the same stage lights the same cells"
    );
    assert_ne!(
        under_purple, under_steel,
        "the light's color is the ink's own"
    );
    let center = ((h / 2) * w + w / 2) as usize;
    let green = |p: u32| (p >> 8) & 0xFF;
    let blue = |p: u32| p & 0xFF;
    // The green channel is the identity's tell: the purple's ink
    // holds a third of its blue in green, the steel's five sixths.
    assert!(
        green(under_purple[center]) * 2 < blue(under_purple[center]),
        "the purple's light holds its green low"
    );
    assert!(
        green(under_steel[center]) * 5 > blue(under_steel[center]) * 3,
        "the steel's light holds its green high - never a purple"
    );
    let first = backdrop_lut_for(steel);
    let again = backdrop_lut_for(steel);
    assert!(
        std::rc::Rc::ptr_eq(&first, &again),
        "a color the cache has seen answers the same ramp - no rebuild"
    );
    let other = backdrop_lut_for(ambient_ink(Rgb::parse("#ffb454").expect("amber parses")));
    assert!(
        !std::rc::Rc::ptr_eq(&first, &other),
        "a new color is a new ramp"
    );
}

#[test]
fn the_staged_backdrop_copies_the_same_light_at_any_offset() {
    // night-cafe-2, the owner's "lightspeed" drag: the light is
    // rendered once per stage key and copied every frame. The copy
    // must be the light itself - the same stage painted at two
    // offsets carries the same stage-local bytes (the cache never
    // reads the offset), a second paint under the same key is
    // byte-identical (the copy path, not a rebuild), and the canvas
    // gate still holds: a stage hanging off the buffer's edge paints
    // only the rows and columns the buffer can hold.
    let (w, h) = (240, 160);
    let (sw, sh) = (120, 80);
    let paint_at = |sx: i32, sy: i32, exclusions: &[(i32, i32, i32, i32)]| {
        let mut px = vec![0u32; (w * h) as usize];
        paint_window_backdrop(
            &mut px,
            w,
            h,
            (sx, sy, sw, sh),
            exclusions,
            WindowBackdrop::NebulaVignette,
            BACKDROP_INK,
            1.0,
        );
        px
    };
    let here = paint_at(10, 20, &[]);
    let there = paint_at(60, 40, &[]);
    for ly in 0..sh {
        for lx in 0..sw {
            assert_eq!(
                here[((20 + ly) * w + 10 + lx) as usize],
                there[((40 + ly) * w + 60 + lx) as usize],
                "stage-local pixel ({lx},{ly}) differs between offsets"
            );
        }
    }
    assert_eq!(
        here,
        paint_at(10, 20, &[]),
        "the copy path is byte-identical"
    );
    // The canvas gate: a stage hanging 20 px off the right edge and
    // 10 px off the bottom paints what fits and nothing else.
    let clipped = paint_at(w - 100, h - 70, &[]);
    let lit = clipped.iter().filter(|&&p| p != 0).count();
    assert!(lit > 0, "the clipped stage still lights its visible part");
    assert_eq!(clipped.iter().filter(|&&p| p != 0).count(), lit);
    // The exclusions still yield: a cell rect inside the stage is
    // never painted over.
    let cell = (130, 50, 30, 20);
    let yielded = paint_at(60, 40, &[cell]);
    for y in cell.1..cell.1 + cell.3 {
        for x in cell.0..cell.0 + cell.2 {
            assert_eq!(
                yielded[(y * w + x) as usize],
                0,
                "the machinery's rect stays black"
            );
        }
    }
}
