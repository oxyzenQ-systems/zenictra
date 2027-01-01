// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
//! The scene's own state — every live field of the overlay, and the shared-memory mapping record.

use super::*;

/// The compositor-visible state: every proxy plus the buffer, the
/// bubbles, and the edit lane. Not Clone — one surface, one state.
pub(super) struct SceneState {
    pub(super) qh: QueueHandle<Self>,
    pub(super) surface: wl_surface::WlSurface,
    pub(super) layer: crate::overlay::protocol::zwlr_layer_surface_v1::ZwlrLayerSurfaceV1,
    pub(super) compositor: wl_compositor::WlCompositor,
    pub(super) shm: wl_shm::WlShm,
    /// The draw slots (night-cybergym-5, the drag-glitch fix): two
    /// buffers minimum, ping-ponged — a slot is BUSY from its attach
    /// until the compositor's `wl_buffer.release` frees it, so the
    /// renderer never rewrites pixels the compositor may still be
    /// reading (the single-buffer tear the owner watched as the
    /// window's contents glitching mid-drag). Grows to
    /// [`MAX_BUFFER_SLOTS`] when a compositor is slow to release;
    /// beyond the cap the round-robin reuses the oldest slot — a
    /// degraded frame beats a dead renderer, and the honest path
    /// (release-synced double buffering) is the norm.
    pub(super) slots: Vec<SceneBuffer>,
    /// The round-robin cursor over [`Self::slots`] — the next
    /// repaint starts its free-slot search here.
    pub(super) slot_cursor: usize,
    pub(super) width: i32,
    pub(super) height: i32,
    /// True after the first configure was acked (the layer-shell
    /// contract: no buffer may attach before that).
    pub(super) configured: bool,
    pub(super) closed: bool,
    /// The scene's bubbles — LIVE positions (a carry moves the live
    /// copy; the caller persists the drop).
    pub(super) bubbles: Vec<crate::config::Bubble>,
    /// The keys currently down (press feedback).
    pub(super) pressed: BTreeSet<crate::keys::Key>,
    /// The carried bubble (edit mode's attach lane), if any.
    pub(super) carry: Option<Carry>,
    /// The completed carries, waiting for [`Scene::take_drops`].
    pub(super) drops: Drops,
    /// The edit mode's selection: the last bubble pressed (the green
    /// ring, the rebind lane's target). It stands until another
    /// bubble is pressed, the empty scene is pressed, or the mode
    /// ends — there is no clock on it.
    pub(super) selected: Option<crate::keys::Key>,
    /// The pointer's last known position. Play mode receives ring
    /// events since night-masterzen-1 (the gesture lane) — not only
    /// the edit mode's carries.
    pub(super) pointer: Option<(f64, f64)>,
    /// True once the seat's capability event advertised a pointer and
    /// the pointer object was bound. The capability may re-announce;
    /// the bind happens exactly once per scene.
    pub(super) pointer_bound: bool,
    /// The bound wl_pointer proxy itself, kept alive for the scene's
    /// whole life (the cursor lane's device holds its own reference
    /// via get_pointer; the seat's capability dispatch hands the
    /// proxy here so the object never drops while the seat speaks).
    pub(super) pointer_dispatch_sink: Option<wl_pointer::WlPointer>,
    /// The cursor-shape lane (night-cybergym-15, the owner's ask:
    /// a click on a zenictra bubble must wear the FINGER cursor —
    /// "the cursor should change to the shape of a finger clicking"
    /// — whatever the OS theme, Wayland only): the manager is bound
    /// once when the pointer binds, and every wl_pointer Enter
    /// carries the enter's own serial forward into set_shape, the
    /// protocol's contract (a serial that does not match the latest
    /// enter is silently ignored). The device proxy is created in
    /// the seat's capability dispatch (the manager's get_pointer
    /// needs the LIVE wl_pointer), so the field is Option — None
    /// until the seat advertises a pointer on a compositor that
    /// implements wp_cursor_shape_manager_v1. Compositors without
    /// the extension never bind the manager: the lane degrades to
    /// the compositor's own default cursor, never a failure (the
    /// honest non-holder law the protocol module's doc names).
    pub(super) cursor_shape_manager: Option<
        crate::overlay::protocol::cursor_shape::wp_cursor_shape_manager_v1::WpCursorShapeManagerV1,
    >,
    pub(super) cursor_device: Option<
        crate::overlay::protocol::cursor_shape::wp_cursor_shape_device_v1::WpCursorShapeDeviceV1,
    >,
    /// The serial of the LAST wl_pointer Enter (the cursor lane's
    /// own book): set_shape's serial argument must match it, so the
    /// Enter handler records it before the shape request rides.
    pub(super) pointer_enter_serial: u32,
    /// The cursor lane's shape book (night-cafe-1, the dynamic
    /// cursor): the hand/arrow verdict last REQUESTED (so a pointer
    /// that stays over the same kind of surface never re-requests),
    /// and the pixel it was judged at (the verdict re-runs once per
    /// crossed pixel while the window stands open, never per motion
    /// event — a 1000 Hz mouse crossing one pixel pays one verdict).
    pub(super) cursor_finger: Option<bool>,
    pub(super) cursor_pixel: Option<(i32, i32)>,
    /// True once the seat's capability event advertised touch and
    /// the touch object was bound (night-cybergym-12, the touch lane):
    /// a touchscreen drives the same press/release/motion lanes the
    /// mouse does — the overlay is no longer pointer-only. Bound
    /// exactly once, whatever the seat re-announces.
    pub(super) touch_bound: bool,
    /// The adopted touch's id (night-cybergym-12): the FIRST finger on
    /// the overlay drives its lanes (one overlay, one live pointer —
    /// the secondary fingers are the apps' own business); None while
    /// no adopted finger stands. The id is the compositor's own.
    pub(super) touch_id: Option<i32>,
    /// The edit flag (the ring color and the input region both ride
    /// it).
    pub(super) edit_mode: bool,
    /// The scope the NEXT edit-mode entry carries — the door's own
    /// ask, drained by the player's toggle (the gesture writes
    /// Float, the window rows write their door's scope).
    pub(super) edit_scope_next: EditScope,
    /// The hidden flag (the buffer detaches; presentation stops).
    pub(super) hidden: bool,
    pub(super) style: SceneStyle,
    /// The right-click cadence's press times, ms since the scene's
    /// clock started (the edit gesture, night-masterzen-1 — the
    /// owner's ask: three right-clicks near a bubble, no terminal,
    /// no key).
    pub(super) right_presses: std::collections::VecDeque<u64>,
    /// The cadence's verdict, waiting for the player's loop top (the
    /// scene cannot toggle the mode itself — the session owns it).
    pub(super) edit_toggle_pending: bool,
    /// The play-mode pass-through replays, waiting for the player
    /// (the scene does not own the injector). A real gesture that
    /// landed on a ring is replayed on the virtual pointer so the
    /// app below receives it. Under the deferral law (the kwin
    /// wedge) the queue is only ever handed a gesture the real
    /// release ALREADY closed — [`SceneState::replay_buffer`] holds
    /// the open shape until then.
    pub(super) pointer_replays: Vec<PointerReplay>,
    /// The open gesture's own recording (night-cybergym-17's second
    /// report, the deferral law): a press that landed on a ring
    /// opens a gesture (press + every motion of the held button);
    /// the real release closes it and hands the WHOLE shape to the
    /// queue in one atomic write — the synthetic press never rides
    /// while the real button is still held (two downs on one seat
    /// pointer at once is the wire shape that wedged kwin's button
    /// accounting and froze the owner's desktop).
    pub(super) replay_buffer: Vec<PointerReplay>,
    /// True while a gesture is open (a replayed press awaiting its
    /// release — the implicit grab keeps delivering the held
    /// button's motions here).
    pub(super) replaying: bool,
    /// True while the player empties the input region for a replay
    /// press (the synthetic press must fall through to the app
    /// below). The flag feeds [`input_rects`]; the player restores
    /// it before the synthetic release (the schedule law,
    /// night-cybergym-18 — `overlay::pass_through`).
    pub(super) pass_through: bool,
    /// The echo window (night-cybergym-18): the kernel-clock
    /// milliseconds the player stamped around its own synthetic
    /// press and release. A LEFT Button(down) whose stamp lies inside
    /// it is the overlay's own press coming home, whatever the flag
    /// above reads when the event is dispatched — the second net
    /// behind [`echo_verdict`] (the window flag is only true while
    /// the player is inside the drain; an echo dispatched after it
    /// closed would otherwise read as a real press and arm the loop
    /// the owner's desktop froze on).
    pub(super) echo_window: Option<(u32, u32)>,
    /// How many presses the two echo nets dropped — the verbose
    /// lane's own ledger.
    pub(super) echo_drops: u64,
    /// The input region the surface last committed, as the pure
    /// law's own rects (night-cybergym-10, the region resync law's
    /// baseline). The region is a Wayland PROPERTY with no read
    /// back: every mode lane mutates the state the law reads and
    /// must remember to reapply — and a single lane that ever
    /// forgets leaves the surface holding a stale shape (the live
    /// session's one-way ratchet, twice: window switching dead
    /// until the player died, the cursor unable to reach anything
    /// while the bubbles still answered). The resync lane compares
    /// the law's rects against this record every loop tick and
    /// reasserts the region on a difference — a missed apply cannot
    /// outlive one loop iteration.
    pub(super) region_applied: Vec<(i32, i32, i32, i32)>,
    /// The scene's own clock, the cadence window's timebase.
    pub(super) clock: std::time::Instant,
    /// The black-hole birth's start (night-cybergym-8, the owner's
    /// ask): Some while the welcome sequence runs — set at the FIRST
    /// configure (the canvas's size known, the world about to stand),
    /// cleared at its end or its skip. None afterwards and for every
    /// re-configure (a resize never rebirths).
    pub(super) birth: Option<std::time::Instant>,
    /// The birth's last painted frame (elapsed / BIRTH_FRAME_MS) —
    /// the tick's own pace gate, so the animation repaints at 30 fps
    /// and the poll's wake asks exactly for the next frame.
    pub(super) birth_frame: u64,
    /// The welcome's landing flag (night-cybergym-8): true exactly
    /// once, when the sequence ends — by its clock or its skip. The
    /// player drains it into the landing banner line the measuring
    /// batteries wait for (a parked player is quiet; a birthing one
    /// is a bounded startup, and the batteries' windows open after
    /// the landing).
    pub(super) birth_landed: bool,
    /// The bound wl_output proxy, kept alive for the scene's whole
    /// life (night-caffeine-3): a dropped wl_output sends its release
    /// and the compositor stops speaking modes — the adaptive frame
    /// law would go silent with it. None on a session with no output
    /// global at all (headless CI) — the fallback pace rides.
    pub(super) output: Option<wl_output::WlOutput>,
    /// The brand flash's start (night-cybergym-13): Some while the
    /// opening runs — set at the FIRST configure like the birth,
    /// cleared at its end or its skip. None afterwards and for every
    /// re-configure (a resize never re-flashes).
    pub(super) brand: Option<std::time::Instant>,
    /// The brand flash's last painted frame (elapsed / the adaptive
    /// frame pace) — the tick's own pace gate.
    pub(super) brand_frame: u64,
    /// The display's refresh, millihertz, from the bound wl_output's
    /// mode event (night-caffeine-3, the adaptive frame law): the
    /// compositor's own number, never a hardcoded 60. 0 while the
    /// compositor has not named a mode (headless sessions, virtual
    /// outputs) — the fallback pace rides then, zero drift for the
    /// tests and the silent seats.
    pub(super) display_refresh_mhz: u32,
    /// The press motion's phase accumulator, MICROSECONDS
    /// (night-cybergym-13; night-cafe-4's wall-clock law): advanced
    /// only while a key or a window cell is held — by MEASURED wall
    /// time, never by loop passes (the per-pass `+= frame` raced the
    /// phase at pointer-event speed, the held halo flickering
    /// through every interaction), so the four motions loop on the
    /// sheet's choice at the display's own pace whatever the loop's.
    pub(super) motion_us: u64,
    /// The motion's last painted frame step (elapsed / the frame
    /// pace) — the tick's own pace gate.
    pub(super) motion_step: u64,
    /// The window border's ambient clock, MICROSECONDS
    /// (night-cafe-1; night-cafe-4's wall-clock law): advanced by
    /// MEASURED wall time while the window is open — the per-pass
    /// `+= RIM_TICK_MS` raced the crest at loop speed, its phase
    /// teleporting through every drag and scroll (the border's
    /// "micro blink" the owner's eye named); the wall clock walks
    /// the crest at its designed 13.5 s turn whatever the loop's
    /// cadence.
    pub(super) rim_us: u64,
    /// The rim's last painted tick step (elapsed / RIM_TICK_MS) —
    /// the repaint's own pace gate, so a fast loop never repaints
    /// the window faster than the crest's own tick.
    pub(super) rim_step: u64,
    /// The blackhole's see-saw (night-cybermaster-4): the event
    /// horizon's line's scheduler, advanced by the same measured
    /// wall time as the rim's clock while the window stands open
    /// and unfrozen — a frozen drag holds the lever mid-swing and
    /// the schedule resumes where it stood.
    pub(super) horizon: HorizonSeesaw,
    /// The accumulator clocks' wall anchor (night-cafe-4): the
    /// Instant the last tick measured from — the rim and the motion
    /// accumulate the REAL elapsed time between passes, in
    /// microseconds (the millisecond grid would lose half the
    /// clock at a 1000 Hz pointer's pass rate).
    pub(super) clock_mark: std::time::Instant,
    /// The floating window's close fade (night-cybergym-12): the
    /// moment the close row was pressed — the panel eases out over
    /// [`WINDOW_FADE_MS`] and the menu folds at the end. None while
    /// no fade runs.
    pub(super) window_closing: Option<std::time::Instant>,
    /// The farewell's start (night-cafe-3, the owner's ask: the
    /// opening cinematic shows TWICE, start to turn-off): Some
    /// while the goodbye runs — armed by the turn-off row (the GUI
    /// button's lane; the CLI `off` keeps its synchronous exit, the
    /// scripted contract the supermassive battery caught the first
    /// deferred cut breaking on three of six seats), the oQs
    /// opening replayed as the leaving word. The
    /// word alone owns the canvas while it lives and the input
    /// region is EMPTY (the goodbye is inert — nothing fires,
    /// nothing moves); the scene closes at the word's own bound.
    /// None while no goodbye runs.
    pub(super) farewell: Option<std::time::Instant>,
    /// The farewell's last painted frame (elapsed / the adaptive
    /// frame pace) — the tick's own pace gate.
    pub(super) farewell_frame: u64,
    /// The oQs-control's menu stack (night-masterzen-2, oQs-ZADC): the
    /// open menu state — modal, any press resolves it.
    pub(super) menu: MenuState,
    /// The live oQs-ZADC settings (night-masterzen-2): the sheet's
    /// pills mutate these realtime; the player polls the dirty flag
    /// and saves (hash + verify) on its own loop.
    pub(super) settings: crate::settings::Settings,
    /// True when the settings changed since the player's last
    /// persist (the save lane's trigger).
    pub(super) adc_dirty: bool,
    /// The window's own keyboard form (night-cybercryo-2): Some
    /// while a lane holds a typed buffer — the lane, the buffer,
    /// and any standing refusal's blink phase. Every OTHER window
    /// action resolves it (the click IS the intent marker; one
    /// lane at a time).
    pub(super) kbd_form: Option<KbdForm>,
    /// The selected key row (night-cybercryo-2): the bubble the
    /// keyboard's confirm edits — the clicked key-x row writes
    /// it, the default 1.
    pub(super) selected_key: usize,
    /// The keyboard's verbose notices (the edit form's own lane,
    /// carried), queued for the player's println — the terminal's
    /// own honest lane ("not only the verbose lane should tell
    /// about invalid input").
    pub(super) edit_notices: Vec<String>,
    /// The ACTIVE session's name (night-masterzen-3): set by a
    /// save (the name it saved under) and by a load (the name it
    /// loaded); None while the live setup belongs to no session.
    pub(super) active_session: Option<String>,
    /// The deleted bubble's key, queued for the player's config
    /// write exactly like a drop (the window's del lanes).
    pub(super) deleted_bubble: Option<crate::keys::Key>,
    /// A loaded session's layout, queued for the player's config
    /// write (the session pill's load lane — the bubbles swapped
    /// live, the file follows on the player's loop).
    pub(super) loaded_layout: Option<Vec<crate::config::Bubble>>,
    /// The loaded session's name (night-cybergym-12, the honest
    /// ledger): the pill that was pressed — the player's load banner
    /// names it (the old line said only "the session loaded", four
    /// loads in a row read as one lying line).
    pub(super) loaded_name: Option<String>,
    /// The window's layout edit (night-masterzen-3), queued for
    /// the player's config write: the whole live layout (an
    /// add-bubble, a del-bubble, or a save-setup) — the config
    /// follows on the player's loop, the same lane a session load
    /// rides.
    pub(super) layout_edit: Option<Vec<crate::config::Bubble>>,
    /// The console bubble's LIVE position (night-masterzen-3): the
    /// config's parked place once the configure sized the output,
    /// the reserved top-right corner when the file never placed
    /// it, and wherever the owner is dragging it mid-stroke.
    pub(super) console: (i32, i32),
    /// The config's parked console place, verbatim (the live
    /// position's first-configure seed).
    pub(super) console_from_config: Option<(i32, i32)>,
    /// True once the first configure parked the console (the seed
    /// happens once; a resize only re-clamps the live position).
    pub(super) console_set: bool,
    /// The console bubble's live drag (night-masterzen-3) — see
    /// [`ConsoleCarry`]. The carry exists only while the button is
    /// held.
    pub(super) console_carry: Option<ConsoleCarry>,
    /// The parked console's config write, queued for the player
    /// exactly like a bubble's drop.
    pub(super) console_drop: Option<(i32, i32)>,
    /// The oQs-control window's live origin (night-cybergym-3): the
    /// dragged-or-parked top-left; None while it never moved (the
    /// parked-from-config or centered derivation answers then).
    pub(super) window_pos: Option<(i32, i32)>,
    /// The config's parked window place, verbatim (the live
    /// origin's first-open seed).
    pub(super) window_from_config: Option<(i32, i32)>,
    /// The oQs-control window's live drag — see [`WindowCarry`]. The
    /// carry exists only while the button is held.
    pub(super) window_carry: Option<WindowCarry>,
    /// adaptive-oQs-v7's confirm clock (night-cafe-9, the owner's
    /// method): the grip press's own instant. The freeze engages
    /// past its confirm window; the settle clears it — a release
    /// inside the window never froze anything.
    pub(super) window_press_at: Option<std::time::Instant>,
    /// adaptive-oQs-v7's verdict (night-cafe-9): true while the
    /// window's heavy effects stand still — the rim's clock and its
    /// ambient beats frozen, the drag's own paced paints carrying
    /// the move alone. Cleared by the release lag's tick.
    pub(super) window_frozen: bool,
    /// adaptive-oQs-v7's release clock (night-cafe-9): the frozen
    /// drag's release instant — the unfreeze lag's only input,
    /// recorded by the settle when a frozen drag ends.
    pub(super) window_release_at: Option<std::time::Instant>,
    /// The resize's cover (night-cybermaster-4, the owner's
    /// follow-up: the contents go blank black and freeze while the
    /// height is resized, the cover lifting 200 ms after the
    /// release): true while the panel's interior paints its own
    /// black alone - no backdrop, rows, cells or furniture, the rim
    /// and its (frozen) crest alone beside it. Rises when the freeze
    /// ENGAGES under a resize carry (a move's confirm never covers),
    /// holds through the release lag, clears when the window lives
    /// again — `cover_step`'s verdict, read by the paint.
    pub(super) window_blank: bool,
    /// The window drag's paint coalescing (night-cybergym-4, the
    /// "electric shock" glitch fix): true when a motion moved the window
    /// and the frame has not painted it yet — the Frame event (the
    /// compositor's own batch boundary) flushes it.
    pub(super) window_pending: bool,
    /// The last window-drag paint's instant (the pace law's clock).
    pub(super) window_last_paint: Option<std::time::Instant>,
    /// The window's live scroll (night-cybergym-4, the frame law):
    /// the content's offset inside the viewport, clamped to the
    /// scroll max — the wheel and the panel-drag lane own it, the
    /// open resets it, and every content change re-clamps it.
    pub(super) window_scroll: i32,
    /// The panel-drag scroll carry (night-cybergym-4): a press on
    /// the panel's own body (not a cell, not the grip) — see
    /// [`ScrollCarry`]. The click-versus-drag verdict rides the
    /// release (a moved one scrolled; an unmoved one is the desktop's
    /// own click, swallowed — night-cybergym-5 retired the resolve:
    /// only the window's own verbs close it).
    pub(super) scroll_carry: Option<ScrollCarry>,
    /// The window's height-only resize carry (night-cybergym-5): a
    /// press on the panel's bottom-edge grip — see
    /// [`ResizeCarry`]. The width is never resizable (the
    /// fixed-frame law); the release settles the height where the
    /// finger left it (session-only — the park, not the height,
    /// persists).
    pub(super) resize_carry: Option<ResizeCarry>,
    /// The window's live height override (night-cybergym-5): Some
    /// once the owner has dragged the bottom grip; the surface
    /// build clamps it to the MIN..=MAX band every frame.
    pub(super) window_height: Option<i32>,
    /// The parked window's config write, queued for the player
    /// exactly like a console drop.
    pub(super) window_drop: Option<(i32, i32)>,
    /// The window's pressed cell (the premium touch's state — the
    /// paint reads the ACTION, the release clears it).
    pub(super) window_press: Option<SheetAction>,
    /// The window's HOVERED cell (night-cafe-5, the owner's
    /// Option B pick): the cell's ACTION under the pointer while no
    /// press owns the lane — the plate lifts one pixel and its
    /// bevel brightens, the press law's quiet sibling. None while
    /// the pointer is off the cells or a press stands.
    pub(super) window_hover: Option<SheetAction>,
}

/// A memfd-backed, mmap-ed ARGB8888 pixel buffer shared with the
/// compositor through wl_shm (the bubble lane's shape, sized to the
/// whole output).
pub(super) struct ShmMapping {
    pub(super) ptr: *mut u8,
    pub(super) len: usize,
}

// SAFETY: the mapping is only ever touched from the thread that owns
// the Scene (single-threaded event queue).
unsafe impl Send for ShmMapping {}
unsafe impl Sync for ShmMapping {}

impl Drop for ShmMapping {
    fn drop(&mut self) {
        // SAFETY: the pointer and length are exactly what mmap
        // returned; the pool (dropped before this, per the field
        // order in SceneState) no longer references the memory.
        unsafe {
            libc::munmap(self.ptr as *mut libc::c_void, self.len);
        }
    }
}

/// The fallback frame pace, ms: the 60 Hz grid the animation consts
/// were cut on — the pace every compositor-silent session and every
/// test rides (night-caffeine-3's adaptive law never drifts where no
/// mode number exists).
const DEFAULT_FRAME_MS: u64 = 16;

/// The adaptive frame pace, whole milliseconds (night-caffeine-3):
/// the display's OWN frame interval from its mode's refresh — the
/// compositor's number, not a hardcoded 60. The floor law: the pace
/// never sits SLOWER than the display can show (a 16 ms pace on a
/// 120 Hz screen wastes every second vblank): 60 Hz -> 16 ms,
/// 90 -> 11, 120 -> 8, 144 -> 6, 165 -> 6, 240 -> 4, 300 -> 3 —
/// floored to the ms grid, clamped 1..=16 (sub-millisecond displays
/// ride 1, sub-60 displays ride 16; the compositor coalesces either
/// way, and every animation's position is computed from elapsed
/// time, so the pace touches smoothness, never the timeline). A
/// silent mode (0 mHz) rides the fallback: zero drift where no
/// number exists. Pure — pinned by the refresh tests.
pub(super) fn display_frame_ms(refresh_mhz: u32) -> u64 {
    match refresh_mhz {
        0 => DEFAULT_FRAME_MS,
        _ => (1_000_000 / u64::from(refresh_mhz)).clamp(1, DEFAULT_FRAME_MS),
    }
}

impl SceneState {
    /// The scene's live frame pace: the display's own interval (the
    /// adaptive law) or the fallback when the mode stayed silent.
    pub(super) fn frame_ms(&self) -> u64 {
        display_frame_ms(self.display_refresh_mhz)
    }
}
