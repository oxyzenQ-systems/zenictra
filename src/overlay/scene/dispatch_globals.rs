// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
//! The compositor's own Dispatch arms — the registry, the shm pool, the buffers, the seat.

use super::*;

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for SceneState {
    fn event(
        _state: &mut Self,
        _proxy: &wl_registry::WlRegistry,
        _event: wl_registry::Event,
        _data: &GlobalListContents,
        _conn: &Connection,
        _qhandle: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_compositor::WlCompositor, ()> for SceneState {
    fn event(
        _state: &mut Self,
        _proxy: &wl_compositor::WlCompositor,
        _event: wl_compositor::Event,
        _data: &(),
        _conn: &Connection,
        _qhandle: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_shm::WlShm, ()> for SceneState {
    fn event(
        _state: &mut Self,
        _proxy: &wl_shm::WlShm,
        _event: wl_shm::Event,
        _data: &(),
        _conn: &Connection,
        _qhandle: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_shm_pool::WlShmPool, ()> for SceneState {
    fn event(
        _state: &mut Self,
        _proxy: &wl_shm_pool::WlShmPool,
        _event: wl_shm_pool::Event,
        _data: &(),
        _conn: &Connection,
        _qhandle: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_buffer::WlBuffer, ()> for SceneState {
    fn event(
        state: &mut Self,
        proxy: &wl_buffer::WlBuffer,
        event: wl_buffer::Event,
        _data: &(),
        _conn: &Connection,
        _qhandle: &QueueHandle<Self>,
    ) {
        // The release lane (night-cybergym-5, the drag-glitch fix):
        // the compositor has finished reading the buffer, so its slot
        // is free to draw into again. The buffer proxies identify
        // their slot by object id — the one lane the single-buffer
        // renderer never listened to, and the reason its repaints
        // could tear mid-read while the window dragged.
        if let wl_buffer::Event::Release = event
            && let Some(slot) = state
                .slots
                .iter_mut()
                .find(|slot| slot.buffer.id() == proxy.id())
        {
            slot.busy = false;
        }
    }
}

impl Dispatch<wl_surface::WlSurface, ()> for SceneState {
    fn event(
        _state: &mut Self,
        _proxy: &wl_surface::WlSurface,
        _event: wl_surface::Event,
        _data: &(),
        _conn: &Connection,
        _qhandle: &QueueHandle<Self>,
    ) {
    }
}

// The output's own dispatch (night-caffeine-3, the adaptive frame
// law): the Mode events carry the display's refresh in millihertz —
// the scene's frame paces read the latest CURRENT mode through
// state.frame_ms(), the floor law in state.rs's display_frame_ms. A
// silent output (headless, virtual) keeps the 0 default and the
// fallback pace; Geometry/Scale/Done ride past untouched.
impl Dispatch<wl_output::WlOutput, ()> for SceneState {
    fn event(
        state: &mut Self,
        _proxy: &wl_output::WlOutput,
        event: wl_output::Event,
        _data: &(),
        _conn: &Connection,
        _qhandle: &QueueHandle<Self>,
    ) {
        if let wl_output::Event::Mode { flags, refresh, .. } = event
            && let wayland_client::WEnum::Value(flags) = flags
            && flags.contains(wl_output::Mode::Current)
        {
            state.display_refresh_mhz = refresh.max(0) as u32;
        }
    }
}

impl Dispatch<wl_region::WlRegion, ()> for SceneState {
    fn event(
        _state: &mut Self,
        _proxy: &wl_region::WlRegion,
        _event: wl_region::Event,
        _data: &(),
        _conn: &Connection,
        _qhandle: &QueueHandle<Self>,
    ) {
    }
}

// The cursor-shape lane's no-op dispatches (night-cybergym-15): the
// manager and the device carry NO events — the whole lane is
// client-to-compositor requests (one get_pointer, one set_shape per
// enter). The impls exist so the proxies can ride the scene's queue
// like every other object.
impl
    Dispatch<
        crate::overlay::protocol::cursor_shape::wp_cursor_shape_manager_v1::WpCursorShapeManagerV1,
        (),
    > for SceneState
{
    fn event(
        _state: &mut Self,
        _proxy: &crate::overlay::protocol::cursor_shape::wp_cursor_shape_manager_v1::WpCursorShapeManagerV1,
        _event: crate::overlay::protocol::cursor_shape::wp_cursor_shape_manager_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qhandle: &QueueHandle<Self>,
    ) {
    }
}

impl
    Dispatch<
        crate::overlay::protocol::cursor_shape::wp_cursor_shape_device_v1::WpCursorShapeDeviceV1,
        (),
    > for SceneState
{
    fn event(
        _state: &mut Self,
        _proxy: &crate::overlay::protocol::cursor_shape::wp_cursor_shape_device_v1::WpCursorShapeDeviceV1,
        _event: crate::overlay::protocol::cursor_shape::wp_cursor_shape_device_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qhandle: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_seat::WlSeat, ()> for SceneState {
    fn event(
        state: &mut Self,
        proxy: &wl_seat::WlSeat,
        event: wl_seat::Event,
        _data: &(),
        _conn: &Connection,
        qhandle: &QueueHandle<Self>,
    ) {
        // The pointer is bound ONLY when the seat advertises the
        // capability — the Wayland contract: get_pointer on a seat
        // that never had one is a protocol error that kills the whole
        // connection (the headless CI seats advertise none, and the
        // first M2 push lost every player spawn to exactly that).
        // The edit lane simply stays closed on a pointerless seat;
        // play mode is unaffected — it receives no pointer events by
        // construction. Bound exactly once, whatever the seat
        // re-announces.
        if let wl_seat::Event::Capabilities { capabilities } = event
            && let wayland_client::WEnum::Value(caps) = capabilities
        {
            if caps.contains(wl_seat::Capability::Pointer) && !state.pointer_bound {
                state.pointer_bound = true;
                let pointer = proxy.get_pointer(qhandle, ());
                // The cursor lane's own device (night-cybergym-15):
                // the manager's get_pointer needs the LIVE wl_pointer,
                // so the device is born HERE, beside the pointer's
                // own bind — one proxy, one lane, and only where the
                // compositor advertised the manager at all (an honest
                // non-holder keeps the default cursor, the lane
                // degrades to nothing).
                state.cursor_device = state
                    .cursor_shape_manager
                    .as_ref()
                    .map(|m| m.get_pointer(&pointer, qhandle, ()));
                // The proxy's own dispatch is a no-op (the device
                // carries no events) — the () data rides the same
                // shape every scene proxy carries.
                state.pointer_dispatch_sink = Some(pointer);
            }
            // The touchscreen's own lane (night-cybergym-12): a seat
            // that advertises touch binds the touch object under the
            // same once-only law — the overlay answers fingers
            // natively, whatever the pointer lane does.
            if caps.contains(wl_seat::Capability::Touch) && !state.touch_bound {
                state.touch_bound = true;
                proxy.get_touch(qhandle, ());
            }
        }
    }
}
