// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
//! The oQs-control's drag laws — the live view and origin, the grip follow, the scroll and resize carries, the parks.
//!
//! adaptive-oQs-v7 (night-cafe-9, the owner's own name for the
//! method): the drag confirms itself before it spends anything. A
//! grip hold crosses [`DRAG_FREEZE_CONFIRM_MS`] and the window
//! SELF-FREEZES — the rim's clock stops, its ambient beats stop,
//! every heavy effect stands still — and the move rides the paced
//! paints alone. The release is not an instant life: the freeze
//! holds [`DRAG_UNFREEZE_LAG_MS`] past it (the owner's word: "it
//! is not an instant unfreeze — it waits 200 ms"), then the window
//! lives again. A hold inside the confirm window is a click, never
//! a move intent: nothing froze at all. The point is the move's
//! own overhead — the rim's 31 ambient scene renders a second ran
//! BESIDE the drag's paced paints (the overlap the owner read as
//! heavy, fast or slow) — and the maintenance cost of the
//! blink-move shapes that overlap fed.
//!
//! night-cybermaster-4's follow-up (the owner's resize ask): the
//! height-only resize rides the SAME confirm clock — a hold on the
//! bottom grip past the window freezes the window like a move — and
//! a freeze engaged under a resize also COVERS the panel: the
//! interior paints its own black alone until the release lag ends
//! (the owner's curtain: the rows reflowing under a changing height
//! read as a glitch, and a covered panel repaints for the price of
//! a box). [`cover_step`] is the cover's pure verdict.

use super::*;

/// adaptive-oQs-v7's confirm window, milliseconds (night-cafe-9,
/// the owner's number): a grip hold shorter than this is a click,
/// never a move intent — the freeze never engages.
pub(super) const DRAG_FREEZE_CONFIRM_MS: u64 = 200;

/// adaptive-oQs-v7's release lag, milliseconds (night-cafe-9, the
/// owner's number): a frozen window stays frozen this long past
/// the release, then lives again.
pub(super) const DRAG_UNFREEZE_LAG_MS: u64 = 200;

/// adaptive-oQs-v7's own state machine (night-cafe-9), PURE: the
/// (freeze verdict, the release clock) at one instant, from the
/// verdict, the confirm clock and the release clock. The confirm
/// engages past [`DRAG_FREEZE_CONFIRM_MS`] of hold; the release
/// lag holds the freeze [`DRAG_UNFREEZE_LAG_MS`] past the release
/// and then clears both clocks' effects; a hold whose clock was
/// cleared by the settle (a release inside the confirm window)
/// reads as no confirm — the freeze never engages. Pinned by the
/// freeze pins.
pub(super) fn freeze_step(
    frozen: bool,
    press_at: Option<std::time::Instant>,
    release_at: Option<std::time::Instant>,
) -> (bool, Option<std::time::Instant>) {
    if frozen {
        // The release lag: the freeze holds until the lag elapses,
        // then the window lives again (the release clock clears
        // with the verdict — a spent lag is a spent clock).
        if release_at.is_some_and(|at| at.elapsed().as_millis() as u64 >= DRAG_UNFREEZE_LAG_MS) {
            return (false, None);
        }
        return (true, release_at);
    }
    // The confirm: a hold past the window IS the move intent — the
    // freeze engages (the release clock stays None; the settle
    // records it when the frozen drag ends).
    let engaged =
        press_at.is_some_and(|at| at.elapsed().as_millis() as u64 >= DRAG_FREEZE_CONFIRM_MS);
    (engaged, release_at)
}

/// The resize's cover verdict (night-cybermaster-4's follow-up),
/// PURE: the cover rises when the freeze ENGAGES while a resize
/// carry is held (a move's confirm never covers the window), holds
/// for as long as the freeze holds - the release lag included - and
/// is down whenever the window is not frozen. Pinned beside the
/// freeze pins.
pub(super) fn cover_step(covered: bool, was_frozen: bool, frozen: bool, resizing: bool) -> bool {
    if !frozen {
        return false;
    }
    if was_frozen { covered } else { resizing }
}

impl SceneState {
    /// adaptive-oQs-v7's tick (night-cafe-9): one state-machine
    /// step per frame, called from the scene's clock lane before
    /// the rim's arm reads the verdict. The drag's own paints and
    /// the park ride untouched — the freeze takes the effects, not
    /// the move. night-cybermaster-4's follow-up: the cover's
    /// verdict steps here too, and a change of verdict repaints -
    /// the curtain rises at the confirm's instant and lifts at the
    /// lag's end whether or not the pointer moves.
    pub(super) fn window_freeze_tick(&mut self) {
        let was_frozen = self.window_frozen;
        let (frozen, release_at) = freeze_step(
            self.window_frozen,
            self.window_press_at,
            self.window_release_at,
        );
        self.window_frozen = frozen;
        self.window_release_at = release_at;
        let covered = cover_step(
            self.window_blank,
            was_frozen,
            frozen,
            self.resize_carry.is_some(),
        );
        if covered != self.window_blank {
            self.window_blank = covered;
            if self.repaint().is_err() {
                self.closed = true;
            }
        }
    }

    pub(super) fn window_view(&self) -> WindowView {
        WindowView {
            style: self.settings.style,
            size_px: self.settings.size_px,
            opacity: self.settings.opacity,
            engine: self.settings.engine,
            theme: self.settings.theme,
            opening: self.settings.opening,
            motion: self.settings.motion,
            color: self.settings.color,
            colors: self.settings.colors.clone(),
            sessions: self
                .settings
                .sessions
                .iter()
                .map(|s| s.name.clone())
                .collect(),
            active_session: self.active_session.clone(),
            // The key list rows' estate: the live bubbles' keys in
            // layout order, one row per bubble, and the FORM's own
            // state (the focused field, the typed buffers, the
            // refusal blip's phase) — the fields and the blip the
            // surface paints.
            bubble_keys: self.bubbles.iter().map(|b| b.key).collect(),
            selected_key: self.selected_key,
            kbd_form: self.kbd_form.as_ref().map(|form| KbdFormView {
                lane: form.lane,
                buffer: form.buffer.clone(),
                refusal: form.refusal.as_ref().map(|r| (r.field, r.blink)),
                refusal_word: form.refusal.as_ref().map(|r| r.word.clone()),
                blink_on: form.blink_on,
            }),
            canvases: self.settings.canvases.clone(),
            canvas: self.settings.canvas,
            live: (self.width, self.height),
            panel_height: self.window_height,
        }
    }

    /// The window's live origin (night-cybergym-3): the dragged
    /// place, else the config's parked place, else the canvas's
    /// center — measured from a throwaway build (the surface is a
    /// pure function; the measure costs nothing). Cached: the first
    /// answer stands until a drag moves it or a park writes it.
    pub(super) fn window_origin_live(&mut self) -> (i32, i32) {
        if let Some(pos) = self.window_pos {
            return pos;
        }
        let view = self.window_view();
        // The measure is geometric (the panel's own frame, never the
        // content's place inside it) — the scroll rides zero.
        let (panel, _, _, _) = window_surface(&view, self.width, self.height, (0, 0), 0);
        let origin = window_origin(
            self.window_from_config,
            self.width,
            self.height,
            panel.2,
            panel.3,
        );
        self.window_pos = Some(origin);
        origin
    }

    /// The window carry's follow (night-cybergym-3): every motion
    /// while the button is held moves the window by the grab
    /// offset, clamped to the output — the same grab law a console
    /// and a carried bubble ride. The release ALWAYS parks it.
    ///
    /// night-cybergym-4, the "kesetrum" fix: the ORIGIN updates on
    /// every motion (cheap state — the hit-test and the park read
    /// the truth, never a stale frame), but the REPAINT — the full
    /// software render of the whole scene — rides the pace law
    /// (one per [`window_drag_pace`], the display's own frame
    /// interval — night-caffeine-3's adaptive law, never a fixed
    /// 16) and the Frame event's flush (the compositor's own
    /// event-batch boundary). The old lane repainted per motion: a
    /// high-rate pointer outran the compositor's frame pacing, the
    /// commit queue backed up, and the window hopped after the
    /// cursor in bursts — the owner's "move-nya ngeglitch kek
    /// orang kesetrum" report. The bubbles' own carry stays
    /// per-motion (the owner measured it smooth — one bubble's
    /// paint is a fraction of the window's).
    pub(super) fn window_follow(&mut self) {
        let Some(carry) = self.window_carry else {
            return;
        };
        let Some((px, py)) = self.pointer else {
            return;
        };
        let margin = 12;
        let x = (px as i32 - carry.offset_x)
            .clamp(margin, (self.width - carry.panel_w - margin).max(margin));
        let y = (py as i32 - carry.offset_y)
            .clamp(margin, (self.height - carry.panel_h - margin).max(margin));
        self.window_pos = Some((x, y));
        self.window_pending = true;
        let paced = self.window_drag_paced();
        if paced {
            self.window_drag_paint();
        }
    }

    /// The pace gate (one law, three carries — the window drag, the
    /// scroll, the resize): the elapsed window since the last paint
    /// against the display's own frame interval. Pure over the
    /// clock and the frame law; pinned with the pace pins.
    pub(super) fn window_drag_paced(&mut self) -> bool {
        self.window_last_paint
            .is_none_or(|at| at.elapsed() >= window_drag_pace(self.frame_ms()))
    }

    /// The window drag's paint half: the coalesced flush — the
    /// pending flag clears, the pace clock arms, the frame renders.
    pub(super) fn window_drag_paint(&mut self) {
        self.window_pending = false;
        self.window_last_paint = Some(std::time::Instant::now());
        if self.repaint().is_err() {
            self.closed = true;
        }
    }

    /// The scroll carry's follow (night-cybergym-4, the frame law):
    /// the content follows the finger — a drag DOWN walks the
    /// viewport UP (natural touch-scroll), clamped to the scroll
    /// max. The pace law rides the same clock the window drag does.
    pub(super) fn scroll_follow(&mut self) {
        let Some(carry) = self.scroll_carry else {
            return;
        };
        let Some((_px, py)) = self.pointer else {
            return;
        };
        let dy = py - carry.press_y;
        let max = self.window_scroll_max();
        self.window_scroll = (carry.start_scroll - dy as i32).clamp(0, max);
        if dy.abs() >= CONSOLE_CLICK_FLOOR_PX {
            self.scroll_carry = Some(ScrollCarry {
                dragging: true,
                ..carry
            });
        }
        self.window_pending = true;
        if self.window_drag_paced() {
            self.window_drag_paint();
        }
    }

    /// The scroll carry's settle (night-cybergym-4; night-cybergym-5,
    /// the owner's only-button law): the release decides — a MOVED
    /// one scrolled and the window stays open with the content where
    /// the finger left it; an UNMOVED press is the desktop's own
    /// click, SWALLOWED (nothing outside the window's own verbs —
    /// close, the doors, save, turn-off — ever closes it; the
    /// off-cell resolve the old law carried is retired).
    pub(super) fn settle_scroll(&mut self) {
        self.scroll_carry = None;
        if self.apply_input_region().is_err() {
            self.closed = true;
        }
        if self.repaint().is_err() {
            self.closed = true;
        }
    }

    /// The resize carry's follow (night-cybergym-5, the owner's
    /// height-only-resize law): the panel's bottom edge follows
    /// the finger — the height is the press's height plus the drag's
    /// dy, clamped to the band AND the output (a panel taller than
    /// the screen it lives on is not a shape the law allows). The
    /// origin never moves (the top edge is the anchor); the scroll
    /// re-clamps as the viewport grows and shrinks. The pace law
    /// rides the same clock the window drag does.
    pub(super) fn resize_follow(&mut self) {
        let Some(carry) = self.resize_carry else {
            return;
        };
        let Some((_px, py)) = self.pointer else {
            return;
        };
        let dy = py - carry.press_y;
        let max_on_output = (self.height - 24).max(SHEET_PANEL_MIN_H);
        let ceiling = SHEET_PANEL_MAX_H.min(max_on_output);
        let h = (carry.start_h + dy as i32).clamp(SHEET_PANEL_MIN_H, ceiling);
        self.window_height = Some(h);
        self.window_clamp_scroll();
        self.window_pending = true;
        if self.window_drag_paced() {
            self.window_drag_paint();
        }
    }

    /// The resize carry's settle (night-cybergym-5): the height
    /// stands where the finger left it — session-only (the config
    /// writes the park, never the height; a fresh open rides the
    /// floor). night-cybermaster-4's follow-up: the confirm clock
    /// closes here as the move's does — a frozen resize keeps its
    /// freeze (and its cover) the release lag long, a hold inside
    /// the confirm window never froze or covered at all.
    pub(super) fn settle_resize(&mut self) {
        self.resize_carry = None;
        self.window_press_at = None;
        if self.window_frozen {
            self.window_release_at = Some(std::time::Instant::now());
        }
        if self.apply_input_region().is_err() {
            self.closed = true;
        }
        if self.repaint().is_err() {
            self.closed = true;
        }
    }

    /// The wheel's lane (night-cybergym-4, the frame law): one
    /// vertical axis event steps the scroll ~60 px (the standard
    /// notch is 15 — four pips a notch, two rows a turn), clamped
    /// to the max, painted at once (the wheel's own rate is slow —
    /// the coalescing law the drag rides does not apply).
    pub(super) fn window_wheel(&mut self, value: f64) {
        let max = self.window_scroll_max();
        let step = (value * 4.0) as i32;
        let next = (self.window_scroll + step).clamp(0, max);
        if next != self.window_scroll {
            self.window_scroll = next;
            if self.repaint().is_err() {
                self.closed = true;
            }
        }
    }

    /// The scroll's re-clamp (night-cybergym-4): every content
    /// change re-measures the ceiling — a del-bubble must never
    /// leave the window scrolled past its own end (an empty band
    /// where the rows used to be).
    pub(super) fn window_scroll_max(&mut self) -> i32 {
        let view = self.window_view();
        window_scroll_max(&view, self.width, self.height)
    }

    /// The content changed while the window stands: re-clamp the
    /// live scroll against the new ceiling.
    pub(super) fn window_clamp_scroll(&mut self) {
        let max = self.window_scroll_max();
        self.window_scroll = self.window_scroll.min(max);
    }

    /// The window carry's settle: the release parks the window
    /// exactly where it stands and queues the config write (the
    /// same one-save lane a console park rides). The window STAYS
    /// OPEN — the grip is a handle, not a resolver. adaptive-oQs-v7
    /// (night-cafe-9): the confirm clock closes here; a FROZEN drag
    /// keeps its freeze the release lag long (the tick clears it),
    /// a hold inside the confirm window never froze at all.
    pub(super) fn settle_window(&mut self) {
        self.window_carry = None;
        self.window_press = None;
        self.window_press_at = None;
        if self.window_frozen {
            self.window_release_at = Some(std::time::Instant::now());
        }
        self.window_pending = false;
        self.window_last_paint = None;
        if let Some(pos) = self.window_pos {
            self.window_drop = Some(pos);
        }
        if self.apply_input_region().is_err() {
            self.closed = true;
        }
        if self.repaint().is_err() {
            self.closed = true;
        }
    }

    /// The console carry's settle (night-masterzen-3): the release
    /// ALWAYS resolves the stroke — a DRAG parks the console at its
    /// live place and queues the config write (exactly a bubble's
    /// drop); a CLICK (inside the floor) opens the oQs-ZADC window
    /// (the oQs face's single-click door, the complete floating
    /// panel at the canvas's center).
    pub(super) fn settle_console(&mut self) {
        if let Some(carry) = self.console_carry.take() {
            if carry.dragging {
                self.console_drop = Some(self.console);
            } else {
                // The window opens: a stale press from a previous
                // session never rides in (the open is a fresh
                // surface — nothing is mid-press on it).
                self.window_press = None;
                // The open is a fresh surface (the same law that
                // clears the press): the scroll stands at the top —
                // whatever the last session scrolled, the next
                // open starts from the estate's head.
                self.menu = MenuState::Window;
                self.window_scroll = 0;
            }
        }
        if self.apply_input_region().is_err() {
            self.closed = true;
        }
        if self.repaint().is_err() {
            self.closed = true;
        }
    }
}
