// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The scene lane's tests, part twelve: the rim's own seat
//! (night-cafe-5) — the crest's perimeter law, the compact
//! traveling light's shape and wrap, the painted rim's life between
//! phases, and the full-360 play proven on rendered bytes. Split
//! from part nine at the test boundary (the 600-LOC law's pure
//! move, every test byte-identical).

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
    // stuck" cure), a quarter of the rim since night-cafe-7 (the
    // owner's "short" word): the traveling light spans the crest's
    // own half-width each way —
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
        "a quarter turn is beyond the long crest — pure ink now, \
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
        !rim_pixels.contains(&premultiplied(testkit::RETIRED_GREY, 1.0)),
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
    // 13.5 s turn) moves the peak one tick's worth; the whole turn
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
    // 26 points: phases 0.02, 0.06, ..., 0.98, 1.02 (== 0.02) — the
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
