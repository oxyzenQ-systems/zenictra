// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
//! The oQs-control's painter — the panel frame, its rows, the rules, the scroll thumb and the resize handle.

use super::*;

/// Paint the oQs-ZADC window (night-masterzen-3): ONE complete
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
    // SHEET_FOOTER_CELLS cells are the pinned footer (none since
    // night-engrave-1 — every cell is scrolling content).
    let footer_from = cells.len().saturating_sub(SHEET_FOOTER_CELLS);
    // The engraved border (night-cybergym-3's law had it a permanent
    // grey, theme-proof by design; night-cafe-1, the owner's new
    // word, retired that): the AMBIENT rim - the live color's own
    // dark twin at rest, a crest of the live color walking it - 2 px
    // out from the panel, rounded with the panel's own craft. The rim
    // rides under the panel: a slightly larger box, the black panel
    // over its center; the crest that travels it rides below.
    let (bx, by, bw, bh) = panel;
    let mut rim_style = *style;
    let rim_ink = ambient_ink(style.gradient_start);
    rim_style.gradient_start = rim_ink;
    rim_style.gradient_end = rim_ink;
    // night-cafe-7, the owner's word ("the gap lines must separate
    // the buttons and the sections in a DYNAMIC AMBIENT color, never
    // the hardcoded grey - following the theme like the border"):
    // the frame's FURNITURE — every rule bar, the two boundary bars,
    // the scroll thumb and the resize handle — wears the SAME ink the
    // rim rests in: the live color's dark twin (night-cafe-1's law,
    // now the whole family's). The retired permanent grey of
    // night-cybergym-3 is gone from the window whole.
    let furniture = ambient_ink(style.gradient_start);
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
    // machinery's plates: every CELL's rect is the ink's own
    // black-backed stage (the crystal cut and the blink fills blend
    // over the scrim exactly as their pins were cut), the light
    // reading in the gaps and margins between them — light behind
    // smoke. night-caffeine-4, the owner's report ("the titles sit
    // in sharp-cornered black boxes, unsynced with the gradient
    // background"): the LABELS ride the light now — a plain word's
    // rect is NOT an exclusion anymore (a title is ink, not
    // machinery; the light's identity is the 30%-luminance law the
    // ink reads above by design), so the stage's gradient flows
    // under every title, value, and debug row, and the black stage
    // boxes the owner watched are gone by construction.
    // night-cafe-1, the border's life: the crests walk the rim from
    // the front top-left corner, one turn every RIM_PERIOD_MS; the
    // rounded corners are walked too since night-cafe-8 (the owner's
    // "a train entering an underground rail" - the crest no longer
    // drops into a corner: the arc's every pixel carries its place).
    paint_rim_life(
        pixels,
        width,
        height,
        panel,
        rim_ink,
        style.gradient_start,
        style.opacity,
        chrome.rim_ms,
    );
    // night-cybermaster-4's follow-up, the owner's curtain (rather
    // than fixing the rows reflowing under a resize, cover them): a
    // covered panel paints its own black alone. The scrim and the
    // rim (its crest frozen with the window) are already up; the
    // backdrop, the labels, the cells, the furniture and the
    // scrollbar all wait for the cover to lift - so a resize's paced
    // paints pay a box, never a stage rebuild and a full estate.
    if chrome.window_blank {
        return;
    }
    let exclusions: Vec<(i32, i32, i32, i32)> = cells.iter().map(|c| c.rect).collect();
    paint_window_backdrop(
        pixels,
        width,
        height,
        // The stage rides the estate's own (x, y, w, h) shape: the
        // viewport's corner pair narrows to it here (the painter's
        // loops bound on sx+sw, sy+sh - a corner pair passed whole
        // would paint past the viewport's bottom into the gap band,
        // the 8cb4fbf lesson the scroll pin named).
        (
            viewport.0,
            viewport.1,
            viewport.2 - viewport.0,
            viewport.3 - viewport.1,
        ),
        &exclusions,
        WINDOW_BACKDROP,
        // night-cafe-1: the light's ink is the live color's own twin
        // (night-cafe-6: the VARIANT's twin — the horizon's core wears
        // its mid twin, the candidates the 30% ambient one).
        backdrop_ink(WINDOW_BACKDROP, style.gradient_start),
        style.opacity,
        chrome.horizon,
    );
    let pill_scale = ((SHEET_ROW_H - 8) / 7).max(1);
    // The grip (night-cybergym-3, the drag-by-header law): the
    // owner's header strip — the whole row is the handle (press it
    // anywhere to move the window; since night-cybermaster-4 the
    // whole header block is the handle, the title included).
    // night-caffeine-2, the owner's
    // ask ("the header above the set-master floating window:
    // drop it, switch to a black background consistent with its
    // parent"): the grey band RETIRES — the strip paints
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
    // pinned chrome (the footer's only chrome since night-engrave-1).
    // INDEX-based,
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
            // center. The furniture law: the ambient ink, the
            // scene's own opacity, never the label dim, never a
            // a letter. The scrollable rules clip to the viewport
            // (the label loop's own clip law); the banner's rule —
            // the viewport's CEILING bar since night-cafe-6, its rect
            // the bar itself — rides the header unclipped. The ink is
            // the furniture's ambient twin since night-cafe-7.
            let (rx, ry, rw, rh) = label.rect;
            let bar_h = RULE_BAR_H;
            let rule_style = SceneStyle {
                gradient_start: furniture,
                gradient_end: furniture,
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
        // "a transparent background still shows on some buttons"): a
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
        // pressed cell paints two rows lower — "it drops a little,
        // then comes back". The rect itself never moves (the hit-test
        // stays honest); only the ink sinks. The match rides the
        // cell's ACTION (the identity that survives its own click's
        // relayout), never a stale rect. night-cybergym-13: the
        // bubble-animation's own lift rides on top — every pressed
        // cell and every pressed bubble move on ONE clock.
        let mut rect = cell.rect;
        if chrome.window_press.as_ref() == Some(&cell.action) {
            let motion = MotionPaint::resolve(chrome.motion, chrome.motion_ms);
            rect.1 += PRESS_SINK_PX + motion.lift;
        } else if chrome.window_hover.as_ref() == Some(&cell.action) {
            // night-cafe-5, the hover lift (the owner's Option B
            // pick): the cell under the finger rises one pixel —
            // the press sink's quiet sibling, the approach's own
            // token from the cinema vocabulary.
            rect.1 -= cinema::HOVER_LIFT_PX;
        }
        let hovered = chrome.window_hover.as_ref() == Some(&cell.action)
            && chrome.window_press.as_ref() != Some(&cell.action);
        // The crystal cut (night-caffeine-2; the silhouette the
        // style's own since night-cafe-3): every cell wears the
        // LIVE STYLE's silhouette and the machined bevel — the
        // blink and dim laws paint their own flat fills inside the
        // same cut (a verdict is a color, the silhouette is the
        // craft), and the style row's click re-cuts every button
        // realtime (the default the estate's own oQs).
        if let Some(blink_color) = cell.blink {
            // The blink law (night-cybergym-7's shape, one color
            // since night-cybercryo-21 — the owner's "a wrong input
            // blinks yellow"): the refused field paints its own
            // deep dimmed YELLOW, SOLID, dark ink, immune to every
            // theme and custom color (a field's verdict color,
            // never a button style). The phase (the blip) rides the
            // view's blink flag; the tick flips it until a clean
            // verdict clears the refusal.
            let yellow = match blink_color {
                EditBlink::Yellow => BLINK_YELLOW,
            };
            paint_cell::paint_cell_crystal(
                pixels, width, height, rect, &cell.word, pill_scale, alpha, yellow, yellow, BLACK,
                cell_clip, view.style, hovered,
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
            paint_cell::paint_cell_crystal(
                pixels, width, height, rect, "", pill_scale, alpha, color, color, LETTER_INK,
                cell_clip, view.style, hovered,
            );
            // night-cybercryo-21: the LIVE color dot (the owner's
            // "the contents are just dots in the center") wears the
            // same center dot the active swatch carries — the mini
            // box reads as a color with a mark, never a bare square.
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
            paint_cell::paint_cell_crystal(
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
                view.style,
                hovered,
            );
        } else {
            let (top, bottom) = (style.gradient_start, style.gradient_end);
            paint_cell::paint_cell_crystal(
                pixels, width, height, rect, &cell.word, pill_scale, alpha, top, bottom,
                LETTER_INK, cell_clip, view.style, hovered,
            );
            // The SILENT state's mark (night-cafe-5, the owner's
            // Option B pick): the row's live cell wears a 2 px
            // live-color underline INSIDE its plate — the state
            // reads as geometry+light, never as a word. The bar
            // sits above the bevel's seat band, inset past every
            // silhouette's cut (the chamfer, the shoulder, the
            // scoop — twelve clears them all at the 26 px row),
            // clipped to the viewport when the row scrolls.
            if cell.active {
                let (x, y, w, h) = rect;
                let inset = 12;
                let bar_y = y + h - 5;
                let (vy0, vy1) = cell_clip.map_or((i32::MIN, i32::MAX), |c| (c.1, c.3));
                for py in bar_y..bar_y + 2 {
                    for px in x + inset..x + w - inset {
                        if px >= 0 && py >= 0 && px < width && py < height && py >= vy0 && py < vy1
                        {
                            let index = (py * width + px) as usize;
                            pixels[index] = blend_over(
                                pixels[index],
                                premultiplied(style.gradient_start, alpha),
                            );
                        }
                    }
                }
            }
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
    // edge and the close row's top. night-cafe-6: the rect is
    // [`window_rule_bars`]'s floor half — the same law the header's
    // ceiling bar reads from the surface, so the sub-box is framed
    // identically at both ends. The frame furniture law: the
    // ambient ink, solid, painted after the content (it
    // never moves with the scroll) and outside the viewport's clip.
    {
        let [_ceiling, floor] = window_rule_bars(panel);
        let mut floor_style = *style;
        floor_style.gradient_start = furniture;
        floor_style.gradient_end = furniture;
        paint_word_box(
            pixels,
            width,
            height,
            floor,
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
            bar_style.gradient_start = furniture;
            bar_style.gradient_end = furniture;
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
    // height-only-resize ask): a short bar centered in the
    // panel's bottom pad — the affordance the eye reads, the hit
    // zone the whole bottom strip carries. The width never resizes
    // (the fixed-frame law); the bar paints the ambient ink (the
    // furniture's own since night-cafe-7), solid, the furniture law
    // the grip rides.
    {
        let (bx, by, bw, bh) = panel;
        let bar_w = 120;
        let bar_h = 4;
        let bar_x = bx + (bw - bar_w) / 2;
        let bar_y = by + bh - SHEET_PAD + 3;
        let mut bar_style = *style;
        bar_style.gradient_start = furniture;
        bar_style.gradient_end = furniture;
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

use super::window_backdrop::{WINDOW_BACKDROP, ambient_ink, backdrop_ink, paint_window_backdrop};
use super::window_rim::paint_rim_life;
