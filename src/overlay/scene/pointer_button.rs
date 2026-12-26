// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
//! The pointer's button lane — the whole press-and-release law, the menu, the play and the edit arms.

use super::*;

impl SceneState {
    /// The pointer's button lane (night-cybergym-12, the touch lane's
    /// shared half): the ONE press/release law the mouse and the
    /// touchscreen's touch both drive — the modal's arms, the play
    /// mode's replay, the edit mode's carries. The pointer's Button
    /// event and the touch Down/Up pair hand the same verdict here.
    pub(super) fn pointer_button(
        &mut self,
        button: u32,
        button_state: wayland_client::WEnum<wl_pointer::ButtonState>,
        stamp_ms: u32,
        origin: ButtonOrigin,
    ) {
        // night-cybergym-18, the echo identity — the second net. The
        // window flag above (night-cybergym-17) is only true while
        // the player stands inside its drain, and the player reads
        // its socket AFTER the drain closed the window: an echo that
        // reached the socket late was dispatched with the flag down
        // and read as a real press — the loop the owner's desktop
        // froze on, live through every earlier echo law. The stamp
        // closes the gap: the event carries the kernel's own
        // CLOCK_MONOTONIC reading of OUR write (the input core stamps
        // an event as it passes it down), so a press whose stamp lies
        // inside the window the player recorded around its injection
        // is our own word whatever lane it arrives on. Only the LEFT
        // press is judged: the RIGHT button is a real hand's wire,
        // and a release is never an echo (nothing is armed for it to
        // close).
        let is_down = matches!(
            button_state,
            wayland_client::WEnum::Value(wl_pointer::ButtonState::Pressed)
        );
        let is_left = button == BTN_LEFT as u32;
        if is_left && is_down && pass_through::echo_identity(self.echo_window, stamp_ms) {
            self.echo_drops += 1;
            return;
        }
        // night-cybergym-17, the echo law (the owner's frozen-desktop
        // report): while the pass-through window lives, the overlay's
        // input region is EMPTY — a real press cannot originate on
        // this surface, so a LEFT Button(down) that arrives in the
        // window is OUR OWN synthetic press echoing home (the
        // injector's virtual pointer feeds the compositor, and the
        // compositor delivers the held button to its grab holder —
        // this surface's own replay armed the grab; the replay lane
        // injects the LEFT button only). Re-arming a replay on the
        // echo breeds the infinite loop the owner hit: each synthetic
        // press echoes back, re-arms another, and the last down never
        // meets its release — the compositor holds the implicit grab
        // forever, the cursor freezes mid-gesture, and the whole
        // desktop stops answering clicks. The echo is dropped here —
        // it is our own word coming back, never a player's press. The
        // RIGHT button rides its own wire even mid-window (the edit
        // gesture's three clicks are a real hand); the player's real
        // gesture resolves through the armed replay's own Release
        // (the implicit grab delivers it to this surface regardless
        // of the region).
        if echo_verdict(self.pass_through, is_left, is_down) {
            self.echo_drops += 1;
            return;
        }
        // night-cybergym-8: any press — the welcome's own
        // skip. The birth is paint-only; the owner who
        // touches anything mid-sequence sees the standing
        // world on the very next frame.
        if matches!(
            button_state,
            wayland_client::WEnum::Value(wl_pointer::ButtonState::Pressed)
        ) {
            self.skip_birth();
            self.skip_brand();
        }
        // The edit gesture rides the RIGHT button
        // (night-masterzen-1, the owner's ask: three
        // right-clicks near a bubble, in either mode — the
        // play mode's rings carry it, the edit mode's boxes
        // include them). The pure cadence law decides.
        if button == BTN_RIGHT as u32 {
            if matches!(
                button_state,
                wayland_client::WEnum::Value(wl_pointer::ButtonState::Pressed)
            ) && right_cadence(
                &mut self.right_presses,
                self.clock.elapsed().as_millis() as u64,
            ) {
                self.edit_toggle_pending = true;
                // The gesture is the FULL door (the
                // separation law, night-cybergym-4): the
                // desktop cadence keeps BOTH powers — the
                // classic dual mode the proof battery pins.
                // The one-power doors live in the window,
                // beside the manager.
                self.edit_scope_next = EditScope::Full;
            }
            return;
        }
        if button != BTN_LEFT as u32 {
            return;
        }
        // The set-master chrome (night-masterzen-2): the
        // corner console and its settings window. An OPEN window
        // is MODAL in its input — every press is consumed here
        // (the whole output is its input region, so the press
        // never reaches the bubble lanes) — and since the
        // only-button law (night-cybergym-5) it resolves only
        // on its own verbs: a cell runs its action, a stray
        // press outside the panel is swallowed, never a close.
        if self.menu.is_open() {
            // night-cybergym-8, the anti-tornado law: a
            // live pass-through gesture CANNOT outlive the
            // modal — the modal consumes every button event
            // (the release the play arm would answer is
            // swallowed here), so the gesture closes NOW:
            // the synthetic Release lifts the virtual
            // button and ends the pass-through window on
            // the player's next drain, and no stale `aim`
            // can queue behind a gesture that already died.
            self.disarm_replay();
            // The window lane's RELEASE half (night-cybergym-3's
            // completion, found by the proof battery's grip-drag
            // row on both arches): a drag's release parks the
            // window, a cell press's release restores the sink.
            // The release rides its OWN arm, BEFORE the
            // press-only guard below — the first draft of the
            // grip lane wrote this handling INSIDE the
            // press-only block, where it was unreachable dead
            // code, and the drag never settled: the window
            // stayed glued to the cursor past the release (the
            // tornado shape) and the park never landed at all.
            // Only the WINDOW lane admits releases; the strips
            // and the menu-resolution lanes stay press-only
            // (the round-1 catch below keeps its law).
            if matches!(
                button_state,
                wayland_client::WEnum::Value(wl_pointer::ButtonState::Released)
            ) && self.menu == MenuState::Window
                && (self.window_carry.is_some()
                    || self.window_press.is_some()
                    || self.scroll_carry.is_some()
                    || self.resize_carry.is_some())
            {
                // The release settles the drag or restores the
                // pressed cell (the window stays open — the
                // grip is a handle, the cell already acted on
                // the press). The scroll carry's release rides
                // the same arm: a moved one scrolled and the
                // window stays where the content landed; an
                // unmoved one is a swallowed click (the
                // only-button law). The resize carry's release
                // settles the height where the finger left it.
                if self.window_carry.is_some() {
                    self.settle_window();
                } else if self.resize_carry.is_some() {
                    self.settle_resize();
                } else if self.scroll_carry.is_some() {
                    self.settle_scroll();
                } else {
                    self.window_press = None;
                    self.chrome_changed();
                }
                return;
            }
            let outside = !self.pointer_over_menu();
            // Only PRESSES resolve the menu: the release of
            // the very click that opened it must not close
            // it again (round 1's catch — the pills never
            // painted because the release shut the menu the
            // press had just opened).
            if matches!(
                button_state,
                wayland_client::WEnum::Value(wl_pointer::ButtonState::Pressed)
            ) && let Some((sx, sy)) = self.pointer
            {
                let (px, py) = (sx as i32, sy as i32);
                // night-cybercryo-2, the independence law: a press
                // OUTSIDE the window's own rects is no press of the
                // window's — it falls through to the lanes below
                // (the bubbles, the replay), and the window stays
                // open where it is. Only the cursor inside moves,
                // touches and scrolls the set-master.
                // The strip surface: the entry strips carry
                // their own geometry (the field, the cells,
                // the action pills) — one build, hit-tested
                // here and painted by render_scene. The
                // hit is computed under a shared borrow and
                // resolved after it (the commit needs the
                // whole scene).
                if self.menu.is_strip() && !outside {
                    enum StripHit {
                        Field,
                        Cell(char),
                        Ok,
                        Backspace,
                        Exit,
                        Off,
                    }
                    let strip_kind = self.entry.as_ref().map(|e| e.kind);
                    let hit = match strip_kind {
                        Some(kind) => {
                            let surface = strip_surface(
                                self.console,
                                self.style.size,
                                self.width,
                                self.height,
                                kind,
                            );
                            if in_rect(px, py, surface.field) {
                                StripHit::Field
                            } else if let Some((_, ch)) =
                                surface.cells.iter().find(|(r, _)| in_rect(px, py, *r))
                            {
                                StripHit::Cell(*ch)
                            } else if in_rect(px, py, surface.actions[0]) {
                                StripHit::Ok
                            } else if in_rect(px, py, surface.actions[1]) {
                                StripHit::Backspace
                            } else if in_rect(px, py, surface.actions[2]) {
                                StripHit::Exit
                            } else {
                                StripHit::Off
                            }
                        }
                        None => StripHit::Off,
                    };
                    match hit {
                        StripHit::Field => {
                            // The field's own click clears a
                            // stale verdict (the next stroke
                            // answers the refusal).
                            if let Some(entry) = self.entry.as_mut() {
                                entry.verdict = None;
                            }
                        }
                        StripHit::Cell(ch) => {
                            if let Some(entry) = self.entry.as_mut() {
                                // A cell press: the verdict clears,
                                // the char lands under the cap —
                                // the strip never crashes on input
                                // (the owner's law).
                                entry.press(ch);
                            }
                        }
                        StripHit::Backspace => {
                            if let Some(entry) = self.entry.as_mut() {
                                entry.backspace();
                            }
                        }
                        StripHit::Exit | StripHit::Off => {
                            // The strip opened FROM the window:
                            // abandoning it returns there (the
                            // window is the set-master's home).
                            // The strip's exit returns to the
                            // window: a fresh open, the scroll
                            // back at the top.
                            self.menu = MenuState::Window;
                            self.window_scroll = 0;
                            self.entry = None;
                        }
                        StripHit::Ok => {
                            // The commit — the lane's own law
                            // (the color's format contract, the
                            // name's band): a refusal stays open
                            // with the verdict word, a clean
                            // commit closes the strip.
                            self.commit_entry();
                        }
                    }
                    self.chrome_changed();
                    return;
                }
                // The oxyzenQ-77ADC window (night-masterzen-3): the
                // shared surface build (one geometry law, the
                // paint and the hit-test read the same truth),
                // the cells route by ACTION (the dispatcher
                // never reads an index — the panel's geometry
                // may wrap). night-cybergym-3 adds the header
                // GRIP: a press there drags the window (the
                // release arm above parks it), and a press on
                // a cell records the premium press sink beside
                // its realtime action (the release arm above
                // restores it). night-cybergym-4 adds the
                // frame law: the hit honors the VIEWPORT (a
                // row scrolled out of the band never fires;
                // the pinned footer always does), and a press
                // on the panel's own body rides the SCROLL
                // CARRY — an unmoved release is swallowed (the
                // only-button law), a moved one scrolled.
                let view = self.window_view();
                let origin = self.window_origin_live();
                let (panel, grip, cells, _) =
                    window_surface(&view, self.width, self.height, origin, self.window_scroll);
                if in_rect(px, py, grip) {
                    // The header grip: the drag starts (the
                    // grab offset and the panel's own size —
                    // the clamp's other half).
                    self.window_carry = Some(WindowCarry {
                        offset_x: px - panel.0,
                        offset_y: py - panel.1,
                        panel_w: panel.2,
                        panel_h: panel.3,
                    });
                    self.chrome_changed();
                    return;
                }
                let (viewport_top, viewport_bottom) = window_viewport(panel);
                let footer_from = cells.len().saturating_sub(SHEET_FOOTER_CELLS);
                // The viewport law: a CONTENT cell fires only
                // inside the band (a row scrolled out never
                // fires, whatever its rect still spans); the
                // pinned FOOTER cells fire wherever they stand.
                let hit = cells.iter().enumerate().position(|(i, c)| {
                    in_rect(px, py, c.rect)
                        && (i >= footer_from || (py >= viewport_top && py < viewport_bottom))
                });
                match hit {
                    Some(i) => {
                        // The premium touch, pressed half
                        // (night-cybergym-3's completion): the
                        // cell's ACTION becomes the press
                        // identity — set BEFORE the action runs,
                        // so the action's own repaint already
                        // paints the sunk cell, and it PERSISTS
                        // until the release arm restores it.
                        // The first draft of this lane set the
                        // press and then cleared it in the
                        // same handler (chrome_changed's
                        // window_press reset) — two commits
                        // back-to-back, the compositor only
                        // ever showed the second, and the
                        // "premium" sink never appeared. The
                        // press now lives exactly as long as
                        // the button: press -> action (sink
                        // painted) -> release -> restore.
                        self.window_press = Some(cells[i].action.clone());
                        self.window_cell_action(cells[i].action.clone());
                        // window_cell_action's own tail clears
                        // the press when the action resolved
                        // the window (setup-float, the strips,
                        // save, close, turn-off) — nothing
                        // leaks into the next open.
                    }
                    None => {
                        // night-cybergym-5, the height-only
                        // resize: a press on the panel's
                        // bottom-edge strip (the last pad's
                        // own band, below the pinned footer)
                        // starts the RESIZE CARRY — the
                        // bottom edge follows the finger, the
                        // width never moves (the fixed-frame
                        // law). Checked BEFORE the body's
                        // scroll lane: the strip is inside
                        // the panel, and a resize is never a
                        // scroll.
                        let strip_top = panel.1 + panel.3 - SHEET_PAD;
                        if in_rect(px, py, panel) && py >= strip_top {
                            self.resize_carry = Some(ResizeCarry {
                                press_y: sy,
                                start_h: panel.3,
                            });
                            self.chrome_changed();
                            return;
                        }
                        // night-cybergym-4, the frame law: a
                        // press on the panel's own BODY (not a
                        // cell, not the grip) starts the SCROLL
                        // CARRY — the touch-scroll lane. The
                        // release decides: a MOVED one
                        // scrolled; an UNMOVED press is the
                        // desktop's own click, SWALLOWED.
                        // night-cybergym-5, the owner's only-button
                        // law ("when I click outside the box or inside
                        // it, if it is not a click on a button it must
                        // not close by itself"):
                        // a press OUTSIDE the panel is
                        // swallowed the same way — the window
                        // resolves ONLY on its own verbs (the
                        // close row, the doors, save-setup,
                        // turn-off), never on a stray click.
                        if in_rect(px, py, panel) {
                            self.scroll_carry = Some(ScrollCarry {
                                press_y: sy,
                                start_scroll: self.window_scroll,
                                dragging: false,
                            });
                            self.chrome_changed();
                        }
                        // A press on the panel's own body, not on a button: consumed
                        // and otherwise ignored — the window resolves ONLY on
                        // its own verbs (the owner's only-button law).
                    }
                }
            }
            // A press inside the window's rects is resolved here;
            // an outside press falls through to the lanes below
            // (night-cybercryo-2, the independence law).
            if !outside {
                return;
            }
        }
        // Play mode: the pass-through lane. A left gesture
        // that landed on a ring is replayed on the virtual
        // pointer (the player drains the queue and empties
        // the input region for the synthetic press), so the
        // app below receives the click or drag it aimed at
        // — a ring is an affordance, never a dead pixel. The
        // console bubble opens the settings window instead (it
        // is chrome, not a bubble — the click is the window's).
        if !self.edit_mode {
            match button_state {
                wayland_client::WEnum::Value(wl_pointer::ButtonState::Pressed) => {
                    if let Some((sx, sy)) = self.pointer {
                        let (px, py) = (sx as i32, sy as i32);
                        if in_rect(
                            px,
                            py,
                            (
                                self.console.0,
                                self.console.1,
                                self.style.size,
                                self.style.size,
                            ),
                        ) {
                            // A play-mode press on the console is
                            // a click on the oQs face's door: the
                            // oxyzenQ-77ADC window opens — and since
                            // night-cybercryo-2 (the independence law:
                            // the console's box is the window's
                            // neighbor, no longer inside its
                            // claim) the same press CLOSES an open
                            // window, through the close row's own
                            // fade. The door toggles; nothing
                            // else ever closes the window.
                            // (Dragging the console is the edit
                            // mode's lane.)
                            if self.menu.is_open() {
                                if self.window_closing.is_none() {
                                    self.entry = None;
                                    self.edit_form = None;
                                    self.window_closing = Some(std::time::Instant::now());
                                    self.chrome_changed();
                                }
                                return;
                            }
                            // A fresh open: the scroll stands
                            // at the top (the open-reset law).
                            self.menu = MenuState::Window;
                            self.window_scroll = 0;
                            self.chrome_changed();
                            return;
                        }
                        // night-cybergym-8: never twice
                        // armed — a stale gesture left
                        // open by an earlier swallow
                        // discards itself here, so the
                        // buffer can never stack two
                        // gestures.
                        self.disarm_replay();
                        // The deferral law (night-cybergym-17's
                        // second report, the kwin wedge): the
                        // press OPENS a gesture — it records
                        // (press and every motion of the held
                        // button) and rides NOTHING yet. The
                        // synthetic press never climbs onto the
                        // seat while the real button is still
                        // held (two downs on one pointer at
                        // once wedged kwin's button accounting:
                        // the cursor froze mid-gesture, every
                        // desktop click died; sway — the proof
                        // seat — tolerated the shape, so the
                        // batteries read green while the
                        // owner's desktop read dead). The real
                        // release closes the gesture and hands
                        // the whole shape to the queue.
                        self.replaying = true;
                        // night-cybergym-18: the mouse's own gesture
                        // presses in place — the pointer stood here
                        // when the button went down, and the replay's
                        // press needs no aim to land where the gesture
                        // did (the aim was the owner's micro-magnetic
                        // cursor: a tug back to the pixel, then the
                        // one-pixel grab jitter). A finger's gesture
                        // was never the pointer's: it rides the aim.
                        // A DRAG keeps the aim too (the shape the
                        // reverse-drag report validated) — the
                        // schedule decides that from the gesture's
                        // motions, not the press's origin.
                        self.replay_buffer.push(if origin == ButtonOrigin::Pointer {
                            PointerReplay::PressHere(px, py)
                        } else {
                            PointerReplay::Press(px, py)
                        });
                    }
                }
                wayland_client::WEnum::Value(wl_pointer::ButtonState::Released)
                    if self.replaying =>
                {
                    // The deferral law's closing half: the real
                    // button came up — the gesture is CLOSED and
                    // its whole recorded shape (press, the held
                    // button's motions, this closing release)
                    // hands to the player's queue in ONE atomic
                    // write. The player drains it on its next
                    // loop pass: the pass-through window lives
                    // only for that drain, and the compositor sees
                    // two sequential clicks — never the overlap
                    // that wedged its seat.
                    self.replaying = false;
                    // The closing release is the hand's own last
                    // event — the buffer holds the press and the
                    // held button's motions, the release CLOSES the
                    // gesture and rides the hand as its final event
                    // (the first deferral cut handed the recorded
                    // shape alone: the drain replayed a press with
                    // NO release after it, the pass-through window
                    // never closed, the region stood empty forever —
                    // the owner's frozen desktop and the proof
                    // battery's 0 px window row, both the same
                    // orphaned press).
                    self.replay_buffer.push(PointerReplay::Release);
                    let handed = deferred_handoff(&self.replay_buffer, true);
                    self.replay_buffer.clear();
                    self.pointer_replays.extend(handed);
                }
                _ => {}
            }
            return;
        }
        // Edit mode: the console bubble is DRAGGABLE chrome
        // (night-masterzen-3, the owner's ask) under the
        // same grab law a bubble carries. A press on it
        // starts a CONSOLE CARRY — the click-or-drag verdict
        // rides the release: an unmoved press (inside the
        // click floor) is a CLICK and opens the settings window,
        // a press that left the floor is a DRAG and parks it
        // wherever the pointer led. A press while a BUBBLE
        // carry is mid-air parks the bubble first — the drag
        // completes, the console reads the next press.
        if self.carry.is_none()
            && matches!(
                button_state,
                wayland_client::WEnum::Value(wl_pointer::ButtonState::Pressed)
            )
            && let Some((sx, sy)) = self.pointer
            && in_rect(
                sx as i32,
                sy as i32,
                (
                    self.console.0,
                    self.console.1,
                    self.style.size,
                    self.style.size,
                ),
            )
        {
            let (offset_x, offset_y) =
                grab_offset(sx as i32, sy as i32, self.console.0, self.console.1);
            self.console_carry = Some(ConsoleCarry {
                offset_x,
                offset_y,
                press_x: sx,
                press_y: sy,
                dragging: false,
            });
            // The grabbed console owns the whole output while
            // it is held mid-air — the same never-escape law
            // a carried bubble carries.
            if self.apply_input_region().is_err() {
                self.closed = true;
            }
            return;
        }
        match button_state {
            wayland_client::WEnum::Value(wl_pointer::ButtonState::Pressed) => {
                // A press while the console is mid-air
                // completes ITS stroke first (the Drop law's
                // mirror): the bubble lane reads the next
                // press, never a stacked carry.
                if self.console_carry.is_some() {
                    self.settle_console();
                    return;
                }
                let Some((sx, sy)) = self.pointer else {
                    return;
                };
                let (px, py) = (sx as i32, sy as i32);
                let size = self.style.size;
                let hit = hit_test(&self.bubbles, size, px, py);
                // night-cybergym-4, the separation law: the doors
                // never leak into each other — and the leak gate
                // lived HERE once, in the KEYS scope's
                // attach-to-selection degrade. The scope retired
                // with the edit form and no door ever assigned it;
                // the branch is cut night-depth-cleanup and the
                // pure verdict decides (its own tests ride their
                // own law). The rebind half of the law lives in the
                // player's scope gate, where it still works.
                let verdict = press_verdict(self.carry.is_some(), self.selected, hit);
                match verdict {
                    // A press while carrying parks the bubble
                    // where the pointer is and hands the
                    // settled place to the drops queue.
                    Press::Drop => self.drop_carry(),
                    // The pressed bubble is the selection: it
                    // attaches where it stands, held at the
                    // point it was pressed. The whole-output
                    // region follows at once: when the release
                    // keeps the carry, the surface must still
                    // receive whatever the compositor delivers
                    // outside the bubbles' boxes.
                    Press::Attach => {
                        if let Some(key) = hit
                            && let Some(bubble) = self.bubbles.iter().find(|b| b.key == key)
                        {
                            let (offset_x, offset_y) = grab_offset(px, py, bubble.x, bubble.y);
                            self.carry = Some(Carry {
                                key,
                                offset_x,
                                offset_y,
                            });
                            if self.apply_input_region().is_err() {
                                self.closed = true;
                            }
                            if self.repaint().is_err() {
                                self.closed = true;
                            }
                        }
                    }
                    // The selection follows the press: the
                    // bubble under the pointer, or nothing
                    // (the empty scene was pressed). The
                    // selection ring repaints only on a change.
                    Press::Select(selection) => {
                        if self.selected != selection {
                            self.selected = selection;
                            if self.repaint().is_err() {
                                self.closed = true;
                            }
                        }
                    }
                }
            }
            // The release ALWAYS settles the carry where it
            // stands (night-masterzen-2's law: the carry
            // exists only while the button is held — the
            // retired keep-attached flow was the owner's
            // tornado, see [`Carry`]). A drag parks at the
            // pointer; a click-on-selected parks where it
            // already is — the same one-line law covers both.
            // The console's carry settles the same way
            // (night-masterzen-3): a drag parks it, a click
            // opens the settings window.
            wayland_client::WEnum::Value(wl_pointer::ButtonState::Released)
                if self.carry.is_some() =>
            {
                self.drop_carry();
            }
            wayland_client::WEnum::Value(wl_pointer::ButtonState::Released)
                if self.console_carry.is_some() =>
            {
                self.settle_console();
            }
            // night-cybergym-8: the bare release the edit
            // arm swallows is exactly the release a live
            // pass-through gesture waits for (the mid-hold
            // flip's shape) — the disarm closes it.
            _ => self.disarm_replay(),
        }
    }
}
