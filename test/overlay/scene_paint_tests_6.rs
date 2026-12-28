// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The paint lane's pins, part six: night-cafe-3's own — the cell
//! silhouette that follows the style realtime (the seven distinct
//! shapes, the identity probes, the next-frame re-cut) and the
//! farewell word (the inert canvas, the word alone, the bound).
//! Split from part five at the night's own seam (the 600-LOC law's
//! pure move, every test byte-identical).

use super::testkit::{bubble, chrome, chrome_window, style, window_view};
use super::*;
use crate::keys::Key;

// ── night-cafe-3: the cells' silhouette follows the style, realtime ──

#[test]
fn the_cell_silhouette_follows_the_style_realtime() {
    // The owner's next-level ask: "when the user changes the button
    // style from hexagon to oQs, the buttons inside the set-master
    // window follow" — every cell wears the SAME shape law the
    // bubbles ride, and a style click re-cuts the whole panel on
    // the very next frame (no reload, no turn-off; the default the
    // estate's own oQs). Pinned twice over: (1) the seven styles
    // paint SEVEN DISTINCT silhouettes on the same cell — the plate
    // counts all differ, and the identity probes hold their own
    // laws (the box alone fills its corner; the hexagon's shoulder
    // and the orion's scoop alone bare the top edge at the word's
    // margin; the oQs pair's deep plane pays the half plate exactly
    // on its integer leg); (2) the REALTIME re-cut — the same view,
    // one style flipped, repaints DIFFERENT bytes, the very next
    // frame the owner's click rides.
    use crate::settings::AdcStyle;
    let (w, h) = (1920, 1200);
    let s = style();
    let scrim = premultiplied(BLACK, 1.0);
    // The plate-count probe: the pixels inside the close cell's rect
    // that are NOT the panel's pure black — the silhouette's own
    // coverage, whatever the shape.
    let paint_cell = |shape: AdcStyle| -> (u32, u32, u32, u32) {
        let mut view = window_view();
        view.style = shape;
        let (panel, _, cells, _) = window_surface_centered(&view, w, h);
        let mut pixels = vec![0xFF_00_00_00u32; (w * h) as usize];
        let mut chrome = chrome_window(view, console_home(w, s.size));
        chrome.window_origin = (panel.0, panel.1);
        render_scene(&mut pixels, w, h, &[], &[], None, None, &chrome, &s);
        let close = cells
            .iter()
            .find(|c| c.word == "close")
            .expect("the close row");
        let (cx, cy, cw, ch) = close.rect;
        let mut count = 0u32;
        for py in cy..cy + ch {
            for px in cx..cx + cw {
                if pixels[(py * w + px) as usize] != scrim {
                    count += 1;
                }
            }
        }
        // The identity probes, byte-exact: the rect's very corner
        // pixel, the top edge at the word's margin (8 px in), and
        // the oQs deep plane's own half-plate pixel (local
        // (2.5, 4.5): 2.5 + 4.5 = 7 — the integer leg).
        let corner = pixels[(cy * w + cx) as usize];
        let top_margin = pixels[(cy * w + cx + 8) as usize];
        let deep_plane = pixels[((cy + 4) * w + cx + 2) as usize];
        (count, corner, top_margin, deep_plane)
    };
    let mut counts: Vec<u32> = Vec::new();
    for shape in AdcStyle::ALL {
        let (count, corner, top_margin, deep_plane) = paint_cell(shape);
        counts.push(count);
        // The cut family's shared law: six styles bare the rect's own
        // corner; the box alone fills it (its four walls are the
        // whole silhouette).
        match shape {
            AdcStyle::Box => {
                assert_ne!(corner, scrim, "the box alone fills its corner ({shape:?})")
            }
            _ => assert_eq!(
                corner, scrim,
                "the {shape:?} cut keeps the rect's corner bare"
            ),
        }
        // The deep-reach family: the octagon's 10 px chamfer, the
        // hexagon's 10 px shoulder and the orion's scoop all reach
        // past the word's 8 px margin along the top edge — the
        // plate is bare there. The box, the rounded corners, the
        // stadium caps and the oQs pair (its deep leg is 7) keep
        // the wall painted at the margin.
        match shape {
            AdcStyle::Hexagon | AdcStyle::Octagon | AdcStyle::Orion => assert_eq!(
                top_margin, scrim,
                "the {shape:?} cut reaches past the word's margin"
            ),
            _ => assert_ne!(
                top_margin, scrim,
                "the {shape:?} keeps its top wall at the word's margin"
            ),
        }
        // The oQs signature: the deep plane's own pixel (its center
        // exactly ON the 7 px leg) pays the plate at half — every
        // other style pays full (inside), bare, or another cut's
        // slope there. The count keeps the seven distinct; this pin
        // keeps the PAIR's arithmetic honest.
        if shape == AdcStyle::OQs {
            let ramp = super::oklab::Ramp::new(s.gradient_start, s.gradient_end);
            let half = blend_over(scrim, premultiplied(ramp.at(4.5 / 26.0), 0.5));
            assert_eq!(
                deep_plane, half,
                "the oQs deep plane's own pixel pays the plate at half"
            );
        }
    }
    counts.dedup();
    assert_eq!(
        counts.len(),
        AdcStyle::ALL.len(),
        "the seven styles paint seven distinct silhouettes on the same cell"
    );
    // The REALTIME re-cut: hexagon painted, then oQs painted — the
    // bytes differ (the click's very next frame).
    let (hex_count, ..) = paint_cell(AdcStyle::Hexagon);
    let (oqs_count, ..) = paint_cell(AdcStyle::OQs);
    assert_ne!(
        hex_count, oqs_count,
        "a style click re-cuts the panel's buttons on the next frame"
    );
}

#[test]
fn the_farewell_paints_the_word_alone_and_closes_at_the_bound() {
    // night-cafe-3, the owner's ask: "jadi total ada 2x opening
    // cinematic show mulai dari start sampai turn off zenictra" —
    // the turn-off replays the oQs opening as its goodbye, and the
    // WORD ALONE owns the canvas while it runs: the bubbles do not
    // paint, the console does not paint, the panel does not paint —
    // the leaving word is the whole frame, and the scene's own
    // bound is the brand flash's plain total (the laser-led variant
    // is a startup shape; the goodbye is the plain word).
    let (w, h) = (1920, 1200);
    let s = style();
    // The goodbye's pure bound: the plain word's own timeline.
    assert_eq!(
        brand_total_ms(false),
        BRAND_TOTAL_MS,
        "the farewell rides the plain oQs word's own bound"
    );
    // The paint: a standing estate (bubbles, console) under a live
    // farewell — the word owns the canvas alone at the hold, and
    // the fade's end leaves nothing (the scene closes there, the
    // tick's own lane).
    for (elapsed, visible) in [(BRAND_HOLD_UNTIL_MS / 2, true), (BRAND_TOTAL_MS, false)] {
        let mut chrome = chrome((w / 2, h / 2));
        chrome.farewell = Some(elapsed);
        let mut pixels = vec![0x00_00_00_00u32; (w * h) as usize];
        render_scene(
            &mut pixels,
            w,
            h,
            &[bubble(Key::Char('a'), 100, 200)],
            &[],
            None,
            None,
            &chrome,
            &s,
        );
        let ink = pixels.iter().filter(|p| **p != 0x00_00_00_00).count();
        if visible {
            assert!(
                ink > 0,
                "the goodbye word paints at the hold (elapsed {elapsed})"
            );
            // The word ALONE: the bubble's own box stays empty —
            // its paint never rides the goodbye's frames.
            let (bx, by, bs) = (100, 200, s.size);
            let mut bubble_ink = 0;
            for py in by..by + bs {
                for px in bx..bx + bs {
                    if pixels[(py * w + px) as usize] != 0x00_00_00_00 {
                        bubble_ink += 1;
                    }
                }
            }
            assert_eq!(
                bubble_ink, 0,
                "the goodbye's frames carry the word alone, never the estate"
            );
        } else {
            assert_eq!(
                ink, 0,
                "the goodbye fades to exactly nothing at its bound (elapsed {elapsed})"
            );
        }
    }
}
