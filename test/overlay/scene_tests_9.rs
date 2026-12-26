// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The scene lane's tests, part nine: the console face and the gesture laws - the oQs console's ink, the three-press cadence and the press law's clocklessness (moved whole from part two at night-cybercryo-21, the 600-LOC law).

use super::testkit::{bubble, chrome, style};
use super::*;
use crate::keys::Key;

#[test]
fn the_console_paints_the_oqs_face() {
    // The set-master's face is "oQs" (night-cybercryo-2, the owner's
    // rebrand; "[Q]" from night-masterzen-3 until then, "set" before
    // that) — the single-click door to the complete floating window.
    // The ink pixels inside the console's box are the proof: each of
    // the three glyph cells carries ink, and no bracket mark does
    // (a '[' and a ']' cell each held a full-height column; o, Q and
    // s each keep a hole in their middle row).
    #[cfg(miri)]
    let (w, h) = (360, 220);
    #[cfg(not(miri))]
    let (w, h) = (1920, 1200);
    let (mut pixels, w, h) = (vec![0xFF_00_00_00u32; (w * h) as usize], w, h);
    let bubbles = [bubble(Key::Char('a'), 300, 200)];
    let s = style();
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
    let full = premultiplied(LETTER_INK, 1.0);
    let (cx, cy) = console_home(w, s.size);
    let size = s.size;
    let ink = |lx: i32, ly: i32| pixels[((cy + ly) * w + cx + lx) as usize] == full;
    // The strip's geometry is paint_console's own law: 17 columns of
    // scale = inner / 17, centered in the box.
    let ring_w = (size / 12).max(2);
    let scale = ((size - ring_w * 2 - 4) / 17).max(1);
    let gx0 = (size - 17 * scale) / 2;
    let gy0 = (size - 7 * scale) / 2;
    let cell_ink = |cell: i32| {
        let mut n = 0;
        for gy in 0..7 {
            for gx in 0..5 {
                let px = gx0 + (cell * 6 + gx) * scale;
                let py = gy0 + gy * scale;
                if px < 0 || py < 0 || px + scale > size || py + scale > size {
                    continue;
                }
                let all = (0..scale).all(|dy| (0..scale).all(|dx| ink(px + dx, py + dy)));
                n += i32::from(all);
            }
        }
        n
    };
    let cells = [cell_ink(0), cell_ink(1), cell_ink(2)];
    assert!(
        cells.iter().all(|&n| n > 5),
        "each of o, Q and s paints (cells {cells:?}, wanted >5 block(s) each)"
    );
    assert!(
        cells[1] > cells[0] && cells[1] > cells[2],
        "the Q carries the most ink (a ring with a tail against the two bowls: {cells:?})"
    );
    assert!(
        !ink(gx0 + 5 * scale, gy0 + 3 * scale),
        "the gap column between o and Q is bare"
    );
}

// Back on the runner (night-cybercryo-7): this pin sat WITHOUT its
// #[test] attribute — compiled as a dead fn, named by no caller, run
// by nothing. The three-press law executes again.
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
        press_verdict(false, None, Some(Key::Char('a'))),
        Press::Select(Some(Key::Char('a'))),
        "a first press selects the bubble under the pointer"
    );
    assert_eq!(
        press_verdict(false, Some(Key::Char('a')), Some(Key::Char('a'))),
        Press::Attach,
        "a press on the selected bubble attaches it"
    );
    assert_eq!(
        press_verdict(false, Some(Key::Char('a')), Some(Key::Char('b'))),
        Press::Select(Some(Key::Char('b'))),
        "a press on another bubble moves the selection"
    );
    assert_eq!(
        press_verdict(false, Some(Key::Char('a')), None),
        Press::Select(None),
        "a press on the empty scene clears the selection"
    );
    assert_eq!(
        press_verdict(false, None, None),
        Press::Select(None),
        "a press on an empty, unselected scene selects nothing"
    );
    assert_eq!(
        press_verdict(true, Some(Key::Char('a')), Some(Key::Char('a'))),
        Press::Drop,
        "a press while carrying parks the bubble"
    );
    assert_eq!(
        press_verdict(true, None, None),
        Press::Drop,
        "the press while carrying parks it wherever it lands"
    );
}
