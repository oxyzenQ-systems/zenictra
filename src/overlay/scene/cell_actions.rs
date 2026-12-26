// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
//! The set-master's cell dispatcher — one arm per SheetAction, the decision lane of every button.

use super::*;

impl SceneState {
    /// The oxyzenQ-77ADC window's cell actions (night-masterzen-3): every
    /// click mutates the live state REALTIME — the row's own label
    /// carries the live value ("size: 56", "engine: adaptive"), the
    /// [active] mark moves to the clicked option, and the window
    /// stays open across its own cells (the realtime tuning law the
    /// sheet already carried). The input region follows a size that
    /// moved hit boxes, and the dirty flags hand the persists (hash
    /// + verify + the config write) to the player's loop.
    pub(super) fn window_cell_action(&mut self, action: SheetAction) {
        // A closing panel is deaf (night-cybergym-12): the close fade
        // owns the window until it folds — a second press on a cell
        // mid-ramp neither re-arms the fade nor fires a stale action.
        if self.window_closing.is_some() {
            return;
        }
        let before = self.settings.clone();
        // The form's own one-intent law (night-cybergym-7): every
        // action OUTSIDE the form resolves it — a click IS the
        // intent marker, and the form's own three cells are the
        // only ones that keep it standing.
        if !matches!(
            action,
            SheetAction::FocusEditNo | SheetAction::FocusEditKey | SheetAction::ConfirmEdit
        ) {
            self.edit_form = None;
        }
        match action {
            // The float door (night-cybergym-4, the separation law
            // carried on half-width): the same enter-toggle, the
            // FLOAT scope — the drag lane, the rebind lane quiet.
            // The keys door retired with the manager
            // (night-cybergym-5): the edit-key rows are the keys
            // lane, a row's arm the explicit intent.
            SheetAction::SetupFloat => {
                self.edit_toggle_pending = true;
                self.edit_scope_next = EditScope::Float;
                self.menu = MenuState::Closed;
            }
            // The edit form's field focuses (night-cybergym-7, the
            // owner's redesign): a click on a field IS the focus —
            // the keyboard feeds it from the next stroke. The form
            // is ONE state: the buffers and any standing refusal
            // carry across the switch (switching fields is not a
            // new answer).
            SheetAction::FocusEditNo => {
                self.edit_form = Some(EditForm::focus(EditField::No, self.edit_form.take()));
            }
            SheetAction::FocusEditKey => {
                self.edit_form = Some(EditForm::focus(EditField::Key, self.edit_form.take()));
            }
            // The confirm button (night-cybergym-7, the owner's
            // ask: "confirm perubahan realtime tanpa wait jeda 3
            // detik seperti versi old"): the judge runs on the
            // CLICK. A bind lands live (the form resolves, the
            // blink gone); the target's own key resolves clean
            // too (the correct input that was already correct);
            // every refusal stands as its own color on its own
            // field — RED the invalid input, YELLOW the taken key
            // — the blip riding until a correct confirm clears
            // it, the same word queued for the verbose lane.
            SheetAction::ConfirmEdit => {
                let Some(form) = self.edit_form.clone() else {
                    return;
                };
                let bubble_keys: Vec<crate::keys::Key> =
                    self.bubbles.iter().map(|b| b.key).collect();
                match edit_confirm_judge(&form.no_buffer, &form.key_buffer, &bubble_keys) {
                    ConfirmVerdict::Bind { no, to } => {
                        let from = bubble_keys[no - 1];
                        self.rebind_bubble_live(from, to);
                        self.edit_notices
                            .push(format!("bubble no. {no} is now bound to '{to}'"));
                        // The form resolves with the bind: the field's
                        // word resets to its placeholder, the blink is
                        // gone (the correct input landed).
                        self.edit_form = None;
                    }
                    ConfirmVerdict::SameKey(word) => {
                        self.edit_notices.push(word);
                        // Already correct — nothing changes, the
                        // blink clears all the same.
                        self.edit_form = None;
                    }
                    ConfirmVerdict::BadNumber(word) => {
                        self.edit_notices.push(word.clone());
                        // The blip stands on the number field — the
                        // buffers stay (the eye reads what it
                        // typed) until a correct confirm resolves.
                        self.edit_form = Some(EditForm {
                            focus: form.focus,
                            no_buffer: form.no_buffer,
                            key_buffer: form.key_buffer,
                            refusal: Some(EditRefusal {
                                field: EditField::No,
                                blink: EditBlink::Red,
                                word,
                            }),
                            blink_on: true,
                            blink_last_flip: std::time::Instant::now(),
                        });
                    }
                    ConfirmVerdict::InvalidKey(word) => {
                        self.edit_notices.push(word.clone());
                        // The red blip on the key field.
                        self.edit_form = Some(EditForm {
                            focus: form.focus,
                            no_buffer: form.no_buffer,
                            key_buffer: form.key_buffer,
                            refusal: Some(EditRefusal {
                                field: EditField::Key,
                                blink: EditBlink::Red,
                                word,
                            }),
                            blink_on: true,
                            blink_last_flip: std::time::Instant::now(),
                        });
                    }
                    ConfirmVerdict::Collision(word) => {
                        self.edit_notices.push(word.clone());
                        // The yellow blip — the taken key's own color.
                        self.edit_form = Some(EditForm {
                            focus: form.focus,
                            no_buffer: form.no_buffer,
                            key_buffer: form.key_buffer,
                            refusal: Some(EditRefusal {
                                field: EditField::Key,
                                blink: EditBlink::Yellow,
                                word,
                            }),
                            blink_on: true,
                            blink_last_flip: std::time::Instant::now(),
                        });
                    }
                }
            }
            // The add lane: the next free key of the 50-key domain
            // (a letter, then a digit, then a symbol, then an arrow),
            // the key's own default inject (an arrow key spawns the
            // arrow button), the spawn cascade (the center, past
            // collisions, clamped — the same craft the player's
            // spawn lane rides). The 50-key law and the free-key law
            // name their own refusals by doing nothing (the dim law
            // paints them before the click ever lands).
            SheetAction::AddBubble => {
                if self.bubbles.len() < crate::config::MAX_BUBBLES
                    && let Some(key) = next_free_key(&self.bubbles)
                {
                    let (x, y) =
                        spawn_position(&self.bubbles, self.width, self.height, self.style.size);
                    self.bubbles.push(crate::config::Bubble {
                        key,
                        x,
                        y,
                        inject: crate::config::default_inject_for(key),
                    });
                    self.layout_edit = Some(self.bubbles.clone());
                }
            }
            // The del lane: the layout's LAST bubble leaves —
            // deterministic, the counter row names the count the
            // minus walks down. The form keeps its own state (its
            // number is judged at the confirm against whatever
            // the layout then holds — an out-of-range number
            // refuses there, honestly).
            SheetAction::DelBubble => {
                if let Some(bubble) = self.bubbles.pop() {
                    self.pressed.remove(&bubble.key);
                    if self.selected == Some(bubble.key) {
                        self.selected = None;
                    }
                    if self.carry.as_ref().is_some_and(|c| c.key == bubble.key) {
                        self.carry = None;
                    }
                    self.layout_edit = Some(self.bubbles.clone());
                }
            }
            // The save row: settle the edit mode (the same toggle,
            // the save direction), queue the whole live layout's
            // config write, and mark the settings dirty — the owner's
            // "save current setup", everything at once. The window
            // RESOLVES with the save (the old save pill's own law:
            // the settle returns the desktop, the panel folds).
            SheetAction::SaveSetup => {
                if self.edit_mode {
                    self.edit_toggle_pending = true;
                }
                self.layout_edit = Some(self.bubbles.clone());
                self.adc_dirty = true;
                self.menu = MenuState::Closed;
            }
            // A session pill: load its layout (the same lane the old
            // browser's click rode — the bubbles swap live, the
            // selection and carries clear, the player's config write
            // follows) and the name becomes the active one.
            // night-cybergym-11, the advanced look lanes: a session
            // that carries the theme, the style, the engine, or the
            // opening applies them REALTIME — the same laws their
            // own rows ride (the tuning law); a LEGACY session
            // (None lanes) keeps the live values, nothing forced.
            SheetAction::LoadSession(name) => {
                if let Some(session) = self
                    .settings
                    .sessions
                    .iter()
                    .find(|s| s.name == name)
                    .cloned()
                {
                    if let Some(theme) = session.theme {
                        let (start, end) = theme.pair();
                        self.settings.theme = theme;
                        self.settings.color = start;
                        self.style.gradient_start = start;
                        self.style.gradient_end = end;
                    }
                    if let Some(style) = session.style {
                        self.settings.style = style;
                        self.style.shape = style;
                    }
                    if let Some(engine) = session.engine {
                        self.settings.engine = engine;
                        crate::inject::set_spin_tail_ns(engine.spin_us() * 1_000);
                    }
                    if let Some(opening) = session.opening {
                        self.settings.opening = opening;
                    }
                    if let Some(motion) = session.motion {
                        self.settings.motion = motion;
                    }
                    self.bubbles = session.layout;
                    self.selected = None;
                    self.carry = None;
                    self.pressed.clear();
                    self.loaded_layout = Some(self.bubbles.clone());
                    self.loaded_name = Some(name.clone());
                    self.active_session = Some(name);
                }
            }
            // The add-session row: the name entry strip opens (its
            // own modal surface — the commit saves the LIVE layout
            // under the typed name, the window returns).
            SheetAction::AddSession => {
                self.menu = MenuState::NameEntry;
                self.entry = Some(EntryState::new(EntryKind::Name));
            }
            // The del-session row: the ACTIVE named session leaves
            // (the pill that wore [active]); an empty list is legal —
            // the live setup needs no name.
            SheetAction::DelSession => {
                if let Some(name) = self.active_session.clone() {
                    self.settings.sessions.retain(|s| s.name != name);
                    self.active_session = None;
                }
            }
            SheetAction::SetStyle(style) => {
                self.settings.style = style;
                self.style.shape = style;
            }
            SheetAction::SizeStep(step) => {
                self.settings.size_px = (self.settings.size_px + step).clamp(12, 64);
                self.style.size = self.settings.size_px;
            }
            SheetAction::FadeStep(step) => {
                self.settings.opacity = ((self.settings.opacity + step)
                    .clamp(crate::settings::OPACITY_FLOOR, 1.0)
                    * 10.0)
                    .round()
                    / 10.0;
                self.style.opacity = self.settings.opacity;
            }
            SheetAction::SetColor(color) => {
                self.settings.color = color;
                self.style.gradient_start = color;
            }
            // A canvas preset pill: it becomes the active one (the
            // default-layout coordinate space). night-cybergym-4: the
            // adoption/drop lanes are retired with their cells — the
            // OS's own condition is the truth the label names, the
            // kernel is the limit, and the preset list is the file's
            // own curated lane (hand edits while zenictra is off).
            SheetAction::SetCanvas(preset) => {
                self.settings.canvas = preset;
            }
            // The typed hex strip replaces the window (its own modal
            // surface — the commit returns or refuses with the
            // verdict word).
            SheetAction::OpenHex => {
                self.menu = MenuState::HexEntry;
                self.entry = Some(EntryState::new(EntryKind::Hex));
            }
            // Free the active color's saved slot (the ten-slot
            // law; the last color stays — the dim law names it).
            SheetAction::DropColor => {
                if self.settings.colors.len() > 1 {
                    self.settings.colors.retain(|c| *c != self.settings.color);
                }
            }
            // The engine row: the profile lands in the store AND
            // retunes the injector's live spin tail on the very
            // click (night-cybergym-2 — the row said "retooled
            // live" and the honest reading of the old handler was
            // boot-time-only: the atomic re-tuned at scene start and
            // session save, so a click bought the new profile only
            // after the next reload. Now the click IS the retune:
            // set_spin_tail_ns lands before the panel closes, and
            // the very next click's wait loop rides the new tail —
            // the seam the engine measurement pins).
            SheetAction::SetEngine(engine) => {
                self.settings.engine = engine;
                crate::inject::set_spin_tail_ns(engine.spin_us() * 1_000);
            }
            // The theme row: the pair applies REALTIME — every
            // bubble's gradient start AND end on the next frame —
            // and the active color follows the theme's own start
            // (the swatch lane's mark rides it; the color lane can
            // still refine the start after, the boot law applying
            // the theme's end beneath it).
            SheetAction::SetTheme(theme) => {
                let (start, end) = theme.pair();
                self.settings.theme = theme;
                self.settings.color = start;
                self.style.gradient_start = start;
                self.style.gradient_end = end;
            }
            // The opening row (night-cybergym-13): the choice SAVES at
            // once — the click is the save and the [active] mark
            // follows. The brand flash and the birth are both startup
            // shapes, so the selection names the next start honestly
            // (the ambient hot swap died with the four retired modes).
            SheetAction::SetOpening(opening) => {
                self.settings.opening = opening;
            }
            // The bubble-animation row (night-cybergym-13): the motion
            // applies REALTIME on the click — the very next pressed
            // bubble and cell ride it, no reload and no turn-off; the
            // dispatcher's own tail marks the store dirty.
            SheetAction::SetMotion(motion) => {
                self.settings.motion = motion;
            }
            // The close row: the panel folds with the same elegant
            // ramp the layer rides on turn-off (night-cybergym-12 —
            // the old close was an instant fold, and the owner called
            // the split out). The fade paints the panel out over
            // [`WINDOW_FADE_MS`] and the menu folds at the end.
            SheetAction::CloseWindow => {
                self.window_closing = Some(std::time::Instant::now());
            }
            // The turn-off row: the overlay leaves the desktop — the
            // same clean teardown the compositor-gone path walks (the
            // player's loop reads the closed flag and the process
            // exits through the surface's own destroy). The tap's
            // on/off stays the CLI verb's lane.
            SheetAction::TurnOff => {
                self.menu = MenuState::Closed;
                self.closed = true;
            }
        }
        if self.settings != before {
            self.adc_dirty = true;
        }
        // The scroll's re-clamp (night-cybergym-4): every content
        // change re-measures the ceiling — the manager's pills
        // re-wrap (the [active] mark lengthens its row), the
        // add/del rows land, the swatch row wraps with a new slot —
        // and a shorter estate must never leave the window
        // scrolled past its own end. One law, one place: the
        // action's tail, while the window still stands.
        if self.menu == MenuState::Window {
            self.window_clamp_scroll();
        }
        // The premium touch's resolve law: an action that folded
        // the window (setup-float, the strips, save, close,
        // turn-off) clears the press with it — a sunk cell never
        // leaks into the window's next open. The edit form folds
        // with it too: a typed buffer never leaks into a
        // window that is no longer there.
        if self.menu != MenuState::Window {
            self.window_press = None;
            self.edit_form = None;
        }
        // The size moved every hit box: the region follows, then the
        // frame. A failure closes the scene (the shutdown lane every
        // scene error rides).
        if self.apply_input_region().is_err() {
            self.closed = true;
        }
        if self.repaint().is_err() {
            self.closed = true;
        }
    }
}
