// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
//! The bubble's painter — the seven shapes' distance fields, the glyph scale and the premultiplied ink.

use super::*;

/// The shape engine (night-masterzen-2, oxyzenQ-77ADC): the signed
/// distance to a shape's boundary, centered coordinates, `r` the
/// shape's circumradius (the box's half). `d <= 0` is inside;
/// `d <= 0 && d > -ring_w` is the ring band. The seven shapes:
///
/// - the circle (the original bubble): `hypot - r`;
/// - the hexagon (the default): pointy-top, the three band
///   constraints at 0/60/120 degrees, inradius `r*sqrt(3)/2`;
/// - the rounded square: the standard rounded-rect SDF (half-size
///   `0.98r`, corner `0.35r`) — the fullest shape in the box;
/// - the octagon: the regular eight-gon, inradius `r*cos(22.5)`;
/// - the cut-corner square (cyberpunk 45 degrees): the square with
///   TWO asymmetric corner cuts — the top-left deep, the
///   bottom-right shallow — the silhouette that reads cyberpunk;
/// - the orion (night-masterzen-3, the owner's list): the
///   four-point star — the L^0.6 ball, a diamond whose sides pull
///   concave, tips on the axes at the circumradius, the sparkle
///   silhouette;
/// - the box (night-masterzen-3): the plain square — the walls
///   straight, the corners sharp, half-size `r/sqrt(2)` so the
///   corners ride the circumradius like every other shape's
///   extremes (the inscribed law).
///
/// Pure, pinned by the scene tests (each style's fill count is
/// distinct; the ring and the glyph ride every shape).
///
/// The shape engine's own constants — lifted (night-cybergym-6,
/// oQs DEEP, the owner's pick) from the SDF's arms to named
/// laws so each silhouette and the glyph-fit law below share the
/// one number: a shape and its letter's cell can never drift apart
/// (the orion's ORION_P precedent, now the estate's discipline).
///
/// The orion's power exponent (night-cybergym-6, lifted from the
/// SDF's own arm to a named constant): the L^0.6 ball — the star's
/// silhouette law and its glyph-fit law share the one number, so
/// the letter's cell and the shape's waist can never drift apart.
pub(super) const ORION_P: f64 = 0.6;

/// The hexagon's inradius factor and plane normal: sqrt(3)/2.
pub(super) const HEX_SIN_60: f64 = 0.866_025_4;

/// The rounded square's half-extent factor.
pub(super) const ROUNDED_HALF: f64 = 0.98;

/// The rounded square's corner radius factor.
pub(super) const ROUNDED_CORNER: f64 = 0.35;

/// The octagon's inradius factor: cos(22.5 degrees).
pub(super) const OCT_INRADIUS: f64 = 0.923_879_5;

/// The cut-corner square's half-extent factor.
pub(super) const CUT_HALF: f64 = 0.82;

/// The cut's deep top-left plane depth (a fraction of the half-extent).
pub(super) const CUT_TL: f64 = 0.7;

/// The cut's shallow bottom-right plane depth (a fraction of the half-extent).
pub(super) const CUT_BR: f64 = 0.42;

/// The glyph cell's half-extents the inscribed laws share: five
/// wide, seven tall — the 5x7 glyph domain's own proportion.
pub(super) const CELL_HALF_W: f64 = 2.5;
pub(super) const CELL_HALF_H: f64 = 3.5;

pub(super) fn shape_sdf(shape: crate::settings::AdcStyle, dx: f64, dy: f64, r: f64) -> f64 {
    match shape {
        crate::settings::AdcStyle::Circle => (dx * dx + dy * dy).sqrt() - r,
        crate::settings::AdcStyle::Hexagon => {
            let a = r * HEX_SIN_60;
            let b1 = (dx * 0.5 + dy * HEX_SIN_60).abs();
            let b2 = (dx * 0.5 - dy * HEX_SIN_60).abs();
            dx.abs().max(b1).max(b2) - a
        }
        crate::settings::AdcStyle::Rounded => {
            let a = r * ROUNDED_HALF;
            let c = r * ROUNDED_CORNER;
            let qx = dx.abs() - (a - c);
            let qy = dy.abs() - (a - c);
            let corner = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
            corner + qx.max(qy).min(0.0) - c
        }
        crate::settings::AdcStyle::Octagon => {
            let i = r * OCT_INRADIUS;
            let diag = (dx.abs() + dy.abs()) * std::f64::consts::FRAC_1_SQRT_2;
            dx.abs().max(dy.abs()).max(diag) - i
        }
        crate::settings::AdcStyle::OQs => {
            let a = r * CUT_HALF;
            let cut_tl = a * CUT_TL;
            let cut_br = a * CUT_BR;
            let square = dx.abs().max(dy.abs()) - a;
            // The 45-degree cuts: top-left (deep) and bottom-right
            // (shallow) — the diagonal planes.
            let tl = -(dx + dy) - (2.0 * a - cut_tl);
            let br = (dx + dy) - (2.0 * a - cut_br);
            square.max(tl).max(br)
        }
        crate::settings::AdcStyle::Orion => {
            // The L^p ball with p < 1: a diamond whose sides curve
            // CONCAVE (p = 0.6 — the waist pulls to ~0.45r while the
            // tips stay at r). The power form is not a true distance
            // near the tips (the field steepens there), which the
            // ring reads as a taper — the star's own craft.
            let p = ORION_P;
            (dx.abs().powf(p) + dy.abs().powf(p)).powf(1.0 / p) - r
        }
        crate::settings::AdcStyle::Box => {
            let a = r * std::f64::consts::FRAC_1_SQRT_2;
            dx.abs().max(dy.abs()) - a
        }
    }
}

/// The glyph's scale law (night-cybergym-6, oQs DEEP — the
/// owner's pick): EVERY shape's letter rides the shape's own
/// INSCRIBED cell — the largest 5x7-proportioned box whose corners
/// stay inside the silhouette, each branch sized from the same
/// constants the shape's own SDF paints from (the orion's
/// whole-letter law, generalized to the whole estate). No ink is
/// ever clipped by any silhouette, at any size, for any glyph —
/// the retired box-band law (the inner square from the ring and a
/// pixel of breathing room) clipped the corner-inkers' stem tips
/// on the cut's deep plane at the default size, and above 48 px it
/// clipped even 'a' on the box and hexagon (up to ~3% at 64/96,
/// the audit's measurements). The 12 px floor keeps the orion's
/// honest clamp: no 5x7 cell rides any 12 px star body; the floor
/// clamps at scale 1 and clips, documented.
pub(crate) fn glyph_scale_for(shape: crate::settings::AdcStyle, size: i32) -> i32 {
    let r = f64::from(size) / 2.0;
    let (cx, cy) = (CELL_HALF_W, CELL_HALF_H);
    let k = match shape {
        // The circle: the cell corner's Euclidean reach binds.
        crate::settings::AdcStyle::Circle => r / (cx * cx + cy * cy).sqrt(),
        // The box: the straight wall under the cell's taller half.
        crate::settings::AdcStyle::Box => r * std::f64::consts::FRAC_1_SQRT_2 / cy,
        // The hexagon: the 60-degree plane at the (+x, +y) cell
        // corner binds — the wall (a / cx) and the mirrored plane
        // (a / (sin60*cy - 0.5*cx)) both sit slacker by 70%+.
        crate::settings::AdcStyle::Hexagon => r * HEX_SIN_60 / (0.5 * cx + HEX_SIN_60 * cy),
        // The octagon: the 45-degree plane at the (+x, +y) cell
        // corner binds — the axis wall (i / cy) sits slacker.
        crate::settings::AdcStyle::Octagon => {
            r * OCT_INRADIUS * std::f64::consts::SQRT_2 / (cx + cy)
        }
        // The rounded square: the cell corner rides the corner-arc
        // circle — centered at (a - c, a - c), radius c — and the
        // arc's upper root binds: (cx*k - q)^2 + (cy*k - q)^2 <=
        // c^2 with q = a - c, the taller half carrying the 12 in
        // 2*(cx+cy)*q and the 18.5 in cx^2 + cy^2. The straight
        // wall's own ceiling (a / cy) sits just above the root and
        // only governs the band below the arc's entry, where the
        // root already fits.
        crate::settings::AdcStyle::Rounded => {
            let (a, c) = (r * ROUNDED_HALF, r * ROUNDED_CORNER);
            let q = a - c;
            (q * 12.0 + (74.0 * c * c - 4.0 * q * q).sqrt()) / 37.0
        }
        // The cut: three budgets the four cell corners spend — the
        // wall (a / cy), the shallow bottom-right plane at the
        // (+x, +y) corner, and the deep top-left plane at the
        // (-x, -y) corner. The deep cut binds (the others sit
        // slacker by 30%+); the min carries the law without asking
        // the reader to trust the ordering.
        crate::settings::AdcStyle::OQs => {
            let a = r * CUT_HALF;
            let wall = a / cy;
            let tl = a * (2.0 - CUT_TL) / (cx + cy);
            let br = a * (2.0 - CUT_BR) / (cx + cy);
            wall.min(tl).min(br)
        }
        // The orion: the L^p ball's own diagonal — the star's law
        // since the whole-letter fix, unchanged.
        crate::settings::AdcStyle::Orion => {
            let cell_diagonal =
                (CELL_HALF_W.powf(ORION_P) + CELL_HALF_H.powf(ORION_P)).powf(1.0 / ORION_P);
            r / cell_diagonal
        }
    };
    (k as i32).max(1)
}

/// The descender law (night-cafe-2, the owner's "9 vs g"): since
/// the night the glyph tables carry EIGHT rows - the classic seven
/// and one descender row under the baseline - and g, j, p, q and y
/// wear it. A letter with ink below the baseline seats on its INK
/// in a bubble (the bowl above the middle, the tail under it: the
/// shape a reader tells a 9 by - the 9's bowl rides the cap line
/// and its stem ends ON the baseline), and its scale steps down -
/// one step at a time, never below 1 - while any ink cell's far
/// corner would leave the silhouette: the no-clip law
/// (night-cybergym-6) holds for the tail exactly as it held for
/// the cell. Every other glyph keeps the cell's own scale and the
/// optical lift. Pure; returns the scale and the cell's top edge
/// inside the bubble.
pub(super) fn seat_glyph(
    shape: crate::settings::AdcStyle,
    size: i32,
    glyph: Option<[u8; 8]>,
    lowercase: bool,
) -> (i32, i32) {
    let cell_scale = glyph_scale_for(shape, size);
    let Some(glyph) = glyph else {
        return (cell_scale, (size - font::GLYPH_H as i32 * cell_scale) / 2);
    };
    if glyph[7] == 0 {
        // The optical centering (night-cybergym-6): a lone x-height
        // letter lifts half a row so its mass sits centered.
        let x_height = lowercase && glyph[0] == 0 && glyph[1] == 0;
        let lift = i32::from(x_height) * (cell_scale / 2);
        return (
            cell_scale,
            (size - font::GLYPH_H as i32 * cell_scale) / 2 - lift,
        );
    }
    let first = (0..font::GLYPH_ROWS as usize)
        .find(|r| glyph[*r] != 0)
        .unwrap_or(0) as i32;
    let rows = font::GLYPH_ROWS as i32;
    let (center, radius) = (f64::from(size) / 2.0, f64::from(size) / 2.0);
    let fits = |scale: i32, cell_top: i32| -> bool {
        for r in first..rows {
            for c in 0..5 {
                if glyph[r as usize] & (1 << (4 - c)) == 0 {
                    continue;
                }
                for (dx, dy) in [(0, 0), (scale, 0), (0, scale), (scale, scale)] {
                    let px = (size - font::GLYPH_W as i32 * scale) / 2 + c * scale + dx;
                    let py = cell_top + r * scale + dy;
                    let (ex, ey) = (f64::from(px) - center, f64::from(py) - center);
                    if shape_sdf(shape, ex, ey, radius) > 0.0 {
                        return false;
                    }
                }
            }
        }
        true
    };
    let mut scale = cell_scale;
    loop {
        let ink_h = (rows - first) * scale;
        let cell_top = (size - ink_h) / 2 - first * scale;
        if scale <= 1 || fits(scale, cell_top) {
            return (scale, cell_top);
        }
        scale -= 1;
    }
}

// The paint twin carries the same allowance as the frame above:
// one flat value, eight fields of one bubble's render, not a
// design smell.
//
// night-cybergym-8, the emergence's `warp`: `Some((dx, dy, alpha))`
// shifts the PAINT box and scales its opacity — the black-hole
// birth's drift. The hit-test, the touch centers, and the carry
// math all ride the HOME box; the warp is paint-only.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_bubble(
    pixels: &mut [u32],
    width: i32,
    height: i32,
    bubble: &crate::config::Bubble,
    pressed: &[crate::keys::Key],
    grabbed: Option<crate::keys::Key>,
    selected: Option<crate::keys::Key>,
    style: &SceneStyle,
    warp: Option<(i32, i32, f64)>,
    motion: MotionPaint,
) {
    let size = style.size;
    // The warp: the emergence's drift — the paint box shifts by
    // the travel's remainder and the opacity scales by the
    // fade-in (the home box's geometry is the only truth the
    // interaction lanes ever read).
    let (warp_dx, warp_dy, warp_alpha) = warp.unwrap_or((0, 0, 1.0));
    let is_pressed = pressed.contains(&bubble.key);
    let is_grabbed = grabbed == Some(bubble.key);
    // The press motion (night-cybergym-13): the sheet's named motion
    // rides ONLY the pressed ink — the release lands home on the next
    // frame. The bubble's PLACE never moves (the hit-test and the
    // touch center stay honest) — only the paint does.
    let opacity = style.opacity
        * warp_alpha.clamp(0.0, 1.0)
        * (1.0 + if is_pressed { motion.brighten } else { 0.0 });
    let center = f64::from(size) / 2.0;
    let radius = center + if is_pressed { motion.radius_delta } else { 0.0 };
    let ring_w = (size / 12).max(2) as f64;
    // The press sink (night-cybergym-3, the premium touch — the
    // owner's ask: "when I press the keyboard key a on the bubble
    // with the a icon, it has a click effect"): the pressed bubble's
    // ink paints a couple of rows lower and returns on the keyup,
    // long-standing brighten. The motion's own lift rides on top:
    // the aurora's negative lift carries the ink UP — the "rise
    // and fall when pressed" the owner asked for.
    let sink = if is_pressed {
        PRESS_SINK_PX + motion.lift
    } else {
        0
    };

    // The palette: the vertical gradient walk (start at the top,
    // end at the bottom), brightened under the key's press, with the
    // ring chosen by the scene's mode.
    let (mut top, mut bottom) = (style.gradient_start, style.gradient_end);
    // night-cafe-2: every mix here walks oklab (the owner's one
    // pipeline) - the brightening and the ring once per bubble, the
    // gradient per pixel through the pair's cached ramp.
    if is_pressed {
        top = oklab::mix(top, WHITE, 0.25 + motion.brighten);
        bottom = oklab::mix(bottom, WHITE, 0.25 + motion.brighten);
    }
    let ring = if is_grabbed {
        WHITE
    } else if selected == Some(bubble.key) {
        // night-cafe-5: the rebind target wears the live color's
        // bright twin — the estate's one mark language.
        selection_ring_color(top)
    } else if style.edit_mode {
        oklab::mix(top, WHITE, 0.45)
    } else {
        oklab::mix(top, BLACK, 0.35)
    };
    let ramp = oklab::Ramp::new(top, bottom);
    let ring_grab_extra = if is_grabbed { 1.0 } else { 0.0 };

    // The glyph scale: the shape's own inscribed cell — every
    // corner-inker rides whole, no silhouette ever clips the ink.

    // The bubble's own glyph, hoisted from the walk (the optical
    // centering below reads it, and the loop no longer re-resolves
    // it): an arrow-INJECT bubble carries its arrow (the direction
    // it moves a character — the function is what the eye needs
    // mid-game), an arrow-KEYED bubble carries its key's own arrow
    // (night-cybergym-3: the key IS the arrow button), and a
    // character bubble its trigger's glyph.
    let glyph = match arrow_kind(bubble.inject) {
        Some(kind) => Some(font::arrow_glyph(kind)),
        None => match bubble.key {
            crate::keys::Key::Arrow(arrow) => Some(font::arrow_glyph(arrow_kind_of(arrow))),
            crate::keys::Key::Char(c) => font::oqs_glyph(c),
        },
    };
    // The optical centering (night-cybergym-6, oQs DEEP — the
    // owner's pick): a lone x-height letter rode its ink mass a
    // row below the cell's middle (the table's own signature: the
    // x-height letters leave rows 0-1 blank so a WORD's shared
    // baseline reads — inside a round bubble, a lone letter reads
    // low). The box lifts half a row so the mass sits centered;
    // words keep the shared baseline (the window's strips and
    // labels never ride this law), and neither do the marks — the
    // minus at the center row and the underscore at the baseline
    // are already their own optical law. The glyph's own table
    // decides (rows 0-1 blank AND the bubble's key a lowercase
    // letter): the arrows, the digits, and the ascenders keep the
    // geometric seat.
    // The seat (the same optical law, and the descender law beside
    // it - night-cafe-2): the glyph's own table decides.
    let lowercase = matches!(bubble.key, crate::keys::Key::Char(c) if c.is_ascii_lowercase());
    let (glyph_scale, gy0) = seat_glyph(style.shape, size, glyph, lowercase);
    let glyph_w = font::GLYPH_W as i32 * glyph_scale;

    // The bounding box, clipped to the buffer (the sink shifts the
    // PAINT, so the box sinks with it; the birth's warp shifts it
    // the same way — the home box's truth stays the hit-test's).
    let x0 = (bubble.x + warp_dx).clamp(0, width);
    let x1 = (bubble.x + warp_dx + size).clamp(0, width);
    let y0 = (bubble.y + sink + warp_dy).clamp(0, height);
    let y1 = (bubble.y + sink + warp_dy + size).clamp(0, height);

    for py in y0..y1 {
        // The gradient is the row's alone (night-cafe-2): read once per
        // row, never per pixel - the ramp lookup sits behind a shared
        // buffer the optimizer cannot hoist on its own.
        let row_color =
            ramp.at((f64::from(py - bubble.y - sink - warp_dy) + 0.5) / f64::from(size));
        for px in x0..x1 {
            // The pixel's position in the bubble's own frame.
            let lx = px - bubble.x - warp_dx;
            let ly = py - bubble.y - sink - warp_dy;
            let dx = f64::from(lx) + 0.5 - center;
            let dy = f64::from(ly) + 0.5 - center;
            // The shape engine: one SDF serves every style — inside
            // is the fill, the last ring_w is the ring, outside is
            // nothing (the buffer stays transparent — the scene
            // never overwrites).
            let d = shape_sdf(style.shape, dx, dy, radius);
            let color = if d <= 0.0 && d > -(ring_w + ring_grab_extra) {
                // The comet (night-cybergym-13): a bright highlight
                // rides the rim at the orbit's own angle — the one
                // ring pixel that answers WHITE while the key holds.
                if is_pressed && let Some(orbit) = motion.orbit {
                    let angle = dy.atan2(dx);
                    let mut delta = (angle - orbit).abs();
                    if delta > std::f64::consts::PI {
                        delta = std::f64::consts::TAU - delta;
                    }
                    if delta < 0.45 {
                        Some(WHITE)
                    } else {
                        Some(ring)
                    }
                } else {
                    Some(ring)
                }
            } else if d <= -(ring_w + ring_grab_extra) {
                // The gradient: t walks 0.0 (top) .. 1.0 (bottom).
                Some(row_color)
            } else {
                None
            };
            let Some(color) = color else { continue };
            let index = (py * width + px) as usize;
            if index < pixels.len() {
                pixels[index] = premultiplied(color, opacity);
            }
        }
    }
    // The letter over the fill (night-caffeine-2, one law at every
    // scale): the krypton field — at scale 1 it IS the classic
    // face, at every scale above the aligned strokes stay
    // pixel-exact and the curves soften, every edge pixel composed
    // SRC-OVER the fill under it (the twin's overwrite law punched
    // soft holes a half-alpha wide around every letter; the fill
    // under a soft edge stays now). The glyph box is the inscribed
    // cell the scale law measured: no ink ever leaves the
    // silhouette.
    if let Some(glyph) = glyph {
        let gx0 = (size - glyph_w) / 2;
        let cell = (
            bubble.x + warp_dx + gx0,
            bubble.y + sink + warp_dy + gy0,
            glyph_w,
            font::GLYPH_ROWS as i32 * glyph_scale,
        );
        paint_box::paint_glyph_field(
            pixels,
            width,
            height,
            cell,
            glyph,
            glyph_scale,
            opacity,
            None,
            LETTER_INK,
        );
    }
}

/// One ARGB8888 (premultiplied) pixel: the color at the scene's
/// opacity. Premultiplication is the wl_shm contract — R/G/B carry
/// their alpha already.
pub(super) fn premultiplied(color: Rgb, opacity: f64) -> u32 {
    let a = ((opacity.clamp(0.0, 1.0)) * 255.0).round() as u32;
    let m = |channel: u8| -> u32 { (u32::from(channel) * a + 127) / 255 };
    (a << 24) | (m(color.r) << 16) | (m(color.g) << 8) | m(color.b)
}

/// The premultiplied src-over law (night-caffeine-2): `src` over
/// `dst`, both premultiplied ARGB8888 — the compositor's own
/// arithmetic, done at the paint so a soft edge can sit on an
/// opaque fill without punching a hole in it. `out_a = src_a +
/// dst_a * (1 - src_a)` and the channels the same, each rounded
/// as `premultiplied` rounds. Pure.
pub(super) fn blend_over(dst: u32, src: u32) -> u32 {
    let sa = (src >> 24) & 0xFF;
    if sa == 255 {
        return src;
    }
    if sa == 0 {
        return dst;
    }
    let da = (dst >> 24) & 0xFF;
    let factor = 255 - sa;
    let blend = |sc: u32, dc: u32| -> u32 { sc + (dc * factor + 127) / 255 };
    let a = blend(sa, da);
    let channel = |shift: u32| -> u32 { blend((src >> shift) & 0xFF, (dst >> shift) & 0xFF) };
    (a << 24) | (channel(16) << 16) | (channel(8) << 8) | channel(0)
}
