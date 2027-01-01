// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
//! The pointer, touch and layer-shell Dispatch arms — the events the scene state answers.

use super::*;

impl Dispatch<wl_pointer::WlPointer, ()> for SceneState {
    fn event(
        state: &mut Self,
        _proxy: &wl_pointer::WlPointer,
        event: wl_pointer::Event,
        _data: &(),
        _conn: &Connection,
        _qhandle: &QueueHandle<Self>,
    ) {
        match event {
            wl_pointer::Event::Enter {
                surface_x,
                surface_y,
                serial,
                ..
            } => {
                state.pointer = Some((surface_x, surface_y));
                // The finger cursor (night-cybergym-15, the owner's
                // ask): the pointer ENTERED zenictra's surface — the
                // compositor delivers Enter only where the input
                // region covers (the bubbles' rings, the console, the
                // modal window), so entering IS hovering a zenictra
                // control. set_shape(Pointer) wears the theme's own
                // pointing hand; the serial is the enter's own (the
                // protocol ignores a stale serial — the recorded
                // serial is written BEFORE the request rides).
                state.pointer_enter_serial = serial;
                // night-cafe-1, the dynamic cursor: a fresh Enter may
                // follow a Leave the compositor answered with its own
                // default, so the shape book is cleared and the verdict
                // rides whatever the pointer landed on (the hand over a
                // control, the arrow over the open window's black).
                state.cursor_finger = None;
                state.cursor_follow(surface_x as i32, surface_y as i32);
            }
            wl_pointer::Event::Motion {
                surface_x,
                surface_y,
                ..
            } => {
                state.pointer_motion(surface_x, surface_y);
                // The cursor's verdict re-runs once per crossed pixel
                // (night-cafe-1) — the shape follows the pointer while
                // the window stands open, and costs nothing when closed.
                state.cursor_follow(surface_x as i32, surface_y as i32);
            }
            // The compositor's own batch boundary (night-cybergym-4,
            // the "electric shock" fix): the pointer's event group closes
            // here — the window drag's coalesced motion (many Motion
            // events, one repaint at the batch's end) flushes its
            // final position on the Frame, so the window lands where
            // the cursor IS, not where it was three motions ago. The
            // scroll carry and the height resize ride the same flush
            // (the content lands where the finger left it; the bottom
            // edge where the finger left it).
            wl_pointer::Event::Frame => {
                state.pointer_frame();
            }
            // The wheel's lane (night-cybergym-4, the frame law): the
            // vertical axis steps the scroll while the window stands
            // open. The legacy `axis` event rides the notch law the
            // window_wheel doc declares (a standard notch is 15); the
            // vendored core protocol of this pin has no v5 `axis120`
            // event, and every compositor still sends the legacy
            // `axis` event beside its high-resolution twin (the
            // compat contract) — the one lane covers every wheel.
            wl_pointer::Event::Axis {
                axis,
                value,
                time: _,
            } => {
                if axis == wayland_client::WEnum::Value(wl_pointer::Axis::VerticalScroll)
                    && state.menu == MenuState::Window
                {
                    state.window_wheel(value);
                }
            }
            wl_pointer::Event::Button {
                button,
                state: button_state,
                time,
                ..
            } => {
                // The button lane lives in ONE method (night-cybergym-12):
                // the pointer and the touchscreen's touch drive the same
                // press/release law — two input surfaces, one verdict.
                // The event's own stamp rides along (night-cybergym-18):
                // it is the kernel's reading of the write, the echo
                // identity's ruler.
                state.pointer_button(button, button_state, time, ButtonOrigin::Pointer);
            }
            // The pointer left the surface: a press or a motion
            // that follows carries fresh coordinates (the enter),
            // so the stale ones are dropped — EXCEPT mid-carry: a
            // carried bubble OR a dragged console keeps its last
            // known pointer (the follow must never fall back to an
            // invented position and park the carry at the output's
            // corner — night-masterzen-3 widened the law to the
            // console carry). Under the implicit grab the
            // compositor keeps delivering to the surface that saw
            // the press anyway.
            wl_pointer::Event::Leave { .. }
                if state.carry.is_none()
                    && state.console_carry.is_none()
                    && state.window_carry.is_none()
                    && state.scroll_carry.is_none()
                    && state.resize_carry.is_none() =>
            {
                state.pointer = None;
            }
            _ => {}
        }
    }
}

/// The touchscreen's own lane (night-cybergym-12, the Wayland touch
/// lever): wl_touch drives the SAME press/release/motion law the
/// pointer does — the overlay is touch-native, no pointer emulation
/// needed. The FIRST finger on the overlay is the adopted one (one
/// overlay, one live pointer — the secondary fingers stay the apps'
/// own business): its Down is a press, its Motion the follow (the
/// ambient trails, the carries, the replay walk), its Up the release,
/// and the compositor's Cancel lifts it cleanly (never a ghost carry).
impl Dispatch<wl_touch::WlTouch, ()> for SceneState {
    fn event(
        state: &mut Self,
        _proxy: &wl_touch::WlTouch,
        event: wl_touch::Event,
        _data: &(),
        _conn: &Connection,
        _qhandle: &QueueHandle<Self>,
    ) {
        match event {
            wl_touch::Event::Down { id, x, y, time, .. } => {
                // The lane rule, pure (night-frontier-Z15): the book
                // after and the reach verdict in one answer — the
                // Kani lane proves this rule over the whole id space.
                let (book, reaches) = touch_lane(state.touch_id, id, true);
                state.touch_id = book;
                if reaches {
                    // The entry carries its own sample and stamp (the
                    // pointer's Enter law), then the press lands.
                    state.pointer_motion(x, y);
                    state.pointer_button(
                        BTN_LEFT as u32,
                        wayland_client::WEnum::Value(wl_pointer::ButtonState::Pressed),
                        time,
                        ButtonOrigin::Touch,
                    );
                }
            }
            wl_touch::Event::Motion { id, x, y, .. } => {
                if state.touch_id == Some(id) {
                    state.pointer_motion(x, y);
                }
            }
            wl_touch::Event::Up { id, time, .. } => {
                let (book, was_adopted) = touch_lane(state.touch_id, id, false);
                state.touch_id = book;
                if was_adopted {
                    state.pointer_button(
                        BTN_LEFT as u32,
                        wayland_client::WEnum::Value(wl_pointer::ButtonState::Released),
                        time,
                        ButtonOrigin::Touch,
                    );
                    state.pointer = None;
                }
            }
            wl_touch::Event::Frame => state.pointer_frame(),
            // The compositor cancels the touches (a grab, a seat
            // change): the adopted finger lifts through the same
            // release law — the desktop never inherits a ghost. The
            // cancel carries no stamp; a release is never an echo.
            wl_touch::Event::Cancel if state.touch_id.take().is_some() => {
                state.pointer_button(
                    BTN_LEFT as u32,
                    wayland_client::WEnum::Value(wl_pointer::ButtonState::Released),
                    0,
                    ButtonOrigin::Touch,
                );
                state.pointer = None;
            }
            _ => {}
        }
    }
}

impl Dispatch<crate::overlay::protocol::zwlr_layer_shell_v1::ZwlrLayerShellV1, ()> for SceneState {
    fn event(
        _state: &mut Self,
        _proxy: &crate::overlay::protocol::zwlr_layer_shell_v1::ZwlrLayerShellV1,
        _event: crate::overlay::protocol::zwlr_layer_shell_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qhandle: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<crate::overlay::protocol::zwlr_layer_surface_v1::ZwlrLayerSurfaceV1, ()>
    for SceneState
{
    fn event(
        state: &mut Self,
        _proxy: &crate::overlay::protocol::zwlr_layer_surface_v1::ZwlrLayerSurfaceV1,
        event: crate::overlay::protocol::zwlr_layer_surface_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qhandle: &QueueHandle<Self>,
    ) {
        match event {
            crate::overlay::protocol::zwlr_layer_surface_v1::Event::Configure {
                serial,
                width,
                height,
            } => {
                state.layer.ack_configure(serial);
                // night-cybergym-8: the FIRST configure — the canvas
                // sized, the world about to stand — starts the opening
                // (later configures only resize; a resize never replays
                // it). night-cybergym-13, the two doors: the brand flash
                // (the default) and the heritage black-hole birth play
                // when the [zxq] sheet names them; the world stands at
                // once otherwise, its landing banner firing with the
                // first frame (the batteries wait on "the world
                // stands", true in every mode).
                if !state.configured {
                    match state.settings.opening {
                        crate::settings::AdcOpening::BlackholeBirth => {
                            state.birth = Some(std::time::Instant::now());
                            state.birth_frame = 0;
                        }
                        crate::settings::AdcOpening::OQs
                        | crate::settings::AdcOpening::OQsLaser => {
                            state.brand = Some(std::time::Instant::now());
                            state.brand_frame = 0;
                        }
                    }
                }
                state.configured = true;
                if width > 0 && height > 0 {
                    let new_w = width as i32;
                    let new_h = height as i32;
                    if new_w != state.width || new_h != state.height {
                        state.width = new_w;
                        state.height = new_h;
                        // A resize (or the first size) re-sizes the
                        // canvas: the buffer stack is rebuilt and the
                        // bubbles are clamped back on screen.
                        state.drop_buffer();
                        let size = state.style.size;
                        for bubble in &mut state.bubbles {
                            let (x, y) = clamp_pos(bubble.x, bubble.y, new_w, new_h, size);
                            bubble.x = x;
                            bubble.y = y;
                        }
                        // The console bubble (night-masterzen-3): the
                        // FIRST configure parks it — the config's
                        // place clamped to the output, or the
                        // reserved top-right corner when the file
                        // never placed it. Later configures only
                        // re-clamp the live position: a parked
                        // console never snaps back to the corner.
                        if !state.console_set {
                            state.console = match state.console_from_config {
                                Some((x, y)) => clamp_pos(x, y, new_w, new_h, size),
                                None => console_home(new_w, size),
                            };
                            state.console_set = true;
                        } else {
                            let (x, y) =
                                clamp_pos(state.console.0, state.console.1, new_w, new_h, size);
                            state.console = (x, y);
                        }
                        // The input region follows the configure in
                        // EVERY mode (night-masterzen-1's catch):
                        // the play mode's RINGS must be applied at
                        // the first configure too — the scene ships
                        // with the empty region the surface setup
                        // commits, and the first live run of the
                        // ring gesture proved the gap (three
                        // right-clicks on a ring that was still
                        // click-through). The edit side needs it as
                        // before (the region is output-sized while
                        // carried).
                        let _ = state.apply_input_region();
                    }
                }
                if state.configured {
                    let _ = state.repaint();
                }
            }
            crate::overlay::protocol::zwlr_layer_surface_v1::Event::Closed => {
                state.closed = true;
            }
        }
    }
}
