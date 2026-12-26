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

// ── the smooth face's blit (night-cybercryo-22) ────────────────────
//
// The oQs smooth twin (font::smooth_rows) rendered with its own ink
// law: every set derived pixel paints at the coverage its
// neighborhood names — interior pixels full, boundary pixels
// softened — so the twin's curves read as strokes, not blocks. The
// blit is box-compatible: it centers the twin inside the classic
// glyph cell the caller already measured, so no layout ever moves.

/// Blit one smooth twin inside the classic glyph cell `cell`
/// ((x, y, w, h) — the box the caller measured from the 5x7
/// metrics): the twin renders at half the classic scale, centered,
/// every set pixel at its coverage. The caller guarantees the twin
/// fits (scale >= font::SMOOTH_MIN_SCALE). Pure; clipped.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_glyph_smooth(
    pixels: &mut [u32],
    width: i32,
    height: i32,
    cell: (i32, i32, i32, i32),
    rows: [u16; 14],
    scale: i32,
    alpha: f64,
    clip: Option<(i32, i32, i32, i32)>,
    ink: Rgb,
) {
    let half = (scale / 2).max(1);
    let (gw, gh) = (font::SMOOTH_W as i32 * half, font::SMOOTH_H as i32 * half);
    let (cx, cy, cw, ch) = cell;
    let gx = cx + (cw - gw) / 2;
    let gy = cy + (ch - gh) / 2;
    let vx0 = clip.map(|c| c.0).unwrap_or(i32::MIN);
    let vx1 = clip.map(|c| c.2).unwrap_or(i32::MAX);
    let vy0 = clip.map(|c| c.1).unwrap_or(i32::MIN);
    let vy1 = clip.map(|c| c.3).unwrap_or(i32::MAX);
    for (dr, row) in rows.iter().enumerate() {
        for dc in 0..10i32 {
            if row & (1 << (9 - dc)) == 0 {
                continue;
            }
            let bx = gx + dc * half;
            let by = gy + dr as i32 * half;
            let x0 = bx.clamp(0, width).max(vx0);
            let x1 = (bx + half).clamp(0, width).min(vx1);
            let y0 = by.clamp(0, height).max(vy0);
            let y1 = (by + half).clamp(0, height).min(vy1);
            if x0 >= x1 || y0 >= y1 {
                continue;
            }
            let a = alpha * font::smooth_coverage(&rows, dr, usize::try_from(dc).unwrap_or(0));
            if a <= 0.0 {
                continue;
            }
            let pixel = premultiplied(ink, a);
            for py in y0..y1 {
                for px in x0..x1 {
                    let index = (py * width + px) as usize;
                    if index < pixels.len() {
                        pixels[index] = pixel;
                    }
                }
            }
        }
    }
}

/// One word in the smooth face: every char's twin blitted at its own
/// classic cell (6 columns of `scale` — 5 glyph, 1 gap), the face
/// the caller names. The caller guarantees the twin fits. Pure.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_word_smooth(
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
        let Some(rows) = face(ch).map(font::smooth_rows) else {
            continue;
        };
        let cell = (ox + i as i32 * 6 * scale, oy, 5 * scale, 7 * scale);
        paint_glyph_smooth(pixels, width, height, cell, rows, scale, alpha, clip, ink);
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
    // The word's ink, on top of the box: the smooth face at every
    // EVEN scale it fits (night-cybercryo-22 — the parity law keeps
    // the odd title tier its own size), the classic table at the
    // odd scales and the scale-1 floor. night-compact-1's empty
    // word paints no ink.
    if scale >= font::SMOOTH_MIN_SCALE && scale % 2 == 0 && !word.is_empty() {
        paint_word_smooth(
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
    } else if !word.is_empty() {
        for py in y0..y1 {
            for px in x0..x1 {
                let lx = px - x;
                let ly = py - y;
                let in_word = lx >= gx0
                    && lx < gx0 + word_w
                    && ly >= gy0
                    && ly < gy0 + font::GLYPH_H as i32 * scale;
                if !in_word {
                    continue;
                }
                let col = ((lx - gx0) / scale) as u32;
                let within = col % 6;
                let cell = (col / 6) as usize;
                if within < font::GLYPH_W
                    && let Some(ch) = word.chars().nth(cell)
                    && let Some(glyph) = font::oqs_glyph(ch)
                    && (glyph[((ly - gy0) / scale) as usize] & (1 << (font::GLYPH_W - 1 - within)))
                        != 0
                {
                    let index = (py * width + px) as usize;
                    if index < pixels.len() {
                        pixels[index] = premultiplied(ink, alpha);
                    }
                }
            }
        }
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
    // night-cybercryo-22: the smooth face at every EVEN scale it
    // fits — the body labels, the input fields, the debug rows all
    // read from the twin. An ODD-scale word keeps the source table:
    // the title tier (3) must never collapse to the body tier's
    // glyph size (night-cybergym-8, the size hierarchy — the twin's
    // half-step at scale 3 equals the body's, and a word's pitch
    // has no room for the round-up). The classic table keeps the
    // scale-1 floor.
    if scale >= font::SMOOTH_MIN_SCALE && scale % 2 == 0 {
        let gy0 = (h - font::GLYPH_H as i32 * scale) / 2;
        paint_word_smooth(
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
        return;
    }
    let word_w = (word.chars().count() as i32 * 6 - 1).max(0) * scale;
    let gy0 = (h - font::GLYPH_H as i32 * scale) / 2;
    let x1 = (x + word_w)
        .clamp(0, width)
        .min(clip.map(|c| c.2).unwrap_or(i32::MAX));
    let y1 = (y + h)
        .clamp(0, height)
        .min(clip.map(|c| c.3).unwrap_or(i32::MAX));
    let y0 = y
        .clamp(0, height)
        .max(clip.map(|c| c.1).unwrap_or(i32::MIN));
    let x0 = x.clamp(0, width).max(clip.map(|c| c.0).unwrap_or(i32::MIN));
    for py in y0..y1 {
        for px in x0..x1 {
            let lx = px - x;
            let ly = py - y;
            let in_word =
                lx >= 0 && lx < word_w && ly >= gy0 && ly < gy0 + font::GLYPH_H as i32 * scale;
            if in_word {
                let col = (lx / scale) as u32;
                let within = col % 6;
                let cell_index = (col / 6) as usize;
                if within < font::GLYPH_W
                    && let Some(ch) = word.chars().nth(cell_index)
                    && let Some(glyph) = face(ch)
                    && (glyph[((ly - gy0) / scale) as usize] & (1 << (font::GLYPH_W - 1 - within)))
                        != 0
                {
                    let index = (py * width + px) as usize;
                    if index < pixels.len() {
                        pixels[index] = premultiplied(ink, alpha);
                    }
                }
            }
        }
    }
}
