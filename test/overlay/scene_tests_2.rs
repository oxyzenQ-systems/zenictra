// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The scene lane's tests, part two: the window estate - the centered window, the engraved lanes and the panel labels. The console face and the gesture laws ride part nine (night-cybercryo-21, the 600-LOC law's split of this part).

//! A pure move at the #[test] boundaries (night-cybercryo-8, the 600-LOC law): every test byte-identical, the wiring in scene.rs names the six parts.

use super::testkit::{bubble, chrome_window, style, window_view};
use super::*;
use crate::keys::Key;
use crate::settings::AdcEngine;
#[test]
fn the_window_centers_on_the_canvas() {
    // night-masterzen-3, the owner's engrave: the complete floating
    // window stands at the CENTER of the canvas — wherever the
    // console sits, the window does not follow it (the oQs door
    // opens the one centered panel). The center is the panel's own
    // midpoint, clamped on screen with a standing margin.
    let view = window_view();
    let (panel, _, cells, labels) = window_surface_centered(&view, 1920, 1200);
    let (x, y, w, h) = panel;
    assert_eq!((x + w / 2, y + h / 2), (960, 600), "the panel's midpoint");
    assert!(x >= 12 && y >= 12, "the standing margin holds");
    assert!(
        (x + w, y + h) <= (1920 - 12, 1200 - 12),
        "the panel stays on screen"
    );
    // Every cell and label sits inside the panel's WIDTH (the wrap
    // law — a cell never clips sideways), and no rect ever rides
    // ABOVE the panel's top. night-cybergym-4, the frame law: the
    // deep content (the rows past the viewport's floor at scroll
    // zero) may extend BELOW the panel's bottom — clipped by the
    // paint, guarded by the hit-test, reached by the scroll; the
    // HEADER cells and the PINNED FOOTER cells sit fully inside
    // whatever the scroll.
    let viewport_top = window_viewport(panel).0;
    let footer_from = cells.len().saturating_sub(SHEET_FOOTER_CELLS);
    for (index, cell) in cells.iter().enumerate() {
        let (cx, cy, cw, ch) = cell.rect;
        assert!(
            cx >= x && cx + cw <= x + w,
            "the cell {:?} sits inside the panel's width",
            cell.word
        );
        assert!(
            cy >= y,
            "the cell {:?} never rides above the panel",
            cell.word
        );
        // The header carries NO cells (the grip and the banner are
        // its own rows); the pinned FOOTER cells sit fully inside
        // whatever the scroll.
        let chrome = index >= footer_from;
        if chrome {
            assert!(
                cy + ch <= y + h,
                "the chrome cell {:?} sits fully inside the panel",
                cell.word
            );
        } else {
            assert!(
                cy >= viewport_top,
                "the content cell {:?} starts at or below the viewport's top",
                cell.word
            );
        }
    }
    for (index, label) in labels.iter().enumerate() {
        let (lx, ly, lw, lh) = label.rect;
        assert!(
            lx >= x && lx + lw <= x + w,
            "the label rect sits inside the panel's width"
        );
        assert!(ly >= y, "the label rect never rides above the panel");
        // The banner trio is the header's own text; the footer's
        // version row is pinned chrome (the LAST label, the dash
        // label retired with its row, night-cybergym-10); the
        // content labels flow from the viewport's top
        // (a deep one extends below the frame — the scroll's own
        // estate).
        let footer_labels_from = labels.len().saturating_sub(SHEET_FOOTER_LABELS);
        if index < SHEET_HEADER_ROWS as usize - 1 {
            assert!(
                ly + lh <= viewport_top,
                "the banner label sits in the header"
            );
        } else if index >= footer_labels_from {
            assert!(
                ly + lh <= y + h,
                "the footer label sits fully inside the panel"
            );
        } else {
            assert!(
                ly >= viewport_top,
                "the content label starts in the viewport"
            );
        }
    }
    // The banner leads (night-cybergym-3's trio, narrowed at
    // night-caffeine-2 — the copyright row retired by the owner's
    // ask, the author's name riding the version footer now). The
    // pair: the title, then the RULE — an empty word riding the
    // rule flag (the paint reads the flag, never a stringly dash).
    let words: Vec<&str> = labels.iter().map(|l| l.word.as_str()).collect();
    assert_eq!(
        &words[..2],
        &["zenictra set-master control", ""],
        "the banner is the title and its rule, the copyright retired"
    );
    assert!(
        labels[1].rule,
        "the banner's second row is the smooth rule line"
    );
    assert!(words.contains(&"MAIN"));
    assert!(words.contains(&"ADVANCED"));
    assert!(words.contains(&"PROGRAM"));
    assert!(words.contains(&"list-bubble-keys: 4/50"));
    assert!(words.contains(&"button-size: 48"));
    assert!(words.contains(&"button-fade: 1.0"));
    assert!(words.contains(&"canvas-screen-autodetect: 1920x1200"));
    assert!(words.contains(&"session: zenictra"));
    // night-cybergym-7's dynamic law, completed at
    // night-caffeine-2: the version row rides the pinned footer
    // with the build's own commit hash, and the author's row
    // follows — both cut at compile time, never a hand-stale copy
    // (the test pins the shape, the values are the package's and
    // the build's).
    assert!(
        words
            .iter()
            .any(|w| w.starts_with(&format!("v{} (", env!("CARGO_PKG_VERSION")))),
        "the version row follows the package and carries the commit"
    );
    assert!(
        words.contains(&"by rezky_nightky (oxyzenQ)"),
        "the author's row rides the footer"
    );
}

#[test]
fn the_window_carries_every_lane_the_owner_engraved() {
    // The owner's engrave, verbatim as the click map: every lane of
    // the three sections rides its own cell, each cell its own
    // action — the window is complete, nothing dangles outside it.
    let (panel, _, cells, _) = window_surface_centered(&window_view(), 1920, 1200);
    let _ = panel;
    let has = |word: &str| cells.iter().any(|c| c.word == word);
    // [main] — the two doors (night-cybergym-4, the separation
    // law: one door per power) and the manager's estate.
    assert!(has("setup-float-position"));
    assert!(
        has("[key-1: a]"),
        "the selected key row rides the estate with its mark"
    );
    assert!(has("key-2: b"), "the key rows are buttons now");
    assert!(has("your input:"), "the keyboard's input field");
    // night-kafein-1: the space button is retired from the grid —
    // the owner's "total remove support key space".
    assert!(!has("space"), "the grid carries no space button");
    // night-cybercryo-21: the verify button retired — the debug
    // indicator judges live; confirm is the one verb after it.
    assert!(!has("verify"), "the verify verb is retired");
    assert!(has("del"), "the keys lane's eraser verb");
    assert!(has("confirm"), "the keys lane's confirm button");
    assert!(has("up"), "the keys lane's arrow cells ride the grid");
    assert!(
        has("down") && has("left") && has("right"),
        "all four arrows"
    );
    assert!(has("add-bubble+"));
    assert!(has("del-bubble-"));
    assert!(has("save-setup"));
    assert!(has("zenictra [active]"), "the active session pill");
    assert!(has("add-session"), "the session lane's arm verb");
    assert!(has("save-session"), "the session lane's commit verb");
    assert!(has("del-session"), "the session lane's delete verb");
    // [advanced] — the deprecated `type` button retired (the
    // window's own keyboard replaced it), remove-colors renamed.
    assert!(!has("type"), "the type button is retired");
    assert!(!has("remove-colors"), "the remove-colors word retired");
    assert!(has("add-colors"), "the color lane's arm verb");
    assert!(has("save-colors"), "the color lane's commit verb");
    for style_word in [
        "hexagon",
        "octagon",
        "circle",
        "orion",
        "rounded-square",
        "oQs [active]",
        "box",
    ] {
        assert!(has(style_word), "the style cell '{style_word}'");
    }
    assert!(has("size+"));
    assert!(has("size-"));
    assert!(has("fade+"));
    assert!(has("fade-"));
    assert!(has("adaptive [active]"));
    assert!(has("low-latency"));
    assert!(has("balance"));
    // [program]
    assert!(has("1920x1200 [active]"), "the default canvas pill");
    // night-cybergym-4, the adaptive law: the adoption cells are
    // GONE — the live output names itself in the label, the kernel
    // is the limit, and no custom needs a button to be adopted.
    assert!(!has("add-custom"), "the add-custom cell is retired");
    assert!(!has("del-custom"), "the del-custom cell is retired");
    assert!(has("close"));
    assert!(has("turn-off-zenictra"));
    // The actions the cells own: the map routes by action, never by
    // index — the exact action kinds the dispatcher knows.
    let action_of = |word: &str| {
        cells
            .iter()
            .find(|c| c.word == word)
            .map(|c| c.action.clone())
    };
    assert_eq!(
        action_of("setup-float-position"),
        Some(SheetAction::SetupFloat)
    );
    assert_eq!(action_of("[key-1: a]"), Some(SheetAction::SelectKeyRow(1)));
    assert_eq!(action_of("key-4: d"), Some(SheetAction::SelectKeyRow(4)));
    assert_eq!(action_of("your input:"), Some(SheetAction::FocusKbdInput));
    assert_eq!(action_of("del"), Some(SheetAction::KbdDel));
    assert_eq!(action_of("confirm"), Some(SheetAction::KbdConfirm));
    assert_eq!(
        action_of("up"),
        Some(SheetAction::KbdPressArrow(crate::keys::Arrow::Up))
    );
    assert_eq!(action_of("add-bubble+"), Some(SheetAction::AddBubble));
    assert_eq!(action_of("del-bubble-"), Some(SheetAction::DelBubble));
    assert_eq!(action_of("save-setup"), Some(SheetAction::SaveSetup));
    assert_eq!(
        action_of("zenictra [active]"),
        Some(SheetAction::LoadSession("zenictra".to_string()))
    );
    assert_eq!(action_of("add-session"), Some(SheetAction::AddSession));
    assert_eq!(action_of("save-session"), Some(SheetAction::SaveSession));
    assert_eq!(action_of("del-session"), Some(SheetAction::DelSession));
    assert_eq!(action_of("add-colors"), Some(SheetAction::AddColors));
    assert_eq!(action_of("save-colors"), Some(SheetAction::SaveColors));
    assert_eq!(action_of("del-colors"), Some(SheetAction::DropColor));
    assert_eq!(
        action_of("orion"),
        Some(SheetAction::SetStyle(crate::settings::AdcStyle::Orion))
    );
    assert_eq!(
        action_of("box"),
        Some(SheetAction::SetStyle(crate::settings::AdcStyle::Box))
    );
    assert_eq!(action_of("size+"), Some(SheetAction::SizeStep(4)));
    assert_eq!(action_of("size-"), Some(SheetAction::SizeStep(-4)));
    assert_eq!(action_of("fade+"), Some(SheetAction::FadeStep(0.1)));
    assert_eq!(action_of("fade-"), Some(SheetAction::FadeStep(-0.1)));
    assert_eq!(
        action_of("balance"),
        Some(SheetAction::SetEngine(AdcEngine::Balance))
    );
    assert_eq!(action_of("close"), Some(SheetAction::CloseWindow));
    assert_eq!(action_of("turn-off-zenictra"), Some(SheetAction::TurnOff));
    // The dim laws: an empty keyboard buffer dims its commit and
    // erase verbs (nothing typed, nothing to commit or erase); the
    // ARM verbs stay lit (they open the keyboard), the color dot
    // never dims.
    let dim_of = |word: &str| cells.iter().find(|c| c.word == word).unwrap().dimmed;
    assert!(dim_of("confirm"), "an empty buffer dims the commit");
    assert!(dim_of("del"), "an empty buffer dims the eraser");
    assert!(
        dim_of("save-session") && dim_of("save-colors"),
        "the commits dim"
    );
    assert!(!dim_of("add-session"), "the arm verb stays lit");
    assert!(!dim_of("add-colors"), "the arm verb stays lit");
    assert!(
        !cells
            .iter()
            .find(|c| c.fill.is_some() && c.word.is_empty() && c.rect.2 == SHEET_SWATCH_W)
            .unwrap()
            .dimmed,
        "the color dot never dims"
    );
    assert!(
        !cells
            .iter()
            .any(|c| c.word == "add-custom" || c.word == "del-custom"),
        "night-cybergym-4: no adoption cells remain — the canvas row is presets only"
    );
}

#[test]
#[cfg_attr(
    miri,
    ignore = "the whole set-master estate renders twice at the interpreter's own pace: the panel's ~100 crystal-cut cells walk their SDF fields and glyph masks element by element - measured 500 s on the 240x160 twin (night-caffeine-3's priced wall), ~7 loaded CI minutes for ONE test - while its native lane runs the same assertions in under a second. The scrim, rim and title samples stay miri-owned through the geometry seats; this paint pin rides the native lanes (the admission law's named-ignore shape, the press-sink pin's own precedent)"
)]
fn the_window_paints_its_panel_labels_and_cells() {
    // The window's own paint proof: the centered panel's scrim (a
    // darkened pixel where the canvas was black), the title's ink,
    // and a cell's word-ink all land in the buffer — at the owner's
    // own canvas size for the native lanes, the miri-sized canvas
    // for the interpreted twin (the compactness law: a fraction of
    // the interpreted cost; the panel CLAMPS to a short canvas —
    // the scrim and the title stay the proof there; the tall-panel
    // cells are the native lanes' own).
    #[cfg(miri)]
    let (w, h) = (240, 160);
    #[cfg(not(miri))]
    let (w, h) = (1920, 1200);
    let (mut pixels, w, h) = (vec![0xFF_00_00_00u32; (w * h) as usize], w, h);
    let bubbles = [bubble(Key::Char('a'), 300, 200)];
    let s = style();
    // The surface FIRST (the centered origin the chrome carries must
    // be the one the paint places the panel at — one geometry law,
    // two consumers, the same truth).
    let (panel, _, cells, labels) = window_surface_centered(&window_view(), w, h);
    let (px, py, _pw, _ph) = panel;
    // The miri build compiles the fixture small; the cells' readers
    // below ride cfg(not(miri)), so the bind is consumed only there —
    // the underscore keeps the miri leg's deny honest.
    #[cfg(miri)]
    let _ = &cells;
    let mut chrome = chrome_window(window_view(), console_home(w, s.size));
    chrome.window_origin = (px, py);
    render_scene(&mut pixels, w, h, &bubbles, &[], None, None, &chrome, &s);
    // The panel's scrim: PURE BLACK (night-masterzen-4, the owner's
    // law: the window is the control center, netral whatever the
    // theme — the old scrim lerped the active color toward black
    // and a warm theme warmed the window), premultiplied at FULL
    // opacity (night-cybercryo-21, the fade's bubble-only scope) — a
    // point inside the rounded box, above the
    // first label's ink, so it reads on a clamped short canvas too.
    let scrim = premultiplied(BLACK, 1.0);
    // Below the grip row (the header's drag handle paints NOTHING
    // since night-caffeine-2 — the grey band retired, the panel's
    // own black is the strip's face; the scrim sample reads the
    // panel proper)
    // and INSIDE a GAP row between lines: the samples ride a band
    // no row paints (SHEET_PAD + SHEET_ROW_H + half the gap down),
    // so the scrim owns the pixel whatever rides the rows. The X
    // clamps to the canvas's own right margin on the short miri
    // canvas (240x160) — the panel clamps there, and the old
    // py+200 / px+pw-8 samples indexed past the buffer exactly
    // there (Miri's index-out-of-bounds, the 2026-12-23 red); on
    // the native canvas the sample stays the panel's own right
    // margin between the content edge and the panel edge.
    assert_eq!(
        pixels[((py + 38) * w + (px + _pw - 8).min(w - 8)) as usize],
        scrim,
        "the panel's scrim paints pure black inside the rounded box"
    );
    // The engraved border: the ambient rim (night-cafe-1, the owner's
    // new word — the live color's dark twin with its crest walking,
    // 2 px out from the panel; the retired law's constant grey is
    // gone), at full opacity.
    let rim = pixels[((py + 38) * w + px - 1) as usize];
    assert_ne!(
        rim,
        premultiplied(super::WINDOW_BORDER_GREY, 1.0),
        "the old grey is gone"
    );
    assert_eq!(
        rim >> 24,
        0xFF,
        "the window's border paints outside the panel edge, fully opaque"
    );
    // The title's ink: the banner's first label's plain-text pixels.
    let title = &labels[0];
    let (lx, ly, lw, lh) = title.rect;
    // The label's ink composes src-over the black scrim
    // (night-caffeine-2) — the alpha walks to full, the channels
    // keep the ink's shade.
    let ink = blend_over(premultiplied(BLACK, 1.0), premultiplied(LETTER_INK, 0.85));
    let title_ink = (ly..ly + lh)
        .flat_map(|yy| (lx..lx + lw).map(move |xx| (yy, xx)))
        .filter(|&(yy, xx)| pixels[(yy * w + xx) as usize] == ink)
        .count();
    assert!(
        title_ink > 60,
        "the title's ink paints (found {title_ink} ink px, wanted >60)"
    );
    #[cfg(not(miri))]
    {
        // night-cybergym-11, the theme-unified verbs: the owner
        // retired the engraved red and yellow — "the closed button
        // and turn-off-zenictra must now follow the theme's style,
        // so remove the red and yellow styles — in my view they are
        // out of sync and inconsistent" — both exit rows
        // paint the THEME gradient with LETTER ink, exactly like
        // every other row (the tone lane is deleted whole).
        let close = cells.iter().find(|c| c.word == "close").unwrap();
        let (cx, cy, cw, ch) = close.rect;
        let dark_ink = premultiplied(LETTER_INK, 1.0);
        let close_ink = (cy..cy + ch)
            .flat_map(|yy| (cx..cx + cw).map(move |xx| (yy, xx)))
            .filter(|&(yy, xx)| pixels[(yy * w + xx) as usize] == dark_ink)
            .count();
        assert!(
            close_ink > 30,
            "the 'close' cell's letter ink paints (found {close_ink} ink px, wanted >30)"
        );
        // The box's own gradient: the probe row rides a glyph-free
        // column (the word centers, the left margin stays inkless),
        // so the pixel is the theme pair at the box's vertical
        // middle — the same paint every other row rides.
        // night-cafe-2: the rows' fill walks oklab (the owner's one
        // pipeline), so the expectation reads the same ramp the painter does.
        let ramp = super::oklab::Ramp::new(s.gradient_start, s.gradient_end);
        let theme_at = |row: i32| {
            premultiplied(
                ramp.at((f64::from(row) + 0.5) / f64::from(SHEET_ROW_H)),
                1.0,
            )
        };
        assert_eq!(
            pixels[((cy + SHEET_ROW_H / 2) * w + cx + 4) as usize],
            theme_at(SHEET_ROW_H / 2),
            "the 'close' cell wears the theme gradient like every other row"
        );
        // The turn-off row: the same theme law.
        let off = cells
            .iter()
            .find(|c| c.word == "turn-off-zenictra")
            .unwrap();
        let (ox, oy, _ow, oh) = off.rect;
        assert_eq!(
            pixels[((oy + oh / 2) * w + ox + 4) as usize],
            theme_at(oh / 2),
            "the 'turn-off' cell wears the theme gradient like every other row"
        );
        // The swatch: the saved green slot's fill paints inside its
        // cell (the fill IS the color, the mark rides its ink).
        // night-cybergym-4, the manager's price: the color row
        // rides DEEP in the estate now — a SECOND render, scrolled
        // to lift the swatch row into the viewport (the frame
        // law's own lane), pins the fill at the scrolled rect.
        let green = crate::config::Rgb {
            r: 0x00,
            g: 0xff,
            b: 0x00,
        };
        let probe = cells
            .iter()
            .find(|c| c.fill == Some(green))
            .expect("the green swatch rides the color section");
        let (viewport_top, _viewport_bottom) = window_viewport(panel);
        let scroll = (probe.rect.1 - viewport_top).max(0);
        let (mut pixels_sw, _w2, _h2) = (vec![0xFF_00_00_00u32; (w * h) as usize], w, h);
        let mut chrome_sw = chrome_window(window_view(), console_home(w, s.size));
        chrome_sw.window_origin = (px, py);
        chrome_sw.window_scroll = scroll;
        render_scene(
            &mut pixels_sw,
            w,
            h,
            &bubbles,
            &[],
            None,
            None,
            &chrome_sw,
            &s,
        );
        let (_, _, cells_sw, _) = window_surface(&window_view(), w, h, (px, py), scroll);
        let swatch = cells_sw
            .iter()
            .find(|c| c.fill == Some(green))
            .expect("the green swatch rides the scrolled rows");
        let (sx, sy, sw, sh) = swatch.rect;
        assert!(
            sy >= viewport_top && sy + sh <= h,
            "the green swatch rides inside the scrolled viewport"
        );
        assert_eq!(
            pixels_sw[((sy + sh / 2) * w + sx + sw / 2) as usize],
            premultiplied(
                crate::config::Rgb {
                    r: 0x00,
                    g: 0xff,
                    b: 0x00
                },
                1.0
            ),
            "the green swatch's fill paints"
        );
    }
}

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
