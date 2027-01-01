// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The scene lane's tests, part eight: the night-cybercryo-21 typed lanes - the arrow cells and the strict filter, the verbs' dim laws, the digits row, the live color dot, and the three-lane contact sheet.

use super::kbd_block::{KEYBOARD_DIGITS, kbd_cells_and_cap};
use super::testkit::{chrome_window, style, window_view};
use super::*;

#[test]
fn the_keys_grid_carries_the_arrows_and_the_strict_filter_holds() {
    // night-cybercryo-21: the keys lane's grid carries the four
    // arrow words as cells (the owner's "do not forget the arrow
    // left, up, down, right"), each pressing its whole word; the STRICT
    // grammar still holds — a "$" on the physical row never lands,
    // and an arrow word replaces the buffer whole.
    let (_, _, cells, _) = window_surface_centered(&window_view(), 1920, 1200);
    for (word, arrow) in [
        ("left", crate::keys::Arrow::Left),
        ("up", crate::keys::Arrow::Up),
        ("down", crate::keys::Arrow::Down),
        ("right", crate::keys::Arrow::Right),
    ] {
        assert!(
            cells
                .iter()
                .any(|c| c.word == word && c.action == SheetAction::KbdPressArrow(arrow)),
            "the grid carries the {word} arrow cell"
        );
    }
    assert!(
        !cells.iter().any(|c| c.action == SheetAction::KbdPress('$')),
        "the grid carries no shift symbol"
    );
    let mut form = KbdForm::new(KbdLane::Keys);
    form.press('$');
    assert_eq!(form.buffer, "", "a $ never lands in the keys lane");
    form.press('a');
    form.press_arrow(crate::keys::Arrow::Left);
    assert_eq!(form.buffer, "left", "the arrow word lands whole");
    form.press_arrow(crate::keys::Arrow::Left);
    assert_eq!(form.buffer, "left", "the arrow never doubles");
    // The lane's own cells admit no arrow glyph — the word is the
    // arrow's spelling, never a char.
    let (cells, _) = kbd_cells_and_cap(KbdLane::Keys);
    assert!(
        cells.iter().all(|c| c.is_ascii()),
        "the glyph cells are ASCII"
    );
    assert!(
        !cells.contains(&' '),
        "no space cell rides the keys lane (night-kafein-1)"
    );
}

#[test]
fn the_lane_verbs_dim_on_their_own_empty_states() {
    // night-cybercryo-21's verbs: each lane's row carries its verbs
    // in the owner's order, the commit and erase verbs dimming on
    // an empty buffer, the deleters when nothing stands to delete,
    // the arm verbs never.
    let row_words = |view: &WindowView, lane_words: &[&str]| -> Vec<bool> {
        let (_, _, cells, _) = window_surface_centered(view, 1920, 1200);
        lane_words
            .iter()
            .map(|word| {
                cells
                    .iter()
                    .find(|c| c.word == *word)
                    .unwrap_or_else(|| panic!("{word} rides the row"))
                    .dimmed
            })
            .collect()
    };
    let empty = window_view();
    assert_eq!(
        row_words(
            &empty,
            &[
                "confirm",
                "del",
                "add-session",
                "save-session",
                "del-session"
            ]
        ),
        [true, true, false, true, false],
        "nothing typed: commits and erasers dim, arms and the active-session delete stay lit"
    );
    let mut typed = window_view();
    typed.kbd_form = Some(KbdFormView {
        lane: KbdLane::Session,
        buffer: "my pubg-v2".to_string(),
        refusal: None,
        refusal_word: None,
        blink_on: false,
    });
    assert_eq!(
        row_words(&typed, &["save-session", "del-session"]),
        [false, false],
        "a typed name lights the commit and the eraser"
    );
    assert_eq!(
        row_words(&typed, &["confirm", "del"]),
        [true, true],
        "the keys lane's own buffer is still empty"
    );
    let mut lone = window_view();
    lone.active_session = None;
    lone.colors.truncate(1);
    assert_eq!(
        row_words(&lone, &["del-session", "del-color"]),
        [true, true],
        "no active session and one color: the deleters dim"
    );
    let mut color_typed = lone.clone();
    color_typed.kbd_form = Some(KbdFormView {
        lane: KbdLane::Color,
        buffer: "#a855f7".to_string(),
        refusal: None,
        refusal_word: None,
        blink_on: false,
    });
    assert_eq!(
        row_words(&color_typed, &["save-color", "del-color"]),
        [false, false],
        "a typed hex lights the commit and the eraser"
    );
}

#[test]
#[ignore = "the local visual preview lane — the three typed lanes to /tmp for the eye"]
fn keyboard_lanes_visual_preview() {
    // night-cybercryo-21's local check: the three typed lanes as the
    // window paints them — the keys lane scrolled to its grid (the
    // arrows, the lit debug row, the verbs), the session lane, and
    // the color lane — one sheet, the eye the judge.
    let (w, h) = (1920, 1200);
    let s = style();
    let sheet_h = 3 * 560;
    let mut sheet = vec![0xFF_00_00_00u32; (w * sheet_h) as usize];
    let mut views = Vec::new();
    let mut keys = window_view();
    keys.selected_key = 2;
    keys.kbd_form = Some(KbdFormView {
        lane: KbdLane::Keys,
        buffer: "b".to_string(),
        refusal: Some((KbdField::Input, EditBlink::Yellow)),
        refusal_word: Some("b is already use for key-2".to_string()),
        blink_on: true,
    });
    views.push((keys, "// virtual keyboard"));
    let mut session = window_view();
    session.kbd_form = Some(KbdFormView {
        lane: KbdLane::Session,
        buffer: "my pubg-v2".to_string(),
        refusal: None,
        refusal_word: None,
        blink_on: false,
    });
    views.push((session, "session: zenictra"));
    let mut color = window_view();
    color.kbd_form = Some(KbdFormView {
        lane: KbdLane::Color,
        buffer: "#705488".to_string(),
        refusal: None,
        refusal_word: None,
        blink_on: false,
    });
    views.push((color, "color: #a855f7"));
    for (i, (view, anchor)) in views.iter().enumerate() {
        let (panel, _, cells, labels) = window_surface_centered(view, w, h);
        let viewport_top = window_viewport(panel).0;
        let anchor_y = cells
            .iter()
            .find(|c| c.word == *anchor)
            .map(|c| c.rect.1)
            .or_else(|| labels.iter().find(|l| l.word == *anchor).map(|l| l.rect.1))
            .expect("the anchor rides the estate");
        let scroll = (anchor_y - viewport_top).max(0);
        let mut frame = vec![0xFF_00_00_00u32; (w * h) as usize];
        let mut chrome = chrome_window(view.clone(), console_home(w, s.size));
        chrome.window_origin = (panel.0, panel.1);
        chrome.window_scroll = scroll;
        render_scene(&mut frame, w, h, &[], &[], None, None, &chrome, &s);
        // Crop the panel's band (the viewport's 530 rows) into the sheet.
        let band_top = (panel.1 + 10).max(0);
        for row in 0..560 {
            let sy = band_top + row;
            if sy >= h {
                break;
            }
            for px in panel.0..panel.0 + panel.2 {
                sheet[(i * 560 + row as usize) * w as usize + px as usize] =
                    frame[sy as usize * w as usize + px as usize];
            }
        }
    }
    let mut out = Vec::with_capacity((w * sheet_h * 3) as usize);
    for px in &sheet {
        out.push(((px >> 16) & 0xFF) as u8);
        out.push(((px >> 8) & 0xFF) as u8);
        out.push((px & 0xFF) as u8);
    }
    let mut ppm = format!("P6\n{w} {sheet_h}\n255\n").into_bytes();
    ppm.extend_from_slice(&out);
    std::fs::write("/tmp/keyboard_lanes_preview.ppm", ppm).expect("the sheet writes");
}

#[test]
fn the_digits_row_counts_ten_with_no_stray_zero() {
    // night-cybercryo-21: the owner's "0 1 2 3 4 5 6 7 8 9 10" names
    // TEN digit cells (the trailing 10 counts the row); the old table
    // painted a second 0 that read as a stray.
    assert_eq!(KEYBOARD_DIGITS.len(), 10);
    assert_eq!(KEYBOARD_DIGITS.first(), Some(&'0'));
    assert_eq!(KEYBOARD_DIGITS.last(), Some(&'9'));
    let (keys, _) = kbd_cells_and_cap(KbdLane::Keys);
    assert_eq!(keys.iter().filter(|c| **c == '0').count(), 1, "one zero");
    assert_eq!(
        keys.iter().filter(|c| c.is_ascii_digit()).count(),
        10,
        "the ten digits ride the keys lane once each"
    );
}

#[test]
#[cfg_attr(
    miri,
    ignore = "the live color dot renders the whole 2.3M-pixel owner estate under the interpreter - measured past 9.5 min on the CI evening fleet (night-caffeine-5's second run, the 7-8 seat's grind after its six fast oks, unfinished at the wall) while its native lane runs the same assertions in under a second - the estate pin's own precedent: the named-ignore carries its measured price, the native lanes own the pin"
)]
fn the_live_color_dot_wears_its_center_dot() {
    // night-cybercryo-21: the live color's mini box paints a center
    // dot like the active swatch (the owner's "the contents are just dots in
    // the center"), its fill the live color whatever it stands at.
    let (w, h) = (1920, 1200);
    let s = style();
    let view = window_view();
    // The color lane rides DEEP in the estate: scroll the dot's row
    // into the viewport (the swatch test's own precedent).
    let (panel, _, cells_zero, _) = window_surface_centered(&view, w, h);
    let viewport_top = window_viewport(panel).0;
    let dot_zero = cells_zero
        .iter()
        .find(|c| c.action == SheetAction::CycleColor)
        .expect("the live dot rides the row");
    assert!(dot_zero.word.is_empty(), "the live dot carries no word");
    let scroll = (dot_zero.rect.1 - viewport_top).max(0);
    let (_, _, cells, _) = window_surface_centered_at(&view, w, h, scroll);
    let dot = cells
        .iter()
        .find(|c| c.action == SheetAction::CycleColor)
        .expect("the live dot rides the scrolled rows");
    let mut pixels = vec![0xFF_00_00_00u32; (w * h) as usize];
    let mut chrome = chrome_window(view.clone(), console_home(w, s.size));
    chrome.window_origin = (panel.0, panel.1);
    chrome.window_scroll = scroll;
    render_scene(&mut pixels, w, h, &[], &[], None, None, &chrome, &s);
    let (x, y, cw, ch) = dot.rect;
    let center = pixels[((y + ch / 2) * w + x + cw / 2) as usize];
    assert_eq!(
        center,
        premultiplied(LETTER_INK, 1.0),
        "the live dot's center is the ink dot"
    );
    let fill = pixels[((y + ch / 2) * w + x + 3) as usize];
    assert_eq!(
        fill,
        premultiplied(view.color, 1.0),
        "the fill is the live color"
    );
    // The saved swatches' estate is the view's own: a fifty-slot
    // palette rides the row (the cap the owner walked).
    let mut wide = window_view();
    wide.colors = (0..crate::settings::COLOR_SLOTS_MAX)
        .map(|i| crate::config::Rgb::parse(&format!("#{i:02x}{i:02x}{i:02x}")).unwrap())
        .collect();
    let (_, _, cells, _) = window_surface_centered(&wide, w, h);
    assert_eq!(
        cells.iter().filter(|c| c.fill.is_some()).count(),
        crate::settings::COLOR_SLOTS_MAX + 1,
        "the live dot plus one swatch per saved slot"
    );
}

#[test]
fn the_lane_verbs_stand_in_the_owners_order() {
    // night-cybermaster-5, the owner's sketch: every typed lane's
    // verb row reads add, del, save — arm, erase, commit — in the
    // singular the session lane always spelled (the color lane's
    // plural -colors retired with it); the keys lane keeps its own
    // pair, confirm then del.
    let (_, _, cells, _) = window_surface_centered(&window_view(), 1920, 1200);
    let row = |verbs: &[&str]| -> Vec<usize> {
        verbs
            .iter()
            .map(|word| {
                cells
                    .iter()
                    .position(|c| c.word == *word)
                    .unwrap_or_else(|| panic!("{word} rides the estate"))
            })
            .collect()
    };
    for verbs in [
        &["confirm", "del"][..],
        &["add-session", "del-session", "save-session"][..],
        &["add-color", "del-color", "save-color"][..],
    ] {
        let at = row(verbs);
        assert!(
            at.windows(2).all(|w| w[0] < w[1]),
            "the verbs stand in the owner's order {verbs:?}: {at:?}"
        );
        let same_row = at.windows(2).all(|w| {
            cells[w[0]].rect.1 == cells[w[1]].rect.1 && cells[w[0]].rect.0 < cells[w[1]].rect.0
        });
        assert!(
            same_row,
            "the verbs share one row, left to right: {verbs:?}"
        );
    }
    for retired in ["add-colors", "save-colors", "del-colors"] {
        assert!(
            !cells.iter().any(|c| c.word == retired),
            "the plural {retired} is retired"
        );
    }
}

#[test]
fn the_windows_labels_follow_the_owners_sketch() {
    // night-cybermaster-5: the owner's sketch of the oQs-control's
    // content, line for line — the shipped view's whole label
    // sequence (titles, guides, values, the gap lines), so a row
    // that moves, a guide that changes or a bar that returns fails
    // here by its own name. The cells carry their own pins (the
    // row-order pins, the verb order, the footer pair); this one
    // pins what stands BETWEEN them.
    let (panel, _, cells, labels) = window_surface_centered(&window_view(), 1920, 1200);
    let ceiling = window_rule_bars(panel)[0];
    let words: Vec<String> = labels
        .iter()
        .map(|l| {
            if l.rect == ceiling {
                "<ceiling>".to_string()
            } else if l.rule {
                "<rule>".to_string()
            } else {
                l.word.clone()
            }
        })
        .collect();
    let expected: [&str; 42] = [
        "zenictra oQs-control",
        "<ceiling>",
        "MAIN",
        "<rule>",
        "<rule>",
        "// click a key row, then confirm to save",
        "// click add-bubble+ if no key row exists",
        "list-bubble-keys: 4/50",
        "selected key: 1",
        "// virtual keyboard",
        "// type a new key e.g a for bubble number 1",
        "debug: none all fine",
        "<rule>",
        "session: zenictra",
        "// virtual keyboard",
        "// type the session name e.g pubg-1",
        "// click add-session first to type",
        "debug: none all fine",
        "<rule>",
        "ADVANCED",
        "<rule>",
        "color: #a855f7",
        "// virtual keyboard",
        "// type a color e.g #a855f7, then save-color",
        "// click add-color first to type",
        "// an unknown format is ignored (a warning)",
        "debug: none all fine",
        "button-style: oQs",
        "button-size: 48",
        "button-fade: 1.0",
        "theme: oQs",
        "bubble-animation: aurora-lift",
        "opening-cinematic: oQs",
        "<rule>",
        "MASTER",
        "<rule>",
        "autodetect-canvas-screen: 1920x1200",
        "oQs-ZADC engine tune: adaptive",
        "<rule>",
        "// click turn-off-zenictra for a rest",
        "v…",
        "by rezky_nightky (oxyzenQ)",
    ];
    assert_eq!(
        words.len(),
        expected.len(),
        "the shipped view carries the sketch's {} labels: {words:?}",
        expected.len()
    );
    for (got, want) in words.iter().zip(expected) {
        let alike = if want == "v…" {
            got.starts_with('v') && got.contains('(')
        } else {
            got == want
        };
        assert!(
            alike,
            "the sketch names {want:?}, the window paints {got:?}"
        );
    }
    // Every guide rides the BODY size tier: a guide worded past the
    // fixed width would step a tier down under the adaptive fit
    // (night-cafe-5's law, honest but uneven beside its siblings),
    // so the owner's guides are worded to fit — none steps down.
    let pill_scale = super::sheet_lines::pill_scale;
    for label in labels.iter().filter(|l| l.word.starts_with("//")) {
        assert_eq!(
            label.scale,
            pill_scale(),
            "the guide {:?} paints at the body tier",
            label.word
        );
    }
    // The cells around the labels: the two save rows lead, the two
    // verbs close, and no canvas pill rides anywhere.
    assert_eq!(cells[0].word, "save-setup");
    assert_eq!(cells[1].word, "setup-float-position");
    assert!(
        !cells.iter().any(|c| c.word.ends_with("x1200")),
        "no canvas pill"
    );
}

#[test]
fn the_first_content_row_clears_the_header_bar_like_any_seam() {
    // night-cybermaster-5, the owner's word: a gap must stand above
    // the MAIN title, and the one it had was too small. The
    // rendered window read the MAIN title glued to the header's
    // ceiling bar — the 3 px rule margin the whole distance — while
    // ADVANCED and MASTER stood clear under their own rules. The
    // content's lead (SHEET_CONTENT_LEAD) gives the first row the
    // SAME air a title keeps under a content seam: measured bar
    // bottom to title top, MAIN under the ceiling reads what
    // ADVANCED reads under the rule above it, and the lead is
    // exactly the air a content rule leaves under its bar.
    let (panel, _, cells, labels) = window_surface_centered(&window_view(), 1280, 720);
    let ceiling = window_rule_bars(panel)[0];
    let main = labels
        .iter()
        .find(|l| l.word == "MAIN")
        .expect("the MAIN title rides the shipped view");
    let under_header = main.rect.1 - (ceiling.1 + ceiling.3);
    // The first content rule under MAIN (the seam under the save
    // group): its slot carries the bar at the vertical center; the
    // row right under it — a cell or a label, whichever rides —
    // is the row that seam leads.
    let (_, cy, _, ch) = main.rect;
    let seam = labels
        .iter()
        .find(|l| l.rule && l.rect != ceiling && l.rect.1 >= cy + ch)
        .expect("a content rule rides under MAIN");
    let bar_bottom = seam.rect.1 + (seam.rect.3 + RULE_BAR_H) / 2;
    let next_row_top = cells
        .iter()
        .map(|c| c.rect.1)
        .chain(labels.iter().filter(|l| !l.rule).map(|l| l.rect.1))
        .filter(|top| *top >= seam.rect.1 + seam.rect.3)
        .min()
        .expect("a row rides under the seam");
    let under_seam = next_row_top - bar_bottom;
    assert_eq!(
        under_header, under_seam,
        "MAIN clears the header's bar by the air a row keeps under a seam"
    );
    assert_eq!(
        under_header,
        SHEET_RULE_MARGIN + SHEET_CONTENT_LEAD,
        "the lead plus the rule margin is the whole distance"
    );
    assert_eq!(
        SHEET_CONTENT_LEAD,
        (SHEET_ROW_H - RULE_BAR_H) / 2 + SHEET_GAP,
        "the lead is a rule row's own slack under its bar plus the row gap"
    );
}

#[test]
#[ignore = "the local visual preview lane — the oQs-control at four scroll depths to /tmp for the eye"]
fn oqs_control_window_preview() {
    // night-cybermaster-5: the revised window rendered whole, at
    // scroll zero, the middle, the ADVANCED group's own depth and
    // the scroll ceiling, for the eye that reads the gap lines
    // against the blackhole.
    let (w, h) = (1280, 800);
    let s = style();
    // The ADVANCED group brought to the first row's place: the
    // scroll that lands its title where MAIN stands at scroll zero.
    let advanced_scroll = {
        let view = window_view();
        let (_, _, _, labels) = window_surface(&view, w, h, (180, 60), 0);
        let title = labels
            .iter()
            .find(|l| l.word == "ADVANCED")
            .expect("the title rides");
        let (panel, ..) = window_surface(&view, w, h, (180, 60), 0);
        let (viewport_top, _) = window_viewport(panel);
        title.rect.1 - (viewport_top + SHEET_CONTENT_LEAD)
    };
    for (name, scroll) in [
        ("top", 0),
        ("middle", -2),
        ("advanced", advanced_scroll),
        ("bottom", -1),
    ] {
        let view = window_view();
        let max = window_scroll_max(&view, w, h);
        let scroll = match scroll {
            -1 => max,
            -2 => max / 2,
            other => other.min(max),
        };
        let mut pixels = vec![0xFF_00_00_00u32; (w * h) as usize];
        let mut chrome = chrome_window(view, (w - 70, 20));
        chrome.window_origin = (180, 60);
        chrome.window_scroll = scroll;
        render_scene(&mut pixels, w, h, &[], &[], None, None, &chrome, &s);
        let mut out = Vec::with_capacity((w * h * 3) as usize);
        for px in &pixels {
            out.push(((px >> 16) & 0xFF) as u8);
            out.push(((px >> 8) & 0xFF) as u8);
            out.push((px & 0xFF) as u8);
        }
        let mut ppm = format!("P6\n{w} {h}\n255\n").into_bytes();
        ppm.extend_from_slice(&out);
        std::fs::write(format!("/tmp/oqs_control_window_{name}.ppm"), ppm)
            .expect("the preview writes");
    }
}

#[test]
fn the_window_stands_open_at_boot() {
    // night-cybermaster-5, the owner's ask: when `zenictra on` runs,
    // the oQs-control window is already standing — no console click
    // needed. The boot state is a NAMED law (MenuState::BOOT), and
    // this row pins it: the constructor's word cannot drift to
    // Closed without this row reading red. The law's seat readings
    // ride the Proof lane — pr_window and pr_edit each open their
    // session and read the panel's paint before any click, then
    // fold it on the console's own click (the door toggles).
    assert_eq!(
        MenuState::BOOT,
        MenuState::Window,
        "the boot state is the standing window"
    );
    // The closed state stays a legal state (the fold's target), and
    // the door's toggle law is unchanged: the console's click and a
    // mode flip's settle are the only folds.
    assert_ne!(MenuState::Closed, MenuState::BOOT, "the fold still folds");
}
