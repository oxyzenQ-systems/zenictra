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
// Both laws: the light's identity is the LIVE COLOR at 30% luminance
// (night-cafe-1, the owner's ask: the light follows the picked
// theme or custom color — the brand purple for the default pair, so
// a fresh install paints byte-for-byte what it always did; the
// machinery's ink reads above it — light behind smoke, never a paint
// job over the machinery), the weight rides
// one 4x4 ordered dither, and the paint stays inside the VIEWPORT's
// own band (the scroll law's stage) at the panel's alpha, yielding
// to every CELL's rect — the plates' pins were cut over the black
// scrim, and the scrim under the ink does not move.
// night-caffeine-4, the owner's report ("the titles sit in
// sharp-cornered black boxes"): the LABELS ride the light — the
// window painter passes the cells' rects alone, so the gradient
// flows under every plain word and the ink reads above it (the
// light's own identity law). Neither is a CSS-rotate linear
// gradient: the luminance curves are shaped, the banding is killed,
// and the stage is the window's own.

/// The backdrop's light identity: the brand purple's deep twin —
/// the same hue at 30% luminance (#A855F7 -> #32194A; the rows'
/// ink reads above the light).
const BACKDROP_INK: Rgb = Rgb {
    r: 0x32,
    g: 0x19,
    b: 0x4A,
};

/// The AMBIENT ink, pure (night-cafe-1, the owner's ask: the window's
/// light follows the picked color, never a hardcoded purple): the live
/// color at the backdrop's own 30% luminance - the law the shipped
/// twin already carried (#A855F7 -> #32194A, byte-for-byte), now
/// applied to a theme's start or a custom color alike. A black color
/// is no light; a white one a grey breath; the hue is the owner's.
#[must_use]
pub(crate) fn ambient_ink(color: Rgb) -> Rgb {
    Rgb {
        r: (f64::from(color.r) * 0.30) as u8,
        g: (f64::from(color.g) * 0.30) as u8,
        b: (f64::from(color.b) * 0.30) as u8,
    }
}

// ── The oklab light engine (night-caffeine-3, the cosmostrix
// craft) ─────────────────────────────────────────────────────────
//
// The owner's question: "apakah pakai oklab color agar smooth
// seperti di project gue cosmostrix" — measured, the answer is
// yes: the gamma-space ramp's WORST adjacent perceptual step
// (oklab distance between consecutive weight levels) reads 0.0564
// while the oklab interpolation reads 0.0045 — a 12.5x smoother
// fade — and the purple's identity HOLDS through the whole band
// (the gamma ramp drains the chroma toward grey as the light
// dies; oklab keeps the hue, the branding the owner asked for).
// The dark half — where the eye reads banding hardest — is
// exactly where the win lives.
//
// The cost would have been per-pixel cbrt lanes; the LUT removes
// it: the ramp is sampled ONCE into 256 premultiplied-color
// entries (finer than the 8-bit output's own resolution — the
// ink's widest channel spans 74 levels, the LUT samples 256), and
// the per-pixel lane becomes one lookup — cheaper than the three
// multiplies the gamma ramp pays.

/// The pure sRGB transfer functions (the oklab reference's own
/// constants, Björn Ottosson's public-domain formulation).
fn srgb_to_linear(c: f64) -> f64 {
    if c <= 0.040_45 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb(c: f64) -> f64 {
    if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

/// The ink's oklab triple (L in 0..=1, a and b signed). Pure.
fn ink_oklab(ink: Rgb) -> (f64, f64, f64) {
    let lr = srgb_to_linear(f64::from(ink.r) / 255.0);
    let lg = srgb_to_linear(f64::from(ink.g) / 255.0);
    let lb = srgb_to_linear(f64::from(ink.b) / 255.0);
    let l = 0.412_221_470_8 * lr + 0.536_332_536_3 * lg + 0.051_445_992_9 * lb;
    let m = 0.211_903_498_2 * lr + 0.680_699_545_1 * lg + 0.107_396_956_6 * lb;
    let s = 0.088_302_461_9 * lr + 0.281_718_837_6 * lg + 0.629_978_700_5 * lb;
    let (l_, m_, s_) = (l.cbrt(), m.cbrt(), s.cbrt());
    (
        0.210_454_255_3 * l_ + 0.793_617_785_0 * m_ - 0.004_072_046_8 * s_,
        1.977_998_495_1 * l_ - 2.428_592_205_0 * m_ + 0.450_593_709_9 * s_,
        0.025_904_037_1 * l_ + 0.782_771_766_2 * m_ - 0.808_675_766_0 * s_,
    )
}

/// One ramp sample: the ink interpolated toward oklab black — all
/// three components scale by the weight, the hue angle held
/// exactly, the chroma falling WITH the lightness (the perceptually
/// linear fade). Pure, pinned by the LUT tests.
#[must_use]
pub(crate) fn oklab_ink_at(w: f64) -> Rgb {
    oklab_ink_at_ink(w, BACKDROP_INK)
}

/// [`oklab_ink_at`] over any ink (night-cafe-1: the ambient light's
/// own color). Pure.
#[must_use]
pub(crate) fn oklab_ink_at_ink(w: f64, ink: Rgb) -> Rgb {
    let (l, a, b) = ink_oklab(ink);
    let (l_, a_, b_) = (l * w, a * w, b * w);
    // The oklab -> LMS' cubes: the inverse transform's own
    // constants.
    let l3 = (l_ + 0.396_337_777_4 * a_ + 0.215_803_757_3 * b_).powi(3);
    let m3 = (l_ - 0.105_561_345_8 * a_ - 0.063_854_172_8 * b_).powi(3);
    let s3 = (l_ - 0.089_484_177_5 * a_ - 1.291_485_548_0 * b_).powi(3);
    let lr = 4.076_741_662_1 * l3 - 3.307_711_591_3 * m3 + 0.230_969_929_2 * s3;
    let lg = -1.268_438_004_6 * l3 + 2.609_757_401_1 * m3 - 0.341_399_396_6 * s3;
    let lb = -0.004_196_086_3 * l3 - 0.703_418_614_7 * m3 + 1.707_614_701_0 * s3;
    Rgb {
        r: (linear_to_srgb(lr.clamp(0.0, 1.0)) * 255.0).round() as u8,
        g: (linear_to_srgb(lg.clamp(0.0, 1.0)) * 255.0).round() as u8,
        b: (linear_to_srgb(lb.clamp(0.0, 1.0)) * 255.0).round() as u8,
    }
}

/// The two color engines behind the light (night-caffeine-3): the
/// owner decides, one word carries the pick, both stay implemented
/// and pinned — the same law the two shape candidates ride.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BackdropColor {
    /// The gamma-space ramp (the original law): ink * weight in
    /// sRGB space — brighter through the band, but the worst
    /// adjacent perceptual step reads 12.5x the oklab engine's.
    GammaRamp,
    /// The oklab-perceptual ramp (the cosmostrix craft): the fade
    /// is perceptually even, the purple's identity holds to the
    /// last breath — the measured smoother lane, free at runtime
    /// through the LUT.
    OklabPerceptual,
}

/// The ACTIVE color engine — the owner's call (night-caffeine-3:
/// the measured recommendation is oklab, the flip back is this
/// one word).
pub(crate) const BACKDROP_COLOR: BackdropColor = BackdropColor::OklabPerceptual;

/// The oklab ramp's sample count: 256 entries, one per 1/255 of
/// the weight band — finer than the 8-bit output's own resolution
/// for every channel of the ink (the widest spans 74 levels), so
/// the LUT never becomes the quantizer.
const BACKDROP_LUT_LEN: usize = 256;

/// The oklab ramp, sampled once and shared for the process's whole
/// life — the scene is single-threaded by contract; the OnceLock
/// only guards against the test fleet's parallel harness.
static BACKDROP_LUT: std::sync::OnceLock<[Rgb; BACKDROP_LUT_LEN]> = std::sync::OnceLock::new();

// night-cafe-1, the AMBIENT light: the ink is no longer one purple -
// it is the live color (a theme's start or a custom color) at the
// backdrop's own 30% luminance, and the LUT follows it. The ramp is
// rebuilt ONCE per color the owner picks and cached per ink (the
// thread's own: the scene is single-threaded by contract), bounded to
// the eleven themes plus a custom color, the oldest entry evicted -
// a frame pays one short search and one reference count, never a
// rebuild, so the realtime color click costs nothing per frame.
thread_local! {
    static BACKDROP_LUTS: std::cell::RefCell<Vec<(Rgb, std::rc::Rc<[Rgb; BACKDROP_LUT_LEN]>)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}
/// The per-color LUT cache's bound: the eleven themes plus the
/// custom color, the oldest evicted past it.
const BACKDROP_LUT_CACHE: usize = 12;

/// The LUT's read: the ramp sampled at 256 weights, entry 0 the
/// pure black, the last entry the ink itself. Pure — pinned by the
/// LUT tests.
fn backdrop_lut() -> &'static [Rgb; BACKDROP_LUT_LEN] {
    BACKDROP_LUT.get_or_init(|| build_backdrop_lut(BACKDROP_INK))
}

/// The ramp over one ink, sampled at 256 weights - entry 0 the pure
/// black, the last entry the ink itself. Pure.
fn build_backdrop_lut(ink: Rgb) -> [Rgb; BACKDROP_LUT_LEN] {
    let mut lut = [Rgb { r: 0, g: 0, b: 0 }; BACKDROP_LUT_LEN];
    for (index, entry) in lut.iter_mut().enumerate() {
        *entry = oklab_ink_at_ink(f64::from(index as u32) / 255.0, ink);
    }
    lut
}

/// The LUT for any ink (night-cafe-1): the cached ramp when the
/// color was seen before, a fresh build otherwise. The default ink
/// rides the process-wide OnceLock above (the pins read it).
fn backdrop_lut_for(ink: Rgb) -> std::rc::Rc<[Rgb; BACKDROP_LUT_LEN]> {
    BACKDROP_LUTS.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some((_, lut)) = cache.iter().find(|(cached, _)| *cached == ink) {
            return std::rc::Rc::clone(lut);
        }
        let fresh: std::rc::Rc<[Rgb; BACKDROP_LUT_LEN]> = std::rc::Rc::new(build_backdrop_lut(ink));
        if cache.len() >= BACKDROP_LUT_CACHE {
            cache.remove(0);
        }
        cache.push((ink, std::rc::Rc::clone(&fresh)));
        fresh
    })
}

/// The gamma ramp's own sample (the alternative engine, the
/// original law, kept honest for the pins): ink * weight, the
/// 8-bit quantization the dither breaks.
#[must_use]
pub(crate) fn gamma_ink_at(w: f64) -> Rgb {
    gamma_ink_at_ink(w, BACKDROP_INK)
}

/// [`gamma_ink_at`] over any ink. Pure.
fn gamma_ink_at_ink(w: f64, ink: Rgb) -> Rgb {
    Rgb {
        r: (f64::from(ink.r) * w) as u8,
        g: (f64::from(ink.g) * w) as u8,
        b: (f64::from(ink.b) * w) as u8,
    }
}

/// One weight's color, either engine — the painter's single
/// resolution point.
#[must_use]
fn ink_at(weight: f64, engine: BackdropColor, ink: Rgb, lut: &[Rgb; BACKDROP_LUT_LEN]) -> Rgb {
    match engine {
        BackdropColor::GammaRamp => gamma_ink_at_ink(weight, ink),
        BackdropColor::OklabPerceptual => {
            let index = (weight.clamp(0.0, 1.0) * 255.0).round() as usize;
            lut[index.min(BACKDROP_LUT_LEN - 1)]
        }
    }
}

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
/// cell's own plate) keeps the ink's black-backed stage, the crystal
/// cut and the blink fills blending over the scrim exactly as their
/// pins were cut. night-caffeine-4: the caller hands the CELLS'
/// rects alone — the labels ride the light (the ink reads above it),
/// and the black stage boxes the owner watched are gone. The light
/// reads in the gaps and margins between the machinery — light
/// behind smoke. The aurora pools over the stage's height; the
/// nebula centers on the stage.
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
// The painter's own allowance: the ink rides beside the variant
// (the paint twin below carries the same one).
#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_window_backdrop(
    pixels: &mut [u32],
    width: i32,
    height: i32,
    stage: (i32, i32, i32, i32),
    exclusions: &[(i32, i32, i32, i32)],
    variant: WindowBackdrop,
    ink: Rgb,
    alpha: f64,
) {
    paint_window_backdrop_with(
        pixels,
        width,
        height,
        stage,
        exclusions,
        variant,
        BACKDROP_COLOR,
        ink,
        alpha,
    )
}

/// The engine-parameterized half — the tests pin BOTH engines'
/// output through this door (the active pick reads the owner's
/// word; the unpicked engine stays proven, never dormant).
// The painter's own allowance (the paint twin below carries the
// same one): the render seam hands a flat frame's whole truth.
#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_window_backdrop_with(
    pixels: &mut [u32],
    width: i32,
    height: i32,
    stage: (i32, i32, i32, i32),
    exclusions: &[(i32, i32, i32, i32)],
    variant: WindowBackdrop,
    engine: BackdropColor,
    ink: Rgb,
    alpha: f64,
) {
    // The ambient light's own ramp (night-cafe-1): resolved ONCE per
    // paint - the cached LUT for this ink - and the pixel lane reads it.
    let lut = backdrop_lut_for(ink);
    let lut: &[Rgb; BACKDROP_LUT_LEN] = &lut;
    let (sx, sy, sw, sh) = stage;
    let sx2 = sx + sw;
    let sy2 = sy + sh;
    // THE CANVAS GATE (night-caffeine-3, the miri wall's own find):
    // the stage's band narrowed to the buffer's own extent BEFORE
    // any math — a window clamped onto a canvas shorter than the
    // panel (the miri fixture, a half-off-screen drag in production)
    // once walked rows the buffer could not hold, paying the full
    // weight ladder for pixels the index guard discarded. The
    // stage's OWN geometry stays untouched (cx/cy/the radius read
    // the full band), so every surviving pixel paints the same byte
    // it always did — the skipped rows wrote nothing by law.
    let py_lo = sy.max(0);
    let py_hi = sy2.min(height);
    if py_lo >= py_hi {
        return;
    }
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
    for py in py_lo..py_hi {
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
                engine,
                ink,
                lut,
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
            engine,
            ink,
            lut,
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
    engine: BackdropColor,
    ink: Rgb,
    lut: &[Rgb; BACKDROP_LUT_LEN],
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
        let color = ink_at(weight, engine, ink, lut);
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
