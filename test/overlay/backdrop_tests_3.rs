// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The backdrop lane's pins, part three (night-cafe-6): the label
//! law under the ONE-line horizon — the labels ride the light,
//! wherever it reaches, never as exclusions. The pin outgrew part
//! one at the file cap (the 600-LOC law) when night-cafe-6 narrowed
//! it to the law itself; a pure move, the pin whole.

// Part one's own law: the parent's glob, the only import shape both
// bins' mounts resolve identically (crate-absolute paths die in the
// spike; the parent's private use'd names die explicit).

use super::*;

/// night-caffeine-4, the owner's report ("the titles sit in
/// sharp-cornered black boxes, unsynced with the gradient"): the
/// light flows UNDER the labels and yields to the cells.
/// night-cafe-6 narrowed the pin to the law itself: a label's rect is
/// NEVER an exclusion — every content label's ink-free bottom row
/// reads the SAME pixel the backdrop paints ALONE at that spot (the
/// light wherever the horizon reaches it, the frame's black wherever
/// it does not — never a black stage box the label cut itself), a
/// label scrolled onto the line reads the horizon's own ridge under
/// its band, while the content cell nearest the stage's center keeps
/// its black-backed stage at the chamfer's cut corner (the crystal
/// plates' pins were cut over the black scrim, and they hold).
/// Native-only: one full window render walks the whole 2.3M-pixel
/// estate — the miri admission law's named-ignore shape (the
/// press-sink pin's own precedent; the interpreted walk pays the
/// whole estate for one pixel's truth).
#[test]
#[cfg_attr(
    miri,
    ignore = "the owner's own 1920x1200 canvas, one full window render: the interpreted walk pays the whole 2.3M-pixel estate for one pixel's truth - the press-sink pin's own precedent, the native lanes own it"
)]
fn the_light_flows_under_the_labels_and_yields_to_the_cells() {
    let (w, h) = (1920, 1200);
    let s = testkit::style();
    let view = testkit::window_view();
    let (panel, _grip, cells, _labels) = window_surface_centered(&view, w, h);
    let (viewport_top, viewport_bottom) = window_viewport(panel);
    let (px, py) = (panel.0, panel.1);
    // The backdrop ALONE at one scroll: the same stage, the same
    // exclusions (the cells' rects at THAT scroll — the cells ride the
    // scroll like the labels do; the stage itself never moves), the
    // same ink and the chrome's own full opacity the window painter
    // hands it, over the frame's own black — the truth the labels
    // must read under their ink.
    let solo_at = |cells: &[SheetCell]| {
        let mut solo = vec![0xFF_00_00_00u32; (w * h) as usize];
        let exclusions: Vec<(i32, i32, i32, i32)> = cells.iter().map(|c| c.rect).collect();
        paint_window_backdrop(
            &mut solo,
            w,
            h,
            (px, viewport_top, panel.2, viewport_bottom - viewport_top),
            &exclusions,
            WINDOW_BACKDROP,
            backdrop_ink(WINDOW_BACKDROP, s.gradient_start),
            // render_scene paints the window at FULL opacity (the fade
            // row is a bubble property, never the window's).
            1.0,
        );
        solo
    };
    // The window at one scroll, its labels at that scroll, and the
    // backdrop alone under the same exclusions.
    let render = |scroll: i32| {
        let mut pixels = vec![0xFF_00_00_00u32; (w * h) as usize];
        let mut chrome = testkit::chrome_window(view.clone(), chrome::console_home(w, s.size));
        chrome.window_origin = (px, py);
        chrome.window_scroll = scroll;
        render_scene(&mut pixels, w, h, &[], &[], None, None, &chrome, &s);
        let (_, _, cells, labels) = window_surface(&view, w, h, (px, py), scroll);
        (pixels, labels, solo_at(&cells))
    };
    let header_labels = SHEET_HEADER_ROWS as usize - 1;
    let in_band =
        |rect: (i32, i32, i32, i32)| rect.1 >= viewport_top && rect.1 + rect.3 <= viewport_bottom;
    // Every content label standing whole inside the viewport band —
    // at scroll zero and at a scroll that carries a label onto the
    // line — reads the backdrop's own pixel on its rect's bottom row
    // (ink-free at every label scale — the body's 14 px band ends
    // 6 px up, the title's 21 px band 3 px up) at its horizontal
    // middle: no exclusion, no black stage box.
    let sh = viewport_bottom - viewport_top;
    let (_pixels, labels, _solo) = render(0);
    // The line's row at one canvas column (the bow sagging with the
    // column's normalized distance from the stage's center) — the
    // same pure law the paint rides.
    let line_row = |x: i32| -> i32 {
        let x_norm = ((f64::from(x - px) + 0.5 - f64::from(panel.2) / 2.0)
            / (f64::from(panel.2) / 2.0))
            .clamp(-1.0, 1.0);
        viewport_top + (horizon_line_y(sh, x_norm) - 0.5).round() as i32
    };
    // A body label riding the band BELOW the line at scroll zero, and
    // the scroll that carries its rect's bottom row onto the line at
    // its own middle column (the scroll lifts the rows, the backdrop
    // never moves) — within the scroll's own ceiling.
    let onto_line = labels
        .iter()
        .enumerate()
        .filter(|(index, l)| {
            *index >= header_labels
                && *index < labels.len().saturating_sub(SHEET_FOOTER_LABELS)
                && !l.rule
                && !l.word.is_empty()
                && in_band(l.rect)
        })
        .map(|(_, l)| l)
        .find(|l| l.rect.1 + l.rect.3 - 2 > line_row(l.rect.0 + l.rect.2 / 2))
        .map(|l| {
            (
                (l.rect.1 + l.rect.3 - 2) - line_row(l.rect.0 + l.rect.2 / 2),
                l.word.clone(),
            )
        })
        .expect("a body label rides the band below the line");
    let scroll_max = window_scroll_max(&view, w, h);
    assert!(
        onto_line.0 > 0 && onto_line.0 <= scroll_max,
        "the onto-line scroll stands inside the ceiling: {} of {scroll_max}",
        onto_line.0
    );
    let mut checked = 0;
    for scroll in [0, onto_line.0] {
        let (pixels, labels, solo) = render(scroll);
        for label in labels
            .iter()
            .enumerate()
            .filter(|(index, l)| {
                *index >= header_labels
                    && *index < labels.len().saturating_sub(SHEET_FOOTER_LABELS)
                    && !l.rule
                    && !l.word.is_empty()
                    && in_band(l.rect)
            })
            .map(|(_, l)| l)
        {
            let (lx, ly, lw, lh) = label.rect;
            let probe = ((ly + lh - 2) * w + lx + lw / 2) as usize;
            assert_eq!(
                pixels[probe], solo[probe],
                "the label '{}' rides the light: its rect's band reads the backdrop's own pixel (scroll {scroll})",
                label.word
            );
            checked += 1;
        }
    }
    assert!(
        checked >= 4,
        "the band carries content labels across both scrolls ({checked})"
    );
    // And the light IS there: the label scrolled onto the line reads
    // the horizon's ridge under its own band — the glow flows under a
    // label, never a black stage box.
    let (pixels, labels, _solo) = render(onto_line.0);
    let label = labels
        .iter()
        .find(|l| l.word == onto_line.1)
        .expect("the scrolled label stands");
    let (lx, ly, lw, lh) = label.rect;
    let probe = pixels[((ly + lh - 2) * w + lx + lw / 2) as usize];
    let ink_px = premultiplied(backdrop_ink(WINDOW_BACKDROP, s.gradient_start), 1.0);
    let sum = |p: u32| ((p >> 16) & 0xFF) + ((p >> 8) & 0xFF) + (p & 0xFF);
    assert!(
        sum(probe) + 3 >= sum(ink_px),
        "the label '{}' on the line reads the ridge under its band: {probe:08x} vs the ink {ink_px:08x}",
        label.word
    );
    // The cell's truth (scroll zero): its rect's own top-left corner
    // sits INSIDE the oQs cut's deep top-left plane (the default
    // silhouette never paints it — night-cafe-3's dynamic cut), and
    // the exclusion keeps it the panel's pure black — the plates'
    // pins hold over the black scrim, whatever the light around
    // them. The cell nearest the stage's center, standing whole in
    // the band.
    let (pixels, _labels, _solo) = render(0);
    let footer_from = cells.len().saturating_sub(SHEET_FOOTER_CELLS);
    let center = (
        f64::from(panel.0 + panel.2 / 2),
        f64::from((viewport_top + viewport_bottom) / 2),
    );
    let dist = |rect: (i32, i32, i32, i32)| {
        let (cx, cy) = (rect.0 + rect.2 / 2, rect.1 + rect.3 / 2);
        (f64::from(cx) - center.0).hypot(f64::from(cy) - center.1)
    };
    let cell = cells
        .iter()
        .enumerate()
        .filter(|(index, c)| *index < footer_from && in_band(c.rect))
        .min_by(|(_, a), (_, b)| dist(a.rect).total_cmp(&dist(b.rect)))
        .map(|(_, c)| c)
        .expect("a content cell rides the viewport's lit band");
    let (cx, cy, _cw, _ch) = cell.rect;
    assert_eq!(
        pixels[((cy + 1) * w + cx + 1) as usize],
        premultiplied(BLACK, 1.0),
        "the cell '{}' keeps its black-backed stage at the cut's corner",
        cell.word
    );
}
