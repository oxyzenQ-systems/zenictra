// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
//! The set-master's painter — the panel frame, its rows, the rules, the scroll thumb and the resize handle.

use super::*;

/// Paint the oxyzenQ-77ADC window (night-masterzen-3): ONE complete
/// floating panel, centered — the dark scrim box with the menu
/// window's own rounding (radius 14, the sheet's law), the label
/// rows as plain text on it, and the cell rows as the pill craft
/// (the word boxes, the color swatches painting their own fills).
/// The dim law rides the shared surface (the cell that does not
/// apply renders dimmed: the eye sees what the click would do).
pub(super) fn paint_window(
    pixels: &mut [u32],
    width: i32,
    height: i32,
    chrome: &Chrome,
    base: &SceneStyle,
    fade: f64,
) {
    let Some(view) = &chrome.window else { return };
    // The close ramp rides the opacity alone (night-cybergym-12):
    // the whole panel — its rim, its black scrim, every row's ink —
    // eases out together; the geometry, the glyphs' shapes, and
    // the hit-test never move. night-cybercryo-21: the fade ROW
    // never reaches this lane — the caller hands a full-opacity
    // chrome style, so `fade` here is the close ramp alone.
    let faded = SceneStyle {
        opacity: base.opacity * fade,
        ..*base
    };
    let style = &faded;
    let (panel, grip, cells, labels) = window_surface(
        view,
        width,
        height,
        chrome.window_origin,
        chrome.window_scroll,
    );
    // The frame's viewport (night-cybergym-4, the scroll law): the
    // scrolling content clips to this band; the header and the
    // footer never clip (they are the frame, not the content).
    let (viewport_top, viewport_bottom) = window_viewport(panel);
    let viewport = (panel.0, viewport_top, panel.0 + panel.2, viewport_bottom);
    // The footer's boundary in the cells vec: the LAST
    // SHEET_FOOTER_CELLS cells are the pinned footer (close,
    // turn-off) — everything before them is scrolling content.
    let footer_from = cells.len().saturating_sub(SHEET_FOOTER_CELLS);
    // The engraved border (night-cybergym-3, the owner's law): a
    // grey rim, 2 px, rounded with the panel's own craft — painted
    // from a CONSTANT, so no theme and no custom color can touch it
    // (by design, disengaja). The rim rides under the panel: a
    // slightly larger grey box, the black panel over its center.
    let (bx, by, bw, bh) = panel;
    let mut rim_style = *style;
    rim_style.gradient_start = WINDOW_BORDER_GREY;
    rim_style.gradient_end = WINDOW_BORDER_GREY;
    paint_word_box(
        pixels,
        width,
        height,
        (bx - 2, by - 2, bw + 4, bh + 4),
        "",
        3,
        style.opacity,
        &rim_style,
        16.0,
    );
    // The panel box: the PURE BLACK scrim (night-masterzen-4, the
    // owner's law: "background floating window keep netral
    // blur/solid gradient pure black, to avoid conflict colors" —
    // the old scrim lerped the active color toward black, so a
    // warm theme warmed the window behind its rows; the window is
    // the control center, NETRAL whatever the theme, and a
    // compositor blur is not a thing a shm renderer can buy
    // honestly — the solid is), with the floating menu's
    // own rounding (the owner's engrave: "rounding floating window
    // is correct, like on function button menu").
    let mut panel_style = *style;
    panel_style.gradient_start = BLACK;
    panel_style.gradient_end = BLACK;
    paint_word_box(
        pixels,
        width,
        height,
        panel,
        "",
        3,
        style.opacity,
        &panel_style,
        14.0,
    );
    // The backdrop (night-caffeine-3, the owner's ask): the brand
    // purple's light over the black vault — the ACTIVE variant is
    // the owner's pick (`WINDOW_BACKDROP` below; both candidates are
    // implemented and pinned). The light paints the VIEWPORT's stage
    // (the scroll law's own bounds — the header, the footer, and the
    // gap bands stay the panel's pure black) and YIELDS to the
    // machinery: every cell's and every label's rect is the ink's
    // own black-backed stage (the crystal cut and the blink fills
    // blend over the scrim exactly as their pins were cut), the
    // light reading in the gaps and margins between them — light
    // behind smoke.
    let exclusions: Vec<(i32, i32, i32, i32)> = cells
        .iter()
        .map(|c| c.rect)
        .chain(labels.iter().map(|l| l.rect))
        .collect();
    paint_window_backdrop(
        pixels,
        width,
        height,
        // The stage rides the estate's own (x, y, w, h) shape: the
        // viewport's corner pair narrows to it here (the painter's
        // loops bound on sx+sw, sy+sh - a corner pair passed whole
        // would paint past the viewport's bottom into the gap band,
        // the 8cb4fbf lesson the scroll pin named).
        (viewport.0, viewport.1, viewport.2 - viewport.0, viewport.3 - viewport.1),
        &exclusions,
        WINDOW_BACKDROP,
        style.opacity,
    );
    let pill_scale = ((SHEET_ROW_H - 8) / 7).max(1);
    // The grip (night-cybergym-3, the drag-by-header law): the
    // owner's header strip — the whole row is the handle (press it
    // anywhere to move the window). night-caffeine-2, the owner's
    // ask ("header yang diatas set-master floating window itu
    // hapus aja, ganti ke background black biar konsisten sama
    // parentnya"): the grey band RETIRES — the strip paints
    // nothing, the panel's own pure black scrim IS the header's
    // face, consistent with its parent. The handle lives in the
    // hit-test, never in the paint.
    let _ = grip;
    // The labels: plain text, the letter's own ink, riding the
    // panel's scrim (a touch dimmer than the cells — the labels
    // name, the cells act). The banner pair (the title and its
    // rule) rides the header (never clipped); the content labels
    // ride the viewport's clip.
    // night-cybergym-8, the oQs size hierarchy: every label paints
    // at the scale its row carries — the brand line and the section
    // titles lead a tier above the body, one paint law for both
    // (the old index-0 special case died with the carried scale:
    // the face is ONE face now, only the size differs).
    let header_labels = SHEET_HEADER_ROWS as usize - 1; // the grip is not a label
    // The footer's own labels (night-cybergym-7, narrowed by
    // night-cybergym-10): the LAST SHEET_FOOTER_LABELS labels — the
    // version row alone, the dash label retired with its row — are
    // pinned chrome like the footer cells. INDEX-based,
    // never geometry: a deep content label sits below the footer
    // band at scroll zero too, and a geometry test would unclip
    // the whole deep estate under the rim (the leak the scrolled-
    // content pin caught in the first draft).
    let footer_labels_from = labels.len().saturating_sub(SHEET_FOOTER_LABELS);
    for (index, label) in labels.iter().enumerate() {
        let clip = if index < header_labels || index >= footer_labels_from {
            None
        } else {
            Some(viewport)
        };
        if label.rule {
            // The rule line (night-cybergym-9, the owner's ask:
            // "the content has a gap/border sub-box ... use a smooth
            // line like the bottom-border indicator's style"):
            // the height-resize handle's own craft laid
            // horizontal — a smooth 4 px bar, radius 2, spanning
            // the content's width, riding its row's vertical
            // center. The furniture law: the border's own grey,
            // the scene's own opacity, never the label dim, never
            // a letter. The scrollable rules clip to the viewport
            // (the label loop's own clip law); the banner's rule
            // rides the header unclipped.
            let (rx, ry, rw, rh) = label.rect;
            let bar_h = 4;
            let rule_style = SceneStyle {
                gradient_start: WINDOW_BORDER_GREY,
                gradient_end: WINDOW_BORDER_GREY,
                ..*style
            };
            paint_word_box_clipped(
                pixels,
                width,
                height,
                (rx, ry + (rh - bar_h) / 2, rw, bar_h),
                "",
                1,
                style.opacity,
                &rule_style,
                2.0,
                LETTER_INK,
                clip,
            );
            continue;
        }
        if label.blink {
            // The debug indicator (night-cybercryo-21): the refusal's
            // yellow while the form's blip stands, the letter ink on
            // the dark half and while nothing is refused.
            let refused = view
                .kbd_form
                .as_ref()
                .is_some_and(|form| form.refusal.is_some() && form.blink_on);
            paint_word_ink(
                pixels,
                width,
                height,
                label.rect,
                &label.word,
                label.scale,
                style.opacity * 0.85,
                clip,
                if refused { BLINK_YELLOW } else { LETTER_INK },
            );
            continue;
        }
        paint_word(
            pixels,
            width,
            height,
            label.rect,
            &label.word,
            label.scale,
            style.opacity * 0.85,
            clip,
        );
    }
    for (index, cell) in cells.iter().enumerate() {
        // night-cybergym-4, the SOLID law (the owner's report:
        // "transparent background masih ada di beberapa button"): a
        // cell's BOX never rides below the chrome's own opacity — the
        // dim law dims the INK, and no lane leaves a translucent hole
        // the eye reads as a missing button. Since night-cybercryo-21
        // only the close ramp softens the window, all of it together;
        // the fade row is a bubble property and never reaches here.
        let alpha = style.opacity;
        // The scroll law: content cells clip to the viewport; the
        // pinned footer never clips.
        let cell_clip = (index < footer_from).then_some(viewport);
        // The press sink (night-cybergym-3, the premium touch): the
        // pressed cell paints two rows lower — "turun sedikit, lalu
        // balik lagi". The rect itself never moves (the hit-test
        // stays honest); only the ink sinks. The match rides the
        // cell's ACTION (the identity that survives its own click's
        // relayout), never a stale rect. night-cybergym-13: the
        // bubble-animation's own lift rides on top — every pressed
        // cell and every pressed bubble move on ONE clock.
        let mut rect = cell.rect;
        if chrome.window_press.as_ref() == Some(&cell.action) {
            let motion = MotionPaint::resolve(chrome.motion, chrome.motion_ms);
            rect.1 += PRESS_SINK_PX + motion.lift;
        }
        // The crystal cut (night-caffeine-2): every cell wears the
        // chamfered octagon and the machined bevel — the blink and
        // dim laws paint their own flat fills inside the same cut (a
        // verdict is a color, the silhouette is the craft).
        if let Some(blink_color) = cell.blink {
            // The blink law (night-cybergym-7's shape, one color
            // since night-cybercryo-21 — the owner's "salah input
            // blink yellow"): the refused field paints its own
            // deep dimmed YELLOW, SOLID, dark ink, immune to every
            // theme and custom color (a field's verdict color,
            // never a button style). The phase (the blip) rides the
            // view's blink flag; the tick flips it until a clean
            // verdict clears the refusal.
            let yellow = match blink_color {
                EditBlink::Yellow => BLINK_YELLOW,
            };
            paint_box::paint_cell_crystal(
                pixels, width, height, rect, &cell.word, pill_scale, alpha, yellow, yellow, BLACK,
                cell_clip,
            );
        } else if let Some(color) = cell.fill {
            // A swatch: the fill IS the saved color (a flat pair,
            // the plate pinned at the slot's own value).
            // night-cybergym-3, the 'ti' leak fix: the active slot
            // used to carry "[active]" as its WORD, and the word
            // overflows a 30 px swatch — the middle glyphs ("ti")
            // painted over the NEXT swatch, riding along with every
            // switch (the owner watched a two-glyph ghost in the
            // grey slot). The mark is now an INK DOT inside the
            // swatch's own box: nothing leaves its rect, whatever
            // the lane carries.
            paint_box::paint_cell_crystal(
                pixels, width, height, rect, "", pill_scale, alpha, color, color, LETTER_INK,
                cell_clip,
            );
            // night-cybercryo-21: the LIVE color dot (the owner's
            // "isinya cuma dots di center") wears the same center
            // dot the active swatch carries — the mini box reads as
            // a color with a mark, never a bare square.
            let active = !cell.word.is_empty() || cell.action == SheetAction::CycleColor;
            if active {
                // The active mark: a white dot at the swatch's
                // center (6 px, inside the box — the eye reads the
                // mark, the rect keeps its own pixels), clipped to
                // the viewport when the row scrolls (the scroll
                // law's own discipline).
                let (x, y, w, h) = rect;
                let (vy0, vy1) = cell_clip.map_or((i32::MIN, i32::MAX), |c| (c.1, c.3));
                let dot = 6;
                let dx = x + (w - dot) / 2;
                let dy = y + (h - dot) / 2;
                for py in dy..dy + dot {
                    for px in dx..dx + dot {
                        if px >= 0 && py >= 0 && px < width && py < height && py >= vy0 && py < vy1
                        {
                            let index = (py * width + px) as usize;
                            pixels[index] =
                                blend_over(pixels[index], premultiplied(LETTER_INK, alpha));
                        }
                    }
                }
            }
        } else if cell.dimmed {
            // night-cybergym-3, the owner's dim law: a cell that
            // does not apply (no session to de-session, no custom
            // to drop, the live canvas already the active preset)
            // paints DIMMED BLACK — a solid dark plate with dim ink.
            // The eye sees a dead button as a button, not as a hole.
            paint_box::paint_cell_crystal(
                pixels,
                width,
                height,
                rect,
                &cell.word,
                pill_scale,
                alpha,
                BLACK,
                BLACK,
                dim_ink(),
                cell_clip,
            );
        } else {
            let (top, bottom) = (style.gradient_start, style.gradient_end);
            paint_box::paint_cell_crystal(
                pixels, width, height, rect, &cell.word, pill_scale, alpha, top, bottom,
                LETTER_INK, cell_clip,
            );
        }
    }
    // The viewport's floor line (night-cybergym-9, the owner's ask:
    // "and below it, above the close button, because the last gap
    // boundary is there"): the content sub-box's LAST boundary — a
    // smooth 4 px bar spanning the content's width. Since
    // night-caffeine-2 the bar rides [`SHEET_RULE_MARGIN`] into the
    // footer gap's band (night-cybergym-10's own law, widened to
    // 14): a row scrolled to the very floor is cut 3 px above the
    // bar — the bar and the row beneath it never read as one
    // collision — and clean air stands between the bar's bottom
    // edge and the close row's top. The frame furniture law: the
    // border's own grey, solid, painted after the content (it
    // never moves with the scroll) and outside the viewport's clip.
    {
        let (bx, _by, bw, _bh) = panel;
        let bar_h = 4;
        let mut floor_style = *style;
        floor_style.gradient_start = WINDOW_BORDER_GREY;
        floor_style.gradient_end = WINDOW_BORDER_GREY;
        paint_word_box(
            pixels,
            width,
            height,
            (
                bx + SHEET_PAD,
                viewport_bottom + SHEET_RULE_MARGIN,
                bw - 2 * SHEET_PAD,
                bar_h,
            ),
            "",
            1,
            style.opacity,
            &floor_style,
            2.0,
        );
    }
    // The scroll indicator (night-cybergym-7, the owner's ask:
    // "put a line at the right border for the indicator so this can
    // be scrolled, shaped like the line at the bottom center that can
    // be scrolled down"): the thumb riding the right border's inside
    // edge. night-cybergym-9, the owner's revision: "no dots for the
    // scroll dots indicator on the right border — use the same style
    // as the bottom border's height-resize line" — the dashed
    // segments (6 px blobs parted by 4 px gaps, the eye read them
    // as dots) retire for ONE SMOOTH bar: the height-resize
    // handle's own craft stood upright, the same rounded solid the
    // bottom edge speaks. The THUMB: its length is the viewport's
    // own share of the content, its place the scroll's own
    // fraction of the travel — the eye reads how deep the estate
    // runs and where the row stands. Nothing paints while the
    // content fits (a full bar on an unscrollable window is a lie).
    {
        let max = window_scroll_max(view, width, height);
        if max > 0 {
            let track_h = viewport_bottom - viewport_top;
            let content_h = track_h + max;
            // The viewport's share, floored at a finger-visible
            // thumb (a 50-row estate never shrinks it to a hair).
            let thumb_h = ((track_h * track_h) / content_h).max(24).min(track_h);
            let travel = (track_h - thumb_h).max(0);
            let thumb_y = viewport_top + (travel * chrome.window_scroll.max(0)) / max;
            let (bx, _by, bw, _bh) = panel;
            let sx = bx + bw - SHEET_PAD + 2;
            let mut bar_style = *style;
            bar_style.gradient_start = WINDOW_BORDER_GREY;
            bar_style.gradient_end = WINDOW_BORDER_GREY;
            // The smooth thumb: one bar, 4 px wide, the thumb's
            // whole length, radius 2 — the resize handle's own
            // rounded craft, upright.
            paint_word_box(
                pixels,
                width,
                height,
                (sx, thumb_y, 4, thumb_h),
                "",
                1,
                style.opacity,
                &bar_style,
                2.0,
            );
        }
    }
    // The height-resize handle (night-cybergym-5, the owner's
    // height-only-resize ask): a short grey bar centered in the
    // panel's bottom pad — the affordance the eye reads, the hit
    // zone the whole bottom strip carries. The width never resizes
    // (the fixed-frame law); the bar paints the border's own grey,
    // solid, the furniture law the grip rides.
    {
        let (bx, by, bw, bh) = panel;
        let bar_w = 120;
        let bar_h = 4;
        let bar_x = bx + (bw - bar_w) / 2;
        let bar_y = by + bh - SHEET_PAD + 3;
        let mut bar_style = *style;
        bar_style.gradient_start = WINDOW_BORDER_GREY;
        bar_style.gradient_end = WINDOW_BORDER_GREY;
        paint_word_box(
            pixels,
            width,
            height,
            (bar_x, bar_y, bar_w, bar_h),
            "",
            2,
            style.opacity,
            &bar_style,
            2.0,
        );
    }
}

// ── night-caffeine-3, the owner's backdrop ask ──────────────────────
//
// "background set-master floating window: gradient purple branding +
// pure black — bukan gradient biasa kayak teknik css" — two
// candidates, both implemented and pinned, ONE word carries the
// owner's pick:
//
// - `WindowBackdrop::AuroraVault` — the stage pools the brand
//   purple's deep twin from the base upward: a shaped, eased,
//   ORDERED-DITHERED sweep that never steps into bands (t^1.8: the
//   light pools at the base, slow to start); the header band, the
//   footer and the gap bands stay the pure black the owner's
//   earlier laws carved.
// - `WindowBackdrop::NebulaVignette` — the purple breathes from the
//   stage's CENTER: a radial glow behind the machinery, eased by the
//   estate's own ease-out family; the stage's corners are a black
//   vault. Both candidates stay inside the viewport band, so the
//   header, the footer and the gap bands keep their pure black.
//
// Both laws: the light's identity is the brand purple at 30%
// luminance (the machinery's ink reads above it — light behind
// smoke, never a paint job over the machinery), the weight rides
// one 4x4 ordered dither, and the paint stays inside the VIEWPORT's
// own band (the scroll law's stage) at the panel's alpha, yielding
// to every cell's and every label's rect — their pins were cut over
// the black scrim, and the scrim under the ink does not move.
// Neither is a CSS-rotate linear gradient: the luminance curves are
// shaped, the banding is killed, and the stage is the window's own.

/// The backdrop's light identity: the brand purple's deep twin —
/// the same hue at 30% luminance (#A855F7 -> #32194A; the rows'
/// ink reads above the light).
const BACKDROP_INK: Rgb = Rgb {
    r: 0x32,
    g: 0x19,
    b: 0x4A,
};

/// The two candidate backdrops (the owner picks; [`WINDOW_BACKDROP`]
/// carries the choice — a flip is one word, the unpicked variant
/// stays implemented and pinned).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WindowBackdrop {
    /// The vertical aurora sweep: the purple pools from the body's
    /// base, the header tier stays black.
    AuroraVault,
    /// The radial nebula: the purple breathes from the body's
    /// center, the rim a black vault.
    NebulaVignette,
}

/// The ACTIVE candidate — the owner's call (night-caffeine-3: both
/// render from the same law, the pick is this word).
pub(crate) const WINDOW_BACKDROP: WindowBackdrop = WindowBackdrop::AuroraVault;

/// AuroraVault's weight at one body row: the eased deepening — the
/// light pools toward the base (t^1.8: slow start, deep finish),
/// 0 at the body's top. Pure.
fn aurora_weight(t: f64) -> f64 {
    t.clamp(0.0, 1.0).powf(1.8)
}

/// NebulaVignette's weight at one pixel: the radial glow's eased
/// fall from the body's center (the estate's own ease-out cubic
/// family), 0 at the radius. Pure.
fn nebula_weight(dx: f64, dy: f64, radius: f64) -> f64 {
    if radius <= 0.0 {
        return 0.0;
    }
    let d = ((dx * dx + dy * dy).sqrt() / radius).clamp(0.0, 1.0);
    ease_out_cubic(1.0 - d)
}

/// The 4x4 ordered dither, +-1/64 of the weight — the banding never
/// steps: the gradient reads as one continuous light field, the
/// same craft the font's field law carries to the light. Pure.
fn bayer_dither(x: i32, y: i32) -> f64 {
    const BAYER: [i32; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
    let cell = (y.rem_euclid(4) * 4 + x.rem_euclid(4)) as usize;
    (f64::from(BAYER[cell]) - 7.5) / 16.0 / 64.0
}

/// Paint the window's backdrop — the light over the black vault,
/// inside the stage's own bounds (the viewport: the scroll law's
/// band — the header, the footer and the gap bands stay the panel's
/// pure black), YIELDING to the machinery: every exclusion rect (a
/// cell's or a label's own rect) keeps the ink's black-backed stage,
/// the crystal cut and the blink fills blending over the scrim
/// exactly as their pins were cut. The light reads in the gaps and
/// margins between the machinery — light behind smoke. The aurora
/// pools over the stage's height; the nebula centers on the stage.
pub(crate) fn paint_window_backdrop(
    pixels: &mut [u32],
    width: i32,
    _height: i32,
    stage: (i32, i32, i32, i32),
    exclusions: &[(i32, i32, i32, i32)],
    variant: WindowBackdrop,
    alpha: f64,
) {
    let (sx, sy, sw, sh) = stage;
    let sx2 = sx + sw;
    let sy2 = sy + sh;
    let cx = f64::from(sw) / 2.0;
    let cy = f64::from(sh) / 2.0;
    // The vault's own reach: 55% of the stage's long side — the
    // glow covers the full height yet the stage's corners stay
    // byte-black (the corners sit past the radius, the ease dies
    // before them): a breath inside a black vault, not a wash.
    let glow_radius = f64::from(sw.max(sh)) * 0.55;
    let in_exclusion = |px: i32, py: i32| -> bool {
        exclusions
            .iter()
            .any(|(ex, ey, ew, eh)| px >= *ex && px < ex + ew && py >= *ey && py < ey + eh)
    };
    for py in sy..sy2 {
        for px in sx..sx2 {
            if in_exclusion(px, py) {
                continue;
            }
            let weight = match variant {
                WindowBackdrop::AuroraVault => {
                    let t = f64::from(py - sy) / f64::from(sh.max(1));
                    (aurora_weight(t) + bayer_dither(px, py)).clamp(0.0, 1.0)
                }
                WindowBackdrop::NebulaVignette => {
                    let dx = f64::from(px - sx) + 0.5 - cx;
                    let dy = f64::from(py - sy) + 0.5 - cy;
                    (nebula_weight(dx, dy, glow_radius) + bayer_dither(px, py)).clamp(0.0, 1.0)
                }
            };
            let color = Rgb {
                r: (f64::from(BACKDROP_INK.r) * weight) as u8,
                g: (f64::from(BACKDROP_INK.g) * weight) as u8,
                b: (f64::from(BACKDROP_INK.b) * weight) as u8,
            };
            let index = (py * width + px) as usize;
            if index < pixels.len() {
                pixels[index] = premultiplied(color, alpha);
            }
        }
    }
}

#[cfg(test)]
// The three ups: paint_window rides the scene/ DIRECTORY (one level
// deeper than scene.rs itself, whose own mounts ride two) - a two-up
// mount here resolves into src/test and the file is never found (the
// ffd0368 lesson: the whole compile estate went red on one dot).
#[path = "../../../test/overlay/backdrop_tests.rs"]
mod backdrop_tests;
