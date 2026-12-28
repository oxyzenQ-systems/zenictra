// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The paint lane's pins, part five of five: the lanes and the brand estate - the close fade, the touch adoption, the cursor serial, the brand flash and word, the press motions' lanes, the lift landing home, the distinct cybergym canvases and the shimmer's rings and pool.

//! A pure move at the #[test] boundaries (night-cybercryo-9, the 600-LOC law): every test byte-identical, the wiring in scene.rs names the five parts, and the shared ink counter lives in the testkit.

use super::testkit::{bubble, canvas, chrome, chrome_window, style, window_view};
use super::*;
use crate::keys::Key;
#[test]
fn the_cursor_lane_records_the_serial_and_degrades_honestly() {
    // The owner's ask: a click on a zenictra bubble must wear the
    // FINGER cursor ("the cursor should change to the shape
    // of a finger clicking"), whatever the OS theme — Wayland only. The
    // law, pure: the enter's own serial is the set_shape argument
    // (a stale serial is silently ignored by the protocol, so the
    // book is written BEFORE the request rides), and the shape
    // request rides ONLY where the compositor bound the manager.
    // A non-holder compositor (no wp_cursor_shape_manager_v1
    // global) degrades to its own default cursor — never a failure.
    let (serial, finger) = cursor_shape_verdict(true, 7);
    assert_eq!(serial, 7, "the enter's own serial is the request's");
    assert!(finger, "a manager holder wears the finger shape");
    let (serial, finger) = cursor_shape_verdict(false, 42);
    assert_eq!(serial, 42, "the serial book stays honest without a device");
    assert!(!finger, "an honest non-holder keeps the default cursor");
    // A second enter re-records (the latest serial is the only legal
    // one — the protocol's own contract).
    let (serial, _) = cursor_shape_verdict(true, 0xFFFF_FFFF);
    assert_eq!(serial, 0xFFFF_FFFF, "the latest enter wins the book");
}

// ── night-cybergym-13: the brand flash and the press motion ──────────

#[test]
fn the_brand_flash_flashes_holds_and_fades_slow_to_nothing() {
    // The owner's words: "startnya fade flash lalu fade slow sampai
    // gone dan munculah bubbles". The alpha law: a fast ease-in
    // reaches full presence at BRAND_FLASH_MS, holds until
    // BRAND_HOLD_UNTIL_MS, then eases away slowly and lands exactly
    // zero at BRAND_TOTAL_MS.
    assert_eq!(brand_alpha(0), 0.0, "the flash starts from nothing");
    assert_eq!(
        brand_alpha(BRAND_FLASH_MS),
        1.0,
        "the flash lands full presence"
    );
    assert_eq!(
        brand_alpha(BRAND_HOLD_UNTIL_MS),
        1.0,
        "the hold keeps the word at full presence"
    );
    assert_eq!(
        brand_alpha(BRAND_TOTAL_MS),
        0.0,
        "the slow fade lands exactly nothing"
    );
    // The flash is front-loaded (ease-out) and the fade is the long
    // half: the word is still clearly visible one third into the fade.
    let mid = brand_alpha(BRAND_HOLD_UNTIL_MS + (BRAND_TOTAL_MS - BRAND_HOLD_UNTIL_MS) / 3);
    assert!(mid > 0.5, "the slow fade keeps the word visible: {mid}");
}

#[test]
fn the_brand_word_paints_the_lone_q_in_the_brand_purple_and_the_rest_white() {
    // The owner's masterclass: `oxyzenQ-systems` at the canvas's
    // center, ONLY the Q in #A855F7, every other glyph white. The
    // word owns the canvas alone — the corners stay transparent.
    let (mut pixels, w, h) = canvas();
    let s = style();
    paint_brand(&mut pixels, w, h, BRAND_HOLD_UNTIL_MS, &s);
    let mut purple = 0;
    let mut white = 0;
    for &p in &pixels {
        if p == 0xFF_00_00_00 {
            continue;
        }
        let a = (p >> 24) & 0xFF;
        let r = (p >> 16) & 0xFF;
        let g = (p >> 8) & 0xFF;
        let b = p & 0xFF;
        assert!(a > 0, "every painted pixel carries alpha");
        // The word's softest rim (night-caffeine-2's field pays
        // fractions down to a single alpha step): too faint to
        // classify, too faint for the eye — skip.
        if (p & 0xFF_FF_FF) <= 0x02_02_02 {
            continue;
        }
        // Premultiplied channels: white reads r == g == b; the purple
        // reads b > r > g.
        if r == g && g == b {
            white += 1;
        } else {
            assert!(
                b > r && r > g,
                "the only non-grey ink is the brand purple: {p:#x}"
            );
            purple += 1;
        }
    }
    assert!(purple > 0, "the Q paints in the brand purple");
    assert!(white > purple * 3, "the other fourteen glyphs paint white");
    // The canvas's corners stay the brand's alone (the word is
    // centered, never edge to edge).
    assert_eq!(pixels[0], 0xFF_00_00_00, "the top-left corner stays clear");
    let last = ((h - 1) * w + (w - 1)) as usize;
    assert_eq!(pixels[last], 0xFF_00_00_00, "the bottom-right stays clear");
    // The word paints only while the clock lives: past the fade the
    // canvas is the world's, not the brand's.
    let (mut gone, w, h) = canvas();
    paint_brand(&mut gone, w, h, BRAND_TOTAL_MS, &s);
    assert!(gone.iter().all(|&p| p == 0xFF_00_00_00));
}

#[test]
fn the_brand_word_caps_at_112_px_and_fits_a_narrow_output() {
    // The owner's figure: "the font size is large, up to 112 px".
    // A wide canvas rides the cap (a 7-row glyph at scale 16); a
    // narrow output scales down so the whole word always fits.
    let cells = (BRAND_WORD.chars().count() as i32 * 6 - 1).max(1);
    let wide = 1920;
    let fit = (wide * 9 / 10).max(1) / cells;
    let scale = fit.min(BRAND_CAP_PX / font::GLYPH_H as i32).max(1);
    assert_eq!(scale, 16, "the wide output rides the 112 px cap");
    let narrow = 320;
    let fit = (narrow * 9 / 10).max(1) / cells;
    let scale = fit.min(BRAND_CAP_PX / font::GLYPH_H as i32).max(1);
    assert!(scale >= 1, "a narrow output still paints the whole word");
    assert!(scale * cells <= narrow, "the fitted word never overflows");
}

#[test]
fn the_press_motions_stay_in_their_lanes() {
    // The six doors resolve on one clock, each inside its own lane:
    // the aurora lifts (never sinks), the ripple's ring expands and
    // fades, the pulse stays inside one pixel, the comet orbits, the
    // halo shimmers in counter-breath, the liquid sinks and rises.
    use crate::settings::AdcMotion;
    for ms in [0u64, 1, 225, 450, 675, 899] {
        let aurora = MotionPaint::resolve(AdcMotion::AuroraLift, ms);
        assert!(
            (-5..=0).contains(&aurora.lift),
            "the aurora only lifts: {}",
            aurora.lift
        );
        assert!(aurora.halo.is_some(), "the aurora wears its aura");
        let ripple = MotionPaint::resolve(AdcMotion::Ripple, ms);
        assert_eq!(ripple.lift, 0, "the ripple never lifts");
        let (_, alpha) = ripple.halo.expect("the ripple carries a ring");
        assert!((0.0..=0.55).contains(&alpha), "the ring fades: {alpha}");
        let pulse = MotionPaint::resolve(AdcMotion::Pulse, ms);
        assert!(
            (0.0..=1.0).contains(&pulse.radius_delta),
            "the pulse stays inside a pixel: {}",
            pulse.radius_delta
        );
        assert!(pulse.halo.is_none(), "the pulse has no ring");
        let comet = MotionPaint::resolve(AdcMotion::Comet, ms);
        let angle = comet.orbit.expect("the comet carries its angle");
        assert!((0.0..std::f64::consts::TAU).contains(&angle));
        // The halo shimmer (night-cybergym-14, made true at
        // night-cybergym-16): the ink stays put and BOTH rings ride
        // their visible band — the counter-phase law holds (the two
        // radii sum to one constant: one swells exactly as the other
        // retracts).
        let shimmer = MotionPaint::resolve(AdcMotion::OQs, ms);
        assert_eq!(shimmer.lift, 0, "the shimmer never moves the ink");
        let (r1, a1) = shimmer.halo.expect("the shimmer carries its outer ring");
        let (r2, a2) = shimmer.halo2.expect("the shimmer carries its inner ring");
        assert!((1.5..=12.0).contains(&r1), "the outer band: {r1}");
        assert!((1.5..=12.0).contains(&r2), "the inner band: {r2}");
        assert!(
            (0.25..=0.59).contains(&a1) && (0.25..=0.59).contains(&a2),
            "the visible alpha band: {a1} {a2}"
        );
        assert!(
            ((r1 + r2) - 13.5).abs() < 0.01,
            "counter-phase: the radii trade one constant: {r1} + {r2}"
        );
        // The liquid sink (night-cybergym-14, made true at
        // night-cybergym-16): the mirror of the aurora runs DEEPER
        // (7 against the lift's 5 — a mirror that reads as one),
        // and the pool rides beneath with its own alpha band.
        let liquid = MotionPaint::resolve(AdcMotion::LiquidSink, ms);
        assert!(
            (0..=7).contains(&liquid.lift),
            "the liquid only sinks: {}",
            liquid.lift
        );
        let (depth, pool_alpha) = liquid.pool.expect("the liquid pools beneath");
        assert!((2.0..=6.0).contains(&depth), "the pool depth band: {depth}");
        assert!(
            (0.18..=0.48).contains(&pool_alpha),
            "the pool alpha band: {pool_alpha}"
        );
        assert!(liquid.halo2.is_none(), "the liquid carries one ring");
        assert!(shimmer.pool.is_none(), "the shimmer pools nothing");
    }
    // The still frame carries no motion at all.
    assert_eq!(MotionPaint::STILL, {
        MotionPaint {
            lift: 0,
            radius_delta: 0.0,
            brighten: 0.0,
            orbit: None,
            halo: None,
            halo2: None,
            pool: None,
        }
    });
    // The ripple's ring widens with the clock (the owner's expanding
    // ring, over and over while the key holds).
    let (_, early) = MotionPaint::resolve(AdcMotion::Ripple, 0).halo.unwrap();
    let (late_r, _) = MotionPaint::resolve(AdcMotion::Ripple, 350).halo.unwrap();
    let (early_r, _) = MotionPaint::resolve(AdcMotion::Ripple, 0).halo.unwrap();
    assert!(late_r > early_r, "the ring expands: {early_r} -> {late_r}");
    assert!(early > 0.0, "the fresh ring is visible");
}

#[test]
fn a_pressed_bubble_lifts_its_ink_and_the_release_lands_home() {
    // The owner's ask: "rise and fall when pressed" — the pressed
    // bubble's ink rides UP on the motion while the home box and
    // every other bubble stay put; the release lands home on the
    // next frame.
    //
    // The geometry must ride BOTH canvas lanes (the Miri round's
    // lesson): the native 1280x720 and the interpreter's 160x90
    // twin — the bubble plants at (20, 24), so the box (rows 24..72,
    // columns 20..68), the scan window (rows 20..76, columns 20..68),
    // and the crest ring's whole reach (rows 14..82, columns 10..78)
    // all sit inside the 90-row canvas and clear of the console's
    // reserved corner (columns 100..148 under Miri). The old (100,
    // 100) placement was native-only and went out of bounds under
    // the interpreter.
    let (mut pixels, w, h) = canvas();
    let bubbles = [bubble(Key::Char('a'), 20, 24)];
    let s = style();
    let world = chrome(console_home(w, s.size));
    render_scene(&mut pixels, w, h, &bubbles, &[], None, None, &world, &s);
    // The scan reads the bubble's own box alone (the console sits in
    // its reserved corner, the halo rides outside the box — neither
    // may answer the ink's own row).
    let mut top_unpressed = h;
    for py in 20..76 {
        for px in 20..68 {
            if pixels[(py * w + px) as usize] != 0xFF_00_00_00 {
                top_unpressed = top_unpressed.min(py);
            }
        }
    }
    // The pressed frame at the aurora's crest (wave = 1 at 450 ms):
    // the ink rides up, the paint box with it.
    let (mut pressed_pixels, w, h) = canvas();
    let mut pressed_chrome = chrome(console_home(w, s.size));
    pressed_chrome.motion = crate::settings::AdcMotion::AuroraLift;
    pressed_chrome.motion_ms = 450;
    render_scene(
        &mut pressed_pixels,
        w,
        h,
        &bubbles,
        &[Key::Char('a')],
        None,
        None,
        &pressed_chrome,
        &s,
    );
    let mut top_pressed = h;
    for py in 20..76 {
        for px in 20..68 {
            if pressed_pixels[(py * w + px) as usize] != 0xFF_00_00_00 {
                top_pressed = top_pressed.min(py);
            }
        }
    }
    assert!(
        top_pressed < top_unpressed,
        "the pressed ink rides UP: {top_unpressed} -> {top_pressed}"
    );
    assert_eq!(
        top_unpressed - top_pressed,
        3,
        "the crest carries the ink three rows above the home box"
    );
}

#[test]
fn the_two_cybergym_14_motions_paint_genuinely_distinct_canvases() {
    // night-cybergym-16, the anti-gimmick proof the owner asked for
    // ("verify complete ... prove 100% it works for real, so it is
    // not a gimmick"): the night-cybergym-14 variants shipped as LEDGER
    // truths with invisible pixels — the shimmer promised TWO rings
    // but the struct carried one slot, the liquid promised a pool
    // that never painted. The pin renders the SAME pressed bubble at
    // the SAME clock under every motion and demands the canvases
    // differ PAIRWISE — no variant may ship another variant's frame.
    use crate::settings::AdcMotion;
    let s = style();
    let bubbles = [bubble(Key::Char('a'), 20, 24)];
    let mut frames: Vec<(AdcMotion, Vec<u32>)> = Vec::new();
    for motion in AdcMotion::ALL {
        let (mut pixels, w, h) = canvas();
        // The PRODUCTION canvas truth: the renderer fills transparent
        // before every frame, and the rings' never-overwrite law
        // reads 0 as empty — the frames here render on that same
        // truth, not the test harness's opaque marker.
        for px in pixels.iter_mut() {
            *px = 0;
        }
        let mut pressed_chrome = chrome(console_home(w, s.size));
        pressed_chrome.motion = motion;
        pressed_chrome.motion_ms = 450;
        render_scene(
            &mut pixels,
            w,
            h,
            &bubbles,
            &[Key::Char('a')],
            None,
            None,
            &pressed_chrome,
            &s,
        );
        frames.push((motion, pixels));
    }
    // PAIRWISE distinct over the WHOLE canvas: no variant may ship
    // another variant's frame. The box ink itself carries motion for
    // the pulse (the radius walk) and the comet (the orbiting rim
    // highlight); the rings and the pool live outside it — every
    // lane paints somewhere, so every pair must differ somewhere.
    for i in 0..frames.len() {
        for j in (i + 1)..frames.len() {
            let (a, pa) = &frames[i];
            let (b, pb) = &frames[j];
            let diff = pa.iter().zip(pb.iter()).filter(|(x, y)| x != y).count();
            assert!(
                diff > 0,
                "{:?} and {:?} paint the same canvas — a ledger-only motion",
                a,
                b
            );
        }
    }
}

#[test]
fn the_shimmer_paints_two_rings_and_the_liquid_paints_a_real_pool() {
    // The promise-made-true pins, at the PIXEL plane: the shimmer's
    // rings answer outside the box while NOTHING pools below it, and
    // the liquid's pool paints BELOW the box — rows the box never
    // owns — where the shimmer's frame stayed zero.
    use crate::settings::AdcMotion;
    let s = style();
    let bubbles = [bubble(Key::Char('a'), 20, 24)];
    let count_band = |px: &[u32], w: i32, y0: i32, y1: i32, x0: i32, x1: i32| -> u32 {
        let mut n = 0;
        for py in y0..y1 {
            for px_i in x0..x1 {
                if px[(py * w + px_i) as usize] != 0 {
                    n += 1;
                }
            }
        }
        n
    };
    let (mut shimmer_px, w, _h) = canvas();
    for px in shimmer_px.iter_mut() {
        *px = 0;
    }
    let mut shimmer_chrome = chrome(console_home(w, s.size));
    shimmer_chrome.motion = AdcMotion::OQs;
    shimmer_chrome.motion_ms = 550; // the mid-breath: both rings stand
    render_scene(
        &mut shimmer_px,
        w,
        _h,
        &bubbles,
        &[Key::Char('a')],
        None,
        None,
        &shimmer_chrome,
        &s,
    );
    // The rings' band: the rows ABOVE the box (16..24) — the outer
    // ring at its widest reaches radius ~12 from a 24 px center.
    let rings_band = count_band(&shimmer_px, w, 16, 24, 10, 78);
    assert!(
        rings_band > 0,
        "the shimmer paints above the box: {rings_band}"
    );
    // The liquid's pool: BELOW the box — a FILLED band the ring arcs
    // can never match, so the liquid's below-box census beats the
    // shimmer's own (the pool is the liquid's signature, not a ring
    // that happens to pass beneath).
    let (mut liquid_px, w2, h2) = canvas();
    for px in liquid_px.iter_mut() {
        *px = 0;
    }
    let mut liquid_chrome = chrome(console_home(w2, s.size));
    liquid_chrome.motion = AdcMotion::LiquidSink;
    liquid_chrome.motion_ms = 0; // the ink is home, the pool at its thickest
    render_scene(
        &mut liquid_px,
        w2,
        h2,
        &bubbles,
        &[Key::Char('a')],
        None,
        None,
        &liquid_chrome,
        &s,
    );
    let liquid_pool = count_band(&liquid_px, w2, 74, 80, 10, 78);
    let shimmer_below = count_band(&shimmer_px, w, 74, 80, 10, 78);
    assert!(
        liquid_pool > shimmer_below,
        "the liquid's pool out-paints the ring arcs beneath: {liquid_pool} vs {shimmer_below}"
    );
}

#[test]
#[cfg_attr(
    miri,
    ignore = "the crystal-cut close row's SDF walk over the full set-master estate: the sampled footer rows have no honest small-canvas twin, and the interpreted cost priced the deep leg past its whole budget - the native lanes own the byte-exact pin (the admission law's named-ignore shape)"
)]
fn the_cells_wear_the_crystal_cut() {
    // night-caffeine-2, the owner's retirement of the rounded pill;
    // night-cafe-3, the silhouette the style's own: every set-master
    // cell wears the LIVE STYLE's cut — the oQs pair by default (the
    // DEEP top-left plane, the SHALLOW bottom-right one, the
    // estate's own signature) — the theme gradient for the plate,
    // and the one-pixel machined bevel: the top edge catches the
    // light (a white lift), the bottom edge sits in shadow (a black
    // seat). Pinned on the close cell, byte-exact through the same
    // arithmetic the paint rides. The owner's own canvas.
    let (w, h) = (1920, 1200);
    let s = style();
    let view = window_view();
    let (panel, _, cells, _) = window_surface_centered(&view, w, h);
    let mut pixels = vec![0xFF_00_00_00u32; (w * h) as usize];
    let mut chrome = chrome_window(view, console_home(w, s.size));
    chrome.window_origin = (panel.0, panel.1);
    render_scene(&mut pixels, w, h, &[], &[], None, None, &chrome, &s);
    let close = cells
        .iter()
        .find(|c| c.word == "close")
        .expect("the close row");
    let (cx, cy, cw, _ch) = close.rect;
    let (top, bottom) = (s.gradient_start, s.gradient_end);
    let scrim = premultiplied(BLACK, 1.0);
    // night-cafe-2: the plate's fill walks oklab (the owner's one
    // pipeline), so the expectation reads the same ramp the painter does.
    let ramp = super::oklab::Ramp::new(top, bottom);
    let plate = |row: i32| premultiplied(ramp.at((f64::from(row) + 0.5) / 26.0), 1.0);
    // The plate's middle: the plain gradient, unbeveled (the cell's
    // center sits deep inside every edge's band).
    let mid_x = cx + cw / 2;
    assert_eq!(
        pixels[((cy + 13) * w + mid_x) as usize],
        plate(13),
        "the plate's middle wears the plain theme gradient"
    );
    // The machined bevel: the top row lifts toward white, the bottom
    // row seats toward black — one pixel each, the same arithmetic.
    assert_eq!(
        pixels[(cy * w + mid_x) as usize],
        premultiplied(super::oklab::mix(ramp.at(0.5 / 26.0), WHITE, 0.58), 1.0),
        "the top edge catches the light"
    );
    assert_eq!(
        pixels[((cy + 25) * w + mid_x) as usize],
        premultiplied(super::oklab::mix(ramp.at(25.5 / 26.0), BLACK, 0.45), 1.0),
        "the bottom edge sits in shadow"
    );
    // The left edge's lower half seats too (the straight side keeps
    // the bevel, not just the corners).
    assert_eq!(
        pixels[((cy + 13) * w + cx) as usize],
        premultiplied(super::oklab::mix(ramp.at(13.5 / 26.0), BLACK, 0.45), 1.0),
        "the left edge's lower half seats"
    );
    // The DEEP top-left cut (7 px legs): the pixel deep inside the
    // cut's triangle (local (1.5, 1.5), past the plane) paints
    // NOTHING, and the pixel exactly ON the plane (local (2.5, 4.5):
    // 2.5 + 4.5 = 7) pays the plate at half over the scrim — the
    // integer legs are why the half-plane pixel exists at all.
    assert_eq!(
        pixels[((cy + 1) * w + cx + 1) as usize],
        scrim,
        "the deep cut's triangle is bare (the pill once filled it)"
    );
    let cut_color = ramp.at(4.5 / 26.0);
    assert_eq!(
        pixels[((cy + 4) * w + cx + 2) as usize],
        blend_over(scrim, premultiplied(cut_color, 0.5)),
        "the deep plane's own pixel pays the plate at half"
    );
    // The SHALLOW bottom-right cut (4 px legs): the corner pixel
    // (local (cw-1.5, 24.5): 1.5 + 1.5 = 3 < 4) is bare, the cut's
    // own signature on the diagonal's far corner.
    assert_eq!(
        pixels[((cy + 24) * w + cx + cw - 1) as usize],
        scrim,
        "the shallow bottom-right cut keeps its corner bare"
    );
    // And the cut is a cut, not a hole: one pixel inside the plane
    // still reads the plate full.
    assert_eq!(
        pixels[((cy + 8) * w + cx + 8) as usize],
        plate(8),
        "the plate's body rides whole beside the cut"
    );
}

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
