// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The dynamic cursor lane (night-cafe-1): the pointing hand rides
//! only over a control. The window closed, the overlay's input region
//! is the controls themselves, so an Enter IS a hover and the hand is
//! always right (the night-cybergym-15 law). The window open, the
//! whole output is the region — the modal consumes every press — and
//! the old lane still answered the hand over the empty black. The
//! shape now follows the pointer: the hand over one of the window's
//! own controls (the header grip, a visible cell, the resize strip),
//! the plain arrow everywhere else. The verdict rides the pure
//! `cursor_is_finger` and re-runs once per CROSSED pixel, never per
//! motion event, and a request rides the compositor only on a change
//! of shape — the quiet lane stays quiet.

use super::*;

impl SceneState {
    /// Whether the pointer rests over one of the open window's own
    /// controls — the same rects the press arm resolves (the header
    /// grip; a cell inside the viewport or in the footer; the resize
    /// strip at the panel's bottom pad). The panel's plain body is
    /// the scroll drag, not a button: the arrow stays there.
    pub(super) fn window_hover(&mut self, px: i32, py: i32) -> bool {
        let view = self.window_view();
        let origin = self.window_origin_live();
        let (panel, grip, cells, _) =
            window_surface(&view, self.width, self.height, origin, self.window_scroll);
        if in_rect(px, py, grip) {
            return true;
        }
        let (viewport_top, viewport_bottom) = window_viewport(panel);
        let footer_from = cells.len().saturating_sub(SHEET_FOOTER_CELLS);
        let on_cell = cells.iter().enumerate().any(|(index, cell)| {
            in_rect(px, py, cell.rect)
                && (index >= footer_from || (py >= viewport_top && py < viewport_bottom))
        });
        if on_cell {
            return true;
        }
        let strip_top = panel.1 + panel.3 - SHEET_PAD;
        in_rect(px, py, panel) && py >= strip_top
    }

    /// The cursor's shape follows the pointer (night-cafe-1): the
    /// hand while it rests over a control, the arrow elsewhere.
    /// Called from the Enter arm (where the serial is fresh) and the
    /// Motion arm. With the window closed the verdict is the hand
    /// without any geometry (the region IS the controls); with the
    /// window open the geometry is walked once per crossed pixel and
    /// the shape request rides only on a change.
    pub(super) fn cursor_follow(&mut self, px: i32, py: i32) {
        let window_open = self.menu == MenuState::Window;
        if !window_open {
            self.cursor_request(true);
            self.cursor_pixel = None;
            return;
        }
        if self.cursor_pixel == Some((px, py)) {
            return;
        }
        self.cursor_pixel = Some((px, py));
        let over_control = self.window_hover(px, py);
        self.cursor_request(cursor_is_finger(true, over_control));
    }

    /// Request a shape from the compositor when it differs from the
    /// last one requested; the serial is the last Enter's own (the
    /// cursor-shape protocol's contract), so a request before any
    /// Enter is dropped by the serial book staying honest.
    fn cursor_request(&mut self, finger: bool) {
        if self.cursor_finger == Some(finger) {
            return;
        }
        self.cursor_finger = Some(finger);
        let shape = if finger {
            crate::overlay::protocol::cursor_shape::wp_cursor_shape_device_v1::Shape::Pointer
        } else {
            crate::overlay::protocol::cursor_shape::wp_cursor_shape_device_v1::Shape::Default
        };
        if let Some(device) = &self.cursor_device {
            device.set_shape(self.pointer_enter_serial, shape);
        }
    }
}
