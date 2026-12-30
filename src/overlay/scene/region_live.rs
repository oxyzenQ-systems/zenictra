// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
//! The live region laws — the current rects, the resync, the chrome change, the repaint and its skips.

use super::*;

impl SceneState {
    /// The mode's input region rects, read from the CURRENT state —
    /// the pure [`input_rects`] law over this scene's own inputs.
    /// One law, three consumers: the apply writes them, the resync
    /// compares them, the tests pin them.
    pub(super) fn current_input_rects(&self) -> Vec<(i32, i32, i32, i32)> {
        input_rects(&RegionInputs {
            edit_mode: self.edit_mode,
            bubbles: &self.bubbles,
            size: self.style.size,
            width: self.width,
            height: self.height,
            // EVERY carry owns the whole output while the button is
            // held: a dragged bubble, a dragged console and a
            // window dragged by its grip, scrolled or resized are
            // the same grab law (night-masterzen-3; the window's
            // three since night-cybercryo-2).
            carrying: self.carry.is_some()
                || self.console_carry.is_some()
                || self.window_carry.is_some()
                || self.scroll_carry.is_some()
                || self.resize_carry.is_some(),
            pass_through: self.pass_through,
            // night-cafe-3: the goodbye word's own inertness — the
            // region empties for the farewell's whole life.
            farewell: self.farewell.is_some(),
            menu_rects: &self.menu_rects_live(),
            console: self.console,
        })
    }

    /// The open window's own rects (night-cybercryo-2, the
    /// independence law's live half): the panel's rect at its live
    /// origin, the entry strip's bounds while a strip stands, and
    /// NOTHING while the menu is closed. The pointer's hit-test and
    /// the typed-input gate read the same rects.
    pub(super) fn menu_rects_live(&self) -> Vec<(i32, i32, i32, i32)> {
        match self.menu {
            MenuState::Closed => Vec::new(),
            MenuState::Window => {
                let view = self.window_view();
                let origin = self.window_pos.unwrap_or_else(|| {
                    // The measure is geometric — the panel's own frame.
                    let (frame, _, _, _) =
                        window_surface(&view, self.width, self.height, (0, 0), 0);
                    window_origin(
                        self.window_from_config,
                        self.width,
                        self.height,
                        frame.2,
                        frame.3,
                    )
                });
                let (panel, _, _, _) =
                    window_surface(&view, self.width, self.height, origin, self.window_scroll);
                vec![panel]
            }
        }
    }

    /// True while the pointer stands INSIDE the open window's own
    /// rects (night-cybercryo-2): the cursor is home, the oQs-control
    /// takes its touches and its typed keys; outside, the apps
    /// below take both.
    pub(super) fn pointer_over_menu(&self) -> bool {
        let Some((sx, sy)) = self.pointer else {
            return false;
        };
        let (px, py) = (sx as i32, sy as i32);
        self.menu_rects_live()
            .iter()
            .any(|rect| in_rect(px, py, *rect))
    }

    /// The staleness verdict (night-cybergym-10, the region resync
    /// law's decision half): true when the law's rects for the
    /// CURRENT state differ from the rects the surface last
    /// committed — a state lane moved without its reapply, and the
    /// region must follow. Pure over the record; the loop tick's
    /// resync rides this verdict.
    pub(super) fn region_stale(&self) -> bool {
        self.current_input_rects() != self.region_applied
    }

    /// The mode's input region, applied to the surface: play mode is
    /// the EMPTY region (every click falls through — the owner's
    /// first law), the edit mode is the bubbles' own boxes while
    /// nothing is carried (the desktop stays clickable — the owner's
    /// dynamic law) and the WHOLE output while one is (the carried
    /// bubble never escapes the cursor). The rects are the pure
    /// [`input_rects`] law; this half only writes them — and RECORDS
    /// what it wrote (night-cybergym-10): the resync's baseline, so
    /// a later tick can tell a fresh region from a stale one.
    pub(super) fn apply_input_region(&mut self) -> Result<(), BubbleError> {
        let rects = self.current_input_rects();
        let region = self.compositor.create_region(&self.qh, ());
        for (x, y, w, h) in &rects {
            region.add(*x, *y, *w, *h);
        }
        self.surface.set_input_region(Some(&region));
        region.destroy();
        self.surface.commit();
        self.region_applied = rects;
        Ok(())
    }

    /// Repaint after a chrome-only change (the menu's open/close).
    /// The pointer dispatch is infallible, so failures close the
    /// scene the way every other lane does.
    pub(super) fn chrome_changed(&mut self) {
        self.window_press = None;
        if self.apply_input_region().is_err() {
            self.closed = true;
        }
        if self.repaint().is_err() {
            self.closed = true;
        }
    }

    /// Render the scene and present it. Legal any time after the
    /// first configure (before it, this is a no-op — the configure
    /// handler calls back). While hidden, a repaint only refreshes
    /// the buffer — presentation stays off until `set_hidden(false)`.
    ///
    /// night-cybergym-5, the release-synced draw: the frame lands in
    /// a FREE slot (a buffer whose `wl_buffer.release` has come
    /// back, or a fresh one), the slot turns busy at the attach, and
    /// the compositor's release event frees it again — the renderer
    /// never rewrites pixels the compositor may still be reading.
    /// The single-buffer lane the drag glitch rode is gone with the
    /// same stroke: a window drag repaints into the OTHER slot while
    /// the compositor presents the last committed one, so the
    /// contents never tear mid-move.
    /// Skip the black-hole birth (night-cybergym-8): the state
    /// half — the welcome dies at once, one repaint paints the
    /// standing world. Idempotent by construction (Option::take).
    pub(super) fn skip_birth(&mut self) {
        if self.birth.take().is_some() {
            self.birth_landed = true;
            if self.repaint().is_err() {
                self.closed = true;
            }
        }
    }

    /// Begin the farewell (night-cafe-3, the owner's ask: the
    /// opening cinematic shows twice, start to turn-off): the oQs
    /// word replayed as the leaving word — armed by the turn-off
    /// row (the GUI button's lane). The goodbye owns the canvas
    /// alone: any live
    /// opening dies with the fold, the window and its form with
    /// it, the replay disarmed, the input region emptied (nothing
    /// fires while the word runs), and the scene CLOSES at the
    /// word's own bound — the tick's lane, the same cleanup the
    /// closed flag always walked. Idempotent (a second call while
    /// the word runs is silence), and a no-op on a scene already
    /// closed (there is no screen left to say goodbye on).
    pub(super) fn begin_farewell(&mut self) {
        if self.closed || self.farewell.is_some() {
            return;
        }
        self.birth = None;
        self.brand = None;
        // A turn-off that races the startup landing keeps the
        // banner honest: the world never stood, the goodbye owns
        // the story and the banner is the opening's own word.
        self.birth_landed = false;
        self.farewell = Some(std::time::Instant::now());
        self.farewell_frame = 0;
        self.window_closing = None;
        self.menu = MenuState::Closed;
        self.window_press = None;
        self.kbd_form = None;
        self.disarm_replay();
        if self.apply_input_region().is_err() {
            self.closed = true;
        }
        if self.repaint().is_err() {
            self.closed = true;
        }
    }

    /// Skip the brand flash (night-cybergym-13): any input ends the
    /// opening at once — the same law the birth rides, the
    /// interaction never waits. Idempotent.
    pub(super) fn skip_brand(&mut self) {
        if self.brand.take().is_some() {
            self.birth_landed = true;
            if self.repaint().is_err() {
                self.closed = true;
            }
        }
    }

    /// The press motion's liveness (night-cybergym-13): true while a
    /// gate key is held OR a window cell is under the pointer's
    /// press — the one clock every pressed bubble and cell rides.
    pub(super) fn motion_live(&self) -> bool {
        !self.pressed.is_empty() || self.window_press.is_some()
    }

    /// Disarm the pass-through replay (night-cybergym-8, the
    /// anti-tornado law's pointer half, sharpened by the deferral
    /// law): a mode flip or a modal that consumes a live gesture's
    /// release would leave `replaying` armed forever — every motion
    /// the cursor then delivers over the region records a stale
    /// `aim`. The deferral law makes the discard total: an OPEN
    /// gesture never rode a single synthetic event, so closing it
    /// discards the recording (nothing to lift — the virtual button
    /// never went down for a swallowed gesture, and no synthetic
    /// click fires into the modal's whole-output region the flip
    /// just armed). Idempotent (no gesture, no write).
    pub(super) fn disarm_replay(&mut self) {
        if self.replaying {
            self.replaying = false;
            self.replay_buffer.clear();
        }
    }

    /// The AMBIENT repaint (night-cafe-8, the owner's "the floating
    /// window blinks a few seconds at certain moments" - is it the
    /// cache/diff update or a bug?): the scene's own lanes were read
    /// one by one and the diff engine is not in this tree (the repaint
    /// damages the WHOLE surface; whatever cell diff runs is the
    /// compositor's), the stage cache is keyed and stable, the input
    /// region's resync commits nothing while the rects stand. The ONE
    /// lane that can show a torn frame is the slot policy's degraded
    /// reuse: four releases held by a slow or busy compositor (a loaded
    /// morning, a game's exclusive frame) and the cursor's BUSY slot
    /// is redrawn under its reader. The interactive frame keeps that
    /// last resort (a drag must land); the ambient lane - the rim's
    /// crests, nothing else rides this - refuses it: no free slot, no
    /// frame this beat (the crest's clock walks the wall and resumes
    /// where it should). `Ok` either way: a skipped beat is the
    /// design, not a failure.
    pub(super) fn repaint_ambient(&mut self) -> Result<(), BubbleError> {
        if !self.configured || self.closed || self.hidden {
            return Ok(());
        }
        let busy: Vec<bool> = self.slots.iter().map(|slot| slot.busy).collect();
        if ambient_slot(&busy, MAX_BUFFER_SLOTS).is_none() {
            return Ok(());
        }
        self.repaint()
    }

    pub(super) fn repaint(&mut self) -> Result<(), BubbleError> {
        if !self.configured || self.closed || self.hidden {
            return Ok(());
        }
        self.ensure_slots()?;
        let slot_index = self.acquire_slot()?;
        // The window's live origin resolves BEFORE the mapping
        // borrow (the measure may cache — a &mut self step).
        let window_origin = if self.menu == MenuState::Window {
            self.window_origin_live()
        } else {
            (0, 0)
        };
        let buffer = self.slots[slot_index].buffer.clone();
        self.slots[slot_index].busy = true;
        {
            let mapping = &self.slots[slot_index].mapping;
            let len = mapping.len;
            // SAFETY: the mapping covers exactly `len` bytes (mmap'd
            // and ftruncate'd to that size); this call is on the only
            // thread that touches it, and the busy flag above keeps
            // the compositor's read and this write off the same slot.
            let pixels =
                unsafe { core::slice::from_raw_parts_mut(mapping.ptr as *mut u32, len / 4) };
            // The transparent reset first: bubbles vanish when they
            // move (a carry must not smear).
            pixels.fill(0x00_00_00_00);
            let pressed: Vec<crate::keys::Key> = self.pressed.iter().copied().collect();
            let carried = self.carry.map(|c| c.key);
            // The chrome view: the console's live place, the
            // strip's live buffer, and the window's complete view
            // (the render seam carries what the surfaces paint —
            // nothing more).
            let chrome = Chrome {
                console: self.console,
                birth: self.birth.map(|start| start.elapsed().as_millis() as u64),
                window_closing_ms: self
                    .window_closing
                    .map(|start| start.elapsed().as_millis() as u64),
                // The goodbye's own clock (night-cafe-3): the
                // farewell's live elapsed — the word the paint
                // reads while the goodbye runs.
                farewell: self
                    .farewell
                    .map(|start| start.elapsed().as_millis() as u64),
                // The opening clock (night-cybergym-13): the brand
                // flash's live elapsed, the press motion and its own
                // phase — what the pure paint reads.
                brand: self.brand.map(|start| start.elapsed().as_millis() as u64),
                // night-cybercryo-21: the laser-led opening rides the
                // same brand clock with the beam painted before the
                // word — the enum names which shape the clock serves.
                brand_laser: self.settings.opening == crate::settings::AdcOpening::OQsLaser,
                motion: self.settings.motion,
                motion_ms: self.motion_us / 1_000,
                rim_ms: self.rim_us / 1_000,
                // night-cybermaster-4: the see-saw's attitude, read
                // once per frame for the backdrop's paint.
                horizon: self.horizon.frame(),
                window_blank: self.window_blank,
                window_origin,
                window_scroll: self.window_scroll,
                window_press: self.window_press.clone(),
                // night-cafe-5: the hover's own identity.
                window_hover: self.window_hover.clone(),
                // The window's own view: Some only while it stands
                // open — the live values the labels and cells paint,
                // rebuilt every frame so a click answers on the very
                // next paint (the realtime law).
                window: (self.menu == MenuState::Window).then(|| WindowView {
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
                }),
            };
            render_scene(
                pixels,
                self.width,
                self.height,
                &self.bubbles,
                &pressed,
                carried,
                self.selected,
                &chrome,
                &self.style,
            );
        }
        self.surface.attach(Some(&buffer), 0, 0);
        self.surface.damage_buffer(0, 0, self.width, self.height);
        self.surface.commit();
        Ok(())
    }
}
