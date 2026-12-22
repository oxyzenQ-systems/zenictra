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

use super::testkit::{bubble, chrome, chrome_sheet, sheet_view, style};
use super::*;
use crate::settings::ZxqEngine;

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
        menu_pill_rects((1220, 12), 48, 1280, 720, 2, MENU_PILL_W),
        [(1172, 68, 96, 30), (1172, 106, 96, 30)],
        "the proof output's corner: below, right-aligned"
    );
    assert_eq!(
        menu_pill_rects((300, 200), 48, 1280, 720, 2, MENU_PILL_W),
        [(252, 256, 96, 30), (252, 294, 96, 30)],
        "a parked-anywhere console: the menu follows it"
    );
    assert_eq!(
        menu_pill_rects((1220, 660), 48, 1280, 720, 2, MENU_PILL_W),
        [(1172, 584, 96, 30), (1172, 622, 96, 30)],
        "parked low: the stack flips above, edit still the upper pill"
    );
    assert_eq!(
        menu_pill_rects((12, 400), 48, 1280, 720, 2, MENU_PILL_W),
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
        &chrome(MenuState::Main, console_home(w, s.size)),
        &s,
    );
    let full = premultiplied(LETTER_INK, s.opacity);
    let dim = premultiplied(LETTER_INK, s.opacity * 0.45);
    let pills = menu_pill_rects(console_home(w, s.size), s.size, w, h, 2, MENU_PILL_W);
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
fn the_tree_sheet_paints_its_rows_and_marks() {
    // night-compact-1: the sheet is ONE panel — the seven rows
    // with their live values ("style: hexagon", "engine:
    // adaptive"), the expanded row's own cells flowing INLINE
    // below their row, the active option carrying its [x] mark.
    // The owner's report, answered: the old flat stack's size-
    // and size+ pills painted the IDENTICAL word (the glyph table
    // had no operators), the engine pill cycled invisibly, and
    // every setting floated as its own box.
    // The interpreted twin: the compactness law's miri-sized
    // canvas (360x460) — the tree panel flips above the console
    // at this height and every rect is canvas-relative; the
    // native lanes keep the owner's 1920x1200.
    #[cfg(miri)]
    let (w, h) = (360, 460);
    #[cfg(not(miri))]
    let (w, h) = (1920, 1200);
    let view = sheet_view(Some(SheetRow::Style));
    let console = console_home(w, 48);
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
        &chrome_sheet(view.clone(), console),
        &s,
    );
    // The pure builder first — the paint and the hit-test read
    // this same surface (one geometry law, two consumers):
    // seven rows plus the style row's five cells inline.
    let (panel, cells) = sheet_surface(console, 48, &view, w, h);
    assert!(
        panel.2 >= MENU_PILL_W && panel.3 > SHEET_ROW_H,
        "one panel, not pills"
    );
    assert_eq!(
        cells.len(),
        12,
        "seven rows and the expanded style row's five cells"
    );
    // The [x] mark rides the ACTIVE option — the visible picker the
    // invisible cycle never was.
    let active: Vec<&str> = cells
        .iter()
        .filter(|c| matches!(c.action, SheetAction::SetStyle(_)))
        .map(|c| c.word.as_str())
        .collect();
    assert_eq!(
        active,
        ["hexagon [x]", "circle", "rounded", "octagon", "cut"],
        "the active style carries its mark"
    );
    // The cells expand INLINE BELOW their own row — never as
    // independent boxes: the style cells sit after the style row
    // and before the size row.
    let style_row = cells
        .iter()
        .find(|c| c.word == "style: hexagon")
        .expect("the row carries its live value");
    let size_row = cells
        .iter()
        .find(|c| c.word == "size: 48")
        .expect("the size row");
    let first_cell = cells
        .iter()
        .find(|c| matches!(c.action, SheetAction::SetStyle(_)))
        .expect("the first style cell");
    assert!(
        first_cell.rect.1 > style_row.rect.1 && first_cell.rect.1 < size_row.rect.1,
        "the options expand inside their row's own span"
    );
    // Every row's ink counted — the same craft the old pills
    // carried, now on the tree's panel.
    let full = premultiplied(LETTER_INK, s.opacity);
    for word in [
        "style: hexagon",
        "size: 48",
        "fade: 1.0",
        "color",
        "engine: adaptive",
        "sess",
        "exit",
    ] {
        let cell = cells.iter().find(|c| c.word == word).expect(word);
        let (x, y, rw, rh) = cell.rect;
        let count = (y..y + rh)
            .flat_map(|py| (x..x + rw).map(move |px| (py, px)))
            .filter(|&(py, px)| pixels[(py * w + px) as usize] == full)
            .count();
        assert!(
            count > 40,
            "the '{word}' row's ink paints (found {count} px, wanted >40)"
        );
    }
    // The [x] mark is ink too (the mark's own glyphs — the marks
    // the font grew this night).
    let cell = cells
        .iter()
        .find(|c| c.word == "hexagon [x]")
        .expect("the active style cell");
    let (x, y, rw, rh) = cell.rect;
    let count = (y..y + rh)
        .flat_map(|py| (x..x + rw).map(move |px| (py, px)))
        .filter(|&(py, px)| pixels[(py * w + px) as usize] == full)
        .count();
    assert!(
        count > 40,
        "the [x] mark paints (found {count} px, wanted >40)"
    );
}

#[test]
fn the_engine_picker_carries_its_marks() {
    // The engine row expands to the three ZXQ-O2 profiles, the
    // active one carrying its [x] — the picker the owner asked
    // for: "harusnya ketika gue click dia munculin floating button
    // lagi option 3 scheduler apa yang mau di pick adaptive,
    // low-latency, balance, kasih tanda x biar simple artinya itu
    // udah dipakai".
    let mut view = sheet_view(Some(SheetRow::Engine));
    view.engine = ZxqEngine::LowLatency;
    let (_, cells) = sheet_surface((900, 100), 48, &view, 1920, 1200);
    let words: Vec<&str> = cells
        .iter()
        .filter(|c| matches!(c.action, SheetAction::SetEngine(_)))
        .map(|c| c.word.as_str())
        .collect();
    assert_eq!(words, ["adaptive", "low-latency [x]", "balance"]);
    assert!(
        cells.iter().any(|c| c.word == "engine: low-latency"),
        "the row word carries the live profile"
    );
}

#[test]
fn the_steppers_carry_their_operators() {
    // The size row: [-] 48 [+] — the operators VISIBLE now (the
    // old size-/size+ pills painted the identical word "size": the
    // glyph table had no marks, so the operators rendered as
    // nothing — the owner's "duplicate look" report). The fade row
    // the same, with its live decimal.
    let (_, cells) = sheet_surface(
        (900, 100),
        48,
        &sheet_view(Some(SheetRow::Size)),
        1920,
        1200,
    );
    let size_words: Vec<&str> = cells
        .iter()
        .filter(|c| {
            matches!(c.action, SheetAction::SizeStep(_))
                || (matches!(c.action, SheetAction::ToggleRow(SheetRow::Size)) && c.word == "48")
        })
        .map(|c| c.word.as_str())
        .collect();
    assert_eq!(
        size_words,
        ["[-]", "48", "[+]"],
        "the stepper reads left to right"
    );
    assert_eq!(
        cells
            .iter()
            .filter(|c| matches!(c.action, SheetAction::SizeStep(_)))
            .count(),
        2,
        "the two operator cells"
    );
    let (_, cells) = sheet_surface(
        (900, 100),
        48,
        &sheet_view(Some(SheetRow::Fade)),
        1920,
        1200,
    );
    let fade_words: Vec<&str> = cells
        .iter()
        .filter(|c| {
            matches!(c.action, SheetAction::FadeStep(_))
                || (matches!(c.action, SheetAction::ToggleRow(SheetRow::Fade)) && c.word == "1.0")
        })
        .map(|c| c.word.as_str())
        .collect();
    assert_eq!(
        fade_words,
        ["[-]", "1.0", "[+]"],
        "the fade stepper's live decimal"
    );
}

#[test]
fn the_color_row_paints_its_swatches() {
    // The color row: the saved slots as SWATCH cells (the fill is
    // the color itself, the active one carrying the mark as ink),
    // the typed strip's door, and the slot-freeing drop with its
    // dim law (the last slot stays).
    let (_, cells) = sheet_surface(
        (900, 100),
        48,
        &sheet_view(Some(SheetRow::Color)),
        1920,
        1200,
    );
    let swatches: Vec<&SheetCell> = cells.iter().filter(|c| c.fill.is_some()).collect();
    assert_eq!(swatches.len(), 2, "one cell per saved slot");
    assert_eq!(swatches[0].word, "x", "the active swatch carries the mark");
    assert_eq!(swatches[1].word, "", "the other stays a plain fill");
    assert_eq!(
        swatches[0].rect.2, SHEET_SWATCH_W,
        "the swatch cell's own width"
    );
    assert!(
        cells.iter().any(|c| c.word == "type"),
        "the typed strip's door rides the row"
    );
    let mut lone = sheet_view(Some(SheetRow::Color));
    lone.colors.truncate(1);
    let (_, cells) = sheet_surface((900, 100), 48, &lone, 1920, 1200);
    let drop = cells
        .iter()
        .find(|c| matches!(c.action, SheetAction::DropColor))
        .expect("the drop cell");
    assert!(drop.dimmed, "the last slot never drops (the dim names it)");
}

#[test]
fn the_menu_stack_law_holds() {
    // The stack's own law: closed paints nothing, the main menu
    // carries set/save/del/menu, the sheet NO pills at all — it
    // is the compact TREE now (night-compact-1: sheet_surface
    // builds its own panel and cells, never a pill stack), and
    // the modal flag follows the open states.
    assert_eq!(MenuState::Closed.pills().len(), 0);
    assert_eq!(MenuState::Main.pills(), &["set", "save", "del", "menu"]);
    assert_eq!(MenuState::Sheet.pills().len(), 0);
    assert_eq!(MenuState::Color.pills(), &["type", "next", "drop"]);
    assert!(!MenuState::Closed.is_open());
    assert!(MenuState::Main.is_open() && MenuState::Sheet.is_open());
    assert!(MenuState::Sessions.is_open() && MenuState::HexEntry.is_strip());
    assert!(MenuState::HexEntry.is_strip() && MenuState::NameEntry.is_strip());
    assert!(!MenuState::Main.is_strip() && !MenuState::Sessions.is_strip());
    // The dim law: the main menu's set dims while editing, save
    // dims while playing, del dims until a bubble is selected; the
    // sheet never dims. The dim law lives on the shared surface
    // build (one geometry law, paint and hit-test read one truth).
    let dim_main = |edit: bool, selected: Option<char>| {
        menu_surface(
            &chrome(MenuState::Main, (12, 12)),
            selected,
            edit,
            1280,
            720,
            48,
        )
        .dimmed
    };
    assert_eq!(
        dim_main(false, None),
        vec![false, true, true, false],
        "playing: save and del do not apply"
    );
    assert_eq!(
        dim_main(true, None),
        vec![true, false, true, false],
        "editing without a selection: del still has no target"
    );
    assert_eq!(
        dim_main(true, Some('a')),
        vec![true, false, false, false],
        "editing with a selection: del answers"
    );
    let sheet = menu_surface(
        &chrome(MenuState::Sheet, (12, 12)),
        None,
        false,
        1280,
        720,
        48,
    );
    assert!(sheet.dimmed.iter().all(|d| !d), "the sheet never dims");
    // The color lane's drop dims while one slot stays (the active
    // color always exists — the last slot is never dropped).
    let mut lone = chrome(MenuState::Color, (12, 12));
    lone.color_slots = 1;
    assert!(menu_surface(&lone, None, false, 1280, 720, 48).dimmed[2]);
    lone.color_slots = 3;
    assert!(!menu_surface(&lone, None, false, 1280, 720, 48).dimmed[2]);
    // The sessions browser: save + the posture toggle + the names;
    // the delete posture dims the names (the eye sees what the
    // click would do) and the toggle's word names the state it
    // leaves.
    let mut browser = chrome(MenuState::Sessions, (12, 12));
    browser.sessions = vec!["my pubg setup 1".to_string(), "my cod setup".to_string()];
    let calm = menu_surface(&browser, None, false, 1280, 720, 48);
    assert_eq!(
        calm.words,
        vec!["save", "del", "my pubg setup 1", "my cod setup"]
    );
    assert!(calm.dimmed.iter().all(|d| !d));
    browser.delete_posture = true;
    let armed = menu_surface(&browser, None, false, 1280, 720, 48);
    assert_eq!(armed.words[1], "done", "the toggle names the disarm");
    assert_eq!(
        armed.dimmed,
        vec![false, false, true, true],
        "armed: the names paint dimmed — a click deletes"
    );
    // The flip law generalizes: a tall stack under a low-parked
    // console flips above it, the same order, clamped on screen.
    let pills = menu_pill_rects((600, 690), 48, 1280, 720, 8, MENU_PILL_W);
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

// =============================================================================
// The deferred lanes, gone live (the compactness round's continuation): the
// typed-entry strip, the commit's pure law, the add lane's placement.
// =============================================================================

#[test]
fn the_entry_cells_carry_the_two_grammars() {
    // The strip's own alphabets: the hex lane types the file's own
    // format (# + the sixteen hex digits), the name lane types the
    // store's own name band (letters, digits, the space the owner's
    // example names carry).
    let hex = entry_cells(EntryKind::Hex);
    assert_eq!(hex.len(), 17, "# plus ten digits plus six letters");
    assert_eq!(hex[0], '#', "the format's own prefix is a cell");
    assert!(hex.contains(&'a') && hex.contains(&'f') && !hex.contains(&'g'));
    let name = entry_cells(EntryKind::Name);
    assert_eq!(name.len(), 37, "26 letters plus ten digits plus the space");
    assert!(name.contains(&' ') && name.contains(&'z') && name.contains(&'9'));
    // The caps: the store's own laws (7 for #rrggbb, 24 for a name).
    assert_eq!(entry_cap(EntryKind::Hex), 7);
    assert_eq!(
        entry_cap(EntryKind::Name),
        crate::settings::SESSION_NAME_MAX
    );
}

#[test]
fn the_entry_state_machine_answers_presses_under_its_cap() {
    // The strip never crashes on input (the owner's law): presses
    // land, the cap refuses extra chars, the backspace lifts, a
    // stale verdict clears on the next press.
    let mut entry = EntryState::new(EntryKind::Hex);
    assert_eq!(
        entry.field_word(),
        "#rrggbb",
        "the empty field names its format"
    );
    for ch in ['#', 'f', 'f', 'f', 'f'] {
        entry.press(ch);
    }
    assert_eq!(entry.buffer, "#ffff");
    entry.press('a');
    entry.press('b');
    assert_eq!(entry.buffer, "#ffffab", "seven chars is the cap's own edge");
    entry.press('c');
    assert_eq!(
        entry.buffer, "#ffffab",
        "the cap holds at seven — an eighth char is the no-op the cap names"
    );
    entry.backspace();
    assert_eq!(entry.buffer, "#ffffa");
    entry.verdict = Some(verdicts::WRONG_FORMAT.to_string());
    assert_eq!(entry.field_word(), verdicts::WRONG_FORMAT);
    entry.press('f');
    assert_eq!(
        entry.field_word(),
        "#ffffaf",
        "the next stroke answers the refusal — the verdict clears"
    );
    let mut name = EntryState::new(EntryKind::Name);
    assert_eq!(name.field_word(), "session name");
    for ch in "my pubg setup 1".chars() {
        name.press(ch);
    }
    assert_eq!(
        name.buffer, "my pubg setup 1",
        "the space cell types a space"
    );
    assert_eq!(
        name.buffer.chars().count(),
        15,
        "the owner's own example name rides inside the band"
    );
}

#[test]
fn the_strip_surface_law_holds() {
    // The strip's own geometry: the field on top, the cell grid
    // under it (8 a row, 36x30, 4-gap), the three action pills at
    // the bottom; the placement follows the menu stack's own law —
    // below the console when the output has room, flipped above
    // when it does not, clamped on screen.
    let surface = strip_surface((600, 12), 48, 1280, 720, EntryKind::Hex);
    assert_eq!(surface.cells.len(), 17, "one cell per alphabet char");
    assert_eq!(surface.actions.len(), 3, "ok / del / exit");
    // The field spans the surface's width (the longest verdict
    // fits), sits above the first cell row, the cells grid in
    // reading order, the actions at the bottom.
    let (fx, fy, fw, fh) = surface.field;
    assert_eq!(
        (fw, fh),
        (316, MENU_PILL_H),
        "8 cells wide plus gaps, pill-tall"
    );
    assert_eq!(fy, 12 + 48 + MENU_PILL_GAP, "below the console");
    let ((c0x, c0y, _, _), ch0) = surface.cells[0];
    assert_eq!((c0x, c0y), (fx, fy + fh + MENU_PILL_GAP));
    assert_eq!(ch0, '#');
    let ((c8x, c8y, _, _), _) = surface.cells[8];
    assert_eq!(
        (c8x, c8y),
        (fx, c0y + STRIP_CELL_H + STRIP_CELL_GAP),
        "the ninth cell opens the second row"
    );
    let (_ax, ay, aw, ah) = surface.actions[0];
    assert_eq!((aw, ah), (MENU_PILL_W, MENU_PILL_H));
    let last_row_y = surface
        .cells
        .last()
        .expect("the hex strip carries cells")
        .0
        .1;
    assert_eq!(
        ay,
        last_row_y + STRIP_CELL_H + MENU_PILL_GAP,
        "the actions sit one gap under the last cell row"
    );
    assert!(ay > c8y, "the actions sit under every cell row");
    // The flip law: a console parked low flips the strip above it,
    // clamped at the top edge — the same law the pill stack rides.
    let flipped = strip_surface((600, 700), 48, 1280, 720, EntryKind::Hex);
    let (_, ffy, _, _) = flipped.field;
    assert!(
        ffy >= 0 && ffy + MENU_PILL_H <= 700 - MENU_PILL_GAP,
        "the flipped strip clamps above the console"
    );
    // The name lane is taller (five cell rows) and never falls off
    // the output either.
    let name = strip_surface((600, 700), 48, 1280, 720, EntryKind::Name);
    let (_, nfy, _, _) = name.field;
    assert!(nfy >= 0, "the taller strip still clamps on screen");
    assert_eq!(name.cells.len(), 37);
}

#[test]
fn the_commit_law_judges_the_owners_own_examples() {
    // The owner's contract, verbatim: "#ffff" is a REFUSAL with the
    // indicator on the input field ("wrong format colors" — no
    // crash), "#a1b2c3" applies realtime and saves a slot, the
    // default "#a855f7" re-applies without a second slot.
    let purple = crate::config::Rgb::parse("#a855f7").unwrap();
    let colors = vec![purple];
    match entry_commit(EntryKind::Hex, "#ffff", &colors, &[]) {
        CommitVerdict::Refuse(word) => assert_eq!(word, verdicts::WRONG_FORMAT),
        other => panic!("#ffff must refuse, not commit: {other:?}"),
    }
    match entry_commit(EntryKind::Hex, "a1b2c3", &colors, &[]) {
        CommitVerdict::Refuse(word) => assert_eq!(word, verdicts::WRONG_FORMAT),
        other => panic!("a bare hex string must refuse (the # is the contract): {other:?}"),
    }
    match entry_commit(EntryKind::Hex, "#a1b2c3", &colors, &[]) {
        CommitVerdict::ApplyHex {
            color,
            push_slot,
            stay_open,
        } => {
            assert_eq!(color, crate::config::Rgb::parse("#a1b2c3").unwrap());
            assert!(push_slot, "a new color saves a slot while there is room");
            assert_eq!(stay_open, None, "a clean commit closes the strip");
        }
        other => panic!("#a1b2c3 must commit: {other:?}"),
    }
    match entry_commit(EntryKind::Hex, "#a855f7", &colors, &[]) {
        CommitVerdict::ApplyHex { push_slot, .. } => {
            assert!(!push_slot, "an already-saved color needs no second slot");
        }
        other => panic!("#a855f7 must commit: {other:?}"),
    }
    // The ten-slot law: a full palette still applies a NEW color
    // (realtime), and the verdict names the slot law while the
    // strip stays open — the owner's "need remove atleas 1 for new
    // color".
    let mut full_colors = vec![purple; crate::settings::COLOR_SLOTS_MAX];
    full_colors[9] = crate::config::Rgb::parse("#010203").unwrap();
    match entry_commit(EntryKind::Hex, "#010204", &full_colors, &[]) {
        CommitVerdict::ApplyHex {
            color,
            push_slot,
            stay_open,
        } => {
            assert_eq!(color, crate::config::Rgb::parse("#010204").unwrap());
            assert!(!push_slot, "the law refuses the eleventh slot");
            assert_eq!(stay_open, Some(verdicts::SLOTS_FULL));
        }
        other => panic!("a full palette still applies realtime: {other:?}"),
    }
    match entry_commit(EntryKind::Hex, "#010203", &full_colors, &[]) {
        CommitVerdict::ApplyHex {
            push_slot,
            stay_open,
            ..
        } => {
            assert!(!push_slot, "a saved color needs no slot");
            assert_eq!(stay_open, None, "and closes clean");
        }
        other => panic!("a saved color still commits: {other:?}"),
    }
    // The name laws: the band, the all-spaces refusal, the owner's
    // own examples, the ten-slot ceiling with the re-save's room.
    match entry_commit(EntryKind::Name, "   ", &[], &[]) {
        CommitVerdict::Refuse(word) => assert_eq!(word, verdicts::NAME_BAND),
        other => panic!("an all-spaces name must refuse: {other:?}"),
    }
    let long = "x".repeat(crate::settings::SESSION_NAME_MAX + 1);
    match entry_commit(EntryKind::Name, &long, &[], &[]) {
        CommitVerdict::Refuse(word) => assert_eq!(word, verdicts::NAME_BAND),
        other => panic!("a 25-char name must refuse: {other:?}"),
    }
    match entry_commit(EntryKind::Name, "my pubg setup 1", &[], &[]) {
        CommitVerdict::SaveSession { name } => {
            assert_eq!(
                name, "my pubg setup 1",
                "the owner's own example name commits"
            )
        }
        other => panic!("'my pubg setup 1' must save: {other:?}"),
    }
    let ten: Vec<crate::settings::Session> = (0..crate::settings::SESSION_SLOTS_MAX)
        .map(|i| crate::settings::Session {
            name: format!("setup {i}"),
            layout: vec![],
        })
        .collect();
    match entry_commit(EntryKind::Name, "my cod setup", &[], &ten) {
        CommitVerdict::Refuse(word) => assert_eq!(word, verdicts::SESSIONS_FULL),
        other => panic!("an eleventh session must refuse: {other:?}"),
    }
    // The re-save: a same-named session updates in place — the
    // owner saves "my pubg setup 1" again after tuning it.
    match entry_commit(EntryKind::Name, "setup 3", &[], &ten) {
        CommitVerdict::SaveSession { name } => assert_eq!(name, "setup 3"),
        other => panic!("a same-named re-save must commit: {other:?}"),
    }
}

#[test]
fn the_add_lanes_placement_cascades_from_the_center() {
    // The add lane's placement: the output's center when it is
    // free, one step down-right past a collision, clamped at the
    // edges — the owner drags it home.
    let size = 48;
    let empty: Vec<crate::config::Bubble> = Vec::new();
    assert_eq!(spawn_position(&empty, 1280, 720, size), (616, 336));
    let center = bubble('a', 616, 336);
    let (x, y) = spawn_position(&[center], 1280, 720, size);
    assert_eq!(
        (x, y),
        (672, 392),
        "one step (size + 8) past the parked bubble"
    );
    let taken: Vec<crate::config::Bubble> = (0..6)
        .map(|i| bubble('a', 616 + i * 56, 336 + i * 56))
        .collect();
    let (x, y) = spawn_position(&taken, 1280, 720, size);
    assert_eq!(
        (x, y),
        (952, 672),
        "the cascade walks the diagonal to the clamp's edge"
    );
    assert!(
        x + size <= 1280 && y + size <= 720,
        "the clamp holds the placement on screen"
    );
}
