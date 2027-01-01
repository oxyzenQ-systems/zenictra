// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The scene lane's tests, part seven: the night-cybercryo-21 opening estate - the fade's bubble-only scope and the oQs-laser opening's clock, paint and row.

use super::testkit::{canvas, chrome_window, style, window_view};
use super::*;
use crate::keys::Key;

#[test]
#[cfg_attr(
    miri,
    ignore = "the fade walk renders the whole bubble estate at every fade step under the interpreter - measured past 10 min on the CI evening fleet (night-caffeine-5's run, the seat's first test, zero completions before the wall) while its native lane runs the same assertions in under a second - the estate pin's own precedent: the named-ignore carries its measured price, the native lanes own the pin"
)]
fn the_fade_row_fades_the_bubbles_alone() {
    // night-cybercryo-21, the owner's new rule: the fade is a
    // BUBBLE property. At the 0.3 floor the bubble's ink rides the
    // fade, while the oQs-control console and the floating window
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
    // The window's rim: FULL opacity whatever the fade reads — the
    // fade never reaches the panel (the rim's left band, a gap row
    // below the grip); its shade is the ambient one (night-cafe-1).
    let rim = pixels[((panel.1 + 38) * w + panel.0 - 1) as usize];
    assert_eq!(
        rim >> 24,
        0xFF,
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
        cells.iter().any(|c| c.word == "oqs-laser" && c.active),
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
