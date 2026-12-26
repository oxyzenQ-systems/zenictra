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
    // The fade rides the opacity alone (night-cybergym-12): the
    // whole panel — its rim, its black scrim, every row's ink —
    // eases out together; the geometry, the glyphs' shapes, and
    // the hit-test never move.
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
    let pill_scale = ((SHEET_ROW_H - 8) / 7).max(1);
    // The grip (night-cybergym-3, the drag-by-header law): the
    // owner's header strip. night-cybergym-4's SOLID law holds (a
    // handle reads as furniture, and furniture is solid, never a
    // translucent wash); night-cybergym-5's revision retired the
    // dashes word (the owner's ask: "drop the top header's '------',
    // change it to a simple two 'Q'"), and night-cybergym-9 retires
    // the two Q glyphs in turn (the owner's ask: "remove the header's
    // two Q, leave it plain but still movable") — the strip stands
    // PLAIN, the deep grey band
    // its own face. The whole row stays the drag handle: press it
    // anywhere to move the window.
    {
        let (gx, gy, gw, gh) = grip;
        // The header band's deep grey (night-cybergym-7, the
        // owner's ask): the strip dims under the rim's own grey —
        // the SOLID law holds (a handle reads as furniture, and
        // furniture is solid, never a translucent wash).
        let mut grip_style = *style;
        grip_style.gradient_start = WINDOW_HEADER_GREY;
        grip_style.gradient_end = WINDOW_HEADER_GREY;
        paint_word_box(
            pixels,
            width,
            height,
            (gx, gy, gw, gh),
            "",
            2,
            style.opacity,
            &grip_style,
            6.0,
        );
    }
    // The labels: plain text, the letter's own ink, riding the
    // panel's scrim (a touch dimmer than the cells — the labels
    // name, the cells act). The BANNER trio rides the header (never
    // clipped); the content labels ride the viewport's clip.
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
        // cell's BOX never rides below the scene's own opacity — the
        // dim law dims the INK, and no lane leaves a translucent hole
        // the eye reads as a missing button. Only the fade row's own
        // knob (the scene opacity) may soften the window, all of it
        // together.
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
        if let Some(blink_color) = cell.blink {
            // The blink law (night-cybergym-7, the owner's
            // two-color ask): the refused field paints its own
            // deep dimmed color, SOLID, dark ink — RED the invalid
            // input, YELLOW the taken key — immune to every
            // theme and custom color (a field's verdict color,
            // never a button style; the exit verbs' tone lane
            // retired at night-cybergym-11). The phase (the blip)
            // rides the view's blink flag; the tick flips it until
            // a correct confirm clears the refusal.
            let mut blink_style = *style;
            blink_style.gradient_start = match blink_color {
                EditBlink::Red => BLINK_RED,
                EditBlink::Yellow => BLINK_YELLOW,
            };
            blink_style.gradient_end = blink_style.gradient_start;
            paint_word_box_clipped(
                pixels,
                width,
                height,
                rect,
                &cell.word,
                pill_scale,
                alpha,
                &blink_style,
                10.0,
                BLACK,
                cell_clip,
            );
        } else if let Some(color) = cell.fill {
            // A swatch: the fill IS the saved color (a flat pair,
            // the pill's gradient pinned at the slot's own value).
            // night-cybergym-3, the 'ti' leak fix: the active slot
            // used to carry "[active]" as its WORD, and the word
            // overflows a 30 px swatch — the middle glyphs ("ti")
            // painted over the NEXT swatch, riding along with every
            // switch (the owner watched a two-glyph ghost in the
            // grey slot). The mark is now an INK DOT inside the
            // swatch's own box: nothing leaves its rect, whatever
            // the lane carries.
            let mut swatch_style = *style;
            swatch_style.gradient_start = color;
            swatch_style.gradient_end = color;
            let active = !cell.word.is_empty();
            paint_word_box_clipped(
                pixels,
                width,
                height,
                rect,
                "",
                pill_scale,
                alpha,
                &swatch_style,
                8.0,
                LETTER_INK,
                cell_clip,
            );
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
                            pixels[index] = premultiplied(LETTER_INK, alpha);
                        }
                    }
                }
            }
        } else if cell.dimmed {
            // night-cybergym-3, the owner's dim law: a cell that
            // does not apply (no session to de-session, no custom
            // to drop, the live canvas already the active preset)
            // paints DIMMED BLACK — a solid dark box with dim ink,
            // not the old alpha-transparent gradient over the scrim
            // (hard to see). The eye sees a dead button as a
            // button, not as a hole. night-cybergym-4, the solid
            // law's completion: the box rides FULL alpha and the
            // DIM rides the ink alone (the letter walked halfway to
            // black) — a translucent box over the panel's rim read
            // as a missing button, exactly the wash the owner
            // hunted out of the window.
            let mut dim_style = *style;
            dim_style.gradient_start = BLACK;
            dim_style.gradient_end = BLACK;
            paint_word_box_clipped(
                pixels,
                width,
                height,
                rect,
                &cell.word,
                pill_scale,
                alpha,
                &dim_style,
                10.0,
                dim_ink(),
                cell_clip,
            );
        } else {
            paint_word_box_clipped(
                pixels, width, height, rect, &cell.word, pill_scale, alpha, style, 10.0,
                LETTER_INK, cell_clip,
            );
        }
    }
    // The viewport's floor line (night-cybergym-9, the owner's ask:
    // "and below it, above the close button, because the last gap
    // boundary is there"): the content sub-box's LAST boundary
    // — a smooth 4 px bar spanning the content's width, pinned at
    // the band's top (night-cybergym-10: the band is the footer
    // gap's own 10 px — [`SHEET_FOOTER_GAP`], no longer the content
    // seams' 5 px, so clean air stands between the bar's bottom
    // edge and the close row's top instead of ONE pixel). The frame
    // furniture law: the border's own grey, solid, painted after
    // the content (it never moves with the scroll) and outside the
    // viewport's clip (the content ends AT the floor, the bar rides
    // the band below it — nothing overlaps, whatever the scroll).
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
            (bx + SHEET_PAD, viewport_bottom, bw - 2 * SHEET_PAD, bar_h),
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

/// Paint the typed-entry strip (the deferred lanes gone live): the
/// field (the buffer or the verdict word, the refusal in the
/// owner's own words), the cell grid (one glyph a cell), and the
/// three action pills (ok / del / exit) — the same rounded-box
/// craft, one geometry law.
pub(super) fn paint_strip(
    pixels: &mut [u32],
    width: i32,
    height: i32,
    console: (i32, i32),
    entry: &EntryState,
    style: &SceneStyle,
) {
    let surface = strip_surface(console, style.size, width, height, entry.kind);
    // The field: the verdict word is long ("wrong format colors",
    // 19 chars), so it rides scale 2 where the pill words ride 3 —
    // the field is the strip's own wide box, not a 96-px pill.
    paint_word_box(
        pixels,
        width,
        height,
        surface.field,
        entry.field_word(),
        2,
        style.opacity,
        style,
        10.0,
    );
    for (box_rect, ch) in surface.cells.iter() {
        let word: String = ch.to_string();
        paint_word_box(
            pixels,
            width,
            height,
            *box_rect,
            &word,
            3,
            style.opacity,
            style,
            8.0,
        );
    }
    let pill_scale = ((MENU_PILL_H - 8) / 7).max(1);
    for (word, box_rect) in ["ok", "del", "exit"].iter().zip(surface.actions.iter()) {
        paint_word_box(
            pixels,
            width,
            height,
            *box_rect,
            word,
            pill_scale,
            style.opacity,
            style,
            10.0,
        );
    }
}
