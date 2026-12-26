// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
//! The typed lane's actions — the entry commit, the live rebind, the form's key press and its blink tick.

use super::*;

impl SceneState {
    /// The strip's ok action — the thin orchestration over
    /// [`entry_commit`]'s pure verdict (the deferred lanes gone
    /// live). A REFUSAL stays open with the verdict word in the
    /// field (the owner's own words, the indicator on the input
    /// field — no crash, the strip answers); a CLEAN commit closes
    /// the strip and hands the persist to the player's loop (the
    /// dirty flag, the same lane every window change rides).
    pub(super) fn commit_entry(&mut self) {
        let Some(entry) = self.entry.clone() else {
            self.menu = MenuState::Closed;
            return;
        };
        match entry_commit(
            entry.kind,
            &entry.buffer,
            &self.settings.colors,
            &self.settings.sessions,
        ) {
            CommitVerdict::Refuse(word) => {
                if let Some(entry) = self.entry.as_mut() {
                    entry.verdict = Some(word.to_string());
                }
            }
            CommitVerdict::ApplyHex {
                color,
                push_slot,
                stay_open,
            } => {
                // The color applies REALTIME (every bubble's
                // gradient on the next frame — the owner's
                // "zenictra change all button with that colors on
                // realtime"); the slot pushes when the law allows.
                self.settings.color = color;
                self.style.gradient_start = color;
                self.adc_dirty = true;
                if push_slot {
                    self.settings.colors.push(color);
                }
                if let Some(word) = stay_open {
                    if let Some(entry) = self.entry.as_mut() {
                        entry.verdict = Some(word.to_string());
                    }
                } else {
                    // The strip opened FROM the window (the type
                    // cell): a clean commit returns there — the
                    // window's own law, the set-master estate in one
                    // panel. A FRESH open: the scroll stands at the
                    // top (the open-reset law, night-cybergym-4).
                    self.menu = MenuState::Window;
                    self.window_scroll = 0;
                    self.entry = None;
                }
            }
            CommitVerdict::SaveSession { name } => {
                // The saved layout is the LIVE one (the bubbles as
                // they stand — the whole point of the save); the
                // ADVANCED look lanes ride with it
                // (night-cybergym-11, the owner's ask: "fungsi
                // save/loads session itu punya ability advanced
                // bisa save config theme, style, scheduler engine,
                // opening theme, end to end") — the theme, the
                // style, the engine, and the opening the estate
                // wears at the save. A same-named session re-saves
                // in place, and the saved name becomes the ACTIVE
                // one (the [active] mark follows it).
                let layout = self.bubbles.clone();
                let look = (
                    Some(self.settings.theme),
                    Some(self.settings.style),
                    Some(self.settings.engine),
                    Some(self.settings.opening),
                    Some(self.settings.motion),
                );
                self.active_session = Some(name.clone());
                if let Some(existing) = self.settings.sessions.iter_mut().find(|s| s.name == name) {
                    existing.layout = layout;
                    existing.theme = look.0;
                    existing.style = look.1;
                    existing.engine = look.2;
                    existing.opening = look.3;
                    existing.motion = look.4;
                } else {
                    self.settings.sessions.push(crate::settings::Session {
                        name,
                        layout,
                        theme: look.0,
                        style: look.1,
                        engine: look.2,
                        opening: look.3,
                        motion: look.4,
                    });
                }
                self.adc_dirty = true;
                // The strip's clean commit returns to the window: a
                // FRESH open — the scroll stands at the top (the
                // open-reset law, night-cybergym-4).
                self.menu = MenuState::Window;
                self.window_scroll = 0;
                self.entry = None;
            }
        }
    }

    /// The realtime rebind the edit-key settle rides (the old
    /// manager-pill lane's own mutations, one helper now): the
    /// bubble swaps its key IN PLACE — the inject follows the key's
    /// own default (the arrow law: an arrow slot breeds the arrow
    /// button), the selection and the carry follow the key, and the
    /// whole live layout queues for the player's config write (the
    /// same lane an add-bubble rides).
    pub(super) fn rebind_bubble_live(&mut self, from: crate::keys::Key, to: crate::keys::Key) {
        if let Some(bubble) = self.bubbles.iter_mut().find(|b| b.key == from) {
            bubble.key = to;
            bubble.inject = crate::config::default_inject_for(to);
        }
        self.pressed.remove(&from);
        if self.selected == Some(from) {
            self.selected = Some(to);
        }
        if self.carry.as_ref().is_some_and(|c| c.key == from) {
            self.carry = None;
        }
        self.layout_edit = Some(self.bubbles.clone());
    }

    /// One typed keypress into the edit form's focused field
    /// (night-cybergym-7, the player's lane hands every domain key
    /// here while a field stands focused): the NUMBER field owns
    /// digits (each landing live — the current-key-use indicator
    /// follows on the next paint, realtime); the KEY field owns the
    /// word law — a LETTER appends (only letters build words, so
    /// "left" is never judged as the free key "l" mid-word) and an
    /// unambiguous stroke (a digit, a symbol, an arrow — no word
    /// contains them) REPLACES the buffer with its own spelling. A
    /// stroke after a refused confirm starts the buffer fresh (the
    /// next answer), but the BLIP itself rides on — only a correct
    /// confirm clears it, the owner's own law.
    pub(super) fn edit_input_press(&mut self, key: crate::keys::Key) {
        let Some(mut form) = self.edit_form.take() else {
            return;
        };
        match form.focus {
            EditField::No => {
                // The number field: digits land under the cap (the
                // 50-bubble ceiling never needs a third); a fresh
                // stroke on a refused number starts the digits over.
                if let crate::keys::Key::Char(c) = key
                    && c.is_ascii_digit()
                {
                    if form
                        .refusal
                        .as_ref()
                        .is_some_and(|r| r.field == EditField::No)
                    {
                        form.no_buffer.clear();
                    }
                    if form.no_buffer.chars().count() < EDIT_NUMBER_CAP {
                        form.no_buffer.push(c);
                    }
                }
                // A non-digit stroke into the number field is the
                // silent no-op (the field owns digits; the owner's
                // other lane — the key field — owns the rest).
            }
            EditField::Key => {
                // A fresh stroke after a refused confirm starts the
                // word over — the next answer to the same question.
                if form
                    .refusal
                    .as_ref()
                    .is_some_and(|r| r.field == EditField::Key)
                {
                    form.key_buffer.clear();
                }
                match key {
                    crate::keys::Key::Char(c) if c.is_ascii_lowercase() => {
                        if form.key_buffer.chars().count() < EDIT_BUFFER_CAP {
                            form.key_buffer.push(c);
                        }
                    }
                    key => {
                        // The unambiguous stroke: the buffer IS this
                        // key's own spelling now (no word contains a
                        // digit, a symbol, or an arrow).
                        form.key_buffer = key.file_spelling();
                    }
                }
            }
        }
        self.edit_form = Some(form);
    }

    /// The edit form's clock tick (night-cybergym-7), the player's
    /// loop calls it every iteration: the confirm button owns the
    /// judging now (no settle clock — the delay retired with the
    /// old lane), so the tick's whole job is the refusal blip —
    /// flipping its phase at the cadence, each flip repainting the
    /// frame (the blip is a painted fact, not a promise).
    pub(super) fn tick_edit_form(&mut self) {
        let Some(form) = self.edit_form.clone() else {
            return;
        };
        if form.refusal.is_some()
            && form.blink_last_flip.elapsed() >= std::time::Duration::from_millis(EDIT_BLINK_MS)
        {
            if let Some(live) = self.edit_form.as_mut() {
                live.blink_on = !live.blink_on;
                live.blink_last_flip = std::time::Instant::now();
            }
            if self.repaint().is_err() {
                self.closed = true;
            }
        }
    }
}
