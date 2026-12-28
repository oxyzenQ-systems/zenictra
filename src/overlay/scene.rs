// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The overlay scene — every configured bubble on ONE layer-shell
//! surface: the product renderer the M2 player drives.
//!
//! The protocol flow (the layer-shell law, the [`super::bubble`]
//! shape grown to the owner's spec):
//!
//! 1. bind `wl_compositor`, `wl_shm`, `zwlr_layer_shell_v1` (and
//!    `wl_seat` when the session advertises one — the edit mode's
//!    pointer lane rides it);
//! 2. create the surface, give it an EMPTY input region — play mode
//!    is click-through by construction (the owner's first law: the
//!    bubbles must never steal a game click);
//! 3. `get_layer_surface` on the Top layer, anchored to ALL four
//!    edges with `set_size(0, 0)` — the compositor answers with the
//!    output's full size, which is both the scene's canvas and the
//!    virtual pointer's aim domain;
//! 4. render every configured bubble from the config at its pixel
//!    coordinates — the purple gradient (the brand), the shared
//!    opacity, the letter in the middle;
//! 5. repaint on state changes (presses, carries, edit flips); the
//!    idle frame costs nothing (the buffer only rewrites on change,
//!    and the player's poll loop is the only driver).
//!
//! This module knows nothing about eBPF, persistence, or the
//! injection lane. The edit-mode pointer lane hands completed carries
//! out as drops — `(key, x, y)` tuples the caller persists.

use std::collections::BTreeSet;
use std::os::fd::{AsFd as _, AsRawFd as _, BorrowedFd, FromRawFd as _, OwnedFd};

use wayland_client::globals::{GlobalList, GlobalListContents, registry_queue_init};
use wayland_client::protocol::{
    wl_buffer, wl_compositor, wl_output, wl_pointer, wl_region, wl_registry, wl_seat, wl_shm,
    wl_shm_pool, wl_surface, wl_touch,
};
use wayland_client::{Connection, Dispatch, EventQueue, Proxy, QueueHandle};

/// Every classified failure of the overlay lane. `Disconnected` is
/// the display-server-gone verdict the player treats as a shutdown
/// signal; the rest are setup failures.
#[derive(Debug)]
pub enum BubbleError {
    /// No Wayland compositor on the other end of WAYLAND_DISPLAY.
    NoCompositor(String),
    /// The compositor does not advertise a required global.
    MissingGlobal {
        /// The interface name, exactly as the registry prints it.
        name: &'static str,
    },
    /// The compositor closed the layer surface.
    Closed,
    /// The display-server connection broke (or a protocol error).
    Disconnected(String),
}

impl core::fmt::Display for BubbleError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            BubbleError::NoCompositor(detail) => write!(
                f,
                "no Wayland compositor is reachable ({detail}) — is this a Wayland session \
                 (WAYLAND_DISPLAY set, KDE Plasma)?"
            ),
            BubbleError::MissingGlobal { name } => write!(
                f,
                "the compositor does not advertise {name} — the bubbles cannot live there"
            ),
            BubbleError::Closed => {
                write!(f, "the compositor closed the layer surface")
            }
            BubbleError::Disconnected(detail) => {
                write!(f, "the display-server connection broke: {detail}")
            }
        }
    }
}

impl std::error::Error for BubbleError {}

use super::font;
use super::pass_through;
use crate::config::{Config, Rgb};
use crate::inject::{BTN_LEFT, BTN_RIGHT};

// ── the child modules (night-cybercryo-2: the LOC law split the
// scene into its subsystems — a pure move; every path below stays
// `scene::name` for the whole crate) ──────────────────────────
mod api;
mod api_replay;
mod bubble_paint;
mod buffers;
mod carry_follow;
mod cell_actions;
mod chrome;
mod cinema;
mod cursor;
mod dispatch_globals;
mod dispatch_pointer;
mod entry;
mod entry_actions;
mod kbd_actions;
mod kbd_block;
mod oklab;
mod paint_box;
mod paint_window;
mod painters;
mod pointer_button;
mod pointer_motion;
mod press;
mod region_live;
mod render;
mod sheet;
mod sheet_lines;
mod state;
mod state_new;
mod window;
mod window_backdrop;
mod window_drag;
mod window_rim;
use window_rim::RIM_TICK_MS;
#[cfg(test)]
use window_rim::{rim_color, rim_pos, rim_wave};

pub use api::{Carry, Scene};
#[cfg(test)]
use bubble_paint::glyph_scale_for;
use bubble_paint::{blend_over, paint_bubble, premultiplied, shape_sdf};
use buffers::SceneBuffer;
#[cfg(test)]
use buffers::next_free_slot;
#[cfg(test)]
use chrome::console_box;
pub use chrome::{
    CONSOLE_CLICK_FLOOR_PX, Chrome, ConsoleCarry, EditScope, RegionInputs, ResizeCarry,
    ScrollCarry, WindowCarry, console_dragging, console_home,
};
use chrome::{in_rect, input_rects};
pub use cinema::{
    BIRTH_BLINK_MS, BIRTH_COLLAPSE_MS, BIRTH_FRAME_MS, BIRTH_GROW_MS, BIRTH_SEED_MS, BRAND_CAP_PX,
    BRAND_PURPLE, BRAND_WORD, BirthPhase, LASER_DROP_MS, LASER_PURPLE, WINDOW_FADE_MS,
    birth_blink_alpha, birth_collapse_shape, birth_dot_growth, birth_emerge, birth_phase,
    birth_total_ms, brand_alpha, brand_total_ms, cursor_is_finger, deferred_handoff,
    ease_out_cubic, echo_verdict, laser_shape, touch_lane, window_fade_alpha,
};
#[cfg(test)]
use cinema::{
    BIRTH_EMERGE_MS, BIRTH_STAGGER_MS, BRAND_FLASH_MS, BRAND_HOLD_UNTIL_MS, BRAND_TOTAL_MS,
    LASER_AFTERGLOW_MS, cursor_shape_verdict, touch_adopt,
};
#[cfg(test)]
use entry::verdicts;
pub use entry::{
    ColorVerdict, EDIT_BLINK_MS, EDIT_BUFFER_CAP, EditBlink, KbdConfirmVerdict, KbdField, KbdForm,
    KbdLane, SessionVerdict, color_commit_judge, kbd_confirm_judge, session_commit_judge,
    spawn_position,
};
use kbd_block::kbd_cells_and_cap;

pub use paint_box::next_free_key;
use paint_box::{paint_word, paint_word_box, paint_word_box_clipped, paint_word_ink};
use paint_window::paint_window;
use painters::{paint_birth, paint_brand, paint_console, paint_laser};
#[cfg(test)]
use press::GESTURE_WINDOW_MS;
pub use press::{
    ButtonOrigin, Drops, PointerReplay, Press, carry_pos, clamp_pos, click_center, grab_offset,
    hit_test, press_verdict, right_cadence,
};
use press::{arrow_kind, arrow_kind_of};
#[cfg(test)]
use render::birth_warp;
pub use render::{MotionPaint, SceneStyle, render_scene};
pub use sheet::{
    CONSOLE_MARGIN_PX, KbdFormView, MenuState, SHEET_CONTENT_FLOOR_W, SHEET_FOOTER_CELLS,
    SHEET_FOOTER_GAP, SHEET_FOOTER_LABELS, SHEET_FOOTER_ROWS, SHEET_GAP, SHEET_HEADER_ROWS,
    SHEET_PAD, SHEET_PANEL_FLOOR_H, SHEET_PANEL_MAX_H, SHEET_PANEL_MIN_H, SHEET_ROW_H,
    SHEET_RULE_MARGIN, SHEET_SWATCH_W, SheetAction, SheetCell, WindowView,
};
use state::{SceneState, ShmMapping};
// The frame-pace law's own read rides the tests only (the adaptive
// table's pins); the live paces call it inside state's own module.
#[cfg(test)]
use state::display_frame_ms;
#[cfg(test)]
use window::{WindowLabel, window_surface_centered, window_surface_centered_at};
pub use window::{window_origin, window_scroll_max, window_surface, window_viewport};

/// The letter ink: near-white (alpha applied at paint time).
const LETTER_INK: Rgb = Rgb {
    r: 0xF2,
    g: 0xF4,
    b: 0xF8,
};

/// The black the play-mode ring darkens toward, and the white the
/// pressed fill brightens toward — the two blend poles the renderer
/// walks.
const BLACK: Rgb = Rgb {
    r: 0x00,
    g: 0x00,
    b: 0x00,
};
const WHITE: Rgb = Rgb {
    r: 0xFF,
    g: 0xFF,
    b: 0xFF,
};

/// The window's engraved border: grey, PERMANENT by design
/// (night-cybergym-3, the owner's law: "the border is always
/// permanent, grey — if the user changes the theme or a custom
/// color it has no effect, deliberate by design"). A constant, not
/// a style field: no theme and no custom color can ever reach it.
const WINDOW_BORDER_GREY: Rgb = Rgb {
    r: 0x80,
    g: 0x80,
    b: 0x80,
};

/// The refusal blink's yellow (night-cybergym-7's color, the ONE
/// verdict color since night-cybercryo-21 — the owner's law:
/// "indicator kalo salah input itu blink yellow"; the red that
/// once split the invalid input from the taken key retired with
/// the round): the refused field and the debug row blink this
/// muted brass yellow, the field SOLID with dark ink.
const BLINK_YELLOW: Rgb = Rgb {
    r: 0xB8,
    g: 0x99,
    b: 0x2A,
};

/// The dim law's ink: the LETTER ink walked halfway to black in
/// oklab (night-cafe-2, the one pipeline) — a dead button's word
/// reads at half light, its box stays solid.
fn dim_ink() -> Rgb {
    oklab::mix(LETTER_INK, BLACK, 0.5)
}

// ── the theme-unified footer verbs (night-cybergym-11) ────────────
//
// The owner's verdict, verbatim: "the closed button and
// turn-off-zenictra must now follow the theme's style, so remove
// the red and yellow styles — in my view they are out of sync and
// inconsistent" — the exit verbs wore their own dimmed
// red and yellow since night-cybergym-4, and the owner retired the
// split: close and turn-off-zenictra paint the THEME gradient like
// every other row, the engraved tone lane deleted whole. The
// refusal blink keeps its own red/yellow pair (a field's verdict
// color, not a button style).

/// How far a pressed cell or bubble sinks, px (the premium press
/// feel, night-cybergym-3: "when I touch it it sinks a little
/// and then comes back" — the touch moves it down a touch, the release
/// restores it).
pub const PRESS_SINK_PX: i32 = 2;

/// The window drag's repaint pace (night-cybergym-4, the "kesetrum"
/// fix): the coalescing's time gate — one full-scene repaint per
/// frame interval while the header grip is held, the Frame event
/// flushing the batch's final position. Compositor-independent (a
/// seat too old for Frame events still rides the pace alone).
///
/// night-caffeine-3, the drag-lag fix: the pace is DERIVED, never a
/// hardcoded 16 — the display's own frame interval
/// ([`SceneState::frame_ms`], the adaptive law the animations ride)
/// keeps the drag's repaint cadence at the screen's own rate: a
/// 120 Hz screen drags at 8 ms coalescing, a 300 Hz panel at 3,
/// and a compositor-silent session keeps the 16 ms fallback. The
/// old fixed gate capped every drag at ~60 fps even on fast
/// panels, and once the backdrop's per-pixel exclusion cost landed
/// the two stacked into the heavy, glitching drag the owner
/// reported — the pace now follows the same law as every other
/// animation (one adaptive law, every clock).
fn window_drag_pace(frame_ms: u64) -> std::time::Duration {
    std::time::Duration::from_millis(frame_ms)
}

/// The selection ring: green. A single press on a bubble selects it
/// (the rebind lane's target); the ring is the only indicator, so it
/// must differ from every other ring the scene paints — the play
/// dark, the edit bright, the carry white — and from the brand
/// purple the fill wears (the owner's night-masterclass-4 ask: the
/// edit signal is green, done/normal stays the purple brand).
const SELECTION_GREEN: Rgb = Rgb {
    r: 0x22,
    g: 0xC5,
    b: 0x5E,
};

// ── the black-hole birth (night-cybergym-8, the owner's ask) ────────
//
// The owner's vision, verbatim: "when I run zenictra on a dot
// appears at the screen center, then suddenly grows while blinking;
// the burst is not a destruction but a collapse fade, and then the
// zenictra bubbles appear with an elegant smooth slow move" —
// a dot at the center, it
// grows, it blinks, the "explosion" is a collapse-fade (not
// destruction), then the bubbles emerge with an elegant slow
// drift. The timeline below is the whole sequence, a PURE function
// of the elapsed milliseconds; the paint reads it, the player's
// poll rides it as its wake clock, and ANY input (a click, a gate
// key, the edit gesture) SKIPS to the end — the birth is a
// welcome, never a wait the muscle memory pays for.
/// The shared scene fixtures (cfg(test) only): the default look, the
/// one-bubble factory, and the canvas — ONE place so the scene
/// lane's law tests and the paint lane's pins fixture the same world
/// (a change to the default look changes both families' proofs at
/// once). The canvas carries the interpreted twin
/// (night-masterzen-2, the compactness law): miri pays per element,
/// so the canvas shrinks 64x under the interpreter while the native
/// lanes keep the owner's own 1280x720 — every assertion in both
/// families is bubble-local or canvas-relative, so the same law
/// reads at either size.
#[cfg(test)]
pub(crate) mod testkit {
    use super::*;
    use crate::config::{Bubble, Rgb};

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
            birth: None,
            window_closing_ms: None,
            farewell: None,
            brand: None,
            brand_laser: false,
            motion: crate::settings::AdcMotion::AuroraLift,
            motion_ms: 0,
            rim_ms: 0,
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

    /// A chrome view carrying the oxyzenQ-77ADC window
    /// (night-masterzen-3): the window's live view at a console
    /// place.
    pub(crate) fn chrome_window(view: WindowView, console: (i32, i32)) -> Chrome {
        Chrome {
            console,
            window: Some(view),
            window_origin: (0, 0),
            window_scroll: 0,
            window_press: None,
            birth: None,
            window_closing_ms: None,
            farewell: None,
            brand: None,
            brand_laser: false,
            motion: crate::settings::AdcMotion::AuroraLift,
            motion_ms: 0,
            rim_ms: 0,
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
    pub(crate) fn count_non_transparent(
        pixels: &[u32],
        w: i32,
        region: (i32, i32, i32, i32),
    ) -> usize {
        (region.1..region.3)
            .flat_map(|py| (region.0..region.2).map(move |px| (py, px)))
            .filter(|&(py, px)| pixels[(py * w + px) as usize] != 0xFF_00_00_00)
            .count()
    }
}

// The scene lane's tests ride six parts (night-cybercryo-8, the
// 600-LOC split): one estate, six seats, every test byte-identical —
// the walk cuts only at #[test] boundaries.
#[cfg(test)]
#[path = "../../test/overlay/scene_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "../../test/overlay/scene_tests_2.rs"]
mod tests_2;

#[cfg(test)]
#[path = "../../test/overlay/scene_tests_3.rs"]
mod tests_3;

#[cfg(test)]
#[path = "../../test/overlay/scene_tests_4.rs"]
mod tests_4;

#[cfg(test)]
#[path = "../../test/overlay/scene_tests_5.rs"]
mod tests_5;

#[cfg(test)]
#[path = "../../test/overlay/scene_tests_6.rs"]
mod tests_6;

// night-cybercryo-21: the round's own estate rides a seventh seat
// (the fade's bubble-only scope, the oQs-laser opening, the typed
// lanes' arm / judge / commit flow) — a new law gets a new seat,
// the six moved parts stay byte-identical.
#[cfg(test)]
#[path = "../../test/overlay/scene_tests_7.rs"]
mod tests_7;

#[cfg(test)]
#[path = "../../test/overlay/scene_tests_8.rs"]
mod tests_8;

#[cfg(test)]
#[path = "../../test/overlay/scene_tests_9.rs"]
mod tests_9;

// night-cafe-2: the oklab law's own seat - the law proven at the
// source (no channel-space blend in the paint lane, the one
// transform in the one module) and the ramp cache's contract.
#[cfg(test)]
#[path = "../../test/overlay/scene_tests_10.rs"]
mod tests_10;

// The paint lane's pins ride five parts (night-cybercryo-9, the
// 600-LOC split): one estate, five seats, every test byte-identical,
// the shared ink counter living in the testkit above.
#[cfg(test)]
#[path = "../../test/overlay/scene_paint_tests.rs"]
mod paint_tests;

#[cfg(test)]
#[path = "../../test/overlay/scene_paint_tests_2.rs"]
mod paint_tests_2;

#[cfg(test)]
#[path = "../../test/overlay/scene_paint_tests_3.rs"]
mod paint_tests_3;

#[cfg(test)]
#[path = "../../test/overlay/scene_paint_tests_4.rs"]
mod paint_tests_4;

#[cfg(test)]
#[path = "../../test/overlay/scene_paint_tests_5.rs"]
mod paint_tests_5;

// The adaptive frame law's own pins (night-caffeine-3): the pace
// table, the fallback law, the birth's cap — pure, no compositor.
#[cfg(test)]
#[path = "../../test/overlay/refresh_tests.rs"]
mod refresh_tests;
