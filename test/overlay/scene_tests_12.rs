// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The scene lane's tests, part twelve: the rim's own seat
//! (night-cafe-5, rewritten at night-cafe-8) — the crest's law on
//! the ROUNDED perimeter, the ring the painter drew, the two long
//! crests half a turn apart, the painted rim's life between phases,
//! the corners passed whole, and the full-360 play proven on
//! rendered bytes. Split from part nine at the test boundary (the
//! 600-LOC law's pure move, every test byte-identical until this
//! night).

// The fixtures serve the RENDERED pins alone (both non-miri); the
// pure wave pins need none of them, so the imports ride the same
// gate — the Miri lane's -D warnings would name them unused
// otherwise (the CI catch this night).
#[cfg(not(miri))]
use super::chrome::console_home;
#[cfg(not(miri))]
use super::testkit::{bubble, chrome_window, style, window_view};
use super::*;
#[cfg(not(miri))]
use crate::keys::Key;

#[test]
fn the_rim_crest_walks_the_rounded_perimeter_from_the_front_top_left_corner() {
    // night-cafe-1, the owner's ask: the border's colors turn 360
    // degrees - start at the front top-left, arrive back there. The
    // position walks clockwise along the top, down the right, back
    // along the bottom, up the left. night-cafe-8: the perimeter is
    // the ROUNDED box's own - the straight runs by their length, the
    // four corner arcs by their angle at the corner's center - so a
    // crest passes a rounded corner at the perimeter's own speed and
    // the arc's every pixel carries its place (the night-cafe-1 law
    // walked the rectangle alone; the corners' arcs had no position
    // and no visitor).
    let outer = (0, 0, 100, 50);
    let r = f64::from(super::window_rim::RIM_RADIUS);
    let arc = r * std::f64::consts::FRAC_PI_2;
    let straight_w = 100.0 - 2.0 * r;
    let straight_h = 50.0 - 2.0 * r;
    let perimeter = rim_perimeter(outer);
    assert!(
        (perimeter - (2.0 * straight_w + 2.0 * straight_h + 4.0 * arc)).abs() < 1e-9,
        "the rounded perimeter: the two straight runs and the four quarter-arcs: {perimeter}"
    );
    let opens = rim_pos(16, 0, outer);
    assert!(
        (opens - 0.5 / perimeter).abs() < 1e-9,
        "the turn opens where the front top-left corner's arc hands over to the top edge: {opens}"
    );
    let near = rim_pos(15, 0, outer);
    assert!(
        near > 0.99,
        "the pixel before it is the arc's own last: {near}"
    );
    // The corner's diagonal pixel is the arc's middle.
    let top_right = rim_pos(95, 4, outer);
    assert!(
        (top_right - (straight_w + arc / 2.0) / perimeter).abs() < 1e-9,
        "the top-right corner's diagonal sits at its arc's middle: {top_right}"
    );
    assert!(
        top_right > 0.25 && top_right < 0.35,
        "the top-right corner sits about a third in: {top_right}"
    );
    let bottom_right = rim_pos(95, 45, outer);
    assert!(
        (bottom_right - (straight_w + straight_h + 1.5 * arc) / perimeter).abs() < 1e-9,
        "the bottom-right corner: {bottom_right}"
    );
    let bottom_left = rim_pos(4, 45, outer);
    assert!(
        (bottom_left - (2.0 * straight_w + straight_h + 2.5 * arc) / perimeter).abs() < 1e-9,
        "the bottom-left corner: {bottom_left}"
    );
    let top_left = rim_pos(4, 4, outer);
    assert!(
        (top_left - (perimeter - arc / 2.0) / perimeter).abs() < 1e-9 && top_left > 0.9,
        "the front top-left corner is the turn's last arc: {top_left}"
    );
    // The straight runs' directions.
    assert!(
        rim_pos(50, 1, outer) < rim_pos(83, 1, outer) && rim_pos(83, 1, outer) < top_right,
        "the top edge walks left to right, into its corner"
    );
    assert!(
        rim_pos(99, 17, outer) < rim_pos(99, 33, outer) && rim_pos(99, 17, outer) > top_right,
        "the right edge walks top to bottom, past its corner"
    );
    assert!(
        rim_pos(60, 48, outer) < rim_pos(40, 48, outer) && rim_pos(40, 48, outer) < bottom_left,
        "the bottom edge walks right to left"
    );
    assert!(
        rim_pos(1, 30, outer) < rim_pos(1, 20, outer) && rim_pos(1, 20, outer) < top_left,
        "the left edge walks bottom to top, toward the turn's close"
    );
    // The crests: two long lights, half a turn apart (night-cafe-8,
    // the owner's "there must be 2 rim animations", "the body is long").
    let half = super::window_rim::RIM_CREST_HALF;
    assert!(
        (half - 1.0 / 8.0).abs() < 1e-12,
        "the half-width is one eighth: the body is a QUARTER of the rim ({half})"
    );
    assert_eq!(
        rim_crest(0.25, 0.25),
        1.0,
        "the crest's weight is one under its phase"
    );
    assert!(
        (rim_crest(0.25 + half / 2.0, 0.25) - 0.5).abs() < 1e-9,
        "the crest's midpoint is the half-light"
    );
    assert_eq!(
        rim_crest(0.25 + half, 0.25),
        0.0,
        "the crest's edge is exactly nothing"
    );
    assert!(
        rim_crest(0.25 + half * 1.5, 0.25).abs() < 1e-9,
        "beyond the crest's span the rim is the pure ink"
    );
    assert!(
        rim_crest(0.0, 0.25).abs() < 1e-9,
        "a quarter turn is beyond the long crest — the half-turn wash retired"
    );
    // The wrap: a crest at 0.999 lights 0.001's neighborhood, and a
    // phase past the seam (the second crest's is the first's + 0.5)
    // reads the same hill.
    assert!(
        rim_crest(0.0, 0.999) > 0.997,
        "the crest wraps the seam the perimeter's own way"
    );
    assert!(rim_crest(0.999, 0.0) > 0.997, "and the mirror");
    assert!(
        (rim_crest(0.3, 1.3) - 1.0).abs() < 1e-12,
        "a phase past the seam (0.8 + 0.5) lands its hill on 0.3"
    );
    assert_eq!(rim_wave(0.25, 0.25), 1.0, "the first crest's peak");
    assert_eq!(
        rim_wave(0.75, 0.25),
        1.0,
        "the second crest, half a turn ahead, carries the same light"
    );
    assert!(
        rim_wave(0.5, 0.25).abs() < 1e-9 && rim_wave(0.0, 0.25).abs() < 1e-9,
        "a quarter turn from both: the pure ink between them"
    );
    assert!(
        (rim_wave(0.25, 0.75) - 1.0).abs() < 1e-12,
        "and the mirror: either phase names the pair"
    );
    // The pace: 2.5x the night-cafe-7 turn (13.5 s), the owner's
    // word; the tick rides down with the period so the per-step slide
    // is the one the owner read at night-cafe-7 (~13 px), never a
    // 32 px jump at the old 80 ms.
    assert_eq!(super::window_rim::RIM_PERIOD_MS, 5_400, "13.5 s / 2.5");
    assert_eq!(
        super::window_rim::RIM_TICK_MS,
        32,
        "about 31 steps a second"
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

#[test]
fn the_rim_is_the_ring_the_painter_drew() {
    // night-cafe-8, the owner's report ("when the rim animation
    // passes the round corner it looks cut off to me - a train
    // entering an underground rail"): the night-cafe-7 walk visited
    // the frame band alone; the rounded corners' diagonal pixels kept the resting
    // shade while the crest passed. The rim is now NAMED by the
    // painter's own geometry - inside the rim box's corner circle and
    // outside the panel's - and the walk visits every corner square.
    let outer = (0, 0, 100, 50);
    // The frame band on a straight run.
    assert!(
        on_rim(50, 0, outer)
            && on_rim(50, 1, outer)
            && on_rim(0, 25, outer)
            && on_rim(1, 25, outer)
            && on_rim(99, 25, outer)
            && on_rim(50, 49, outer),
        "the 2 px band is the rim"
    );
    assert!(
        !on_rim(50, 2, outer)
            && !on_rim(2, 25, outer)
            && !on_rim(50, 47, outer)
            && !on_rim(50, 25, outer),
        "the third row in, and the interior, are the panel's"
    );
    assert!(
        !on_rim(-1, 0, outer)
            && !on_rim(0, -1, outer)
            && !on_rim(100, 25, outer)
            && !on_rim(0, 50, outer),
        "outside the box is the desktop's"
    );
    // The corner squares: the painter's circles, pixel by pixel - the
    // rim box's radius 16 and the panel's 14 at the same center.
    let mut ring = 0;
    for y in 0..16 {
        for x in 0..16 {
            let dx = f64::from(x) + 0.5 - 16.0;
            let dy = f64::from(y) + 0.5 - 16.0;
            let d = (dx * dx + dy * dy).sqrt();
            assert_eq!(
                on_rim(x, y, outer),
                d <= 16.0 && d > 14.0,
                "({x},{y}) reads the corner's circles (d {d:.2})"
            );
            if d <= 16.0 && d > 14.0 {
                ring += 1;
            }
        }
    }
    assert!(
        ring >= 20,
        "a corner's arc carries {ring} rim pixels - most never in the frame band"
    );
    // The old walk's blind pixels: the arc's own body, off the frame
    // band (rows 2.. and columns 2.. of the box) - on the rim now.
    assert!(
        on_rim(10, 2, outer) && on_rim(8, 3, outer) && on_rim(5, 5, outer),
        "the top-left arc's diagonal pixels are the rim"
    );
    assert!(
        on_rim(89, 2, outer) && on_rim(10, 47, outer) && on_rim(89, 47, outer),
        "and every other corner's"
    );
    assert!(
        !on_rim(5, 6, outer) || !on_rim(6, 5, outer) || !on_rim(4, 4, outer),
        "the panel's cover and the outside flank the arc"
    );
}

#[cfg(not(miri))]
#[test]
fn the_window_rim_lives_and_turns_with_the_ambient_clock() {
    // night-cafe-1: the painted rim differs between two phases of the
    // clock (the crests moved), the difference lives ONLY on the ring
    // (the panel's interior is the same bytes at both phases), and
    // under a crest the rim reads the live color's light while the
    // resting shade is the ink's - never the old grey.
    let (w, h) = (1920, 1200);
    let bubbles = [bubble(Key::Char('a'), 300, 200)];
    let s = style();
    let (panel, _, _, _) = window_surface_centered(&window_view(), w, h);
    let (px, py, pw, ph) = panel;
    let outer = (px - 2, py - 2, pw + 4, ph + 4);
    let paint = |rim_ms: u64| {
        let mut pixels = vec![0u32; (w * h) as usize];
        let mut chrome = chrome_window(window_view(), console_home(w, s.size));
        chrome.window_origin = (px, py);
        chrome.rim_ms = rim_ms;
        render_scene(&mut pixels, w, h, &bubbles, &[], None, None, &chrome, &s);
        pixels
    };
    let at_start = paint(0);
    let later = paint(1_080);
    assert_ne!(
        at_start, later,
        "the crests moved: the rim differs between phases"
    );
    let mut changed = 0;
    for y in (py - 4)..(py + ph + 4) {
        for x in (px - 4)..(px + pw + 4) {
            let i = (y * w + x) as usize;
            if at_start[i] != later[i] {
                changed += 1;
                assert!(
                    on_rim(x, y, outer),
                    "the crests' motion lives on the ring alone: ({x},{y}) changed"
                );
            }
        }
    }
    assert!(
        changed > 100,
        "the whole rim turns, not a corner: {changed}"
    );
    let ink = super::window_backdrop::ambient_ink(s.gradient_start);
    let resting = premultiplied(ink, 1.0);
    let lit = premultiplied(s.gradient_start, 1.0);
    let ring = |frame: &[u32]| -> Vec<u32> {
        (py - 2..py + ph + 2)
            .flat_map(|y| (px - 2..px + pw + 2).map(move |x| (x, y)))
            .filter(|&(x, y)| on_rim(x, y, outer))
            .map(|(x, y)| frame[(y * w + x) as usize])
            .collect()
    };
    // phase 0.2 (1_080 ms of the 5.4 s turn): the first crest's peak
    // on the top edge's straight run, the second on the bottom's.
    let ring_pixels = ring(&later);
    assert!(
        ring_pixels.contains(&lit),
        "under a crest's peak, on the straight edges, the rim is the live color"
    );
    assert!(
        ring_pixels.contains(&resting),
        "far from the crests the rim rests in the ink"
    );
    assert!(
        !ring_pixels.contains(&premultiplied(testkit::RETIRED_GREY, 1.0)),
        "the old hardcoded grey is gone from the rim"
    );
    // The two crests: the peak's row on the top edge AND the bottom
    // edge both read the live color at the same clock - two lights.
    let top_row: Vec<u32> = (px..px + pw)
        .map(|x| later[(py - 1) as usize * w as usize + x as usize])
        .collect();
    let bottom_row: Vec<u32> = (px..px + pw)
        .map(|x| later[(py + ph) as usize * w as usize + x as usize])
        .collect();
    assert!(
        top_row.contains(&lit) && bottom_row.contains(&lit),
        "two crests, half a turn apart: the top and the bottom edge both carry the live color"
    );
}

#[cfg(not(miri))]
#[test]
fn the_crests_pass_the_rounded_corners_whole() {
    // night-cafe-8, the owner's "a train entering an underground rail" - is it
    // a Wayland limit or ours? Ours, and retired: at every phase of
    // the turn the paint IS the law on the WHOLE ring (the corner
    // squares' arcs included, pixel for pixel), and every rim pixel -
    // the diagonal pixels the old walk never visited - is lit by the
    // passing crests. A Wayland limit would show as pixels the paint
    // cannot reach; none exist.
    let (w, h) = (1920, 1200);
    let s = style();
    let (panel, _, _, _) = window_surface_centered(&window_view(), w, h);
    let (px, py, pw, ph) = panel;
    let outer = (px - 2, py - 2, pw + 4, ph + 4);
    let ink = super::window_backdrop::ambient_ink(s.gradient_start);
    let resting = premultiplied(ink, 1.0);
    let lit = premultiplied(s.gradient_start, 1.0);
    let period = super::window_rim::RIM_PERIOD_MS;
    let ring_pixels: Vec<(i32, i32)> = (py - 2..py + ph + 2)
        .flat_map(|y| (px - 2..px + pw + 2).map(move |x| (x, y)))
        .filter(|&(x, y)| on_rim(x, y, outer))
        .collect();
    let mut lit_somewhere = vec![false; ring_pixels.len()];
    // 72 phases - every five degrees of the turn, corners included.
    for k in 0..72u64 {
        let phase = k as f64 / 72.0;
        let mut pixels = vec![0u32; (w * h) as usize];
        let mut chrome = chrome_window(window_view(), console_home(w, s.size));
        chrome.window_origin = (px, py);
        chrome.rim_ms = (phase * period as f64).round() as u64;
        render_scene(&mut pixels, w, h, &[], &[], None, None, &chrome, &s);
        for (index, &(x, y)) in ring_pixels.iter().enumerate() {
            let law = premultiplied(
                rim_color(ink, s.gradient_start, rim_wave(rim_pos(x, y, outer), phase)),
                1.0,
            );
            assert_eq!(
                pixels[(y * w + x) as usize],
                law,
                "phase {phase:.3}: the paint is the law on the rim pixel ({x},{y})"
            );
            if law != resting {
                lit_somewhere[index] = true;
            }
        }
    }
    assert!(
        lit_somewhere.iter().all(|&seen| seen),
        "every rim pixel - the corners' diagonal pixels included - is lit by the passing crests"
    );
    // The diagonal pixel of the front top-left corner: inside the
    // panel's RECT, outside the frame band - the old walk's blind
    // spot, now the crest's own peak when the turn closes on it.
    let (dx, dy) = (px + 3, py + 3);
    assert!(on_rim(dx, dy, outer), "the diagonal pixel is the rim");
    let phase = rim_pos(dx, dy, outer);
    let mut pixels = vec![0u32; (w * h) as usize];
    let mut chrome = chrome_window(window_view(), console_home(w, s.size));
    chrome.window_origin = (px, py);
    chrome.rim_ms = (phase * period as f64).round() as u64;
    render_scene(&mut pixels, w, h, &[], &[], None, None, &chrome, &s);
    assert_eq!(
        pixels[(dy * w + dx) as usize],
        lit,
        "the corner's diagonal pixel wears the live color under the crest's peak"
    );
}

#[cfg(not(miri))]
#[test]
fn the_crest_plays_the_full_360_on_rendered_bytes() {
    // night-cafe-5, the owner's report ("the rim reads stuck, it does
    // not play 360deg") answered with the pin the report deserves: the
    // first crest's PEAK, found on the rendered bytes at every phase
    // of the turn, advances MONOTONE around the perimeter and wraps
    // past the seam — the full 360 plays, frame by frame, proven on
    // pixels rather than promised by a clock. One tick (32 ms of the
    // 5.4 s turn) moves the peak one tick's worth; the whole turn
    // visits every edge AND every corner (night-cafe-8: the plain
    // grid, no phase dodged).
    let (w, h) = (1920, 1200);
    let s = style();
    let (panel, _, _, _) = window_surface_centered(&window_view(), w, h);
    let (px, py, pw, ph) = panel;
    let outer = (px - 2, py - 2, pw + 4, ph + 4);
    let period = super::window_rim::RIM_PERIOD_MS;
    let tick = super::window_rim::RIM_TICK_MS as f64;
    let paint = |rim_ms: u64| {
        let mut pixels = vec![0u32; (w * h) as usize];
        let mut chrome = chrome_window(window_view(), console_home(w, s.size));
        chrome.window_origin = (px, py);
        chrome.rim_ms = rim_ms;
        render_scene(&mut pixels, w, h, &[], &[], None, None, &chrome, &s);
        pixels
    };
    // The peak's perimeter position in one frame: the brightest RIM
    // pixel within a tenth of the phase the clock names - the ring
    // walked whole, the corner squares included - read through the
    // same rim_pos law the paint rides.
    let peak_pos = |frame: &[u32], expected: f64| -> f64 {
        let mut best: (u32, f64) = (0, 0.0);
        for y in (py - 2)..(py + ph + 2) {
            for x in (px - 2)..(px + pw + 2) {
                if !on_rim(x, y, outer) {
                    continue;
                }
                let pos = rim_pos(x, y, outer);
                let delta = ((pos - expected + 0.5).rem_euclid(1.0) - 0.5).abs();
                if delta > 0.1 {
                    continue;
                }
                let v = frame[(y * w + x) as usize];
                let sum = ((v >> 16) & 0xFF) + ((v >> 8) & 0xFF) + (v & 0xFF);
                if sum > best.0 {
                    best = (sum, pos);
                }
            }
        }
        best.1
    };
    let step = tick / period as f64;
    let a = peak_pos(&paint(6_480), 6_480.0 / period as f64);
    let b = peak_pos(
        &paint(6_480 + tick as u64),
        (6_480.0 + tick) / period as f64,
    );
    assert!(
        (b - a - step).abs() < step * 1.5,
        "one tick advances the peak one tick's worth: {a} -> {b} (step {step})"
    );
    // The whole turn: 36 samples on the plain grid, the last pair
    // straddling the seam — monotone advance, exactly one wrap,
    // ending where it began.
    let mut positions: Vec<f64> = Vec::new();
    for k in 0..=36u64 {
        let phase = (k % 36) as f64 / 36.0;
        positions.push(peak_pos(
            &paint((phase * period as f64).round() as u64),
            phase,
        ));
    }
    let mut wrapped = 0;
    for pair in positions.windows(2) {
        let d = pair[1] - pair[0];
        if d < -0.5 {
            wrapped += 1; // the seam crossing
            assert!(
                pair[0] > 0.9 && pair[1] < 0.1,
                "the wrap happens at the seam, not mid-turn: {} -> {}",
                pair[0],
                pair[1]
            );
        } else {
            assert!(
                d > 0.0 && d < 0.1,
                "the peak advances monotone between samples: {} -> {}",
                pair[0],
                pair[1]
            );
        }
    }
    assert_eq!(wrapped, 1, "the turn crosses the seam exactly once");
    let seam = |p: f64| p < 0.02 || p > 0.98;
    assert!(
        seam(positions[0]) && seam(positions[36]),
        "the turn opens and closes at the front top-left corner: {} vs {}",
        positions[0],
        positions[36]
    );
    // The slide per tick on this frame: the night-cafe-7 step held.
    let per_tick = rim_perimeter(outer) / (period as f64 / tick);
    assert!(
        per_tick > 10.0 && per_tick < 16.0,
        "the peak slides ~13 px a tick on this frame: {per_tick:.1}"
    );
}
