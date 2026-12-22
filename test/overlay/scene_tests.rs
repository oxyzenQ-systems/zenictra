// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The scene lane's tests — the scene laws (the regions, the gesture
//! cadence, the carry and clamp math) and the chrome pins (the
//! set-master console and the option pills' ink), pinned pixel by
//! pixel. The bubble renderer's own paint pins live in
//! scene_paint_tests.rs — the compactness law's micro-split seam
//! (night-masterzen-2): the interpreted audit runs the two lanes as
//! parallel CI jobs, and a rename inside either family stays inside
//! its family. The Wayland half is compositor-gated hardware; the
//! proof battery drives the real surface.

use super::testkit::{bubble, style};
use super::*;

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
    // The interpreted twin: the compactness law's miri-sized canvas
    // (360x220) — the console, the pill stack, and the ink counts
    // are all canvas-relative, so the pin reads the same law at a
    // fraction of the interpreted cost; the native lanes keep the
    // owner's 1920x1200.
    #[cfg(miri)]
    let (w, h) = (360, 220);
    #[cfg(not(miri))]
    let (w, h) = (1920, 1200);
    let (mut pixels, w, h) = (vec![0xFF_00_00_00u32; (w * h) as usize], w, h);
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
fn the_zxq_sheet_pills_paint_their_words() {
    // night-masterzen-2, ZXQ-77: the sheet opens from the main
    // menu's menu pill — eight settings pills under the console, the
    // same pill craft, every word's ink counted.
    // The interpreted twin: the compactness law's miri-sized canvas
    // (360x400) — the eight-pill stack needs 364 rows below the
    // console, and every rect is canvas-relative; the native lanes
    // keep the owner's 1920x1200.
    #[cfg(miri)]
    let (w, h) = (360, 400);
    #[cfg(not(miri))]
    let (w, h) = (1920, 1200);
    let (mut pixels, w, h) = (vec![0xFF_00_00_00u32; (w * h) as usize], w, h);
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
