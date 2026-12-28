// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The oklab color pipeline (night-cafe-2, the owner's law: every
//! color zenictra renders walks oklab - "no other option"; a custom
//! color arrives as `#rrggbb` and is RENDERED through oklab, so the
//! whole estate fades the same perceptual way). Until this module the
//! window's backdrop alone walked oklab (measured 12.5x smoother than
//! the gamma ramp) while every bubble gradient and every brightening
//! was a gamma-space channel blend, which drains the chroma toward
//! grey through the walk. Both engines now ride this one law.
//!
//! The cost law: a direct oklab mix is two cube-root transforms
//! (about a hundred nanoseconds), fine per bubble per frame and never
//! per pixel - so the gradient walks read a RAMP, the pair's walk
//! sampled once into 256 entries and cached per pair (the backdrop's
//! own pattern), and the per-pixel lane is one lookup. The cache is
//! the thread's own (the scene is single-threaded by contract) and
//! bounded; a pressed bubble's brightening moves the pair every frame
//! of its animation, and each new pair costs one 256-sample build.

use crate::config::Rgb;

/// The ramp's resolution - finer than the 8-bit output.
const RAMP_LEN: usize = 256;

/// The cache's bound: a window's frame paints the theme row (eleven
/// pairs), the color slots (up to fifty solids), the cells and the
/// brightened bubbles - every pair a frame reads must stay cached
/// between frames or the frame rebuilds ramps (measured: a 32-entry
/// cache thrashed the window frame by half a millisecond). The oldest
/// entry is evicted past it.
const RAMP_CACHE: usize = 128;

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

/// One color in oklab (L in 0..=1, a and b signed) - Björn
/// Ottosson's public-domain formulation. Pure.
fn to_oklab(color: Rgb) -> (f64, f64, f64) {
    let lr = srgb_to_linear(f64::from(color.r) / 255.0);
    let lg = srgb_to_linear(f64::from(color.g) / 255.0);
    let lb = srgb_to_linear(f64::from(color.b) / 255.0);
    let l = 0.412_221_470_8 * lr + 0.536_332_536_3 * lg + 0.051_445_992_9 * lb;
    let m = 0.211_903_498_2 * lr + 0.680_699_545_1 * lg + 0.107_396_956_6 * lb;
    let s = 0.088_302_461_9 * lr + 0.281_718_837_6 * lg + 0.629_978_700_0 * lb;
    let (l_, m_, s_) = (l.cbrt(), m.cbrt(), s.cbrt());
    (
        0.210_454_255_3 * l_ + 0.793_617_785_0 * m_ - 0.004_072_046_8 * s_,
        1.977_998_495_1 * l_ - 2.428_592_205_0 * m_ + 0.450_593_709_9 * s_,
        0.025_904_037_1 * l_ + 0.782_771_766_2 * m_ - 0.808_675_766_0 * s_,
    )
}

/// oklab back to sRGB, the channels clamped to the gamut. Pure.
fn from_oklab(l: f64, a: f64, b: f64) -> Rgb {
    let l3 = (l + 0.396_337_777_4 * a + 0.215_803_757_3 * b).powi(3);
    let m3 = (l - 0.105_561_345_8 * a - 0.063_854_172_8 * b).powi(3);
    let s3 = (l - 0.089_484_177_5 * a - 1.291_485_548_0 * b).powi(3);
    let lr = 4.076_741_662_1 * l3 - 3.307_711_591_3 * m3 + 0.230_969_929_2 * s3;
    let lg = -1.268_438_004_6 * l3 + 2.609_757_401_1 * m3 - 0.341_399_396_6 * s3;
    let lb = -0.004_196_086_3 * l3 - 0.703_418_614_7 * m3 + 1.707_614_701_0 * s3;
    let channel = |c: f64| (linear_to_srgb(c.clamp(0.0, 1.0)) * 255.0).round() as u8;
    Rgb {
        r: channel(lr),
        g: channel(lg),
        b: channel(lb),
    }
}

/// The direct oklab mix: `self` toward `other` by `t`, both colors
/// mapped into oklab, mixed there, mapped back. Pure - for the
/// per-bubble lanes (a brightening, a bevel), never the per-pixel one.
#[must_use]
pub(crate) fn mix(from: Rgb, to: Rgb, t: f64) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    let (l0, a0, b0) = to_oklab(from);
    let (l1, a1, b1) = to_oklab(to);
    from_oklab(l0 + (l1 - l0) * t, a0 + (a1 - a0) * t, b0 + (b1 - b0) * t)
}

/// A gradient pair's oklab walk, sampled once and read per pixel.
pub(crate) struct Ramp {
    cells: std::rc::Rc<[Rgb; RAMP_LEN]>,
}

impl Ramp {
    /// A solid pair (`top == bottom`) never builds: the walk is the
    /// color at every weight, so the ramp reads a constant instead of
    /// a 256-entry table - the color slots' pills ride this.
    #[must_use]
    pub(crate) fn solid(color: Rgb) -> Self {
        Self::new(color, color)
    }
}

type RampCells = std::rc::Rc<[Rgb; RAMP_LEN]>;

thread_local! {
    static RAMPS: std::cell::RefCell<Vec<(Rgb, Rgb, RampCells)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

impl Ramp {
    /// The ramp from `top` to `bottom`: the cached walk when the pair
    /// was seen before, a fresh 256-sample build otherwise.
    pub(crate) fn new(top: Rgb, bottom: Rgb) -> Self {
        let cells = RAMPS.with(|cache| {
            let mut cache = cache.borrow_mut();
            if let Some((_, _, cells)) = cache.iter().find(|(a, b, _)| *a == top && *b == bottom) {
                return std::rc::Rc::clone(cells);
            }
            if top == bottom {
                // A solid: every entry the color itself - no walk, no
                // transforms (the slots' pills and the solids' cost is
                // one array fill).
                let cells: RampCells = std::rc::Rc::new([top; RAMP_LEN]);
                if cache.len() >= RAMP_CACHE {
                    cache.remove(0);
                }
                cache.push((top, bottom, std::rc::Rc::clone(&cells)));
                return cells;
            }
            let mut built = [Rgb { r: 0, g: 0, b: 0 }; RAMP_LEN];
            for (index, entry) in built.iter_mut().enumerate() {
                *entry = mix(top, bottom, f64::from(index as u32) / (RAMP_LEN - 1) as f64);
            }
            let cells: std::rc::Rc<[Rgb; RAMP_LEN]> = std::rc::Rc::new(built);
            if cache.len() >= RAMP_CACHE {
                cache.remove(0);
            }
            cache.push((top, bottom, std::rc::Rc::clone(&cells)));
            cells
        });
        Self { cells }
    }

    /// Two ramps of one pair read one build (the cache's law, the
    /// cost record's whole story) - the pins' seam.
    #[cfg(test)]
    pub(crate) fn share_cells(a: &Self, b: &Self) -> bool {
        std::ptr::eq(std::rc::Rc::as_ptr(&a.cells), std::rc::Rc::as_ptr(&b.cells))
    }

    /// The walk at `t` in 0..=1 - one lookup. The ends are exact: the
    /// last entry is `bottom` itself, the first `top`.
    #[must_use]
    pub(crate) fn at(&self, t: f64) -> Rgb {
        let index = (t.clamp(0.0, 1.0) * (RAMP_LEN - 1) as f64).round() as usize;
        self.cells[index.min(RAMP_LEN - 1)]
    }
}
