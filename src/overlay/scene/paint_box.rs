// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
//! The rounded-box word painter the window and its cells ride — box, ink, clip and letter face.

use super::*;

/// The next free key for the window's add-bubble lane
/// (night-masterzen-3; the domain walk since night-cybergym-3): the
/// first key of the 50-key domain no live bubble owns — a letter
/// first, then a digit, then a no-shift symbol, then an arrow. Pure
/// — pinned by the scene tests.
pub fn next_free_key(bubbles: &[crate::config::Bubble]) -> Option<crate::keys::Key> {
    crate::keys::domain()
        .into_iter()
        .find(|key| !bubbles.iter().any(|b| b.key == *key))
}

/// Paint one rounded box with a word in it — the shared craft every
/// chrome surface rides (the pill stacks, the strip's field, the
/// strip's cells, the action pills). The word's ink is the same
/// glyph law a bubble's letter paints with; a space paints its gap
/// (the blank cell column), a None glyph paints nothing — the box
/// stays a box. The scale is the caller's law (pills size their
/// own words; the field's long verdicts ride a smaller one).
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_word_box(
    pixels: &mut [u32],
    width: i32,
    height: i32,
    rect: (i32, i32, i32, i32),
    word: &str,
    scale: i32,
    alpha: f64,
    style: &SceneStyle,
    radius: f64,
) {
    paint_word_box_ink(
        pixels, width, height, rect, word, scale, alpha, style, radius, LETTER_INK,
    );
}

/// The ink-lawed twin of [`paint_word_box`] (night-cybergym-4): the
/// same box craft with the CALLER's ink — the dimmed cell's
/// half-light word. One geometry law, two ink laws (the retired
/// tone cells' dark ink rode this twin until night-cybergym-11
/// retired the lane).
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_word_box_ink(
    pixels: &mut [u32],
    width: i32,
    height: i32,
    rect: (i32, i32, i32, i32),
    word: &str,
    scale: i32,
    alpha: f64,
    style: &SceneStyle,
    radius: f64,
    ink: Rgb,
) {
    paint_word_box_clipped(
        pixels, width, height, rect, word, scale, alpha, style, radius, ink, None,
    );
}

// ── the krypton field's blit (night-caffeine-2) ────────────────────
//
// The oQs field (font::glyph_field) rendered with its own ink law:
// every device pixel paints the coverage its own center earns
// under `clamp(0.5 - d * scale, 0, 1)`, SRC-OVER the destination —
// the twin's overwrite law died here (a half-alpha edge pixel used
// to REPLACE the fill it rode, storing its own half-transparency
// and punching a soft hole the compositor showed the desktop
// through; the fill under a soft edge stays now, the way a real
// rasterizer composes). Box-compatible at every scale: the ink
// never leaves the classic glyph cell the caller measured.

/// Blit one glyph's field inside the classic glyph cell `cell`
/// ((x, y, w, h) — the box the caller measured from the 5x7
/// metrics): every device pixel in the cell paints at the alpha its
/// center earns, composed src-over the destination. At scale 1 the
/// field is the classic face byte-for-byte; at every scale above,
// the aligned strokes stay pixel-exact and the curves soften.
/// Pure; clipped.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_glyph_field(
    pixels: &mut [u32],
    width: i32,
    height: i32,
    cell: (i32, i32, i32, i32),
    rows: [u8; 8],
    scale: i32,
    alpha: f64,
    clip: Option<(i32, i32, i32, i32)>,
    ink: Rgb,
) {
    let (cx, cy, _cw, _ch) = cell;
    if scale < 1 {
        return;
    }
    // The mask law (night-caffeine-2's performance half): the ink
    // law pre-rendered once per (glyph, scale) — the per-frame cost
    // is a lookup and a blend, the field walk paid at the first
    // paint and never again (the supermassive lanes' write-cost
    // pins ride this cache).
    let mask = font::krypton_mask(&rows, scale);
    if mask.w < 1 || mask.h < 1 {
        return;
    }
    let vx0 = clip.map(|c| c.0).unwrap_or(i32::MIN);
    let vx1 = clip.map(|c| c.2).unwrap_or(i32::MAX);
    let vy0 = clip.map(|c| c.1).unwrap_or(i32::MIN);
    let vy1 = clip.map(|c| c.3).unwrap_or(i32::MAX);
    let x0 = (cx + mask.x0).clamp(0, width).max(vx0);
    let x1 = (cx + mask.x0 + mask.w).clamp(0, width).min(vx1);
    let y0 = (cy + mask.y0).clamp(0, height).max(vy0);
    let y1 = (cy + mask.y0 + mask.h).clamp(0, height).min(vy1);
    for py in y0..y1 {
        let my = py - cy - mask.y0;
        for px in x0..x1 {
            let mx = px - cx - mask.x0;
            let byte = mask.alpha[(my * mask.w + mx) as usize];
            if byte == 0 {
                continue;
            }
            let a = alpha * f64::from(byte) / 255.0;
            let index = (py * width + px) as usize;
            if index < pixels.len() {
                pixels[index] = blend_over(pixels[index], premultiplied(ink, a));
            }
        }
    }
}

/// One word in the field face: every char blitted at its own
/// classic cell (6 columns of `scale` — 5 glyph, 1 gap), the face
/// the caller names, one law at every scale. Pure.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_word_field(
    pixels: &mut [u32],
    width: i32,
    height: i32,
    (ox, oy): (i32, i32),
    word: &str,
    scale: i32,
    alpha: f64,
    clip: Option<(i32, i32, i32, i32)>,
    ink: Rgb,
    face: fn(char) -> Option<[u8; 8]>,
) {
    for (i, ch) in word.chars().enumerate() {
        let Some(rows) = face(ch) else {
            continue;
        };
        let cell = (ox + i as i32 * 6 * scale, oy, 5 * scale, 7 * scale);
        paint_glyph_field(pixels, width, height, cell, rows, scale, alpha, clip, ink);
    }
}

// ── the crystal-cut cell (night-caffeine-2, the owner's ask;
//    night-cafe-3, the shapes follow the style) ────────────────────
//
// The owner retired the rounded pill ("gue bosen bro lihat
// buttonnya cuma rounded kek gitu") and asked for the rare,
// not-yet-a-product look: sharper, futuristic, masterclass LTS. The
// answer is the face's own cut vocabulary — the oQs letters wear
// chamfered terminals, the crystal cut; the buttons wear it too:
// the theme gradient for the fill, and a one-pixel machined BEVEL —
// the top edge and the upper cuts catch the light (a white lift),
// the bottom edge and the lower cuts sit in shadow (a black seat) —
// a plate that reads extruded, never decorated. The window's own
// furniture (the rim, the scrim, the rules, the floor) keeps the
// owner's rounding law; the CELLS alone wear the cut.
//
// night-cafe-3, the owner's next-level ask: the silhouette is no
// longer one hardcoded cut — every cell wears the SAME shape law
// the bubbles ride (the style row's own choice), REALTIME: a click
// on hexagon, oQs, circle or any of the seven re-cuts every button
// in the panel on the very next frame, no reload, no turn-off (the
// default is the estate's own oQs). Each silhouette is a TRUE-PIXEL
// SDF in the cell's wide frame — the bevel's one-pixel band stays
// one pixel whatever the shape — and every cut lives inside the
// word's own 8 px side margins: no ink is ever clipped by any
// silhouette, the bubble estate's no-clip law holding on the wide
// frame too.

/// The crystal cut's chamfer, px on the 26 px row: the 45-degree
/// corner cut the OCTAGON cell rides, sized to READ — a third of
/// the row's height (the first draft's 7 px cut invisibly at label
/// scale; the owner's eye named it on the rendered sheet). The
/// word's own 8 px side margins keep every glyph clear of it: at
/// the word's first column the cut reaches only the two rows above
/// the ink.
const CELL_CHAMFER: f64 = 10.0;

/// The oQs cell's two asymmetric cuts, px on the 26 px row: the
/// DEEP top-left plane and the SHALLOW bottom-right one — the
/// estate's own signature (the bubble's CUT_TL/CUT_BR proportions,
/// 0.7 and 0.42 of the half-extent, landed on integer legs so a
/// pixel center can sit exactly ON a plane and the pins can hold
/// the half-plate arithmetic). Both stay inside the word's 8 px
/// margins: the deep cut is 7, the shallow 4.
const CELL_CUT_TL: f64 = 7.0;
const CELL_CUT_BR: f64 = 4.0;

/// The hexagon cell's shoulder, px on the 26 px row: the flat-top
/// hexagon's top and bottom edges run straight from this inset to
/// its mirror, the sides sloping to the points at the vertical
/// middle — the wide-button hexagon. At the word's first column
/// (8 px in) the shoulder's boundary stands 3.4 px above the ink:
/// the slope never reaches a glyph.
const CELL_SHOULDER: f64 = 10.0;

/// The orion cell's scoop, px: a circle of this radius centered
/// 4 px out beyond each corner (both axes) bites a concave
/// quarter-arc into the plate — the four-point star's own waist
/// curves, the orion's identity on a wide frame (the full star
/// cannot hold a full-width word: its waist at the word's first
/// column is under a pixel tall, so the star's CURVE is the honest
/// cell shape, not its pinch). The arc's visible cut ends 0.4 px
/// left of the word's first inked column at the tightest row.
const CELL_SCOOP_R: f64 = 15.0;
const CELL_SCOOP_OUT: f64 = 4.0;

/// The bevel's light lift and shadow seat: the one-pixel inner band
/// along the silhouette's top walks toward white, along the bottom
/// toward black — the machined edge, sized to read as edge LIGHT
/// (the first drafts' soft pair read as gloss against the bright
/// purple top, the rendered sheet said so twice).
const CELL_BEVEL_LIGHT: f64 = 0.58;
const CELL_BEVEL_SEAT: f64 = 0.45;

/// One cell silhouette's signed distance, TRUE pixels (negative
/// inside), in the cell's own frame — `lx`/`ly` the pixel's
/// coordinates from the cell's top-left, `wf`/`hf` the cell's
/// pixel size. The seven shapes the style row names, each the wide-
/// frame reading of its bubble's own identity (the box the plain
/// walls, the rounded square the 4.5 px corners, the circle the
/// stadium — a true oval's tips read squashed at button width —
/// the hexagon the flat-top shoulders, the octagon the symmetric
/// 45-degree chamfers, the oQs the deep-and-shallow asymmetric
/// pair, the orion the concave corner scoops). Pure; the painter
/// and the pins read the one law.
#[must_use]
pub(super) fn cell_shape_d(
    shape: crate::settings::AdcStyle,
    lx: f64,
    ly: f64,
    wf: f64,
    hf: f64,
) -> f64 {
    use crate::settings::AdcStyle;
    // The walls' signed distances (negative inside), shared by every
    // branch: the box is the whole law for the plain square, the cut
    // family's base for the rest.
    let sx = (-lx).max(lx - wf);
    let sy = (-ly).max(ly - hf);
    let box_d =
        (sx.max(0.0) * sx.max(0.0) + sy.max(0.0) * sy.max(0.0)).sqrt() + sx.max(sy).min(0.0);
    let root2 = std::f64::consts::SQRT_2;
    match shape {
        AdcStyle::Box => box_d,
        // The rounded square: the bubble's ROUNDED_CORNER proportion
        // on the row's own height — 4.5 px corners at 26 px.
        AdcStyle::Rounded => {
            let rc = (bubble_paint::ROUNDED_CORNER * hf.min(wf) / 2.0)
                .min(hf / 2.0)
                .min(wf / 2.0);
            let cx = lx - wf / 2.0;
            let cy = ly - hf / 2.0;
            let qx = cx.abs() - (wf / 2.0 - rc);
            let qy = cy.abs() - (hf / 2.0 - rc);
            (qx.max(0.0) * qx.max(0.0) + qy.max(0.0) * qy.max(0.0)).sqrt() + qx.max(qy).min(0.0)
                - rc
        }
        // The circle: the stadium — semicircle ends of the row's own
        // half-height, straight walls between (an exact SDF, the
        // bevel band one pixel round the whole rim).
        AdcStyle::Circle => {
            let cap = hf.min(wf) / 2.0;
            let cx = lx - wf / 2.0;
            let cy = ly - hf / 2.0;
            let qx = cx.abs() - (wf / 2.0 - cap);
            let qy = cy.abs();
            (qx.max(0.0) * qx.max(0.0) + qy.max(0.0) * qy.max(0.0)).sqrt() + qx.max(qy).min(0.0)
                - cap
        }
        // The hexagon: the four shoulder planes (each through the
        // shoulder inset on one edge and the side's midpoint), the
        // flat top and bottom between them.
        AdcStyle::Hexagon => {
            let s = CELL_SHOULDER;
            let hy = hf / 2.0;
            let norm = (s * s + hy * hy).sqrt();
            let tl = (s * hy - hy * lx - s * ly) / norm;
            let tr = (s * hy - hy * (wf - lx) - s * ly) / norm;
            let bl = (s * hy - hy * lx - s * (hf - ly)) / norm;
            let br = (s * hy - hy * (wf - lx) - s * (hf - ly)) / norm;
            box_d.max(tl).max(tr).max(bl).max(br)
        }
        // The octagon: the night-caffeine-2 crystal cut itself —
        // four symmetric 45-degree chamfers, byte-identical to the
        // cut the owner approved.
        AdcStyle::Octagon => {
            let ux = lx.min(wf - lx);
            let uy = ly.min(hf - ly);
            let cut = (CELL_CHAMFER - ux - uy) / root2;
            box_d.max(cut)
        }
        // The oQs: the estate's signature pair — the deep top-left
        // plane, the shallow bottom-right — THE DEFAULT cell.
        AdcStyle::OQs => {
            let tl = (CELL_CUT_TL - lx - ly) / root2;
            let br = (CELL_CUT_BR - (wf - lx) - (hf - ly)) / root2;
            box_d.max(tl).max(br)
        }
        // The orion: the four concave scoops — each a circle
        // CELL_SCOOP_OUT beyond its corner biting the star's own
        // waist arc into the plate.
        AdcStyle::Orion => {
            let r = CELL_SCOOP_R;
            let out = CELL_SCOOP_OUT;
            let tl = (lx + out) * (lx + out) + (ly + out) * (ly + out);
            let tr = (wf - lx + out) * (wf - lx + out) + (ly + out) * (ly + out);
            let bl = (lx + out) * (lx + out) + (hf - ly + out) * (hf - ly + out);
            let br = (wf - lx + out) * (wf - lx + out) + (hf - ly + out) * (hf - ly + out);
            box_d
                .max(r - tl.sqrt())
                .max(r - tr.sqrt())
                .max(r - bl.sqrt())
                .max(r - br.sqrt())
        }
    }
}

/// Paint one set-master cell in the crystal craft
/// (night-caffeine-2; the silhouette the style's own since
/// night-cafe-3): the live shape's silhouette (a one-pixel
/// anti-aliased band, the same clamp law the glyphs ride), the
/// caller's fill pair as a vertical gradient, the machined bevel,
/// and the word's ink in the field face at the cell's own
/// centering. Pure; clipped.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_cell_crystal(
    pixels: &mut [u32],
    width: i32,
    height: i32,
    rect: (i32, i32, i32, i32),
    word: &str,
    scale: i32,
    alpha: f64,
    top: Rgb,
    bottom: Rgb,
    ink: Rgb,
    clip: Option<(i32, i32, i32, i32)>,
    shape: crate::settings::AdcStyle,
) {
    let (x, y, w, h) = rect;
    if w < 1 || h < 1 {
        return;
    }
    let vx0 = clip.map(|c| c.0).unwrap_or(i32::MIN);
    let vx1 = clip.map(|c| c.2).unwrap_or(i32::MAX);
    let vy0 = clip.map(|c| c.1).unwrap_or(i32::MIN);
    let vy1 = clip.map(|c| c.3).unwrap_or(i32::MAX);
    let x0 = x.clamp(0, width).max(vx0);
    let x1 = (x + w).clamp(0, width).min(vx1);
    let y0 = y.clamp(0, height).max(vy0);
    let y1 = (y + h).clamp(0, height).min(vy1);
    let (wf, hf) = (f64::from(w), f64::from(h));
    // night-cafe-2: the cell's fill walks oklab through the pair's
    // cached ramp; the bevel's one-pixel band mixes in oklab directly.
    let ramp = oklab::Ramp::new(top, bottom);
    for py in y0..y1 {
        // The row's fill and its two bevel shades are the row's alone:
        // mixed ONCE per row (the oklab mixes cost two transforms
        // each - per pixel they read a register).
        let row_ly = f64::from(py - y) + 0.5;
        let row_color = ramp.at(row_ly / hf);
        let row_lit = oklab::mix(row_color, WHITE, CELL_BEVEL_LIGHT);
        let row_seat = oklab::mix(row_color, BLACK, CELL_BEVEL_SEAT);
        for px in x0..x1 {
            // The pixel's center in the cell's own frame.
            let lx = f64::from(px - x) + 0.5;
            let ly = f64::from(py - y) + 0.5;
            // The silhouette's field: the live style's own distance
            // (night-cafe-3) — one law for every cell, the shape the
            // style row names, realtime.
            let d = cell_shape_d(shape, lx, ly, wf, hf);
            let a = (0.5 - d).clamp(0.0, 1.0) * alpha;
            if a <= 0.0 {
                continue;
            }
            // The fill: the gradient at the row's own walk; the
            // bevel's one-pixel inner band (d in (-1.5, -0.5])
            // rides the silhouette's light half and shadow half.
            let mut color = row_color;
            if d > -1.5 && d <= -0.5 {
                color = if row_ly * 2.0 <= hf {
                    row_lit
                } else {
                    row_seat
                };
            }
            let index = (py * width + px) as usize;
            if index < pixels.len() {
                pixels[index] = blend_over(pixels[index], premultiplied(color, a));
            }
        }
    }
    // The word's ink, on top of the plate: the field face at the
    // cell's own centering (the same law the retired pill rode).
    if !word.is_empty() {
        let word_w = (word.chars().count() as i32 * 6 - 1).max(0) * scale;
        let gx0 = (w - word_w) / 2;
        let gy0 = (h - font::GLYPH_H as i32 * scale) / 2;
        paint_word_field(
            pixels,
            width,
            height,
            (x + gx0, y + gy0),
            word,
            scale,
            alpha,
            clip,
            ink,
            font::oqs_glyph,
        );
    }
}

/// The viewport-lawed twin (night-cybergym-4, the scroll law): the
/// same craft with an optional CLIP rectangle (x0, y0, x1, y1) — the
/// scrolling content paints inside the frame's viewport and nowhere
/// else. The loop bounds narrow to the clip; the glyph math rides
/// the box's own frame unchanged (a clipped row is a row cut at the
/// viewport's edge, the phone-screen scroll look).
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_word_box_clipped(
    pixels: &mut [u32],
    width: i32,
    height: i32,
    (x, y, w, h): (i32, i32, i32, i32),
    word: &str,
    scale: i32,
    alpha: f64,
    style: &SceneStyle,
    radius: f64,
    ink: Rgb,
    clip: Option<(i32, i32, i32, i32)>,
) {
    let (top, bottom) = (style.gradient_start, style.gradient_end);
    let ramp = oklab::Ramp::new(top, bottom);
    // The word: one glyph-column of gap between letters — N
    // letters span (N*6 - 1) columns. The width is COMPUTED from
    // the word (the set-master's words differ: "set" is 3, "save"
    // is 4), so the box can never drift from the text it centers.
    // The .max(0) is night-compact-1's: the tree panel paints as
    // an empty word (fill only, no ink), and N=0 would span a
    // negative width; clamped, the panel is a plain box.
    let word_w = (word.chars().count() as i32 * 6 - 1).max(0) * scale;
    // The word box in the BOX'S OWN FRAME (lx/ly below are
    // box-frame: px - x, py - y). The first draft of this craft
    // added x/y here and the word never painted — the mixed frames
    // made `lx >= gx0` always false at any canvas size
    // (night-masterzen-3, the owner's "empty pills" report).
    let gx0 = (w - word_w) / 2;
    let gy0 = (h - font::GLYPH_H as i32 * scale) / 2;

    // The paint bounds: the buffer's own clip, narrowed to the
    // caller's viewport when one stands (the scroll law).
    let x0 = x.clamp(0, width).max(clip.map(|c| c.0).unwrap_or(i32::MIN));
    let x1 = (x + w)
        .clamp(0, width)
        .min(clip.map(|c| c.2).unwrap_or(i32::MAX));
    let y0 = y
        .clamp(0, height)
        .max(clip.map(|c| c.1).unwrap_or(i32::MIN));
    let y1 = (y + h)
        .clamp(0, height)
        .min(clip.map(|c| c.3).unwrap_or(i32::MAX));
    for py in y0..y1 {
        // The gradient is the row's alone (night-cafe-2): one ramp
        // read per row, never per pixel.
        let row_color = ramp.at((f64::from(py - y) + 0.5) / f64::from(h));
        for px in x0..x1 {
            let lx = px - x;
            let ly = py - y;
            // The rounded box: the core rectangle plus four
            // corner circles of the box's radius.
            let cx = f64::from(lx) + 0.5;
            let cy = f64::from(ly) + 0.5;
            let r_edge = if cx < radius && cy < radius {
                ((cx - radius) * (cx - radius) + (cy - radius) * (cy - radius)).sqrt()
            } else if cx > f64::from(w) - radius && cy < radius {
                let e = f64::from(w) - radius;
                ((cx - e) * (cx - e) + (cy - radius) * (cy - radius)).sqrt()
            } else if cx < radius && cy > f64::from(h) - radius {
                let e = f64::from(h) - radius;
                ((cx - radius) * (cx - radius) + (cy - e) * (cy - e)).sqrt()
            } else if cx > f64::from(w) - radius && cy > f64::from(h) - radius {
                let ex = f64::from(w) - radius;
                let ey = f64::from(h) - radius;
                ((cx - ex) * (cx - ex) + (cy - ey) * (cy - ey)).sqrt()
            } else {
                0.0
            };
            if r_edge > radius {
                continue;
            }
            let index = (py * width + px) as usize;
            if index < pixels.len() {
                pixels[index] = premultiplied(row_color, alpha);
            }
        }
    }
    // The word's ink, on top of the box, in the field face at every
    // scale (night-caffeine-2, one law): at scale 1 the field is the
    // classic face byte-for-byte, at every scale above the aligned
    // strokes stay pixel-exact and the curves soften — no parity
    // law, no floor, no second path. night-compact-1's empty word
    // paints no ink.
    if !word.is_empty() {
        paint_word_field(
            pixels,
            width,
            height,
            (x + gx0, y + gy0),
            word,
            scale,
            alpha,
            clip,
            ink,
            font::oqs_glyph,
        );
    }
}

/// Paint one plain word — text without a box (the window's label
/// rows: the title, the copyright, the section headers, the live
/// values). The same glyph law every chrome word rides, the ink the
/// letter's own, no fill, no rounding — the scrim behind it is the
/// panel's, not the word's. The optional clip narrows the paint
/// bounds (the scroll law's viewport, night-cybergym-4).
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_word(
    pixels: &mut [u32],
    width: i32,
    height: i32,
    rect: (i32, i32, i32, i32),
    word: &str,
    scale: i32,
    alpha: f64,
    clip: Option<(i32, i32, i32, i32)>,
) {
    paint_word_face(
        pixels,
        width,
        height,
        rect,
        word,
        scale,
        alpha,
        clip,
        // night-cybergym-8, the oQs face: the overlay's whole text
        // estate rides oxyzenQ-systems oQs — the local
        // Monaspace-Krypton-inspired face; there is no second
        // table to choose anymore, the parameter stays because the
        // arrows and any future face keep their own lane.
        font::oqs_glyph,
    );
}

/// The ink-lawed twin (night-cybercryo-21): the same plain word
/// in the CALLER's ink — the debug row paints the refusal's yellow
/// while its blip stands, the letter ink otherwise. One geometry
/// law, any ink.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_word_ink(
    pixels: &mut [u32],
    width: i32,
    height: i32,
    rect: (i32, i32, i32, i32),
    word: &str,
    scale: i32,
    alpha: f64,
    clip: Option<(i32, i32, i32, i32)>,
    ink: Rgb,
) {
    paint_word_face_ink(
        pixels,
        width,
        height,
        rect,
        word,
        scale,
        alpha,
        clip,
        font::oqs_glyph,
        ink,
    );
}

/// The face-lawed twin (night-cybergym-4): the same word craft
/// with the CALLER's glyph table — a custom face keeps its own
/// lane. One geometry law, any face.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_word_face(
    pixels: &mut [u32],
    width: i32,
    height: i32,
    rect: (i32, i32, i32, i32),
    word: &str,
    scale: i32,
    alpha: f64,
    clip: Option<(i32, i32, i32, i32)>,
    face: fn(char) -> Option<[u8; 8]>,
) {
    paint_word_face_ink(
        pixels, width, height, rect, word, scale, alpha, clip, face, LETTER_INK,
    );
}

/// The plain word's own core: the face AND the ink are the
/// caller's (the geometry never moves).
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_word_face_ink(
    pixels: &mut [u32],
    width: i32,
    height: i32,
    (x, y, _w, h): (i32, i32, i32, i32),
    word: &str,
    scale: i32,
    alpha: f64,
    clip: Option<(i32, i32, i32, i32)>,
    face: fn(char) -> Option<[u8; 8]>,
    ink: Rgb,
) {
    // night-caffeine-2, one law at every scale: the field face —
    // at scale 1 it IS the classic face, at every scale above the
    // aligned strokes stay pixel-exact and the curves soften (the
    // title tier's odd scale rides it as sharp as the body, the
    // twin's half-step shrink and the parity law both gone).
    let gy0 = (h - font::GLYPH_H as i32 * scale) / 2;
    paint_word_field(
        pixels,
        width,
        height,
        (x, y + gy0),
        word,
        scale,
        alpha,
        clip,
        ink,
        face,
    );
}
