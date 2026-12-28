// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The scene lane's tests, part nine: the console face and the gesture laws - the oQs console's ink, the three-press cadence and the press law's clocklessness (moved whole from part two at night-cybercryo-21, the 600-LOC law).

use super::testkit::{bubble, chrome, style};
#[cfg(not(miri))]
use super::testkit::{chrome_window, window_view};
use super::*;
use crate::keys::Key;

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
    // scale = inner / 17, centered in the box. The face is the
    // krypton field now (night-caffeine-2, scale 2 at this console
    // size): each glyph cell's full ink is its half-pixel-deep
    // interior — the same prediction the bubble pins ride.
    let ring_w = (size / 12).max(2);
    let scale = ((size - ring_w * 2 - 4) / 17).max(1);
    let gx0 = (size - 17 * scale) / 2;
    let gy0 = (size - 7 * scale) / 2;
    let cell_ink = |cell: i32| -> (i32, i64) {
        let (ox, oy) = (gx0 + cell * 6 * scale, gy0);
        let (cw, ch) = (5 * scale, 7 * scale);
        let mut found = 0i64;
        for py in oy..oy + ch {
            for px in ox..ox + cw {
                if ink(px, py) {
                    found += 1;
                }
            }
        }
        (ox, found)
    };
    let (ox0, n0) = cell_ink(0);
    let (_, n1) = cell_ink(1);
    let (_, n2) = cell_ink(2);
    let predicted = |c: char| {
        let glyph = crate::overlay::font::oqs_glyph(c).expect("the strip symbol");
        let mut interior = 0i64;
        for py in 0..7 * scale {
            for px in 0..5 * scale {
                let x = (f64::from(px) + 0.5) / f64::from(scale);
                let y = (f64::from(py) + 0.5) / f64::from(scale);
                if font::krypton_pixel_alpha(&glyph, x, y, scale) == 1.0 {
                    interior += 1;
                }
            }
        }
        interior
    };
    assert!(
        n0 > 5 && n1 > 5 && n2 > 5,
        "each of o, Q and s paints (cells {n0}/{n1}/{n2}, wanted >5 full px each)"
    );
    assert_eq!(
        (n0, n1, n2),
        (predicted('o'), predicted('Q'), predicted('s')),
        "the strip rides the field whole (interior counts exact)"
    );
    assert!(
        n1 > n0 && n1 > n2,
        "the Q carries the most ink (a ring with a tail against the two bowls: {n0}/{n1}/{n2})"
    );
    assert!(
        !ink(ox0 + 5 * scale, gy0 + 3 * scale),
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

#[test]
fn the_touch_wires_lane_rule_reaches_the_lane_as_the_adopted_finger_only() {
    // night-frontier-Z15, the confluence law's product half: one
    // touch event against the adoption book answers the book after
    // AND whether the event reaches the shared button lane — the
    // dispatch rides this rule, so the Kani lane quantifies over the
    // product's own law over the whole id space. These cells pin the
    // rule's corners; the Kani harnesses own the whole space.
    // A Down on the empty book adopts and reaches.
    assert_eq!(
        touch_lane(None, 7, true),
        (Some(7), true),
        "the first finger presses the lane"
    );
    // A second finger's Down neither steals nor reaches.
    assert_eq!(
        touch_lane(Some(3), 9, true),
        (Some(3), false),
        "a second finger never reaches the lane"
    );
    // The adopted finger's own re-down reaches again and keeps the book.
    assert_eq!(
        touch_lane(Some(3), 3, true),
        (Some(3), true),
        "the adopted finger's own down is the lane's press"
    );
    // The adopted finger's Up reaches and frees the book.
    assert_eq!(
        touch_lane(Some(3), 3, false),
        (None, true),
        "the adopted finger's lift releases the lane and frees it"
    );
    // A secondary finger's Up changes nothing and releases nothing.
    assert_eq!(
        touch_lane(Some(3), 9, false),
        (Some(3), false),
        "a secondary finger's lift never releases the lane"
    );
    // An orphan lift on an empty book releases nothing.
    assert_eq!(
        touch_lane(None, 5, false),
        (None, false),
        "no ghost on an orphan lift"
    );
}

#[test]
fn the_cursor_law_hands_the_finger_only_over_a_control() {
    // night-cafe-1, the owner's ask ("not near a button: the plain
    // arrow"): the window CLOSED, the input region is the controls
    // themselves, so the hand is always right; the window OPEN, the
    // whole output is the region, so the hand rides only a control
    // under the pointer and the arrow owns the empty black.
    assert!(
        cursor_is_finger(false, false),
        "closed: an Enter IS a hover"
    );
    assert!(
        cursor_is_finger(false, true),
        "closed: a control is a hover"
    );
    assert!(
        cursor_is_finger(true, true),
        "open: a control under the pointer is the hand"
    );
    assert!(
        !cursor_is_finger(true, false),
        "open: the empty black under the pointer is the plain arrow"
    );
}

#[test]
fn the_rim_crest_walks_the_perimeter_from_the_front_top_left_corner() {
    // night-cafe-1, the owner's ask: the border's colors turn 360
    // degrees - start at the front top-left, arrive back there. The
    // position walks clockwise along the top, down the right, back
    // along the bottom, up the left; the crest is one hill under its
    // phase and a trough half a turn away.
    let outer = (0, 0, 100, 50);
    assert_eq!(
        rim_pos(0, 0, outer),
        0.0,
        "the front top-left corner is the start"
    );
    let top_right = rim_pos(99, 0, outer);
    let bottom_right = rim_pos(99, 49, outer);
    let bottom_left = rim_pos(0, 49, outer);
    assert!(
        top_right > 0.3 && top_right < 0.4,
        "the top-right corner sits a third in: {top_right}"
    );
    assert!(
        (bottom_right - 0.5).abs() < 0.01,
        "the bottom-right corner is half a turn in: {bottom_right}"
    );
    assert!(
        bottom_left > 0.8 && bottom_left < 0.86,
        "the bottom-left sits five sixths in (the left side is the last sixth): {bottom_left}"
    );
    assert!(
        rim_pos(50, 1, outer) < top_right,
        "the top edge walks left to right"
    );
    assert!(
        rim_pos(50, 48, outer) > bottom_right,
        "the bottom edge walks right to left"
    );
    assert!(
        rim_pos(1, 25, outer) > bottom_left,
        "the left edge walks bottom to top"
    );
    assert_eq!(
        rim_wave(0.25, 0.25),
        1.0,
        "the crest's weight is one under its phase"
    );
    assert!(
        rim_wave(0.75, 0.25) < 1e-9,
        "half a turn away the crest is nothing"
    );
    // night-cafe-5, the compact crest (the owner's "the rim reads
    // stuck" cure): the traveling light spans a twelfth of the rim —
    // the half-light at the span's midpoint, nothing at its edge,
    // and beyond the span the rim is the pure resting ink (the old
    // half-turn wash left a gradient everywhere, and a broad wash
    // reads static whatever its pace).
    let half = super::window_rim::RIM_CREST_HALF;
    assert!(
        (rim_wave(0.25 + half / 2.0, 0.25) - 0.5).abs() < 1e-9,
        "the crest's midpoint is the half-light"
    );
    assert_eq!(
        rim_wave(0.25 + half, 0.25),
        0.0,
        "the crest's edge is exactly nothing"
    );
    assert!(
        (rim_wave(0.25 + half * 1.5, 0.25)).abs() < 1e-9,
        "beyond the crest's span the rim is the pure ink"
    );
    assert!(
        (rim_wave(0.0, 0.25)).abs() < 1e-9,
        "a quarter turn is beyond the compact crest — pure ink now, \
         the old half-light of the half-turn wash retired"
    );
    // The wrap: a crest at 0.999 lights 0.001's neighborhood (the
    // perimeter is a circle, not a line — the seam between the
    // turn's end and its start carries the crest whole).
    assert!(
        rim_wave(0.0, 0.999) > 0.997,
        "the crest wraps the seam the perimeter's own way"
    );
    assert!(
        rim_wave(0.999, 0.0) > 0.997,
        "and the mirror: a crest at the start lights the turn's end"
    );
    let ink = Rgb {
        r: 10,
        g: 20,
        b: 30,
    };
    let lit = Rgb {
        r: 110,
        g: 220,
        b: 255,
    };
    assert_eq!(rim_color(ink, lit, 0.0), ink, "no crest: the resting shade");
    assert_eq!(
        rim_color(ink, lit, 1.0),
        lit,
        "under the crest: the live color"
    );
    assert_eq!(
        rim_color(ink, lit, 0.5),
        Rgb {
            r: 60,
            g: 120,
            b: 143
        },
        "the half-light is the even mix (142.5 rounds up)"
    );
}

#[cfg(not(miri))]
#[test]
fn the_window_rim_lives_and_turns_with_the_ambient_clock() {
    // night-cafe-1: the painted rim differs between two phases of the
    // clock (the crest moved), the difference lives ONLY on the rim's
    // band (the panel's interior is the same bytes at both phases),
    // and under the crest the rim reads the live color's light while
    // the resting shade is the ink's - never the old grey.
    #[cfg(miri)]
    let (w, h) = (360, 240);
    #[cfg(not(miri))]
    let (w, h) = (1920, 1200);
    let bubbles = [bubble(Key::Char('a'), 300, 200)];
    let s = style();
    let (panel, _, _, _) = window_surface_centered(&window_view(), w, h);
    let (px, py, pw, ph) = panel;
    let paint = |rim_ms: u64| {
        let mut pixels = vec![0u32; (w * h) as usize];
        let mut chrome = chrome_window(window_view(), console_home(w, s.size));
        chrome.window_origin = (px, py);
        chrome.rim_ms = rim_ms;
        render_scene(&mut pixels, w, h, &bubbles, &[], None, None, &chrome, &s);
        pixels
    };
    let at_start = paint(0);
    let quarter = paint(3_000);
    assert_ne!(
        at_start, quarter,
        "the crest moved: the rim differs between phases"
    );
    let changed = |a: &[u32], b: &[u32]| -> Vec<(i32, i32)> {
        let mut cells = Vec::new();
        for y in (py - 4)..(py + ph + 4) {
            for x in (px - 4)..(px + pw + 4) {
                let i = (y * w + x) as usize;
                if a[i] != b[i] {
                    cells.push((x, y));
                }
            }
        }
        cells
    };
    let moved = changed(&at_start, &quarter);
    assert!(
        moved.len() > 100,
        "the whole rim turns, not a corner: {}",
        moved.len()
    );
    let on_band = moved
        .iter()
        .all(|&(x, y)| x < px || x >= px + pw || y < py || y >= py + ph);
    assert!(on_band, "the crest's motion lives on the rim's band alone");
    let ink = super::window_backdrop::ambient_ink(s.gradient_start);
    let resting = premultiplied(ink, 1.0);
    let lit = premultiplied(s.gradient_start, 1.0);
    let band_pixels = |frame: &[u32]| -> Vec<u32> {
        (py - 2..py + ph + 2)
            .flat_map(|y| (px - 2..px + pw + 2).map(move |x| (x, y)))
            .filter(|&(x, y)| x < px || x >= px + pw || y < py || y >= py + ph)
            .map(|(x, y)| frame[(y * w + x) as usize])
            .collect()
    };
    // night-cafe-5: the crest's PEAK byte is asserted on a STRAIGHT
    // edge (phase 0.12, the top edge's middle — the rounded corner's
    // AA pixels never carry the peak, the compact crest's steep
    // falloff made the old corner-phase assertion's luck visible).
    let straight = paint(6_480);
    let rim_pixels = band_pixels(&straight);
    assert!(
        rim_pixels.contains(&lit),
        "under the crest's peak, on the straight edge, the rim is the live color"
    );
    assert!(
        rim_pixels.contains(&resting),
        "far from the crest the rim rests in the ink"
    );
    assert!(
        !rim_pixels.contains(&premultiplied(WINDOW_BORDER_GREY, 1.0)),
        "the old hardcoded grey is gone from the rim"
    );
    // And at the corner phase the crest still lights the band near
    // its peak — never the pure live byte (the corner is rounded),
    // but unmistakably toward it.
    let corner_pixels = band_pixels(&at_start);
    let brightest = corner_pixels
        .iter()
        .filter(|v| **v != 0)
        .map(|v| {
            let (r, g, b) = ((v >> 16) & 0xFF, (v >> 8) & 0xFF, v & 0xFF);
            r + g + b
        })
        .max()
        .unwrap_or(0);
    let ink_sum = {
        let (r, g, b) = (ink.r as u32, ink.g as u32, ink.b as u32);
        r + g + b
    };
    let lit_sum = {
        let (r, g, b) = (
            s.gradient_start.r as u32,
            s.gradient_start.g as u32,
            s.gradient_start.b as u32,
        );
        r + g + b
    };
    assert!(
        brightest > ink_sum + (lit_sum - ink_sum) * 9 / 10,
        "the corner phase still lights the band toward the live color: \
         brightest {brightest} vs ink {ink_sum} lit {lit_sum}"
    );
}

#[cfg(not(miri))]
#[test]
fn the_crest_plays_the_full_360_on_rendered_bytes() {
    // night-cafe-5, the owner's report ("the rim reads stuck, ngak
    // play 360deg") answered with the pin the report deserves: the
    // crest's PEAK, found on the rendered bytes at every phase of
    // the turn, advances MONOTONE around the perimeter and wraps
    // past the seam — the full 360 plays, frame by frame, proven on
    // pixels rather than promised by a clock. One tick (80 ms of the
    // 54 s turn) moves the peak one tick's worth; the whole turn
    // visits every edge.
    let (w, h) = (1920, 1200);
    let s = style();
    let (panel, _, _, _) = window_surface_centered(&window_view(), w, h);
    let (px, py, pw, ph) = panel;
    let paint = |rim_ms: u64| {
        let mut pixels = vec![0u32; (w * h) as usize];
        let mut chrome = chrome_window(window_view(), console_home(w, s.size));
        chrome.window_origin = (px, py);
        chrome.rim_ms = rim_ms;
        render_scene(&mut pixels, w, h, &[], &[], None, None, &chrome, &s);
        pixels
    };
    // The peak's perimeter position in one frame: the brightest band
    // pixel, read through the same rim_pos law the paint rides.
    let peak_pos = |frame: &[u32]| -> f64 {
        let outer = (px - 2, py - 2, pw + 4, ph + 4);
        let mut best: (u32, f64) = (0, 0.0);
        for y in (py - 2)..(py + ph + 2) {
            for x in (px - 2)..(px + pw + 2) {
                let on_band = x < px || x >= px + pw || y < py || y >= py + ph;
                if !on_band {
                    continue;
                }
                let v = frame[(y * w + x) as usize];
                let sum = ((v >> 16) & 0xFF) + ((v >> 8) & 0xFF) + (v & 0xFF);
                if sum > best.0 {
                    best = (sum, rim_pos(x, y, outer));
                }
            }
        }
        best.1
    };
    // One tick: the peak advances the tick's own share of the turn.
    let a = peak_pos(&paint(6_480));
    let b = peak_pos(&paint(6_480 + 80));
    let step = 80.0 / super::window_rim::RIM_PERIOD_MS as f64;
    assert!(
        (b - a - step).abs() < step * 1.5,
        "one tick advances the peak one tick's worth: {a} -> {b} (step {step})"
    );
    // The full turn: 25 samples on an offset grid (the phase
    // MIDPOINTS, so no sample lands on a rounded corner where the
    // AA makes the visible peak ambiguous), the last pair
    // straddling the seam — monotone advance, exactly one wrap,
    // ending where it began.
    let period = super::window_rim::RIM_PERIOD_MS;
    let mut positions: Vec<f64> = Vec::new();
    // 26 points: phases 0.02, 0.06, ..., 0.98, 1.02 (≡ 0.02) — the
    // LAST pair straddles the seam and closes the turn.
    for k in 0..=25u64 {
        let phase_ms = ((2 * k + 1) * period) / 50;
        positions.push(peak_pos(&paint(phase_ms)));
    }
    let mut wrapped = 0;
    for pair in positions.windows(2) {
        let d = pair[1] - pair[0];
        if d < -0.5 {
            wrapped += 1; // the seam crossing: 0.98 -> 0.02
            assert!(
                pair[0] > 0.9 && pair[1] < 0.1,
                "the wrap happens at the seam, not mid-turn: {} -> {}",
                pair[0],
                pair[1]
            );
        } else {
            assert!(
                d > 0.0 && d < 0.1,
                "the peak advances monotope between samples: {} -> {}",
                pair[0],
                pair[1]
            );
        }
    }
    assert_eq!(wrapped, 1, "the turn crosses the seam exactly once");
    assert!(
        (positions[0] - 0.02).abs() < 0.03,
        "the grid starts a hair past the corner: {}",
        positions[0]
    );
    assert!(
        (positions[25] - positions[0]).abs() < 0.03,
        "the turn ends where it began: {} vs {}",
        positions[25],
        positions[0]
    );
}

/// The window frame's cost, measured on demand (night-cafe-2; the
/// estate's measured-lane shape: ignored by default, run with
/// `--ignored --nocapture` in release). Before the staged backdrop the
/// frame read 4.09 ms and the backdrop alone 4.60 ms of it (one
/// release build, the audit seat); after it the backdrop reads a
/// fraction of a millisecond and the frame's remainder is the sheet's
/// own ink.
#[cfg(not(miri))]
#[test]
#[ignore]
fn the_window_frame_cost_is_measured() {
    let (w, h) = (1920i32, 1200i32);
    let bubbles = [bubble(Key::Char('a'), 300, 200)];
    let s = style();
    let (panel, _, _, _) = window_surface_centered(&window_view(), w, h);
    let (px, py, _pw, _ph) = panel;
    let mut chrome = chrome_window(window_view(), console_home(w, s.size));
    chrome.window_origin = (px, py);
    let mut pixels = vec![0u32; (w * h) as usize];
    let n = 60u32;
    let t0 = std::time::Instant::now();
    for _ in 0..n {
        render_scene(&mut pixels, w, h, &bubbles, &[], None, None, &chrome, &s);
    }
    let frame = t0.elapsed() / n;
    // The pieces: the window closed (the bubbles alone), the backdrop
    // alone at the panel's size, the rim alone.
    let mut closed = chrome_window(window_view(), console_home(w, s.size));
    closed.window = None;
    let t2 = std::time::Instant::now();
    for _ in 0..n {
        render_scene(&mut pixels, w, h, &bubbles, &[], None, None, &closed, &s);
    }
    let bare = t2.elapsed() / n;
    let (bw, bh) = (panel.2, panel.3);
    let mut buf = vec![0u32; (bw * bh) as usize];
    let ink = super::window_backdrop::ambient_ink(s.gradient_start);
    let stage = (0, 0, bw, bh - 60);
    let t3 = std::time::Instant::now();
    for _ in 0..n {
        super::window_backdrop::paint_window_backdrop(
            &mut buf,
            bw,
            bh,
            stage,
            &[],
            super::window_backdrop::WindowBackdrop::NebulaVignette,
            ink,
            1.0,
        );
    }
    let backdrop = t3.elapsed() / n;
    let t4 = std::time::Instant::now();
    for _ in 0..n {
        super::window_rim::paint_rim_life(
            &mut buf,
            bw,
            bh,
            (2, 2, bw - 4, bh - 4),
            0,
            ink,
            s.gradient_start,
            1.0,
            0,
        );
    }
    let rim = t4.elapsed() / n;
    let flushbuf = pixels.clone();
    let t5 = std::time::Instant::now();
    for _ in 0..n {
        let changed = flushbuf
            .iter()
            .zip(pixels.iter())
            .filter(|(a, b)| a != b)
            .count();
        std::hint::black_box(changed);
    }
    let diff = t5.elapsed() / n;
    eprintln!(
        "BENCH window_open={frame:?} window_closed={bare:?} backdrop_alone={backdrop:?} rim_alone={rim:?} full_diff={diff:?} panel={panel:?}"
    );
}

#[test]
fn the_oklab_pipeline_is_the_only_mix_the_paint_knows() {
    // night-cafe-2, the owner's law: every color zenictra renders
    // walks oklab - a custom #rrggbb arrives as sRGB and is RENDERED
    // through oklab. The mix keeps the hue through the walk where the
    // retired gamma blend drained it toward grey; the ramp's ends are
    // the pair itself; the same pair answers the same cached ramp.
    let (top, bottom) = (
        Rgb {
            r: 0xa8,
            g: 0x55,
            b: 0xf7,
        },
        Rgb {
            r: 0x28,
            g: 0x18,
            b: 0x38,
        },
    );
    let gamma_mid = top.lerp(bottom, 0.5);
    let oklab_mid = super::oklab::mix(top, bottom, 0.5);
    assert_ne!(
        gamma_mid, oklab_mid,
        "the two engines are not the same paint"
    );
    // The tell: the purple's green channel sits low in both ends
    // (0x55 and 0x18); oklab holds the chroma through the middle, the
    // gamma midpoint sinks the green toward the ends' mean.
    assert!(
        oklab_mid.g < gamma_mid.g,
        "oklab keeps the purple's low green through the walk: oklab {} vs gamma {}",
        oklab_mid.g,
        gamma_mid.g
    );
    assert_eq!(
        super::oklab::mix(top, bottom, 0.0),
        top,
        "the mix's start is exact"
    );
    assert_eq!(
        super::oklab::mix(top, bottom, 1.0),
        bottom,
        "the mix's end is exact"
    );
    let ramp = super::oklab::Ramp::new(top, bottom);
    assert_eq!(ramp.at(0.0), top, "the ramp's first entry is the top");
    assert_eq!(ramp.at(1.0), bottom, "the ramp's last entry is the bottom");
    assert_eq!(
        ramp.at(0.5),
        // The ramp samples the walk at 256 weights: its middle reads
        // the 128th sample (0.5 rounds to it), one 255th past the mix.
        super::oklab::mix(top, bottom, 128.0 / 255.0),
        "the ramp's middle is the walk's middle sample"
    );
    let again = super::oklab::Ramp::new(top, bottom);
    assert_eq!(
        again.at(0.37),
        ramp.at(0.37),
        "a pair answers the same ramp every time"
    );
    // White and black are fixed points of the pipeline: mixing a
    // color with itself is the color, whatever the weight.
    for color in [
        Rgb {
            r: 255,
            g: 255,
            b: 255,
        },
        Rgb { r: 0, g: 0, b: 0 },
        top,
    ] {
        assert_eq!(
            super::oklab::mix(color, color, 0.73),
            color,
            "a color mixed with itself holds"
        );
    }
}
