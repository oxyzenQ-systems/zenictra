// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The scene lane's tests, part eleven: the placement law's own
//! seat (night-cafe-4) — the body flows left and the frame's chrome
//! centers on the panel's midline, one pin for both laws. Split
//! from part two at the test boundary (the 600-LOC law's pure
//! move, every test byte-identical).

use super::testkit::window_view;
use super::*;

#[test]
fn the_body_flows_left_and_the_frame_chrome_centers() {
    // night-cafe-3's left-to-right law, refined by night-cafe-4's
    // ask ("header ... titlenya harus dynamic center ... footer
    // yang include button close, turn-off-zenictra, version id
    // commit, by rezky_nightky (oxyzenQ) juga"): TWO laws, one
    // placement pass. The BODY starts at the panel's left content
    // pad and flows left to right (labels, titles, rules, rows;
    // ascending x; a wrapped row returning to the left pad) — and
    // the FRAME'S OWN CHROME centers dynamically on the panel's
    // midline whatever the width: the header's title, and the
    // footer's every row (the close and turn-off buttons, the
    // version, the author's line). The grip (the whole first row
    // is the handle) and the rules (full-width bars) take no
    // centering.
    let (w, h) = (1920, 1200);
    let view = window_view();
    let (panel, _grip, cells, labels) = window_surface_centered(&view, w, h);
    let left = panel.0 + SHEET_PAD;
    // The frame's boundaries in the lines' own terms: the header
    // is the first SHEET_HEADER_ROWS lines, the footer the last
    // SHEET_FOOTER_ROWS.
    let header_labels = SHEET_HEADER_ROWS as usize - 1; // the grip is not a label
    let footer_labels_from = labels.len().saturating_sub(SHEET_FOOTER_LABELS);
    for (index, label) in labels.iter().enumerate() {
        let word_w = crate::overlay::scene::sheet_lines::label_w(&label.word, label.scale);
        if label.rule {
            // The rules are full-width bars, wherever they stand.
            assert_eq!(label.rect.0, left, "the rule spans from the left pad");
            continue;
        }
        let frame = index < header_labels || index >= footer_labels_from;
        if frame {
            assert_eq!(
                label.rect.0,
                (panel.0 + (panel.2 - word_w).max(0) / 2).max(left),
                "the frame label '{}' rides the panel's midline",
                label.word
            );
        } else {
            assert_eq!(
                label.rect.0, left,
                "the body label '{}' starts at the left pad, never centered",
                label.word
            );
        }
    }
    // The cells: the footer's rows center their span (judged by
    // the row's own ACTION identity — CloseWindow | TurnOff), the
    // body's rows keep the left pad and flow ascending.
    let mut rows: std::collections::BTreeMap<i32, Vec<&crate::overlay::scene::SheetCell>> =
        std::collections::BTreeMap::new();
    for cell in &cells {
        rows.entry(cell.rect.1).or_default().push(cell);
    }
    assert!(
        rows.len() > 1,
        "the fixture's estate carries more than one row"
    );
    for (y, row) in &rows {
        let mut sorted = row.clone();
        sorted.sort_by_key(|c| c.rect.0);
        let span: i32 = sorted.iter().map(|c| c.rect.2).sum::<i32>()
            + SHEET_GAP * (sorted.len().saturating_sub(1)) as i32;
        let first = &sorted[0];
        let is_footer = matches!(
            first.action,
            SheetAction::CloseWindow | SheetAction::TurnOff
        );
        if is_footer {
            assert_eq!(
                first.rect.0,
                (panel.0 + (panel.2 - span).max(0) / 2).max(left),
                "the footer row at y={y} ('{}') centers its span on the panel's midline",
                first.word
            );
        } else {
            assert_eq!(
                first.rect.0, left,
                "the body row at y={y} starts at the left pad (its first cell '{}')",
                first.word
            );
        }
        let xs: Vec<i32> = sorted.iter().map(|c| c.rect.0).collect();
        let mut ascending = xs.clone();
        ascending.dedup();
        assert_eq!(
            xs, ascending,
            "the row at y={y} flows left to right, never right to left"
        );
    }
    // The wrap law (the body's own): the style row's seven cells —
    // picked by their ACTION (the identity, never their colliding
    // words) — return to the LEFT pad for every wrapped line.
    let style_cells: Vec<(i32, i32)> = cells
        .iter()
        .filter(|c| matches!(c.action, SheetAction::SetStyle(_)))
        .map(|c| (c.rect.1, c.rect.0))
        .collect();
    assert_eq!(
        style_cells.len(),
        crate::settings::AdcStyle::ALL.len(),
        "the style row's seven cells stand"
    );
    let ys: std::collections::BTreeSet<i32> = style_cells.iter().map(|c| c.0).collect();
    if ys.len() > 1 {
        for y in &ys {
            let min_x = style_cells
                .iter()
                .filter(|c| c.0 == *y)
                .map(|c| c.1)
                .min()
                .expect("the wrapped line's own leftmost cell");
            assert_eq!(
                min_x, left,
                "the style row's wrapped line at y={y} returns to the left pad"
            );
        }
    }
}
