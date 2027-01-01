// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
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
        // The hover lane (night-cafe-5, the owner's Option B pick):
        // the cell under the finger lifts — judged only while the
        // window stands and no press owns the lane, and repainted
        // ONLY on a change of hovered cell (a motion inside one
        // cell paints nothing; the cursor's own lane is the
        // compositor's).
        if self.menu == MenuState::Window && self.window_press.is_none() && !self.window_blank {
            let (px, py) = (surface_x as i32, surface_y as i32);
            let view = self.window_view();
            let (panel, _grip, cells, _labels) = window_surface(
                &view,
                self.width,
                self.height,
                self.window_pos.unwrap_or((0, 0)),
                self.window_scroll,
            );
            let (viewport_top, viewport_bottom) = window_viewport(panel);
            let footer_from = cells.len().saturating_sub(SHEET_FOOTER_CELLS);
            let hover = cells.iter().enumerate().position(|(i, c)| {
                in_rect(px, py, c.rect)
                    && (i >= footer_from || (py >= viewport_top && py < viewport_bottom))
            });
            let hover_action = hover.map(|i| cells[i].action.clone());
            if hover_action != self.window_hover {
                self.window_hover = hover_action;
                if self.repaint().is_err() {
                    self.closed = true;
                }
            }
        } else if self.window_hover.is_some() {
            // A press owns the lane or the window folded: the hover
            // clears with a paint (the lifted plate settles).
            self.window_hover = None;
            if self.repaint().is_err() {
                self.closed = true;
            }
        }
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
