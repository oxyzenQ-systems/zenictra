// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
//! The Scene handle the player drives, first half — connect, the edit lane's toggles, the typed-input gate, the clocks.

use super::*;

/// The owner's grab law (night-masterclass-2, retired in half by
/// night-masterzen-2): a bubble is carried with a GRAB OFFSET, under
/// the pointer's implicit grab. Press a bubble to select it (the
/// green ring); press the selected bubble and it attaches where it
/// stands — the pointer holds it at the point it was pressed, no
/// jump — and every motion while the button is down moves it (the
/// Wayland implicit grab: a compositor delivers every motion to the
/// surface that saw the press, on every compositor). THE RELEASE
/// ALWAYS SETTLES IT WHERE IT STANDS: the carry exists ONLY while
/// the button is held, never past it. The retired half — release
/// without moving kept the carry attached to a free cursor — was
/// the owner's tornado: with no button held, the bubble "followed
/// the free cursor" through ungrabbed motion delivery (the
/// compositor's choice, and the owner's KWin never honored it),
/// the whole-output input region swallowed every click, and the
/// per-motion surface commits thrashed the overlay until
/// `zenictra off` was the only way out. The double-click flow the
/// attach-without-hold served is retired with it; the console
/// bubble (night-masterzen-2) is the edit/save lane now. A press
/// while carrying still parks it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Carry {
    /// The carried bubble's key.
    pub(super) key: crate::keys::Key,
    /// The grab offset, X (pointer minus the bubble's top-left).
    pub(super) offset_x: i32,
    /// The grab offset, Y.
    pub(super) offset_y: i32,
}

/// The scene handle: the connection, the event queue, and the state
/// in one owned object. The player drives it beside the ring-buffer
/// poll (the socket fd and the read lane are exposed for exactly
/// that); the spike drives it standalone.
pub struct Scene {
    pub(super) conn: Connection,
    pub(super) queue: EventQueue<SceneState>,
    pub(super) state: SceneState,
}

impl Scene {
    /// Connect, build the layer surface over the WHOLE output, and
    /// place every configured bubble. Returns once the first
    /// configure was acked and the bubbles are on screen.
    pub fn connect(
        config: &Config,
        settings: &crate::settings::Settings,
    ) -> Result<Self, BubbleError> {
        let conn =
            Connection::connect_to_env().map_err(|e| BubbleError::NoCompositor(e.to_string()))?;
        let (globals, queue) = registry_queue_init::<SceneState>(&conn)
            .map_err(|e| BubbleError::NoCompositor(e.to_string()))?;

        // ONE queue (the bubble lane's lesson: a second, never-
        // dispatched queue starves the configure).
        let qh = queue.handle();
        let mut scene = Self {
            queue,
            state: SceneState::new(&globals, &qh, config, settings)?,
            conn,
        };
        scene
            .queue
            .roundtrip(&mut scene.state)
            .map_err(|e| BubbleError::Disconnected(e.to_string()))?;
        // The bubbles render on the first configure; the roundtrip
        // above has dispatched it. One explicit repaint keeps the
        // contract (an already-painted scene repaints identical
        // pixels — harmless).
        scene.state.repaint()?;
        scene
            .conn
            .flush()
            .map_err(|e| BubbleError::Disconnected(e.to_string()))?;
        Ok(scene)
    }

    /// The oQs-ZADC dirty lane: the settings changed since the last
    /// persist — the player saves (hash + verify) and re-arms; None
    /// when nothing changed.
    pub fn take_adc_change(&mut self) -> Option<crate::settings::Settings> {
        if self.state.adc_dirty {
            self.state.adc_dirty = false;
            Some(self.state.settings.clone())
        } else {
            None
        }
    }

    /// The live oQs-ZADC engine profile (the player's spin law).
    pub fn adc_engine(&self) -> crate::settings::AdcEngine {
        self.state.settings.engine
    }

    /// The LIVE bubble size, pixels (night-cybermaster-6, the desync
    /// fix): the touch center must land at the center of the bubble
    /// the SCENE renders — the size row changes `settings.size_px`
    /// realtime, and the touch lane reading a stale mirror (the
    /// retired [global] trio's boot-time copy) landed the press off
    /// the rendered center by half the difference for the rest of
    /// the session. One source of truth: the settings, read live.
    pub fn adc_size_px(&self) -> i32 {
        self.state.settings.size_px
    }

    /// The live oQs-ZADC settings, snapshotted for the ONE writer
    /// (night-cybergym-3): the player's persist lanes write the
    /// whole estate — the bubbles AND the settings — so a drag-save
    /// and a sheet change land in the same sealed file, never two.
    pub fn settings_snapshot(&self) -> crate::settings::Settings {
        self.state.settings.clone()
    }

    /// The output width the compositor configured (the aim domain's
    /// X ceiling for the injection lane).
    pub fn width(&self) -> i32 {
        self.state.width
    }

    /// The output height (the aim domain's Y ceiling).
    pub fn height(&self) -> i32 {
        self.state.height
    }

    /// The display's own refresh, Hz (night-caffeine-3, the adaptive
    /// frame law's source): the bound wl_output's CURRENT mode,
    /// rounded up to the whole-Hz grid (59.997 reads 60). 0 when the
    /// compositor never named a mode — the headless sessions and the
    /// tests — the fallback pace rides there.
    pub fn display_hz(&self) -> u32 {
        self.state.display_refresh_mhz.div_ceil(1000)
    }

    /// How many bubbles the scene carries (the overlay spike's
    /// startup report).
    pub fn bubble_count(&self) -> usize {
        self.state.bubbles.len()
    }

    /// The Wayland session's own facts, cut from the connection the
    /// scene actually bound (night-cybergym-10's verbose banner): the
    /// negotiated compositor and layer-shell interface versions —
    /// read straight off the bound proxies, the truth the session
    /// runs, never a guess or a hardcoded label. The banner prints
    /// them beside the socket name.
    pub fn wayland_facts(&self) -> (u32, u32) {
        (self.state.compositor.version(), self.state.layer.version())
    }

    /// Flip the edit mode: the input region swaps between empty
    /// (play: every click falls through) and the bubbles' own boxes
    /// (edit: the bubbles attach and carry, the rest of the desktop
    /// stays clickable). The ring brightens while the mode is up. A
    /// mid-carry flip parks the carried bubble where it stands (the
    /// drop is already persisted by then — the player's edit-exit
    /// lane calls this on the way OUT of edit mode only).
    pub fn set_edit(&mut self, edit: bool) -> Result<(), BubbleError> {
        if self.state.closed {
            return Err(BubbleError::Closed);
        }
        if self.state.edit_mode == edit {
            return Ok(());
        }
        // night-cybergym-8: the edit gesture ends the welcome — the
        // owner who acts mid-birth never waits the sequence out —
        // and disarms any live pass-through replay: the mid-hold
        // flip is the primary swallow (the release arrives while
        // edit_mode stands, the play-mode arm that would answer it
        // never runs), and a left-armed `replaying` after the flip
        // queues every later motion as a stale aim — the magnetic
        // drag class the owner reported live.
        self.state.skip_birth();
        self.state.skip_brand();
        self.state.disarm_replay();
        self.state.edit_mode = edit;
        // A mode flip closes the settings window (night-masterzen-2):
        // the window asked for the flip, its job is done — and the
        // window's press state resolves with it (a mid-press cell
        // never leaks into the next open), the edit form with it
        // (a typed buffer never leaks into a closed window).
        self.state.menu = MenuState::Closed;
        self.state.window_press = None;
        self.state.kbd_form = None;
        // The flag lives TWICE by design - once in the state (the
        // input region and the resize path), once in the style
        // snapshot the pure renderer reads for the ring color - and
        // the FIRST M2 push wired only the state half: the markers
        // printed, the input region flipped, and the ring never
        // brightened (the window battery's edit-flip row caught it
        // live; the pure tests could not, they set the style field by
        // hand). One setter, both flags, always.
        self.state.style.edit_mode = edit;
        self.state.apply_input_region()?;
        self.state.repaint()?;
        self.conn
            .flush()
            .map_err(|e| BubbleError::Disconnected(e.to_string()))
    }

    /// The region resync (night-cybergym-10, the owner's live bug:
    /// "after an edit ... why can't my cursor touch anything while
    /// my bubbles can still be touched and clicked" —
    /// the desktop dead while the bubbles answered, the same shape
    /// as the one-way ratchet the input law's doc already records
    /// from an earlier live trip). The Wayland input region is a
    /// property with NO read back: every mode lane must reapply it
    /// after the state it reads moves, and the one lane that ever
    /// forgets holds a stale shape on the surface forever — the
    /// whole-output grab where the play lane's click-through should
    /// stand, the desktop unreachable while the bubbles (sitting ON
    /// the overlay) keep working. The heal: every loop tick the
    /// player's drain calls this, the law's rects re-derive from the
    /// CURRENT state and compare against what the surface last
    /// committed — equal means fresh (zero Wayland traffic, zero
    /// cost, a healthy gesture never disturbed); a difference means
    /// a lane missed its reapply (or its commit never flushed past
    /// an idle compositor) and the region reasserts NOW, one flush
    /// behind it. Returns true when a heal ran — the caller may
    /// count it; silence is the healthy tick's own answer.
    ///
    /// Gated to the live surface: before the first configure the
    /// canvas has no size and the setup's EMPTY region IS the law
    /// (the first configure applies the real shape); after a close
    /// the scene is gone. A failed heal closes the scene the way
    /// every lane's failure does.
    pub fn resync_region(&mut self) -> bool {
        if self.state.closed || !self.state.configured {
            return false;
        }
        if !self.state.region_stale() {
            return false;
        }
        if self.state.apply_input_region().is_err() || self.flush().is_err() {
            self.state.closed = true;
            return false;
        }
        true
    }

    /// Press feedback: the bubble brightens while its key is down
    /// (both modes; the press rides the whole hold). The key is any
    /// domain key (night-cybergym-3: a letter, a digit, a symbol, or
    /// an arrow).
    pub fn set_pressed(&mut self, key: crate::keys::Key, down: bool) -> Result<(), BubbleError> {
        if self.state.closed {
            return Err(BubbleError::Closed);
        }
        // night-cybergym-8: a gate key's own press ends the welcome —
        // the finger that acts mid-birth sees the standing world.
        if down {
            self.state.skip_birth();
            self.state.skip_brand();
        }
        let changed = if down {
            self.state.pressed.insert(key)
        } else {
            self.state.pressed.remove(&key)
        };
        if !changed {
            return Ok(());
        }
        self.state.repaint()?;
        self.conn
            .flush()
            .map_err(|e| BubbleError::Disconnected(e.to_string()))
    }

    /// The bubble the rebind lane targets: the carried bubble when one
    /// is attached (rebind mid-carry), else the selection (the last
    /// bubble pressed in the edit mode — it stands until another
    /// bubble is pressed, the empty scene is pressed, or the mode
    /// ends; there is no clock on it), else none (the rebind lane is
    /// silent until the owner selects).
    pub fn selected_key(&self) -> Option<crate::keys::Key> {
        if let Some(carry) = self.state.carry {
            return Some(carry.key);
        }
        self.state.selected
    }

    /// Take the edit gesture's verdict (night-masterzen-1): true
    /// exactly once when three right-presses landed inside the
    /// gesture window. The player's loop top drains it and runs the
    /// mode toggle — the scene never flips the mode itself.
    pub fn take_edit_toggle(&mut self) -> bool {
        std::mem::take(&mut self.state.edit_toggle_pending)
    }

    /// Take the scope the NEXT edit-mode entry carries
    /// (night-cybergym-4, the separation law): the door's own ask —
    /// Full from the desktop gesture, Float from
    /// setup-float-position. The player's entering flip drains it;
    /// the default stands for every door that never names one.
    pub fn take_edit_scope_next(&mut self) -> EditScope {
        std::mem::replace(&mut self.state.edit_scope_next, EditScope::Float)
    }

    /// True while the window's own keyboard form stands and the
    /// window holds it (night-cybercryo-2): every domain key the
    /// player observes routes into the lane's buffer while this
    /// answers true — the inject and rebind lanes stand down for
    /// the typing.
    pub fn kbd_input_armed(&self) -> bool {
        // night-cybercryo-2: the keyboard feeds the form only while
        // the cursor stands inside the window — outside, the apps
        // below own the keys (the independence law).
        self.state.menu == MenuState::Window
            && self.state.kbd_form.is_some()
            && self.state.pointer_over_menu()
    }

    /// One typed domain key into the keyboard's lane buffer
    /// (night-cybercryo-2) — see [`SceneState::kbd_input_press`]
    /// for the law. Repaints (the field's word carries the live
    /// buffer, the debug indicator follows live).
    pub fn kbd_input_press(&mut self, key: crate::keys::Key) -> Result<(), BubbleError> {
        self.state.kbd_input_press(key);
        if self.state.closed {
            return Err(BubbleError::Closed);
        }
        if self.state.repaint().is_err() {
            self.state.closed = true;
            return Err(BubbleError::Disconnected(
                "the scene repaint after the typed key failed".to_string(),
            ));
        }
        Ok(())
    }

    /// The scene's next wake, whole milliseconds — the earliest
    /// clock that needs the loop again (night-cybergym-8 unified
    /// the two): the edit form's blink cadence while a refusal
    /// stands, the black-hole birth's next frame while the welcome
    /// runs, the brand flash's own ramp (night-cybergym-13), the
    /// window's close fade, and the press motion's loop while a key
    /// or a cell is held — None while none lives. The player's poll
    /// rides the answer as its timeout so neither the blip nor any
    /// animation ever depends on the compositor speaking. The
    /// animation paces are ADAPTIVE (night-caffeine-3): the display's
    /// own frame interval from the bound wl_output's mode — 120 Hz
    /// rides 8 ms, 240 Hz rides 4 — with the birth keeping its
    /// deliberate 30-fps cap and the compositor-silent sessions the
    /// 16 ms fallback (zero drift where no number exists).
    pub fn wake_ms(&self) -> Option<u64> {
        let frame = self.state.frame_ms();
        let birth_pace = BIRTH_FRAME_MS.max(frame);
        let edit = self
            .state
            .kbd_form
            .as_ref()
            .and_then(|form| form.refusal.as_ref().map(|_| EDIT_BLINK_MS));
        let birth = self.state.birth.map(|_| birth_pace);
        let brand = self.state.brand.map(|_| frame);
        // The farewell (night-cafe-3): the goodbye word's own frame
        // pace while it runs — the loop wakes for every frame of the
        // leaving word, never waiting on the compositor to speak.
        let farewell = self.state.farewell.map(|_| frame);
        // The window's close fade (night-cybergym-12): the ramp's own
        // frame pace while it runs.
        let window_fade = self.state.window_closing.map(|_| frame);
        // The press motion (night-cybergym-13): while a key or a
        // window cell is held, the motion loops at the frame pace.
        let motion = self.state.motion_live().then_some(frame);
        // The window border's crest (night-cafe-1): its own slow tick
        // while the window stands open - the slowest clock the loop
        // owns, and nothing at all while the window is closed.
        let rim = (self.state.menu == MenuState::Window).then_some(RIM_TICK_MS);
        [edit, birth, brand, farewell, window_fade, motion, rim]
            .into_iter()
            .flatten()
            .min()
    }

    /// The clocks' tick (night-cybercryo-2's keyboard form; night-
    /// cybergym-8's black-hole birth; night-cybergym-13's brand flash
    /// and press motion): the form's blink, the birth's own 30-fps
    /// cap (the display's own interval when the display is SLOWER —
    /// night-caffeine-3's adaptive law), the brand's ramp, and the
    /// motion's loop while a key or a cell is held. Cheap when
    /// nothing lives. Every lane's frame flushes (the birth's own
    /// flush law — a tick that commits without one paints into the
    /// out-buffer forever on an idle compositor).
    pub fn tick(&mut self) {
        self.state.tick_kbd_form();
        let frame = self.state.frame_ms();
        let birth_pace = BIRTH_FRAME_MS.max(frame);
        // night-cafe-4, the wall-clock law: the accumulator clocks
        // (the rim, the press motion) advance by the REAL time
        // since the last pass — measured in MICROSECONDS, because a
        // drag or a scroll wakes the loop at pointer-event speed
        // and the old per-pass `+=` raced the rim's crest (its
        // phase teleporting around the border through every
        // interaction — the owner's "micro blink") and the held
        // motion with it. Whatever the loop's cadence, the clocks
        // now walk at wall speed.
        let now = std::time::Instant::now();
        let dt_us = now
            .duration_since(self.state.clock_mark)
            .as_micros()
            .min(u128::from(u64::MAX)) as u64;
        self.state.clock_mark = now;
        if let Some(start) = self.state.birth {
            let elapsed = start.elapsed().as_millis() as u64;
            let total = birth_total_ms(self.state.bubbles.len());
            let painted = if elapsed >= total {
                // The sequence is over: the world stands (and the
                // landing flag tells the player's banner).
                self.state.birth = None;
                self.state.birth_landed = true;
                self.state.repaint()
            } else if elapsed / birth_pace > self.state.birth_frame {
                self.state.birth_frame = elapsed / birth_pace;
                self.state.repaint()
            } else {
                Ok(())
            };
            // The flush law (the CI proof battery's catch): the
            // backend buffers every request until an explicit
            // flush — a tick that commits without one paints into
            // the out-buffer forever on an idle compositor (no
            // event ever wakes read_socket's own flush), the frames
            // never reach the surface, and the world never stands.
            // The birth's frames flush here, every one.
            if painted.is_err() || self.flush().is_err() {
                self.state.closed = true;
            }
        }
        // The brand flash (night-cybergym-13): every frame of the
        // ramp repaints the word at its eased alpha; at the bound the
        // word clears itself, the world stands, and the landing flag
        // tells the player's banner — the bubbles paint on the very
        // next frame.
        if let Some(start) = self.state.brand {
            let elapsed = start.elapsed().as_millis() as u64;
            // night-cybercryo-21: the laser-led opening's end boundary
            // is the drop plus the word's own timeline.
            let total = brand_total_ms(
                self.state.settings.opening == crate::settings::AdcOpening::OQsLaser,
            );
            let painted = if elapsed >= total {
                self.state.brand = None;
                self.state.birth_landed = true;
                self.state.repaint()
            } else if elapsed / frame > self.state.brand_frame {
                self.state.brand_frame = elapsed / frame;
                self.state.repaint()
            } else {
                Ok(())
            };
            // The flush law rides here too — a word that never
            // flushes is a word the screen never sees.
            if painted.is_err() || self.flush().is_err() {
                self.state.closed = true;
            }
        }
        // The farewell (night-cafe-3, the owner's ask: the opening
        // cinematic shows twice, start to turn-off): every frame of
        // the goodbye repaints the word at its eased alpha; at the
        // bound the scene CLOSES — the turn-off's own cleanup lane,
        // the same closed flag the compositor-gone path walks (no
        // final repaint: the surface is about to die, the word's
        // last flushed frame is the desktop's goodbye).
        if let Some(start) = self.state.farewell {
            let elapsed = start.elapsed().as_millis() as u64;
            // The goodbye is the PLAIN oQs word (never the laser-led
            // variant): the total is the brand flash's own bound.
            let painted = if elapsed >= brand_total_ms(false) {
                self.state.farewell = None;
                self.state.closed = true;
                Ok(())
            } else if elapsed / frame > self.state.farewell_frame {
                self.state.farewell_frame = elapsed / frame;
                self.state.repaint()
            } else {
                Ok(())
            };
            if painted.is_err() || self.flush().is_err() {
                self.state.closed = true;
            }
        }
        // The window's close fade (night-cybergym-12): every frame of
        // the ramp repaints the panel at its eased alpha; at the bound
        // the menu folds and the frame clears the window's own press
        // and form state with it (the action's own tail law, carried
        // to the clock lane — the menu stayed Window through the ramp
        // so the tail never saw the fold).
        let window_painted = if let Some(start) = self.state.window_closing {
            if start.elapsed().as_millis() as u64 >= WINDOW_FADE_MS {
                self.state.window_closing = None;
                self.state.menu = MenuState::Closed;
                self.state.window_press = None;
                self.state.kbd_form = None;
            }
            self.state.repaint().is_ok()
        } else {
            false
        };
        // The press motion (night-cybergym-13): while a key or a
        // window cell is held the phase advances with the frames and
        // every frame repaints the pressed ink; the release lands
        // home on the very next frame.
        let motion_painted = if self.state.motion_live() {
            self.state.motion_us = self.state.motion_us.saturating_add(dt_us);
            // The pace gate: one repaint per FRAME of measured
            // motion — a loop woken faster than the display never
            // repaints faster than the motion's own design.
            let step = self.state.motion_us / (frame.max(1) * 1_000);
            if step > self.state.motion_step {
                self.state.motion_step = step;
                self.state.repaint().is_ok()
            } else {
                false
            }
        } else {
            false
        };
        // adaptive-oQs-v7's own tick (night-cafe-9, the owner's
        // method): the confirm and the release lag ride the scene's
        // clock — one state-machine step per pass, the verdict the
        // rim's arm reads below. The drag's paints and the park are
        // untouched: the freeze takes the effects, not the move.
        self.state.window_freeze_tick();
        // The window border's crests (night-cafe-1): the phase steps on
        // the slow tick and the frame repaints; the compositor's diff
        // finds the rim's moved cells alone to upload. The repaint is
        // the AMBIENT one (night-cafe-8): a beat every slot is busy is
        // a beat skipped, never a frame torn into a buffer the
        // compositor still reads. adaptive-oQs-v7 (night-cafe-9): the
        // frozen drag stands the whole lane down — the clock stops
        // (the crest holds its place) and the beats stop (the move's
        // paced paints carry the drag alone, the 31-a-second overlap
        // gone for the frozen window's whole life).
        let rim_painted = if self.state.menu == MenuState::Window && !self.state.window_frozen {
            self.state.rim_us = self.state.rim_us.saturating_add(dt_us);
            // night-cybermaster-4: the blackhole's see-saw rides this
            // same clock - the frozen drag stands it down with the
            // rim (the lever holds mid-swing) and the drag's paced
            // paints copy the frozen attitude's cached stage.
            self.state.horizon.tick(dt_us as f64 / 1_000_000.0);
            // The tick gate: one repaint per RIM_TICK_MS of measured
            // time — the crests' own designed cadence, never the
            // loop's (a drag at 1000 Hz paid 1000 full frame builds
            // a second here before the gate; now it pays 31, the diff
            // engine uploading the crests' moved cells alone).
            let step = self.state.rim_us / (RIM_TICK_MS * 1_000);
            if step > self.state.rim_step {
                self.state.rim_step = step;
                self.state.repaint_ambient().is_ok()
            } else {
                false
            }
        } else {
            false
        };
        if (window_painted || motion_painted || rim_painted) && self.flush().is_err() {
            self.state.closed = true;
        }
    }

    /// Take the welcome's landing flag (night-cybergym-8): true
    /// exactly once, when the opening ends — by its own clock or by
    /// a skip (any input lands the world at once), and for every
    /// ambient opening (night-cybergym-11) with the very first
    /// frame. The player drains it into the landing banner the
    /// measuring batteries wait for — the line is the OPENING's own
    /// words (the birth keeps its historical line, every ambient
    /// mode names itself), always ending in "the world stands".
    pub fn take_birth_landed(&mut self) -> Option<&'static str> {
        if std::mem::take(&mut self.state.birth_landed) {
            Some(self.state.settings.opening.landing_line())
        } else {
            None
        }
    }

    /// Take the edit form's verbose notices (night-cybergym-7):
    /// the bind confirmations and the refusal words the player's
    /// terminal prints — the honest lane beside the blink.
    pub fn take_edit_notices(&mut self) -> Vec<String> {
        std::mem::take(&mut self.state.edit_notices)
    }
}
