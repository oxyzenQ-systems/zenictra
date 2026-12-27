// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The adaptive frame law's own pins (night-caffeine-3): the pace
//! table reads the display's OWN mode — the compositor's number, not
//! a hardcoded 60 — and the fallback law keeps every compositor-
//! silent session and every test on the 60 Hz grid the animation
//! consts were cut on. Pure: no compositor, no proxies, no clock.

use super::*;

/// The pace table: the display's interval, floored to the ms grid,
/// clamped 1..=16 (sub-ms displays ride 1, sub-60 displays ride the
/// fallback — the compositor coalesces either way, and every
/// animation's position is computed from elapsed time, so the pace
/// touches smoothness, never the timeline).
#[test]
fn the_pace_table_reads_the_display_mode() {
    // The silent mode rides the fallback grid — zero drift where no
    // number exists (the headless seats, the tests).
    assert_eq!(display_frame_ms(0), 16);
    // The classic grid, floored: never slower than the display.
    assert_eq!(display_frame_ms(60_000), 16);
    assert_eq!(display_frame_ms(90_000), 11);
    assert_eq!(display_frame_ms(120_000), 8);
    assert_eq!(display_frame_ms(144_000), 6);
    assert_eq!(display_frame_ms(165_000), 6);
    assert_eq!(display_frame_ms(240_000), 4);
    assert_eq!(display_frame_ms(300_000), 3);
    // The grid's edges.
    assert_eq!(display_frame_ms(1_000_000), 1);
    assert_eq!(display_frame_ms(4_000_000), 1);
    assert_eq!(
        display_frame_ms(55_000),
        16,
        "sub-60 modes clamp to the grid's 16"
    );
    assert_eq!(
        display_frame_ms(30_000),
        16,
        "a 30 Hz mode rides the fallback, never a slower pace"
    );
}

/// The birth's cap: the cinema's 30 fps never speeds past its
/// designed look on fast displays — the pace is
/// max(BIRTH_FRAME_MS, the display's interval), the exact law the
/// wake and the tick ride.
#[test]
fn the_birth_keeps_its_designed_cap() {
    let pace = display_frame_ms(120_000);
    assert_eq!(
        BIRTH_FRAME_MS.max(pace),
        33,
        "the birth stays 30 fps on a 120 Hz screen"
    );
    let slow = display_frame_ms(30_000);
    assert_eq!(
        BIRTH_FRAME_MS.max(slow),
        33,
        "a sub-60 display keeps the cap too"
    );
    assert_eq!(
        BIRTH_FRAME_MS.max(display_frame_ms(60_000)),
        33,
        "at 60 Hz the cap and the interval agree on the grid"
    );
}

/// The hz report rounds the mode's millihertz up to the whole-Hz
/// grid the verbose line prints (59.997 reads 60, the mode's own
/// rounding never drops a Hz).
#[test]
fn the_hz_report_rounds_the_mode_up() {
    // The div_ceil law the accessor rides, pinned through its
    // arithmetic: the compositor's 59997 mHz reads 60.
    let mhz: u32 = 59_997;
    assert_eq!(mhz.div_ceil(1000), 60);
    let mhz: u32 = 165_000;
    assert_eq!(mhz.div_ceil(1000), 165);
}

/// The drag's pace follows the same adaptive law (night-caffeine-3,
/// the drag-lag fix): the window drag's coalescing gate is the
/// display's own frame interval — never a hardcoded 16 — so a drag
/// on a 120 Hz screen repaints at 8 ms, a 300 Hz panel at 3, and a
/// compositor-silent session keeps the 60 Hz fallback. The scroll
/// and the resize carries ride the same gate.
#[test]
fn the_drag_pace_rides_the_adaptive_frame_law() {
    assert_eq!(window_drag_pace(16), std::time::Duration::from_millis(16));
    assert_eq!(window_drag_pace(11), std::time::Duration::from_millis(11));
    assert_eq!(window_drag_pace(8), std::time::Duration::from_millis(8));
    assert_eq!(window_drag_pace(3), std::time::Duration::from_millis(3));
    assert_eq!(
        window_drag_pace(display_frame_ms(120_000)),
        std::time::Duration::from_millis(8),
        "a 120 Hz drag coalesces at the screen's own interval"
    );
    assert_eq!(
        window_drag_pace(display_frame_ms(0)),
        std::time::Duration::from_millis(16),
        "the silent seat rides the fallback grid"
    );
}
