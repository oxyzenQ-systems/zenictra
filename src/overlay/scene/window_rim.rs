// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The window border's ambient life (night-cafe-1): the owner's ask
//! — the border is not a hardcoded grey; it is ambient like the
//! window's light (the picked theme or custom color), and it LIVES:
//! bright crests travel around the rim, starting at the front
//! top-left corner and arriving back there once per turn, slow (an
//! ambient pace, not an RGB strip's). Like RGB, but simpler: one
//! hue - the owner's own - riding a lightness wave.
//!
//! The cost, stated: the crests advance on their own slow tick (the
//! window's open clock, [`RIM_TICK_MS`]) and every tick repaints the
//! window into the out-buffer, where the compositor's diff finds
//! only the rim's moved cells to upload. The walk is the rim's own
//! frame band plus the four corner squares (a few thousand reads),
//! never the panel. The window closed, nothing ticks and nothing
//! paints. The ambient lane never draws into a busy slot (night-cafe-8:
//! [`super::SceneState::repaint_ambient`]) - a beat skipped is honest, a
//! frame torn into a buffer the compositor still reads is not.

use super::*;

/// One full turn of the crests around the rim, in ms: five and a half
/// seconds - the night-cafe-7 pace (13.5 s) raised 2.5x at night-cafe-8
/// (the owner's word: still too slow, 2.5x). The pace's history:
/// slowed 3x at night-cafe-3 and 1.5x at night-cafe-4, doubled at
/// night-cafe-6 and again at night-cafe-7, 2.5x at night-cafe-8. The
/// long crests (a quarter of the rim each, full live color at their
/// peaks) carry the faster walk: ~13 px per tick on the oQs-control's
/// frame - the same slide the owner read at night-cafe-7, now at 31
/// steps a second, never a strobe.
pub(crate) const RIM_PERIOD_MS: u64 = 5_400;

/// The rim's own tick: the crests advance every 32 ms (about 31 steps
/// a second). The night-cafe-7 tick was 80 ms with a 13.5 s turn; at
/// 2.5x the pace the 80 ms tick would jump the peak ~32 px a step, so
/// the tick rides down with the period and the per-step slide holds.
pub(crate) const RIM_TICK_MS: u64 = 32;

/// The rim's width in pixels: the panel's box painted this much
/// larger on every side (the rounded box's own frame).
const RIM_BAND: i32 = 2;

/// The rim box's corner radius, px: the rounded rim the painter draws
/// (`paint_word_box` at 16.0) and the panel inside it at 14.0 - the
/// same corner centers, the 2 px band curving with the box. The ring
/// is the box's own shape: a pixel is on the rim exactly when its
/// center sits inside the rim's corner circle and outside the panel's.
pub(crate) const RIM_RADIUS: i32 = 16;

/// The rim box's rounded perimeter, px, PURE: the two straight runs
/// and the four quarter-arcs of the corner radius. The radius clamps
/// to a box half's size (a tiny box has no straight run); the position
/// law reads the same clamp.
#[must_use]
pub(crate) fn rim_perimeter(outer: (i32, i32, i32, i32)) -> f64 {
    let (_ox, _oy, ow, oh) = outer;
    let r = rim_radius(outer);
    if r <= 0.0 {
        return 0.0;
    }
    2.0 * (f64::from(ow.max(0)) + f64::from(oh.max(0)) - 4.0 * r)
        + 4.0 * r * std::f64::consts::FRAC_PI_2
}

/// The corner radius the laws read, clamped to the box's halves.
fn rim_radius(outer: (i32, i32, i32, i32)) -> f64 {
    let (_ox, _oy, ow, oh) = outer;
    f64::from(RIM_RADIUS.min(ow / 2).min(oh / 2).max(0))
}

/// Is this pixel on the rim, PURE (night-cafe-8): the painter's own
/// shape, read back - inside the rim box's rounded corners (the
/// pixel's center within the radius of a corner center) and OUTSIDE
/// the panel's rounded box (beyond the panel's 14 px circle at the
/// same center), or in the 2 px frame band on a straight run. A pixel
/// of the panel's interior, the desktop outside the box, and the
/// corner square's covered pixels are never the rim. This is the law
/// the walk reads (night-cafe-7's walk visited the frame band alone -
/// the rounded corners' diagonal pixels kept the resting shade while
/// the crest passed, the owner's "a train entering an underground rail").
#[must_use]
pub(crate) fn on_rim(x: i32, y: i32, outer: (i32, i32, i32, i32)) -> bool {
    let (ox, oy, ow, oh) = outer;
    let rel_x = x - ox;
    let rel_y = y - oy;
    if rel_x < 0 || rel_y < 0 || rel_x >= ow || rel_y >= oh || ow <= 0 || oh <= 0 {
        return false;
    }
    let r = rim_radius(outer);
    if r <= 0.0 {
        return false;
    }
    // The corner squares: a pixel standing in one on both axes reads
    // its corner center's circles, never the band rule.
    let center = |v: i32, size: i32| -> Option<f64> {
        if f64::from(v) < r {
            Some(r)
        } else if f64::from(v) >= f64::from(size) - r {
            Some(f64::from(size) - r)
        } else {
            None
        }
    };
    if let (Some(ccx), Some(ccy)) = (center(rel_x, ow), center(rel_y, oh)) {
        let dx = f64::from(rel_x) + 0.5 - ccx;
        let dy = f64::from(rel_y) + 0.5 - ccy;
        let d = (dx * dx + dy * dy).sqrt();
        return d <= r && d > r - f64::from(RIM_BAND);
    }
    rel_x < RIM_BAND || rel_x >= ow - RIM_BAND || rel_y < RIM_BAND || rel_y >= oh - RIM_BAND
}

/// Where a rim pixel sits on the perimeter, pure: 0.0 where the top
/// edge leaves the front top-left corner (the corner's arc is the
/// turn's last stretch), walking CLOCKWISE along the top edge, down
/// the right, back along the bottom, up the left, and 1.0 is the
/// corner again. The perimeter is the ROUNDED box's own (night-cafe-8;
/// the night-cafe-1 law walked the rectangle and the corners' arcs
/// had no position at all): the straight runs by their length, the
/// four corner arcs by their angle at the corner's center - so the
/// crest passes a rounded corner at the perimeter's own speed, the
/// arc's every pixel carrying its place. The outer rect is the rim box
/// (the panel grown by the band on every side); a pixel outside the
/// box clamps to its edge, and the panel's interior (never the rim)
/// reads the nearest edge's frame.
#[must_use]
pub(crate) fn rim_pos(x: i32, y: i32, outer: (i32, i32, i32, i32)) -> f64 {
    let (ox, oy, ow, oh) = outer;
    let r = rim_radius(outer);
    if r <= 0.0 || ow <= 0 || oh <= 0 {
        return 0.0;
    }
    let fw = f64::from(ow);
    let fh = f64::from(oh);
    let straight_w = fw - 2.0 * r;
    let straight_h = fh - 2.0 * r;
    let arc = r * std::f64::consts::FRAC_PI_2;
    let perimeter = 2.0 * (straight_w + straight_h) + 4.0 * arc;
    if perimeter <= 0.0 {
        return 0.0;
    }
    // The pixel's center in the box's own frame.
    let cx = f64::from((x - ox).clamp(0, ow - 1)) + 0.5;
    let cy = f64::from((y - oy).clamp(0, oh - 1)) + 0.5;
    let (top, bottom, left, right) = (cy < r, cy > fh - r, cx < r, cx > fw - r);
    let walked = if top && left {
        // The turn's LAST quarter-arc: the left edge's end to the top
        // edge's start; the angle from the left direction up to the
        // top, so the turn closes where it began.
        perimeter - arc + r * (r - cy).atan2(r - cx)
    } else if top && right {
        straight_w + r * (cx - (fw - r)).atan2(r - cy)
    } else if bottom && right {
        straight_w + arc + straight_h + r * (cy - (fh - r)).atan2(cx - (fw - r))
    } else if bottom && left {
        2.0 * straight_w + straight_h + 2.0 * arc + r * (r - cx).atan2(cy - (fh - r))
    } else if top {
        cx - r
    } else if right {
        straight_w + arc + (cy - r)
    } else if bottom {
        straight_w + straight_h + 2.0 * arc + (fw - r - cx)
    } else if left {
        2.0 * straight_w + straight_h + 3.0 * arc + (fh - r - cy)
    } else {
        // The interior (never the rim): the left edge's own frame,
        // clamped to the edge's run - the value only has to be finite.
        2.0 * straight_w + straight_h + 3.0 * arc + (fh - r - cy).clamp(0.0, straight_h)
    };
    (walked / perimeter).rem_euclid(1.0)
}

/// The crest's half-width, as a fraction of the perimeter
/// (night-cafe-8): ONE EIGHTH each way - the traveling light spans a
/// QUARTER of the rim (~546 px on the oQs-control's frame), its peak
/// at the phase, falling to nothing a quarter turn from it.
///
/// The body's history: night-cafe-5's compact crest (one twelfth each
/// way) cured the half-turn wash the owner read as "stuck" (the shape
/// was the defect, not the clock); night-cafe-7 doubled it (a quarter
/// by the record, a twelfth each way in the constant) and the owner
/// still read it SHORT; night-cafe-8 lands the quarter in the
/// constant: long enough that one whole edge of the frame lights at a
/// time, the two crests' tails a quarter turn apart, the wash retired
/// by the same arithmetic (the midpoint between the crests is the
/// pure resting ink).
pub(crate) const RIM_CREST_HALF: f64 = 1.0 / 8.0;

/// One crest's weight at one perimeter position, pure: 1.0 under the
/// crest's peak, a raised cosine falling to 0.0 at
/// [`RIM_CREST_HALF`] each way (one hill, nothing beyond the crest's
/// span). The distance wraps (the perimeter is a circle: a crest at
/// 0.99 lights 0.01's neighborhood), so any phase, past the seam or
/// not, reads the same hill.
#[must_use]
pub(crate) fn rim_crest(pos: f64, phase: f64) -> f64 {
    let delta = ((pos - phase + 0.5).rem_euclid(1.0) - 0.5).abs();
    if delta >= RIM_CREST_HALF {
        return 0.0;
    }
    0.5 + 0.5 * (std::f64::consts::PI * delta / RIM_CREST_HALF).cos()
}

/// The rim's light at one perimeter position, pure (night-cafe-8, the
/// owner's "there must be 2 rim animations"): TWO crests, the second half a
/// turn ahead of the first, the pair walking together - two long
/// lights on opposite edges of the frame, the brighter of the two
/// where their tails could ever meet (they cannot: a quarter turn of
/// pure ink stands between a crest's edge and the other's).
#[must_use]
pub(crate) fn rim_wave(pos: f64, phase: f64) -> f64 {
    rim_crest(pos, phase).max(rim_crest(pos, phase + 0.5))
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

/// Paint the crests over the rim (night-cafe-1; night-cafe-8, the
/// corners walked). The rim box was painted first in the resting shade
/// and the panel's black scrim covered its center, so the pixels
/// [`on_rim`] names ARE the rim - the walk visits the frame band and
/// the four corner squares (never the panel's interior), and every rim
/// pixel takes the crests' color at its own perimeter position. The
/// membership is the painter's own geometry, never the resting byte
/// (a black ink rests in the panel's own black; the shape still knows
/// the ring).
#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_rim_life(
    pixels: &mut [u32],
    width: i32,
    height: i32,
    panel: (i32, i32, i32, i32),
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
        let rel_y = py - outer.1;
        // A band row (the top or the bottom rim, corners included)
        // walks whole; a corner-square row walks its two corner
        // squares (the arcs live there); a center row walks its two
        // band ends alone - the panel's center is never read.
        let band_row = rel_y < RIM_BAND || rel_y >= outer.3 - RIM_BAND;
        let corner_row = rel_y < RIM_RADIUS || rel_y >= outer.3 - RIM_RADIUS;
        let reach = if corner_row { RIM_RADIUS } else { RIM_BAND };
        let left_end = (outer.0 + reach).min(x_hi).max(x_lo);
        let right_start = (outer.0 + outer.2 - reach).max(x_lo).min(x_hi);
        let mut visit = |px: i32| {
            if !on_rim(px, py, outer) {
                return;
            }
            let index = (py * width + px) as usize;
            if let Some(slot) = pixels.get_mut(index) {
                let pos = rim_pos(px, py, outer);
                *slot = premultiplied(rim_color(ink, color, rim_wave(pos, phase)), opacity);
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
