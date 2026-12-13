// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR Commercial

//! The layer-shell bubble: one Wayland surface, one shared-memory
//! buffer, one letter — and the state machine that keeps the
//! compositor contract.
//!
//! The protocol flow (the layer-shell law):
//!
//! 1. bind `wl_compositor`, `wl_shm`, `zwlr_layer_shell_v1`;
//! 2. create the surface, give it an EMPTY input region (clicks pass
//!    through to whatever is below — the bubble never steals a
//!    pointer event in this mode);
//! 3. `get_layer_surface` on the Top layer, anchored top-left with a
//!    margin, `exclusive_zone(-1)` (no space reserved), keyboard
//!    interactivity None;
//! 4. set the size and commit — the compositor answers with a
//!    configure, and the first frame may only follow AFTER
//!    `ack_configure` (the state machine below enforces that order);
//! 5. `show(letter)` renders into the shared-memory ARGB8888 buffer,
//!    attaches, damages, commits; `hide()` attaches `None` and
//!    commits — the bubble vanishes, the surface object stays.
//!
//! The rendering itself is software, in this file, over a memfd-backed
//! buffer: a filled circle, a ring border, and the letter drawn from
//! the embedded 5x7 font — no GPU, no font dependency, no toolkit.

use std::os::fd::{AsFd as _, AsRawFd as _, BorrowedFd, FromRawFd as _, OwnedFd};

use wayland_client::globals::{GlobalList, GlobalListContents, registry_queue_init};
use wayland_client::protocol::{
    wl_buffer, wl_compositor, wl_region, wl_registry, wl_shm, wl_shm_pool, wl_surface,
};
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle};

use super::font;
use super::protocol::zwlr_layer_shell_v1 as shell;
use super::protocol::zwlr_layer_surface_v1 as layer_surface;

/// The bubble's edge length, pixels (the buffer is a square).
pub const BUBBLE_SIZE: i32 = 80;

/// The distance from the anchor (top-left) to the bubble, pixels.
const ANCHOR_MARGIN: i32 = 24;

/// The bubble's fill color, ARGB8888 (opaque, premultiplied-safe at
/// full alpha): a dark navy.
const BUBBLE_FILL: u32 = 0xFF_1E_24_33;

/// The ring border color: a light slate.
const BUBBLE_RING: u32 = 0xFF_9F_B0_C8;

/// The letter color: near-white.
const LETTER_INK: u32 = 0xFF_F2_F4_F8;

/// The glyph scale factor: each font pixel becomes 8 buffer pixels.
const GLYPH_SCALE: i32 = 8;

/// Every classified failure of the overlay lane. `Disconnected` is
/// the display-server-gone verdict the player treats as a shutdown
/// signal; the rest are setup failures.
#[derive(Debug)]
pub enum BubbleError {
    /// No Wayland compositor on the other end of WAYLAND_DISPLAY.
    NoCompositor(String),
    /// The compositor does not advertise a required global.
    MissingGlobal {
        /// The interface name, exactly as the registry prints it.
        name: &'static str,
    },
    /// The compositor closed the layer surface.
    Closed,
    /// The display-server connection broke (or a protocol error).
    Disconnected(String),
}

impl core::fmt::Display for BubbleError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            BubbleError::NoCompositor(detail) => write!(
                f,
                "no Wayland compositor is reachable ({detail}) — is this a Wayland session \
                 (WAYLAND_DISPLAY set, KDE Plasma)?"
            ),
            BubbleError::MissingGlobal { name } => write!(
                f,
                "the compositor does not advertise {name} — the bubble cannot live there"
            ),
            BubbleError::Closed => {
                write!(f, "the compositor closed the layer surface")
            }
            BubbleError::Disconnected(detail) => {
                write!(f, "the display-server connection broke: {detail}")
            }
        }
    }
}

impl std::error::Error for BubbleError {}

/// The bubble handle: the connection, the event queue, and the state
/// in one owned object. The spike drives it standalone; the player
/// drives it beside the ring-buffer poll (the socket fd and the read
/// lane are exposed for exactly that).
pub struct Bubble {
    conn: Connection,
    queue: EventQueue<BubbleState>,
    state: BubbleState,
}

impl Bubble {
    /// Connect, set the layer surface up, and drive the initial
    /// roundtrip: returns once the surface exists (the first
    /// configure may arrive on the next dispatch — `show` queues
    /// until it does).
    pub fn connect() -> Result<Self, BubbleError> {
        let conn =
            Connection::connect_to_env().map_err(|e| BubbleError::NoCompositor(e.to_string()))?;
        let (globals, queue) = registry_queue_init::<BubbleState>(&conn)
            .map_err(|e| BubbleError::NoCompositor(e.to_string()))?;

        // ONE queue: the registry's own. Binding the surface stack on
        // a second, never-dispatched queue starved the layer-surface's
        // configure (the bubble stayed unconfigured forever — the
        // first live CI run's 0-px render verdict); the handle from the
        // SAME queue roundtrips and dispatches with everything else.
        let qh = queue.handle();
        let mut bubble = Self {
            queue,
            state: BubbleState::new(&globals, &qh)?,
            conn,
        };
        // Drive the initial exchange: the registry globals, the
        // first configure.
        bubble
            .queue
            .roundtrip(&mut bubble.state)
            .map_err(|e| BubbleError::Disconnected(e.to_string()))?;
        Ok(bubble)
    }

    /// Render `letter` and present it. Queues until the compositor's
    /// first configure arrives (the layer-shell contract), so calling
    /// this right after `connect` is legal.
    pub fn show(&mut self, letter: char) -> Result<(), BubbleError> {
        if self.state.closed {
            return Err(BubbleError::Closed);
        }
        self.state.pending_letter = Some(letter);
        self.state.present_pending()?;
        self.conn
            .flush()
            .map_err(|e| BubbleError::Disconnected(e.to_string()))
    }

    /// Detach the buffer: the bubble vanishes, the surface survives.
    pub fn hide(&mut self) -> Result<(), BubbleError> {
        if self.state.closed {
            return Err(BubbleError::Closed);
        }
        self.state.pending_letter = None;
        self.state.surface.attach(None, 0, 0);
        self.state.surface.commit();
        self.conn
            .flush()
            .map_err(|e| BubbleError::Disconnected(e.to_string()))
    }

    /// True when the compositor closed the surface (or the
    /// connection died) — the caller's shutdown verdict.
    pub fn is_closed(&self) -> bool {
        self.state.closed
    }

    /// The compositor connection's socket — for callers that poll
    /// [this fd, their own fds] in one loop. The borrow is valid for
    /// as long as the Bubble itself (the socket is the connection's).
    pub fn socket_fd(&self) -> BorrowedFd<'_> {
        // The guard is the documented way to reach the fd; dropping it
        // without reading keeps the queue's read lane intact.
        let raw = self
            .conn
            .prepare_read()
            .expect("the single-threaded queue always prepares")
            .connection_fd()
            .as_raw_fd();
        // SAFETY: the raw fd is the connection's socket, owned by
        // self.conn, which outlives the returned borrow (the borrow
        // is tied to &self).
        unsafe { BorrowedFd::borrow_raw(raw) }
    }

    /// Flush pending requests to the compositor.
    pub fn flush(&self) -> Result<(), BubbleError> {
        self.conn
            .flush()
            .map_err(|e| BubbleError::Disconnected(e.to_string()))
    }

    /// Run the handlers for events already read into the queue.
    /// Returns the number of events dispatched.
    pub fn dispatch_pending(&mut self) -> Result<usize, BubbleError> {
        self.queue.dispatch_pending(&mut self.state).map_err(|e| {
            self.state.closed = true;
            BubbleError::Disconnected(e.to_string())
        })
    }

    /// Read compositor events from the socket and dispatch them (one
    /// batch — call from a poll wake on [`Self::socket_fd`]).
    pub fn read_socket(&mut self) -> Result<usize, BubbleError> {
        let Some(guard) = self.conn.prepare_read() else {
            // Another thread is mid-read; our batch arrives with its
            // dispatch.
            return Ok(0);
        };
        guard
            .read()
            .map_err(|e| BubbleError::Disconnected(e.to_string()))?;
        self.dispatch_pending()
    }
}

/// The compositor-visible state: every proxy plus the buffer, and the
/// state machine flags. Not Clone — one surface, one state.
struct BubbleState {
    qh: QueueHandle<Self>,
    surface: wl_surface::WlSurface,
    layer_surface: layer_surface::ZwlrLayerSurfaceV1,
    buffer: Option<wl_buffer::WlBuffer>,
    shm: wl_shm::WlShm,
    pool: Option<wl_shm_pool::WlShmPool>,
    // The mmap the buffer renders into, kept alive as long as the
    // pool.
    mapping: Option<ShmMapping>,
    width: i32,
    height: i32,
    /// True after the first configure was acked (the layer-shell
    /// contract: no buffer may attach before that).
    configured: bool,
    /// The letter to render next (None = hidden).
    pending_letter: Option<char>,
    /// The letter currently on screen.
    shown_letter: Option<char>,
    /// True when the compositor closed the surface.
    closed: bool,
}

/// A memfd-backed, mmap-ed ARGB8888 pixel buffer shared with the
/// compositor through wl_shm.
///
/// The fd is deliberately NOT kept: after mmap(2), a shared mapping
/// stays valid until munmap regardless of the fd's fate (POSIX), and
/// the compositor holds its own dup once the pool request was sent —
/// the mapping owns exactly the pointer and the length.
struct ShmMapping {
    ptr: *mut u8,
    len: usize,
}

// SAFETY: the mapping is only ever touched from the thread that owns
// the Bubble (single-threaded event queue; the spike and the player
// are both single-threaded drivers), and the fd is a plain
// descriptor.
unsafe impl Send for ShmMapping {}
unsafe impl Sync for ShmMapping {}

impl Drop for ShmMapping {
    fn drop(&mut self) {
        // SAFETY: the pointer and length are exactly what mmap
        // returned; wl_shm_pool (dropped before this, per the field
        // order in BubbleState) no longer references the pool memory.
        unsafe {
            libc::munmap(self.ptr as *mut libc::c_void, self.len);
        }
    }
}

impl BubbleState {
    /// Bind the globals and build the surface stack (the layer-shell
    /// setup: empty input region, Top layer, anchor + margin,
    /// exclusive_zone(-1), no keyboard interactivity, size, commit).
    /// Every proxy binds on the caller's queue handle — the one queue
    /// the Bubble dispatches (the two-queue shape starves the
    /// configure).
    fn new(globals: &GlobalList, qh: &QueueHandle<Self>) -> Result<Self, BubbleError> {
        let compositor: wl_compositor::WlCompositor =
            globals
                .bind(qh, 1..=6, ())
                .map_err(|_| BubbleError::MissingGlobal {
                    name: "wl_compositor",
                })?;
        let shm: wl_shm::WlShm = globals
            .bind(qh, 1..=1, ())
            .map_err(|_| BubbleError::MissingGlobal { name: "wl_shm" })?;
        let layer_shell: shell::ZwlrLayerShellV1 =
            globals
                .bind(qh, 1..=4, ())
                .map_err(|_| BubbleError::MissingGlobal {
                    name: "zwlr_layer_shell_v1",
                })?;

        let surface = compositor.create_surface(qh, ());

        // The EMPTY input region: the bubble is click-through in this
        // mode. A region with no rectangles lets every pointer event
        // fall through to whatever sits below the surface.
        let empty_region: wl_region::WlRegion = compositor.create_region(qh, ());
        surface.set_input_region(Some(&empty_region));
        empty_region.destroy();

        let layer_surface = layer_shell.get_layer_surface(
            &surface,
            None,
            shell::Layer::Top,
            "zenictra".to_string(),
            qh,
            (),
        );
        layer_surface.set_anchor(layer_surface::Anchor::Top.union(layer_surface::Anchor::Left));
        layer_surface.set_margin(ANCHOR_MARGIN, ANCHOR_MARGIN, ANCHOR_MARGIN, ANCHOR_MARGIN);
        layer_surface.set_exclusive_zone(-1);
        layer_surface.set_keyboard_interactivity(layer_surface::KeyboardInteractivity::None);
        layer_surface.set_size(BUBBLE_SIZE as u32, BUBBLE_SIZE as u32);
        // The initial commit: the compositor answers with the first
        // configure — the state machine may not attach a buffer before
        // acking it.
        surface.commit();

        Ok(Self {
            qh: qh.clone(),
            surface,
            layer_surface,
            buffer: None,
            shm,
            pool: None,
            mapping: None,
            width: BUBBLE_SIZE,
            height: BUBBLE_SIZE,
            configured: false,
            pending_letter: None,
            shown_letter: None,
            closed: false,
        })
    }

    /// Render and present the pending letter, if the protocol
    /// contract allows it (post-configure), creating the shm buffer on
    /// first use.
    fn present_pending(&mut self) -> Result<(), BubbleError> {
        let Some(letter) = self.pending_letter else {
            return Ok(());
        };
        if !self.configured {
            // The first configure has not arrived; the pending letter
            // stays queued — the configure handler calls back here.
            return Ok(());
        }
        if self.closed {
            return Err(BubbleError::Closed);
        }
        self.ensure_buffer()?;
        self.render_into_mapping(letter)?;
        let buffer = self.buffer.as_ref().expect("ensure_buffer created it");
        self.surface.attach(Some(buffer), 0, 0);
        self.surface.damage_buffer(0, 0, self.width, self.height);
        self.surface.commit();
        self.shown_letter = Some(letter);
        Ok(())
    }

    /// Create the shm pool + buffer + mapping on first presentation.
    fn ensure_buffer(&mut self) -> Result<(), BubbleError> {
        if self.mapping.is_some() {
            return Ok(());
        }
        let len = (self.width * self.height * 4) as usize;
        let fd = memfd(len)?;
        // SAFETY: a fresh anonymous mapping of exactly `len` bytes;
        // the fd is ours (memfd) and the length is the ftruncate'd
        // size.
        let ptr = unsafe {
            libc::mmap(
                core::ptr::null_mut(),
                len,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_SHARED,
                fd.as_raw_fd(),
                0,
            )
        };
        if ptr == libc::MAP_FAILED {
            return Err(BubbleError::Disconnected(
                "the bubble's shared-memory buffer could not be mapped".to_string(),
            ));
        }
        let pool = self.shm.create_pool(fd.as_fd(), len as i32, &self.qh, ());
        let buffer = pool.create_buffer(
            0,
            self.width,
            self.height,
            self.width * 4,
            wl_shm::Format::Argb8888,
            &self.qh,
            (),
        );
        self.pool = Some(pool);
        self.buffer = Some(buffer);
        self.mapping = Some(ShmMapping {
            ptr: ptr as *mut u8,
            len,
        });
        Ok(())
    }

    /// Paint the bubble into the mapping.
    fn render_into_mapping(&mut self, letter: char) -> Result<(), BubbleError> {
        let Some(mapping) = &self.mapping else {
            return Err(BubbleError::Disconnected(
                "rendering without a buffer — an internal ordering bug".to_string(),
            ));
        };
        let len = mapping.len;
        // SAFETY: the mapping covers exactly `len` bytes (mmap'd and
        // ftruncate'd to that size); this call is on the only thread
        // that touches it.
        let pixels = unsafe { core::slice::from_raw_parts_mut(mapping.ptr as *mut u32, len / 4) };
        render_bubble(pixels, self.width, self.height, letter);
        Ok(())
    }
}

/// One memfd ftruncate'd to `len` bytes — the wl_shm pool's backing.
fn memfd(len: usize) -> Result<OwnedFd, BubbleError> {
    // SAFETY: a plain memfd_create call with a NUL-terminated name;
    // the returned fd is checked immediately.
    let fd = unsafe { libc::memfd_create(c"zenictra-bubble".as_ptr(), libc::MFD_CLOEXEC) };
    if fd < 0 {
        return Err(BubbleError::Disconnected(
            "the bubble's shared-memory buffer could not be created".to_string(),
        ));
    }
    // SAFETY: the fd is valid (checked above) and owned from here.
    let fd = unsafe { OwnedFd::from_raw_fd(fd) };
    // SAFETY: a plain ftruncate over our own fd.
    if unsafe { libc::ftruncate(fd.as_raw_fd(), len as libc::off_t) } < 0 {
        return Err(BubbleError::Disconnected(
            "the bubble's shared-memory buffer could not be sized".to_string(),
        ));
    }
    Ok(fd)
}

/// Paint one bubble frame: the filled circle, the ring border, and
/// the scaled glyph — pure, unit-tested.
///
/// The pixels are ARGB8888. The geometry: the bubble fills the buffer
/// to its edges (a circle of radius `size/2` centered at the center;
/// the corners stay transparent, which is what makes it a bubble
/// rather than a square).
pub fn render_bubble(pixels: &mut [u32], width: i32, height: i32, letter: char) {
    let center = f64::from(width) / 2.0;
    let radius = f64::from(width.min(height)) / 2.0;
    let ring_width = radius - 2.0;

    // The bubble body.
    for y in 0..height {
        for x in 0..width {
            let dx = f64::from(x) + 0.5 - center;
            let dy = f64::from(y) + 0.5 - center;
            let dist = (dx * dx + dy * dy).sqrt();
            let index = (y * width + x) as usize;
            if index >= pixels.len() {
                continue;
            }
            pixels[index] = if dist > radius {
                0x00_00_00_00
            } else if dist > ring_width {
                BUBBLE_RING
            } else {
                BUBBLE_FILL
            };
        }
    }

    // The letter, centered: the glyph box at scale GLYPH_SCALE.
    let Some(glyph) = font::glyph(letter) else {
        return;
    };
    let gw = font::GLYPH_W as i32 * GLYPH_SCALE;
    let gh = font::GLYPH_H as i32 * GLYPH_SCALE;
    let gx0 = (width - gw) / 2;
    let gy0 = (height - gh) / 2;
    for gy in 0..gh {
        for gx in 0..gw {
            let row = glyph[(gy / GLYPH_SCALE) as usize];
            let col = (gx / GLYPH_SCALE) as u32;
            if row & (1 << (font::GLYPH_W - 1 - col)) != 0 {
                let x = gx0 + gx;
                let y = gy0 + gy;
                let index = (y * width + x) as usize;
                if index < pixels.len() {
                    pixels[index] = LETTER_INK;
                }
            }
        }
    }
}

// ── The Wayland dispatch surface ─────────────────────────────────────────

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for BubbleState {
    fn event(
        _state: &mut Self,
        _proxy: &wl_registry::WlRegistry,
        _event: wl_registry::Event,
        _data: &GlobalListContents,
        _conn: &Connection,
        _qhandle: &QueueHandle<Self>,
    ) {
        // The globals were bound through the registry_queue_init
        // helper; dynamic additions are not this surface's concern.
    }
}

impl Dispatch<wl_compositor::WlCompositor, ()> for BubbleState {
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

impl Dispatch<wl_shm::WlShm, ()> for BubbleState {
    fn event(
        _state: &mut Self,
        _proxy: &wl_shm::WlShm,
        _event: wl_shm::Event,
        _data: &(),
        _conn: &Connection,
        _qhandle: &QueueHandle<Self>,
    ) {
        // The format advertisement arrives here; Argb8888 is part of
        // the required core set, so no bookkeeping is needed.
    }
}

impl Dispatch<wl_shm_pool::WlShmPool, ()> for BubbleState {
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

impl Dispatch<wl_buffer::WlBuffer, ()> for BubbleState {
    fn event(
        _state: &mut Self,
        _proxy: &wl_buffer::WlBuffer,
        _event: wl_buffer::Event,
        _data: &(),
        _conn: &Connection,
        _qhandle: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_surface::WlSurface, ()> for BubbleState {
    fn event(
        _state: &mut Self,
        _proxy: &wl_surface::WlSurface,
        _event: wl_surface::Event,
        _data: &(),
        _conn: &Connection,
        _qhandle: &QueueHandle<Self>,
    ) {
        // enter/leave events are not the bubble's concern.
    }
}

impl Dispatch<wl_region::WlRegion, ()> for BubbleState {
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

impl Dispatch<shell::ZwlrLayerShellV1, ()> for BubbleState {
    fn event(
        _state: &mut Self,
        _proxy: &shell::ZwlrLayerShellV1,
        _event: shell::Event,
        _data: &(),
        _conn: &Connection,
        _qhandle: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<layer_surface::ZwlrLayerSurfaceV1, ()> for BubbleState {
    fn event(
        state: &mut Self,
        _proxy: &layer_surface::ZwlrLayerSurfaceV1,
        event: layer_surface::Event,
        _data: &(),
        _conn: &Connection,
        _qhandle: &QueueHandle<Self>,
    ) {
        match event {
            layer_surface::Event::Configure {
                serial,
                width,
                height,
            } => {
                // The layer-shell contract: ack BEFORE the first
                // buffer attach. The size is the bubble's own (the
                // layer surface asked for it); the mapping does not
                // reflow.
                state.layer_surface.ack_configure(serial);
                let first = !state.configured;
                state.configured = true;
                if first {
                    state.width = if width > 0 { width as i32 } else { state.width };
                    state.height = if height > 0 {
                        height as i32
                    } else {
                        state.height
                    };
                }
                // A queued letter presents now (a pre-configure
                // `show` call deferred itself here).
                if state.pending_letter.is_some() {
                    let _ = state.present_pending();
                }
            }
            layer_surface::Event::Closed => {
                state.closed = true;
            }
        }
    }
}

#[cfg(test)]
#[path = "../../test/overlay/bubble_tests.rs"]
mod tests;
