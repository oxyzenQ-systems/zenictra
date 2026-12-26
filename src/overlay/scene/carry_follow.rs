// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
//! The carries' follow and release — the bubble carry, the console drag.

use super::*;

impl SceneState {
    /// The carry lane's follow: the carried bubble keeps its grab
    /// offset under the pointer (the bubble moves exactly as far as
    /// the pointer does — no centering, no jump), clamped on screen,
    /// then repaints. Called on every motion while carrying.
    pub(super) fn carry_follow(&mut self) {
        let (px, py) = self.carry_pointer();
        let Some(carry) = self.carry else {
            return;
        };
        let size = self.style.size;
        let (x, y) = carry_pos(
            px,
            py,
            carry.offset_x,
            carry.offset_y,
            self.width,
            self.height,
            size,
        );
        if let Some(bubble) = self.bubbles.iter_mut().find(|b| b.key == carry.key) {
            bubble.x = x;
            bubble.y = y;
        }
        if self.repaint().is_err() {
            self.closed = true;
        }
    }

    /// The pointer's last known position in bubble pixels. The
    /// follow and the drop park the bubble under the LAST position
    /// the compositor delivered — nothing is invented.
    pub(super) fn carry_pointer(&self) -> (i32, i32) {
        match self.pointer {
            Some((px, py)) => (px as i32, py as i32),
            None => (0, 0),
        }
    }

    /// The carry lane's drop: the carried bubble parks where it
    /// stands (one last follow for a press that arrived ahead of its
    /// motion), the settled place lands in the drops queue, and the
    /// input region returns to the bubbles' own boxes (the desktop
    /// is clickable again — the drop IS the persist signal). The
    /// dropped bubble stays selected.
    pub(super) fn drop_carry(&mut self) {
        self.carry_follow();
        let Some(carry) = self.carry.take() else {
            return;
        };
        if let Some(bubble) = self.bubbles.iter().find(|b| b.key == carry.key) {
            self.drops.push((bubble.key, bubble.x, bubble.y));
        }
        // The settled bubble's box moved: the input region follows it
        // home, or the next press lands on the OLD rect while the NEW
        // home passes clicks through.
        if self.apply_input_region().is_err() {
            self.closed = true;
        }
        if self.repaint().is_err() {
            self.closed = true;
        }
    }

    /// The console carry's follow (night-masterzen-3): every motion
    /// while the button is held moves the console by the grab
    /// offset, clamped to the output — the same law
    /// [`carry_follow`](Self::carry_follow) walks a carried bubble
    /// through. The first motion outside the click floor flips the
    /// stroke's verdict to a drag; inside it, the press is still a
    /// click and the console stays put.
    pub(super) fn console_follow(&mut self) {
        let Some(carry) = self.console_carry else {
            return;
        };
        let Some((px, py)) = self.pointer else {
            return;
        };
        if !carry.dragging && !console_dragging(px, py, carry.press_x, carry.press_y) {
            return;
        }
        let (x, y) = clamp_pos(
            px as i32 - carry.offset_x,
            py as i32 - carry.offset_y,
            self.width,
            self.height,
            self.style.size,
        );
        self.console_carry = Some(ConsoleCarry {
            dragging: true,
            ..carry
        });
        self.console = (x, y);
        if self.repaint().is_err() {
            self.closed = true;
        }
    }
}
