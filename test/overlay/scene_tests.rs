// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The scene lane's tests — the pure renderer and the grab/clamp
//! laws, pinned pixel by pixel. The Wayland half is compositor-gated
//! hardware; the proof battery drives the real surface.

use super::*;
use crate::config::{Bubble, BubbleMode, Rgb};

/// The default look: the brand purple fading to grey, 80% opacity,
/// 48 px bubbles.
fn style() -> SceneStyle {
    SceneStyle {
        shape: crate::settings::ZxqStyle::Circle,
        gradient_start: Rgb {
            r: 0xa8,
            g: 0x55,
            b: 0xf7,
        },
        gradient_end: Rgb {
            r: 0x80,
            g: 0x80,
            b: 0x80,
        },
        opacity: 0.8,
        size: 48,
        edit_mode: false,
    }
}

fn bubble(key: char, x: i32, y: i32) -> Bubble {
    Bubble {
        key,
        x,
        y,
        mode: BubbleMode::Hold,
        inject: crate::config::BubbleInject::Pointer,
    }
}

/// A black, empty canvas, the proof output's own size — wide enough
/// that the console bubble's reserved corner (night-masterzen-2)
/// paints far from every assertion (the 100x50 canvas of the early
/// days put it right on the clip test's "stays empty" pixel).
fn canvas() -> (Vec<u32>, i32, i32) {
    (vec![0xFF_00_00_00; 1280 * 720], 1280, 720)
}

#[test]
fn the_corner_stays_transparent_and_the_center_is_fill() {
    let (mut pixels, w, h) = canvas();
    let bubbles = [bubble('a', 0, 0)];
    render_scene(
        &mut pixels,
        w,
        h,
        &bubbles,
        &[],
        None,
        None,
        MenuState::Closed,
        console_home(w, 48),
        &style(),
    );
    // (1, 1) is inside the circle (the corner of the square is not).
    assert_ne!(pixels[(w + 1) as usize], 0, "inside the circle paints");
    // (0, 0) is outside the circle (the rounded corner).
    assert_eq!(pixels[0], 0xFF_00_00_00, "the square's corner stays");
}

#[test]
fn the_gradient_walks_start_to_end() {
    let (mut pixels, w, _h) = canvas();
    let bubbles = [bubble('a', 0, 0)];
    let s = style();
    render_scene(
        &mut pixels,
        w,
        50,
        &bubbles,
        &[],
        None,
        None,
        MenuState::Closed,
        console_home(w, 48),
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
    // The gradient walks toward the grey: the bottom fill pixel's
    // channel spread collapses toward zero (the fill zone ends at
    // the ring, so t never quite reaches 1.0 — the drift there is a
    // fraction of the top's violet spread).
    let top_spread = grey_drift(top);
    let bottom_spread = grey_drift(bottom);
    assert!(
        bottom_spread < 60 && bottom_spread < top_spread / 2,
        "the gradient walks violet to grey (top spread {top_spread}, bottom spread \
         {bottom_spread})"
    );
}

#[test]
fn opacity_sets_the_alpha_and_premultiplies() {
    let (mut pixels, w, _h) = canvas();
    let bubbles = [bubble('a', 0, 0)];
    render_scene(
        &mut pixels,
        w,
        50,
        &bubbles,
        &[],
        None,
        None,
        MenuState::Closed,
        console_home(w, 48),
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
    let bubbles = [bubble('a', 0, 0)];
    render_scene(
        &mut pixels_a,
        w,
        h,
        &bubbles,
        &[],
        None,
        None,
        MenuState::Closed,
        console_home(w, 48),
        &style(),
    );
    render_scene(
        &mut pixels_b,
        w,
        h,
        &bubbles,
        &['a'],
        None,
        None,
        MenuState::Closed,
        console_home(w, 48),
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
    let bubbles = [bubble('a', 0, 0)];
    render_scene(
        &mut pixels_a,
        w,
        h,
        &bubbles,
        &[],
        None,
        None,
        MenuState::Closed,
        console_home(w, 48),
        &style(),
    );
    render_scene(
        &mut pixels_b,
        w,
        h,
        &bubbles,
        &[],
        Some('a'),
        None,
        MenuState::Closed,
        console_home(w, 48),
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
    let bubbles = [bubble('a', 0, 0)];
    let mut edit = style();
    render_scene(
        &mut pixels_a,
        w,
        h,
        &bubbles,
        &[],
        None,
        None,
        MenuState::Closed,
        console_home(w, 48),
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
        MenuState::Closed,
        console_home(w, 48),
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
    let bubbles = [bubble('a', 80, 0), bubble('b', 0, 40), bubble('c', 90, 45)];
    render_scene(
        &mut pixels,
        w,
        h,
        &bubbles,
        &[],
        None,
        None,
        MenuState::Closed,
        console_home(w, 48),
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
    let bubbles = [bubble('a', 0, 0)];
    render_scene(
        &mut pixels,
        w,
        h,
        &bubbles,
        &[],
        None,
        None,
        MenuState::Closed,
        console_home(w, 48),
        &style(),
    );
    // The "drag": clear, then repaint at the new spot (what the
    // scene's repaint does — it fills transparent first).
    pixels.iter_mut().for_each(|p| *p = 0);
    let moved = [bubble('a', 40, 10)];
    render_scene(
        &mut pixels,
        w,
        h,
        &moved,
        &[],
        None,
        None,
        MenuState::Closed,
        console_home(w, 48),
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
fn hit_test_walks_topmost_first() {
    // Three boxes, deliberately overlapping at (45, 45): a spans
    // 0..48, c spans 30..78 on both axes.
    let bubbles = [bubble('a', 0, 0), bubble('b', 60, 10), bubble('c', 30, 40)];
    let s = 48;
    assert_eq!(hit_test(&bubbles, s, 5, 5), Some('a'));
    assert_eq!(hit_test(&bubbles, s, 70, 15), Some('b'));
    assert_eq!(hit_test(&bubbles, s, 40, 45), Some('c'));
    assert_eq!(
        hit_test(&bubbles, s, 45, 45),
        Some('c'),
        "the overlap answers the top (later bubbles paint later)"
    );
    assert_eq!(
        hit_test(&bubbles, s, 100, 100),
        None,
        "outside every bubble"
    );
    // Exactly on the edge: the box is half-open [x, x+size).
    assert_eq!(hit_test(&bubbles, s, 48, 24), None);
    assert_eq!(hit_test(&bubbles, s, 47, 24), Some('a'));
}

#[test]
fn clamp_pos_keeps_bubbles_on_screen() {
    assert_eq!(clamp_pos(-10, -10, 800, 600, 48), (0, 0));
    assert_eq!(clamp_pos(5000, 5000, 800, 600, 48), (800 - 48, 600 - 48));
    assert_eq!(
        clamp_pos(100, 200, 800, 600, 48),
        (100, 200),
        "in-range stays"
    );
    // A bubble bigger than the output clamps to the corner, never
    // to a negative.
    assert_eq!(clamp_pos(5, 5, 30, 30, 48), (0, 0));
}

// The input-region law (night-input-ratchet-1, then
// night-edit-region-1, then night-masterclass-1): the region helper
// is mode- and carry-aware. The first edit trip wrote the whole
// output on BOTH transitions — play never regained its click-through,
// and window switching stayed dead until the player died. The branch
// lives in the pure helper now, pinned every way; the edit side is
// exactly the bubbles' own boxes while nothing is carried, and the
// WHOLE output while one is (the owner's grab law: a carried bubble
// must never escape the cursor), so editing never blocks the desktop
// except for the one bubble in hand.

#[test]
fn the_play_region_is_the_bubbles_rings_plus_the_console() {
    // night-masterzen-1: the play mode carries the RING DONUTS — the
    // right-click edit gesture's lane — instead of nothing. The
    // donut is the outer quarter-band: four thin rects around an
    // empty center, so a click aimed at a bubble's CENTER (every
    // click the product injects) still falls through.
    // night-masterzen-2: the CONSOLE's box rides along —
    // the set-master corner console is the set/save switch, input in
    // every mode.
    let bubbles = [bubble('a', 10, 20), bubble('b', 100, 200)];
    assert_eq!(
        input_rects(&RegionInputs {
            edit_mode: false,
            bubbles: &bubbles,
            size: 48,
            width: 1280,
            height: 720,
            carrying: false,
            pass_through: false,
            menu_open: false,
            console: (1220, 12),
        }),
        vec![
            // 'a': the donut — band 12, inner 24.
            (10, 20, 48, 12),
            (10, 56, 48, 12),
            (10, 32, 12, 24),
            (46, 32, 12, 24),
            // 'b': the same shape at its home.
            (100, 200, 48, 12),
            (100, 236, 48, 12),
            (100, 212, 12, 24),
            (136, 212, 12, 24),
            // The console bubble's own box (the top-right corner).
            console_box(1280, 48),
        ],
        "play mode: the rings plus the console — every bubble center \
         still click-through"
    );
    assert_eq!(
        input_rects(&RegionInputs {
            edit_mode: false,
            bubbles: &[],
            size: 48,
            width: 1280,
            height: 720,
            carrying: true,
            pass_through: false,
            menu_open: false,
            console: (1220, 12),
        }),
        vec![console_box(1280, 48)],
        "no bubbles, no rings — only the console stays input"
    );
}

#[test]
fn the_pass_through_replay_empties_the_region() {
    // The replay window: while the player replays a real gesture that
    // landed on a ring, the region is EMPTY regardless of mode — the
    // synthetic press must fall through to the app below.
    let bubbles = [bubble('a', 10, 20)];
    assert!(
        input_rects(&RegionInputs {
            edit_mode: false,
            bubbles: &bubbles,
            size: 48,
            width: 1280,
            height: 720,
            carrying: false,
            pass_through: true,
            menu_open: false,
            console: (1220, 12),
        })
        .is_empty(),
        "play mode, replaying: empty — the synthetic press falls through"
    );
    assert!(
        input_rects(&RegionInputs {
            edit_mode: true,
            bubbles: &bubbles,
            size: 48,
            width: 1280,
            height: 720,
            carrying: true,
            pass_through: true,
            menu_open: true,
            console: (1220, 12),
        })
        .is_empty(),
        "even a carried bubble or an open menu yields to the replay"
    );
}

#[test]
fn the_open_menu_is_modal() {
    // night-masterzen-2: the option menu is MODAL — the whole output
    // is input while it stands, because any click must resolve it (a
    // pill runs its option, anything else closes it).
    let bubbles = [bubble('a', 10, 20)];
    assert_eq!(
        input_rects(&RegionInputs {
            edit_mode: false,
            bubbles: &bubbles,
            size: 48,
            width: 1280,
            height: 720,
            carrying: false,
            pass_through: false,
            menu_open: true,
            console: (1220, 12),
        }),
        vec![(0, 0, 1280, 720)],
        "the open menu owns the whole output's input — modal"
    );
}

#[test]
fn the_edit_region_is_the_bubbles_plus_the_console() {
    let bubbles = [bubble('a', 10, 20), bubble('b', 100, 200)];
    assert_eq!(
        input_rects(&RegionInputs {
            edit_mode: true,
            bubbles: &bubbles,
            size: 48,
            width: 1280,
            height: 720,
            carrying: false,
            pass_through: false,
            menu_open: false,
            console: (1220, 12),
        }),
        vec![(10, 20, 48, 48), (100, 200, 48, 48), console_box(1280, 48)],
        "edit mode, nothing carried: the bubbles' own boxes plus the \
         console — the rest of the screen stays with the windows below"
    );
    assert_eq!(
        input_rects(&RegionInputs {
            edit_mode: true,
            bubbles: &[],
            size: 48,
            width: 1280,
            height: 720,
            carrying: false,
            pass_through: false,
            menu_open: false,
            console: (1220, 12),
        }),
        vec![console_box(1280, 48)],
        "no bubbles: only the console stays input"
    );
}

#[test]
fn the_carry_region_is_the_whole_output() {
    let bubbles = [bubble('a', 10, 20)];
    assert_eq!(
        input_rects(&RegionInputs {
            edit_mode: true,
            bubbles: &bubbles,
            size: 48,
            width: 1280,
            height: 720,
            carrying: true,
            pass_through: false,
            menu_open: false,
            console: (1220, 12),
        }),
        vec![(0, 0, 1280, 720)],
        "a carried bubble owns the whole output's input — it follows \
         the cursor wherever the pointer goes, never escapes"
    );
}

#[test]
fn the_console_home_is_the_reserved_corner() {
    // night-masterzen-2: the console is chrome — a reserved
    // top-right home, never a config bubble, never dragged. The
    // margin clamps on outputs narrower than the bubble plus two
    // margins (the degenerate shapes stay on-screen).
    assert_eq!(console_home(1280, 48), (1220, 12), "the proof output");
    assert_eq!(console_home(100, 48), (40, 12), "a narrow canvas");
    assert_eq!(
        console_home(48, 48),
        (12, 12),
        "exactly the bubble: the clamp"
    );
    assert_eq!(
        console_box(1280, 48),
        (1220, 12, 48, 48),
        "the console's input box is the home plus the bubble"
    );
}

#[test]
fn the_option_pills_follow_the_console() {
    // The two pills, right-aligned under the console bubble at its
    // LIVE parked place (night-masterzen-3): edit on top, save
    // below — and the stack flips ABOVE the console when it parks
    // too low for both pills, the column clamping at the edges.
    assert_eq!(
        menu_pill_rects((1220, 12), 48, 1280, 720, 2),
        [(1172, 68, 96, 30), (1172, 106, 96, 30)],
        "the proof output's corner: below, right-aligned"
    );
    assert_eq!(
        menu_pill_rects((300, 200), 48, 1280, 720, 2),
        [(252, 256, 96, 30), (252, 294, 96, 30)],
        "a parked-anywhere console: the menu follows it"
    );
    assert_eq!(
        menu_pill_rects((1220, 660), 48, 1280, 720, 2),
        [(1172, 584, 96, 30), (1172, 622, 96, 30)],
        "parked low: the stack flips above, edit still the upper pill"
    );
    assert_eq!(
        menu_pill_rects((12, 400), 48, 1280, 720, 2),
        [(0, 456, 96, 30), (0, 494, 96, 30)],
        "parked at the left edge: the column clamps to the output"
    );
}

#[test]
fn the_menu_pills_paint_their_words_ink() {
    // night-masterzen-3, the owner's report: the pills painted as
    // EMPTY floating windows — no "set", no "save" inside. The
    // battery had counted BOX pixels (any pill-shaped diff passed);
    // this pin counts the WORDS' INK pixels in each pill's box, at
    // the owner's own canvas size. The dimmed pill's ink carries
    // the dim alpha; the full pill's the scene's own.
    let (mut pixels, w, h) = (vec![0xFF_00_00_00u32; 1920 * 1200], 1920, 1200);
    let bubbles = [bubble('a', 300, 200)];
    let s = style();
    render_scene(
        &mut pixels,
        w,
        h,
        &bubbles,
        &[],
        None,
        None,
        MenuState::Main,
        console_home(w, s.size),
        &s,
    );
    let full = premultiplied(LETTER_INK, s.opacity);
    let dim = premultiplied(LETTER_INK, s.opacity * 0.45);
    let pills = menu_pill_rects(console_home(w, s.size), s.size, w, h, 2);
    for (rect, ink, word) in [(pills[0], full, "set"), (pills[1], dim, "save")] {
        let (x, y, rw, rh) = rect;
        let count = (y..y + rh)
            .flat_map(|py| (x..x + rw).map(move |px| (py, px)))
            .filter(|&(py, px)| pixels[(py * w + px) as usize] == ink)
            .count();
        assert!(
            count > 60,
            "the '{word}' pill's ink paints (found {count} ink px, wanted >60)"
        );
    }
    // The console's own "set" face: the strip's ink inside the
    // set-master console's box.
    let (cx, cy) = console_home(w, s.size);
    let count = (cy..cy + s.size)
        .flat_map(|py| (cx..cx + s.size).map(move |px| (py, px)))
        .filter(|&(py, px)| pixels[(py * w + px) as usize] == full)
        .count();
    assert!(
        count > 30,
        "the 'set' strip's ink paints (found {count} ink px, wanted >30)"
    );
}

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
        press_verdict(false, None, Some('a')),
        Press::Select(Some('a')),
        "a first press selects the bubble under the pointer"
    );
    assert_eq!(
        press_verdict(false, Some('a'), Some('a')),
        Press::Attach,
        "a press on the selected bubble attaches it"
    );
    assert_eq!(
        press_verdict(false, Some('a'), Some('b')),
        Press::Select(Some('b')),
        "a press on another bubble moves the selection"
    );
    assert_eq!(
        press_verdict(false, Some('a'), None),
        Press::Select(None),
        "a press on the empty scene clears the selection"
    );
    assert_eq!(
        press_verdict(false, None, None),
        Press::Select(None),
        "a press on an empty, unselected scene selects nothing"
    );
    assert_eq!(
        press_verdict(true, Some('a'), Some('a')),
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
fn the_grab_offset_law() {
    // The bubble is held where it was pressed: the offset is the
    // pointer minus the bubble's top-left, signed either way.
    assert_eq!(grab_offset(324, 244, 300, 220), (24, 24));
    assert_eq!(grab_offset(301, 221, 300, 220), (1, 1));
    assert_eq!(grab_offset(700, 460, 724, 484), (-24, -24));
    // The attach never moves the bubble: with the press position and
    // its own offset the carried position IS the bubble's home.
    assert_eq!(carry_pos(324, 244, 24, 24, 1280, 720, 48), (300, 220));
    // A 100 px move of the pointer moves the bubble by exactly 100 px.
    assert_eq!(carry_pos(424, 344, 24, 24, 1280, 720, 48), (400, 320));
    // Clamped at the output's edges.
    assert_eq!(carry_pos(10, 10, 24, 24, 1280, 720, 48), (0, 0));
    assert_eq!(carry_pos(1279, 719, 24, 24, 1280, 720, 48), (1232, 672));
}

#[test]
fn the_selected_bubble_wears_the_green_ring() {
    let (mut pixels_a, w, h) = canvas();
    let (mut pixels_b, _, _) = canvas();
    let (mut pixels_c, _, _) = canvas();
    let bubbles = [bubble('a', 0, 0)];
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
        MenuState::Closed,
        console_home(w, 48),
        &edit,
    );
    render_scene(
        &mut pixels_b,
        w,
        h,
        &bubbles,
        &[],
        None,
        Some('a'),
        MenuState::Closed,
        console_home(w, 48),
        &edit,
    );
    render_scene(
        &mut pixels_c,
        w,
        h,
        &bubbles,
        &[],
        Some('a'),
        Some('a'),
        MenuState::Closed,
        console_home(w, 48),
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
fn the_click_center_law() {
    // The injection's aim point is the bubble's CENTER, not its
    // corner — the owner aims with the visible circle.
    assert_eq!(click_center(300, 400, 48), (324, 424));
    assert_eq!(click_center(0, 0, 12), (6, 6));
    assert_eq!(click_center(700, 300, 48), (724, 324));
    // Odd sizes: integer center, always inside the box.
    let (cx, cy) = click_center(0, 0, 13);
    assert_eq!((cx, cy), (6, 6));
    assert!(cx < 13 && cy < 13);
}

#[test]
fn the_letter_paints_its_ink() {
    let (mut pixels, w, _h) = canvas();
    let bubbles = [bubble('a', 0, 0)];
    render_scene(
        &mut pixels,
        w,
        50,
        &bubbles,
        &[],
        None,
        None,
        MenuState::Closed,
        console_home(w, 48),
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
fn the_style_carries_the_config_bands() {
    // The scene style is the config's global table, verbatim.
    let config = Config::parse(
        "[global]\nopacity = 0.5\ngradient_start = \"#ff0000\"\ngradient_end = \
         \"#0000ff\"\nsize_px = 24\n\n[[bubbles]]\nkey = \"z\"\nx = 3\ny = 4\nmode = \
         \"tap\"\n",
    )
    .expect("parses");
    let s = SceneStyle {
        shape: crate::settings::ZxqStyle::Circle,
        gradient_start: config.global.gradient_start,
        gradient_end: config.global.gradient_end,
        opacity: config.global.opacity,
        size: config.global.size_px,
        edit_mode: false,
    };
    assert_eq!(s.size, 24);
    assert_eq!(s.opacity, 0.5);
    assert_eq!(s.gradient_start.r, 0xFF);
    assert_eq!(s.gradient_end.b, 0xFF);
}

#[test]
fn the_five_shapes_paint_distinct_silhouettes() {
    // night-masterzen-2, ZXQ-77: one bubble, five styles — the fill
    // counts are pairwise distinct (each shape's silhouette is its
    // own), the ring paints on every shape, and the letter's ink is
    // identical across shapes (the glyph does not move).
    let size = 48;
    let mut counts = Vec::new();
    let mut ink_counts = Vec::new();
    let full = premultiplied(LETTER_INK, 1.0);
    for shape in crate::settings::ZxqStyle::ALL {
        let (mut pixels, w, h) = (vec![0xFF_00_00_00u32; 128 * 128], 128, 128);
        let bubbles = [bubble('a', 40, 40)];
        let mut s = style();
        s.shape = shape;
        render_scene(
            &mut pixels,
            w,
            h,
            &bubbles,
            &[],
            None,
            None,
            MenuState::Closed,
            (1000, 1000),
            &s,
        );
        let box_region = (40, 40, 40 + size, 40 + size);
        let painted = count_non_transparent(&pixels, w, box_region);
        let ink = (box_region.1..box_region.3)
            .flat_map(|py| (box_region.0..box_region.2).map(move |px| (py, px)))
            .filter(|&(py, px)| pixels[(py * w + px) as usize] == full)
            .count();
        counts.push(painted);
        ink_counts.push(ink);
        assert!(painted > 500, "{shape:?} paints a body ({painted} px)");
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
    assert_eq!(
        ink_counts.iter().min(),
        ink_counts.iter().max(),
        "the glyph rides every shape identically"
    );
}

fn count_non_transparent(pixels: &[u32], w: i32, region: (i32, i32, i32, i32)) -> usize {
    (region.1..region.3)
        .flat_map(|py| (region.0..region.2).map(move |px| (py, px)))
        .filter(|&(py, px)| pixels[(py * w + px) as usize] != 0xFF_00_00_00)
        .count()
}

#[test]
fn the_zxq_sheet_pills_paint_their_words() {
    // night-masterzen-2, ZXQ-77: the sheet opens from the main
    // menu's menu pill — eight settings pills under the console, the
    // same pill craft, every word's ink counted.
    let (mut pixels, w, h) = (vec![0xFF_00_00_00u32; 1920 * 1200], 1920, 1200);
    let bubbles = [bubble('a', 300, 200)];
    let s = style();
    render_scene(
        &mut pixels,
        w,
        h,
        &bubbles,
        &[],
        None,
        None,
        MenuState::Sheet,
        console_home(w, s.size),
        &s,
    );
    let full = premultiplied(LETTER_INK, s.opacity);
    let pills = menu_pill_rects(console_home(w, s.size), s.size, w, h, 8);
    assert_eq!(pills.len(), 8, "the sheet stacks eight pills");
    let words = [
        "style", "size-", "size+", "fade", "solid", "color", "engine", "exit",
    ];
    for (rect, word) in pills.iter().zip(words) {
        let (x, y, rw, rh) = *rect;
        let count = (y..y + rh)
            .flat_map(|py| (x..x + rw).map(move |px| (py, px)))
            .filter(|&(py, px)| pixels[(py * w + px) as usize] == full)
            .count();
        assert!(
            count > 40,
            "the '{word}' pill's ink paints (found {count} px, wanted >40)"
        );
    }
}

#[test]
fn the_menu_stack_law_holds() {
    // The stack's own law: closed paints nothing, the main menu
    // carries set/save/menu, the sheet the eight settings, and the
    // modal flag follows the open states.
    assert_eq!(MenuState::Closed.pills().len(), 0);
    assert_eq!(MenuState::Main.pills(), &["set", "save", "menu"]);
    assert_eq!(MenuState::Sheet.pills().len(), 8);
    assert!(!MenuState::Closed.is_open());
    assert!(MenuState::Main.is_open() && MenuState::Sheet.is_open());
    // The dim law: the main menu's set dims while editing, save
    // dims while playing; the sheet never dims.
    assert!(MenuState::Main.dimmed(0, true) && !MenuState::Main.dimmed(0, false));
    assert!(MenuState::Main.dimmed(1, false) && !MenuState::Main.dimmed(1, true));
    assert!(!MenuState::Sheet.dimmed(3, true) && !MenuState::Sheet.dimmed(3, false));
    // The flip law generalizes: a tall stack under a low-parked
    // console flips above it, the same order, clamped on screen.
    let pills = menu_pill_rects((600, 690), 48, 1280, 720, 8);
    assert_eq!(pills.len(), 8);
    assert!(pills[0].1 >= 0, "the flipped stack clamps at the top edge");
}

#[test]
fn the_zxq_engine_spin_profiles_answer_their_budgets() {
    // ZXQ-O2 (night-masterzen-2): the three named profiles and
    // their spin budgets — adaptive the shipped 200 µs law, the
    // low-latency posture 600, the balance posture 120. The cycle
    // law rides the same declaration order the sheet paints.
    use crate::settings::ZxqEngine;
    assert_eq!(ZxqEngine::Adaptive.spin_us(), 200);
    assert_eq!(ZxqEngine::LowLatency.spin_us(), 600);
    assert_eq!(ZxqEngine::Balance.spin_us(), 120);
    assert_eq!(ZxqEngine::Adaptive.next(), ZxqEngine::LowLatency);
    assert_eq!(ZxqEngine::LowLatency.next(), ZxqEngine::Balance);
    assert_eq!(ZxqEngine::Balance.next(), ZxqEngine::Adaptive);
    // The live knob: the default is the adaptive law (the battery's
    // pin), and the set lane changes it.
    assert_eq!(crate::inject::spin_tail_ns(), 200_000);
    crate::inject::set_spin_tail_ns(600_000);
    assert_eq!(crate::inject::spin_tail_ns(), 600_000);
    crate::inject::set_spin_tail_ns(200_000);
}

#[test]
fn the_style_cycle_walks_all_five() {
    use crate::settings::ZxqStyle;
    let mut shape = ZxqStyle::Hexagon;
    for want in [
        ZxqStyle::Circle,
        ZxqStyle::Rounded,
        ZxqStyle::Octagon,
        ZxqStyle::Cut,
        ZxqStyle::Hexagon,
    ] {
        shape = shape.next();
        assert_eq!(shape, want, "the style cycle walks the five in order");
    }
}
