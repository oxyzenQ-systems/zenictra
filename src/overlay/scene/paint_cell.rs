// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The oQs-control cell's own craft (night-caffeine-2's crystal cut;
//! night-cafe-3's dynamic silhouette): the seven true-pixel SDFs the
//! style row names, the machined bevel, and the plate painter — the
//! one cell silhouette law the whole panel rides, split from
//! paint_box.rs at its own seam (the 600-line cap's pure move).

use super::*;

// ── the crystal-cut cell (night-caffeine-2, the owner's ask;
//    night-cafe-3, the shapes follow the style) ────────────────────
//
// The owner retired the rounded pill ("I am tired of buttons
// that are only rounded like that") and asked for the rare,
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

/// Paint one oQs-control cell in the crystal craft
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
    hover: bool,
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
    // night-cafe-5, the hover's bevel (the owner's Option B pick):
    // the machined edge catches a little more light under the
    // finger — the plate reads touched before it is pressed.
    let bevel_light = CELL_BEVEL_LIGHT
        + if hover {
            super::cinema::HOVER_BEVEL_LIFT
        } else {
            0.0
        };
    for py in y0..y1 {
        // The row's fill and its two bevel shades are the row's alone:
        // mixed ONCE per row (the oklab mixes cost two transforms
        // each - per pixel they read a register).
        let row_ly = f64::from(py - y) + 0.5;
        let row_color = ramp.at(row_ly / hf);
        let row_lit = oklab::mix(row_color, WHITE, bevel_light);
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
        paint_box::paint_word_field(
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
