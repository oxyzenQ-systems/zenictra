// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
//! The typed lane's actions — the realtime rebind, the keyboard's key press and its blink tick.

use super::*;

impl SceneState {
    /// The realtime rebind the keys lane's confirm rides (the old
    /// manager-pill lane's own mutations, one helper now): the
    /// bubble swaps its key IN PLACE — the inject follows the key's
    /// own default (the arrow law: an arrow slot breeds the arrow
    /// button), the selection and the carry follow the key, and
    /// the whole live layout queues for the player's config write (the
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

    /// One typed keypress into the keyboard's buffer
    /// (night-cybercryo-2, the player's lane hands every domain key
    /// here while the cursor stands inside the window — the
    /// independence law): the char lands only if the lane's own
    /// cells carry it (the STRICT grammar — a "$" typed on the
    /// physical row never enters), under the lane's own cap. A
    /// stroke after a refused confirm starts the buffer fresh (the
    /// next answer), but the BLIP itself rides on — only a clean
    /// commit clears it, the owner's own law.
    pub(super) fn kbd_input_press(&mut self, key: crate::keys::Key) {
        let Some(mut form) = self.kbd_form.take() else {
            return;
        };
        // A fresh stroke after a refused commit starts the word
        // over — the next answer to the same question.
        if form.refusal.is_some() {
            form.buffer.clear();
        }
        match key {
            crate::keys::Key::Char(c) => form.press(c),
            // The arrow words: a physical arrow stroke names its own
            // spelling whole (no word contains an arrow; the keys
            // lane's buffer IS the word).
            crate::keys::Key::Arrow(arrow) => {
                let word = arrow.as_str();
                if form.lane == KbdLane::Keys && word.chars().count() <= form.cap() {
                    form.buffer = word.to_string();
                }
            }
        }
        self.kbd_form = Some(form);
    }

    /// The keyboard's clock tick (night-cybergym-7 carried,
    /// night-cybercryo-2 renamed), the player's loop calls it every
    /// iteration: the verbs own the judging now, so the tick's
    /// whole job is the refusal blip — flipping its phase at the
    /// cadence, each flip repainting the frame (the blip is a
    /// painted fact, not a promise).
    pub(super) fn tick_kbd_form(&mut self) {
        let Some(form) = self.kbd_form.clone() else {
            return;
        };
        if form.refusal.is_some()
            && form.blink_last_flip.elapsed() >= std::time::Duration::from_millis(EDIT_BLINK_MS)
        {
            if let Some(live) = self.kbd_form.as_mut() {
                live.blink_on = !live.blink_on;
                live.blink_last_flip = std::time::Instant::now();
            }
            if self.repaint().is_err() {
                self.closed = true;
            }
        }
    }
}
