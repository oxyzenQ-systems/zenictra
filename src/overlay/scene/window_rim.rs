// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The window border's ambient life (night-cafe-1): the owner's ask
//! — the border is not a hardcoded grey; it is ambient like the
//! window's light (the picked theme or custom color), and it LIVES:
//! one bright crest travels around the rim, starting at the front
//! top-left corner and arriving back there once per turn, slow (an
//! ambient pace, not an RGB strip's). Like RGB, but simpler: one
//! hue - the owner's own - riding a lightness wave.
//!
//! The cost, stated: the crest advances on its own slow tick (the
//! window's open clock, [`RIM_TICK_MS`]) and every tick repaints the
//! window into the out-buffer, where the player's diff engine finds
//! only the rim's moved cells to upload. The band walk is the rim's
//! own 2-pixel frame (a few thousand reads), never the panel. The
//! window closed, nothing ticks and nothing paints.

use super::*;

/// One full turn of the crest around the rim, in ms: fifty-four
/// seconds — the ambient pace, slowed 3x at night-cafe-3 and
/// another 1.5x at night-cafe-4 (the owner's word: thirty-six
/// still read too fast; the crest now walks slower than any
/// ambient light the desktop owns).
pub(crate) const RIM_PERIOD_MS: u64 = 54_000;

/// The rim's own tick: the crest advances every 80 ms (about twelve
/// steps a second), the slowest clock the player owns.
pub(crate) const RIM_TICK_MS: u64 = 80;

/// The rim's width in pixels: the panel's box painted this much
/// larger on every side (the rounded box's own frame).
const RIM_BAND: i32 = 2;

/// Where a rim pixel sits on the perimeter, pure: 0.0 at the front
/// top-left corner, walking CLOCKWISE along the top edge, down the
/// right, back along the bottom, up the left, and 1.0 is the corner
/// again. The outer rect is the rim box (the panel grown by the band
/// on every side). The two corner pixels belong to the edge they
/// meet first on the walk (the top before the sides, the bottom
/// before the left), so every rim pixel has ONE position.
#[must_use]
pub(crate) fn rim_pos(x: i32, y: i32, outer: (i32, i32, i32, i32)) -> f64 {
    let (ox, oy, ow, oh) = outer;
    let rel_x = (x - ox).clamp(0, ow - 1);
    let rel_y = (y - oy).clamp(0, oh - 1);
    let walked = if rel_y < RIM_BAND {
        f64::from(rel_x)
    } else if rel_x >= ow - RIM_BAND {
        f64::from(ow + rel_y)
    } else if rel_y >= oh - RIM_BAND {
        f64::from(ow + oh + (ow - 1 - rel_x))
    } else {
        f64::from(2 * ow + oh + (oh - 1 - rel_y))
    };
    walked / f64::from(2 * (ow + oh))
}

/// The crest's weight at one perimeter position, pure: 1.0 under the
/// crest, fading to 0.0 half a turn away, a raised cosine (one
/// smooth hill, no second crest). The crest sits at `phase` (0..1),
/// so phase 0 is the front top-left corner and phase 1 is the corner
/// again — the 360-degree walk the owner asked for.
#[must_use]
pub(crate) fn rim_wave(pos: f64, phase: f64) -> f64 {
    let delta = pos - phase;
    0.5 + 0.5 * (std::f64::consts::TAU * delta).cos()
}

/// One rim pixel's color, pure: the ink (the live color's dark twin,
/// the rim's resting shade) toward the live color itself by the
/// crest's weight.
#[must_use]
pub(crate) fn rim_color(ink: Rgb, color: Rgb, weight: f64) -> Rgb {
    let mix = |dark: u8, lit: u8| -> u8 {
        (f64::from(dark) + (f64::from(lit) - f64::from(dark)) * weight.clamp(0.0, 1.0)).round()
            as u8
    };
    Rgb {
        r: mix(ink.r, color.r),
        g: mix(ink.g, color.g),
        b: mix(ink.b, color.b),
    }
}

/// Paint the crest over the rim (night-cafe-1). The rim box was
/// painted first in the resting shade and the panel's black scrim
/// covered its center, so every pixel still reading the resting
/// shade inside the rim's frame band IS the rim — the walk reads
/// the band only (the panel's center is never touched), and every
/// rim pixel takes the crest's color at its own perimeter position.
#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_rim_life(
    pixels: &mut [u32],
    width: i32,
    height: i32,
    panel: (i32, i32, i32, i32),
    resting: u32,
    ink: Rgb,
    color: Rgb,
    opacity: f64,
    rim_ms: u64,
) {
    let (bx, by, bw, bh) = panel;
    let outer = (
        bx - RIM_BAND,
        by - RIM_BAND,
        bw + 2 * RIM_BAND,
        bh + 2 * RIM_BAND,
    );
    let phase = (rim_ms % RIM_PERIOD_MS) as f64 / RIM_PERIOD_MS as f64;
    let x_lo = outer.0.max(0);
    let x_hi = (outer.0 + outer.2).min(width);
    let y_lo = outer.1.max(0);
    let y_hi = (outer.1 + outer.3).min(height);
    for py in y_lo..y_hi {
        // A band row (the top or the bottom rim, corners included)
        // walks whole; a center row walks its two band ends alone (the
        // left and the right rim) - the panel's center is never read.
        let band_row = py < outer.1 + RIM_BAND || py >= outer.1 + outer.3 - RIM_BAND;
        let base = (py * width) as usize;
        let left_end = (outer.0 + RIM_BAND).min(x_hi).max(x_lo);
        let right_start = (outer.0 + outer.2 - RIM_BAND).max(x_lo).min(x_hi);
        let mut visit = |px: i32| {
            let index = base + px as usize;
            if pixels[index] == resting {
                let pos = rim_pos(px, py, outer);
                pixels[index] = premultiplied(rim_color(ink, color, rim_wave(pos, phase)), opacity);
            }
        };
        if band_row {
            for px in x_lo..x_hi {
                visit(px);
            }
        } else {
            for px in x_lo..left_end {
                visit(px);
            }
            for px in right_start..x_hi {
                visit(px);
            }
        }
    }
}
