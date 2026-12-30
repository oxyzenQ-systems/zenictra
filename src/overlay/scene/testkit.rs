// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The scene lane's shared fixtures (cfg(test) only) — split from
//! scene.rs at the 600-line cap's own seam (night-cafe-3's pure
//! move): the default look, the one-bubble factory, the canvas, the
//! chrome builders and the window's default view, ONE place so the
//! scene lane's law tests and the paint lane's pins fixture the
//! same world. Every test byte-identical; the wiring in scene.rs
//! names the module.

use super::*;
use crate::config::{Bubble, Rgb};

/// The RETIRED permanent grey (night-cybergym-3's border law, the
/// #808080 the rim retired at night-cafe-1 and the frame's furniture
/// at night-cafe-7): a negative control for the pins that prove the
/// old grey is gone from a pixel — never a color the product paints.
pub(crate) const RETIRED_GREY: Rgb = Rgb {
    r: 0x80,
    g: 0x80,
    b: 0x80,
};

/// The default look: the brand purple fading into the oQs
/// DEEP slate (night-cybergym-6, the owner's dark-end pick —
/// the default theme's own pair), 80% opacity, 48 px bubbles.
pub(crate) fn style() -> SceneStyle {
    SceneStyle {
        shape: crate::settings::AdcStyle::Circle,
        gradient_start: Rgb {
            r: 0xa8,
            g: 0x55,
            b: 0xf7,
        },
        gradient_end: Rgb {
            r: 0x28,
            g: 0x18,
            b: 0x38,
        },
        opacity: 0.8,
        size: 48,
        edit_mode: false,
    }
}

pub(crate) fn bubble(key: crate::keys::Key, x: i32, y: i32) -> Bubble {
    Bubble {
        key,
        x,
        y,
        inject: crate::config::default_inject_for(key),
    }
}

/// A chrome view at a console place: no strip, no window (the
/// tests that need the window build their own).
pub(crate) fn chrome(console: (i32, i32)) -> Chrome {
    Chrome {
        console,
        window: None,
        window_origin: (0, 0),
        window_scroll: 0,
        window_press: None,
        window_hover: None,
        birth: None,
        window_closing_ms: None,
        farewell: None,
        brand: None,
        brand_laser: false,
        motion: crate::settings::AdcMotion::AuroraLift,
        motion_ms: 0,
        rim_ms: 0,
        horizon: HorizonRoll::FLAT,
        window_blank: false,
    }
}

/// The window's default view (night-masterzen-3): the shipped
/// settings — oQs (the default since night-cybercryo-1; the
/// fixture's stale hexagon retired at night-cafe-3, the shapes
/// following the style now), 48 px, full fade, adaptive — with
/// two saved color slots, one named session (the active one),
/// four live bubbles, the default canvas preset, and a
/// 1920x1200 live output (the estate's own machine).
pub(crate) fn window_view() -> WindowView {
    WindowView {
        style: crate::settings::AdcStyle::OQs,
        size_px: 48,
        opacity: 1.0,
        engine: crate::settings::AdcEngine::Adaptive,
        theme: crate::settings::AdcTheme::OQs,
        opening: crate::settings::AdcOpening::OQs,
        motion: crate::settings::AdcMotion::AuroraLift,
        color: Rgb {
            r: 0xa8,
            g: 0x55,
            b: 0xf7,
        },
        colors: vec![
            Rgb {
                r: 0xa8,
                g: 0x55,
                b: 0xf7,
            },
            Rgb {
                r: 0x00,
                g: 0xff,
                b: 0x00,
            },
        ],
        sessions: vec!["zenictra".to_string()],
        active_session: Some("zenictra".to_string()),
        // The edit-key rows' estate: four live bubbles — a, b, c, d
        // — no row armed (the tests that need an arm build their
        // own view).
        bubble_keys: vec![
            crate::keys::Key::Char('a'),
            crate::keys::Key::Char('b'),
            crate::keys::Key::Char('c'),
            crate::keys::Key::Char('d'),
        ],
        selected_key: 1,
        kbd_form: None,
        canvases: vec![crate::settings::DEFAULT_CANVAS],
        canvas: crate::settings::DEFAULT_CANVAS,
        live: (1920, 1200),
        panel_height: None,
    }
}

/// A chrome view carrying the oQs-ZADC window
/// (night-masterzen-3): the window's live view at a console
/// place.
pub(crate) fn chrome_window(view: WindowView, console: (i32, i32)) -> Chrome {
    Chrome {
        console,
        window: Some(view),
        window_origin: (0, 0),
        window_scroll: 0,
        window_press: None,
        window_hover: None,
        birth: None,
        window_closing_ms: None,
        farewell: None,
        brand: None,
        brand_laser: false,
        motion: crate::settings::AdcMotion::AuroraLift,
        motion_ms: 0,
        rim_ms: 0,
        horizon: HorizonRoll::FLAT,
        window_blank: false,
    }
}

/// A black, empty canvas, the proof output's own size — wide
/// enough that the console bubble's reserved corner
/// (night-masterzen-2) paints far from every assertion (the
/// 100x50 canvas of the early days put it right on the clip
/// test's "stays empty" pixel). Under miri: the compactness
/// law's 160x90 twin — the console's reserved corner still
/// starts at column 100, one pixel past the clip test's deepest
/// sample (column 99).
pub(crate) fn canvas() -> (Vec<u32>, i32, i32) {
    #[cfg(miri)]
    let (w, h) = (160, 90);
    #[cfg(not(miri))]
    let (w, h) = (1280, 720);
    (vec![0xFF_00_00_00; (w * h) as usize], w, h)
}

/// The field face's FULL-ink prediction for one glyph at one
/// (shape, size) — night-caffeine-2's whole-letter law: a device
/// pixel is FULL exactly when the field's alpha saturates at 1.0
/// (its center sits a half-pixel or deeper inside the ink), and
/// the pins compute the same arithmetic the blit paints.
pub(crate) fn krypton_full_ink(c: char, shape: crate::settings::AdcStyle, size: i32) -> i64 {
    let glyph = crate::overlay::font::oqs_glyph(c).expect("the glyph");
    // night-cafe-2: the seat decides the scale (a descender
    // letter may ride one step smaller so its tail stays whole).
    let (scale, _) = bubble_paint::seat_glyph(shape, size, Some(glyph), c.is_ascii_lowercase());
    let (gw, gh) = (5 * scale, crate::overlay::font::GLYPH_ROWS as i32 * scale);
    // The rendered-byte criterion — the same rounding the blit's
    // premultiplied byte rides (the blurred field's float tail
    // saturates the byte a hair below 1.0).
    let full = |a: f64| (a * 255.0).round() >= 255.0;
    let mut interior = 0i64;
    for py in 0..gh {
        for px in 0..gw {
            let x = (f64::from(px) + 0.5) / f64::from(scale);
            let y = (f64::from(py) + 0.5) / f64::from(scale);
            if full(crate::overlay::font::krypton_pixel_alpha(
                &glyph, x, y, scale,
            )) {
                interior += 1;
            }
        }
    }
    interior
}

/// The field face's top-ink-row prediction: the glyph box's seat
/// (the caller's gy0, the half-row lift already applied) and the
/// source table's first inked row at the full scale — the field
/// never shrinks a glyph, so the first inked device row lands
/// exactly where the classic face put it.
pub(crate) fn krypton_top_row(c: char, gy0: i32, scale: i32) -> i32 {
    let glyph = crate::overlay::font::oqs_glyph(c).expect("the glyph");
    let first = glyph.iter().position(|row| *row != 0).expect("inked") as i32;
    gy0 + first * scale
}

/// The paint pins' ink counter: the non-transparent pixel count
/// over one region of a canvas. The split paint family's shared
/// fixture (night-cybercryo-9): the helper moved whole from the
/// family's first part into the kit all five parts read.
pub(crate) fn count_non_transparent(pixels: &[u32], w: i32, region: (i32, i32, i32, i32)) -> usize {
    (region.1..region.3)
        .flat_map(|py| (region.0..region.2).map(move |px| (py, px)))
        .filter(|&(py, px)| pixels[(py * w + px) as usize] != 0xFF_00_00_00)
        .count()
}
