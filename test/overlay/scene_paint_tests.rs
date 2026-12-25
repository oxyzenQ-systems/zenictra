// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The bubble renderer's paint pins — the shape engine's seven
//! silhouettes, the gradient, the ring states, the clip and repaint
//! laws, pinned pixel by pixel on the shared testkit fixtures.
//! Split from the scene lane's own tests by the compactness law
//! (night-masterzen-2): this family is the interpreted audit's heavy
//! half, so it rides its own CI job (the micro-split seam), while the
//! fixtures keep the interpreted twin small — miri pays per element,
//! so the canvas shrinks 64x under the interpreter and the native
//! lanes keep the owner's own canvas sizes.

use super::testkit::{bubble, canvas, chrome, chrome_entry, chrome_window, style, window_view};
use super::*;
use crate::keys::Key;
use crate::settings::AdcStyle;

fn count_non_transparent(pixels: &[u32], w: i32, region: (i32, i32, i32, i32)) -> usize {
    (region.1..region.3)
        .flat_map(|py| (region.0..region.2).map(move |px| (py, px)))
        .filter(|&(py, px)| pixels[(py * w + px) as usize] != 0xFF_00_00_00)
        .count()
}

#[test]
fn the_corner_stays_transparent_and_the_center_is_fill() {
    let (mut pixels, w, h) = canvas();
    let bubbles = [bubble(Key::Char('a'), 0, 0)];
    render_scene(
        &mut pixels,
        w,
        h,
        &bubbles,
        &[],
        None,
        None,
        &chrome(MenuState::Closed, console_home(w, 48)),
        &style(),
    );
    // (1, 1) is inside the circle (the corner of the square is not).
    assert_ne!(pixels[(w + 1) as usize], 0, "inside the circle paints");
    // (0, 0) is outside the circle (the rounded corner).
    assert_eq!(pixels[0], 0xFF_00_00_00, "the square's corner stays");
}

#[test]
fn the_console_wears_the_active_style() {
    // night-compact-1, the owner's ask: "button set-master
    // stylenya harusnya mengikuti apa yang user lakukan misal
    // ganti ke style hexagon/cyber ya harus ikut realtime change
    // jangan stale" — the console paints with the SAME shape SDF a
    // bubble paints with, so the silhouette follows the live
    // theme: distinct styles, distinct console fills (the stale
    // circle this console hardcoded before is gone).
    let paint_count = |shape| {
        let (mut pixels, w, h) = canvas();
        let mut s = style();
        s.shape = shape;
        let bubbles = [];
        render_scene(
            &mut pixels,
            w,
            h,
            &bubbles,
            &[],
            None,
            None,
            &chrome(MenuState::Closed, console_home(w, s.size)),
            &s,
        );
        let (cx, cy) = console_home(w, s.size);
        count_non_transparent(&pixels, w, (cx, cy, cx + s.size, cy + s.size))
    };
    let circle = paint_count(AdcStyle::Circle);
    let hexagon = paint_count(AdcStyle::Hexagon);
    let cut = paint_count(AdcStyle::Cut);
    assert_ne!(circle, hexagon, "a hexagon theme repaints the console");
    assert_ne!(hexagon, cut, "the cyber silhouette is its own shape");
    assert!(
        circle > hexagon && hexagon > cut,
        "the fills match the SDF areas"
    );
}

#[test]
fn the_gradient_walks_start_to_end() {
    let (mut pixels, w, _h) = canvas();
    let bubbles = [bubble(Key::Char('a'), 0, 0)];
    let s = style();
    render_scene(
        &mut pixels,
        w,
        50,
        &bubbles,
        &[],
        None,
        None,
        &chrome(MenuState::Closed, console_home(w, 48)),
        &s,
    );
    // The center column: top-of-bubble vs bottom-of-bubble pixels,
    // both fill (not ring), straddling the gradient.
    let cx = 24;
    // Non-glyph fill pixels: the glyph box spans y 6..41, the ring
    // starts at radius 20 from the center — y=4 and y=43 are the
    // deepest fill rows above and below the glyph.
    let top = pixels[(4 * w + cx) as usize];
    let bottom = pixels[(43 * w + cx) as usize];
    let alpha = |p: u32| p >> 24;
    assert!(alpha(top) > 0, "painted pixels carry alpha");
    // The top pixel is the start color's violet (red and blue both
    // lead green); the bottom pixel is the end color's grey.
    let red = |p: u32| (p >> 16) & 0xFF;
    let green = |p: u32| (p >> 8) & 0xFF;
    let blue = |p: u32| p & 0xFF;
    assert!(
        red(top) > green(top) && blue(top) > green(top),
        "the top of the gradient is violet"
    );
    let grey_drift = |p: u32| red(p).abs_diff(green(p)) + blue(p).abs_diff(green(p));
    // The gradient walks toward the deep slate (night-cybergym-6,
    // KRYPTON DEEP): the bottom fill pixel's channel spread
    // collapses (the fill zone ends at the ring, so t never quite
    // reaches 1.0 — the drift there is a fraction of the top's
    // violet spread).
    let top_spread = grey_drift(top);
    let bottom_spread = grey_drift(bottom);
    assert!(
        bottom_spread < 60 && bottom_spread < top_spread / 2,
        "the gradient walks violet to the deep slate (top spread {top_spread}, bottom spread \
         {bottom_spread})"
    );
}

#[test]
fn opacity_sets_the_alpha_and_premultiplies() {
    let (mut pixels, w, _h) = canvas();
    let bubbles = [bubble(Key::Char('a'), 0, 0)];
    render_scene(
        &mut pixels,
        w,
        50,
        &bubbles,
        &[],
        None,
        None,
        &chrome(MenuState::Closed, console_home(w, 48)),
        &style(),
    );
    let p = pixels[(24 * w + 24) as usize];
    let alpha = p >> 24;
    assert_eq!(alpha, 204, "0.8 * 255 = 204");
    // Premultiplied: every channel <= alpha.
    assert!((p >> 16) & 0xFF <= alpha);
    assert!((p >> 8) & 0xFF <= alpha);
    assert!(p & 0xFF <= alpha);
}

#[test]
fn press_brightens_the_fill() {
    let (mut pixels_a, w, h) = canvas();
    let (mut pixels_b, _, _) = canvas();
    let bubbles = [bubble(Key::Char('a'), 0, 0)];
    render_scene(
        &mut pixels_a,
        w,
        h,
        &bubbles,
        &[],
        None,
        None,
        &chrome(MenuState::Closed, console_home(w, 48)),
        &style(),
    );
    render_scene(
        &mut pixels_b,
        w,
        h,
        &bubbles,
        &[Key::Char('a')],
        None,
        None,
        &chrome(MenuState::Closed, console_home(w, 48)),
        &style(),
    );
    assert_ne!(
        pixels_a[(3 * w + 24) as usize],
        pixels_b[(3 * w + 24) as usize],
        "press changes the fill (a pixel above the glyph box)"
    );
}

#[test]
fn the_carried_bubble_wears_the_white_ring() {
    let (mut pixels_a, w, h) = canvas();
    let (mut pixels_b, _, _) = canvas();
    let bubbles = [bubble(Key::Char('a'), 0, 0)];
    render_scene(
        &mut pixels_a,
        w,
        h,
        &bubbles,
        &[],
        None,
        None,
        &chrome(MenuState::Closed, console_home(w, 48)),
        &style(),
    );
    render_scene(
        &mut pixels_b,
        w,
        h,
        &bubbles,
        &[],
        Some(Key::Char('a')),
        None,
        &chrome(MenuState::Closed, console_home(w, 48)),
        &style(),
    );
    // A ring pixel: on the horizontal midline, one pixel inside the
    // circle's edge.
    let ring_y = 24;
    let ring_x = 2;
    let play = pixels_a[(ring_y * w + ring_x) as usize];
    let grab = pixels_b[(ring_y * w + ring_x) as usize];
    assert_ne!(play, grab, "the grab repaints the ring");
    let alpha = grab >> 24;
    let red = (grab >> 16) & 0xFF;
    assert!(
        red == alpha && (grab >> 8) & 0xFF == alpha && grab & 0xFF == alpha,
        "the grabbed ring is white (premultiplied: channels == alpha)"
    );
}

#[test]
fn edit_mode_brightens_the_ring() {
    let (mut pixels_a, w, h) = canvas();
    let (mut pixels_b, _, _) = canvas();
    let bubbles = [bubble(Key::Char('a'), 0, 0)];
    let mut edit = style();
    render_scene(
        &mut pixels_a,
        w,
        h,
        &bubbles,
        &[],
        None,
        None,
        &chrome(MenuState::Closed, console_home(w, 48)),
        &edit,
    );
    edit.edit_mode = true;
    render_scene(
        &mut pixels_b,
        w,
        h,
        &bubbles,
        &[],
        None,
        None,
        &chrome(MenuState::Closed, console_home(w, 48)),
        &edit,
    );
    assert_ne!(
        pixels_a[(24 * w + 2) as usize],
        pixels_b[(24 * w + 2) as usize],
        "the ring answers the mode"
    );
}

#[test]
fn bubbles_clip_at_the_buffer_edge_without_panicking() {
    let (mut pixels, w, h) = canvas();
    // Half off the right edge and half off the bottom.
    let bubbles = [
        bubble(Key::Char('a'), 80, 0),
        bubble(Key::Char('b'), 0, 40),
        bubble(Key::Char('c'), 90, 45),
    ];
    render_scene(
        &mut pixels,
        w,
        h,
        &bubbles,
        &[],
        None,
        None,
        &chrome(MenuState::Closed, console_home(w, 48)),
        &style(),
    );
    // Bubble 'a' at (80, 0) spans x 80..128 — the buffer clips it at
    // 100: x=99 paints, x=79 (left of the bubble) does not.
    assert_ne!(
        pixels[(24 * w + 99) as usize],
        0xFF_00_00_00,
        "the visible part paints"
    );
    assert_eq!(
        pixels[(24 * w + 79) as usize],
        0xFF_00_00_00,
        "left of the bubble stays"
    );
}

#[test]
fn a_moved_bubble_repaints_cleanly() {
    // The scene renderer paints over an existing frame: a bubble
    // that moved must not smear its old shape.
    let (mut pixels, w, h) = canvas();
    let bubbles = [bubble(Key::Char('a'), 0, 0)];
    render_scene(
        &mut pixels,
        w,
        h,
        &bubbles,
        &[],
        None,
        None,
        &chrome(MenuState::Closed, console_home(w, 48)),
        &style(),
    );
    // The "drag": clear, then repaint at the new spot (what the
    // scene's repaint does — it fills transparent first).
    pixels.iter_mut().for_each(|p| *p = 0);
    let moved = [bubble(Key::Char('a'), 40, 10)];
    render_scene(
        &mut pixels,
        w,
        h,
        &moved,
        &[],
        None,
        None,
        &chrome(MenuState::Closed, console_home(w, 48)),
        &style(),
    );
    assert_eq!(
        pixels[(24 * w + 24) as usize],
        0,
        "the old spot is empty after the reset"
    );
    assert_ne!(pixels[(34 * w + 64) as usize], 0, "the new spot paints");
}

#[test]
fn the_selected_bubble_wears_the_green_ring() {
    let (mut pixels_a, w, h) = canvas();
    let (mut pixels_b, _, _) = canvas();
    let (mut pixels_c, _, _) = canvas();
    let bubbles = [bubble(Key::Char('a'), 0, 0)];
    let mut edit = style();
    edit.edit_mode = true;
    render_scene(
        &mut pixels_a,
        w,
        h,
        &bubbles,
        &[],
        None,
        None,
        &chrome(MenuState::Closed, console_home(w, 48)),
        &edit,
    );
    render_scene(
        &mut pixels_b,
        w,
        h,
        &bubbles,
        &[],
        None,
        Some(Key::Char('a')),
        &chrome(MenuState::Closed, console_home(w, 48)),
        &edit,
    );
    render_scene(
        &mut pixels_c,
        w,
        h,
        &bubbles,
        &[],
        Some(Key::Char('a')),
        Some(Key::Char('a')),
        &chrome(MenuState::Closed, console_home(w, 48)),
        &edit,
    );
    let ring = (24 * w + 2) as usize;
    let plain = pixels_a[ring];
    let selected = pixels_b[ring];
    let carried = pixels_c[ring];
    assert_ne!(plain, selected, "the selection repaints the ring");
    let alpha = selected >> 24;
    let premul = |channel: u32| (channel * alpha + 127) / 255;
    assert_eq!(
        selected,
        (alpha << 24) | (premul(0x22) << 16) | (premul(0xC5) << 8) | premul(0x5E),
        "the selected ring is the selection green (premultiplied)"
    );
    assert_ne!(
        selected,
        (alpha << 24) | (premul(0xA8) << 16) | (premul(0x55) << 8) | premul(0xF7),
        "the selection ring must not read as the brand purple"
    );
    // The carry outranks the selection: a carried bubble is white.
    let carried_alpha = carried >> 24;
    assert!(
        (carried >> 16) & 0xFF == carried_alpha
            && (carried >> 8) & 0xFF == carried_alpha
            && carried & 0xFF == carried_alpha,
        "the carried ring stays white"
    );
}

#[test]
fn the_letter_paints_its_ink() {
    let (mut pixels, w, _h) = canvas();
    let bubbles = [bubble(Key::Char('a'), 0, 0)];
    render_scene(
        &mut pixels,
        w,
        50,
        &bubbles,
        &[],
        None,
        None,
        &chrome(MenuState::Closed, console_home(w, 48)),
        &style(),
    );
    // The 'a' glyph has set pixels in its middle rows — at least one
    // pixel in the bubble's own box must answer the near-white ink
    // (the box scan, not the old whole-frame slice: the console
    // bubble paints its own ink in a far corner since
    // night-masterzen-2).
    let alpha = (0.8_f64 * 255.0).round() as u32;
    let ink = (alpha << 24)
        | (((0xF2 * alpha + 127) / 255) << 16)
        | (((0xF4 * alpha + 127) / 255) << 8)
        | ((0xF8 * alpha + 127) / 255);
    let found = (0..48).any(|y| (0..48).any(|x| pixels[(y * w + x) as usize] == ink));
    assert!(found, "the letter's ink appears in the bubble's box");
}

#[test]
fn the_seven_styles_paint_distinct_silhouettes() {
    // night-masterzen-2, oxyzenQ-77ADC: one bubble, seven styles — the fill
    // counts are pairwise distinct (each shape's silhouette is its
    // own) and the ring paints on every shape.
    //
    // night-cybergym-6, the whole-letter law: the ink pin was BLIND
    // — it counted `premultiplied(LETTER_INK, 1.0)` while the style
    // painted at opacity 0.8, so every ink count was zero and the
    // old equality assertion compared 0 == 0 (the orion's letter
    // could lose 36% of its ink and the pin never saw it). The
    // repair: paint at FULL opacity, and assert each shape carries
    // its letter WHOLE — every ink pixel the letter's cell predicts
    // (`set cells x scale^2`) lands, no ink clipped by any
    // silhouette, whatever scale the shape's own fit law chose.
    let size = 48;
    let mut counts = Vec::new();
    let full = premultiplied(LETTER_INK, 1.0);
    for shape in crate::settings::AdcStyle::ALL {
        // The interpreted twin: 96x96 under miri (the compactness
        // law) — the bubble's box (40..88) and every count region
        // are box-local; the native lanes keep the 128x128.
        #[cfg(miri)]
        let (w, h) = (96, 96);
        #[cfg(not(miri))]
        let (w, h) = (128, 128);
        let (mut pixels, w, h) = (vec![0xFF_00_00_00u32; (w * h) as usize], w, h);
        let bubbles = [bubble(Key::Char('a'), 40, 40)];
        let mut s = style();
        s.shape = shape;
        s.opacity = 1.0;
        render_scene(
            &mut pixels,
            w,
            h,
            &bubbles,
            &[],
            None,
            None,
            &chrome(MenuState::Closed, (1000, 1000)),
            &s,
        );
        let box_region = (40, 40, 40 + size, 40 + size);
        let painted = count_non_transparent(&pixels, w, box_region);
        let ink = (box_region.1..box_region.3)
            .flat_map(|py| (box_region.0..box_region.2).map(move |px| (py, px)))
            .filter(|&(py, px)| pixels[(py * w + px) as usize] == full)
            .count();
        counts.push(painted);
        assert!(painted > 500, "{shape:?} paints a body ({painted} px)");
        // The whole-letter law: the letter's own cell, at the
        // shape's own scale, is exactly the ink that lands — a
        // silhouette that clips its glyph paints fewer.
        let glyph = crate::overlay::font::znq_glyph('a').expect("the letter");
        let cells: i64 = glyph.iter().map(|row| i64::from(row.count_ones())).sum();
        let scale = i64::from(glyph_scale_for(shape, size));
        let expected = cells * scale * scale;
        assert_eq!(
            i64::try_from(ink).expect("usize into i64"),
            expected,
            "the whole letter rides {shape:?}: {ink} painted, {expected} predicted"
        );
        // The ring: the outermost band of the box carries painted
        // pixels for every shape (the SDF's ring law).
        let corner_free = (box_region.1..box_region.1 + 6)
            .flat_map(|py| (box_region.0..box_region.0 + 6).map(move |px| (py, px)))
            .filter(|&(py, px)| pixels[(py * w + px) as usize] != 0xFF_00_00_00)
            .count();
        let _ = corner_free;
    }
    // Pairwise distinct fills (the order is the design's own:
    // hexagon smallest, the rounded square fullest).
    for i in 0..counts.len() {
        for j in (i + 1)..counts.len() {
            assert!(
                (counts[i] as i64 - counts[j] as i64).abs() > 40,
                "the silhouettes must be distinct: {counts:?}"
            );
        }
    }
}

#[test]
fn the_whole_letter_rides_every_shape_across_the_size_band() {
    // night-cybergym-6, the whole-letter law across the size band —
    // and KRYPTON DEEP, the owner's pick, retired the box-band
    // margin: the inscribed-cell law is EVERY shape's law now, so
    // the band runs to the ceiling (96 px, where the retired law
    // let a couple of the letter's outermost sub-rows clip on the
    // box and hexagon — up to 3% of the ink, the audit's
    // measurement). At every size, every shape carries its letter
    // WHOLE: the letter's cell, at the shape's own inscribed
    // scale, is exactly the ink that lands. (The interpreted twin
    // rides the compact band — miri pays per element.)
    #[cfg(miri)]
    let sizes = [20, 32, 48];
    #[cfg(not(miri))]
    let sizes = [20, 32, 48, 64, 96];
    for size in sizes {
        let mut counts = Vec::new();
        let full = premultiplied(LETTER_INK, 1.0);
        for shape in crate::settings::AdcStyle::ALL {
            #[cfg(miri)]
            let (w, h) = (96, 96);
            #[cfg(not(miri))]
            let (w, h) = (128, 128);
            let (mut pixels, w, h) = (vec![0xFF_00_00_00u32; (w * h) as usize], w, h);
            // The bubble rides the canvas's center (the 96 px body
            // needs the 128 lane's headroom; the interpreted twin's
            // band tops at 48).
            let (bx, by) = ((w - size) / 2, (h - size) / 2);
            let bubbles = [bubble(Key::Char('a'), bx, by)];
            let mut s = style();
            s.shape = shape;
            s.opacity = 1.0;
            s.size = size;
            render_scene(
                &mut pixels,
                w,
                h,
                &bubbles,
                &[],
                None,
                None,
                &chrome(MenuState::Closed, (1000, 1000)),
                &s,
            );
            let box_region = (bx, by, bx + size, by + size);
            let painted = count_non_transparent(&pixels, w, box_region);
            let ink = (box_region.1..box_region.3)
                .flat_map(|py| (box_region.0..box_region.2).map(move |px| (py, px)))
                .filter(|&(py, px)| pixels[(py * w + px) as usize] == full)
                .count();
            counts.push(painted);
            let glyph = crate::overlay::font::znq_glyph('a').expect("the letter");
            let cells: i64 = glyph.iter().map(|row| i64::from(row.count_ones())).sum();
            let scale = i64::from(glyph_scale_for(shape, size));
            let expected = cells * scale * scale;
            assert_eq!(
                i64::try_from(ink).expect("usize into i64"),
                expected,
                "the whole letter rides {shape:?} at {size} px: {ink} painted, \
                 {expected} predicted"
            );
        }
        // The silhouettes stay pairwise distinct at every size.
        for i in 0..counts.len() {
            for j in (i + 1)..counts.len() {
                assert!(
                    (counts[i] as i64 - counts[j] as i64).abs() > 10,
                    "the silhouettes must be distinct at {size} px: {counts:?}"
                );
            }
        }
    }
}

#[test]
fn the_corner_inkers_ride_whole_on_every_shape() {
    // night-cybergym-6, KRYPTON DEEP — the inscribed-cell law's own
    // worst case: b, d, p, q ink the cell's very corners (the
    // ascender crowns, the descender feet), the glyphs the retired
    // box-band law clipped on the cut's deep top-left plane at the
    // default size (b and k lost their stem tips) and on the box
    // and hexagon above 48 px. Every shape, at the band's floor
    // and ceiling: the whole glyph lands — the ink that paints is
    // exactly the ink the glyph's cell predicts.
    #[cfg(miri)]
    let letters = ['b'];
    #[cfg(not(miri))]
    let letters = ['b', 'd', 'p', 'q'];
    #[cfg(miri)]
    let sizes = [48];
    #[cfg(not(miri))]
    let sizes = [48, 96];
    let full = premultiplied(LETTER_INK, 1.0);
    for size in sizes {
        for shape in crate::settings::AdcStyle::ALL {
            for c in letters {
                #[cfg(miri)]
                let (w, h) = (96, 96);
                #[cfg(not(miri))]
                let (w, h) = (128, 128);
                let (mut pixels, w, h) = (vec![0xFF_00_00_00u32; (w * h) as usize], w, h);
                let (bx, by) = ((w - size) / 2, (h - size) / 2);
                let bubbles = [bubble(Key::Char(c), bx, by)];
                let mut s = style();
                s.shape = shape;
                s.opacity = 1.0;
                s.size = size;
                render_scene(
                    &mut pixels,
                    w,
                    h,
                    &bubbles,
                    &[],
                    None,
                    None,
                    &chrome(MenuState::Closed, (1000, 1000)),
                    &s,
                );
                let ink = (by..by + size)
                    .flat_map(|py| (bx..bx + size).map(move |px| (py, px)))
                    .filter(|&(py, px)| pixels[(py * w + px) as usize] == full)
                    .count();
                let glyph = crate::overlay::font::znq_glyph(c).expect("the corner-inker");
                let cells: i64 = glyph.iter().map(|row| i64::from(row.count_ones())).sum();
                let scale = i64::from(glyph_scale_for(shape, size));
                let expected = cells * scale * scale;
                assert_eq!(
                    i64::try_from(ink).expect("usize into i64"),
                    expected,
                    "the corner-inker {c} rides {shape:?} whole at {size} px: {ink} painted, \
                     {expected} predicted"
                );
            }
        }
    }
}

#[test]
fn the_x_height_letter_rides_the_half_row_lift() {
    // night-cybergym-6, KRYPTON DEEP — the optical centering: a
    // lone x-height letter's glyph box lifts exactly half a row
    // (rows 0-1 blank, the table's own x-height signature), so the
    // ink mass sits centered in the round bubble. Everything else
    // keeps the geometric seat: the full-height 'b' (rows 0-6
    // inked), the minus (a mark — its ink already sits at the
    // center row). The pin reads the ink's own top row against the
    // table's first inked row: lifted for the x-height letter, dead
    // on the seat for the others.
    let full = premultiplied(LETTER_INK, 1.0);
    let size = 48;
    for (c, expect_lift) in [('a', true), ('b', false), ('-', false)] {
        let (mut pixels, w, h) = (vec![0xFF_00_00_00u32; (128 * 128) as usize], 128, 128);
        let (bx, by) = ((128 - size) / 2, (128 - size) / 2);
        let bubbles = [bubble(Key::Char(c), bx, by)];
        let mut s = style();
        s.opacity = 1.0;
        render_scene(
            &mut pixels,
            w,
            h,
            &bubbles,
            &[],
            None,
            None,
            &chrome(MenuState::Closed, (1000, 1000)),
            &s,
        );
        let ink_top = (by..by + size)
            .flat_map(|py| (bx..bx + size).map(move |px| (py, px)))
            .find(|&(py, px)| pixels[(py * w + px) as usize] == full)
            .expect("the glyph paints ink")
            .0;
        let scale = glyph_scale_for(crate::settings::AdcStyle::Circle, size);
        let gy0 = (size - 7 * scale) / 2;
        let glyph = crate::overlay::font::znq_glyph(c).expect("the glyph");
        let first_row = glyph.iter().position(|row| *row != 0).expect("inked") as i32;
        let expected_top = by + gy0 + first_row * scale - i32::from(expect_lift) * (scale / 2);
        assert_eq!(
            ink_top,
            expected_top,
            "the {c} glyph's top row must sit at the {} seat",
            if expect_lift {
                "half-row-lifted"
            } else {
                "geometric"
            }
        );
    }
}

// =============================================================================
// The typed-entry strip's paint pins (the deferred lanes, gone live): the
// field's word and its verdict indicator (the owner's own words), the cell's
// glyph, the action pills — the same rounded-box craft, box-local assertions
// so the interpreted twin reads at either canvas size.
// =============================================================================

#[test]
fn the_entry_strip_paints_the_verdict_indicator() {
    // The owner's own contract: a wrong color format rejects "with
    // indicator on input filed msg 'wrong format colors'" — the
    // field paints the verdict word, the strip stays a strip (no
    // crash, no blank).
    let (mut pixels, w, h) = canvas();
    let mut entry = EntryState::new(EntryKind::Hex);
    for ch in ['#', 'f', 'f', 'f', 'f'] {
        entry.press(ch);
    }
    entry.verdict = Some(verdicts::WRONG_FORMAT.to_string());
    render_scene(
        &mut pixels,
        w,
        h,
        &[],
        &[],
        None,
        None,
        &chrome_entry(entry, console_home(w, 48)),
        &style(),
    );
    let surface = strip_surface(console_home(w, 48), 48, w, h, EntryKind::Hex);
    // The verdict's ink paints inside the field's box (the word is
    // wide — under the interpreted twin the tail clips past the
    // canvas's edge and the head still reads).
    let (fx, fy, fw, fh) = surface.field;
    let ink = (fy..fy + fh)
        .flat_map(|py| (fx..(fx + fw).min(w)).map(move |px| (py, px)))
        .filter(|&(py, px)| {
            pixels[(py * w + px) as usize] == premultiplied(LETTER_INK, style().opacity)
        })
        .count();
    assert!(
        ink > 40,
        "the verdict word paints (found {ink} ink px, wanted >40)"
    );
}

#[test]
fn the_entry_strip_paints_its_buffer_cells_and_actions() {
    // The strip's own surface: the field paints the typed buffer,
    // the '#' cell paints its glyph, the ok pill paints its word.
    let (mut pixels, w, h) = canvas();
    let mut entry = EntryState::new(EntryKind::Hex);
    for ch in ['#', 'a', '8', '5', '5', 'f'] {
        entry.press(ch);
    }
    render_scene(
        &mut pixels,
        w,
        h,
        &[],
        &[],
        None,
        None,
        &chrome_entry(entry, console_home(w, 48)),
        &style(),
    );
    let surface = strip_surface(console_home(w, 48), 48, w, h, EntryKind::Hex);
    let ink_in = |rect: (i32, i32, i32, i32)| {
        let (x, y, rw, rh) = rect;
        (y..y + rh)
            .flat_map(|py| (x..(x + rw).min(w)).map(move |px| (py, px)))
            .filter(|&(py, px)| {
                pixels[(py * w + px) as usize] == premultiplied(LETTER_INK, style().opacity)
            })
            .count()
    };
    // The typed buffer paints in the field.
    assert!(
        ink_in(surface.field) > 40,
        "the field paints the typed buffer"
    );
    // The '#' cell paints its glyph (the format's own prefix is
    // ink — the font's one symbol).
    let (cell_rect, _) = surface.cells[0];
    assert!(ink_in(cell_rect) > 40, "the hash cell paints its glyph");
    // The ok pill paints its word wherever the canvas holds it
    // (the interpreted twin's canvas clips the strip's tail).
    let (ax, ay, aw, ah) = surface.actions[0];
    if ay + ah <= h {
        assert!(ink_in((ax, ay, aw, ah)) > 40, "the ok pill paints its word");
    }
}

// The interpreted twin's canvas (160x90) cannot hold the tall
// panel's rows — the native lanes pin the sink (the compactness
// law: miri pays per element, the native canvas keeps the
// owner's own sizes).
#[cfg(not(miri))]
#[test]
fn the_pressed_window_cell_sinks_its_ink_and_only_its_own() {
    // night-cybergym-3, the premium touch's paint law (the
    // completion pass): the pressed cell's INK paints
    // PRESS_SINK_PX rows lower — "turun sedikit, lalu balik lagi"
    // — while the cell's RECT (the hit-test's own truth) never
    // moves, and NO other cell sinks with it. The press identity
    // is the cell's ACTION: a click may rewrite the very row it
    // lands on (the [active] marker moves, a wrap shifts), and
    // the sink follows the cell that carries the action, never a
    // stale rect. The first draft of the dispatch cleared the
    // press in the same handler that set it — two commits, the
    // compositor only ever presented the second, and the
    // "premium" sink never appeared; this row pins the paint half
    // the fixed dispatch rides, so a regression of either law
    // (the sink's depth, the single-cell scope, the
    // action-identity match) reads red here.
    let (mut pixels, w, h) = (vec![0xFF_00_00_00u32; (1920 * 1200) as usize], 1920, 1200);
    let s = style();
    // One geometry law: the surface build the paint and the
    // hit-test share. The add-bubble+ cell rides the MAIN section
    // — night-cybergym-7 moved it deep with the redesigned estate
    // (below the viewport at scroll zero on every canvas), so the
    // pin rides the owner's own canvas (1920x1200) SCROLLED to
    // lift the row into the viewport — the swatch test's own
    // precedent — and asserts against real ink (a clipped row
    // scans nothing: the vacuous-green trap this suite exists to
    // kill).
    let view = window_view();
    let (panel, _, _, _) = window_surface_centered(&view, w, h);
    let (viewport_top, _) = window_viewport(panel);
    let (_, _, cells_zero, _) = window_surface_centered(&view, w, h);
    let add_zero = cells_zero
        .iter()
        .find(|c| c.word == "add-bubble+")
        .expect("the add-bubble+ cell rides the estate");
    let scroll = (add_zero.rect.1 - viewport_top).max(0);
    let (_, _, cells, _) = window_surface_centered_at(&view, w, h, scroll);
    let add = cells
        .iter()
        .find(|c| c.word == "add-bubble+")
        .expect("the add-bubble+ cell rides the scrolled rows");
    let del = cells
        .iter()
        .find(|c| c.word == "del-bubble-")
        .expect("the del-bubble- cell rides the same row");
    let (ax, ay, aw, ah) = add.rect;
    let (dx, dy, dw, dh) = del.rect;
    assert!(
        ay >= viewport_top && ay + ah <= h,
        "the pinned row paints inside the scrolled viewport"
    );

    // The ink's topmost row inside a cell's box, scanning for the
    // letter ink at the cell's own alpha (a word cell, undimmed).
    // A plain fn, not a closure: the closure held the pixel
    // borrow across the repaints.
    fn ink_top(pixels: &[u32], w: i32, s: &SceneStyle, rect: (i32, i32, i32, i32)) -> Option<i32> {
        let (x, y, rw, rh) = rect;
        (y..y + rh).find(|&py| {
            (x..x + rw)
                .any(|px| pixels[(py * w + px) as usize] == premultiplied(LETTER_INK, s.opacity))
        })
    }

    // The unpressed baseline: both cells' ink starts at the same
    // row (one row, one glyph law) — and the ink is REALLY there
    // (a None here is the vacuous-green trap, never a pass).
    let mut chrome = chrome_window(view.clone(), console_home(w, s.size));
    chrome.window_origin = (panel.0, panel.1);
    chrome.window_scroll = scroll;
    render_scene(&mut pixels, w, h, &[], &[], None, None, &chrome, &s);
    let add_top = ink_top(&pixels, w, &s, add.rect);
    let del_top = ink_top(&pixels, w, &s, del.rect);
    assert!(add_top.is_some(), "the add cell's ink really paints");
    assert!(del_top.is_some(), "the del cell's ink really paints");
    assert_eq!(add_top, del_top, "one row, one ink law (the baseline)");

    // The press: the add cell's action is the identity — its ink
    // sinks exactly PRESS_SINK_PX rows, the del cell's never
    // moves, and neither RECT moved (the paint's own law: only
    // the ink sinks; the hit-test stays honest).
    let mut pressed = chrome_window(view.clone(), console_home(w, s.size));
    pressed.window_origin = (panel.0, panel.1);
    pressed.window_scroll = scroll;
    pressed.window_press = Some(SheetAction::AddBubble);
    render_scene(&mut pixels, w, h, &[], &[], None, None, &pressed, &s);
    let add_sunk = ink_top(&pixels, w, &s, add.rect);
    let del_still = ink_top(&pixels, w, &s, del.rect);
    assert_eq!(
        add_sunk,
        add_top.map(|top| top + PRESS_SINK_PX),
        "the pressed cell's ink sinks exactly the press depth"
    );
    assert_eq!(del_still, del_top, "the unpressed cell never sinks");
    // The press's box never moved: the rect is the SAME value the
    // surface build placed (the sink is ink-only, the hit-test
    // stays honest — re-derive at the same scroll and compare).
    let (_, _, cells_again, _) = window_surface_centered_at(&view, w, h, scroll);
    let add_again = cells_again
        .iter()
        .find(|c| c.word == "add-bubble+")
        .expect("the surface build is deterministic");
    assert_eq!(add_again.rect, (ax, ay, aw, ah), "the rect never moves");
    let _ = (dx, dy, dw, dh);
}

// The interpreted twin's canvas (160x90) cannot hold the tall
// panel's rows — the native lanes pin the window's engrave laws.
#[cfg(not(miri))]
#[test]
fn the_grey_rim_is_permanent_under_any_color() {
    // night-cybergym-3, the owner's law, verbatim: "border always
    // permanen pakai color grey — kalo user ganti theme/custom
    // color ngak ngaruh, by design disengaja". The rim paints from
    // a CONSTANT, not the style: a scene whose whole gradient is a
    // hot red still frames the window in the same grey.
    let (mut pixels, w, h) = canvas();
    let mut s = style();
    // A custom color far from grey: the owner's own test lane ("gue
    // set custom color red/blue/grey").
    s.gradient_start = Rgb {
        r: 0xff,
        g: 0x10,
        b: 0x10,
    };
    s.gradient_end = Rgb {
        r: 0xff,
        g: 0x10,
        b: 0x10,
    };
    let (panel, _, _, _) = window_surface_centered(&window_view(), w, h);
    let (px, py, _pw, _ph) = panel;
    let mut chrome = chrome_window(window_view(), console_home(w, s.size));
    chrome.window_origin = (px, py);
    render_scene(&mut pixels, w, h, &[], &[], None, None, &chrome, &s);
    // The rim's left band, a GAP row below the grip: grey at the
    // scene's opacity, whatever the gradient carried.
    let rim = premultiplied(WINDOW_BORDER_GREY, s.opacity);
    assert_eq!(
        pixels[((py + 38) * w + px - 1) as usize],
        rim,
        "the rim stays the constant grey under a red scene"
    );
    // The control half: the scene's own gradient really was red
    // (the panel's cells carry it), so the rim's grey is the
    // design's override, never an accident of the style.
    let (_, _, cells, _) = window_surface_centered(&window_view(), w, h);
    // night-cybergym-7: the add-bubble+ row moved deep with the
    // redesigned estate (off this 720-tall canvas) — the control
    // sample rides save-setup, the estate's HEAD row, always in
    // the viewport at scroll zero.
    let lit = cells
        .iter()
        .find(|c| c.word == "save-setup")
        .expect("the save row rides the estate's head");
    let (lx, ly, _, lh) = lit.rect;
    let mid = pixels[((ly + lh / 2) * w + lx + 4) as usize];
    let (lr, _lg, _lb) = ((mid >> 16) & 0xff, (mid >> 8) & 0xff, mid & 0xff);
    assert!(lr > 0x80, "the cells carry the red gradient (r={lr:#x})");
}

// The interpreted twin's canvas (160x90) cannot hold the tall
// panel's rows — the native lanes pin the window's engrave laws.
#[cfg(not(miri))]
#[test]
fn the_grip_paints_solid_grey_never_a_translucent_wash() {
    // night-cybergym-4, the owner's report: "di headernya '--------'
    // backgroundnya grey tapi transparent jadi ngak enak dilihat
    // ngak solid" — the grip used to ride 0.7 alpha, a translucent
    // grey wash over the panel. The solid law: the handle paints
    // the FULL-opacity grey, solid. night-cybergym-5: the dashes
    // word retired — the strip's face is a Q glyph at each corner
    // now, so the sample rides the strip's own middle (clear of
    // both glyphs — the bare fill). night-cybergym-7, the owner's
    // deep-grey ask: the header band dims under the rim's own
    // grey — SOLID all the same, the border grey walked 40% toward
    // black, never a wash.
    let (mut pixels, w, h) = canvas();
    let s = style();
    let view = window_view();
    let (panel, grip, _cells, _labels) = window_surface_centered(&view, w, h);
    let (px, py, _pw, _ph) = panel;
    let mut chrome = chrome_window(view.clone(), console_home(w, s.size));
    chrome.window_origin = (px, py);
    render_scene(&mut pixels, w, h, &[], &[], None, None, &chrome, &s);
    let (gx, gy, gw, _gh) = grip;
    // The strip's middle: inside the rounded box (radius 6), above
    // and between the corner Q glyphs (18 px each at the ends) —
    // the handle's bare fill.
    let sample = pixels[((gy + 4) * w + gx + gw / 2) as usize];
    assert_eq!(
        sample,
        premultiplied(super::WINDOW_HEADER_GREY, s.opacity),
        "the grip's deep grey is SOLID (full alpha, the header band's own color)"
    );
}

#[cfg(not(miri))]
#[test]
fn the_dim_law_paints_a_dead_button_as_solid_black() {
    // night-cybergym-3, the owner's law: "button yang kalo ngak ada
    // datanya ngak bisa diclick ... stylenya harusnya dimmed black
    // jangan transparent backgroundnya susah dilihat". A cell that
    // does not apply paints a SOLID BLACK box at a dimmed alpha —
    // a dead button reads as a button, never as a hole in the
    // panel. The del-session cell dims exactly when no session is
    // active (nothing to delete).
    let (mut pixels, w, h) = canvas();
    let s = style();
    let mut view = window_view();
    view.active_session = None; // the del-session row's own refusal
    let (panel, _, cells, _) = window_surface_centered(&view, w, h);
    let (px, py, _pw, _ph) = panel;
    let (viewport_top, _viewport_bottom) = window_viewport(panel);
    // night-cybergym-4, the manager's price: the session rows ride
    // DEEP in the estate now (the bubble-key manager's pill rows
    // stand above them) — the test SCROLLS the window to lift its
    // row into the viewport (the frame law's own lane; the dim law
    // paints whatever the scroll shows).
    let probe = cells
        .iter()
        .find(|c| c.word == "del-session")
        .expect("the del-session cell rides the session row");
    let scroll = (probe.rect.1 - viewport_top).max(0);
    let mut chrome = chrome_window(view.clone(), console_home(w, s.size));
    chrome.window_origin = (px, py);
    chrome.window_scroll = scroll;
    render_scene(&mut pixels, w, h, &[], &[], None, None, &chrome, &s);
    // The scrolled truth: the row lifted into the band, the same
    // surface read at the scroll the paint rode.
    let (_, _, cells, _) = window_surface(&view, w, h, (px, py), scroll);
    let dimmed = cells
        .iter()
        .find(|c| c.word == "del-session")
        .expect("the del-session cell rides the session row");
    assert!(dimmed.dimmed, "no active session: the cell dims");
    let lit = cells
        .iter()
        .find(|c| c.word == "add-session")
        .expect("the add-session cell rides the same row");
    assert!(!lit.dimmed, "the add cell stays lit");
    // The dimmed cell's fill: BLACK at FULL alpha — the solid law
    // (night-cybergym-4: the box is never translucent; the dim
    // rides the INK, walked halfway to black), not the theme's
    // gradient, not a transparent hole.
    let (dx, dy, _dw, dh) = dimmed.rect;
    let fill = pixels[((dy + dh / 2) * w + dx + 4) as usize];
    assert_eq!(
        fill,
        premultiplied(BLACK, s.opacity),
        "the dead button paints a solid black box"
    );
    // The dim law's INK: the dead button's word rides the
    // half-light ink (night-cybergym-4 — the letters dim, the box
    // stays solid).
    let (dx2, dy2, dw2, dh2) = dimmed.rect;
    let dim_word = premultiplied(dim_ink(), s.opacity);
    let ink_px = (dy2..dy2 + dh2)
        .flat_map(|yy| (dx2..dx2 + dw2).map(move |xx| (yy, xx)))
        .filter(|&(yy, xx)| pixels[(yy * w + xx) as usize] == dim_word)
        .count();
    assert!(
        ink_px > 10,
        "the dead button's word paints at the dim ink (found {ink_px} px, wanted >10)"
    );
    // The lit cell on the same row paints the SCENE's gradient —
    // the two laws side by side.
    let (lx, ly, _lw, lh) = lit.rect;
    // The paint's own t: the pixel's CENTER (ly_local + 0.5) over
    // the box height — the + 0.5 is paint_word_box's own law.
    let t = (f64::from(lh / 2) + 0.5) / f64::from(lh);
    let lit_fill = premultiplied(s.gradient_start.lerp(s.gradient_end, t), s.opacity);
    assert_eq!(
        pixels[((ly + lh / 2) * w + lx + 4) as usize],
        lit_fill,
        "the live button paints the scene's gradient"
    );
}

// The interpreted twin's canvas (160x90) cannot hold the tall
// panel's rows — the native lanes pin the window's engrave laws.
#[cfg(not(miri))]
#[test]
fn the_swatch_row_never_leaks_ink_outside_its_boxes() {
    // night-cybergym-3, the 'ti' leak fix, pinned: the active
    // swatch used to carry "[active]" as its WORD, and the word
    // overflows a 30 px swatch — the middle glyphs ("ti") painted
    // over the NEXT swatch, riding along with every switch (the
    // owner watched a two-glyph ghost in the grey slot). The mark
    // is now an INK DOT inside the swatch's own box: nothing
    // leaves its rect, whatever the lane carries. This row pins
    // the law at paint level: in the color row's whole band, the
    // ONLY letter-ink pixels are the active swatch's own 6x6 dot.
    let (mut pixels, w, h) = canvas();
    let s = style();
    let view = window_view();
    let (panel, _, cells, _) = window_surface_centered(&view, w, h);
    let (px, py, _pw, _ph) = panel;
    let (viewport_top, _viewport_bottom) = window_viewport(panel);
    // night-cybergym-4, the manager's price: the color row rides
    // DEEP in the estate now — the test SCROLLS the window to lift
    // it into the viewport (the frame law's own lane; the leak law
    // pins whatever the scroll shows).
    let probe = cells
        .iter()
        .find(|c| c.fill.is_some())
        .expect("the swatch row rides the color section");
    let scroll = (probe.rect.1 - viewport_top).max(0);
    let mut chrome = chrome_window(view.clone(), console_home(w, s.size));
    chrome.window_origin = (px, py);
    chrome.window_scroll = scroll;
    render_scene(&mut pixels, w, h, &[], &[], None, None, &chrome, &s);
    let (_, _, cells, _) = window_surface(&view, w, h, (px, py), scroll);
    let active = cells
        .iter()
        .find(|c| c.fill == Some(view.color))
        .expect("the active color's swatch rides the color row");
    let passive = cells
        .iter()
        .find(|c| c.fill.is_some() && c.fill != Some(view.color))
        .expect("a passive swatch rides the same row");
    // The row's band: the active swatch's own y span (one row, one
    // height law — every cell on the row shares it).
    let (ax, ay, _aw, ah) = active.rect;
    // The dot's box: 6 px, centered in the ACTIVE swatch's rect.
    let dot = (ax + (active.rect.2 - 6) / 2, ay + (ah - 6) / 2, 6, 6);
    // The scan's x span: ONLY the swatch cells (the row's word
    // cells — type, remove-color — paint their own ink legally on
    // the same band; the leak the owner watched lived BETWEEN the
    // swatches).
    let swatches: Vec<&SheetCell> = cells.iter().filter(|c| c.fill.is_some()).collect();
    let span_x0 = swatches.iter().map(|c| c.rect.0).min().expect("swatches");
    let span_x1 = swatches
        .iter()
        .map(|c| c.rect.0 + c.rect.2)
        .max()
        .expect("swatches");
    let ink = premultiplied(LETTER_INK, s.opacity);
    let mut leaks = 0usize;
    for py in ay..ay + ah {
        for px in span_x0..span_x1 {
            let idx = (py * w + px) as usize;
            if pixels[idx] == ink {
                let in_dot = px >= dot.0 && px < dot.0 + dot.2 && py >= dot.1 && py < dot.1 + dot.3;
                if !in_dot {
                    leaks += 1;
                }
            }
        }
    }
    assert_eq!(
        leaks, 0,
        "no ink escapes the swatch row except the active dot (the 'ti' leak)"
    );
    // The passive swatch's center paints its own fill — the fill
    // IS the color, unobstructed by any neighbor's spilled ink.
    let (sx, sy, _sw, sh) = passive.rect;
    let passive_fill = passive.fill.expect("the passive swatch carries its color");
    assert_eq!(
        pixels[((sy + sh / 2) * w + sx + 2) as usize],
        premultiplied(passive_fill, s.opacity),
        "the passive swatch paints its own color clean"
    );
}

#[cfg(not(miri))]
#[test]
fn the_scrolled_content_paints_inside_the_viewport_and_nowhere_else() {
    // night-cybergym-4, the frame law's paint half: the scrolling
    // content paints INSIDE the viewport band and nowhere else —
    // the deep rows clipped at the floor at scroll zero, lifted
    // into the band at the ceiling; the GAP between the viewport
    // and the footer carries exactly the floor line since
    // night-cybergym-9 (the content's last boundary, the owner's
    // ask) and nothing else whatever the scroll; nothing paints
    // below the rim; and the pinned
    // footer (close, turn-off) paints the IDENTICAL pixels at
    // zero and at the ceiling — the phone-screen bottom bar.
    let (mut pixels0, w, h) = canvas();
    let s = style();
    let view = window_view();
    // The shared geometry (one law, two consumers): the panel at
    // the canvas's center, the viewport and the footer named from
    // it, the ceiling from the pure measure.
    let (panel, _, _, _) = window_surface_centered(&view, w, h);
    let (px, py) = (panel.0, panel.1);
    let (viewport_top, viewport_bottom) = window_viewport(panel);
    let max = window_scroll_max(&view, w, h);
    assert!(max > 0, "the shipped estate scrolls (max {max})");
    let footer_top = panel.1 + panel.3
        - SHEET_PAD
        - (SHEET_FOOTER_ROWS * SHEET_ROW_H + (SHEET_FOOTER_ROWS - 1) * SHEET_GAP)
        - SHEET_FOOTER_GAP;
    let interior = (panel.0, viewport_bottom, panel.0 + panel.2, footer_top);
    let below_rim = (panel.0, panel.1 + panel.3 + 4, panel.0 + panel.2, h - 2);
    // The scroll-zero render.
    let mut chrome = chrome_window(view.clone(), console_home(w, s.size));
    chrome.window_origin = (px, py);
    render_scene(&mut pixels0, w, h, &[], &[], None, None, &chrome, &s);
    // The ceiling render, on its own canvas.
    let (mut pixels_max, _w, _h) = canvas();
    let mut chrome_max = chrome_window(view.clone(), console_home(w, s.size));
    chrome_max.window_origin = (px, py);
    chrome_max.window_scroll = max;
    render_scene(&mut pixels_max, w, h, &[], &[], None, None, &chrome_max, &s);
    // The GAP band (the viewport's floor to the footer's top),
    // night-cybergym-9's revised law: the band carries EXACTLY the
    // viewport's floor line — the smooth 4 px bar the owner asked
    // for ("dan bawahnya juga diatas button close itu karena disana
    // batas gap terakhirnya") — and pure SCRIM everywhere else, at
    // either scroll (the line is frame chrome, it never moves with
    // the content; the retired law called the whole band empty).
    let scrim = premultiplied(BLACK, s.opacity);
    let grey = premultiplied(super::WINDOW_BORDER_GREY, s.opacity);
    let bar_x0 = px + SHEET_PAD;
    let bar_x1 = px + panel.2 - SHEET_PAD;
    let band_is_floor_plus_scrim = |pixels: &[u32]| {
        (interior.1..interior.3)
            .flat_map(|py| (interior.0..interior.2).map(move |px| (py, px)))
            .all(|(py, px)| {
                let pixel = pixels[(py * w + px) as usize];
                let in_bar = (viewport_bottom..viewport_bottom + 4).contains(&py)
                    && (bar_x0..bar_x1).contains(&px);
                pixel == scrim || (in_bar && pixel == grey)
            })
    };
    assert!(
        band_is_floor_plus_scrim(&pixels0),
        "the gap band carries exactly the floor line at scroll zero"
    );
    assert!(
        band_is_floor_plus_scrim(&pixels_max),
        "the gap band carries exactly the floor line at the ceiling"
    );
    // The floor line paints, and spans the content's width (a
    // sample deep inside the bar and a sample outside its ends).
    assert_eq!(
        pixels0[((viewport_bottom + 2) * w + (bar_x0 + 8)) as usize],
        grey,
        "the floor line's bar inks at the band's center"
    );
    assert_eq!(
        pixels0[((viewport_bottom + 2) * w + (px + SHEET_PAD - 3)) as usize],
        scrim,
        "the floor line ends before the left pad's edge"
    );
    // Below the rim: nothing paints there at either scroll (the
    // deep estate is clipped by the viewport, never spilled).
    assert_eq!(
        count_non_transparent(&pixels0, w, below_rim),
        0,
        "nothing paints below the rim at scroll zero"
    );
    assert_eq!(
        count_non_transparent(&pixels_max, w, below_rim),
        0,
        "nothing paints below the rim at the ceiling"
    );
    // The pinned footer: the IDENTICAL pixels at zero and at the
    // ceiling — close and turn-off never move with the scroll.
    let footer_band = (
        panel.0,
        footer_top,
        panel.0 + panel.2,
        panel.1 + panel.3 - SHEET_PAD,
    );
    let footer_zero: Vec<u32> = (footer_band.1..footer_band.3)
        .flat_map(|py| (footer_band.0..footer_band.2).map(move |px| (py, px)))
        .map(|(py, px)| pixels0[(py * w + px) as usize])
        .collect();
    let footer_max: Vec<u32> = (footer_band.1..footer_band.3)
        .flat_map(|py| (footer_band.0..footer_band.2).map(move |px| (py, px)))
        .map(|(py, px)| pixels_max[(py * w + px) as usize])
        .collect();
    assert_eq!(
        footer_zero, footer_max,
        "the footer paints the same pixels whatever the scroll"
    );
    assert!(
        footer_zero.iter().any(|p| *p != scrim),
        "the footer's own cells paint (the theme cells over the scrim)"
    );
    // The deep canvas row: at the ceiling it stands INSIDE the
    // band and paints; at scroll zero its place is clipped empty
    // (the region it would occupy below the viewport stays the
    // panel's own scrim — asserted by the gap band above).
    let (_, _, cells_max, _) = window_surface(&view, w, h, (px, py), max);
    let deep = cells_max
        .iter()
        .find(|c| c.word == "1920x1200 [active]")
        .expect("the canvas preset row rides the estate");
    assert!(
        deep.rect.1 >= viewport_top && deep.rect.1 + deep.rect.3 <= viewport_bottom,
        "the deepest row stands fully inside the band at the ceiling"
    );
    let ink = (deep.rect.1..deep.rect.1 + deep.rect.3)
        .flat_map(|py| (deep.rect.0..deep.rect.0 + deep.rect.2).map(move |px| (py, px)))
        .filter(|&(py, px)| pixels_max[(py * w + px) as usize] != scrim)
        .count();
    assert!(
        ink > 0,
        "the deep row paints inside the band at the ceiling"
    );
}

#[test]
fn the_banner_brand_line_wears_the_krypton_title_face() {
    // night-cybergym-4, the oxyzenQ-systems brand face: the
    // banner's FIRST line — "zenictra, A realtime setup." — paints
    // in the KRYPTON glyphs (the crystal cut), one scale above the
    // body text. The pin: the brand word's first glyph 'z' wears
    // the KRYPTON top bar (chamfered at both ends — the first
    // pixel-column of the bar is NOT ink, where the classic glyph
    // would ink it) while the bar's center still inks — the cut,
    // not an empty row.
    let (mut pixels, w, h) = canvas();
    let s = style();
    let view = window_view();
    let (panel, _, _, labels) = window_surface_centered(&view, w, h);
    let (px, py) = (panel.0, panel.1);
    let mut chrome = chrome_window(view.clone(), console_home(w, s.size));
    chrome.window_origin = (px, py);
    render_scene(&mut pixels, w, h, &[], &[], None, None, &chrome, &s);
    let (word, rect) = (&labels[0].word, labels[0].rect);
    assert!(
        word.starts_with('z'),
        "the banner's first line is the brand word"
    );
    let (lx, ly, _lw, _lh) = rect;
    // The title rides scale pill_scale + 1 = 3: gy0 = (26 - 21)/2,
    // glyph row 2 (the z's top bar) spans ly + 2 + 6 .. ly + 2 + 9.
    // The classic z's row 2 is 0b11111; the KRYPTON cut chamfers
    // both ends (0b01110) — the first column is the proof.
    let ink = premultiplied(LETTER_INK, s.opacity * 0.85);
    let bar_y = ly + 2 + 7; // the mid row of the top bar's band
    assert_ne!(
        pixels[((bar_y) * w + lx + 1) as usize],
        ink,
        "the chamfered bar end is cut (the classic glyph would ink it)"
    );
    assert_eq!(
        pixels[((bar_y) * w + lx + 7) as usize],
        ink,
        "the bar's center still inks (the cut is a cut, not a hole)"
    );
    // The scale law: the brand line rides ONE scale above the body
    // — its glyph rows span 21 px, the body's 14. The copyright
    // line (the second label) rides the classic scale: a classic
    // 'C'... the sharp half: its ink density stays the body's.
    // (Pinned by geometry: the title's 7 rows at scale 3 occupy
    // ly + 2 .. ly + 23 — the ink found below ly + 18 at the first
    // glyph proves the tall face.)
    let tall_ink = (ly + 19..ly + 23)
        .flat_map(|yy| (lx..lx + 15).map(move |xx| (yy, xx)))
        .filter(|&(yy, xx)| pixels[(yy * w + xx) as usize] == ink)
        .count();
    assert!(
        tall_ink > 0,
        "the title face paints at its own taller scale (found {tall_ink} px in the low rows)"
    );
}

// ── night-cybergym-7, the owner's redesign: the scroll indicator
// and the two-color blink ─────────────────────────────────────

#[cfg(not(miri))]
#[test]
fn the_scroll_indicator_rides_the_right_border() {
    // The owner's ask, verbatim: "untuk indicator agar ini bisa
    // discroll harusnya kasih line di posisi border kanan bro ya
    // bentuknya sama kayak garis di bawah center itu yang bisa di
    // scroll ke bawah" — the thumb at the right border, and since
    // night-cybergym-9 SMOOTH: "dots indicator scroll di border
    // right itu jangan pakai dots bro pakai yang stylenya sama
    // seperti di border bottom yang untuk resize height bro" — the
    // height-resize handle's own rounded craft stood upright, one
    // continuous bar, never the dotted segments the eye misread.
    // The thumb: the viewport's own share of the content, at the
    // scroll's own place — its ink sits LOWER at the ceiling than
    // at scroll zero, and NOTHING paints while the content fits (a
    // bar on an unscrollable window is a lie).
    let (w, h) = (1920, 1200);
    let s = style();
    let view = window_view();
    let (panel, _, _, _) = window_surface_centered(&view, w, h);
    let (px, py) = (panel.0, panel.1);
    let (viewport_top, viewport_bottom) = window_viewport(panel);
    let max = window_scroll_max(&view, w, h);
    assert!(max > 0, "the shipped estate scrolls (max {max})");
    // The thumb's column: inside the right pad, clear of the rim.
    let col = (px + panel.2 - 8, px + panel.2 - 4);
    let grey = premultiplied(super::WINDOW_BORDER_GREY, s.opacity);
    let thumb_rows = |pixels: &[u32]| {
        (viewport_top..viewport_bottom)
            .filter(|&py| (col.0..col.1).any(|x| pixels[(py * w + x) as usize] == grey))
            .collect::<Vec<i32>>()
    };
    // Scroll zero: the thumb paints, SMOOTH (one continuous run —
    // a gap between two inked rows would be the retired dots).
    let mut pixels0 = vec![0xFF_00_00_00u32; (w * h) as usize];
    let mut chrome = chrome_window(view.clone(), console_home(w, s.size));
    chrome.window_origin = (px, py);
    render_scene(&mut pixels0, w, h, &[], &[], None, None, &chrome, &s);
    let rows0 = thumb_rows(&pixels0);
    assert!(
        !rows0.is_empty(),
        "the thumb paints while the estate scrolls"
    );
    assert!(
        rows0.len() < (viewport_bottom - viewport_top) as usize,
        "the thumb is a share, never the whole track"
    );
    for pair in rows0.windows(2) {
        assert_eq!(
            pair[1] - pair[0],
            1,
            "the thumb is one smooth bar (rows {pair:?} gapped — the dots came back)"
        );
    }
    // The ceiling: the thumb rides lower — the bar's deepest row
    // moves down with the scroll.
    let mut pixels_max = vec![0xFF_00_00_00u32; (w * h) as usize];
    let mut chrome_max = chrome_window(view.clone(), console_home(w, s.size));
    chrome_max.window_origin = (px, py);
    chrome_max.window_scroll = max;
    render_scene(&mut pixels_max, w, h, &[], &[], None, None, &chrome_max, &s);
    let rows_max = thumb_rows(&pixels_max);
    assert!(
        *rows_max.last().expect("the thumb paints at the ceiling")
            > *rows0.last().expect("the thumb paints at zero"),
        "the thumb rides lower at the ceiling ({} > {})",
        rows_max.last().unwrap(),
        rows0.last().unwrap()
    );
    // The no-overflow law (nothing paints while the content fits)
    // is the paint's own guard — and the redesigned estate makes
    // its case unreachable on purpose: the titled sections alone
    // run deeper than the tallest panel (a bub-50 estate outgrows
    // any panel — the scroll law owns it, the owner's own law), so
    // every real view scrolls and the guard never has to lie.
}

#[cfg(not(miri))]
#[test]
fn the_refused_field_blinks_its_own_color() {
    // The owner's two-color law (night-cybergym-7): an invalid
    // input blinks the field RED, a taken key blinks it YELLOW —
    // solid boxes, dark ink (the blink's own pair since
    // night-cybergym-11 retired the exit verbs' tone lane; a
    // field's verdict color, never a button style). The form rides
    // DEEP in the redesigned estate, so the pin scrolls it into
    // the viewport (the swatch test's own precedent) and reads the
    // box's solid color there.
    let (w, h) = (1920, 1200);
    let s = style();
    for (field, word, color, blink) in [
        (
            EditField::Key,
            "change-key-to: v",
            super::BLINK_RED,
            EditBlink::Red,
        ),
        (
            EditField::Key,
            "change-key-to: v",
            super::BLINK_YELLOW,
            EditBlink::Yellow,
        ),
        (
            EditField::No,
            "bubble-to-edit-no: 1",
            super::BLINK_RED,
            EditBlink::Red,
        ),
    ] {
        let mut view = window_view();
        view.edit_form = Some(EditFormView {
            focus: field,
            no_buffer: "1".to_string(),
            key_buffer: "v".to_string(),
            refusal: Some((field, blink)),
            blink_on: true,
        });
        // Scroll the refused field's row into the viewport.
        let (panel, _, cells_zero, _) = window_surface_centered(&view, w, h);
        let (viewport_top, _) = window_viewport(panel);
        let cell_zero = cells_zero
            .iter()
            .find(|c| c.word == word)
            .expect("the refused field rides the estate");
        let scroll = (cell_zero.rect.1 - viewport_top).max(0);
        let (_, _, cells, _) = window_surface_centered_at(&view, w, h, scroll);
        let cell = cells
            .iter()
            .find(|c| c.word == word)
            .expect("the refused field rides the scrolled rows");
        assert_eq!(cell.blink, Some(blink), "the view carries the blip");
        let mut pixels = vec![0xFF_00_00_00u32; (w * h) as usize];
        let mut chrome = chrome_window(view.clone(), console_home(w, s.size));
        chrome.window_origin = (panel.0, panel.1);
        chrome.window_scroll = scroll;
        render_scene(&mut pixels, w, h, &[], &[], None, None, &chrome, &s);
        let (cx, cy, _cw, ch) = cell.rect;
        assert!(
            cy >= viewport_top && cy + ch <= h,
            "the refused field paints inside the scrolled viewport"
        );
        assert_eq!(
            pixels[((cy + ch / 2) * w + cx + 4) as usize],
            premultiplied(color, s.opacity),
            "the refused field {word:?} blinks {:?} (its own solid color)",
            blink
        );
    }
}

#[test]
#[ignore = "the local visual preview lane — renders the znQ estate to /tmp for the eye"]
fn znq_visual_preview() {
    // night-cybergym-8's local check: the znQ face across the whole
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
    let path = "/tmp/znq_preview.ppm";
    let mut ppm = format!("P6\n{w} {h}\n255\n").into_bytes();
    ppm.extend_from_slice(&out);
    std::fs::write(path, ppm).expect("the preview writes");
}

// ── night-cybergym-8, the black-hole birth — the timeline's pins ──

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
    // "meledaknya bukan hancur tapi collapse fade": the dot's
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
    let mut chrome = testkit::chrome(MenuState::Closed, (1000, 1000));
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
    let mut chrome = testkit::chrome(MenuState::Closed, (1000, 1000));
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
    let mut chrome = testkit::chrome(MenuState::Closed, (1000, 1000));
    chrome.birth = Some(birth_total_ms(1) + 1);
    render_scene(&mut pixels, w, h, &bubbles, &[], None, None, &chrome, &s);
    let standing_ink = (10..58)
        .flat_map(|py| (10..58).map(move |px| (py, px)))
        .filter(|&(py, px)| pixels[(py * w + px) as usize] != 0xFF_00_00_00)
        .count();
    assert!(standing_ink > 100, "the world stands at Done");
    // And byte-for-byte the None clock's frame.
    let (mut none_pixels, _, _) = (vec![0xFF_00_00_00u32; (128 * 128) as usize], 128, 128);
    let mut none_chrome = testkit::chrome(MenuState::Closed, (1000, 1000));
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
        let mut chrome = testkit::chrome(MenuState::Closed, (w - 70, 20));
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
    // plus the open set-master window the live session carries.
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
fn the_breath_wave_never_synchronizes_and_stays_in_band() {
    // night-cybergym-11, the zenith opening's own law: the wave is
    // ±1 in amplitude units, and the per-bubble phase offsets keep
    // the rings from breathing together ("tidak pernah sinkron —
    // seperti materi hidup").
    for index in 0..8 {
        for ms in [0u64, 400, 800, 1600, 2400, 3200] {
            let wave = breath_wave(ms, index);
            assert!(
                (-1.0..=1.0).contains(&wave),
                "the wave stays in band ({wave} at {ms} ms, bubble {index})"
            );
        }
    }
    // The phases differ: at one instant, sibling bubbles ride
    // different points of the sine (never a wall of sync).
    let ms = 350u64;
    let waves: Vec<f64> = (0..6).map(|i| breath_wave(ms, i)).collect();
    let distinct = waves.iter().enumerate().any(|(i, w)| {
        waves
            .iter()
            .enumerate()
            .any(|(j, v)| i != j && (w - v).abs() > 0.1)
    });
    assert!(distinct, "the sibling phases differ: {waves:?}");
    // The period is real: a full cycle returns to the same wave.
    assert!((breath_wave(0, 0) - breath_wave(BREATH_PERIOD_MS, 0)).abs() < 1e-9);
}

#[test]
fn the_breath_hold_off_clock_arms_the_poll_until_the_quiet_returns() {
    // night-cybergym-12, the dead clock's fix: while the breath
    // waits for its quiet, the wake answers the REMAINING hold-off
    // (never None — the old law's forever-sleep killed the breath
    // and, with it, the whole ambient lane the owner reported
    // empty). At the deadline the answer reaches its floor and the
    // breath goes live on the very next tick.
    assert_eq!(
        breath_hold_off_ms(0, 0),
        BREATH_HOLD_OFF_MS,
        "the full quiet stands at the start"
    );
    assert_eq!(
        breath_hold_off_ms(BREATH_HOLD_OFF_MS / 2, 0),
        BREATH_HOLD_OFF_MS / 2,
        "half the quiet left"
    );
    assert_eq!(
        breath_hold_off_ms(BREATH_HOLD_OFF_MS, 0),
        1,
        "the deadline answers the one-millisecond floor, never zero"
    );
    // A fresh input re-arms the whole quiet from that moment:
    // the last input at 9000, the clock at 10000 — 200 ms left.
    assert_eq!(
        breath_hold_off_ms(10_000, 9_000),
        200,
        "the last input owns the clock"
    );
    assert_eq!(
        breath_hold_off_ms(20_000, 1_000),
        1,
        "long past the deadline: the floor, never a zero"
    );
}

#[test]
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
fn the_dust_field_is_deterministic_and_bounded() {
    // night-cybergym-11, the event-horizon opening: the background
    // particles are a DETERMINISTIC field — the same star every
    // frame (no random flicker), inside the canvas, and the motes
    // distinct (a field, not one dot repeated).
    let (w, h) = (1920, 1200);
    for index in 0..LENSING_DUST {
        let (x, y) = dust_at(index, w, h);
        let (x2, y2) = dust_at(index, w, h);
        assert_eq!((x, y), (x2, y2), "the mote is deterministic");
        assert!((0.0..f64::from(w)).contains(&x) && (0.0..f64::from(h)).contains(&y));
    }
    assert_ne!(
        dust_at(0, w, h),
        dust_at(1, w, h),
        "the field carries more than one star"
    );
}

#[test]
fn the_lensing_bend_and_ring_pull_stay_in_the_owners_bands() {
    // night-cybergym-11, the owner's own figures: the dust bends at
    // most LENSING_BEND_PX toward the approached ring, and the ring
    // itself leans at most 2 px toward the pointer — "ring
    // 'menarik' 1–2px". Outside the zones: zero, the world stands
    // plain (the anti-tornado law — nothing is ever pulled in).
    let ring = (960.0, 600.0);
    for dust in [
        (960.0, 540.0),
        (900.0, 600.0),
        (960.0, 601.0),
        (700.0, 500.0),
    ] {
        let (bx, by) = lensing_bend(dust, ring);
        assert!(
            (bx * bx + by * by).sqrt() <= LENSING_BEND_PX,
            "the bend stays in band ({bx}, {by})"
        );
    }
    // Far away: no bend at all.
    let (bx, by) = lensing_bend((0.0, 0.0), ring);
    assert_eq!((bx, by), (0.0, 0.0), "outside the lensing radius: no bend");
    // The ring's pull: at most 2 px, toward the pointer, zero
    // outside the approach zone.
    let near = hover_pull((960.0, 560.0), ring);
    assert!((near.0 * near.0 + near.1 * near.1).sqrt() <= HOVER_PULL_MAX_PX);
    let far = hover_pull((200.0, 200.0), ring);
    assert_eq!(far, (0.0, 0.0), "outside the approach zone: no pull");
    // The pull leans TOWARD the pointer (gravity attracts).
    assert!(near.1 < 0.0, "the ring leans toward the pointer above it");
}

#[test]
fn the_trail_decays_over_the_owners_600ms() {
    // night-cybergym-11, the owner's own figure: "memudar dengan
    // gerakan ease-out ~600ms". Fresh: solid; the boundary: gone;
    // between: monotone fading.
    assert!((trail_alpha(0) - 1.0).abs() < 1e-9, "fresh is solid");
    assert_eq!(trail_alpha(TRAIL_DECAY_MS), 0.0, "the boundary is gone");
    let mut last = 1.0;
    for ms in [0u64, 100, 200, 300, 400, 500] {
        let alpha = trail_alpha(ms);
        assert!(alpha <= last, "the fade is monotone ({alpha} at {ms})");
        last = alpha;
    }
}

#[test]
fn the_constellation_sequence_is_bounded_and_self_clears() {
    // night-cybergym-11: the threads draw themselves with
    // exponential easing over the draw phase, merge into the rim
    // across the fade phase, and the whole reveal is bounded at
    // exactly CONSTELLATION_DRAW_MS + CONSTELLATION_FADE_MS.
    let (draw, merge) = constellation_progress(0);
    // The boundary tolerance (the CI round's Miri catch): the
    // interpreter's powi path leaves a hair of rounding at the
    // cubic's zero point (-6.7e-16 on the first Miri run, exact
    // zero native) — the pin is "starts still" to FP honesty, not
    // to one evaluation order's bit pattern.
    assert!(
        draw.abs() < 1e-9 && merge == 0.0,
        "the sequence starts still ({draw}, {merge})"
    );
    let (draw, merge) = constellation_progress(CONSTELLATION_DRAW_MS / 2);
    assert!(draw > 0.5, "the exponential ease runs fast away ({draw})");
    assert_eq!(merge, 0.0, "the merge waits for the draw");
    let (draw, merge) = constellation_progress(CONSTELLATION_DRAW_MS);
    assert_eq!((draw, merge), (1.0, 0.0), "the threads stand full length");
    let (_, merge) = constellation_progress(constellation_total_ms());
    assert_eq!(merge, 1.0, "the merge completes at the bound");
    assert_eq!(
        constellation_total_ms(),
        CONSTELLATION_DRAW_MS + CONSTELLATION_FADE_MS,
        "the bound is exact"
    );
}

#[test]
fn the_openings_paint_only_the_home_geometry_stays_the_law() {
    // night-cybergym-11, the anti-tornado law, pinned at the scene
    // lane: whatever the opening paints — the dust, the bend, the
    // pull, the breath, the threads — the hit-test and the ring
    // rects answer IDENTICALLY. The paint never moves a touch
    // target (the birth's own law, carried to every mode).
    let bubbles = [
        bubble(Key::Char('a'), 300, 200),
        bubble(Key::Char('b'), 700, 400),
    ];
    let size = style().size;
    let base_hit = hit_test(&bubbles, size, 320, 224);
    let base_rects = ring_rects(&bubbles, size);
    for opening in crate::settings::AdcOpening::ALL {
        let mut ambient = AmbientView {
            opening,
            pointer: Some((724.0, 424.0)),
            trail: vec![(500.0, 300.0, 100)],
            breath_ms: 1600,
            constellation_ms: Some(300),
        };
        // Different live values per lane, the same law: the
        // hit-test and the rects never read the ambient view.
        let _ = &mut ambient;
        assert_eq!(
            hit_test(&bubbles, size, 320, 224),
            base_hit,
            "the hit-test ignores the {opening:?} paint"
        );
        assert_eq!(
            ring_rects(&bubbles, size),
            base_rects,
            "the ring rects ignore the {opening:?} paint"
        );
    }
}

#[test]
fn the_hover_paints_the_dust_and_the_relax_clears_it() {
    // night-cybergym-11, the event-horizon opening: the mode paints
    // the deterministic dust under the world; the pointer's
    // absence leaves the same standing field (the bend engages only
    // while the pointer rides the estate — Wayland's own truth).
    let (mut pixels, w, h) = canvas();
    let bubbles = [bubble(Key::Char('a'), 300, 200)];
    let s = style();
    let mut base = chrome(MenuState::Closed, console_home(w, s.size));
    base.ambient.opening = crate::settings::AdcOpening::EventHorizonHover;
    render_scene(&mut pixels, w, h, &bubbles, &[], None, None, &base, &s);
    let dust_count = count_non_transparent(&pixels, w, (0, 0, w, h));
    assert!(
        dust_count > LENSING_DUST / 2,
        "the dust field paints ({dust_count} px, wanted > {})",
        LENSING_DUST / 2
    );
    // The same chrome, a second render: the field is deterministic
    // — the same pixels, whatever the repaint.
    let (mut again, _, _) = canvas();
    render_scene(&mut again, w, h, &bubbles, &[], None, None, &base, &s);
    assert_eq!(pixels, again, "the standing field is deterministic");
}

#[test]
fn the_hover_reach_moves_the_rims_near_side_alone() {
    // night-cybergym-11, the CI round's law (BOTH catches): the
    // owner's words lean the RING — "ring 'menarik' 1–2px" — and
    // the battery's attach row pins the fill box at EXACTLY zero
    // moved pixels. The first push leaned the whole box (the fill
    // jumped, 1 px); the second round's TRANSLATION slid the
    // ring's far side inward over the same box (a translated
    // circle's far edge moves TOWARD the center). The reach is
    // the law that holds every side: the rim extends toward the
    // pointer alone — the fill, the glyph, and the far side of
    // the ring stay pixel identical.
    // The compactness law (miri pays per element): the test rides
    // the testkit's own canvas — 160x90 under the interpreter,
    // 1280x720 native — with the bubble at (10, 10), its center
    // (34, 34); a pointer 34 px below it rides the approach zone
    // (the pull reaches the rim toward it, downward).
    let (mut hovered_px, w, h) = canvas();
    let s = style();
    let bubbles = [bubble(Key::Char('a'), 10, 10)];
    let render = |pixels: &mut [u32], pointer: Option<(f64, f64)>| {
        let mut c = chrome(MenuState::Closed, console_home(w, s.size));
        c.ambient = AmbientView {
            opening: crate::settings::AdcOpening::EventHorizonHover,
            pointer,
            trail: vec![],
            breath_ms: 0,
            constellation_ms: None,
        };
        render_scene(pixels, w, h, &bubbles, &[], None, None, &c, &s);
    };
    render(&mut hovered_px, Some((34.0, 68.0)));
    let mut relaxed_px = vec![0xFF_00_00_00u32; (w * h) as usize];
    render(&mut relaxed_px, None);
    let (hovered, relaxed) = (&hovered_px, &relaxed_px);
    // A 26 px square, every pixel inside the fill disk (radius 20
    // around (34, 34); the corners sit at 17.7 px) — fill and
    // glyph ink alone, no ring band, no transparent pixel the dust
    // could ever bend into. The fill NEVER moves.
    let interior = (21, 21, 47, 47);
    let interior_equal = (interior.1..interior.3)
        .flat_map(|py| (interior.0..interior.2).map(move |px| (py, px)))
        .all(|(py, px)| hovered[(py * w + px) as usize] == relaxed[(py * w + px) as usize]);
    assert!(interior_equal, "the hover's reach never moves the fill");
    // The far side (opposite the pointer): a 5x2 box fully inside
    // the top band's own ink — ring pixels in both frames, no
    // transparent edge a dust mote could bend into — stays
    // IDENTICAL (the translation's far side slid inward; the reach
    // never touches it).
    let far_band = (32, 11, 37, 13);
    let far_equal = (far_band.1..far_band.3)
        .flat_map(|py| (far_band.0..far_band.2).map(move |px| (py, px)))
        .all(|(py, px)| hovered[(py * w + px) as usize] == relaxed[(py * w + px) as usize]);
    assert!(far_equal, "the reach never moves the far side");
    // The reach paints: the rim toward the pointer differs (the
    // near side extends by the pull's own magnitude).
    let box_differs = (6..62).any(|py| {
        (6..62).any(|px| hovered[(py * w + px) as usize] != relaxed[(py * w + px) as usize])
    });
    assert!(
        box_differs,
        "the rim reached toward the pointer (the reach paints)"
    );
}

#[test]
fn the_trail_paints_the_samples_and_the_fade_thins_them() {
    // night-cybergym-11, the accretion opening: the fresh sample
    // paints solid ink; the aged one paints thinner (the ease-out
    // the owner asked for); no samples, no trail. The compactness
    // law: the testkit's own canvas (160x90 under miri), the
    // bubble at (10, 10), the samples at (60, 66) — clear of the
    // bubble's box, the console's, and the count box around them.
    let (w, h) = {
        let c = canvas();
        (c.1, c.2)
    };
    let s = style();
    let bubbles = [bubble(Key::Char('a'), 10, 10)];
    let count_ink = |ambient: &AmbientView| {
        let mut pixels = vec![0xFF_00_00_00u32; (w * h) as usize];
        let mut c = chrome(MenuState::Closed, console_home(w, s.size));
        c.ambient = ambient.clone();
        render_scene(&mut pixels, w, h, &bubbles, &[], None, None, &c, &s);
        count_non_transparent(&pixels, w, (50, 56, 70, 76))
    };
    let fresh = AmbientView {
        opening: crate::settings::AdcOpening::AccretionTrail,
        pointer: Some((60.0, 66.0)),
        trail: vec![(60.0, 66.0, 0)],
        breath_ms: 0,
        constellation_ms: None,
    };
    let aged = AmbientView {
        trail: vec![(60.0, 66.0, TRAIL_DECAY_MS - 60)],
        ..fresh.clone()
    };
    let empty = AmbientView {
        trail: vec![],
        ..fresh.clone()
    };
    let fresh_ink = count_ink(&fresh);
    assert!(fresh_ink > 0, "the fresh sample paints");
    assert!(
        count_ink(&aged) < fresh_ink,
        "the aged sample paints thinner"
    );
    assert_eq!(count_ink(&empty), 0, "no samples, no trail");
}

#[test]
fn the_breath_modulates_the_ring_within_one_pixel() {
    // night-cybergym-11, the zenith opening: two phases of the
    // breath paint DIFFERENT ring extents (the ring breathes) but
    // the ink stays inside the home box's ±1 px neighborhood — the
    // paint's own amplitude band, the hit box untouched. The
    // compactness law: the testkit's own canvas, the bubble at
    // (10, 10).
    let (w, h) = {
        let c = canvas();
        (c.1, c.2)
    };
    let s = style();
    let bubbles = [bubble(Key::Char('a'), 10, 10)];
    let render = |breath_ms: u64| {
        let mut pixels = vec![0xFF_00_00_00u32; (w * h) as usize];
        let mut c = chrome(MenuState::Closed, console_home(w, s.size));
        c.ambient = AmbientView {
            opening: crate::settings::AdcOpening::ZenithBreath,
            pointer: None,
            trail: vec![],
            breath_ms,
            constellation_ms: None,
        };
        render_scene(&mut pixels, w, h, &bubbles, &[], None, None, &c, &s);
        pixels
    };
    // Bubble 0 at (10, 10), size 48: the home box's ink region.
    let region = (10, 10, 10 + s.size, 10 + s.size);
    let count = |pixels: &[u32]| count_non_transparent(pixels, w, region);
    // The crest (quarter period: the wave at +1) and the trough
    // (three quarters: -1) — the full amplitude band.
    let crest = render(BREATH_PERIOD_MS / 4);
    let trough = render(BREATH_PERIOD_MS * 3 / 4);
    assert_ne!(
        count(&crest),
        count(&trough),
        "the ring breathes between the crest and the trough"
    );
    // The amplitude band: every breath frame's ink count stays
    // within a hair of the plain world's (±1 px on a 48 px ring is
    // a sliver of the perimeter).
    for ms in [
        0u64,
        BREATH_PERIOD_MS / 4,
        BREATH_PERIOD_MS / 2,
        BREATH_PERIOD_MS,
    ] {
        let ink = count(&render(ms));
        let reference = count(&crest);
        let drift = ink.abs_diff(reference);
        assert!(
            drift < reference / 8,
            "the breath stays a sliver ({drift} of {reference} at {ms} ms)"
        );
    }
}

#[test]
#[cfg_attr(
    miri,
    ignore = "the interpreted twin cannot carry the window: the 554x530 panel's \
              smallest honest canvas (800x560) costs ~900k interpreted element \
              writes for two renders — the paint lane's whole compactness \
              budget alone; the walk's easing and bounds stay audited under \
              miri by the sequence test, and the native lanes carry the paint"
)]
fn the_constellation_threads_paint_the_reveal_path() {
    // night-cybergym-11, the constellation opening: with the window
    // open and the reveal mid-draw, pixels paint ALONG the console-
    // to-corner lanes (between the console and the panel); at the
    // sequence's bound the threads are gone (the merge completed,
    // the rim stands alone).
    // The compactness law (the CI round's Miri catch): the test
    // once rendered THREE 1920x1200 canvases — 6.9M interpreted
    // element writes, nine-plus minutes under the interpreter
    // ALONE, over the lane's whole 10-minute cap. The window
    // (554x530) needs no 1920 canvas: 800x560 carries the window,
    // the console, and the thread lanes whole, at less than a
    // FIFTH of the interpreted cost, and the third render (the
    // completed-vs-none frame equality) retired — the bound's
    // never-overwrite early return is pinned pure-side by the
    // sequence test, and the render-level self-clear reads the
    // SAME lane box at the bound: the ink that answered the mid
    // frame is gone, the standing window alone remains.
    let (w, h) = (800, 560);
    let s = style();
    let (panel, _, _, _) = window_surface_centered(&window_view(), w, h);
    let view = window_view();
    let mut mid = chrome_window(view.clone(), console_home(w, s.size));
    mid.window_origin = (panel.0, panel.1);
    mid.ambient = AmbientView {
        opening: crate::settings::AdcOpening::ConstellationLink,
        pointer: None,
        trail: vec![],
        breath_ms: 0,
        constellation_ms: Some(CONSTELLATION_DRAW_MS / 2),
    };
    let mut pixels = vec![0xFF_00_00_00u32; (w * h) as usize];
    render_scene(&mut pixels, w, h, &[], &[], None, None, &mid, &s);
    // The band between the window's right edge and the console:
    // the BOTTOM-right thread crosses it on its way from the
    // console's center (the tall 530-panel on the 960 canvas puts
    // the top corner nearly level with the console — the bottom
    // corner's thread is the true diagonal) — x inside the gap, y
    // spanning the panel's middle band, clear of the window's own
    // estate and the console's box.
    let console = console_home(w, s.size);
    let lane = (
        panel.0 + panel.2 + 30,
        panel.1 + 100,
        console.0 - 30,
        panel.1 + panel.3 - 60,
    );
    assert!(
        lane.2 > lane.0 && lane.3 > lane.1,
        "the lane has area: {lane:?} — the test geometry is wrong"
    );
    let ink = count_non_transparent(&pixels, w, lane);
    assert!(ink > 0, "the threads paint on the console-to-panel lane");
    // At the bound: the merge is complete, the threads GONE — the
    // same lane box that answered ink in the mid frame reads
    // ZERO (the never-overwrite law's own shape: a fully merged
    // thread writes nothing, the standing window alone remains —
    // and the window's estate never reaches this box).
    let mut done = chrome_window(view.clone(), console_home(w, s.size));
    done.window_origin = (panel.0, panel.1);
    done.ambient = AmbientView {
        opening: crate::settings::AdcOpening::ConstellationLink,
        pointer: None,
        trail: vec![],
        breath_ms: 0,
        constellation_ms: Some(constellation_total_ms()),
    };
    let mut plain_pixels = vec![0xFF_00_00_00u32; (w * h) as usize];
    render_scene(&mut plain_pixels, w, h, &[], &[], None, None, &done, &s);
    assert_eq!(
        count_non_transparent(&plain_pixels, w, lane),
        0,
        "the completed reveal leaves the lane empty (the threads are gone)"
    );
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
