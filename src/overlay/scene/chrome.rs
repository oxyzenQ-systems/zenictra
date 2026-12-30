// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
//! The render seam's chrome, the carries and the input-region law — every mode branch of the region lives here.

use super::*;

/// The render seam's chrome inputs: everything the window and the
/// strips paint — the console's live place, the strip's live
/// state, and the window's complete view. Named
/// fields, not a positional list (the RegionInputs lesson:
/// positional surfaces breed transposition bugs).
#[derive(Debug, Clone, Default)]
pub struct Chrome {
    /// The console bubble's live parked place.
    pub console: (i32, i32),
    /// The oQs-ZADC window's view (night-masterzen-3): Some while the
    /// window stands open — the live values its labels and cells
    /// paint, the whole oQs-control estate in one panel.
    pub window: Option<WindowView>,
    /// The window's live origin (night-cybergym-3, the
    /// drag-by-header law): the parked place, else the canvas's
    /// center — the grip row moves it, the release parks it.
    pub window_origin: (i32, i32),
    /// The resize's cover (night-cybermaster-4's follow-up): true
    /// while the panel's interior paints its own black alone - the
    /// rows, the cells, the backdrop and the furniture all held
    /// back, the rim and its crest alone beside the curtain.
    pub window_blank: bool,
    /// The blackhole's attitude for this frame (night-cybermaster-4,
    /// the see-saw): the event horizon's line's sine and cosine read
    /// once per frame from the scene's scheduler - the backdrop's
    /// paint and its stage cache read this pair, never the clock.
    /// The rest line while the window stands closed.
    pub horizon: HorizonRoll,
    /// The window's live scroll (night-cybergym-4, the frame law):
    /// the content's offset inside the viewport — the wheel and the
    /// panel-drag lane own it, the open resets it.
    pub window_scroll: i32,
    /// The window's pressed cell (night-cybergym-3, the premium
    /// touch): the cell's ACTION under the pointer's current press
    /// — it paints two rows sunk, restoring on the release. The
    /// action is the identity, not the rect: a click may rewrite
    /// the very row it lands on (the [active] marker moves, wraps
    /// shift), and the sink follows the cell that now carries the
    /// action, never a stale rect.
    pub window_press: Option<SheetAction>,
    /// The window's hovered cell (night-cafe-5, the owner's
    /// Option B pick): the ACTION under the pointer while no press
    /// stands — the plate lifts one pixel and its bevel brightens.
    pub window_hover: Option<SheetAction>,
    /// The black-hole birth's live clock (night-cybergym-8): the
    /// elapsed ms since the sequence began — the world stands only
    /// at its end (or after a skip: any input ends the welcome,
    /// the interaction never waits). None while no sequence runs.
    pub birth: Option<u64>,
    /// The floating window's close fade clock (night-cybergym-12):
    /// the elapsed ms since the close row was pressed — the window
    /// paints at [`window_fade_alpha`] until the ramp lands and the
    /// menu folds. None while no fade runs.
    pub window_closing_ms: Option<u64>,
    /// The farewell's live clock (night-cafe-3, the owner's ask:
    /// the opening cinematic twice, start to turn-off): the elapsed
    /// ms since the turn-off began — the oQs word alone owns the
    /// canvas while the goodbye runs, and the scene closes at the
    /// word's own bound. None while no goodbye runs.
    pub farewell: Option<u64>,
    /// The brand flash's live clock (night-cybergym-13): the elapsed
    /// ms since the opening began — the word alone owns the canvas
    /// until the fade lands (or a skip ends it at once). None while
    /// no flash runs.
    pub brand: Option<u64>,
    /// True while the brand clock rides the oQs-laser opening
    /// (night-cybercryo-21): the paint leads the word with the
    /// beam, and the tick's end boundary is the longer total.
    pub brand_laser: bool,
    /// The bubble press animation the paint answers
    /// (night-cybergym-13) and its live clock, ms — one motion law
    /// for every pressed bubble and every pressed window cell,
    /// synchronized.
    pub motion: crate::settings::AdcMotion,
    pub motion_ms: u64,
    /// The window border's ambient clock, ms (night-cafe-1): the
    /// crest's phase around the rim while the window stands open.
    pub rim_ms: u64,
}

/// The console's click floor, in pointer pixels
/// (night-masterzen-3): a press on the console that stays inside
/// this neighborhood is a CLICK (the release opens the settings
/// window); one that leaves it is a DRAG (the release parks it).
/// The same jitter-floor idea the retired bubble lane once used,
/// at the scale of a deliberate hand movement.
pub const CONSOLE_CLICK_FLOOR_PX: f64 = 4.0;

/// The edit mode's own scope (night-cybergym-4, the owner's
/// separation law): the two powers the old single mode conflated —
/// positioning a bubble and rebinding its key — now stand behind
/// their own doors in the window. The FLOAT scope
/// (setup-float-position) owns the drag lane and disarms the
/// rebind lane: a game key pressed mid-positioning is silence, it
/// never rewrites a bubble. The FULL scope is the DESKTOP cadence's
/// own: three right-presses on a ring enter the classic dual mode
/// — drag AND rebind, the owner's engraved flow the proof battery
/// pins. One power per window door; the desktop gesture keeps
/// them both (the master door, the no-terminal quick lane). The
/// retired KEYS scope (the bubble-key manager's lane) is gone
/// entirely night-depth-cleanup — no door ever assigned it, and
/// the match arms that still read it went with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditScope {
    /// The positioning door: drag-and-drop, the rebind lane
    /// disarmed.
    Float,
    /// The desktop cadence's door: BOTH powers — the classic dual
    /// mode (drag AND the keyboard rebind lane), the flow the
    /// proof battery pins and the owner's own sessions ride.
    Full,
}

/// The console bubble's live drag state (night-masterzen-3): the
/// press that grabbed it, its grab offset, and the click-or-drag
/// verdict. The console follows the BUBBLE grab law — the carry
/// exists only while the button is held, and the release ALWAYS
/// settles: a click (inside the floor) opens the settings window,
/// a drag (outside it) parks it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConsoleCarry {
    /// The grab offset, X (pointer minus the console's top-left).
    pub offset_x: i32,
    /// The grab offset, Y.
    pub offset_y: i32,
    /// The pointer's position at the press — the click-or-drag
    /// anchor.
    pub press_x: f64,
    pub press_y: f64,
    /// True once the pointer left the click floor: this stroke is a
    /// drag, not a click.
    pub dragging: bool,
}

/// The oQs-control window's live drag (night-cybergym-3, the
/// drag-by-header law): the grip's grab offset and the panel's own
/// size (the clamp on screen needs it while mid-air). The carry
/// exists only while the button is held — the release ALWAYS parks
/// the window where it stands (the same law a console carry and a
/// bubble carry ride).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindowCarry {
    /// The grab offset, X (pointer minus the panel's top-left).
    pub offset_x: i32,
    /// The grab offset, Y.
    pub offset_y: i32,
    /// The panel's width (the follow's clamp).
    pub panel_w: i32,
    /// The panel's height (the follow's clamp).
    pub panel_h: i32,
}

/// The panel-drag scroll carry (night-cybergym-4, the frame law): a
/// press on the window's own body — not a cell, not the grip — held
/// and moved. The content follows the finger (drag down walks the
/// viewport up, the phone-screen touch-scroll law); an UNMOVED
/// release is the desktop's own click, swallowed (night-cybergym-5,
/// the owner's only-button law: nothing outside the window's own
/// verbs ever closes it). The same click-versus-drag verdict shape
/// the console carry rides.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScrollCarry {
    /// The press's Y (the scroll's own zero).
    pub press_y: f64,
    /// The scroll at the press (the drag's origin).
    pub start_scroll: i32,
    /// True once the pointer left the click floor (a scroll, not a
    /// click — the release keeps the window open).
    pub dragging: bool,
}

/// The window's height-only resize carry (night-cybergym-5, the
/// owner's height-only-resize law): a press on the panel's
/// bottom-edge grip, held and moved. The panel's bottom edge
/// follows the finger (the top edge stays — the origin never
/// moves); the release settles the height where the finger left it.
/// The width is never part of the gesture (the fixed-frame law).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResizeCarry {
    /// The press's Y (the height's own zero).
    pub press_y: f64,
    /// The panel height at the press (the resize's origin).
    pub start_h: i32,
}

/// True once the pointer left the press point's neighborhood — the
/// console carry's click-or-drag verdict. Pure.
pub fn console_dragging(px: f64, py: f64, press_x: f64, press_y: f64) -> bool {
    let dx = px - press_x;
    let dy = py - press_y;
    dx * dx + dy * dy >= CONSOLE_CLICK_FLOOR_PX * CONSOLE_CLICK_FLOOR_PX
}

/// The console's home: the top-right corner, reserved. The
/// oQs-control console is CHROME, not a config bubble — it has no
/// key, no binding, and never collides with the bubble list by
/// construction. Since night-masterzen-3 it is MOVABLE: the config
/// parks it wherever the owner dragged it, and this corner is the
/// default a fresh install falls back to. Pure, pinned by the
/// tests.
pub fn console_home(width: i32, size: i32) -> (i32, i32) {
    (
        (width - size - CONSOLE_MARGIN_PX).max(CONSOLE_MARGIN_PX),
        CONSOLE_MARGIN_PX,
    )
}

/// The console bubble's input box (the home plus the bubble's size).
pub fn console_box(width: i32, size: i32) -> (i32, i32, i32, i32) {
    let (x, y) = console_home(width, size);
    (x, y, size, size)
}

/// True when the pixel is inside the rect (half-open, the input
/// region's own convention).
pub(super) fn in_rect(px: i32, py: i32, rect: (i32, i32, i32, i32)) -> bool {
    rect.0 <= px && px < rect.0 + rect.2 && rect.1 <= py && py < rect.1 + rect.3
}

/// The input region's rectangles — the pure half of the
/// region law, pinned by the scene tests. The edit mode is EXACTLY the
/// bubbles' own boxes while NO bubble is carried (the presses on the
/// bubbles arrive and the rest of the desktop stays clickable —
/// editing never blocks the desktop, the owner's dynamic law),
/// and the WHOLE output while one is carried mid-air (the owner's
/// grab law: a carried bubble must never escape the cursor, even
/// carried out past its own box — the whole-output region keeps
/// every motion and the drop-click arriving on the surface).
///
/// night-cybercryo-2, the oQs-ZADC independence law (the
/// owner's ask: with the floating oQs-control open, the cursor
/// outside it must be free to touch any app, the window stays
/// where it is, and only the cursor INSIDE it moves, touches and
/// scrolls the oQs-control): an OPEN window or entry strip claims
/// its OWN rects — the panel's (the strip's bounds) — beside the
/// mode's bubble and console rects, never the whole output. The
/// desktop between and around it stays the apps' own; the window
/// never closes on its own — it resolves only on its own verbs.
///
/// The input region's pure law — every mode branch lives here and
/// only here. The interactive band is SHAPE-AGNOSTIC (the box's
/// outer quarter-band, whatever the paint's shape): the hit region
/// is an interaction law, not a silhouette — a style change never
/// moves a clickable pixel's lane (the first edit trip wrote the whole output on BOTH
/// transitions and the play lane never regained its click-through —
/// the one-way ratchet the live session hit: window switching stayed
/// dead until the player died; night-cybergym-10's resync law is the
/// standing net for the whole class — every loop tick re-derives
/// these rects from the current state and reasserts them on any
/// difference, so a lane that ever misses its reapply cannot hold a
/// stale shape longer than one iteration).
///
/// Since night-masterzen-1 the PLAY mode carries the bubbles' RING
/// DONUTS instead of nothing: the right-click edit gesture's lane.
/// The centers and everything between the bubbles stay
/// click-through. The CONSOLE bubble's box is input in every mode
/// (night-masterzen-2: the oQs-control corner console is the
/// set/save switch). An open window claims ONLY its own rects since
/// night-cybercryo-2 (the independence law above); a carried
/// bubble, a dragged console or a window mid-drag (scroll, resize)
/// owns the whole output. During a pass-through replay the
/// region is EMPTY regardless of mode: the synthetic press must
/// fall through to the app below.
pub(super) fn input_rects(inputs: &RegionInputs<'_>) -> Vec<(i32, i32, i32, i32)> {
    if inputs.pass_through {
        // The replay window: the overlay must not intercept the
        // synthetic gesture it is replaying.
        return Vec::new();
    }
    if inputs.farewell {
        // The goodbye window (night-cafe-3): while the farewell's
        // word owns the canvas the overlay is INERT — the turn-off
        // is committed, nothing fires and nothing moves for the
        // word's short life, every click falling through to the
        // apps below.
        return Vec::new();
    }
    if inputs.carrying {
        // A carried bubble, a dragged console, or a window dragged
        // by its grip, scrolled or resized owns the whole output.
        return vec![(0, 0, inputs.width.max(0), inputs.height.max(0))];
    }
    let console = (inputs.console.0, inputs.console.1, inputs.size, inputs.size);
    // The mode's own rects: the bubbles' boxes in the edit mode
    // (the presses on them arrive), their rings in the play mode.
    let mut rects: Vec<(i32, i32, i32, i32)> = if inputs.edit_mode {
        inputs
            .bubbles
            .iter()
            .map(|b| (b.x, b.y, inputs.size, inputs.size))
            .collect()
    } else {
        ring_rects(inputs.bubbles, inputs.size)
    };
    // The console's box, then the open window's (or the entry
    // strip's) own rects — the independence law.
    rects.push(console);
    rects.extend_from_slice(inputs.menu_rects);
    rects
}

/// The input-region law's inputs, NAMED (night-masterzen-2: the
/// fourth boolean arrived, and positional booleans breed
/// transposition bugs — the pins now read like the law).
/// `console` is the console bubble's LIVE position
/// (night-masterzen-3), `carrying` covers EVERY carry — a carried
/// bubble, a dragged console and a window mid-drag each own the
/// whole output while the button is held — and `menu_rects` is the
/// open window's own rects (empty while it is closed): the panel's,
/// or the entry strip's bounds (night-cybercryo-2).
pub struct RegionInputs<'a> {
    pub edit_mode: bool,
    pub bubbles: &'a [crate::config::Bubble],
    pub size: i32,
    pub width: i32,
    pub height: i32,
    pub carrying: bool,
    pub pass_through: bool,
    /// True while the farewell word runs (night-cafe-3): the
    /// goodbye is inert, the region empty.
    pub farewell: bool,
    pub menu_rects: &'a [(i32, i32, i32, i32)],
    pub console: (i32, i32),
}

/// One bubble's interactive ring, as four thin rects forming a
/// donut: the outer `size` square minus the inner hole. The band is
/// a quarter of the bubble (12 px on the default 48) — wide enough
/// to click by hand, thin enough that a chess piece grab aimed at
/// the board between two bubbles never lands on it. Pure, pinned by
/// the scene tests.
pub(super) fn ring_rects(
    bubbles: &[crate::config::Bubble],
    size: i32,
) -> Vec<(i32, i32, i32, i32)> {
    let band = size / 4;
    let inner = (size - 2 * band).max(0);
    let mut rects = Vec::with_capacity(bubbles.len() * 4);
    for b in bubbles {
        if band <= 0 || inner <= 0 {
            // Degenerate sizes: no ring, fully click-through (the
            // honest fallback for a config the ranges already
            // refuse).
            continue;
        }
        rects.push((b.x, b.y, size, band));
        rects.push((b.x, b.y + size - band, size, band));
        rects.push((b.x, b.y + band, band, inner));
        rects.push((b.x + size - band, b.y + band, band, inner));
    }
    rects
}
