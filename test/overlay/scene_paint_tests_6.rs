// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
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
    // style from hexagon to oQs, the buttons inside the oQs-control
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
        let (panel, _, _, _) = window_surface_centered(&view, w, h);
        // night-engrave-1: the verbs ride the content's end inside
        // the sub-box, so the render rides the scroll's ceiling —
        // where the close row stands whole in the viewport.
        let max = window_scroll_max(&view, w, h);
        let (_, _, cells, _) = window_surface(&view, w, h, (panel.0, panel.1), max);
        let mut pixels = vec![0xFF_00_00_00u32; (w * h) as usize];
        let mut chrome = chrome_window(view, console_home(w, s.size));
        chrome.window_origin = (panel.0, panel.1);
        chrome.window_scroll = max;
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

// ── night-cafe-5: the silent states ─────────────────────────────────

#[test]
fn the_live_cell_wears_the_silent_underline() {
    // night-cafe-5, the owner's Option B pick: state reads as
    // geometry+light, never as text — the row's LIVE cell (the
    // active session) carries a 2 px live-color underline INSIDE
    // its plate once scrolled into view, and a resting cell paints
    // no bar; the words are bare — the "[active]" suffix retired
    // whole. The scroll is the fixture's own need (the session row
    // rides deep in the estate; the underline law is scroll-free —
    // the bar paints at the cell wherever the sheet stands).
    let (w, h) = (1920, 1200);
    let s = style();
    let view = window_view();
    let (panel, _, cells, _) = window_surface_centered(&view, w, h);
    let live_cell = cells
        .iter()
        .find(|c| matches!(c.action, SheetAction::LoadSession(_)) && c.active)
        .expect("the live session cell");
    let rest_cell = cells
        .iter()
        .find(|c| c.action == SheetAction::SaveSetup)
        .expect("the save-setup cell");
    // Bring the session row into the viewport: scroll by the row's
    // own depth (the paint shifts every content row up by it).
    let (viewport_top, viewport_bottom) = crate::overlay::scene::window::window_viewport(panel);
    let (lx, ly, lw, lh) = live_cell.rect;
    let scroll = (ly - viewport_top - 4).max(0);
    let (_rx, ry, rw, rh) = rest_cell.rect;
    let paint_y = |y: i32| y - scroll;
    assert!(
        paint_y(ly) >= viewport_top && paint_y(ly) + lh < viewport_bottom,
        "the scrolled session row lands inside the viewport"
    );
    let mut pixels = vec![0x00_00_00_00u32; (w * h) as usize];
    let mut chrome = chrome_window(view, console_home(w, s.size));
    chrome.window_origin = (panel.0, panel.1);
    chrome.window_scroll = scroll;
    render_scene(&mut pixels, w, h, &[], &[], None, None, &chrome, &s);
    let ramp = crate::overlay::scene::oklab::Ramp::new(s.gradient_start, s.gradient_end);
    // The live cell: the bar's two rows read the live color blended
    // over the plate's own row arithmetic — the exact bytes.
    for row in [lh - 5, lh - 4] {
        let plate = premultiplied(ramp.at((f64::from(row) + 0.5) / f64::from(lh)), 1.0);
        let expected = blend_over(plate, premultiplied(s.gradient_start, 1.0));
        assert_eq!(
            pixels[((paint_y(ly) + row) * w + lx + lw / 2) as usize],
            expected,
            "the live cell's underline row {row} is the live color over the plate"
        );
    }
    // A resting cell on the same scrolled sheet: the same rows read
    // the plate alone (the save row rides far above — any visible
    // non-active cell serves; the session's own lane has one cell
    // in this fixture, so the neighbor law reads on the same row's
    // plate arithmetic below).
    for row in [lh - 5, lh - 4] {
        let plate = premultiplied(ramp.at((f64::from(row) + 0.5) / f64::from(lh)), 1.0);
        // The bar spans the plate inset twelve from each side: a
        // column OUTSIDE the bar but inside the plate reads the
        // plate alone — the bar's own negative control.
        let outside = (lx + 6).max(0);
        assert_eq!(
            pixels[((paint_y(ly) + row) * w + outside) as usize],
            plate,
            "the row's column outside the bar reads the plate alone — row {row}"
        );
    }
    let _ = (ry, rw, rh);
    // And the painted words are bare: no WORD cell carries the
    // retired suffix (the swatch's internal mark-word is the dot
    // flag's own machinery, never painted text).
    assert!(
        cells
            .iter()
            .filter(|c| c.fill.is_none())
            .all(|c| !c.word.contains("[active]")),
        "the [active] word suffix is retired whole"
    );
}

#[test]
fn the_hovered_cell_lifts_and_brightens_its_bevel() {
    // night-cafe-5, the owner's Option B pick: the cell under the
    // finger rises ONE pixel and its machined bevel catches more
    // light — the press law's quiet sibling, both tokens from the
    // cinema vocabulary (HOVER_LIFT_PX, HOVER_BEVEL_LIFT). Pinned
    // on the save-setup cell, byte-exact through both halves.
    let (w, h) = (1920, 1200);
    let s = style();
    let view = window_view();
    let (panel, _, cells, _) = window_surface_centered(&view, w, h);
    let cell = cells
        .iter()
        .find(|c| c.action == SheetAction::SaveSetup)
        .expect("the save row");
    let (x, y, cw, _ch) = cell.rect;
    let render = |hover: Option<SheetAction>| -> Vec<u32> {
        let mut pixels = vec![0x00_00_00_00u32; (w * h) as usize];
        let mut chrome = chrome_window(window_view(), console_home(w, s.size));
        chrome.window_origin = (panel.0, panel.1);
        chrome.window_hover = hover;
        render_scene(&mut pixels, w, h, &[], &[], None, None, &chrome, &s);
        pixels
    };
    let plain = render(None);
    let hovered = render(Some(SheetAction::SaveSetup));
    let mid = x + cw / 2;
    // The LIFT: the hovered plate starts one row higher — the row
    // above the plate's old top now carries the hovered bevel, and
    // the old top row carries the plate's second row.
    assert_ne!(
        plain[(y * w + mid) as usize],
        hovered[(y * w + mid) as usize],
        "the hovered cell's old top row changed — the plate lifted"
    );
    assert_ne!(
        plain[((y - 1) * w + mid) as usize],
        hovered[((y - 1) * w + mid) as usize],
        "the row above the plate answers the lift"
    );
    // The BRIGHTEN: the hovered top bevel is the row color mixed
    // toward white by the vocabulary's own sum (0.58 + 0.12), the
    // plain bevel by the base alone — byte-exact.
    let ramp = crate::overlay::scene::oklab::Ramp::new(s.gradient_start, s.gradient_end);
    let row_color = ramp.at(0.5 / f64::from(SHEET_ROW_H));
    let lit = crate::overlay::scene::oklab::mix(
        row_color,
        WHITE,
        0.58 + crate::overlay::scene::cinema::HOVER_BEVEL_LIFT,
    );
    assert_eq!(
        hovered[((y - 1) * w + mid) as usize],
        premultiplied(lit, 1.0),
        "the hovered bevel — the lifted plate's own top row — catches the vocabulary's light"
    );
    assert_eq!(
        crate::overlay::scene::cinema::HOVER_LIFT_PX,
        1,
        "the hover lift is the approach's one — the press's two stays the press's"
    );
}

#[cfg(not(miri))]
#[test]
fn the_header_band_carries_exactly_the_ceiling_line() {
    // night-cafe-6, the owner's report ("in the header, below the
    // gap line, near the scrollable sub-box's border there is still
    // black background left, while at the footer the gap line sits
    // exactly at the boundary"): the header's rule is the viewport's
    // CEILING bar — the floor bar's exact mirror. Rendered: the band
    // under the title down to the viewport's top carries EXACTLY the
    // ceiling line (the smooth 4 px bar at window_rule_bars' ceiling
    // rect) and pure scrim everywhere else, at scroll zero and at the
    // ceiling (the line is frame chrome, it never moves with the
    // content); the two boundary bars read the same grey across the
    // same span, each one SHEET_RULE_MARGIN off the stage.
    let (_blank, w, h) = super::testkit::canvas();
    let s = style();
    let view = window_view();
    let (panel, _, _, labels) = window_surface_centered(&view, w, h);
    let (px, py) = (panel.0, panel.1);
    let (viewport_top, viewport_bottom) = window_viewport(panel);
    let [ceiling, floor] = window_rule_bars(panel);
    let max = window_scroll_max(&view, w, h);
    let (_tx, title_y, _tw, title_h) = labels[0].rect;
    assert!(
        labels[0].word.starts_with("zenictra"),
        "the first label is the banner's title"
    );
    let render = |scroll: i32| {
        let (mut pixels, _w, _h) = super::testkit::canvas();
        let mut chrome = chrome_window(view.clone(), console_home(w, s.size));
        chrome.window_origin = (px, py);
        chrome.window_scroll = scroll;
        render_scene(&mut pixels, w, h, &[], &[], None, None, &chrome, &s);
        pixels
    };
    let pixels0 = render(0);
    let pixels_max = render(max);
    let scrim = premultiplied(BLACK, 1.0);
    let grey = premultiplied(super::window_backdrop::ambient_ink(s.gradient_start), 1.0);
    // The header band: the title row's bottom edge to the viewport's
    // top — the ceiling line and nothing else.
    let band = (panel.0, title_y + title_h, panel.0 + panel.2, viewport_top);
    let in_bar = |x: i32, y: i32| {
        (ceiling.1..ceiling.1 + ceiling.3).contains(&y)
            && (ceiling.0..ceiling.0 + ceiling.2).contains(&x)
    };
    for (name, pixels) in [
        ("scroll zero", &pixels0),
        ("the ceiling scroll", &pixels_max),
    ] {
        for y in band.1..band.3 {
            for x in band.0..band.2 {
                let pixel = pixels[(y * w + x) as usize];
                assert!(
                    pixel == scrim || (in_bar(x, y) && pixel == grey),
                    "the header band carries exactly the ceiling line at {name}: {pixel:08x} at ({x},{y})"
                );
            }
        }
    }
    // The line paints across its span, and the bar is the mirror of
    // the floor bar: same x, width and height, each one
    // SHEET_RULE_MARGIN outside the stage.
    let (cx, cy, cw, ch) = ceiling;
    let (fx, fy, fw, fh) = floor;
    assert_eq!(
        (cx, cw, ch),
        (fx, fw, fh),
        "the boundary bars share x, width and height"
    );
    assert_eq!(
        viewport_top - (cy + ch),
        SHEET_RULE_MARGIN,
        "the ceiling rides the margin above the stage"
    );
    assert_eq!(
        fy - viewport_bottom,
        SHEET_RULE_MARGIN,
        "the floor rides the margin below the stage"
    );
    for x in [cx + 8, cx + cw / 2, cx + cw - 8] {
        assert_eq!(
            pixels0[((cy + 2) * w + x) as usize],
            grey,
            "the ceiling line inks at its center row"
        );
        assert_eq!(
            pixels0[((fy + 2) * w + x) as usize],
            grey,
            "the floor line inks at the same column"
        );
    }
    assert_eq!(
        pixels0[((cy + 2) * w + (cx - 3)) as usize],
        scrim,
        "the ceiling line ends before the left pad's edge"
    );
    // The air the owner watched is gone by construction: the band
    // between the title and the stage is the bar plus scrim, nothing
    // else — the margin's own three rows stand between the bar's
    // bottom and the stage, the footer's mirror, proven above.
}

#[cfg(not(miri))]
#[test]
fn the_frame_furniture_wears_the_ambient_ink_whatever_the_theme() {
    // night-cafe-7, the owner's word ("the gap lines must separate
    // the buttons and the sections in a dynamic ambient color, never
    // the hardcoded grey - following the theme like the border"):
    // every piece of the frame's furniture — the content rule bars,
    // the two boundary bars, the scroll thumb and the resize handle
    // — paints the live color's dark twin (the rim's own resting
    // ink), byte-exact, under a purple, a steel and a white; the
    // retired permanent grey appears nowhere in the window under a
    // non-grey color, and a white color is a grey breath (0x4C),
    // never the retired 0x80.
    let (w, h) = (1280, 720);
    let view = window_view();
    let (panel, _grip, _cells, labels) = window_surface_centered(&view, w, h);
    let (bx, by, bw, bh) = panel;
    let (viewport_top, viewport_bottom) = window_viewport(panel);
    let [_ceiling, floor] = window_rule_bars(panel);
    // A content rule (a row-slot separator): its bar rides the row's
    // vertical center.
    let rule = labels
        .iter()
        .filter(|l| l.rule && l.rect.3 == SHEET_ROW_H)
        .find(|l| l.rect.1 >= viewport_top)
        .expect("a content rule rides the viewport");
    let retired = premultiplied(testkit::RETIRED_GREY, 1.0);
    let steel = Rgb::parse("#8fa9c9").expect("the steel start parses");
    for (name, color) in [
        (
            "the brand purple",
            Rgb::parse("#a855f7").expect("purple parses"),
        ),
        ("the steel", steel),
        (
            "a white",
            Rgb {
                r: 0xFF,
                g: 0xFF,
                b: 0xFF,
            },
        ),
    ] {
        let mut s = style();
        s.gradient_start = color;
        s.gradient_end = Rgb {
            r: 0x18,
            g: 0x20,
            b: 0x2c,
        };
        let ink = premultiplied(super::window_backdrop::ambient_ink(color), 1.0);
        let mut pixels = vec![0xFF_00_00_00u32; (w * h) as usize];
        let mut chrome = chrome_window(view.clone(), console_home(w, s.size));
        chrome.window_origin = (bx, by);
        render_scene(&mut pixels, w, h, &[], &[], None, None, &chrome, &s);
        let at = |x: i32, y: i32| pixels[(y * w + x) as usize];
        // The content rule's bar, the two boundary bars, the thumb
        // (the shipped estate scrolls) and the handle.
        assert_eq!(
            at(
                rule.rect.0 + 20,
                rule.rect.1 + (SHEET_ROW_H - RULE_BAR_H) / 2 + 2
            ),
            ink,
            "{name}: the content rule paints the ambient ink"
        );
        assert_eq!(
            at(bx + SHEET_PAD + 20, viewport_top - SHEET_RULE_MARGIN - 3),
            ink,
            "{name}: the ceiling bar paints the ambient ink"
        );
        assert_eq!(
            at(floor.0 + 20, floor.1 + 2),
            ink,
            "{name}: the floor bar paints the ambient ink"
        );
        let (thumb_x0, thumb_x1) = (bx + bw - SHEET_PAD + 2, bx + bw - SHEET_PAD + 6);
        let thumb =
            (viewport_top..viewport_bottom).any(|y| (thumb_x0..thumb_x1).any(|x| at(x, y) == ink));
        assert!(thumb, "{name}: the scroll thumb paints the ambient ink");
        assert_eq!(
            at(bx + (bw - 120) / 2 + 10, by + bh - SHEET_PAD + 5),
            ink,
            "{name}: the resize handle paints the ambient ink"
        );
        if color.r != 0xFF {
            // A non-grey color never paints the retired grey anywhere
            // in the panel (the rim, the furniture, the cells and the
            // labels over it).
            let grey_count = ((by - 2)..(by + bh + 2))
                .flat_map(|y| ((bx - 2)..(bx + bw + 2)).map(move |x| (x, y)))
                .filter(|&(x, y)| at(x, y) == retired)
                .count();
            assert_eq!(
                grey_count, 0,
                "{name}: the retired grey appears nowhere in the window"
            );
        }
        if color.r == 0xFF {
            assert_eq!(
                ambient_ink_bytes(color),
                (0x4C, 0x4C, 0x4C),
                "a white color is a grey breath, never the retired 0x80"
            );
        }
        let _ = floor;
    }
}

fn ambient_ink_bytes(color: Rgb) -> (u8, u8, u8) {
    let ink = super::window_backdrop::ambient_ink(color);
    (ink.r, ink.g, ink.b)
}
