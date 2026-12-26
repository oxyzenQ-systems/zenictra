// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The scene lane's tests, part two of six: the window estate and the gesture laws - the centered window, the engraved lanes, the panel labels and console oQs face, the three-press cadence and the press law's clocklessness.

//! A pure move at the #[test] boundaries (night-cybercryo-8, the 600-LOC law): every test byte-identical, the wiring in scene.rs names the six parts.

use super::testkit::{bubble, chrome, chrome_window, style, window_view};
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
    // The banner leads (night-cybergym-3, the owner's exact three
    // lines — the same the terminal prints; the copyright's
    // lowercase is the owner's night-cybergym-7 sketch, verbatim).
    // night-cybergym-9: the trio's third row is the RULE — an empty
    // word riding the rule flag, the smooth bar the 42 dash glyphs
    // became (the paint reads the flag, never a stringly dash).
    let words: Vec<&str> = labels.iter().map(|l| l.word.as_str()).collect();
    assert_eq!(
        &words[..2],
        &[
            "zenictra, A realtime setup.",
            "copyright (c) 2026 rezky_nightky (oxyzenQ)",
        ]
    );
    assert_eq!(words[2], "", "the banner rule rides an empty word");
    assert!(
        labels[2].rule,
        "the banner's third row is the smooth rule line"
    );
    assert!(words.contains(&"MAIN"));
    assert!(words.contains(&"ADVANCED"));
    assert!(words.contains(&"PROGRAM"));
    assert!(words.contains(&"list-bubble-keys: 4/50"));
    assert!(words.contains(&"size: 48"));
    assert!(words.contains(&"fade: 1.0"));
    assert!(words.contains(&"canvas-screen-autodetect: 1920x1200"));
    assert!(words.contains(&"session: zenictra"));
    // night-cybergym-7: the version row rides the pinned footer,
    // cut from the package's own version — never a hand-stale
    // copy (the test pins the shape, the value is the package's).
    assert!(
        words
            .iter()
            .any(|w| w == &format!("v{}", env!("CARGO_PKG_VERSION"))),
        "the version row follows the package"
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
    assert!(has("[your input is ..]"), "the keyboard's input field");
    assert!(has("space"), "the grid's space button");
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
        "hexagon [active]",
        "octagon",
        "circle",
        "orion",
        "rounded-square",
        "oQs",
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
    assert_eq!(
        action_of("[your input is ..]"),
        Some(SheetAction::FocusKbdInput)
    );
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
    // Below the grip row (the header's drag handle paints a plain
    // deep grey band at the top since night-cybergym-9 — the two Q
    // glyphs retired with the dashes before them; the scrim sample
    // reads the panel proper)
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
    // The engraved border: the grey rim (night-cybergym-3, the
    // owner's law — permanent, theme-proof, 2 px out from the
    // panel).
    let rim = premultiplied(super::WINDOW_BORDER_GREY, 1.0);
    assert_eq!(
        pixels[((py + 38) * w + px - 1) as usize],
        rim,
        "the window's grey border paints outside the panel edge"
    );
    // The title's ink: the banner's first label's plain-text pixels.
    let title = &labels[0];
    let (lx, ly, lw, lh) = title.rect;
    let ink = premultiplied(LETTER_INK, 1.0 * 0.85);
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
        let theme_at = |row: i32| {
            premultiplied(
                s.gradient_start.lerp(
                    s.gradient_end,
                    (f64::from(row) + 0.5) / f64::from(SHEET_ROW_H),
                ),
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
fn the_console_paints_the_oqs_face() {
    // The set-master's face is "oQs" (night-cybercryo-2, the owner's
    // rebrand; "[Q]" from night-masterzen-3 until then, "set" before
    // that) — the single-click door to the complete floating window.
    // The ink pixels inside the console's box are the proof: each of
    // the three glyph cells carries ink, and no bracket mark does
    // (a '[' and a ']' cell each held a full-height column; o, Q and
    // s each keep a hole in their middle row).
    #[cfg(miri)]
    let (w, h) = (360, 220);
    #[cfg(not(miri))]
    let (w, h) = (1920, 1200);
    let (mut pixels, w, h) = (vec![0xFF_00_00_00u32; (w * h) as usize], w, h);
    let bubbles = [bubble(Key::Char('a'), 300, 200)];
    let s = style();
    render_scene(
        &mut pixels,
        w,
        h,
        &bubbles,
        &[],
        None,
        None,
        &chrome(console_home(w, s.size)),
        &s,
    );
    let full = premultiplied(LETTER_INK, 1.0);
    let (cx, cy) = console_home(w, s.size);
    let size = s.size;
    let ink = |lx: i32, ly: i32| pixels[((cy + ly) * w + cx + lx) as usize] == full;
    // The strip's geometry is paint_console's own law: 17 columns of
    // scale = inner / 17, centered in the box.
    let ring_w = (size / 12).max(2);
    let scale = ((size - ring_w * 2 - 4) / 17).max(1);
    let gx0 = (size - 17 * scale) / 2;
    let gy0 = (size - 7 * scale) / 2;
    let cell_ink = |cell: i32| {
        let mut n = 0;
        for gy in 0..7 {
            for gx in 0..5 {
                let px = gx0 + (cell * 6 + gx) * scale;
                let py = gy0 + gy * scale;
                if px < 0 || py < 0 || px + scale > size || py + scale > size {
                    continue;
                }
                let all = (0..scale).all(|dy| (0..scale).all(|dx| ink(px + dx, py + dy)));
                n += i32::from(all);
            }
        }
        n
    };
    let cells = [cell_ink(0), cell_ink(1), cell_ink(2)];
    assert!(
        cells.iter().all(|&n| n > 5),
        "each of o, Q and s paints (cells {cells:?}, wanted >5 block(s) each)"
    );
    assert!(
        cells[1] > cells[0] && cells[1] > cells[2],
        "the Q carries the most ink (a ring with a tail against the two bowls: {cells:?})"
    );
    assert!(
        !ink(gx0 + 5 * scale, gy0 + 3 * scale),
        "the gap column between o and Q is bare"
    );
}

// Back on the runner (night-cybercryo-7): this pin sat WITHOUT its
// #[test] attribute — compiled as a dead fn, named by no caller, run
// by nothing. The three-press law executes again.
#[test]
fn the_right_cadence_fires_on_three_presses_inside_the_window() {
    // The edit gesture's pure law (night-masterzen-1): three right
    // presses inside GESTURE_WINDOW_MS toggle, the firing clears the
    // list (a happy fourth click never double-toggles), and presses
    // older than the window drop.
    let mut presses = std::collections::VecDeque::new();
    assert!(
        !right_cadence(&mut presses, 0),
        "one press is not a gesture"
    );
    assert!(!right_cadence(&mut presses, 400), "two presses: not yet");
    assert!(
        right_cadence(&mut presses, 800),
        "three presses inside the window: the gesture fires"
    );
    assert!(
        !right_cadence(&mut presses, 900),
        "the firing cleared the list — a fourth press starts over"
    );
    // The window: a press older than GESTURE_WINDOW_MS drops.
    let mut slow = std::collections::VecDeque::new();
    assert!(!right_cadence(&mut slow, 0));
    assert!(!right_cadence(&mut slow, GESTURE_WINDOW_MS + 10));
    assert!(
        !right_cadence(&mut slow, GESTURE_WINDOW_MS + 20),
        "the first press aged out — two fresh presses are not a gesture"
    );
    assert!(
        right_cadence(&mut slow, GESTURE_WINDOW_MS + 30),
        "a third inside the window fires"
    );
}

#[test]
fn the_press_law_has_no_clock() {
    // The pure verdict (night-masterclass-2). A first press on a
    // bubble selects it; a press on the SAME bubble again attaches it
    // whenever it comes — nothing in the signature carries a time.
    assert_eq!(
        press_verdict(false, None, Some(Key::Char('a'))),
        Press::Select(Some(Key::Char('a'))),
        "a first press selects the bubble under the pointer"
    );
    assert_eq!(
        press_verdict(false, Some(Key::Char('a')), Some(Key::Char('a'))),
        Press::Attach,
        "a press on the selected bubble attaches it"
    );
    assert_eq!(
        press_verdict(false, Some(Key::Char('a')), Some(Key::Char('b'))),
        Press::Select(Some(Key::Char('b'))),
        "a press on another bubble moves the selection"
    );
    assert_eq!(
        press_verdict(false, Some(Key::Char('a')), None),
        Press::Select(None),
        "a press on the empty scene clears the selection"
    );
    assert_eq!(
        press_verdict(false, None, None),
        Press::Select(None),
        "a press on an empty, unselected scene selects nothing"
    );
    assert_eq!(
        press_verdict(true, Some(Key::Char('a')), Some(Key::Char('a'))),
        Press::Drop,
        "a press while carrying parks the bubble"
    );
    assert_eq!(
        press_verdict(true, None, None),
        Press::Drop,
        "the press while carrying parks it wherever it lands"
    );
}
