// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
//! The brand, the birth and the console's own painters — the pixel craft of the opening and the oQs face.

use super::*;

/// The brand flash (night-cybergym-13, the owner's masterclass
/// opening): `oxyzenQ-systems` at the canvas's exact center — ONLY
/// the `Q` wears the brand purple #A855F7, every other glyph white —
/// as large as the canvas allows (a 112 px cap; a narrow output scales
/// down so the word always fits). The timeline is the owner's words:
/// a fast flash in, a full-presence hold, then a slow fade to
/// nothing, and the bubbles arrive on the very next frame. Pure;
/// clipped to the buffer like every paint.
pub(super) fn paint_brand(
    pixels: &mut [u32],
    width: i32,
    height: i32,
    elapsed_ms: u64,
    style: &SceneStyle,
) {
    let alpha = brand_alpha(elapsed_ms) * style.opacity;
    if alpha <= 0.01 {
        return;
    }
    let cells = (BRAND_WORD.chars().count() as i32 * 6 - 1).max(1);
    let fit = (width * 9 / 10).max(1) / cells;
    let scale = fit.min(BRAND_CAP_PX / font::GLYPH_H as i32).max(1);
    let word_w = cells * scale;
    let word_h = font::GLYPH_H as i32 * scale;
    let x0 = (width - word_w) / 2;
    let y0 = (height - word_h) / 2;
    // night-cybercryo-22: the brand word rides the smooth twin at
    // every scale it fits — a lone word's cell has margins for the
    // odd scales' half-step, so any scale >= 2 reads from the twin
    // and the opening's curves are strokes, not blocks; the classic
    // table keeps the scale-1 floor.
    if scale >= font::SMOOTH_MIN_SCALE {
        for (i, ch) in BRAND_WORD.chars().enumerate() {
            let Some(rows) = font::oqs_glyph(ch).map(font::smooth_rows) else {
                continue;
            };
            let ink = if ch == 'Q' { BRAND_PURPLE } else { WHITE };
            paint_box::paint_glyph_smooth(
                pixels,
                width,
                height,
                (x0 + i as i32 * 6 * scale, y0, 5 * scale, 7 * scale),
                rows,
                scale,
                alpha,
                None,
                ink,
            );
        }
    } else {
        paint_brand_classic(
            pixels, width, height, elapsed_ms, style, alpha, scale, x0, y0,
        );
    }
    // The underline: a thin brand-purple rule under the word, its own
    // alpha a fraction of the word's — the one accent line the
    // masterclass flash wears.
    let rule_alpha = alpha * 0.55;
    let rule_y = y0 + word_h + scale;
    if (0..height).contains(&rule_y) {
        for px in x0.max(0)..(x0 + word_w).min(width) {
            let index = (rule_y * width + px) as usize;
            if index < pixels.len() && pixels[index] == 0 {
                pixels[index] = premultiplied(BRAND_PURPLE, rule_alpha);
            }
        }
    }
}

/// The brand word's classic pass (the smooth twin's scale-1 floor):
/// the original per-pixel walk, verbatim. Pure; clipped.
#[allow(clippy::too_many_arguments)]
fn paint_brand_classic(
    pixels: &mut [u32],
    width: i32,
    height: i32,
    _elapsed_ms: u64,
    _style: &SceneStyle,
    alpha: f64,
    scale: i32,
    x0: i32,
    y0: i32,
) {
    let word_w = (BRAND_WORD.chars().count() as i32 * 6 - 1).max(1) * scale;
    let word_h = font::GLYPH_H as i32 * scale;
    let x1 = (x0 + word_w).clamp(0, width);
    let y1 = (y0 + word_h).clamp(0, height);
    let base_x = x0.clamp(0, width);
    let base_y = y0.clamp(0, height);
    for py in base_y..y1 {
        for px in base_x..x1 {
            let lx = px - x0;
            let ly = py - y0;
            if lx < 0 || ly < 0 {
                continue;
            }
            let col = (lx / scale) as u32;
            let within = col % 6;
            if within >= font::GLYPH_W {
                // The word's inter-letter gap — no ink.
                continue;
            }
            let cell_index = (col / 6) as usize;
            let Some(ch) = BRAND_WORD.chars().nth(cell_index) else {
                continue;
            };
            let Some(glyph) = font::oqs_glyph(ch) else {
                continue;
            };
            let row = (ly / scale) as usize;
            if row >= glyph.len() {
                continue;
            }
            if glyph[row] & (1 << (font::GLYPH_W - 1 - within)) == 0 {
                continue;
            }
            let color = if ch == 'Q' { BRAND_PURPLE } else { WHITE };
            let index = (py * width + px) as usize;
            if index < pixels.len() {
                pixels[index] = premultiplied(color, alpha);
            }
        }
    }
}

/// The oQs laser's beam (night-cybercryo-21, the owner's opening):
/// a dim violet neon line at the canvas's top-center column, its
/// head dropping to the bottom row over [`LASER_DROP_MS`], the
/// landed line dimming out over its afterglow while the word
/// flashes in. Three pixels wide — the column and one neighbor on
/// each side at half the body's alpha (the neon's soft rim); the
/// head a five-pixel blob one row brighter, the one thing the eye
/// follows down. Painted at full opacity (the fade row is a bubble
/// property, night-cybercryo-21) and FIRST in the opening's frame,
/// so the word's own ink wins wherever the two cross (the paint
/// order is the overwrite law here, the brand's own precedent).
/// Pure; clipped to the buffer like every paint.
pub(super) fn paint_laser(pixels: &mut [u32], width: i32, height: i32, elapsed_ms: u64) {
    let (head, body_alpha, head_alpha) = laser_shape(elapsed_ms, height);
    if body_alpha <= 0.01 {
        return;
    }
    let cx = width / 2;
    let put = |pixels: &mut [u32], px: i32, py: i32, alpha: f64| {
        if px < 0 || py < 0 || px >= width || py >= height {
            return;
        }
        let index = (py * width + px) as usize;
        if index < pixels.len() {
            pixels[index] = premultiplied(LASER_PURPLE, alpha);
        }
    };
    // The body: the center column full, each neighbor at half.
    for py in 0..head {
        put(pixels, cx, py, body_alpha);
        put(pixels, cx - 1, py, body_alpha * 0.5);
        put(pixels, cx + 1, py, body_alpha * 0.5);
    }
    // The head: a five-pixel blob around the beam's tip.
    for dx in -2..=2 {
        put(pixels, cx + dx, head.saturating_sub(1), head_alpha);
        put(pixels, cx + dx, head, head_alpha * 0.6);
    }
}

/// The black-hole birth's own paint (night-cybergym-8, the owner's
/// vision): a POINT at the canvas's exact center, growing, then
/// blinking, then collapsing — the implosion-fade with the
/// expanding shock ring ("the burst is not a destruction but a
/// collapse fade"). The dot wears the theme's own accent (the gradient's
/// start color) as its accretion glow with a black core — the
/// black-hole look, whatever theme stands. Pure; clipped to the
/// buffer like every paint.
pub(super) fn paint_birth(
    pixels: &mut [u32],
    width: i32,
    height: i32,
    elapsed_ms: u64,
    style: &SceneStyle,
) {
    let (cx, cy) = (f64::from(width) / 2.0, f64::from(height) / 2.0);
    let accent = style.gradient_start;
    // The dot's full radius: a sixth of the canvas's shorter edge,
    // clamped to a readable band — a presence, never a screen
    // takeover (the world arrives after it).
    let full_r = (width.min(height) as f64 / 6.0).clamp(56.0, 220.0);
    let growth = birth_dot_growth(elapsed_ms);
    let blink = birth_blink_alpha(elapsed_ms);
    let (dot_r, dot_alpha, ring_t) = match birth_phase(elapsed_ms, 0) {
        BirthPhase::Collapse => {
            let t = (elapsed_ms - (BIRTH_SEED_MS + BIRTH_GROW_MS + BIRTH_BLINK_MS)) as f64
                / BIRTH_COLLAPSE_MS as f64;
            let (r, a, ring) = birth_collapse_shape(t);
            (r * full_r, a, ring)
        }
        // The emergence keeps the ring expanding past its own
        // window — the shock outlives the collapse that made it.
        BirthPhase::Emerge => (0.0, 0.0, 1.0),
        _ => (growth * full_r, blink, -1.0),
    };
    // The shock ring's band while one stands (the collapse and the
    // emergence): from the dot's full radius outward, eased, its
    // alpha fading as it widens — the collapse fade's outer half.
    let ring_alpha = if ring_t >= 0.0 {
        let expand = ring_t.max(0.0);
        0.9 * (1.0 - expand).max(0.0)
    } else {
        0.0
    };
    let ring_r = if ring_t >= 0.0 {
        full_r + ease_out_cubic(ring_t.max(0.0)) * full_r * 3.0
    } else {
        0.0
    };
    let ring_w = (full_r * 0.08).max(3.0);
    // The paint box: the widest thing the frame can paint, clipped.
    let reach = (ring_r + ring_w + 1.0).max(dot_r + 2.0);
    let x0 = (cx - reach).floor().max(0.0) as i32;
    let x1 = (cx + reach).ceil().min(f64::from(width)) as i32;
    let y0 = (cy - reach).floor().max(0.0) as i32;
    let y1 = (cy + reach).ceil().min(f64::from(height)) as i32;
    for py in y0..y1 {
        for px in x0..x1 {
            let dx = f64::from(px) + 0.5 - cx;
            let dy = f64::from(py) + 0.5 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            let mut color: Option<Rgb> = None;
            // The shock ring: a thin band, the accent, fading as it
            // expands — the ONLY thing that grows in the collapse.
            if ring_alpha > 0.0
                && dist >= ring_r - ring_w
                && dist <= ring_r
                && dist > dot_r.max(1.0)
            {
                color = Some(accent);
            }
            // The dot: a black core with a bright accretion rim —
            // the black-hole look (the core dark, the rim the
            // theme's own accent).
            if dist <= dot_r {
                let rim = (dot_r * 0.18).max(2.0);
                color = if dist > dot_r - rim {
                    Some(accent)
                } else {
                    Some(BLACK)
                };
            }
            let Some(color) = color else { continue };
            let a = if dist <= dot_r {
                style.opacity * dot_alpha.max(0.0)
            } else {
                style.opacity * ring_alpha
            };
            let index = (py * width + px) as usize;
            if index < pixels.len() && a > 0.0 {
                pixels[index] = premultiplied(color, a);
            }
        }
    }
}

/// Paint the set-master console (night-masterzen-2; the set-master
/// name and face, night-masterzen-1; the face engraved "[Q]" at
/// night-masterzen-3, "oQs" since night-cybercryo-2 — the owner's
/// rebrand, the console wearing the estate's one name): the oQs face in
/// the reserved top-right corner — the single-click door to the
/// complete floating window. The same circle craft as a bubble
/// (gradient fill, ring, centered ink), but a THREE-glyph strip
/// instead of one letter, and no key, no press state, no selection:
/// chrome never takes a bubble's state.
pub(super) fn paint_console(
    pixels: &mut [u32],
    width: i32,
    height: i32,
    console: (i32, i32),
    style: &SceneStyle,
    alpha: f64,
) {
    let size = style.size;
    let (bx, by) = console;
    let center = f64::from(size) / 2.0;
    let radius = center;
    let ring_w = (size / 12).max(2) as f64;
    let (top, bottom) = (style.gradient_start, style.gradient_end);
    let ring = if style.edit_mode {
        top.lerp(WHITE, 0.45)
    } else {
        top.lerp(BLACK, 0.35)
    };

    // The oQs strip (night-cybercryo-2; the "[Q]" strip of
    // night-masterzen-3 before it): three 5-wide glyphs with one
    // glyph-column of gap between them — 17 columns in all, scaled
    // to fit the fill. The glyphs come from the same table a
    // bubble's letter paints with (the lowercase o and s, the
    // uppercase Q), so the face and the bubbles share one ink law.
    let inner = size - (ring_w as i32 * 2) - 4;
    let scale = (inner / 17).max(1);
    let strip_w = 17 * scale;
    let strip_h = font::GLYPH_H as i32 * scale;
    let gx0 = (size - strip_w) / 2;
    let gy0 = (size - strip_h) / 2;

    let x0 = bx.clamp(0, width);
    let x1 = (bx + size).clamp(0, width);
    let y0 = by.clamp(0, height);
    let y1 = (by + size).clamp(0, height);
    for py in y0..y1 {
        for px in x0..x1 {
            let lx = px - bx;
            let ly = py - by;
            let dx = f64::from(lx) + 0.5 - center;
            let dy = f64::from(ly) + 0.5 - center;
            // The console WEARS the active shape (night-compact-1,
            // the owner's ask: "the set-master button must follow what
            // the user does — never stale"): the same SDF a
            // bubble paints with, realtime — a hexagon theme paints
            // a hexagon set button, a cyber theme the cut-corner
            // silhouette, never the stale circle this console
            // hardcoded before.
            let d = shape_sdf(style.shape, dx, dy, radius);
            let color = if d > 0.0 {
                None
            } else if d > -ring_w {
                Some(ring)
            } else {
                let t = (f64::from(ly) + 0.5) / f64::from(size);
                Some(top.lerp(bottom, t))
            };
            let Some(color) = color else { continue };
            let index = (py * width + px) as usize;
            if index < pixels.len() {
                pixels[index] = premultiplied(color, style.opacity * alpha.clamp(0.0, 1.0));
            }
        }
    }
    // The oQs strip, on top of the disc: the smooth twin at every
    // scale it fits (night-cybercryo-22 — the console's face reads
    // as strokes, not blocks; a lone strip's cells carry margins for
    // the odd scales' half-step), the classic table at the scale-1
    // floor. The strip's cell law is unchanged: three glyphs of
    // 6 columns each, the ink over the fill.
    let strip_alpha = style.opacity * alpha.clamp(0.0, 1.0);
    for (cell_index, symbol) in ['o', 'Q', 's'].into_iter().enumerate() {
        let Some(rows) = font::oqs_glyph(symbol).map(font::smooth_rows) else {
            continue;
        };
        let cell_box = (
            bx + gx0 + cell_index as i32 * 6 * scale,
            by + gy0,
            5 * scale,
            7 * scale,
        );
        if scale >= font::SMOOTH_MIN_SCALE {
            paint_box::paint_glyph_smooth(
                pixels,
                width,
                height,
                cell_box,
                rows,
                scale,
                strip_alpha,
                None,
                LETTER_INK,
            );
        } else {
            let glyph = font::oqs_glyph(symbol).expect("the strip symbol carries a glyph");
            let (cx0, cy0, cw, ch) = cell_box;
            for dr in 0..7i32 {
                for dc in 0..5i32 {
                    if glyph[usize::try_from(dr).unwrap_or(0)] & (1 << (4 - dc)) == 0 {
                        continue;
                    }
                    for dy in 0..scale {
                        for dx in 0..scale {
                            let px = cx0 + dc * scale + dx;
                            let py = cy0 + dr * scale + dy;
                            if px < 0 || py < 0 || px >= width || py >= height {
                                continue;
                            }
                            let index = (py * width + px) as usize;
                            if index < pixels.len() {
                                pixels[index] = premultiplied(LETTER_INK, strip_alpha);
                            }
                        }
                    }
                }
            }
            let _ = (cw, ch);
        }
    }
}
