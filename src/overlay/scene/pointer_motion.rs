// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
//! The pointer's motion and frame arms — the enter, the follow, the leave.

use super::*;

impl SceneState {
    /// The pointer's motion lane (night-cybergym-12, the touch lane's
    /// shared half): the live pointer, the input stamp, the ambient
    /// lanes' frame marks and trail samples, the replay walk, and the
    /// carries' follow — the pointer's Motion event and the touch
    /// Motion event drive the same follow law.
    pub(super) fn pointer_motion(&mut self, surface_x: f64, surface_y: f64) {
        self.pointer = Some((surface_x, surface_y));
        // The play-mode pass-through replay walk: a gesture
        // that started on a ring records its motions too (the
        // implicit grab delivers every motion of the held button
        // here) — under the deferral law the recording waits in
        // the gesture's own buffer for the closing release.
        if !self.edit_mode && self.replaying {
            self.replay_buffer
                .push(PointerReplay::Motion(surface_x as i32, surface_y as i32));
        }
        // The carry lane: while a bubble is carried (the
        // button held, under the implicit grab), every motion
        // moves it by the grab offset; the dragged console
        // follows the same law (night-masterzen-3), the
        // dragged window its own (night-cybergym-3), and the
        // scrolled content its (night-cybergym-4, the frame
        // law) — the touch-scroll lane, the content under
        // the finger.
        if self.carry.is_some() {
            self.carry_follow();
        } else if self.console_carry.is_some() {
            self.console_follow();
        } else if self.window_carry.is_some() {
            self.window_follow();
        } else if self.resize_carry.is_some() {
            self.resize_follow();
        } else if self.scroll_carry.is_some() {
            self.scroll_follow();
        }
    }

    /// The compositor's own batch boundary (night-cybergym-12, the
    /// touch lane's shared half): the pointer's Frame event and the
    /// touch Frame event close the same batch — the window drag's
    /// coalesced flush.
    pub(super) fn pointer_frame(&mut self) {
        if self.window_pending
            && (self.window_carry.is_some()
                || self.scroll_carry.is_some()
                || self.resize_carry.is_some())
        {
            self.window_drag_paint();
        }
    }
}
