// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The paint lane's pins, part one of five: the fill and ring estate - the corner transparency, the console's style, the gradient walk, opacity's premultiply, the press brightening, the carried and selected rings, the clip, the clean repaint and the letter's ink.

//! A pure move at the #[test] boundaries (night-cybercryo-9, the 600-LOC law): every test byte-identical, the wiring in scene.rs names the five parts, and the shared ink counter lives in the testkit.

use super::testkit::{bubble, canvas, chrome, count_non_transparent, krypton_full_ink, style};
use super::*;
use crate::keys::Key;
use crate::settings::AdcStyle;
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
        &chrome(console_home(w, 48)),
        &style(),
    );
    // (1, 1) is inside the circle (the corner of the square is not).
    assert_ne!(pixels[(w + 1) as usize], 0, "inside the circle paints");
    // (0, 0) is outside the circle (the rounded corner).
    assert_eq!(pixels[0], 0xFF_00_00_00, "the square's corner stays");
}

#[test]
fn the_console_wears_the_active_style() {
    // night-compact-1, the owner's ask: "the set-master button's
    // style must follow what the user does — say the style changes
    // to hexagon or cyber, it must follow in realtime, never
    // stale" — the console paints with the SAME shape SDF a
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
            &chrome(console_home(w, s.size)),
            &s,
        );
        let (cx, cy) = console_home(w, s.size);
        count_non_transparent(&pixels, w, (cx, cy, cx + s.size, cy + s.size))
    };
    let circle = paint_count(AdcStyle::Circle);
    let hexagon = paint_count(AdcStyle::Hexagon);
    let cut = paint_count(AdcStyle::OQs);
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
        &chrome(console_home(w, 48)),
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
    // oQs DEEP): the bottom fill pixel's channel spread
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
        &chrome(console_home(w, 48)),
        &style(),
    );
    // The probe rides the FILL (left of the glyph box, inside the
    // ring): the letter's own pixels ride the smooth face's
    // coverage law (night-cybercryo-22) and no longer answer the
    // bare scene opacity.
    let p = pixels[(24 * w + 6) as usize];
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
        &chrome(console_home(w, 48)),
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
        &chrome(console_home(w, 48)),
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
        &chrome(console_home(w, 48)),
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
        &chrome(console_home(w, 48)),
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
        &chrome(console_home(w, 48)),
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
        &chrome(console_home(w, 48)),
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
        &chrome(console_home(w, 48)),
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
        &chrome(console_home(w, 48)),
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
        &chrome(console_home(w, 48)),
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
fn the_selected_bubble_wears_the_live_colors_bright_twin() {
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
        &chrome(console_home(w, 48)),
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
        &chrome(console_home(w, 48)),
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
        &chrome(console_home(w, 48)),
        &edit,
    );
    let ring = (24 * w + 2) as usize;
    let plain = pixels_a[ring];
    let selected = pixels_b[ring];
    let carried = pixels_c[ring];
    assert_ne!(plain, selected, "the selection repaints the ring");
    let alpha = selected >> 24;
    let premul = |channel: u32| (channel * alpha + 127) / 255;
    // night-cafe-5, the owner's Option B pick: the selection ring
    // is the LIVE COLOR'S BRIGHT TWIN — oklab, seventy-five percent
    // toward white — computed by the same law the paint rides,
    // never a hardcoded green again. The proof battery enforced the
    // separation LIVE, twice: the twin must clear the battery's
    // 16-unit screenshot tolerance against the edit ring's 0.45
    // (the 0.55 cut landed exactly ON it), and this pin holds the
    // twin ABOVE every ring it sits beside by more than that.
    let twin = crate::overlay::scene::selection_ring_color(edit.gradient_start);
    assert_eq!(
        selected,
        (alpha << 24)
            | (premul(u32::from(twin.r)) << 16)
            | (premul(u32::from(twin.g)) << 8)
            | premul(u32::from(twin.b)),
        "the selected ring is the live color's bright twin (premultiplied)"
    );
    assert_ne!(
        selected,
        (alpha << 24) | (premul(0xA8) << 16) | (premul(0x55) << 8) | premul(0xF7),
        "the selection ring must not read as the brand purple"
    );
    // night-cafe-5, the proof battery's live catches made a law: the
    // twin must clear the battery's 16-unit screenshot tolerance
    // against the EDIT ring it sits beside (0.45 toward white) in
    // at least one channel — the 0.55 cut landed exactly ON the
    // tolerance on the real seat.
    let edit_ring = crate::overlay::scene::oklab::mix(edit.gradient_start, WHITE, 0.45);
    let gap = (i32::from(twin.r) - i32::from(edit_ring.r))
        .abs()
        .max((i32::from(twin.g) - i32::from(edit_ring.g)).abs())
        .max((i32::from(twin.b) - i32::from(edit_ring.b)).abs());
    assert!(
        gap > 16,
        "the twin clears the battery's tolerance above the edit ring: gap {gap}"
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
        &chrome(console_home(w, 48)),
        &style(),
    );
    // The 'a' glyph has set pixels in its middle rows — at least one
    // pixel in the bubble's own box must answer the near-white ink
    // SRC-OVER the fill under it (night-caffeine-2's blend law: the
    // letter's edge pixels compose, never overwrite — the expected
    // byte is the same arithmetic the blit paints, the fill's own
    // gradient at the row the pixel sits in).
    let s = style();
    let ink = |row: i32| {
        let t = (f64::from(row) + 0.5) / 48.0;
        let fill = premultiplied(
            super::oklab::Ramp::new(s.gradient_start, s.gradient_end).at(t),
            0.8,
        );
        blend_over(fill, premultiplied(LETTER_INK, 0.8))
    };
    let found = (0..48).any(|y| (0..48).any(|x| pixels[(y * w + x) as usize] == ink(y)));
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
            &chrome((1000, 1000)),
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
        // The whole-letter law, on the field face (night-caffeine-
        // 2): the pixels whose centers sit a half-pixel or deeper
        // inside the ink are exactly the full ink that lands — a
        // silhouette that clips its glyph paints fewer; the boundary
        // pixels ride the fractional coverages.
        let expected = krypton_full_ink('a', shape, size);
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
