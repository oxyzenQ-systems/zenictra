// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The scene lane's tests, part seven: the night-cybercryo-21 estate - the fade's bubble-only scope, the oQs-laser opening's clock and paint, and the three typed lanes' arm / judge / commit flow.

use super::kbd_block::{KEYBOARD_DIGITS, kbd_cells_and_cap};
use super::testkit::{canvas, chrome_window, style, window_view};
use super::*;
use crate::keys::Key;

#[test]
fn the_fade_row_fades_the_bubbles_alone() {
    // night-cybercryo-21, the owner's new rule: the fade is a
    // BUBBLE property. At the 0.3 floor the bubble's ink rides the
    // fade, while the set-master console and the floating window
    // (its rim, its scrim, its cells) paint at FULL opacity — the
    // controls that tune the world never dim with it.
    let (mut pixels, w, h) = canvas();
    let mut s = style();
    s.opacity = 0.3;
    let bubble = crate::config::Bubble {
        key: Key::Char('a'),
        x: 200,
        y: 200,
        inject: crate::config::default_inject_for(Key::Char('a')),
    };
    let view = window_view();
    let (panel, _, _, _) = window_surface_centered(&view, w, h);
    let mut chrome = chrome_window(view, console_home(w, s.size));
    chrome.window_origin = (panel.0, panel.1);
    render_scene(
        &mut pixels,
        w,
        h,
        std::slice::from_ref(&bubble),
        &[],
        None,
        None,
        &chrome,
        &s,
    );
    // The bubble: its box's fill carries the fade (the gradient's
    // start lerped down its own rows, premultiplied at 0.3).
    let faded = (bubble.y..bubble.y + s.size)
        .flat_map(|py| (bubble.x..bubble.x + s.size).map(move |px| (py, px)))
        .filter(|&(py, px)| {
            let pixel = pixels[(py * w + px) as usize];
            pixel != 0 && pixel != premultiplied(WHITE, s.opacity)
        })
        .count();
    assert!(faded > 100, "the bubble paints its faded fill ({faded} px)");
    // Every bubble pixel rides the fade: none paints at full alpha
    // (the canvas's own opaque-black sentinel is the one exception
    // the probe skips — it is the clear color, not ink).
    let buf: &[u32] = &pixels;
    let full = (bubble.y..bubble.y + s.size)
        .flat_map(|py| (bubble.x..bubble.x + s.size).map(move |px| (py, px)))
        .filter(|&(py, px)| {
            let pixel = buf[(py * w + px) as usize];
            pixel != 0 && pixel != 0xFF_00_00_00 && pixel >> 24 == 0xFF
        })
        .count();
    assert_eq!(full, 0, "no bubble pixel rides full alpha at the 0.3 fade");
    // The window's rim: the constant grey at FULL opacity — the
    // fade never reaches the panel (the rim's left band, a gap row
    // below the grip).
    let rim = pixels[((panel.1 + 38) * w + panel.0 - 1) as usize];
    assert_eq!(
        rim,
        premultiplied(WINDOW_BORDER_GREY, 1.0),
        "the window's rim ignores the fade row (night-cybercryo-21): got {rim:#010x} panel {panel:?}"
    );
    // The console: the oQs face's ink at FULL opacity.
    let (cx, cy) = console_home(w, s.size);
    let console_ink = (0..s.size)
        .flat_map(|ly| (0..s.size).map(move |lx| (ly, lx)))
        .filter(|&(ly, lx)| {
            pixels[((cy + ly) * w + cx + lx) as usize] == premultiplied(LETTER_INK, 1.0)
        })
        .count();
    assert!(
        console_ink > 5,
        "the console's ink paints at full opacity ({console_ink} px)"
    );
}

#[test]
fn the_oqs_laser_clock_drops_then_hands_the_word_its_own_clock() {
    // night-cybercryo-21: the beam's head starts at the top row,
    // lands on the bottom row at the drop's end and parks there;
    // the body holds its alpha through the drop and dims to
    // nothing over the afterglow; the whole opening is the drop
    // plus the brand flash's own timeline.
    let (h, _) = (720, 1280);
    let (head0, body0, head_alpha0) = laser_shape(0, h);
    assert_eq!(head0, 0, "the beam starts at the canvas's top");
    assert!(
        body0 > 0.3 && head_alpha0 > body0,
        "the head outshines the body"
    );
    let (mid, _, _) = laser_shape(LASER_DROP_MS / 2, h);
    assert!(
        mid > 0 && mid < h / 2,
        "the ease-in drop covers under half its travel at half its time ({mid})"
    );
    let (landed, body_landed, _) = laser_shape(LASER_DROP_MS, h);
    assert_eq!(landed, h, "the beam lands on the bottom row");
    assert!(
        body_landed > 0.3,
        "the landed beam still stands at full body alpha"
    );
    let (parked, body_after, head_after) = laser_shape(LASER_DROP_MS + LASER_AFTERGLOW_MS, h);
    assert_eq!(parked, h, "the head parks on the bottom row");
    assert_eq!(
        (body_after, head_after),
        (0.0, 0.0),
        "the afterglow spends itself"
    );
    assert_eq!(
        brand_total_ms(true),
        LASER_DROP_MS + BRAND_TOTAL_MS,
        "the laser opening is the drop plus the word's timeline"
    );
    assert_eq!(
        brand_total_ms(false),
        BRAND_TOTAL_MS,
        "the plain oQs total stands"
    );
}

#[test]
fn the_oqs_laser_paints_the_beam_before_the_word() {
    // night-cybercryo-21: the beam owns the canvas's center column
    // while it drops and the word paints NOTHING before the
    // landing; once the beam has landed the word flashes in on its
    // own clock and the beam fades out beside it.
    let (mut pixels, w, h) = canvas();
    let s = style();
    let mut chrome = chrome_window(window_view(), console_home(w, s.size));
    chrome.window = None;
    chrome.brand_laser = true;
    let cx = w / 2;
    // Mid-drop: the center column carries the beam's violet above
    // the head, and no ink stands off the beam (no word yet).
    chrome.brand = Some(LASER_DROP_MS / 2);
    render_scene(&mut pixels, w, h, &[], &[], None, None, &chrome, &s);
    let (head, body, _) = laser_shape(LASER_DROP_MS / 2, h);
    assert_eq!(
        pixels[cx as usize],
        premultiplied(LASER_PURPLE, body),
        "the beam's body paints at the top of the center column"
    );
    let off_beam = (0..h)
        .flat_map(|py| (0..w).map(move |px| (py, px)))
        .filter(|&(py, px)| {
            (px - cx).abs() > 2
                && pixels[(py * w + px) as usize] != 0
                && pixels[(py * w + px) as usize] != 0xFF_00_00_00
        })
        .count();
    assert_eq!(off_beam, 0, "no word paints before the beam lands");
    // Landed, the word flashed in: ink stands off the beam (the
    // word's own glyphs), and the beam's landed column still holds
    // its afterglow at the very first landed frame.
    chrome.brand = Some(LASER_DROP_MS + BRAND_FLASH_MS);
    render_scene(&mut pixels, w, h, &[], &[], None, None, &chrome, &s);
    let off_beam = (0..h)
        .flat_map(|py| (0..w).map(move |px| (py, px)))
        .filter(|&(py, px)| (px - cx).abs() > 2 && pixels[(py * w + px) as usize] != 0)
        .count();
    assert!(
        off_beam > 100,
        "the word paints once the beam has landed ({off_beam} px)"
    );
    let _ = head;
    // The settings door: the spelling parses, spells back, lands
    // its own banner, and rides the opening row between the oQs
    // and the heritage birth.
    use crate::settings::AdcOpening;
    assert_eq!(AdcOpening::parse("oqs-laser"), Ok(AdcOpening::OQsLaser));
    assert_eq!(AdcOpening::OQsLaser.as_str(), "oqs-laser");
    assert_eq!(
        AdcOpening::ALL,
        [
            AdcOpening::OQs,
            AdcOpening::OQsLaser,
            AdcOpening::BlackholeBirth
        ]
    );
    assert_eq!(
        AdcOpening::OQsLaser.landing_line(),
        "the oQs laser landed — the world stands"
    );
    let refusal = AdcOpening::parse("laser").expect_err("the unknown spelling refuses");
    assert!(
        refusal.contains("oqs-laser"),
        "the refusal names the door: {refusal}"
    );
}

#[test]
fn the_opening_row_carries_the_laser_door_between_its_siblings() {
    // night-cybercryo-21: the window's opening row carries the
    // laser door spelled `oqs-laser`, standing between the plain oQs
    // and the heritage birth (the sheet row's own order), and the
    // [active] mark follows a saved laser choice.
    let (_, _, cells, _) = window_surface_centered(&window_view(), 1920, 1200);
    let oqs = cells
        .iter()
        .position(|c| c.action == SheetAction::SetOpening(crate::settings::AdcOpening::OQs))
        .expect("the oQs door");
    let laser = cells
        .iter()
        .position(|c| c.action == SheetAction::SetOpening(crate::settings::AdcOpening::OQsLaser))
        .expect("the laser door");
    let birth = cells
        .iter()
        .position(|c| {
            c.action == SheetAction::SetOpening(crate::settings::AdcOpening::BlackholeBirth)
        })
        .expect("the birth door");
    assert_eq!(
        cells[laser].word, "oqs-laser",
        "the door spells its file word"
    );
    assert!(
        oqs < laser && laser < birth,
        "the row's order: oQs, laser, birth"
    );
    let mut saved = window_view();
    saved.opening = crate::settings::AdcOpening::OQsLaser;
    let (_, _, cells, _) = window_surface_centered(&saved, 1920, 1200);
    assert!(
        cells.iter().any(|c| c.word == "oqs-laser [active]"),
        "the active mark follows the saved laser choice"
    );
}

#[test]
#[ignore = "the local visual preview lane — the oQs laser's frames to /tmp for the eye"]
fn oqs_laser_visual_preview() {
    // night-cybercryo-21's local check: the laser opening's own
    // frames — the beam mid-drop, landed with the word flashing
    // in, the word at full hold, and the standing world — as one
    // contact sheet for the eye (the birth preview's own shape).
    let (w, h) = (480, 320);
    let bubbles = [
        crate::config::Bubble {
            key: Key::Char('a'),
            x: 60,
            y: 250,
            inject: crate::config::default_inject_for(Key::Char('a')),
        },
        crate::config::Bubble {
            key: Key::Char('b'),
            x: 130,
            y: 250,
            inject: crate::config::default_inject_for(Key::Char('b')),
        },
    ];
    let s = style();
    let frames = [
        LASER_DROP_MS / 2,
        LASER_DROP_MS + BRAND_FLASH_MS,
        LASER_DROP_MS + BRAND_HOLD_UNTIL_MS,
        brand_total_ms(true) + 50,
    ];
    let sheet_w = w * 2;
    let sheet_h = h * 2;
    let mut sheet = vec![0xFF_00_00_00u32; (sheet_w * sheet_h) as usize];
    for (i, elapsed) in frames.iter().enumerate() {
        let mut frame = vec![0xFF_00_00_00u32; (w * h) as usize];
        let mut chrome = chrome_window(window_view(), console_home(w, s.size));
        chrome.window = None;
        chrome.brand_laser = true;
        if i + 1 < frames.len() {
            chrome.brand = Some(*elapsed);
        }
        render_scene(&mut frame, w, h, &bubbles, &[], None, None, &chrome, &s);
        let (fx, fy) = ((i % 2) as i32 * w, (i / 2) as i32 * h);
        for py in 0..h {
            for px in 0..w {
                sheet[((fy + py) * sheet_w + fx + px) as usize] = frame[(py * w + px) as usize];
            }
        }
    }
    let mut out = Vec::with_capacity((sheet_w * sheet_h * 3) as usize);
    for px in &sheet {
        out.push(((px >> 16) & 0xFF) as u8);
        out.push(((px >> 8) & 0xFF) as u8);
        out.push((px & 0xFF) as u8);
    }
    let mut ppm = format!("P6\n{sheet_w} {sheet_h}\n255\n").into_bytes();
    ppm.extend_from_slice(&out);
    std::fs::write("/tmp/oqs_laser_preview.ppm", ppm).expect("the sheet writes");
}

#[test]
fn the_keys_grid_carries_the_arrows_and_the_strict_filter_holds() {
    // night-cybercryo-21: the keys lane's grid carries the four
    // arrow words as cells (the owner's "jangan lupa arrow left,
    // up, down, right"), each pressing its whole word; the STRICT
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
    assert!(cells.contains(&' '), "the space cell rides the keys lane");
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
        row_words(&lone, &["del-session", "del-colors"]),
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
        row_words(&color_typed, &["save-colors", "del-colors"]),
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
    views.push((keys, "# virtual keyboard"));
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
    views.push((color, "color: #a855f7 (default, never removed)"));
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
fn the_live_color_dot_wears_its_center_dot() {
    // night-cybercryo-21: the live color's mini box paints a center
    // dot like the active swatch (the owner's "isinya cuma dots di
    // center"), its fill the live color whatever it stands at.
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
