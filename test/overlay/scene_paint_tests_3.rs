// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The paint lane's pins, part three of five: the miri-heavy boxes - the dim law's dead button, the swatch row's leaks, the scrolled viewport's nowhere-else, the banner's krypton title face, the scroll indicator and the refused field's blink.

//! A pure move at the #[test] boundaries (night-cybercryo-9, the 600-LOC law): every test byte-identical, the wiring in scene.rs names the five parts, and the shared ink counter lives in the testkit.

use super::testkit::{canvas, chrome_window, style, window_view};
// The ink counter's readers ride the native-only boxes (the dim
// law, the swatch row, the scrolled viewport): the mirrored build
// reads no counter here.
#[cfg(not(miri))]
use super::testkit::count_non_transparent;
use super::*;
#[cfg(not(miri))]
#[test]
fn the_dim_law_paints_a_dead_button_as_solid_black() {
    // night-cybergym-3, the owner's law: "a button with no data
    // that cannot be clicked ... its style must be dimmed black,
    // not transparent — the background is hard to see". A cell that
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
    // night-cybercryo-2: the LIT control rides the same scrolled
    // band as the dead verb — the session pill "zenictra [active]"
    // (a load row, never dimmed, riding the rows above the verbs).
    // The dimmed cell's fill: BLACK at FULL alpha — the solid law
    // (night-cybergym-4: the box is never translucent; the dim
    // rides the INK, walked halfway to black), not the theme's
    // gradient, not a transparent hole.
    let (dx, dy, _dw, dh) = dimmed.rect;
    let fill = pixels[((dy + dh / 2) * w + dx + 4) as usize];
    assert_eq!(
        fill,
        premultiplied(BLACK, 1.0),
        "the dead button paints a solid black box"
    );
    // The dim law's INK: the dead button's word rides the
    // half-light ink (night-cybergym-4 — the letters dim, the box
    // stays solid).
    let (dx2, dy2, dw2, dh2) = dimmed.rect;
    let dim_word = premultiplied(dim_ink(), 1.0);
    let ink_px = (dy2..dy2 + dh2)
        .flat_map(|yy| (dx2..dx2 + dw2).map(move |xx| (yy, xx)))
        .filter(|&(yy, xx)| pixels[(yy * w + xx) as usize] == dim_word)
        .count();
    assert!(
        ink_px > 10,
        "the dead button's word paints at the dim ink (found {ink_px} px, wanted >10)"
    );
    // The lit-vs-dim contrast rides the row the scroll lands on:
    // the DEAD verb (del-session) paints solid black, the LIT grid
    // cell beside the estate paints the scene's gradient — the
    // same paint law the rim and press tests pin, kept out of this
    // test's scope (the session pill row scrolls above the
    // viewport at this del-session scroll, a negative-rect read).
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
    let ink = premultiplied(LETTER_INK, 1.0);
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
        premultiplied(passive_fill, 1.0),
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
    // The gap band: the fourteen pixels under the viewport's floor,
    // across the floor bar's own span (night-engrave-1 made it real:
    // its first cut bounded an empty range — footer_top above IS the
    // viewport's formula — so the assertion had been vacuous).
    let band_x1 = px + panel.2 - SHEET_PAD;
    let interior = (px + SHEET_PAD, viewport_bottom, band_x1, viewport_bottom + SHEET_FOOTER_GAP);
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
    // for ("and below it, above the close button, because the last
    // gap boundary is there") — and pure SCRIM everywhere else, at
    // either scroll (the line is frame chrome, it never moves with
    // the content; the retired law called the whole band empty).
    let scrim = premultiplied(BLACK, 1.0);
    // night-cafe-7: the floor bar paints the furniture's ambient ink
    // (the live color's dark twin), never the retired grey.
    let grey = premultiplied(super::window_backdrop::ambient_ink(s.gradient_start), 1.0);
    let bar_x0 = px + SHEET_PAD;
    let bar_x1 = px + panel.2 - SHEET_PAD;
    let band_is_floor_plus_scrim = |pixels: &[u32]| {
        (interior.1..interior.3)
            .flat_map(|py| (interior.0..interior.2).map(move |px| (py, px)))
            .all(|(py, px)| {
                let pixel = pixels[(py * w + px) as usize];
                let in_bar = (viewport_bottom + SHEET_RULE_MARGIN
                    ..viewport_bottom + SHEET_RULE_MARGIN + 4)
                    .contains(&py)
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
    // night-caffeine-2: the bar rides SHEET_RULE_MARGIN into the
    // band — a scrolled row is cut 3 px above it, never touching.
    assert_eq!(
        pixels0[((viewport_bottom + SHEET_RULE_MARGIN + 2) * w + (bar_x0 + 8)) as usize],
        grey,
        "the floor line's bar inks at the band's center"
    );
    assert_eq!(
        pixels0[((viewport_bottom + SHEET_RULE_MARGIN + 2) * w + (px + SHEET_PAD - 3)) as usize],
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
    // ceiling (the version rows never move; the verbs left at engrave-1).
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
    // The deep engine row (the last CELL row of the estate since
    // night-cybermaster-5 — the canvas preset pill it once was is
    // retired): at the ceiling it stands INSIDE the band and paints;
    // at scroll zero its place is clipped empty (the region it would
    // occupy below the viewport stays the panel's own scrim —
    // asserted by the gap band above).
    let (_, _, cells_max, _) = window_surface(&view, w, h, (px, py), max);
    let deep = cells_max
        .iter()
        .find(|c| c.action == SheetAction::SetEngine(crate::settings::AdcEngine::Balance))
        .expect("the engine tune row rides the estate");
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
#[cfg_attr(
    miri,
    ignore = "the banner's own krypton field at scale 3 walks the whole brand word's glyph masks under the interpreter: measured 1422 s on the 240x160-class twin's own machine (night-caffeine-4's priced wall - the mid-estate leg's one miri seat, alone past the ten-minute law; every earlier run of the leg was cancelled by the next push and never exposed it) - while its native lane runs the same assertions in under a second. The press-sink pin's own precedent: the named-ignore carries its measured price, the native lanes own the pin"
)]
fn the_banner_brand_line_wears_the_krypton_title_face() {
    // night-cybergym-4, the oxyzenQ-systems brand face: the
    // banner's FIRST line — "zenictra oQs-control"
    // (night-cafe-3's rename) — paints
    // in the oQs glyphs (the crystal cut), one scale above the
    // body text. The pin: the brand word's first glyph 'z' wears
    // the oQs top bar (chamfered at both ends — the first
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
    // The classic z's row 2 is 0b11111; the oQs cut chamfers
    // both ends (0b01110) — the first column is the proof.
    // The label's ink composes src-over the panel's black scrim
    // (night-caffeine-2): the alpha walks to full, the channels keep
    // the ink's own shade — the same arithmetic the blit paints.
    let ink = blend_over(premultiplied(BLACK, 1.0), premultiplied(LETTER_INK, 0.85));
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
    // — its glyph rows span 21 px, the body's 14.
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
    // The owner's ask, verbatim: "put a line at the right border
    // for the indicator so this can be scrolled, shaped like the
    // line at the bottom center that can be scrolled down" — the
    // thumb at the right border, and since night-cybergym-9 SMOOTH:
    // "no dots for the scroll dots indicator on the right border —
    // use the same style as the bottom border's height-resize line"
    // — the height-resize handle's own rounded craft stood upright,
    // one continuous bar, never the dotted segments the eye misread.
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
    // night-cafe-7: the thumb paints the furniture's ambient ink.
    let grey = premultiplied(super::window_backdrop::ambient_ink(s.gradient_start), 1.0);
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
    // The owner's one-color law (night-cybercryo-21: "indicator
    // kalo salah input itu blink yellow"): a wrong input blinks the
    // field YELLOW — a solid box, dark ink (a field's verdict
    // color, never a button style) — and the debug row wears the
    // same yellow while the blip stands. The form rides DEEP in the
    // redesigned estate, so the pin scrolls it into the viewport
    // (the swatch test's own precedent) and reads the box's solid
    // color there.
    let (w, h) = (1920, 1200);
    let s = style();
    let word = "your input: v";
    let mut view = window_view();
    view.kbd_form = Some(KbdFormView {
        lane: KbdLane::Keys,
        buffer: "v".to_string(),
        refusal: Some((KbdField::Input, EditBlink::Yellow)),
        refusal_word: Some("b is already use for key-2".to_string()),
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
    let (_, _, cells, labels) = window_surface_centered_at(&view, w, h, scroll);
    let cell = cells
        .iter()
        .find(|c| c.word == word)
        .expect("the refused field rides the scrolled rows");
    assert_eq!(
        cell.blink,
        Some(EditBlink::Yellow),
        "the view carries the blip"
    );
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
        premultiplied(super::BLINK_YELLOW, 1.0),
        "the refused field blinks its own solid yellow"
    );
    // The debug row (night-cybercryo-21): its word wears the same
    // yellow on the lit half of the blip — the indicator answers a
    // wrong input beside the field.
    let debug = labels
        .iter()
        .find(|l| l.word == "debug: b is already use for key-2")
        .expect("the debug row carries the refusal's word");
    // night-caffeine-4, the labels-ride-the-light law: the debug
    // row is a LABEL — the backdrop's light flows under its glyphs,
    // so the ink composes over the nebula, never over the retired
    // black stage box. The two inks stay told apart by their OWN
    // channels whatever the light beneath them: the yellow's lead
    // (r far above g, g far above b, the verdict color's identity)
    // against the letter ink's neutral-bright read.
    let yellow_lead = |pixel: u32| {
        let (r, g, b) = ((pixel >> 16) & 0xFF, (pixel >> 8) & 0xFF, pixel & 0xFF);
        r > g + 15 && r > b + 60 && r > 140
    };
    let letter_lead = |pixel: u32| {
        let (r, g, b) = ((pixel >> 16) & 0xFF, (pixel >> 8) & 0xFF, pixel & 0xFF);
        r > 180 && g > 180 && b > 170 && (r.max(g).max(b) - r.min(g).min(b)) < 40
    };
    let mut ink = 0;
    for py in debug.rect.1..debug.rect.1 + debug.rect.3 {
        for px in debug.rect.0..debug.rect.0 + debug.rect.2 {
            if yellow_lead(pixels[(py * w + px) as usize]) {
                ink += 1;
            }
        }
    }
    assert!(
        ink > 20,
        "the debug row blinks yellow on the lit half ({ink} px)"
    );
    // The dark half of the blip: the field paints its plain box, the
    // debug row the letter ink.
    view.kbd_form.as_mut().expect("form").blink_on = false;
    let (_, _, cells, labels) = window_surface_centered_at(&view, w, h, scroll);
    let cell = cells
        .iter()
        .find(|c| c.word == word)
        .expect("the refused field rides the scrolled rows");
    let debug = labels
        .iter()
        .find(|l| l.word == "debug: b is already use for key-2")
        .expect("the debug row");
    let mut pixels = vec![0xFF_00_00_00u32; (w * h) as usize];
    let mut chrome = chrome_window(view.clone(), console_home(w, s.size));
    chrome.window_origin = (panel.0, panel.1);
    chrome.window_scroll = scroll;
    render_scene(&mut pixels, w, h, &[], &[], None, None, &chrome, &s);
    assert_ne!(
        pixels[((cell.rect.1 + cell.rect.3 / 2) * w + cell.rect.0 + 4) as usize],
        premultiplied(super::BLINK_YELLOW, 1.0),
        "the dark half paints the plain box"
    );
    let mut yellow = 0;
    let mut letters = 0;
    for py in debug.rect.1..debug.rect.1 + debug.rect.3 {
        for px in debug.rect.0..debug.rect.0 + debug.rect.2 {
            let pixel = pixels[(py * w + px) as usize];
            if yellow_lead(pixel) {
                yellow += 1;
            }
            if letter_lead(pixel) {
                letters += 1;
            }
        }
    }
    assert_eq!(yellow, 0, "the dark half paints the letter ink");
    assert!(
        letters > 20,
        "the dark half's debug row wears the letter ink over the light ({letters} px)"
    );
}
