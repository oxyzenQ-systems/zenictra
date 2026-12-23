// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The injection lane — the virtual pointer (the replay, arrow, and
//! edit device).
//!
//! The macro engine's output half: a kernel-created virtual input
//! device (`/dev/uinput`) that carries ABSOLUTE pointer axes plus the
//! left button. Since zenictra-v3S (night-cyberblade-2) the play
//! mode's own bubble presses ride the multitouch twin
//! ([`crate::mtouch`], one touch slot per bubble — no motion, no
//! swipe, no aim jump); THIS device stays the pointer lane: the
//! ring pass-through replays (a real gesture replayed with its
//! motion), the arrow keys (the FPS walk pad), and the edit mode's
//! own gesture surface. The player opens both devices once per
//! session, on the same `/dev/uinput` grant, and both live exactly
//! as long as the player does. No X11, no synthetic-event daemon, no
//! `/dev/input` grabs: the devices are created by the kernel, named
//! after the tool, and die with the player.
//!
//! ## Why absolute
//!
//! Wayland never tells a client where the pointer is, so a relative
//! virtual mouse cannot aim at a bubble's coordinates. An absolute
//! device (the ydotool shape, validated across the Wayland
//! compositors) carries the target position IN the event: the
//! compositor places the pointer, the button lands on the bubble.
//! The axis ranges are the session's output size, handed over by the
//! overlay lane at startup.
//!
//! ## The access contract
//!
//! Writing `/dev/uinput` needs the `uinput` group (or root). That is
//! the ONE permission the player adds to the owner's account — the
//! tap stays grab-free (`attach` needs root once per boot; `on` runs
//! unprivileged). The refusal names the fix; nothing is retried
//! silently.

use std::os::fd::{AsRawFd as _, FromRawFd as _, OwnedFd};

/// The device node the injector opens.
pub const DEVICE_PATH: &str = "/dev/uinput";

/// The virtual device's name in the kernel (visible in
/// `/proc/bus/input/devices` and in every libinput debug listing).
pub const DEVICE_NAME: &str = "zenictra-virtual-pointer";

/// EV_SYN from linux/input-event-codes.h — the frame terminator.
pub const EV_SYN: u16 = 0x00;
/// EV_KEY — button state changes.
pub const EV_KEY: u16 = 0x01;
/// EV_ABS — absolute axis updates.
pub const EV_ABS: u16 = 0x03;
/// SYN_REPORT — the end of one event frame.
pub const SYN_REPORT: u16 = 0;
/// ABS_X — the absolute horizontal axis.
pub const ABS_X: u16 = 0x00;
/// ABS_Y — the absolute vertical axis.
pub const ABS_Y: u16 = 0x01;
/// BTN_LEFT — the button every bubble presses (0x110).
pub const BTN_LEFT: u16 = 0x110;
/// BTN_RIGHT (0x111) — the right button, observed by the OVERLAY's
/// own pointer lane since night-masterzen-1 (the edit gesture: three
/// right-clicks on a bubble's ring). The tap's kernel filter never
/// sees pointer buttons — this constant names the Wayland wire code
/// the scene's pointer events carry.
pub const BTN_RIGHT: u16 = 0x111;
/// KEY_UP (103) — the first arrow key the device carries since
/// night-masterzen-1 (the arrow-bubble lane: a hold bubble whose
/// keydown holds a real arrow key, so a game character moves).
pub const KEY_UP: u16 = 103;
/// KEY_DOWN (108) — linux/input-event-codes.h.
pub const KEY_DOWN: u16 = 108;
/// KEY_LEFT (105) — linux/input-event-codes.h.
pub const KEY_LEFT: u16 = 105;
/// KEY_RIGHT (106) — linux/input-event-codes.h.
pub const KEY_RIGHT: u16 = 106;

// The uinput request numbers (linux/uinput.h). The libc crate does
// not export these on every target, so the stable ABI values are
// spelled here once, with their derivation: _IOW('U', n, int) is
// dir(1)<<30 | size(4)<<16 | 'U'<<8 | n, and _IO('U', n) drops the
// size and direction bits.
/// UI_SET_EVBIT — _IOW('U', 100, int): admit an event type.
pub const UI_SET_EVBIT: u64 = 0x4004_5564;
/// UI_SET_KEYBIT — _IOW('U', 101, int): admit a key/button code.
pub const UI_SET_KEYBIT: u64 = 0x4004_5565;
/// UI_SET_ABSBIT — _IOW('U', 103, int): admit an absolute axis.
pub const UI_SET_ABSBIT: u64 = 0x4004_5567;
/// UI_DEV_CREATE — _IO('U', 1): create the device from the setup.
pub const UI_DEV_CREATE: u64 = 0x5501;
/// UI_DEV_DESTROY — _IO('U', 2): destroy the device.
pub const UI_DEV_DESTROY: u64 = 0x5502;

// The ioctl request in the type this target's `libc::ioctl`
// declares. One ABI number, two header dialects: glibc types the
// request `unsigned long` (`c_ulong`), musl types it `int`
// (`c_int` — musl's own `int ioctl(int, int, ...)`). Every uinput
// request number spelled above is a small fixed constant that fits
// both, so the cast is value-preserving on either side. The static
// musl release shape (night-supercharger-musl) is what surfaced the
// dialect split — the gnu build never saw it.
#[cfg(target_env = "musl")]
fn ioctl_request(request: u64) -> libc::c_int {
    request as libc::c_int
}

/// The glibc half of the request dialect (see the musl twin above).
#[cfg(not(target_env = "musl"))]
fn ioctl_request(request: u64) -> libc::c_ulong {
    request as libc::c_ulong
}

/// ABS_CNT (linux/input-event-codes.h): ABS_MAX (0x3f) + 1 — the
/// absmax/absmin array length in `uinput_setup`.
pub const ABS_CNT: usize = 0x40;

/// Every classified failure of the injection lane. Nothing here is
/// retried or masked — the caller prints and decides.
#[derive(Debug)]
pub enum InjectError {
    /// /dev/uinput could not be opened (missing node, no permission).
    Open(String),
    /// The device setup (event bits, axes, name) failed.
    Setup(String),
    /// The kernel refused the device creation.
    Create(String),
    /// An event frame could not be written.
    Write(String),
    /// A coordinate outside the axis range was handed over — a
    /// config/scene bug, refused here so the kernel never sees it.
    OutOfRange {
        x: i32,
        y: i32,
        max_x: i32,
        max_y: i32,
    },
}

impl core::fmt::Display for InjectError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            InjectError::Open(detail) => write!(
                f,
                "cannot open {DEVICE_PATH}: {detail} — install the udev uaccess rule \
                 (sudo cp scripts/package/60-zenictra-uinput.rules /etc/udev/rules.d/, then \
                 sudo udevadm control --reload-rules && sudo udevadm trigger) or run `on` \
                 through sudo"
            ),
            InjectError::Setup(detail) => write!(f, "the virtual pointer setup failed: {detail}"),
            InjectError::Create(detail) => {
                write!(f, "the kernel refused the virtual pointer: {detail}")
            }
            InjectError::Write(detail) => {
                write!(f, "the virtual pointer refused an event: {detail}")
            }
            InjectError::OutOfRange { x, y, max_x, max_y } => write!(
                f,
                "({x}, {y}) is outside the virtual pointer's axes (0..={max_x}, 0..={max_y}) \
                 — a bubble sits beyond the session's output size"
            ),
        }
    }
}

impl std::error::Error for InjectError {}

/// The device name as the kernel's own char width, the pure builder
/// the tests pin (shared with the touchscreen twin, `mtouch.rs` —
/// one builder, two names). `uinput_user_dev`'s `name` field is
/// `char[80]` in C, and C `char` is SIGNED on x86 but UNSIGNED on
/// aarch64 — `libc::c_char` is that field's type on every target,
/// so the name is never built as a hard-coded `i8` (the arm64 parity
/// lane's live catch: the first M2 push failed to build on aarch64
/// with "expected `[u8; 80]`, found `[i8; 80]`").
pub(crate) fn name_array(name: &str) -> Result<[libc::c_char; 80], InjectError> {
    let bytes = name.as_bytes();
    if bytes.len() >= 80 {
        return Err(InjectError::Setup(
            "the device name is too long".to_string(),
        ));
    }
    let mut buffer = [0 as libc::c_char; 80];
    for (slot, byte) in buffer.iter_mut().zip(bytes) {
        *slot = *byte as libc::c_char;
    }
    Ok(buffer)
}

/// The pointer's own name through the shared builder (the tests'
/// stable entry point).
fn device_name_array() -> Result<[libc::c_char; 80], InjectError> {
    name_array(DEVICE_NAME)
}

// The uinput primitives, shared by the pointer and the touchscreen
// (night-cyberblade-2, the v3S split): one open, one set-bit, one
// create, one destroy, one setup write, one event-frame write — the
// raw syscall wire exists ONCE, and both devices' lanes wrap it in
// their own honest error vocabulary. Every function returns the
// operating system's own `io::Error` (already classified by the
// syscall it failed on); the caller names the device and the fix.

/// Open the uinput node for a new virtual device.
pub(crate) fn open_node() -> Result<OwnedFd, std::io::Error> {
    // SAFETY: a plain open(2) with O_WRONLY|O_CLOEXEC|O_NONBLOCK on
    // the fixed uinput node (the C-string literal carries its own
    // NUL — a `&str` pointer would not); the fd is checked before use.
    let fd = unsafe {
        libc::open(
            c"/dev/uinput".as_ptr(),
            libc::O_WRONLY | libc::O_CLOEXEC | libc::O_NONBLOCK,
        )
    };
    if fd < 0 {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: the fd is valid (checked above) and owned from here.
    Ok(unsafe { OwnedFd::from_raw_fd(fd) })
}

/// One uinput capability bit (UI_SET_* ioctl) on a setup fd.
pub(crate) fn set_bit(fd: &OwnedFd, request: u64, bit: u64) -> Result<(), std::io::Error> {
    // SAFETY: the UI_SET_* ioctls take the bit as the ioctl
    // argument; the fd is the setup fd the caller owns.
    let rc = unsafe { libc::ioctl(fd.as_raw_fd(), ioctl_request(request), bit) };
    if rc < 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

/// Arm the setup with UI_DEV_CREATE (the device answers events only
/// after this ioctl).
pub(crate) fn create_device(fd: &OwnedFd) -> Result<(), std::io::Error> {
    // SAFETY: the ioctl requests device creation on the setup fd;
    // failure is checked and classified.
    let rc = unsafe { libc::ioctl(fd.as_raw_fd(), ioctl_request(UI_DEV_CREATE)) };
    if rc < 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

/// Destroy the device (UI_DEV_DESTROY) — the teardown half the
/// `Drop` impls ride, best-effort by contract.
pub(crate) fn destroy_device(fd: &OwnedFd) {
    // SAFETY: the ioctl requests device destruction on the fd the
    // caller owns; the caller closes it right after. Best-effort: a
    // failure here means the fd died earlier, and the kernel cleans
    // its own device when the fd closes.
    unsafe {
        libc::ioctl(fd.as_raw_fd(), ioctl_request(UI_DEV_DESTROY));
    }
}

/// Write a `uinput_user_dev` setup struct over the setup fd (the
/// classic write-based setup the kernel's oldest and most portable
/// uinput contract arms).
pub(crate) fn write_setup(
    fd: &OwnedFd,
    setup: &libc::uinput_user_dev,
) -> Result<(), std::io::Error> {
    // SAFETY: a plain write(2) of the setup struct over the setup
    // fd; the byte length is the struct's own.
    let written = unsafe {
        libc::write(
            fd.as_raw_fd(),
            std::ptr::addr_of!(*setup).cast::<libc::c_void>(),
            std::mem::size_of::<libc::uinput_user_dev>(),
        )
    };
    if written < 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

/// The largest frame any lane writes, events excluding the closing
/// SYN_REPORT (the shared writer's buffer law): the pointer's frames
/// are three events at most; the touchscreen's lift-all carries two
/// events per slot plus BTN_TOUCH — 26 slots (the letter domain's
/// ceiling) top out at 54, and the law rounds to 64.
pub(crate) const MAX_FRAME_EVENTS: usize = 64;

/// Write one event frame: the events plus one SYN_REPORT closing the
/// frame, on the created device's fd.
pub(crate) fn write_frame(fd: &OwnedFd, events: &[[u8; 24]]) -> Result<(), std::io::Error> {
    debug_assert!(
        events.len() < MAX_FRAME_EVENTS,
        "a frame of {0} events would tear the buffer law (max {MAX_FRAME_EVENTS} including the SYN_REPORT)",
        events.len(),
    );
    let mut frame = [0u8; MAX_FRAME_EVENTS * 24];
    let mut len = 0;
    for event in events {
        frame[len..len + 24].copy_from_slice(event);
        len += 24;
    }
    frame[len..len + 24].copy_from_slice(&encode_event(EV_SYN, SYN_REPORT, 0));
    len += 24;
    // SAFETY: a plain write(2) of the input_events over the created
    // device's fd; `len` counts exactly the bytes copied above.
    let written =
        unsafe { libc::write(fd.as_raw_fd(), frame.as_ptr().cast::<libc::c_void>(), len) };
    if written < 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

/// One event frame's bytes — the pure encoder the tests pin. A
/// `libc::input_event` is 24 bytes on a 64-bit host: a 16-byte
/// timeval (zeroed — the kernel stamps its own), the u16 type, the
/// u16 code, the i32 value, all little-endian.
pub fn encode_event(event_type: u16, code: u16, value: i32) -> [u8; 24] {
    let mut bytes = [0u8; 24];
    // The timeval occupies bytes 0..16 and stays zeroed (tv_sec 0,
    // tv_usec 0): evdev re-stamps every event at the handler, so the
    // writer's clock adds nothing but a syscall.
    bytes[16..18].copy_from_slice(&event_type.to_le_bytes());
    bytes[18..20].copy_from_slice(&code.to_le_bytes());
    bytes[20..24].copy_from_slice(&value.to_le_bytes());
    bytes
}

/// One step of the click schedule: what is written (or paused) and
/// the pause that follows it, in whole milliseconds. Pure data — the
/// tests pin the list [`Injector::tap`] runs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClickStep {
    /// The step's name, as the tap loop matches it.
    pub step: &'static str,
    /// The pause after the step, whole milliseconds (zero for the
    /// writes).
    pub pause_ms: u64,
}

/// The pause between the aim frame and the press, whole milliseconds
/// (see [`Injector::click_schedule`]).
pub const AIM_SETTLE_MS: u64 = 15;
/// The pause between the press and the release, whole milliseconds
/// (see [`Injector::click_schedule`]).
pub const CLICK_HOLD_MS: u64 = 40;

/// The busy-spin tail of the precise wait, whole nanoseconds
/// (night-masterzen-4, the owner's gaming ask): the scheduler wakes
/// a sleeping thread with up to ~a millisecond of jitter; the spin
/// tightens the landing to microseconds on any kernel, RT or not.
/// A 200 µs tail costs nothing measurable on a modern core and
/// buys the precision the gaming lane asked for.
///
/// Since night-masterzen-2 the tail is the ZXQ-O2 profile's own
/// knob (adaptive 200 µs — the shipped law the battery pins,
/// low-latency 600 µs, balance 120 µs): a live atomic the player
/// retunes realtime from zen.toml, [`set_spin_tail_ns`]. The
/// default stays the adaptive law's 200 µs — a binary that never
/// loads settings pins exactly the law the click battery pins.
pub const SPIN_TAIL_NS: u64 = 200_000;

/// The live spin tail (see [`SPIN_TAIL_NS`]): the player sets it
/// from the ZXQ-O2 profile at startup and on every sheet change.
/// Relaxed ordering — one writer, one reader, same thread.
static LIVE_SPIN_TAIL_NS: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(SPIN_TAIL_NS);

/// Set the live spin tail (the ZXQ-O2 profile's knob).
pub fn set_spin_tail_ns(ns: u64) {
    LIVE_SPIN_TAIL_NS.store(ns.max(1_000), std::sync::atomic::Ordering::Relaxed);
}

/// The test-wide guard for the live spin tail (night-cybergym-2):
/// the knob is one global atomic, and the suite runs tests in
/// parallel threads — a test that MUTATES the tail while another
/// asserts its default reads a half-law (the CI runner's
/// parallelism caught the old budget test reading the tail
/// mid-mutation of the new engine instruments). Every test that
/// writes or asserts the tail's VALUE holds this lock through its
/// whole mutation window; the wait-path tests that only ride the
/// tail (any legal value passes their bounds) stay lock-free.
#[cfg(test)]
pub(crate) fn spin_tail_guard() -> &'static std::sync::Mutex<()> {
    static GUARD: std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();
    GUARD.get_or_init(|| std::sync::Mutex::new(()))
}

/// The live spin tail (the profile's current budget).
pub fn spin_tail_ns() -> u64 {
    LIVE_SPIN_TAIL_NS.load(std::sync::atomic::Ordering::Relaxed)
}

/// The precise wait (night-masterzen-4): nanoseconds, not
/// milliseconds. `clock_nanosleep` to the ABSOLUTE deadline
/// (`TIMER_ABSTIME` — every wait targets its own point on the
/// clock, so drift never accumulates the way a chain of relative
/// sleeps does), then a busy spin over the last [`SPIN_TAIL_NS`].
/// The click battery measures the press-to-release gap on the raw
/// evdev timestamps and pins the error under two milliseconds on
/// CI's shared runners — locally it lands in the tens of
/// microseconds.
pub fn pause_ns(ns: u64) {
    if ns == 0 {
        return;
    }
    let start = now_ns();
    let deadline = start.saturating_add(ns);
    let sleep_until = deadline.saturating_sub(spin_tail_ns());
    if sleep_until > start {
        // SAFETY: clock_nanosleep reads the timespec by reference
        // and writes nothing (the remainder pointer is NULL); the
        // clock id and flags are the constants the kernel defines.
        // libc::time_t is deprecated upstream; musl 1.2+ and every
        // supported target define it as i64, and a narrower field now
        // fails to compile instead of silently truncating.
        let req = libc::timespec {
            tv_sec: (sleep_until / 1_000_000_000) as i64,
            tv_nsec: (sleep_until % 1_000_000_000) as libc::c_long,
        };
        unsafe {
            libc::clock_nanosleep(
                libc::CLOCK_MONOTONIC,
                libc::TIMER_ABSTIME,
                &req,
                std::ptr::null_mut(),
            );
        }
    }
    while now_ns() < deadline {
        std::hint::spin_loop();
    }
}

/// `CLOCK_MONOTONIC` now, nanoseconds — the VDSO-backed read costs
/// ~20 ns and never traps.
fn now_ns() -> u64 {
    // SAFETY: timespec is written by the call itself; the return
    // value is checked and the struct is only read after a success.
    let mut ts = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    let rc = unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut ts) };
    debug_assert_eq!(rc, 0, "CLOCK_MONOTONIC is always available on Linux");
    (ts.tv_sec as u64) * 1_000_000_000 + u64::try_from(ts.tv_nsec).unwrap_or(0)
}

/// The virtual pointer: one uinput device, created at session start,
/// destroyed on drop. Single-threaded by contract — the player's
/// event loop is the only caller. Since night-masterzen-1 the device
/// carries the four arrow keys beside the axes and the button: the
/// arrow-bubble lane injects real key events (an FPS character
/// walks), and the button/axes stay the click lane.
pub struct Injector {
    fd: OwnedFd,
    max_x: i32,
    max_y: i32,
    /// The last position a move frame wrote, for the grab-jitter law
    /// ([`Injector::press`]). Interior mutability because every
    /// write entry takes `&self` (the single-threaded contract).
    last: std::cell::Cell<(i32, i32)>,
}

impl Injector {
    /// Create the kernel device: absolute X/Y axes spanning the
    /// session's output, the left button, nothing else. The axis
    /// range is the aim domain — a bubble outside it is a config bug
    /// the injector refuses rather than a click the kernel clips.
    pub fn create(max_x: i32, max_y: i32) -> Result<Self, InjectError> {
        let fd = open_node().map_err(|e| InjectError::Open(e.to_string()))?;
        let injector = Self {
            fd,
            max_x,
            max_y,
            // The sentinel: no move has landed yet, so the first
            // press can never be a no-op motion.
            last: std::cell::Cell::new((i32::MIN, i32::MIN)),
        };
        set_bit(&injector.fd, UI_SET_EVBIT, EV_SYN as u64)
            .map_err(|e| InjectError::Setup(e.to_string()))?;
        set_bit(&injector.fd, UI_SET_EVBIT, EV_KEY as u64)
            .map_err(|e| InjectError::Setup(e.to_string()))?;
        set_bit(&injector.fd, UI_SET_EVBIT, EV_ABS as u64)
            .map_err(|e| InjectError::Setup(e.to_string()))?;
        set_bit(&injector.fd, UI_SET_KEYBIT, BTN_LEFT as u64)
            .map_err(|e| InjectError::Setup(e.to_string()))?;
        // The arrow keys (the arrow-bubble lane, night-masterzen-1).
        set_bit(&injector.fd, UI_SET_KEYBIT, KEY_UP as u64)
            .map_err(|e| InjectError::Setup(e.to_string()))?;
        set_bit(&injector.fd, UI_SET_KEYBIT, KEY_DOWN as u64)
            .map_err(|e| InjectError::Setup(e.to_string()))?;
        set_bit(&injector.fd, UI_SET_KEYBIT, KEY_LEFT as u64)
            .map_err(|e| InjectError::Setup(e.to_string()))?;
        set_bit(&injector.fd, UI_SET_KEYBIT, KEY_RIGHT as u64)
            .map_err(|e| InjectError::Setup(e.to_string()))?;
        set_bit(&injector.fd, UI_SET_ABSBIT, ABS_X as u64)
            .map_err(|e| InjectError::Setup(e.to_string()))?;
        set_bit(&injector.fd, UI_SET_ABSBIT, ABS_Y as u64)
            .map_err(|e| InjectError::Setup(e.to_string()))?;
        injector.commit_setup(max_x, max_y)?;
        create_device(&injector.fd).map_err(|e| InjectError::Create(e.to_string()))?;
        Ok(injector)
    }

    /// Write the device's identity and axis ranges (the classic
    /// write-based setup: one `uinput_user_dev` — the old-API struct
    /// that carries the absmax/absmin arrays — then the
    /// [`UI_DEV_CREATE`] ioctl arms it: the kernel's oldest and most
    /// portable contract).
    fn commit_setup(&self, max_x: i32, max_y: i32) -> Result<(), InjectError> {
        let setup = libc::uinput_user_dev {
            name: device_name_array()?,
            id: libc::input_id {
                bustype: 0x03,   // BUS_USB (linux/hid.h) — the identity
                vendor: 0x1d6b,  // the Linux Foundation's vendor id,
                product: 0x5548, // an honest USB identity for a virtual device
                version: 1,
            },
            ff_effects_max: 0,
            absmax: {
                let mut a = [0i32; ABS_CNT];
                a[ABS_X as usize] = max_x;
                a[ABS_Y as usize] = max_y;
                a
            },
            absmin: {
                let mut a = [0i32; ABS_CNT];
                a[ABS_X as usize] = 0;
                a[ABS_Y as usize] = 0;
                a
            },
            absfuzz: [0; ABS_CNT],
            absflat: [0; ABS_CNT],
        };
        write_setup(&self.fd, &setup).map_err(|e| InjectError::Setup(e.to_string()))
    }

    /// The axis range the device was created with (the session's
    /// output size minus one on each axis).
    pub fn axes(&self) -> (i32, i32) {
        (self.max_x, self.max_y)
    }

    /// Check a coordinate against the axes — the one guard every
    /// public entry point rides.
    fn check(&self, x: i32, y: i32) -> Result<(), InjectError> {
        if (0..=self.max_x).contains(&x) && (0..=self.max_y).contains(&y) {
            Ok(())
        } else {
            Err(InjectError::OutOfRange {
                x,
                y,
                max_x: self.max_x,
                max_y: self.max_y,
            })
        }
    }

    /// Write one event frame: the event plus its SYN_REPORT.
    fn emit(&self, event_type: u16, code: u16, value: i32) -> Result<(), InjectError> {
        self.emit_frame(&[encode_event(event_type, code, value)])
    }

    /// Write one event frame out of one or two events: the events
    /// plus one SYN_REPORT closing the frame (a 24-byte header each,
    /// three at most — the aim frame's two axes plus the report), on
    /// the shared writer both virtual devices ride.
    fn emit_frame(&self, events: &[[u8; 24]]) -> Result<(), InjectError> {
        write_frame(&self.fd, events).map_err(|e| InjectError::Write(e.to_string()))
    }

    /// The click schedule, pure — the tests pin it, and [`Injector::tap`]
    /// RUNS it. A tap is never three writes in one instant
    /// (night-masterclass-1's tap moved, pressed and released inside a
    /// few microseconds, all stamped with the same millisecond): the
    /// aim frame lands, the pointer SETTLES (the compositor places
    /// the cursor and the window under it takes the pointer focus),
    /// the press lands, the button is HELD, the release lands.
    /// Toolkits read the press and the release apart by their
    /// timestamps; a zero-length click is the one shape a real button
    /// never produces. The pauses are estimates, chosen well under a
    /// human key tap: the settle spans most of a 60 Hz frame, the hold
    /// outlasts two.
    pub fn click_schedule() -> [ClickStep; 5] {
        [
            ClickStep {
                step: "move",
                pause_ms: 0,
            },
            ClickStep {
                step: "settle",
                pause_ms: AIM_SETTLE_MS,
            },
            ClickStep {
                step: "press",
                pause_ms: 0,
            },
            ClickStep {
                step: "hold",
                pause_ms: CLICK_HOLD_MS,
            },
            ClickStep {
                step: "release",
                pause_ms: 0,
            },
        ]
    }

    /// Sleep for a schedule pause.
    fn pause(ms: u64) {
        pause_ns(ms * 1_000_000);
    }

    /// Move the pointer to (x, y) — the aim frame. Both axes ride ONE
    /// frame: two frames would show the compositor an intermediate
    /// position (new X, old Y) and every window along that corner a
    /// hover it never asked for.
    fn move_to(&self, x: i32, y: i32) -> Result<(), InjectError> {
        self.last.set((x, y));
        self.emit_frame(&[
            encode_event(EV_ABS, ABS_X, x),
            encode_event(EV_ABS, ABS_Y, y),
        ])
    }

    /// Aim and settle: the move plus the settle pause every click
    /// rides (tap and hold alike — the hold's own duration is the
    /// owner's key hold). Public since night-masterclass-5: the drag
    /// lane walks it — a hold-bubble keydown while the button is
    /// already down is a PURE aim (the pointer moves with the
    /// button held), so the raw evdev shape stays a human drag: ONE
    /// down, motions, ONE up.
    pub fn aim(&self, x: i32, y: i32) -> Result<(), InjectError> {
        self.check(x, y)?;
        self.move_to(x, y)?;
        Self::pause(AIM_SETTLE_MS);
        Ok(())
    }

    /// Tap mode: the click schedule, step by step — move, settle,
    /// press, hold, release.
    pub fn tap(&self, x: i32, y: i32) -> Result<(), InjectError> {
        self.check(x, y)?;
        for step in Self::click_schedule() {
            match step.step {
                "move" => self.move_to(x, y)?,
                "settle" | "hold" => Self::pause(step.pause_ms),
                "press" => self.emit(EV_KEY, BTN_LEFT, 1)?,
                "release" => self.emit(EV_KEY, BTN_LEFT, 0)?,
                // The schedule is a fixed array of known steps; the
                // arm exists so a new step can never run unhandled.
                other => return Err(InjectError::Setup(format!("unknown click step {other}"))),
            }
        }
        Ok(())
    }

    /// Hold mode, down half: move, settle and press. The matching
    /// [`Injector::release`] closes it (the owner's key hold is the
    /// pause).
    ///
    /// The grab-jitter law (night-masterzen-1, the owner's
    /// chess report): a press at the pointer's CURRENT position
    /// would carry no motion of its own — the kernel's input core
    /// drops a no-op axis write — leaving a button-down with no
    /// fresh pointermove since the last button-up. That is the wire
    /// shape a human never produces, and it is the shape that stuck
    /// the owner's reverse drag: the second grab at the same square
    /// refused to move until the real mouse stirred the hover. So a
    /// same-position grab jitters one pixel and back first — the
    /// settle a human hand always makes — guaranteeing two
    /// forwarded motion frames ahead of the down.
    pub fn press(&self, x: i32, y: i32) -> Result<(), InjectError> {
        self.check(x, y)?;
        if self.last.get() == (x, y) {
            // One axis moved and moved back is enough; X is the
            // choice. x == 0 jitters UP instead (a clipped write on
            // a one-pixel axis self-heals as a dropped no-op).
            let jx = if x > 0 { x - 1 } else { x + 1 };
            self.move_to(jx, y)?;
            Self::pause(AIM_SETTLE_MS);
        }
        self.aim(x, y)?;
        self.emit(EV_KEY, BTN_LEFT, 1)
    }

    /// The arrow-key lane, down half (night-masterzen-1): hold a real
    /// key — the four arrows the device carries. Unlike the button,
    /// keys are independent: two held arrows walk a diagonal, which
    /// is exactly what an FPS needs.
    pub fn press_key(&self, code: u16) -> Result<(), InjectError> {
        self.emit(EV_KEY, code, 1)
    }

    /// The arrow-key lane, up half.
    pub fn release_key(&self, code: u16) -> Result<(), InjectError> {
        self.emit(EV_KEY, code, 0)
    }

    /// The arrow-key lane, tap mode: press, hold for the click
    /// schedule's hold pause, release — the key twin of [`Injector::tap`].
    pub fn tap_key(&self, code: u16) -> Result<(), InjectError> {
        self.press_key(code)?;
        Self::pause(CLICK_HOLD_MS);
        self.release_key(code)
    }

    /// Hold mode, up half: release the button.
    pub fn release(&self) -> Result<(), InjectError> {
        self.emit(EV_KEY, BTN_LEFT, 0)
    }
}

impl Drop for Injector {
    fn drop(&mut self) {
        // The destroy is best-effort by the shared primitive's own
        // contract; the fd then closes itself (the OwnedFd field
        // drops after this runs).
        destroy_device(&self.fd);
    }
}

#[cfg(test)]
#[path = "../../test/inject_tests.rs"]
mod tests;
