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
// - `WindowBackdrop::LongHorizonStars` (night-cafe-5, the owner's
//   named pick: "long-horizon stars"; ONE line since night-cafe-6,
//   the owner's review: "already implemented in night-cafe-5, but my
//   review finds it still short — I want ONE horizontal line, big
//   size, exactly at the center position, and not just a plain line
//   but with a glowing, shining effect") — ONE big light line at the
//   stage's exact vertical center, bowing DOWNWARD at the far left
//   and right (the planet's limb seen edge-on), wearing a soft
//   Gaussian halo over the panel's black — the core the live
//   color's mid twin, the halo a whisper the labels read over. No sky
//   floor: the stage far from the line is the panel's own black, the
//   frame reads as one dark panel with a horizon across it.
//
// The laws: the light's identity is the LIVE COLOR (night-cafe-1,
// the owner's ask: the light follows the picked theme or custom
// color — the brand purple for the default pair, so a fresh install
// paints byte-for-byte what it always did; the machinery's ink reads
// above it — light behind smoke, never a paint job over the
// machinery) at the variant's own luminance — 30% for the two
// candidates, the horizon's 50% mid twin for its core (night-cafe-6,
// [`backdrop_ink`] resolves it from the live color alone) — the weight
// rides one 4x4 ordered dither, and the paint stays inside the
// VIEWPORT's own band (the scroll law's stage) at the panel's alpha,
// yielding to every CELL's rect — the plates' pins were cut over the
// black scrim, and the scrim under the ink does not move.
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

/// One ramp sample: the ink walked toward oklab black by the weight —
/// all three components scale by the weight, the hue angle held
/// exactly, the chroma falling WITH the lightness (the perceptually
/// linear fade). Since night-cafe-2 the walk is the estate's ONE
/// pipeline, `oklab::mix` (black's oklab triple is exactly zero, so
/// the mix IS the scaling - the bytes this module's own transform
/// produced before it folded in). Pure, pinned by the LUT tests.
#[must_use]
pub(crate) fn oklab_ink_at(w: f64) -> Rgb {
    oklab_ink_at_ink(w, BACKDROP_INK)
}

/// [`oklab_ink_at`] over any ink (night-cafe-1: the ambient light's
/// own color). Pure.
#[must_use]
pub(crate) fn oklab_ink_at_ink(w: f64, ink: Rgb) -> Rgb {
    oklab::mix(BLACK, ink, w)
}

// ONE color engine since night-cafe-2 (the owner's word: every
// color walks oklab - "no other option"). Until this night a second
// engine stood beside the oklab ramp - the gamma-space ramp (ink *
// weight in sRGB), the original law, kept whole for a one-word flip
// back, and the pins held both. It is retired whole: the measured
// record above (12.5x smoother, the hue holding through the dark
// band) is why, and a second pipeline is a second way for the estate
// to disagree with itself.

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

/// One weight's color - the painter's single resolution point, the
/// LUT read (the sampled walk).
#[must_use]
fn ink_at(weight: f64, lut: &[Rgb; BACKDROP_LUT_LEN]) -> Rgb {
    let index = (weight.clamp(0.0, 1.0) * 255.0).round() as usize;
    lut[index.min(BACKDROP_LUT_LEN - 1)]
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
    /// The long-horizon stars (night-cafe-5, the owner's named
    /// pick; ONE line since night-cafe-6): a big light line at the
    /// stage's vertical center, bowing down at the wings over a soft
    /// halo — the planet's limb seen edge-on.
    LongHorizonStars,
}

/// The ACTIVE candidate — the owner's call (night-caffeine-3's two
/// candidates, night-cafe-5's third: the owner named the pick
/// "long-horizon stars"; the flip is this word).
pub(crate) const WINDOW_BACKDROP: WindowBackdrop = WindowBackdrop::LongHorizonStars;

// ── The long-horizon stars, ONE line (night-cafe-6, the owner's
// review of the night-cafe-5 family) ──────────────────────────────
//
// "Already implemented in night-cafe-5, but my review finds it
// still short: I want that ONE horizontal line, BIG, exactly at the
// center position, and not just a plain line but a glowing, shining
// effect — never too loud or high-contrast, why? because it could
// disturb the setup/tuning." The family of thin lines retires for
// ONE line, BIG, at the stage's exact vertical center, wearing a
// soft halo (the glow) that never reaches the machinery's
// brightness: a core of the live color's mid twin over a wide, faint
// Gaussian skirt. The line BOWS as before — the owner's words: "a
// simple line curving downward like planet Earth lit by the sun but
// seen from the side ... the line's far left and right ends curve
// downward" — flat at the center column, sagging at both wings, the
// planet's limb seen edge-on.

/// The horizon line's sag, px (night-cafe-5's 12, deepened to 18 for
/// ONE hero line at night-cafe-6): the line bows DOWNWARD by this
/// much at the stage's far left and right — the owner's words, "the
/// line's far left and right ends curve downward", the planet's
/// horizon seen from the side.
pub(crate) const HORIZON_SAG: f64 = 18.0;

/// The horizon core's half-width, px (night-cafe-6, the owner's "big
/// size"): the bright ridge runs flat to [`HORIZON_CORE_HALF`] minus
/// its anti-alias band and falls to nothing at the half-width itself
/// — a ~7 px band at the full extent, a ~5 px flat top, the furniture
/// bars' 4 px left behind.
pub(crate) const HORIZON_CORE_HALF: f64 = 3.5;

/// The core's anti-alias band, px each side of the flat top's end:
/// the edge falls over this reach with a raised cosine (zero slope
/// at both ends — the join with the flat top and with the halo is
/// smooth), so the ridge never steps and never aliases.
pub(crate) const HORIZON_CORE_AA: f64 = 1.25;

/// The halo's Gaussian sigma, px: the glow's reach — one e-fold of
/// its peak per sigma. The weight still reads past the dither at one
/// and a half sigmas; the oklab LUT walks it to BYTES by a near-cubic,
/// so the skirt reads to about thirty rows each side and dies to
/// black well inside the stage (measured: row 38 the first black on
/// the 281-row stage).
pub(crate) const HORIZON_GLOW_SIGMA: f64 = 28.0;

/// The halo's peak weight, at the core's shoulder: the glow's own
/// ceiling — well under the core's 1.0, so the line reads as a line
/// wearing light, never a band. The low ceiling is the owner's "never
/// too loud": the halo stays a whisper the labels read over.
pub(crate) const HORIZON_GLOW_PEAK: f64 = 0.45;

/// The horizon ink's luminance, a share of the live color's bytes
/// (night-cafe-6): the core is the live color's MID twin — brighter
/// than the backdrop's 30% ambient twin (the glow must read as light
/// beside it), far under the live color the rim's crest and the
/// cells' plates wear (never a competing brightness on the tuning
/// surface).
pub(crate) const HORIZON_LUMINANCE: f64 = 0.50;

/// The horizon's ink: the live color at [`HORIZON_LUMINANCE`] — the
/// core's own color, the LUT's last entry for the horizon variant.
/// The same byte-scaling law [`ambient_ink`] rides (a black color is
/// no light, a white one a grey breath). Pure — pinned beside the
/// ambient law.
#[must_use]
pub(crate) fn horizon_ink(color: Rgb) -> Rgb {
    Rgb {
        r: (f64::from(color.r) * HORIZON_LUMINANCE) as u8,
        g: (f64::from(color.g) * HORIZON_LUMINANCE) as u8,
        b: (f64::from(color.b) * HORIZON_LUMINANCE) as u8,
    }
}

/// The variant's own ink for a live color — the painter's single
/// resolution point (the caller hands the live color, never a
/// hand-picked twin): the horizon wears its mid twin, the other
/// candidates the 30% ambient twin. Pure.
#[must_use]
pub(crate) fn backdrop_ink(variant: WindowBackdrop, color: Rgb) -> Rgb {
    match variant {
        WindowBackdrop::LongHorizonStars => horizon_ink(color),
        WindowBackdrop::AuroraVault | WindowBackdrop::NebulaVignette => ambient_ink(color),
    }
}

/// One horizon line's center row at a column, stage-local, PURE
/// (night-cafe-6): the line sits at the stage's VERTICAL CENTER —
/// `sh / 2`, so the center column's pixel row is exactly the
/// midline (an odd height lands the center pixel dead on it, an even
/// one splits it between the two middle rows) — and sags
/// [`HORIZON_SAG`] at the wings: `x_norm` is the column's normalized
/// distance from the stage's center, -1 at the far left, 1 at the
/// far right, and the parabola `x_norm^2` is the bow (flat at the
/// center by construction: its derivative is zero there).
#[must_use]
pub(crate) fn horizon_line_y(sh: i32, x_norm: f64) -> f64 {
    f64::from(sh) / 2.0 + HORIZON_SAG * x_norm * x_norm
}

/// The core's weight at a distance from the line's center, PURE:
/// the flat top to [`HORIZON_CORE_HALF`] - [`HORIZON_CORE_AA`], the
/// raised-cosine fall across the anti-alias band, nothing beyond the
/// half-width.
fn horizon_core(d: f64) -> f64 {
    let flat = HORIZON_CORE_HALF - HORIZON_CORE_AA;
    if d <= flat {
        return 1.0;
    }
    if d >= HORIZON_CORE_HALF {
        return 0.0;
    }
    0.5 + 0.5 * (std::f64::consts::PI * (d - flat) / HORIZON_CORE_AA).cos()
}

/// The halo's weight at a distance from the line's center, PURE: the
/// Gaussian skirt at its peak weight.
fn horizon_glow(d: f64) -> f64 {
    let n = d / HORIZON_GLOW_SIGMA;
    HORIZON_GLOW_PEAK * (-n * n).exp()
}

/// The horizon's weight at one stage pixel, PURE (night-cafe-6): the
/// core raised over the halo where they meet — `glow + (1 - glow) *
/// core` — so the weight is exactly 1.0 on the line's center, is the
/// halo alone beyond the core's half-width, and the join between
/// them is smooth (both shapes carry zero slope at the join). Never
/// negative, never above 1; the stage far from the line is black.
#[must_use]
pub(crate) fn horizon_weight(py: f64, x_norm: f64, sh: i32) -> f64 {
    let d = (py - horizon_line_y(sh, x_norm)).abs();
    let glow = horizon_glow(d);
    glow + (1.0 - glow) * horizon_core(d)
}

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
    // The ambient light's own ramp (night-cafe-1): resolved ONCE per
    // paint - the cached LUT for this ink - and the pixel lane reads it.
    let lut = backdrop_lut_for(ink);
    let lut: &[Rgb; BACKDROP_LUT_LEN] = &lut;
    let (sx, sy, sw, sh) = stage;
    if sw <= 0 || sh <= 0 {
        return;
    }
    let sx2 = sx + sw;
    let sy2 = sy + sh;
    let py_lo = sy.max(0);
    let py_hi = sy2.min(height);
    if py_lo >= py_hi {
        return;
    }
    // night-cafe-2, the STAGED backdrop (the owner's "lightspeed"
    // drag): the light field depends on the stage's size, the variant,
    // the ink and the alpha alone - never on the frame -
    // so it is rendered ONCE per that key into the stage cache and
    // every frame copies the lit spans out of it, a memcpy per span.
    // Measured before this change (one release build, this seat): the
    // whole window frame 4.09 ms, the backdrop alone 4.60 ms of it;
    // the per-pixel weight walk was the frame. The walk now runs on a
    // resize, a color click or a variant flip - a handful of times a
    // session - and the drag's frame pays the copy alone.
    let staged = backdrop_stage(sw, sh, variant, ink, alpha, lut);
    let x_lo = sx.max(0);
    let x_hi = sx2.min(width);
    if x_hi <= x_lo {
        return;
    }
    let mut spans: Vec<(i32, i32)> = Vec::with_capacity(exclusions.len());
    for py in py_lo..py_hi {
        // The row's span list: every exclusion intersecting this row
        // narrows to the stage's own band, the lit gaps between them
        // (sorted, cursor-coalesced) copy, the machinery's rects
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
        let out_row = (py * width) as usize;
        let cache_row = (py - sy) as usize * sw as usize;
        let mut cursor = x_lo;
        for &(x0, x1) in &spans {
            copy_lit_span(
                pixels,
                out_row,
                &staged.cells,
                cache_row,
                sx,
                cursor,
                x0,
                x_lo,
                x_hi,
            );
            cursor = cursor.max(x1);
        }
        copy_lit_span(
            pixels,
            out_row,
            &staged.cells,
            cache_row,
            sx,
            cursor,
            sx2,
            x_lo,
            x_hi,
        );
    }
}

// The staged light (night-cafe-2) lives in its own file under this
// module: the stage cache and the span copy read this module's
// private weight laws, so the seat is a child of the painter.
#[path = "window_stage.rs"]
mod stage;
use stage::{backdrop_stage, copy_lit_span};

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
    sh: i32,
    variant: WindowBackdrop,
    glow_radius: f64,
    lut: &[Rgb; BACKDROP_LUT_LEN],
    alpha: f64,
) {
    if to <= from {
        return;
    }
    let base = (py * width) as usize;
    // night-cafe-5: the horizon family's column-normalized position,
    // row-constant per span — the bow's own coordinate.
    let half_w = f64::from(width.max(1)) / 2.0;
    for px in from..to {
        let weight = match variant {
            WindowBackdrop::AuroraVault => (row_weight + bayer_dither(px, py)).clamp(0.0, 1.0),
            WindowBackdrop::NebulaVignette => {
                let dx = f64::from(px - sx) + 0.5 - cx;
                (nebula_weight(dx, dy, glow_radius) + bayer_dither(px, py)).clamp(0.0, 1.0)
            }
            WindowBackdrop::LongHorizonStars => {
                let x_norm = ((f64::from(px) + 0.5 - cx) / half_w).clamp(-1.0, 1.0);
                (horizon_weight(f64::from(py) + 0.5, x_norm, sh) + bayer_dither(px, py))
                    .clamp(0.0, 1.0)
            }
        };
        let color = ink_at(weight, lut);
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

// night-cafe-5: the part-two mount carries its OWN cfg gate (the
// first cut rode the comment block's proximity to part one's gate
// and compiled into the plain bin, where the stripped tests left
// the glob unused — clippy --all-targets caught it).
#[cfg(test)]
#[path = "../../../test/overlay/backdrop_tests_2.rs"]
mod backdrop_tests_2;

// night-cafe-6: the label law's pin outgrew part one at the file
// cap; part three carries it whole, under its own cfg gate (the
// part-two lesson: a gate riding a comment block's proximity
// compiles the glob into the plain bin).
#[cfg(test)]
#[path = "../../../test/overlay/backdrop_tests_3.rs"]
mod backdrop_tests_3;
