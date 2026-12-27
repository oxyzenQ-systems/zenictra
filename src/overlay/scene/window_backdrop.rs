// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The set-master window's backdrop (night-caffeine-3): the
//! owner's own ask, moved here whole from paint_window.rs by the
//! LOC cap's no-mercy law - a pure move, the craft unchanged.

use super::*;

// ── night-caffeine-3, the owner's backdrop ask ──────────────────────
//
// "background set-master floating window: gradient purple branding +
// pure black — bukan gradient biasa kayak teknik css" — two
// candidates, both implemented and pinned, ONE word carries the
// owner's pick:
//
// - `WindowBackdrop::AuroraVault` — the stage pools the brand
//   purple's deep twin from the base upward: a shaped, eased,
//   ORDERED-DITHERED sweep that never steps into bands (t^1.8: the
//   light pools at the base, slow to start); the header band, the
//   footer and the gap bands stay the pure black the owner's
//   earlier laws carved.
// - `WindowBackdrop::NebulaVignette` — the purple breathes from the
//   stage's CENTER: a radial glow behind the machinery, eased by the
//   estate's own ease-out family; the stage's corners are a black
//   vault. Both candidates stay inside the viewport band, so the
//   header, the footer and the gap bands keep their pure black.
//
// Both laws: the light's identity is the brand purple at 30%
// luminance (the machinery's ink reads above it — light behind
// smoke, never a paint job over the machinery), the weight rides
// one 4x4 ordered dither, and the paint stays inside the VIEWPORT's
// own band (the scroll law's stage) at the panel's alpha, yielding
// to every cell's and every label's rect — their pins were cut over
// the black scrim, and the scrim under the ink does not move.
// Neither is a CSS-rotate linear gradient: the luminance curves are
// shaped, the banding is killed, and the stage is the window's own.

/// The backdrop's light identity: the brand purple's deep twin —
/// the same hue at 30% luminance (#A855F7 -> #32194A; the rows'
/// ink reads above the light).
const BACKDROP_INK: Rgb = Rgb {
    r: 0x32,
    g: 0x19,
    b: 0x4A,
};

/// The two candidate backdrops (the owner picks; [`WINDOW_BACKDROP`]
/// carries the choice — a flip is one word, the unpicked variant
/// stays implemented and pinned).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WindowBackdrop {
    /// The vertical aurora sweep: the purple pools from the body's
    /// base, the header tier stays black.
    AuroraVault,
    /// The radial nebula: the purple breathes from the body's
    /// center, the rim a black vault.
    NebulaVignette,
}

/// The ACTIVE candidate — the owner's call (night-caffeine-3: both
/// render from the same law, the pick is this word).
pub(crate) const WINDOW_BACKDROP: WindowBackdrop = WindowBackdrop::NebulaVignette;

/// AuroraVault's weight at one body row: the eased deepening — the
/// light pools toward the base (t^1.8: slow start, deep finish),
/// 0 at the body's top. Pure.
fn aurora_weight(t: f64) -> f64 {
    t.clamp(0.0, 1.0).powf(1.8)
}

/// NebulaVignette's weight at one pixel: the radial glow's eased
/// fall from the body's center (the estate's own ease-out cubic
/// family), 0 at the radius. Pure.
fn nebula_weight(dx: f64, dy: f64, radius: f64) -> f64 {
    if radius <= 0.0 {
        return 0.0;
    }
    let d = ((dx * dx + dy * dy).sqrt() / radius).clamp(0.0, 1.0);
    ease_out_cubic(1.0 - d)
}

/// The 4x4 ordered dither, +-1/64 of the weight — the banding never
/// steps: the gradient reads as one continuous light field, the
/// same craft the font's field law carries to the light. Pure.
fn bayer_dither(x: i32, y: i32) -> f64 {
    const BAYER: [i32; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
    let cell = (y.rem_euclid(4) * 4 + x.rem_euclid(4)) as usize;
    (f64::from(BAYER[cell]) - 7.5) / 16.0 / 64.0
}

/// Paint the window's backdrop — the light over the black vault,
/// inside the stage's own bounds (the viewport: the scroll law's
/// band — the header, the footer and the gap bands stay the panel's
/// pure black), YIELDING to the machinery: every exclusion rect (a
/// cell's or a label's own rect) keeps the ink's black-backed stage,
/// the crystal cut and the blink fills blending over the scrim
/// exactly as their pins were cut. The light reads in the gaps and
/// margins between the machinery — light behind smoke. The aurora
/// pools over the stage's height; the nebula centers on the stage.
///
/// The drag lane's own law (night-caffeine-3, the drag-lag fix): the
/// exclusion test is ROW-BANDED, never per-pixel — the old lane ran
/// the whole rects vec for EVERY pixel (O(pixels x rects), ~13M rect
/// tests on the real panel), and the drag's per-frame cost ate the
/// pace budget the moment the light landed (the owner's report:
/// moving the set-master felt heavy and glitched). The banded lane
/// resolves the rects intersecting one ROW into a sorted span list
/// once, then walks the lit spans linearly; the row-constant math
/// (the aurora's weight, the nebula's dy) hoists out of the pixel
/// loop. Byte-identical by the pins; ~2.2-2.8x faster on the real
/// panel's geometry (the A/B pair's measured numbers).
pub(crate) fn paint_window_backdrop(
    pixels: &mut [u32],
    width: i32,
    _height: i32,
    stage: (i32, i32, i32, i32),
    exclusions: &[(i32, i32, i32, i32)],
    variant: WindowBackdrop,
    alpha: f64,
) {
    let (sx, sy, sw, sh) = stage;
    let sx2 = sx + sw;
    let sy2 = sy + sh;
    let cx = f64::from(sw) / 2.0;
    let cy = f64::from(sh) / 2.0;
    // The vault's own reach: 55% of the stage's long side — the
    // glow covers the full height yet the stage's corners stay
    // byte-black (the corners sit past the radius, the ease dies
    // before them): a breath inside a black vault, not a wash.
    let glow_radius = f64::from(sw.max(sh)) * 0.55;
    // The row scratch: reused across the whole paint so the span
    // resolution allocates once per call, never per row (the
    // per-frame drag path owns no heap churn).
    let mut spans: Vec<(i32, i32)> = Vec::with_capacity(exclusions.len());
    for py in sy..sy2 {
        // The row's span list: every exclusion intersecting this row
        // narrows to the stage's own band, the lit gaps between them
        // (sorted, cursor-coalesced) paint, the machinery's rects
        // never do.
        spans.clear();
        for &(ex, ey, ew, eh) in exclusions {
            if py >= ey && py < ey + eh {
                let x0 = ex.max(sx);
                let x1 = (ex + ew).min(sx2);
                if x1 > x0 {
                    spans.push((x0, x1));
                }
            }
        }
        spans.sort_unstable();
        // The row-constant weights: the aurora's curve is a pure
        // function of the row (one powf per row), the nebula's dy
        // rides one subtract — neither inside the pixel loop.
        let dy = f64::from(py - sy) + 0.5 - cy;
        let row_weight = match variant {
            WindowBackdrop::AuroraVault => {
                let t = f64::from(py - sy) / f64::from(sh.max(1));
                aurora_weight(t)
            }
            WindowBackdrop::NebulaVignette => 0.0,
        };
        let mut cursor = sx;
        for &(x0, x1) in &spans {
            paint_lit_span(
                pixels,
                width,
                sx,
                cx,
                cursor,
                x0,
                dy,
                row_weight,
                py,
                variant,
                glow_radius,
                alpha,
            );
            cursor = cursor.max(x1);
        }
        paint_lit_span(
            pixels,
            width,
            sx,
            cx,
            cursor,
            sx2,
            dy,
            row_weight,
            py,
            variant,
            glow_radius,
            alpha,
        );
    }
}

/// One lit horizontal run between two exclusion spans: the pixel
/// loop with no exclusion test inside it — the weight from the
/// variant's curve plus the dither, the ink at that weight, the
/// premultiplied write. The nebula's dx rides a linear walk; the
/// aurora reads the row's hoisted curve.
#[allow(clippy::too_many_arguments)]
fn paint_lit_span(
    pixels: &mut [u32],
    width: i32,
    sx: i32,
    cx: f64,
    from: i32,
    to: i32,
    dy: f64,
    row_weight: f64,
    py: i32,
    variant: WindowBackdrop,
    glow_radius: f64,
    alpha: f64,
) {
    if to <= from {
        return;
    }
    let base = (py * width) as usize;
    for px in from..to {
        let weight = match variant {
            WindowBackdrop::AuroraVault => (row_weight + bayer_dither(px, py)).clamp(0.0, 1.0),
            WindowBackdrop::NebulaVignette => {
                let dx = f64::from(px - sx) + 0.5 - cx;
                (nebula_weight(dx, dy, glow_radius) + bayer_dither(px, py)).clamp(0.0, 1.0)
            }
        };
        let color = Rgb {
            r: (f64::from(BACKDROP_INK.r) * weight) as u8,
            g: (f64::from(BACKDROP_INK.g) * weight) as u8,
            b: (f64::from(BACKDROP_INK.b) * weight) as u8,
        };
        let index = base + px as usize;
        if index < pixels.len() {
            pixels[index] = premultiplied(color, alpha);
        }
    }
}

#[cfg(test)]
// The three ups: this module rides the scene/ DIRECTORY (one
// level deeper than scene.rs, whose own mounts ride two) - a
// two-up mount resolves into src/test and the file is never found
// (the ffd0368 lesson: the whole compile estate went red on one
// dot).
#[path = "../../../test/overlay/backdrop_tests.rs"]
mod backdrop_tests;
