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
        // The keyboard's one-lane law (night-cybercryo-2): every
        // action OUTSIDE the form resolves it — a click IS the
        // intent marker, and the form's own cells (the input field,
        // the grid, the verbs — the ARM verbs included since
        // night-cybercryo-21: add-session and add-colors OPEN the
        // keyboard, they never close it) are the only ones that
        // keep it standing.
        if !matches!(
            action,
            SheetAction::FocusKbdInput
                | SheetAction::KbdPress(_)
                | SheetAction::KbdPressArrow(_)
                | SheetAction::KbdDel
                | SheetAction::KbdConfirm
                | SheetAction::AddSession
                | SheetAction::SaveSession
                | SheetAction::DelSession
                | SheetAction::AddColors
                | SheetAction::SaveColors
                | SheetAction::DropColor
        ) {
            self.kbd_form = None;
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
            // The key-row selection (night-cybercryo-2, the owner's
            // redesign): the clicked key-x row writes its number into
            // the view — the bracket mark rides the row, the selected
            // indicator follows live, and the keyboard below edits
            // THAT bubble's key on the confirm. The keys lane's form
            // stands armed with it (a fresh Keys form if none stood).
            SheetAction::SelectKeyRow(no) => {
                self.selected_key = no;
                if self
                    .kbd_form
                    .as_ref()
                    .is_none_or(|f| f.lane != KbdLane::Keys)
                {
                    self.kbd_form = Some(KbdForm::new(KbdLane::Keys));
                }
            }
            // The input field's focus (night-cybercryo-2): a click IS
            // the focus — the form's own lane stands, the buffer
            // keeping whatever it carried (the click never erases a
            // typed word).
            SheetAction::FocusKbdInput => {
                if self.kbd_form.is_none() {
                    self.kbd_form = Some(KbdForm::new(KbdLane::Keys));
                }
            }
            // One virtual-keyboard cell press: the glyph lands under
            // the lane's own grammar and cap (the STRICT filter — a
            // char no lane cell carries never lands), and the debug
            // indicator judges the new buffer at once
            // (night-cybercryo-21, the live verdict).
            SheetAction::KbdPress(ch) => {
                let lane = self.kbd_form.as_ref().map(|f| f.lane);
                self.kbd_form = match (self.kbd_form.take(), lane) {
                    (Some(mut form), _) => {
                        form.press(ch);
                        Some(form)
                    }
                    (None, Some(_)) | (None, None) => {
                        let mut form = KbdForm::new(KbdLane::Keys);
                        form.press(ch);
                        Some(form)
                    }
                };
            }
            // One virtual ARROW cell (night-cybercryo-21): the arrow's
            // whole word lands in the keys lane's buffer — the same
            // law a physical arrow stroke rides — and the indicator
            // judges it at once.
            SheetAction::KbdPressArrow(arrow) => {
                if self
                    .kbd_form
                    .as_ref()
                    .is_none_or(|f| f.lane != KbdLane::Keys)
                {
                    self.kbd_form = Some(KbdForm::new(KbdLane::Keys));
                }
                if let Some(form) = self.kbd_form.as_mut() {
                    form.buffer = arrow.as_str().to_string();
                }
            }
            // The del button (the wrong-input eraser): the buffer
            // empties whole, the refusal clearing with it.
            SheetAction::KbdDel => {
                if let Some(form) = self.kbd_form.as_mut() {
                    form.clear();
                }
            }
            // The confirm button (the keys lane's judge): the rebind
            // lands live on the click — a bind resolves the form, a
            // refusal stands as its own color on the field (RED the
            // invalid input, YELLOW the taken key), the blip riding
            // until a clean confirm clears it.
            SheetAction::KbdConfirm => {
                if let Some(form) = self.kbd_form.clone()
                    && form.lane == KbdLane::Keys
                {
                    let bubble_keys: Vec<crate::keys::Key> =
                        self.bubbles.iter().map(|b| b.key).collect();
                    match kbd_confirm_judge(self.selected_key, &form.buffer, &bubble_keys) {
                        KbdConfirmVerdict::Bind { no, to } => {
                            let from = bubble_keys[no - 1];
                            self.rebind_bubble_live(from, to);
                            self.edit_notices
                                .push(format!("bubble no. {no} is now bound to '{to}'"));
                            // The form resolves with the bind: the
                            // buffer resets, the blink is gone.
                            self.kbd_form = None;
                        }
                        KbdConfirmVerdict::SameKey(word) => {
                            self.edit_notices.push(word);
                            // Already correct — nothing changes, the
                            // blink clears all the same.
                            self.kbd_form = None;
                        }
                        // A refusal keeps the form and its blip (the
                        // indicator already named it live; the verbose
                        // lane repeats it once on the click).
                        KbdConfirmVerdict::BadNumber(word)
                        | KbdConfirmVerdict::InvalidKey(word)
                        | KbdConfirmVerdict::Collision(word) => {
                            self.edit_notices.push(word.clone());
                            self.kbd_refuse(word);
                        }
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
            // The add-session verb (night-cybercryo-21, the ARM): the
            // click opens the session lane's keyboard — a fresh
            // Session form while none stands (a standing one keeps its
            // typed buffer), the indicator judging it at once. The
            // save is the save-session verb's own.
            SheetAction::AddSession => {
                if self
                    .kbd_form
                    .as_ref()
                    .is_none_or(|f| f.lane != KbdLane::Session)
                {
                    self.kbd_form = Some(KbdForm::new(KbdLane::Session));
                }
            }
            // The save-session verb (the COMMIT): the session lane's
            // judge runs on the click — a clean save lands (the LIVE
            // layout under the typed name, the active mark
            // following), a standing refusal keeps its blip and the
            // verbose lane repeats it once.
            SheetAction::SaveSession => {
                if let Some(form) = self.kbd_form.clone()
                    && form.lane == KbdLane::Session
                {
                    match session_commit_judge(&form.buffer, &self.settings.sessions) {
                        SessionVerdict::Save { name } => {
                            let layout = self.bubbles.clone();
                            // The saved look lanes ride with it
                            // (night-cybergym-11): the theme, style,
                            // engine, opening, motion the estate wears
                            // at the save.
                            let look = (
                                Some(self.settings.theme),
                                Some(self.settings.style),
                                Some(self.settings.engine),
                                Some(self.settings.opening),
                                Some(self.settings.motion),
                            );
                            self.active_session = Some(name.clone());
                            self.settings.sessions.push(crate::settings::Session {
                                name,
                                layout,
                                theme: look.0,
                                style: look.1,
                                engine: look.2,
                                opening: look.3,
                                motion: look.4,
                            });
                            self.adc_dirty = true;
                            // The form resolves with the save: the
                            // buffer resets, the blink is gone.
                            self.kbd_form = None;
                        }
                        SessionVerdict::Refuse(word) => {
                            self.edit_notices.push(word.to_string());
                            self.kbd_refuse(word.to_string());
                        }
                    }
                }
            }
            // The del-session verb (night-cybercryo-21, the owner's
            // "delete if wrong input"): a TYPED buffer clears whole
            // first; with nothing typed, the ACTIVE named session
            // leaves (an empty list is legal — the live setup needs
            // no name).
            SheetAction::DelSession => {
                let typed = self
                    .kbd_form
                    .as_ref()
                    .is_some_and(|f| f.lane == KbdLane::Session && !f.buffer.is_empty());
                if typed {
                    if let Some(form) = self.kbd_form.as_mut() {
                        form.clear();
                    }
                } else if let Some(name) = self.active_session.clone() {
                    self.settings.sessions.retain(|s| s.name != name);
                    self.active_session = None;
                    if let Some(form) = self.kbd_form.as_mut()
                        && form.lane == KbdLane::Session
                    {
                        form.clear();
                    }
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
            // The color dot's cycle (night-cybercryo-2): the live
            // color walks the saved list forward, wrapping — the
            // realtime switch the mini box owns ("if I fill white,
            // the box turns white" — the fill IS the value).
            SheetAction::CycleColor => {
                if let Some(index) = self
                    .settings
                    .colors
                    .iter()
                    .position(|c| *c == self.settings.color)
                {
                    let next = (index + 1) % self.settings.colors.len();
                    let color = self.settings.colors[next];
                    self.settings.color = color;
                    self.style.gradient_start = color;
                }
            }
            // The add-colors verb (night-cybercryo-21, the ARM): the
            // click opens the color lane's keyboard — a fresh Color
            // form while none stands, the indicator judging the
            // buffer at once (a complete hex only: a prefix is a
            // word still being typed, never a wrong format).
            SheetAction::AddColors => {
                if self
                    .kbd_form
                    .as_ref()
                    .is_none_or(|f| f.lane != KbdLane::Color)
                {
                    self.kbd_form = Some(KbdForm::new(KbdLane::Color));
                }
            }
            // The save-colors verb (the COMMIT): the color lane's
            // judge runs on the click — the hex applies REALTIME and
            // its slot saves when the law allows; a duplicate refuses
            // on the debug row ("duplicate colors"), a wrong format
            // refuses with the owner's own words, and a standing
            // refusal keeps its blip.
            SheetAction::SaveColors => {
                if let Some(form) = self.kbd_form.clone()
                    && form.lane == KbdLane::Color
                {
                    match color_commit_judge(&form.buffer, &self.settings.colors) {
                        ColorVerdict::Refuse(word) => {
                            self.edit_notices.push(word.to_string());
                            self.kbd_refuse(word.to_string());
                        }
                        ColorVerdict::Apply {
                            color,
                            push_slot,
                            refusal,
                        } => {
                            // The color applies REALTIME (every
                            // bubble's gradient on the next frame);
                            // the slot pushes when the law allows.
                            self.settings.color = color;
                            self.style.gradient_start = color;
                            self.adc_dirty = true;
                            if push_slot {
                                self.settings.colors.push(color);
                            }
                            match refusal {
                                Some(word) => self.kbd_refuse(word.to_string()),
                                None => self.kbd_form = None,
                            }
                        }
                    }
                }
            }
            // The del-colors verb (the owner's rename of
            // remove-colors, and night-cybercryo-21's "delete if
            // wrong input"): a TYPED buffer clears whole first; with
            // nothing typed, the active color's saved slot frees —
            // the default branding color never drops (the floor law,
            // the dim law names it).
            SheetAction::DropColor => {
                let typed = self
                    .kbd_form
                    .as_ref()
                    .is_some_and(|f| f.lane == KbdLane::Color && !f.buffer.is_empty());
                if typed {
                    if let Some(form) = self.kbd_form.as_mut() {
                        form.clear();
                    }
                } else if self.settings.colors.len() > 1 {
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
            // night-cybercryo-21: every action re-judges the standing
            // form — a selected row that moved, a layout that grew or
            // shrank, a buffer that changed: the debug indicator
            // always answers the estate as it stands now.
            self.refresh_kbd_verdict();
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
            self.kbd_form = None;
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

    /// The standing refusal on the keyboard's field
    /// (night-cybercryo-2): the word lands on the debug row and the
    /// blip's color follows the verdict kind — RED the invalid
    /// input, YELLOW the taken key (the two-color law the edit
    /// form carried). The buffer keeps its word (the eye reads
    /// what it typed); only a clean commit resolves the refusal.
    fn kbd_refuse(&mut self, word: String) {
        let Some(form) = self.kbd_form.as_mut() else {
            return;
        };
        form.refuse(word);
        form.blink_on = true;
        form.blink_last_flip = std::time::Instant::now();
    }

    /// The LIVE verdict (night-cybercryo-21, the owner's corrected
    /// flow): the standing form's buffer is judged against the
    /// live estate on every stroke and every layout change, and the
    /// debug indicator answers at once — the refusal's word and
    /// its yellow blip while the judge refuses, "none all fine" and
    /// a cleared blip while it passes (an empty buffer is fine: a
    /// word still being typed is never a wrong input). The color
    /// lane judges a COMPLETE hex only (seven characters); its
    /// prefix is a word in flight. The commit verbs re-judge on
    /// their own click, so a stale verdict can never land a change.
    pub(super) fn refresh_kbd_verdict(&mut self) {
        let Some(form) = self.kbd_form.clone() else {
            return;
        };
        let word = match form.lane {
            KbdLane::Keys => {
                let bubble_keys: Vec<crate::keys::Key> =
                    self.bubbles.iter().map(|b| b.key).collect();
                match kbd_confirm_judge(self.selected_key, &form.buffer, &bubble_keys) {
                    KbdConfirmVerdict::Bind { .. } => None,
                    KbdConfirmVerdict::BadNumber(word)
                    | KbdConfirmVerdict::InvalidKey(word)
                    | KbdConfirmVerdict::Collision(word)
                    | KbdConfirmVerdict::SameKey(word) => Some(word),
                }
            }
            KbdLane::Session => {
                if form.buffer.trim().is_empty() {
                    None
                } else {
                    match session_commit_judge(&form.buffer, &self.settings.sessions) {
                        SessionVerdict::Save { .. } => None,
                        SessionVerdict::Refuse(word) => Some(word.to_string()),
                    }
                }
            }
            KbdLane::Color => {
                if form.buffer.chars().count() < 7 {
                    None
                } else {
                    match color_commit_judge(&form.buffer, &self.settings.colors) {
                        ColorVerdict::Apply { refusal: None, .. } => None,
                        ColorVerdict::Apply {
                            refusal: Some(word),
                            ..
                        }
                        | ColorVerdict::Refuse(word) => Some(word.to_string()),
                    }
                }
            }
        };
        if let Some(live) = self.kbd_form.as_mut() {
            match word {
                Some(word) => live.refuse(word),
                None => {
                    live.refusal = None;
                    live.blink_on = false;
                }
            }
        }
    }
}
