// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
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
mod paint_cell;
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
mod window_roll;
use window_rim::RIM_TICK_MS;
#[cfg(test)]
use window_rim::{on_rim, rim_color, rim_crest, rim_perimeter, rim_pos, rim_wave};
use window_roll::{HorizonRoll, HorizonSeesaw};

pub use api::{Carry, Scene};
#[cfg(test)]
use bubble_paint::glyph_scale_for;
use bubble_paint::{blend_over, paint_bubble, premultiplied, shape_sdf};
use buffers::SceneBuffer;
// The ambient lane's slot law (night-cafe-8): the region's ambient
// repaint reads it beside the interactive acquire.
#[cfg(test)]
use buffers::next_free_slot;
use buffers::{MAX_BUFFER_SLOTS, ambient_slot};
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
    ease_out_cubic, echo_drop, laser_shape, modal_consumes, touch_lane, window_fade_alpha,
};
#[cfg(test)]
use cinema::{
    BIRTH_EMERGE_MS, BIRTH_STAGGER_MS, BRAND_FLASH_MS, BRAND_HOLD_UNTIL_MS, BRAND_TOTAL_MS,
    LASER_AFTERGLOW_MS, cursor_shape_verdict, touch_adopt,
};
// night-frontier-Z17: the dispatch rides `echo_drop` now (the two
// nets in one verdict); the flag net's own verdict stays the pins'
// to read, crate-visible under the test build alone.
#[cfg(test)]
pub(crate) use cinema::echo_verdict;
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
    CONSOLE_MARGIN_PX, KbdFormView, MenuState, RULE_BAR_H, SHEET_CONTENT_FLOOR_W,
    SHEET_CONTENT_LEAD, SHEET_FOOTER_CELLS, SHEET_FOOTER_GAP, SHEET_FOOTER_LABELS,
    SHEET_FOOTER_ROWS, SHEET_GAP, SHEET_HEADER_ROWS, SHEET_PAD, SHEET_PANEL_FLOOR_H,
    SHEET_PANEL_MAX_H, SHEET_PANEL_MIN_H, SHEET_ROW_H, SHEET_RULE_MARGIN, SHEET_SWATCH_W,
    SheetAction, SheetCell, WindowView,
};
use state::{SceneState, ShmMapping};
// The frame-pace law's own read rides the tests only (the adaptive
// table's pins); the live paces call it inside state's own module.
#[cfg(test)]
use state::display_frame_ms;
#[cfg(test)]
use window::{WindowLabel, window_surface_centered, window_surface_centered_at};
pub use window::{
    window_origin, window_rule_bars, window_scroll_max, window_surface, window_viewport,
};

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

/// The refusal blink's yellow (night-cybergym-7's color, the ONE
/// verdict color since night-cybercryo-21 — the owner's law:
/// "an indicator: a wrong input blinks yellow"; the red that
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

/// The window drag's repaint pace (night-cybergym-4, the "electric
/// shock" fix): the coalescing's time gate — one full-scene repaint per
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
/// night-cafe-5, the owner's Option B pick: the selection ring's
/// hardcoded green retired — the rebind target now reads the LIVE
/// COLOR'S BRIGHT TWIN (oklab, seventy-five percent toward white:
/// a near-white lift of the live hue), one mark language with the
/// cells' underline and the theme itself. The law the old green
/// carried holds, and the proof battery enforced it LIVE, twice:
/// the ring must differ from EVERY other ring the scene paints by
/// MORE than the battery's 16-unit screenshot tolerance — the play
/// dark (toward black), the edit bright (0.45 toward white: the
/// first cut's 0.40 sat BENEATH it, the second cut's 0.55 cleared
/// it in the unit pins but landed exactly ON the tolerance on the
/// real seat — the third cut clears it decisively), the carry
/// white (0.75 never reaches it) — and from the fill's own color.
/// The refusal yellow stays its own law: a verdict color, never a
/// state color.
#[must_use]
pub(crate) fn selection_ring_color(live: Rgb) -> Rgb {
    oklab::mix(live, WHITE, 0.75)
}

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
#[cfg(test)]
pub(crate) mod testkit;

// The scene lane's tests ride six parts (night-cybercryo-8, the
// 600-LOC split): one estate, six seats, every test byte-identical —
// the walk cuts only at #[test] boundaries.
#[cfg(test)]
#[path = "../../test/overlay/scene_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "../../test/overlay/scene_tests_11.rs"]
mod tests_11;

#[cfg(test)]
#[path = "../../test/overlay/scene_tests_12.rs"]
mod tests_12;

#[cfg(test)]
#[path = "../../test/overlay/scene_tests_13.rs"]
mod tests_13;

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

// adaptive-oQs-v7's freeze pins (night-cafe-9, the owner's method):
// the confirm, the release lag, the quick hold's no-freeze.
#[cfg(test)]
#[path = "../../test/overlay/scene_freeze_tests.rs"]
mod freeze_tests;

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

#[cfg(test)]
#[path = "../../test/overlay/scene_paint_tests_6.rs"]
mod paint_tests_6;

// The adaptive frame law's own pins (night-caffeine-3): the pace
// table, the fallback law, the birth's cap — pure, no compositor.
#[cfg(test)]
#[path = "../../test/overlay/refresh_tests.rs"]
mod refresh_tests;
