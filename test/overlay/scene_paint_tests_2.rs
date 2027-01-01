// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The paint lane's pins, part two of five: the style and window cell estate - the seven silhouettes, the whole letter and corner inkers across the size band, the half-row lift, the keyboard field's buffer, the pressed cell's sink, the grey rim and the solid grip.

//! A pure move at the #[test] boundaries (night-cybercryo-9, the 600-LOC law): every test byte-identical, the wiring in scene.rs names the five parts, and the shared ink counter lives in the testkit.

use super::testkit::{
    bubble, chrome, chrome_window, count_non_transparent, krypton_full_ink, krypton_top_row, style,
    window_view,
};
// The canvas twin's readers ride the native-only boxes (the grey
// rim, the grip): the mirrored build reads no canvas here.
#[cfg(not(miri))]
use super::testkit::canvas;
use super::*;
use crate::keys::Key;
#[test]
fn the_whole_letter_rides_every_shape_across_the_size_band() {
    // night-cybergym-6, the whole-letter law across the size band —
    // and oQs DEEP, the owner's pick, retired the box-band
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
                &chrome((1000, 1000)),
                &s,
            );
            let box_region = (bx, by, bx + size, by + size);
            let painted = count_non_transparent(&pixels, w, box_region);
            let ink = (box_region.1..box_region.3)
                .flat_map(|py| (box_region.0..box_region.2).map(move |px| (py, px)))
                .filter(|&(py, px)| pixels[(py * w + px) as usize] == full)
                .count();
            counts.push(painted);
            // The whole-letter law, on the field face
            // (night-caffeine-2): the pixels whose centers sit a
            // half-pixel or deeper inside the ink are exactly the
            // full ink that lands, whatever the size.
            let expected = krypton_full_ink('a', shape, size);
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
    // night-cybergym-6, oQs DEEP — the inscribed-cell law's own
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
                    &chrome((1000, 1000)),
                    &s,
                );
                let ink = (by..by + size)
                    .flat_map(|py| (bx..bx + size).map(move |px| (py, px)))
                    .filter(|&(py, px)| pixels[(py * w + px) as usize] == full)
                    .count();
                // The field face's law (night-caffeine-2): the
                // half-pixel-deep centers are the full ink.
                let expected = krypton_full_ink(c, shape, size);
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
    // night-cybergym-6, oQs DEEP — the optical centering: a
    // lone x-height letter's glyph box lifts exactly half a row
    // (rows 0-1 blank, the table's own x-height signature), so the
    // ink mass sits centered in the round bubble. Everything else
    // keeps the geometric seat: the full-height 'b' (rows 0-6
    // inked), the minus (a mark — its ink already sits at the
    // center row). The pin reads the ink's own top row against the
    // table's first inked row: lifted for the x-height letter, dead
    // on the seat for the others.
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
            &chrome((1000, 1000)),
            &s,
        );
        // The probe rides the field face's own ink (night-caffeine-
        // 2): the glyph's TOP row is grid-aligned — its top edge sits
        // on a device boundary — so every pixel of that row
        // saturates to the full ink composed src-over the fill
        // (identical bytes to the old overwrite at alpha 1.0). The
        // top ROW is the law; the coverage is the field's.
        let is_ink = |p: u32| {
            let a = p >> 24;
            a > 0
                && (p & 0xFF_FF_FF)
                    == (premultiplied(LETTER_INK, f64::from(a) / 255.0) & 0xFF_FF_FF)
        };
        let ink_top = (by..by + size)
            .flat_map(|py| (bx..bx + size).map(move |px| (py, px)))
            .find(|&(py, px)| is_ink(pixels[(py * w + px) as usize]))
            .expect("the glyph paints ink")
            .0;
        let scale = glyph_scale_for(crate::settings::AdcStyle::Circle, size);
        // The half-row lift rides the BOX (the painter's own law);
        // the field never shrinks a glyph, so the first inked device
        // row lands exactly at the source table's first inked row
        // times the scale (night-caffeine-2).
        let gy0 = (size - 7 * scale) / 2 - i32::from(expect_lift) * (scale / 2);
        let expected_top = krypton_top_row(c, by + gy0, scale);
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
#[cfg_attr(
    miri,
    ignore = "the whole oQs-control window renders scrolled at the 240x160 twin under the interpreter - measured past 7 min on the CI evening fleet (night-caffeine-5's run, the seat's grind from the last ok to the wall) while its native lane runs the same assertions in under a second - the estate pin's own precedent: the named-ignore carries its measured price, the native lanes own the pin"
)]
fn the_keyboard_field_paints_the_buffer_in_the_window() {
    // night-cybercryo-2: the strips retired — the keyboard rides
    // INSIDE the window. The input field's cell paints the typed
    // buffer ("your input: #a855f7" for a color-lane form),
    // and the debug row carries the refusal's own word. The field
    // rides DEEP in the estate, so the pin scrolls it into the
    // viewport and reads the ink there (the vacuous-green trap this
    // suite exists to kill).
    #[cfg(miri)]
    let (w, h) = (240, 160);
    #[cfg(not(miri))]
    let (w, h) = (1920, 1200);
    let (mut pixels, w, h) = (vec![0xFF_00_00_00u32; (w * h) as usize], w, h);
    let s = style();
    let mut view = window_view();
    view.kbd_form = Some(KbdFormView {
        lane: KbdLane::Color,
        buffer: "#a855f7".to_string(),
        refusal: None,
        refusal_word: None,
        blink_on: false,
    });
    let (panel, _, cells_zero, labels) = window_surface_centered(&view, w, h);
    let (viewport_top, _) = window_viewport(panel);
    let field = cells_zero
        .iter()
        .find(|c| c.word == "your input: #a855f7")
        .expect("the color lane's input field rides the estate");
    let scroll = (field.rect.1 - viewport_top).max(0);
    let (_, _, cells, _) = window_surface_centered_at(&view, w, h, scroll);
    let field = cells
        .iter()
        .find(|c| c.word == "your input: #a855f7")
        .expect("the color lane's input field rides the scrolled rows");
    assert_eq!(
        field.word, "your input: #a855f7",
        "the field carries the typed buffer"
    );
    let mut chrome = chrome_window(view.clone(), console_home(w, s.size));
    chrome.window_origin = (panel.0, panel.1);
    chrome.window_scroll = scroll;
    render_scene(&mut pixels, w, h, &[], &[], None, None, &chrome, &s);
    // The field's ink paints inside its box. The py walk clips to the
    // canvas the paint clipped to (night-cybercryo-16): the mirrored
    // seat's scroll lifts the field's box across the twin canvas's
    // bottom row, and an unclipped walk read past the buffer — the
    // index-out-of-bounds the miri lane caught (38422 in a
    // 38400-element twin) while the native canvas never wore it.
    let (x, y, rw, rh) = field.rect;
    let ink = (y..(y + rh).min(h))
        .flat_map(|py| (x..(x + rw).min(w)).map(move |px| (py, px)))
        .filter(|&(py, px)| pixels[(py * w + px) as usize] == premultiplied(LETTER_INK, 1.0))
        .count();
    assert!(
        ink > 40,
        "the field paints its typed buffer (found {ink} px)"
    );
    // The debug row names the lane's health while no refusal stands.
    assert!(
        labels.iter().any(|l| l.word == "debug: none all fine"),
        "the debug row paints its clean word"
    );
}

#[test]
#[cfg_attr(
    miri,
    ignore = "the owner's own 1920x1200 canvas, scrolled: 2.3M elements the interpreter pays element by element - the press-sink pin's geometry has no twin, so the native lanes own it (the miri admission law's named-ignore shape; the paint seam's wall priced it at the whole leg's budget)"
)]
fn the_pressed_window_cell_sinks_its_ink_and_only_its_own() {
    // night-cybergym-3, the premium touch's paint law (the
    // completion pass): the pressed cell's INK paints
    // PRESS_SINK_PX rows lower — "it drops a little, then comes back"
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
    fn ink_top(pixels: &[u32], w: i32, rect: (i32, i32, i32, i32)) -> Option<i32> {
        let (x, y, rw, rh) = rect;
        (y..y + rh).find(|&py| {
            (x..x + rw).any(|px| pixels[(py * w + px) as usize] == premultiplied(LETTER_INK, 1.0))
        })
    }

    // The unpressed baseline: both cells' ink starts at the same
    // row (one row, one glyph law) — and the ink is REALLY there
    // (a None here is the vacuous-green trap, never a pass).
    let mut chrome = chrome_window(view.clone(), console_home(w, s.size));
    chrome.window_origin = (panel.0, panel.1);
    chrome.window_scroll = scroll;
    render_scene(&mut pixels, w, h, &[], &[], None, None, &chrome, &s);
    let add_top = ink_top(&pixels, w, add.rect);
    let del_top = ink_top(&pixels, w, del.rect);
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
    let add_sunk = ink_top(&pixels, w, add.rect);
    let del_still = ink_top(&pixels, w, del.rect);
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
fn the_rim_is_ambient_under_any_color() {
    // night-cybergym-3's law had the rim a CONSTANT grey ("if the
    // user changes the theme or a custom color it has no effect,
    // deliberate by design"); night-cafe-1, the owner's new word,
    // retired it: the rim is ambient like the window's light - its
    // resting shade the live color's own dark twin, the crest that
    // walks it the live color itself. A scene whose whole hot red
    // frames the window in red's twin, and the old grey is gone.
    let (mut pixels, w, h) = canvas();
    let mut s = style();
    let red = Rgb {
        r: 0xff,
        g: 0x10,
        b: 0x10,
    };
    s.gradient_start = red;
    s.gradient_end = red;
    let (panel, _, _, _) = window_surface_centered(&window_view(), w, h);
    let (px, py, _pw, _ph) = panel;
    let mut chrome = chrome_window(window_view(), console_home(w, s.size));
    chrome.window_origin = (px, py);
    render_scene(&mut pixels, w, h, &[], &[], None, None, &chrome, &s);
    // The rim's left band, a GAP row below the grip: a shade between
    // the red's ink and the red itself at FULL opacity (the fade row
    // is a bubble property, the window never reads it) - never grey.
    let pixel = pixels[((py + 38) * w + px - 1) as usize];
    let ink = super::window_backdrop::ambient_ink(red);
    let (r, g) = ((pixel >> 16) & 0xFF, (pixel >> 8) & 0xFF);
    assert_ne!(
        pixel,
        premultiplied(testkit::RETIRED_GREY, 1.0),
        "the old grey is gone from the rim"
    );
    assert!(
        r >= u32::from(ink.r) && r <= u32::from(red.r),
        "the red channel rides the ink-to-color band: {r}"
    );
    assert!(
        g <= u32::from(red.g),
        "no grey's green ever rides the red scene's rim: {g}"
    );
    assert_eq!(pixel >> 24, 0xFF, "the rim paints at full opacity");
    // The control half: the scene's own gradient really was red (the
    // panel's cells carry it), so the rim's red twin is the ambient
    // law reading the live color, never an accident of the style.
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
fn the_grip_paints_nothing_the_panels_black_is_its_face() {
    // night-caffeine-2, the owner's ask ("the header above the
    // set-master floating window: drop it, switch to a black
    // background consistent with its parent"): the grey band RETIRES
    // whole — the strip paints nothing, the panel's own pure black
    // scrim IS the header's face, consistent with its parent. The
    // handle lives on in the hit-test (the drag law never moved);
    // the paint's sample reads the panel's black wherever the strip
    // rides. (The band's own history: night-cybergym-4 made it
    // solid, night-cybergym-7 dimmed it deep grey — both laws die
    // with the band.)
    let (mut pixels, w, h) = canvas();
    let s = style();
    let view = window_view();
    let (panel, grip, _cells, _labels) = window_surface_centered(&view, w, h);
    let (px, py, _pw, _ph) = panel;
    let mut chrome = chrome_window(view.clone(), console_home(w, s.size));
    chrome.window_origin = (px, py);
    render_scene(&mut pixels, w, h, &[], &[], None, None, &chrome, &s);
    let (gx, gy, gw, _gh) = grip;
    // The strip's own row, sampled across its width: the panel's
    // black scrim, solid — no band, no wash, nothing but the
    // parent's own face. (night-cybermaster-4: the grip rect is the
    // whole header block now; the strip this pin reads is its FIRST
    // row, the one row that paints nothing - the title and the rule
    // below it paint their own ink, by their own pins.)
    let scrim = premultiplied(BLACK, 1.0);
    for dy in [4, SHEET_ROW_H / 2, SHEET_ROW_H - 5] {
        for dx in [4, gw / 2, gw - 5] {
            assert_eq!(
                pixels[((gy + dy) * w + gx + dx) as usize],
                scrim,
                "the grip strip's row {dy} paints the panel's own black at x offset {dx}"
            );
        }
    }
}

// The 1280x720 canvas this pin reads is the file's not-miri one
// (the compactness law's 160x90 twin cannot hold the panel).
#[cfg(not(miri))]
#[test]
fn a_covered_panel_paints_its_own_black_alone() {
    // night-cybermaster-4's follow-up (the owner's curtain over a
    // resize): with the cover up, every pixel of the panel's
    // interior is the panel's own scrim - no title, no cells, no
    // backdrop, no furniture - while the rim still stands around
    // it; with the cover down the same pixels carry the estate. The
    // paint reads the chrome view's flag alone, so the frozen
    // resize's paced paints (which hand the flag) pay a box.
    let (mut pixels, w, h) = canvas();
    let s = style();
    let view = window_view();
    let (panel, _grip, _cells, labels) = window_surface_centered(&view, w, h);
    let (px, py, pw, ph) = panel;
    let title = labels[0].rect;
    let render = |blank: bool| {
        let mut buf = vec![0u32; (w * h) as usize];
        let mut chrome = chrome_window(view.clone(), console_home(w, s.size));
        chrome.window_origin = (px, py);
        chrome.window_blank = blank;
        render_scene(&mut buf, w, h, &[], &[], None, None, &chrome, &s);
        buf
    };
    let open = render(false);
    let covered = render(true);
    let at = |buf: &[u32], x: i32, y: i32| buf[(y * w + x) as usize];
    let scrim = at(&covered, px + pw / 2, py + ph / 2);
    // The interior, inset past the corners' curves: one colour.
    for y in (py + 20)..(py + ph - 20) {
        for x in (px + 20)..(px + pw - 20) {
            assert_eq!(
                at(&covered, x, y),
                scrim,
                "the covered panel is its own black at ({x},{y})"
            );
        }
    }
    // The same estate lit when the cover is down: the title's band
    // and the viewport both carry ink.
    let lit = |buf: &[u32], x0: i32, y0: i32, x1: i32, y1: i32| {
        (y0..y1)
            .flat_map(|y| (x0..x1).map(move |x| (x, y)))
            .filter(|&(x, y)| at(buf, x, y) != scrim)
            .count()
    };
    let (tx, ty, tw, th) = title;
    assert!(
        lit(&open, tx, ty, tx + tw, ty + th) > 50,
        "the title's band carries the estate's ink when the cover is down"
    );
    assert_eq!(
        lit(&covered, tx, ty, tx + tw, ty + th),
        0,
        "and nothing when the cover is up"
    );
    let (viewport_top, viewport_bottom) = window_viewport(panel);
    assert!(
        lit(&open, px + 20, viewport_top, px + pw - 20, viewport_bottom) > 1_000,
        "the viewport carries the estate when the cover is down"
    );
    assert_eq!(
        lit(
            &covered,
            px + 20,
            viewport_top,
            px + pw - 20,
            viewport_bottom
        ),
        0,
        "and the panel's black alone when it is up"
    );
    // The rim stands around the curtain: the band just outside the
    // panel's left edge still paints.
    assert_ne!(
        at(&covered, px - 1, py + ph / 2),
        0,
        "the rim's band paints beside a covered panel"
    );
    let _ = &mut pixels;
}
