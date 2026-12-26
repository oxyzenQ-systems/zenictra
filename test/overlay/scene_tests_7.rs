// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The scene lane's tests, part seven: the night-cybercryo-19 estate - the fade's bubble-only scope, the oQs-laser opening's clock and paint, and the three typed lanes' arm / judge / commit flow.

use super::testkit::{canvas, chrome_window, style, window_view};
use super::*;
use crate::keys::Key;

#[test]
fn the_fade_row_fades_the_bubbles_alone() {
    // night-cybercryo-19, the owner's new rule: the fade is a
    // BUBBLE property. At the 0.3 floor the bubble's ink rides the
    // fade, while the set-master console and the floating window
    // (its rim, its scrim, its cells) paint at FULL opacity — the
    // controls that tune the world never dim with it.
    let (mut pixels, w, h) = canvas();
    let mut s = style();
    s.opacity = 0.3;
    let bubble = crate::config::Bubble {
        key: Key::Char('a'),
        x: 200,
        y: 200,
        inject: crate::config::default_inject_for(Key::Char('a')),
    };
    let view = window_view();
    let (panel, _, _, _) = window_surface_centered(&view, w, h);
    let mut chrome = chrome_window(view, console_home(w, s.size));
    chrome.window_origin = (panel.0, panel.1);
    render_scene(
        &mut pixels,
        w,
        h,
        std::slice::from_ref(&bubble),
        &[],
        None,
        None,
        &chrome,
        &s,
    );
    // The bubble: its box's fill carries the fade (the gradient's
    // start lerped down its own rows, premultiplied at 0.3).
    let faded = (bubble.y..bubble.y + s.size)
        .flat_map(|py| (bubble.x..bubble.x + s.size).map(move |px| (py, px)))
        .filter(|&(py, px)| {
            let pixel = pixels[(py * w + px) as usize];
            pixel != 0 && pixel != premultiplied(WHITE, s.opacity)
        })
        .count();
    assert!(faded > 100, "the bubble paints its faded fill ({faded} px)");
    // Every bubble pixel rides the fade: none paints at full alpha
    // (the canvas's own opaque-black sentinel is the one exception
    // the probe skips — it is the clear color, not ink).
    let buf: &[u32] = &pixels;
    let full = (bubble.y..bubble.y + s.size)
        .flat_map(|py| (bubble.x..bubble.x + s.size).map(move |px| (py, px)))
        .filter(|&(py, px)| {
            let pixel = buf[(py * w + px) as usize];
            pixel != 0 && pixel != 0xFF_00_00_00 && pixel >> 24 == 0xFF
        })
        .count();
    assert_eq!(full, 0, "no bubble pixel rides full alpha at the 0.3 fade");
    // The window's rim: the constant grey at FULL opacity — the
    // fade never reaches the panel (the rim's left band, a gap row
    // below the grip).
    let rim = pixels[((panel.1 + 38) * w + panel.0 - 1) as usize];
    assert_eq!(
        rim,
        premultiplied(WINDOW_BORDER_GREY, 1.0),
        "the window's rim ignores the fade row (night-cybercryo-19): got {rim:#010x} panel {panel:?}"
    );
    // The console: the oQs face's ink at FULL opacity.
    let (cx, cy) = console_home(w, s.size);
    let console_ink = (0..s.size)
        .flat_map(|ly| (0..s.size).map(move |lx| (ly, lx)))
        .filter(|&(ly, lx)| {
            pixels[((cy + ly) * w + cx + lx) as usize] == premultiplied(LETTER_INK, 1.0)
        })
        .count();
    assert!(
        console_ink > 5,
        "the console's ink paints at full opacity ({console_ink} px)"
    );
}
