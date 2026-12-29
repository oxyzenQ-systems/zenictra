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

#[test]
fn the_label_fit_law_adapts_text_to_the_fixed_width() {
    // night-cafe-5, the pure half: a word wider than the content at
    // its tier steps ONE tier down; a word still wider truncates
    // with the estate's ".." tail into the pixel budget; a word that
    // fits never touches. The frame is fixed BY DESIGN — the text
    // yields, the panel never moves.
    let content_w = 533;
    // Fits: untouched (the banner's 360 px title at its own tier —
    // 20 characters at 18 px, night-cybermaster-2's rename; the
    // night-cafe-3 title read 486 px at 27).
    let (text, scale, w) =
        crate::overlay::scene::window::fit_label("zenictra oQs-control", 3, content_w);
    assert_eq!(text, "zenictra oQs-control");
    assert_eq!(scale, 3);
    assert_eq!(w, 360);
    // A title too wide steps one tier down (18 -> 12 px a char).
    let long_title = "x".repeat(31); // 31 * 18 = 558 > 533
    let (text, scale, w) = crate::overlay::scene::window::fit_label(&long_title, 3, content_w);
    assert_eq!(scale, 2, "one tier down");
    assert_eq!(w, 31 * 12);
    assert_eq!(text, long_title, "the tier step alone fits a 31-char title");
    // A BODY word too wide steps to the small tier (12 -> 6 px a
    // char): 60 chars read 720 px at the body tier, 360 at the
    // small — the tier step alone fits it, no cut.
    let huge = "y".repeat(60);
    let (text, scale, w) = crate::overlay::scene::window::fit_label(&huge, 2, content_w);
    assert_eq!(scale, 1, "the body tier steps down to the small tier");
    assert_eq!(text, huge, "the tier step fits the word whole");
    assert_eq!(w, 60 * 6);
    // Still too wide even at the small tier: the honest ".." tail
    // (the floor tier has nowhere lower to go).
    let vast = "y".repeat(100); // 100 * 6 = 600 > 533
    let (text, scale, w) = crate::overlay::scene::window::fit_label(&vast, 2, content_w);
    assert_eq!(scale, 1, "already at the floor tier");
    assert!(text.ends_with(".."), "the cut names itself: {text}");
    assert!(w <= content_w, "the truncated word fits: {w}");
    // The tail's arithmetic: the word INCLUDING its two dots, 6 px
    // a char at the small tier, exact.
    let total = i32::try_from(text.chars().count()).unwrap_or(0);
    assert_eq!(w, total * 6);
    assert!(total >= 4, "never a bare tail of nothing: {text}");
    // The floor: never a bare tail of nothing.
    let (text, _scale, w) =
        crate::overlay::scene::window::fit_label(&"z".repeat(400), 2, content_w);
    assert!(text.chars().count() >= 4 && text.ends_with(".."));
    assert!(w <= content_w);
}

#[test]
fn no_label_ever_exceeds_the_fixed_content_width() {
    // night-cafe-5, the end-to-end half: a worst-case estate — a
    // 24-char session name (the cap), a full session buffer, and a
    // FREE refusal word far past any cap — renders with EVERY label
    // inside the fixed content width. This is the pin for the
    // owner's live report ("textnya kepotong oleh width floating
    // windownya"): the class dies here, whatever string a lane
    // carries.
    let (w, h) = (1920, 1200);
    let mut view = window_view();
    view.sessions = vec!["abcdefghijabcdefghijabcd".to_string()];
    view.active_session = Some("abcdefghijabcdefghijabcd".to_string());
    view.kbd_form = Some(KbdFormView {
        lane: KbdLane::Session,
        buffer: "x".repeat(24),
        refusal: Some((KbdField::Input, EditBlink::Yellow)),
        refusal_word: Some(
            "the name is already use for this estate and the refusal says it twice".to_string(),
        ),
        blink_on: true,
    });
    let (panel, _grip, _cells, labels) = window_surface_centered(&view, w, h);
    let content_w = 553 - 2 * SHEET_PAD;
    let left = panel.0 + SHEET_PAD;
    let mut adapted = 0;
    // The TEXT labels: a rule is geometry (the content rules span the
    // content's own width, the ceiling bar the frame's — pinned in
    // scene_tests_6), never a word to fit.
    for label in labels.iter().filter(|l| !l.rule) {
        assert!(
            label.rect.0 + label.rect.2 <= left + content_w,
            "the label {:?} ({} px) stays inside the fixed width",
            label.word,
            label.rect.2
        );
        if label.word.ends_with("..") || label.scale < 2 {
            adapted += 1;
        }
    }
    assert!(
        adapted >= 1,
        "the over-long refusal word adapted — a tier down or an honest tail ({} adapted)",
        adapted
    );
    // The debug row's adaptation keeps the START of the value (the
    // identifying half): either whole at a smaller tier, or cut with
    // the named tail.
    let debug = labels
        .iter()
        .find(|l| l.word.starts_with("debug: the name"))
        .expect("the debug row stands");
    assert!(
        debug.word.ends_with("..") || debug.scale < 2,
        "the over-long refusal adapted honestly: {:?} at scale {}",
        debug.word,
        debug.scale
    );
}
