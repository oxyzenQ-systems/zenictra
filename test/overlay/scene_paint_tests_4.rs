// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The paint lane's pins, part four of five: the birth walk and the visual evidence - the oQs preview, the five phases, the stagger, the dot and the thrice breath, the fade-not-burst, the eased emergence, the warp, the seed, the emergence paint, the standing world, the birth preview and the render bench.

//! A pure move at the #[test] boundaries (night-cybercryo-9, the 600-LOC law): every test byte-identical, the wiring in scene.rs names the five parts, and the shared ink counter lives in the testkit.

use super::testkit::{canvas, chrome_window, style, window_view};
use super::*;
use crate::keys::Key;
#[test]
#[ignore = "the local visual preview lane — the oQs face's estate to /tmp for the eye"]
fn oqs_visual_preview() {
    // night-cybergym-8's local check: the oQs face across the whole
    // estate (the bubbles' cut letters, the window's two-tier
    // hierarchy, the strip) rendered to one PPM for the eye.
    let (w, h) = (1280, 800);
    let mut pixels = vec![0xFF_00_00_00u32; (w * h) as usize];
    let s = testkit::style();
    let view = testkit::window_view();
    let mut chrome = testkit::chrome_window(view.clone(), (w - 70, 20));
    chrome.window_origin = (180, 60);
    let bubbles = [
        testkit::bubble(Key::Char('a'), 80, 700),
        testkit::bubble(Key::Char('b'), 150, 700),
        testkit::bubble(Key::Char('g'), 220, 700),
        testkit::bubble(Key::Char('m'), 290, 700),
        testkit::bubble(Key::Char('z'), 360, 700),
        testkit::bubble(Key::Char('1'), 430, 700),
        testkit::bubble(Key::Char('7'), 500, 700),
        testkit::bubble(Key::Char('0'), 570, 700),
    ];
    render_scene(&mut pixels, w, h, &bubbles, &[], None, None, &chrome, &s);
    // PPM (P6) out — the eye's own format.
    let mut out = Vec::with_capacity((w * h * 3) as usize);
    for px in &pixels {
        out.push(((px >> 16) & 0xFF) as u8);
        out.push(((px >> 8) & 0xFF) as u8);
        out.push((px & 0xFF) as u8);
    }
    let path = "/tmp/oqs_preview.ppm";
    let mut ppm = format!("P6\n{w} {h}\n255\n").into_bytes();
    ppm.extend_from_slice(&out);
    std::fs::write(path, ppm).expect("the preview writes");
}
#[test]
fn the_birth_phase_walks_its_five_phases_in_order() {
    // The owner's vision as a clock: the dot (seed, grow), the
    // blinking, the collapse-fade, the emergence, then the world
    // standing. The boundaries belong to the NEXT phase.
    let base = BIRTH_SEED_MS + BIRTH_GROW_MS + BIRTH_BLINK_MS;
    assert_eq!(birth_phase(0, 4), BirthPhase::Seed);
    assert_eq!(birth_phase(BIRTH_SEED_MS - 1, 4), BirthPhase::Seed);
    assert_eq!(birth_phase(BIRTH_SEED_MS, 4), BirthPhase::Grow);
    assert_eq!(
        birth_phase(BIRTH_SEED_MS + BIRTH_GROW_MS - 1, 4),
        BirthPhase::Grow
    );
    assert_eq!(birth_phase(base - 1, 4), BirthPhase::Blink);
    assert_eq!(birth_phase(base, 4), BirthPhase::Collapse);
    assert_eq!(
        birth_phase(base + BIRTH_COLLAPSE_MS - 1, 4),
        BirthPhase::Collapse
    );
    assert_eq!(birth_phase(base + BIRTH_COLLAPSE_MS, 4), BirthPhase::Emerge);
    // The emergence ends at the LAST bubble's stagger — the total.
    let total = birth_total_ms(4);
    assert_eq!(birth_phase(total - 1, 4), BirthPhase::Emerge);
    assert_eq!(birth_phase(total, 4), BirthPhase::Done);
    assert_eq!(birth_phase(total + 5_000, 4), BirthPhase::Done);
}

#[test]
fn the_birth_total_carries_the_last_bubbles_stagger() {
    // The Done boundary is the LAST bubble's own arrival — the
    // stagger is a cascade, not a constant tail.
    assert_eq!(
        birth_total_ms(4),
        BIRTH_SEED_MS
            + BIRTH_GROW_MS
            + BIRTH_BLINK_MS
            + BIRTH_COLLAPSE_MS
            + BIRTH_EMERGE_MS
            + BIRTH_STAGGER_MS * 4
    );
    assert_eq!(
        birth_total_ms(0) + BIRTH_STAGGER_MS,
        birth_total_ms(1),
        "one more bubble extends the sequence by one stagger"
    );
}

#[test]
fn the_birth_dot_grows_from_a_point_and_the_blink_breathes_thrice() {
    // The dot: nothing at 0, a fifth at the seed's end, full at the
    // grow's end — a POINT the eye meets before the mass.
    assert_eq!(birth_dot_growth(0), 0.0);
    assert!((birth_dot_growth(BIRTH_SEED_MS) - 0.2).abs() < 1e-9);
    assert!((birth_dot_growth(BIRTH_SEED_MS + BIRTH_GROW_MS) - 1.0).abs() < 1e-9);
    // Monotonic through the growth.
    let mut prev = -1.0;
    for t in 0..(BIRTH_SEED_MS + BIRTH_GROW_MS) {
        let g = birth_dot_growth(t);
        assert!(g >= prev, "the dot only grows (t={t})");
        prev = g;
    }
    // The blink: exactly three breaths inside its window — the
    // alpha dips below its start value three times (a trough per
    // breath), and it never leaves the phase's band.
    let start = BIRTH_SEED_MS + BIRTH_GROW_MS;
    let mut troughs = 0;
    let mut was_rising = true;
    let mut prev_a = birth_blink_alpha(start);
    for t in start..start + BIRTH_BLINK_MS {
        let a = birth_blink_alpha(t);
        if a < prev_a {
            was_rising = false;
        } else if !was_rising && a >= prev_a {
            troughs += 1;
            was_rising = true;
        }
        prev_a = a;
        assert!(
            (0.7..=1.0).contains(&a),
            "the blink never loses the dot (t={t})"
        );
    }
    assert_eq!(troughs, 3, "three blinks, the owner's word");
}

#[test]
fn the_birth_collapse_is_a_fade_not_a_burst() {
    // "the burst is a collapse fade, not a destruction": the dot's
    // radius implodes to nothing, its alpha fades to nothing, and
    // the ONLY thing that grows is the shock ring — the expansion
    // the collapse sends out.
    let (r0, a0, ring0) = birth_collapse_shape(0.0);
    assert_eq!((r0, a0, ring0), (1.0, 1.0, 0.0));
    let (r1, a1, ring1) = birth_collapse_shape(1.0);
    assert_eq!((r1, a1, ring1), (0.0, 0.0, 1.0));
    // The monotonic laws through the phase.
    let mut prev_r = 2.0;
    let mut prev_a = 2.0;
    let mut prev_ring = -1.0;
    for i in 0..=20 {
        let t = f64::from(i) / 20.0;
        let (r, a, ring) = birth_collapse_shape(t);
        assert!(r <= prev_r, "the dot only implodes");
        assert!(a <= prev_a, "the dot only fades");
        assert!(ring >= prev_ring, "the ring only expands");
        prev_r = r;
        prev_a = a;
        prev_ring = ring;
    }
}

#[test]
fn the_birth_emergence_drifts_eased_and_fades_in() {
    let base = BIRTH_SEED_MS + BIRTH_GROW_MS + BIRTH_BLINK_MS + BIRTH_COLLAPSE_MS;
    // Before its stagger: nothing (a bubble that has not begun).
    assert_eq!(birth_emerge(base, 2), (0.0, 0.0));
    // At its own window's end: home, fully opaque.
    let end = base + BIRTH_STAGGER_MS * 2 + BIRTH_EMERGE_MS;
    assert_eq!(birth_emerge(end, 2), (1.0, 1.0));
    // The cascade: a later bubble starts later.
    assert_ne!(birth_emerge(base + 1, 0), birth_emerge(base + 1, 1));
    // The alpha completes at 40% of the travel — opaque while the
    // slow settle still runs.
    let (t40, a40) = birth_emerge(base + BIRTH_EMERGE_MS * 4 / 10, 0);
    assert!((a40 - 1.0).abs() < 1e-9, "opaque at 40%: {a40}");
    assert!(t40 < 1.0, "the drift still settles after the fade-in");
}

#[test]
fn the_birth_warp_travels_from_the_center_to_the_home() {
    // The emergence's math: at travel 0 the paint lands AT the
    // canvas's center, at travel 1 at the home box, exactly.
    let bubble = testkit::bubble(Key::Char('a'), 100, 200);
    let (dx, dy, alpha) = birth_warp(1920, 1200, &bubble, 48, 0.0, 0.5);
    let (home_cx, home_cy) = (100 + 48 / 2, 200 + 48 / 2);
    assert_eq!(
        (dx, dy),
        (960 - home_cx, 600 - home_cy),
        "travel 0 = the center"
    );
    assert_eq!(alpha, 0.5, "the fade multiplier rides");
    let (dx, dy, alpha) = birth_warp(1920, 1200, &bubble, 48, 1.0, 1.0);
    assert_eq!((dx, dy, alpha), (0, 0, 1.0), "travel 1 = home, fully lit");
}

#[test]
fn the_birth_seed_hides_the_world_and_paints_the_dot_alone() {
    // At the sequence's start, the world does not exist: NO bubble
    // ink anywhere, and the dot rides the canvas's exact center.
    // A 256 px canvas keeps the dot's band clear of the home box.
    let (w, h) = (256, 256);
    let mut pixels = vec![0xFF_00_00_00u32; (w * h) as usize];
    let bubbles = [testkit::bubble(Key::Char('a'), 10, 10)];
    let s = testkit::style();
    let mut chrome = testkit::chrome((1000, 1000));
    // Mid-seed: the dot exists (at 0 ms it is nothing — the point
    // the ease starts from).
    chrome.birth = Some(BIRTH_SEED_MS / 2);
    render_scene(&mut pixels, w, h, &bubbles, &[], None, None, &chrome, &s);
    let full = premultiplied(s.gradient_start, s.opacity);
    // The bubble's home box carries no ink.
    for py in 10..58 {
        for px in 10..58 {
            assert_ne!(
                pixels[(py * w + px) as usize],
                full,
                "the seed paints no bubble at its home"
            );
        }
    }
    // The center carries the dot's ink — a growing point inside a
    // modest center band (the dot's radius at mid-seed: the full
    // radius is clamped to 56, the growth ~0.175, so r ~ 10 px).
    let center_ink = (116..140)
        .flat_map(|py| (116..140).map(move |px| (py, px)))
        .filter(|&(py, px)| pixels[(py * w + px) as usize] != 0xFF_00_00_00)
        .count();
    assert!(
        center_ink > 20,
        "the dot paints at the center ({center_ink} px)"
    );
}

#[test]
fn the_birth_emergence_paints_between_the_center_and_the_home() {
    // Mid-emergence: the bubble's ink rides BETWEEN the canvas's
    // center and its home — the elegant drift the owner asked for.
    // A wide canvas, so the 48 px box's home and its mid-drift
    // paint place never overlap.
    let (w, h) = (320, 320);
    let mut pixels = vec![0xFF_00_00_00u32; (w * h) as usize];
    let bubbles = [testkit::bubble(Key::Char('a'), 10, 10)];
    let s = testkit::style();
    let mut chrome = testkit::chrome((1000, 1000));
    // The base end + a tenth of the travel: ease_out_cubic(0.1) =
    // 1 - 0.9^3 = 0.271 of the way home — the early, fast drift.
    chrome.birth = Some(
        BIRTH_SEED_MS + BIRTH_GROW_MS + BIRTH_BLINK_MS + BIRTH_COLLAPSE_MS + BIRTH_EMERGE_MS / 10,
    );
    render_scene(&mut pixels, w, h, &bubbles, &[], None, None, &chrome, &s);
    let (travel, alpha) = birth_emerge(chrome.birth.expect("the clock"), 0);
    let (dx, dy, _) = birth_warp(w, h, &bubbles[0], s.size, travel, alpha);
    let ink_at = |x0: i32, y0: i32| {
        (y0..y0 + 48)
            .flat_map(|py| (x0..x0 + 48).map(move |px| (py, px)))
            .filter(|&(py, px)| pixels[(py * w + px) as usize] != 0xFF_00_00_00)
            .count()
    };
    assert_eq!(ink_at(10, 10), 0, "the home box is empty mid-drift");
    let drift_ink = ink_at(10 + dx, 10 + dy);
    assert!(
        drift_ink > 0,
        "the bubble rides the drift box ({drift_ink} px)"
    );
    assert!(
        10 + dx > 58 || 10 + dy > 58,
        "the drift box sits clear of the home box"
    );
}

#[test]
fn the_birth_done_paints_the_world_standing() {
    // Past the total, the Chrome's birth clock paints exactly the
    // standing world — the same ink the None clock paints.
    let (mut pixels, w, h) = (vec![0xFF_00_00_00u32; (128 * 128) as usize], 128, 128);
    let bubbles = [testkit::bubble(Key::Char('a'), 10, 10)];
    let s = testkit::style();
    let mut chrome = testkit::chrome((1000, 1000));
    chrome.birth = Some(birth_total_ms(1) + 1);
    render_scene(&mut pixels, w, h, &bubbles, &[], None, None, &chrome, &s);
    let standing_ink = (10..58)
        .flat_map(|py| (10..58).map(move |px| (py, px)))
        .filter(|&(py, px)| pixels[(py * w + px) as usize] != 0xFF_00_00_00)
        .count();
    assert!(standing_ink > 100, "the world stands at Done");
    // And byte-for-byte the None clock's frame.
    let (mut none_pixels, _, _) = (vec![0xFF_00_00_00u32; (128 * 128) as usize], 128, 128);
    let mut none_chrome = testkit::chrome((1000, 1000));
    none_chrome.birth = None;
    render_scene(
        &mut none_pixels,
        w,
        h,
        &bubbles,
        &[],
        None,
        None,
        &none_chrome,
        &s,
    );
    assert_eq!(
        pixels, none_pixels,
        "Done == the standing world, byte for byte"
    );
}

#[test]
#[ignore = "the local visual preview lane — the birth's frames to /tmp for the eye"]
fn birth_visual_preview() {
    // night-cybergym-8's local check: the black-hole birth's own
    // frames — seed, grow, blink, collapse, mid-emergence, and the
    // standing world — as one contact sheet for the eye.
    let (w, h) = (480, 320);
    let bubbles = [
        testkit::bubble(Key::Char('a'), 60, 250),
        testkit::bubble(Key::Char('b'), 130, 250),
        testkit::bubble(Key::Char('z'), 200, 250),
        testkit::bubble(Key::Char('g'), 270, 250),
        testkit::bubble(Key::Char('m'), 340, 250),
    ];
    let s = testkit::style();
    // The sheet samples the clock at its own midpoints, DERIVED
    // from the phase constants. The literals this lane carried
    // still read the pre-tightening timeline (250/600/750/450/
    // 1100 ms), so the budget law's retune silently orphaned them:
    // no frame landed inside the collapse (the ring the owner
    // named never made the sheet) and the standing world rode
    // twice. Derived midpoints can never desync from a retune.
    let after_grow = BIRTH_SEED_MS + BIRTH_GROW_MS;
    let after_blink = after_grow + BIRTH_BLINK_MS;
    let after_collapse = after_blink + BIRTH_COLLAPSE_MS;
    let frames = [
        BIRTH_SEED_MS / 2,                        // mid-seed: the point
        after_grow - BIRTH_GROW_MS / 2,           // mid-grow: the swelling
        after_blink - BIRTH_BLINK_MS / 2,         // mid-blink: the pulsing mass
        after_collapse - BIRTH_COLLAPSE_MS / 2,   // mid-collapse: the implosion + ring
        after_collapse + BIRTH_EMERGE_MS * 3 / 5, // mid-emergence: the drift
        birth_total_ms(5) + 50,                   // done: the world standing
    ];
    let sheet_w = w * 3;
    let sheet_h = h * 2;
    let mut sheet = vec![0xFF_00_00_00u32; (sheet_w * sheet_h) as usize];
    for (i, elapsed) in frames.iter().enumerate() {
        let mut frame = vec![0xFF_00_00_00u32; (w * h) as usize];
        let mut chrome = testkit::chrome((w - 70, 20));
        chrome.birth = Some(*elapsed);
        render_scene(&mut frame, w, h, &bubbles, &[], None, None, &chrome, &s);
        let (fx, fy) = ((i % 3) as i32 * w, (i / 3) as i32 * h);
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
    std::fs::write("/tmp/birth_preview.ppm", ppm).expect("the sheet writes");
}

#[test]
#[ignore = "the local render bench — 10 s of whole-scene repaints, the numbers for the audit"]
fn render_bench() {
    // night-cybergym-8's local A/B lane: the CI batteries are
    // hardware-gated; what the sandbox CAN prove honestly is the
    // pure render path itself — whole-scene repaints at the
    // owner's own canvas (1920x1200), the same six-bubble estate
    // plus the open oQs-control window the live session carries.
    // Frames counted over a fixed 10 s budget: the steady-state
    // ms/frame (the FPS proxy) and the frame's visual metrics
    // (ink density, distinct colors — the entropy proxy).
    let (w, h) = (1920, 1200);
    let mut pixels = vec![0xFF_00_00_00u32; (w * h) as usize];
    let bubbles = [
        testkit::bubble(Key::Char('a'), 518, 1006),
        testkit::bubble(Key::Char('b'), 630, 795),
        testkit::bubble(Key::Char('c'), 499, 587),
        testkit::bubble(Key::Char('d'), 715, 479),
        testkit::bubble(Key::Char('e'), 1037, 994),
        testkit::bubble(Key::Char('f'), 950, 794),
    ];
    let s = testkit::style();
    let mut chrome = testkit::chrome_window(testkit::window_view(), (w - 70, 20));
    let mut frames = 0u64;
    let start = std::time::Instant::now();
    while start.elapsed().as_secs() < 10 {
        render_scene(&mut pixels, w, h, &bubbles, &[], None, None, &chrome, &s);
        frames += 1;
        // The live cadence the loop rides: mutate the press set
        // every frame so nothing optimizes into a no-op.
        if frames.is_multiple_of(2) {
            chrome.window_scroll = (chrome.window_scroll + 1) % 64;
        }
    }
    let span = start.elapsed();
    // The visual metrics on the last frame.
    let ink = pixels.iter().filter(|p| **p != 0xFF_00_00_00).count() as f64;
    let density = ink / (w as f64 * h as f64);
    let mut palette = std::collections::HashSet::new();
    palette.extend(pixels.iter().copied());
    println!(
        "bench: {frames} frames in {span:?} ({:.2} ms/frame, ~{:.0} fps ceiling), \
         ink density {:.5}, distinct colors {}",
        span.as_secs_f64() * 1000.0 / frames as f64,
        frames as f64 / span.as_secs_f64(),
        density,
        palette.len()
    );
}

#[test]
#[cfg_attr(
    miri,
    ignore = "the close ramp walks the whole window render at every fade step under the interpreter - measured past 8.5 min on the CI evening fleet (night-caffeine-5's run, the seat's grind from the last ok to the wall) while its native lane runs the same assertions in under a second - the estate pin's own precedent: the named-ignore carries its measured price, the native lanes own the pin"
)]
fn the_window_close_fades_its_ink_and_folds_at_the_bound() {
    // night-cybergym-12, the consistency law: the close row fades
    // the floating window out — the same elegant ramp the layer
    // rides on turn-off — instead of the old instant fold. The
    // alpha law is pure: 1.0 at the press, 0.0 at the bound,
    // monotonic between (an ease-out, never a snap).
    assert_eq!(window_fade_alpha(0), 1.0, "the press frame is full");
    assert_eq!(window_fade_alpha(WINDOW_FADE_MS), 0.0, "the bound folds");
    let mut previous = 1.0;
    for ms in [0, 30, 60, 90, 120, 150, 180] {
        let alpha = window_fade_alpha(ms);
        assert!(
            alpha <= previous,
            "the ramp never rises ({alpha} at {ms} ms, was {previous})"
        );
        previous = alpha;
    }
    assert!(
        window_fade_alpha(WINDOW_FADE_MS / 2) < 0.5,
        "the ease-out front-loads the fade"
    );

    // The paint law: the whole panel — its black scrim, its rim,
    // every row's ink — eases out together, and at the bound the
    // panel writes NOTHING (a fully faded frame is transparent,
    // never a ghost). The scrim's own alpha byte is the measure:
    // the panel's inner corner is the black panel box itself, clear
    // of every row's ink.
    let (w, h) = {
        let c = canvas();
        (c.1, c.2)
    };
    let s = style();
    let view = window_view();
    let (panel, _, _, _) = window_surface_centered(&view, w, h);
    let scrim_alpha = |closing: Option<u64>| {
        let mut pixels = vec![0x00_00_00_00u32; (w * h) as usize];
        let mut chrome = chrome_window(view.clone(), console_home(w, s.size));
        chrome.window_origin = (panel.0, panel.1);
        chrome.window_closing_ms = closing;
        render_scene(&mut pixels, w, h, &[], &[], None, None, &chrome, &s);
        let corner = (panel.1 + 3) * w + panel.0 + 3;
        pixels[corner as usize] >> 24
    };
    let full = scrim_alpha(None);
    let mid = scrim_alpha(Some(WINDOW_FADE_MS / 2));
    let bound = scrim_alpha(Some(WINDOW_FADE_MS));
    // The corner rides the panel box's own rounding (an honest
    // partial coverage even at full opacity) — the law is the RAMP:
    // the mid frame carries a real partial alpha under the standing
    // one, and the bound carries nothing.
    assert!(
        full > 0x80,
        "the standing panel paints its scrim ({full:#x})"
    );
    assert!(
        mid > 0 && mid < full,
        "the mid fade carries a real partial alpha ({mid:#x} under {full:#x})"
    );
    assert_eq!(bound, 0, "the bound paints nothing — the fold is clean");
}

#[test]
fn the_touch_lane_adopts_the_first_finger_and_keeps_it() {
    // night-cybergym-12, the Wayland touch lever: the overlay answers
    // wl_touch natively — the FIRST finger on it is adopted and drives
    // the press/release/motion lanes the mouse drives; a second finger
    // while the first stands never steals the lane (one overlay, one
    // live pointer); the adopted finger's lift frees it.
    assert_eq!(
        touch_adopt(None, 7, true),
        Some(7),
        "the first finger is adopted"
    );
    assert_eq!(
        touch_adopt(Some(3), 9, true),
        Some(3),
        "a second finger never steals the lane"
    );
    assert_eq!(
        touch_adopt(Some(3), 3, false),
        None,
        "the adopted finger's lift frees the lane"
    );
    assert_eq!(
        touch_adopt(Some(3), 9, false),
        Some(3),
        "a secondary finger's lift changes nothing"
    );
    assert_eq!(
        touch_adopt(None, 5, false),
        None,
        "no ghost on an orphan lift"
    );
    // A new finger after the lift is adopted again (the lane is live).
    assert_eq!(
        touch_adopt(None, 5, true),
        Some(5),
        "the next finger is adopted"
    );
}

// ── night-cybergym-15: the finger-cursor lane ────────────────────────

#[test]
#[ignore = "the local visual preview lane — the field face's 9/g and curves to /tmp for the eye"]
fn field_face_visual_preview() {
    // night-caffeine-2's local check: the owner's own complaint —
    // the 9 against the g, the curved letters, the small sizes — as
    // one clean sheet: three bubble estates (20, 32, 48 px) wearing
    // the pairs and the curves, nothing else on the canvas.
    let (w, h) = (620, 200);
    let mut sheet = vec![0xFF_00_00_00u32; (w * h) as usize];
    for (row, size) in [(10, 20), (60, 32), (120, 48)] {
        let mut pixels = vec![0xFF_00_00_00u32; (w * h) as usize];
        let mut s = testkit::style();
        s.size = size;
        let x0 = 30;
        let bubbles = [
            testkit::bubble(Key::Char('9'), x0, row),
            testkit::bubble(Key::Char('g'), x0 + size + 14, row),
            testkit::bubble(Key::Char('q'), x0 + (size + 14) * 2, row),
            testkit::bubble(Key::Char('o'), x0 + (size + 14) * 3, row),
            testkit::bubble(Key::Char('e'), x0 + (size + 14) * 4, row),
            testkit::bubble(Key::Char('s'), x0 + (size + 14) * 5, row),
            testkit::bubble(Key::Char('/'), x0 + (size + 14) * 6, row),
        ];
        render_scene(
            &mut pixels,
            w,
            h,
            &bubbles,
            &[],
            None,
            None,
            &testkit::chrome((w + 100, 20)),
            &s,
        );
        for i in 0..(w * h) as usize {
            if pixels[i] != 0xFF_00_00_00 {
                sheet[i] = pixels[i];
            }
        }
    }
    let mut out = Vec::with_capacity((w * h * 3) as usize);
    for px in &sheet {
        out.push(((px >> 16) & 0xFF) as u8);
        out.push(((px >> 8) & 0xFF) as u8);
        out.push((px & 0xFF) as u8);
    }
    let mut ppm = format!("P6\n{w} {h}\n255\n").into_bytes();
    ppm.extend_from_slice(&out);
    std::fs::write("/tmp/field_face_preview.ppm", ppm).expect("the sheet writes");
}
