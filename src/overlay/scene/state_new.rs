// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
//! The scene's constructor — the first state the configure's apply writes over.

use super::*;

impl SceneState {
    pub(super) fn new(
        globals: &GlobalList,
        qh: &QueueHandle<Self>,
        config: &Config,
        settings: &crate::settings::Settings,
    ) -> Result<Self, BubbleError> {
        let compositor: wl_compositor::WlCompositor =
            globals
                .bind(qh, 1..=6, ())
                .map_err(|_| BubbleError::MissingGlobal {
                    name: "wl_compositor",
                })?;
        let shm: wl_shm::WlShm = globals
            .bind(qh, 1..=1, ())
            .map_err(|_| BubbleError::MissingGlobal { name: "wl_shm" })?;
        let shell: crate::overlay::protocol::zwlr_layer_shell_v1::ZwlrLayerShellV1 = globals
            .bind(qh, 1..=4, ())
            .map_err(|_| BubbleError::MissingGlobal {
                name: "zwlr_layer_shell_v1",
            })?;
        // The seat is OPTIONAL: a session without one still renders
        // (play mode needs no pointer), it just cannot edit. The
        // refusal for a seatless session would be a lie — the bubbles
        // work, the carry does not. The seat is only BOUND here: the
        // pointer object itself waits for the seat's capability
        // event (a get_pointer on a seat that never advertised one
        // is a protocol error — the headless CI seats advertise
        // none, and the first M2 push died on exactly that).
        let _seat: Option<wl_seat::WlSeat> = globals.bind(qh, 1..=9, ()).ok();

        // The display's own refresh (night-caffeine-3, the adaptive
        // frame law): the output is bound OPTIONALLY like the seat —
        // a session with no output global (headless CI) keeps the
        // fallback pace — and the proxy is KEPT ALIVE in the state (a
        // dropped wl_output sends its release and the compositor
        // stops speaking modes). The Mode events ride the dispatch in
        // dispatch_globals; the frame paces read the latest CURRENT
        // mode through state.frame_ms().
        let output: Option<wl_output::WlOutput> = globals.bind(qh, 1..=4, ()).ok();

        // The cursor-shape manager (night-cybergym-15, the finger
        // cursor): OPTIONAL the same way — a compositor that does
        // not implement wp_cursor_shape_manager_v1 simply never
        // binds it, and the cursor stays the compositor's own
        // default. The device proxy waits for the seat's pointer
        // capability (get_pointer needs the LIVE wl_pointer), so
        // only the MANAGER is bound here; the capability dispatch
        // does the rest. The shape rides set_shape(serial, Pointer)
        // on every wl_pointer Enter — the compositor resolves the
        // shape against ITS OWN cursor theme, so the finger lands
        // whatever the OS theme spells (the protocol's own promise:
        // the theme is the compositor's business, the client sends
        // a NAME, never pixels — zero new syscalls, the request
        // rides the socket lane the scene already owns).
        let cursor_shape_manager: Option<
        crate::overlay::protocol::cursor_shape::wp_cursor_shape_manager_v1::WpCursorShapeManagerV1,
    > = globals.bind(qh, 1..=1, ()).ok();

        let surface = compositor.create_surface(qh, ());

        // The EMPTY input region: play mode is click-through before
        // the first frame ever lands (the owner's first law). The
        // edit mode swaps in the whole output later.
        let empty_region: wl_region::WlRegion = compositor.create_region(qh, ());
        surface.set_input_region(Some(&empty_region));
        empty_region.destroy();

        let layer = shell.get_layer_surface(
            &surface,
            None,
            crate::overlay::protocol::zwlr_layer_shell_v1::Layer::Top,
            "zenictra".to_string(),
            qh,
            (),
        );
        // Anchored to ALL four edges with size (0, 0): the
        // compositor fills the output and configures with its full
        // size — the scene's canvas.
        let edges = crate::overlay::protocol::zwlr_layer_surface_v1::Anchor::Top
            .union(crate::overlay::protocol::zwlr_layer_surface_v1::Anchor::Left)
            .union(crate::overlay::protocol::zwlr_layer_surface_v1::Anchor::Right)
            .union(crate::overlay::protocol::zwlr_layer_surface_v1::Anchor::Bottom);
        layer.set_anchor(edges);
        layer.set_margin(0, 0, 0, 0);
        layer.set_exclusive_zone(-1);
        layer.set_keyboard_interactivity(
            crate::overlay::protocol::zwlr_layer_surface_v1::KeyboardInteractivity::None,
        );
        layer.set_size(0, 0);
        surface.commit();

        // The live style is the SETTINGS' own law (night-masterzen-2,
        // oQs-ZADC): the shape, size, opacity, and the active color ride
        // the settings store; the gradient's END is the THEME's own
        // (night-masterzen-4: the whole-look pair wins at boot — the
        // default theme's pair IS the shipped constants, the
        // night-cybergym-6 oQs DEEP pair a fresh install paints;
        // a picked theme's end rides every boot after, the color
        // lane's start refinement layered on top).
        let style = SceneStyle {
            shape: settings.style,
            gradient_start: settings.color,
            gradient_end: settings.theme.pair().1,
            opacity: settings.opacity,
            size: settings.size_px,
            edit_mode: false,
        };
        Ok(Self {
            qh: qh.clone(),
            surface,
            layer,
            compositor,
            shm,
            cursor_shape_manager,
            slots: Vec::new(),
            slot_cursor: 0,
            width: 0,
            height: 0,
            configured: false,
            closed: false,
            bubbles: config.bubbles.clone(),
            pressed: BTreeSet::new(),
            carry: None,
            drops: Vec::new(),
            selected: None,
            pointer: None,
            pointer_bound: false,
            pointer_dispatch_sink: None,
            cursor_device: None,
            pointer_enter_serial: 0,
            cursor_finger: None,
            cursor_pixel: None,
            touch_bound: false,
            touch_id: None,
            edit_mode: false,
            edit_scope_next: EditScope::Float,
            hidden: false,
            style,
            right_presses: std::collections::VecDeque::new(),
            edit_toggle_pending: false,
            pointer_replays: Vec::new(),
            replay_buffer: Vec::new(),
            replaying: false,
            pass_through: false,
            echo_window: None,
            echo_drops: 0,
            clock: std::time::Instant::now(),
            birth: None,
            birth_frame: 0,
            birth_landed: false,
            brand: None,
            brand_frame: 0,
            // The adaptive frame law's seed (night-caffeine-3): 0 mHz
            // — silent until the output's mode event names the
            // display's own refresh; the fallback pace rides until
            // then, so the tests and the headless seats never drift.
            output,
            display_refresh_mhz: 0,
            motion_us: 0,
            motion_step: 0,
            rim_us: 0,
            rim_step: 0,
            horizon: HorizonSeesaw::new(),
            clock_mark: std::time::Instant::now(),
            window_closing: None,
            farewell: None,
            farewell_frame: 0,
            window_hover: None,
            // The window stands open from the boot itself
            // (night-cybermaster-5, [`MenuState::BOOT`]): `on`
            // means the controls are THERE, no console click
            // needed.
            menu: MenuState::BOOT,
            settings: settings.clone(),
            adc_dirty: false,
            kbd_form: None,
            selected_key: 1,
            edit_notices: Vec::new(),
            active_session: None,
            deleted_bubble: None,
            loaded_layout: None,
            loaded_name: None,
            layout_edit: None,
            // The console's live position waits for the first
            // configure (the output's size is the corner's other
            // half); the config's parked place seeds it there.
            console: config.console.unwrap_or((0, 0)),
            console_from_config: config.console,
            console_set: false,
            console_carry: None,
            console_drop: None,
            // The window's live origin waits for its first open (the
            // parked place, else the center — measured then); the
            // drag-by-header lane moves it from there.
            window_pos: None,
            window_pending: false,
            window_last_paint: None,
            window_scroll: 0,
            scroll_carry: None,
            resize_carry: None,
            window_height: None,
            window_blank: false,
            window_from_config: config.window,
            window_carry: None,
            // adaptive-oQs-v7 (night-cafe-9): the freeze lane's
            // clocks start cold — nothing held, nothing frozen.
            window_press_at: None,
            window_frozen: false,
            window_release_at: None,
            window_drop: None,
            window_press: None,
            // The surface ships with the setup's own EMPTY region
            // (play mode is click-through before the first
            // configure) — the record starts there, and the first
            // configure's apply writes the law's real rects over it.
            region_applied: Vec::new(),
        })
    }
}
