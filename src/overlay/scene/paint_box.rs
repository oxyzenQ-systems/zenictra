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
    rows: [u8; 7],
    scale: i32,
    alpha: f64,
    clip: Option<(i32, i32, i32, i32)>,
    ink: Rgb,
) {
    let (cx, cy, cw, ch) = cell;
    if scale < 1 || cw < 1 || ch < 1 {
        return;
    }
    let vx0 = clip.map(|c| c.0).unwrap_or(i32::MIN);
    let vx1 = clip.map(|c| c.2).unwrap_or(i32::MAX);
    let vy0 = clip.map(|c| c.1).unwrap_or(i32::MIN);
    let vy1 = clip.map(|c| c.3).unwrap_or(i32::MAX);
    // The ink's own bounds: the strokes reach exactly the inked
    // cells' extent (the bridges stay inside their pair's bbox), and
    // the one-pixel band can pay ink no farther than a device pixel
    // beyond it — the blank corners of a glyph's cell (an x-height
    // letter's empty crown, a colon's air) skip the field walk
    // whole.
    let first_col = (0..5).find(|c| rows.iter().any(|r| r & (1 << (4 - *c)) != 0));
    let first_row = (0..7).find(|r| rows[*r] != 0);
    let (Some(fc), Some(fr)) = (first_col, first_row) else {
        return;
    };
    let last_col = (0..5).rfind(|c| rows.iter().any(|r| r & (1 << (4 - *c)) != 0));
    let last_row = (0..7).rfind(|r| rows[*r] != 0);
    let (lc, lr) = (last_col.unwrap_or(fc), last_row.unwrap_or(fr));
    let ink_x0 = cx + fc * scale - 1;
    let ink_x1 = cx + (lc + 1) * scale + 1;
    let ink_y0 = cy + fr as i32 * scale - 1;
    let ink_y1 = cy + (lr as i32 + 1) * scale + 1;
    let x0 = cx.clamp(0, width).max(vx0).max(ink_x0);
    let x1 = (cx + cw).clamp(0, width).min(vx1).min(ink_x1);
    let y0 = cy.clamp(0, height).max(vy0).max(ink_y0);
    let y1 = (cy + ch).clamp(0, height).min(vy1).min(ink_y1);
    let scale_f = f64::from(scale);
    for py in y0..y1 {
        for px in x0..x1 {
            let sx = (f64::from(px) + 0.5 - f64::from(cx)) / scale_f;
            let sy = (f64::from(py) + 0.5 - f64::from(cy)) / scale_f;
            let a = alpha * font::krypton_pixel_alpha(&rows, sx, sy, scale);
            if a <= 0.0 {
                continue;
            }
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
    face: fn(char) -> Option<[u8; 7]>,
) {
    for (i, ch) in word.chars().enumerate() {
        let Some(rows) = face(ch) else {
            continue;
        };
        let cell = (ox + i as i32 * 6 * scale, oy, 5 * scale, 7 * scale);
        paint_glyph_field(pixels, width, height, cell, rows, scale, alpha, clip, ink);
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
            let t = (f64::from(ly) + 0.5) / f64::from(h);
            let color = top.lerp(bottom, t);
            let index = (py * width + px) as usize;
            if index < pixels.len() {
                pixels[index] = premultiplied(color, alpha);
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
    face: fn(char) -> Option<[u8; 7]>,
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
    face: fn(char) -> Option<[u8; 7]>,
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
