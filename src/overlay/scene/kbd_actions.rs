// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
//! The typed lanes' cell actions — the keys, session and color keyboards' arms, the standing refusal and the live verdict.

use super::*;

impl SceneState {
    /// The typed lanes' own arms (night-cybercryo-21, the 600-LOC
    /// split of cell_actions.rs): every keyboard action the window
    /// dispatches — the keys lane's select / press / confirm, the
    /// session lane's arm / commit / delete, the color lane's — the
    /// same bodies the dispatcher carried, moved whole.
    pub(super) fn kbd_cell_action(&mut self, action: SheetAction) {
        match action {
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
            _ => {}
        }
    }

    /// The standing refusal on the keyboard's field
    /// (night-cybercryo-2; one color since night-cybercryo-21): the
    /// word lands on the debug row and the blip wears the one
    /// YELLOW whatever the verdict kind (the owner's "salah input
    /// blink yellow"). The buffer keeps its word (the eye reads
    /// what it typed); only a clean verdict resolves the refusal.
    pub(super) fn kbd_refuse(&mut self, word: String) {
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
