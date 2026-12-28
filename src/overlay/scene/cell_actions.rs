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
            // The typed lanes' arms (the keys, session and color
            // keyboards) ride their own seat: kbd_actions.rs
            // (night-cybercryo-21, the 600-LOC split).
            SheetAction::SelectKeyRow(_)
            | SheetAction::FocusKbdInput
            | SheetAction::KbdPress(_)
            | SheetAction::KbdPressArrow(_)
            | SheetAction::KbdDel
            | SheetAction::KbdConfirm
            | SheetAction::AddSession
            | SheetAction::SaveSession
            | SheetAction::DelSession
            | SheetAction::AddColors
            | SheetAction::SaveColors
            | SheetAction::DropColor => self.kbd_cell_action(action),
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
            // The turn-off row (night-cafe-3, the owner's ask: the
            // opening cinematic shows twice, start to turn-off):
            // the goodbye word plays FIRST — the oQs opening
            // replayed as the leaving word over an inert, empty
            // region — and the scene closes at the word's own bound
            // (the tick's lane), the same clean teardown the
            // compositor-gone path walks from there (the player's
            // loop reads the closed flag and the process exits
            // through the surface's own destroy). The tap's on/off
            // stays the CLI verb's lane.
            SheetAction::TurnOff => {
                self.begin_farewell();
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
}
