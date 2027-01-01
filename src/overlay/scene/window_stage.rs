// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The staged backdrop (night-cafe-2, the owner's "lightspeed" drag):
//! the window's light depends on the stage's size, the variant, the
//! ink and the alpha alone - never on the frame - so it
//! is rendered ONCE per that key and every frame copies the lit spans
//! out of the cache. A child of the painter: the cache and the copy
//! read the painter's private weight laws. night-cybermaster-4: the
//! blackhole's stage depends on one more thing - the frame's
//! attitude (the see-saw) - so the attitude joins the key: a hold
//! reads the cached stage, a sweep rebuilds it per tick, and the
//! other fields (rotation-free) key on the rest line and never
//! rebuild for a sweep.

use super::*;

/// One lit span copied out of the stage cache: the canvas span
/// narrowed to the stage's band and the buffer's extent, then the
/// bytes moved in one copy. (The painter's own allowance: the span's
/// two coordinate frames ride as arguments rather than a struct per
/// row.)
#[allow(clippy::too_many_arguments)]
pub(super) fn copy_lit_span(
    pixels: &mut [u32],
    out_row: usize,
    cells: &[u32],
    cache_row: usize,
    sx: i32,
    from: i32,
    to: i32,
    x_lo: i32,
    x_hi: i32,
) {
    let from = from.max(x_lo);
    let to = to.min(x_hi);
    if to <= from {
        return;
    }
    let local = cache_row + (from - sx) as usize;
    let out = out_row + from as usize;
    let len = (to - from) as usize;
    pixels[out..out + len].copy_from_slice(&cells[local..local + len]);
}

/// The staged light: the whole stage rendered once, stage-local.
pub(super) struct StageCache {
    key: (i32, i32, WindowBackdrop, Rgb, u64, HorizonRoll),
    pub(super) cells: Vec<u32>,
}

thread_local! {
    static STAGED_BACKDROP: std::cell::RefCell<Option<std::rc::Rc<StageCache>>> =
        const { std::cell::RefCell::new(None) };
}

/// The stage cache for this key: the one staged light the thread
/// holds (a window shows one stage at a time), rebuilt when the size,
/// the variant, the ink, the alpha or - for the blackhole alone - the
/// frame's attitude moves.
pub(super) fn backdrop_stage(
    sw: i32,
    sh: i32,
    variant: WindowBackdrop,
    ink: Rgb,
    alpha: f64,
    roll: HorizonRoll,
    lut: &[Rgb; BACKDROP_LUT_LEN],
) -> std::rc::Rc<StageCache> {
    STAGED_BACKDROP.with(|slot| {
        let mut slot = slot.borrow_mut();
        // The attitude is the blackhole's alone: every other field is
        // rotation-free, so the key reads the rest line for them and a
        // sweep never rebuilds their stage.
        let roll = if variant == WindowBackdrop::BlackHole {
            roll
        } else {
            HorizonRoll::FLAT
        };
        if let Some(held) = slot.as_ref()
            && held.key == (sw, sh, variant, ink, alpha.to_bits(), roll)
        {
            return std::rc::Rc::clone(held);
        }
        let cx = f64::from(sw) / 2.0;
        let cy = f64::from(sh) / 2.0;
        let glow_radius = f64::from(sw.max(sh)) * 0.55;
        let mut cells = vec![0u32; (sw * sh) as usize];
        for ly in 0..sh {
            let dy = f64::from(ly) + 0.5 - cy;
            let row_weight = match variant {
                WindowBackdrop::AuroraVault => aurora_weight(f64::from(ly) / f64::from(sh.max(1))),
                // The horizon family's weight is per-PIXEL (the bow
                // is column-dependent), like the nebula's — the row
                // carries no constant.
                WindowBackdrop::NebulaVignette
                | WindowBackdrop::LongHorizonStars
                | WindowBackdrop::StillSky
                | WindowBackdrop::SettlingDust
                | WindowBackdrop::BlackHole => 0.0,
            };
            paint_lit_span(
                &mut cells,
                sw,
                0,
                cx,
                0,
                sw,
                dy,
                row_weight,
                ly,
                sh,
                variant,
                roll,
                glow_radius,
                lut,
                alpha,
            );
        }
        let built = std::rc::Rc::new(StageCache {
            key: (sw, sh, variant, ink, alpha.to_bits(), roll),
            cells,
        });
        *slot = Some(std::rc::Rc::clone(&built));
        built
    })
}
