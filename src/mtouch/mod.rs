// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The touch lane — the virtual touchscreen every bubble presses
//! with (zenictra-oxyzenQ-77ADC, the independent-channel architecture,
//! night-cyberblade-2).
//!
//! The single virtual pointer served the desktop well, but a game
//! held the whole mouse hostage: a second bubble's press first had
//! to WALK the one pointer to the new bubble's coordinates, and the
//! game read that walk as a swipe — the owner's Free Fire aim
//! snapped toward wherever the last bubble sat, and two held
//! bubbles were one gesture by law ("one virtual mouse, one gesture
//! at a time" — the retired play-mode half). The phone never had
//! that problem: a finger never moves to press, and ten fingers
//! never fight over one hand. This module is that shape on the wire
//! — a kernel multitouch device (Linux MT protocol B, the evdev
//! contract every real touchscreen speaks): every bubble OWNS a
//! slot at a fixed position, a keydown plants a tracking ID there
//! (no motion, no swipe, no aim jump), a keyup lifts it, and N
//! bubbles are N independent touches the game consumes the way it
//! consumes the phone's own fingers.
//!
//! ## The device topology (the oxyzenQ-77ADC split)
//!
//! Play mode carries TWO virtual devices beside the host's own
//! mouse: the touchscreen (this lane — the bubbles, one slot each)
//! and the pointer ([`crate::inject`] — the ring pass-through
//! replays and the arrow keys). The host mouse stays the aim lane
//! (its relative motion is the camera), the bubbles never move the
//! pointer (the teleport-swipe is retired by construction: a touch
//! needs no motion frame at all), and the edit mode keeps the
//! pointer's carry law exactly as before.
//!
//! ## The protocol (MT protocol B, linux/input-event-codes.h)
//!
//! A touch down on slot `i` (all in ONE frame, closed by
//! SYN_REPORT): `ABS_MT_SLOT i`, `ABS_MT_TRACKING_ID tid` (a fresh,
//! positive id), `ABS_MT_POSITION_X x`, `ABS_MT_POSITION_Y y`, and
//! `BTN_TOUCH 1` only when this is the FIRST active touch. The lift
//! (its own frame): `ABS_MT_SLOT i`, `ABS_MT_TRACKING_ID -1` (the
//! kernel's inactive marker), and `BTN_TOUCH 0` only when the LAST
//! active touch lifts. No position event ever rides a lift — the
//! contact ended where it lived. There is NO motion anywhere: the
//! bubble's position is pinned by its config, so no swipe can be
//! inferred from the wire.
//!
//! ## The slot law
//!
//! Slot `i` is bubble `i` — the bubble's ORDER in the config is its
//! touch identity for the session (a rebind swaps letters in place
//! and a carry keeps the position, so the order never moves while
//! the player lives). night-cybergym-5, the realtime slot law: the
//! device arms the DOMAIN's ceiling (50 slots,
//! [`crate::keys::DOMAIN_SIZE`]) at `on` time, NOT the boot-time
//! bubble count — a bubble the set-master adds mid-session owns its
//! slot on the very keydown, and the realtime principle holds
//! (no off/on reload to touch a live add; the old count-sized band
//! refused exactly there: "slot 7 is outside 0..=5"). The config
//! lane caps the list at the same 50, so the wire and the law
//! cannot drift; every consumer above the kernel (Android's
//! InputReader among them) has its own pointer ceiling — what it
//! does with touches beyond that ceiling is its law, not this
//! lane's; the wire stays honest regardless.
//!
//! ## The access contract
//!
//! The same `/dev/uinput` node and the same `uinput` group grant the
//! pointer lane rides (see [`crate::inject`]'s module docs) — one
//! permission, two devices.

use std::cell::Cell;
use std::os::fd::OwnedFd;

pub(crate) mod uaccess;

use crate::inject::{
    ABS_CNT, EV_ABS, EV_KEY, EV_SYN, UI_SET_ABSBIT, UI_SET_EVBIT, UI_SET_KEYBIT, create_device,
    destroy_device, encode_event, name_array, open_node, set_bit, write_frame, write_setup,
};

/// The touchscreen device's name in the kernel (visible in
/// `/proc/bus/input/devices` and in every libinput debug listing —
/// the proof battery scans for it beside the pointer's).
pub const DEVICE_NAME: &str = "zenictra-virtual-touchscreen";

/// ABS_MT_SLOT (0x2f, linux/input-event-codes.h) — the protocol-B
/// slot selector: the events that follow it belong to that slot.
pub const ABS_MT_SLOT: u16 = 0x2f;
/// ABS_MT_TRACKING_ID (0x39) — the contact identity; -1 is the
/// kernel's inactive marker, a fresh positive id is a new touch.
pub const ABS_MT_TRACKING_ID: u16 = 0x39;
/// ABS_MT_POSITION_X (0x35) — the touch's horizontal position.
pub const ABS_MT_POSITION_X: u16 = 0x35;
/// ABS_MT_POSITION_Y (0x36) — the touch's vertical position.
pub const ABS_MT_POSITION_Y: u16 = 0x36;
/// BTN_TOUCH (0x14a) — the touchscreen's contact button: 1 while
/// any touch is active, 0 when none is.
pub const BTN_TOUCH: u16 = 0x14a;

/// The tracking-id ceiling: ids live in `1..=TRACKING_ID_MAX`. 0 is
/// avoided (a fresh id must never read like a slot index), and -1 is
/// reserved (the kernel's inactive marker, never a live id). The
/// declared axis band is exactly this: min -1, max TRACKING_ID_MAX.
pub const TRACKING_ID_MAX: i32 = 32_767;

/// Every classified failure of the touch lane. Nothing here is
/// retried or masked — the caller prints and decides.
#[derive(Debug)]
pub enum TouchError {
    /// /dev/uinput could not be opened (missing node, no
    /// permission) — the same grant the pointer lane rides.
    Open(String),
    /// The device setup (event bits, MT axes, name) failed.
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
    /// A slot outside the device's slot count was handed over — the
    /// bubble list has outgrown the armed band, a session bug refused
    /// here so the wire never misroutes a touch (with the 50-slot
    /// realtime law armed, only a list past its own ceiling can reach
    /// it — the config lane refuses that first).
    SlotOutOfRange { slot: usize, slots: usize },
}

/// The adaptive arm's floor (night-caffeine-3): below eight slots
/// the touchscreen lane stops being a multitouch estate — a kernel
/// refusing even this band is a kernel the lane names loudly, never
/// a silent shrink past usefulness.
const SLOT_BAND_FLOOR: usize = 8;

/// The next band the adaptive arm offers a refusing kernel: the
/// band halved, while the result stays at or above the floor — None
/// when the floor is reached (the kernel refused every shape the
/// estate can honestly arm, and the refusal names that). Pure —
/// pinned by the slot band tests.
fn next_slot_band(band: usize) -> Option<usize> {
    let next = band / 2;
    (next >= SLOT_BAND_FLOOR).then_some(next)
}

impl core::fmt::Display for TouchError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            // The remedy rides the detail: the open's call site names
            // the TRUE uaccess state (night-caffeine-3 — the reboot
            // bug) through `uaccess::remedy`, so the one line the
            // owner reads carries the exact command their state
            // needs. A bare construction keeps the cause only; the
            // state-aware recipes are pinned in the uaccess tests.
            TouchError::Open(detail) => write!(f, "cannot open /dev/uinput: {detail}"),
            TouchError::Setup(detail) => {
                write!(f, "the virtual touchscreen setup failed: {detail}")
            }
            TouchError::Create(detail) => {
                write!(f, "the kernel refused the virtual touchscreen: {detail}")
            }
            TouchError::Write(detail) => {
                write!(f, "the virtual touchscreen refused an event: {detail}")
            }
            TouchError::OutOfRange { x, y, max_x, max_y } => write!(
                f,
                "({x}, {y}) is outside the virtual touchscreen's axes \
                 (0..={max_x}, 0..={max_y}) — a bubble sits beyond the session's output size"
            ),
            TouchError::SlotOutOfRange { slot, slots } => write!(
                f,
                "slot {slot} is outside the virtual touchscreen's slots (0..={}) — the \
                 bubble list drifted under the session",
                slots - 1
            ),
        }
    }
}

impl std::error::Error for TouchError {}

/// BTN_TOUCH rides the FIRST touch down: only an empty touchscreen
/// behind this press means the button flips to 1. Pure, so the law
/// is pinnable without a device.
pub fn btn_touch_on_down(active_before: usize) -> bool {
    active_before == 0
}

/// BTN_TOUCH rides the LAST touch up: only an empty touchscreen
/// after this lift means the button flips to 0. Pure — the law's
/// other half.
pub fn btn_touch_on_lift(active_after: usize) -> bool {
    active_after == 0
}

/// The next tracking id, pure: strictly monotonic inside the band,
/// and the wrap lands on 1 — never 0 (an id a careless reader could
/// mistake for a slot index), never -1 (the kernel's inactive
/// marker). A wrap needs `TRACKING_ID_MAX` presses between two
/// concurrently-held touches of one id — a session shape the 26-slot
/// books cannot produce.
pub fn advance_tracking_id(prev: i32) -> i32 {
    if prev >= TRACKING_ID_MAX { 1 } else { prev + 1 }
}

/// The touch-down frame's events, pure — the tests pin the protocol
/// and the methods only carry the IO. The order is the protocol-B
/// law: the slot first (everything after belongs to it), the fresh
/// tracking id, the position, and the contact button only when this
/// is the first active touch. There is NO motion event in the frame
/// — a touch lands where it lives, and that is the aim-jump
/// retirement itself: the wire cannot carry a swipe the frame never
/// wrote.
pub fn touch_down_events(
    slot: i32,
    tracking_id: i32,
    x: i32,
    y: i32,
    btn_touch: bool,
) -> Vec<[u8; 24]> {
    let mut events = Vec::with_capacity(5);
    events.push(encode_event(EV_ABS, ABS_MT_SLOT, slot));
    events.push(encode_event(EV_ABS, ABS_MT_TRACKING_ID, tracking_id));
    events.push(encode_event(EV_ABS, ABS_MT_POSITION_X, x));
    events.push(encode_event(EV_ABS, ABS_MT_POSITION_Y, y));
    if btn_touch {
        events.push(encode_event(EV_KEY, BTN_TOUCH, 1));
    }
    events
}

/// The touch-up frame's events, pure: the slot, the inactive marker,
/// and the contact button only when this is the last active touch.
/// No position ever rides a lift — the contact ended where it
/// lived.
pub fn touch_up_events(slot: i32, btn_touch: bool) -> Vec<[u8; 24]> {
    let mut events = Vec::with_capacity(3);
    events.push(encode_event(EV_ABS, ABS_MT_SLOT, slot));
    events.push(encode_event(EV_ABS, ABS_MT_TRACKING_ID, -1));
    if btn_touch {
        events.push(encode_event(EV_KEY, BTN_TOUCH, 0));
    }
    events
}

/// The press edge on the mask book (night-cybergym-8, the
/// anti-tornado hardening): the bit sets — or STAYS set (a
/// re-press on an active slot replaces the contact with a fresh
/// tracking id and position, a legal protocol-B move, and never
/// double-books) — and BTN_TOUCH flips to 1 only when the screen
/// was empty behind the press. Pure, so the law is pinnable
/// without a device.
#[must_use]
pub fn mask_press(mask: u64, slot: usize) -> (u64, bool) {
    debug_assert!(slot < 64, "the 50-key domain's slots all fit the u64 book");
    let bit = 1u64 << slot;
    (mask | bit, btn_touch_on_down(mask.count_ones() as usize))
}

/// The lift edge on the mask book: `None` on an INACTIVE slot (a
/// ghost lift — a release whose press was swallowed or lost — is a
/// NO-OP; the book never double-decrements, so the wire's contact
/// count and the book can never drift apart the way the old single
/// count could), else the cleared mask and whether this was the
/// LAST contact (the BTN_TOUCH 0 edge). Pure.
#[must_use]
pub fn mask_lift(mask: u64, slot: usize) -> Option<(u64, bool)> {
    debug_assert!(slot < 64, "the 50-key domain's slots all fit the u64 book");
    let bit = 1u64 << slot;
    if mask & bit == 0 {
        return None;
    }
    let new = mask & !bit;
    Some((new, btn_touch_on_lift(new.count_ones() as usize)))
}

/// The lift-all frame's events, pure: EVERY slot's tracking id reset
/// to the inactive marker, the button's final 0, all in ONE report
/// (the anti-tornado lift — the player drops the whole book
/// atomically when an event-stream loss means nothing held can be
/// trusted, the same law the tornado resync rides for the pointer).
pub fn lift_all_events(slots: usize, any_active: bool) -> Vec<[u8; 24]> {
    let mut events = Vec::with_capacity(slots * 2 + 1);
    for slot in 0..slots {
        events.push(encode_event(EV_ABS, ABS_MT_SLOT, slot as i32));
        events.push(encode_event(EV_ABS, ABS_MT_TRACKING_ID, -1));
    }
    if any_active {
        events.push(encode_event(EV_KEY, BTN_TOUCH, 0));
    }
    events
}

/// The virtual touchscreen: one uinput multitouch device, created at
/// session start, destroyed on drop. Single-threaded by contract —
/// the player's event loop is the only caller (the same contract the
/// pointer carries). Every bubble owns one slot for the session; the
/// interior-mutability books (the per-slot contact MASK and the
/// tracking-id wheel) are the books the press/lift laws read.
///
/// night-cybergym-8, the anti-tornado hardening: the old book was a
/// single active-touch COUNT — a press on an already-active slot
/// double-booked it and a lift of an inactive slot decremented it,
/// so the count drifted from the wire's truth until BTN_TOUCH rode
/// a 1 with zero contacts (the ghost contact that pinned the
/// compositor's cursor at a bubble's position — the owner's live
/// tornado report), and `lift_all`'s early return on a zero count
/// skipped the sweep that would have healed it. The mask book is
/// idempotent by construction (a ghost lift is a no-op; a re-press
/// never double-books), and the sweep ALWAYS runs.
pub struct MultiTouch {
    fd: OwnedFd,
    slots: usize,
    max_x: i32,
    max_y: i32,
    /// The per-slot contact mask — one bit per slot, the wire's own
    /// truth (night-cybergym-8: the count that could drift died with
    /// the ghost-contact class; the mask cannot).
    active_mask: Cell<u64>,
    /// The last tracking id handed out — the monotonic wheel.
    last_tracking_id: Cell<i32>,
}

impl MultiTouch {
    /// Create the kernel device: a protocol-B multitouch touchscreen
    /// with `slots` touch slots, the position axes spanning the
    /// session's output, and BTN_TOUCH — nothing else. The slot count
    /// is the CALLER's law: `on` arms the domain ceiling (50, the
    /// realtime slot law above — live adds stay in-band), so a count
    /// smaller than the live list is a caller's bug the bounds guard
    /// below names; zero slots is refused here outright.
    pub fn create(max_x: i32, max_y: i32, slots: usize) -> Result<Self, TouchError> {
        if slots == 0 {
            return Err(TouchError::Setup(
                "zero slots — the touchscreen is created from the 50-key domain's ceiling, \
                 never an empty band"
                    .to_string(),
            ));
        }
        if slots - 1 > i32::MAX as usize {
            return Err(TouchError::Setup(format!(
                "{slots} slots — the slot axis cannot carry them"
            )));
        }
        let fd = open_node().map_err(|e| {
            // The refusal names its true state (night-caffeine-3): a
            // permission denial is one of THREE live facts (no rule,
            // the reboot case's unlanded ACL, no local seat), a
            // missing node is a module question — each carries its
            // own one-command remedy, probed without root on the
            // error path alone (never the happy path, never miri).
            let detail = match e.kind() {
                std::io::ErrorKind::PermissionDenied => {
                    format!("{e} — {}", uaccess::remedy(uaccess::probe()))
                }
                std::io::ErrorKind::NotFound => {
                    format!("{e} — {}", uaccess::MODULE_MISSING_REMEDY)
                }
                _ => e.to_string(),
            };
            TouchError::Open(detail)
        })?;
        let mut touch = Self {
            fd,
            slots,
            max_x,
            max_y,
            active_mask: Cell::new(0),
            last_tracking_id: Cell::new(0),
        };
        let setup = |request, bit| {
            set_bit(&touch.fd, request, bit).map_err(|e| TouchError::Setup(e.to_string()))
        };
        setup(UI_SET_EVBIT, EV_SYN as u64)?;
        setup(UI_SET_EVBIT, EV_KEY as u64)?;
        setup(UI_SET_EVBIT, EV_ABS as u64)?;
        setup(UI_SET_KEYBIT, BTN_TOUCH as u64)?;
        setup(UI_SET_ABSBIT, ABS_MT_SLOT as u64)?;
        setup(UI_SET_ABSBIT, ABS_MT_TRACKING_ID as u64)?;
        setup(UI_SET_ABSBIT, ABS_MT_POSITION_X as u64)?;
        setup(UI_SET_ABSBIT, ABS_MT_POSITION_Y as u64)?;
        // The kernel-acceptance arm (night-caffeine-3, the adaptive
        // multitouch law): the declared band is the DOMAIN's ceiling
        // and every kernel 6.6-and-newer arms it as declared — but
        // the arm FOLLOWS THE KERNEL'S WORD: a UI_DEV_CREATE EINVAL
        // (a future kernel's own ceiling, a constrained build)
        // halves the band and re-arms, down to the floor. The armed
        // count is the truth the session reports; live adds past a
        // shrunk band are refused loud by the bounds guard (the slot
        // law's own naming). No hardcoded band survives a kernel
        // that speaks otherwise.
        let mut armed = slots;
        loop {
            touch.slots = armed;
            touch.commit_setup()?;
            match create_device(&touch.fd) {
                Ok(()) => break,
                Err(e) if e.kind() == std::io::ErrorKind::InvalidInput => {
                    armed = next_slot_band(armed).ok_or_else(|| {
                        TouchError::Create(format!(
                            "the kernel refused every band down to {armed} slots \
                             (EINVAL at UI_DEV_CREATE): {e}"
                        ))
                    })?;
                }
                Err(e) => return Err(TouchError::Create(e.to_string())),
            }
        }
        Ok(touch)
    }

    /// Write the device's identity and axis ranges. The MT axes are
    /// the whole protocol: the position axes span the output, the
    /// SLOT axis declares the slot count (its max is `slots - 1 —
    /// the kernel's input core reads the slot count from exactly
    /// that), and the TRACKING_ID axis declares the band -1..=MAX
    /// (-1 must be a LEGAL value: the input core drops absolute
    /// values outside the declared band, and the inactive marker is
    /// half the protocol).
    fn commit_setup(&self) -> Result<(), TouchError> {
        let setup = libc::uinput_user_dev {
            name: name_array(DEVICE_NAME).map_err(|e| TouchError::Setup(e.to_string()))?,
            id: libc::input_id {
                bustype: 0x03,   // BUS_USB (linux/hid.h) — the identity
                vendor: 0x1d6b,  // the Linux Foundation's vendor id,
                product: 0x5554, // "UT" — the touchscreen's own honest product
                version: 1,
            },
            ff_effects_max: 0,
            absmax: {
                let mut a = [0i32; ABS_CNT];
                a[ABS_MT_POSITION_X as usize] = self.max_x;
                a[ABS_MT_POSITION_Y as usize] = self.max_y;
                a[ABS_MT_SLOT as usize] = (self.slots - 1) as i32;
                a[ABS_MT_TRACKING_ID as usize] = TRACKING_ID_MAX;
                a
            },
            absmin: {
                let mut a = [0i32; ABS_CNT];
                a[ABS_MT_TRACKING_ID as usize] = -1;
                a
            },
            absfuzz: [0; ABS_CNT],
            absflat: [0; ABS_CNT],
        };
        write_setup(&self.fd, &setup).map_err(|e| TouchError::Setup(e.to_string()))
    }

    /// The slot count the device was created with (the bubble count
    /// at `on` time).
    pub fn slots(&self) -> usize {
        self.slots
    }

    /// The axis range the device was created with (the session's
    /// output size minus one on each axis).
    pub fn axes(&self) -> (i32, i32) {
        (self.max_x, self.max_y)
    }

    /// Check a coordinate against the axes — the one guard every
    /// positional entry point rides (the same band law the pointer
    /// lane carries).
    fn check(&self, x: i32, y: i32) -> Result<(), TouchError> {
        if (0..=self.max_x).contains(&x) && (0..=self.max_y).contains(&y) {
            Ok(())
        } else {
            Err(TouchError::OutOfRange {
                x,
                y,
                max_x: self.max_x,
                max_y: self.max_y,
            })
        }
    }

    /// Check a slot against the device's slot count (the slot law's
    /// bounds guard).
    fn check_slot(&self, slot: usize) -> Result<i32, TouchError> {
        if slot < self.slots {
            Ok(slot as i32)
        } else {
            Err(TouchError::SlotOutOfRange {
                slot,
                slots: self.slots,
            })
        }
    }

    /// Write one event frame: the events plus the closing
    /// SYN_REPORT, on the shared writer both virtual devices ride.
    fn emit(&self, events: &[[u8; 24]]) -> Result<(), TouchError> {
        write_frame(&self.fd, events).map_err(|e| TouchError::Write(e.to_string()))
    }

    /// Touch down (the hold lane's down half): plant a fresh tracking
    /// id on the bubble's own slot at its fixed coordinates. This is
    /// the whole oxyzenQ-77ADC move — no aim, no settle, no jitter, no motion
    /// frame: the touch lands where it lives, and the pointer never
    /// moves for it.
    pub fn press(&self, slot: usize, x: i32, y: i32) -> Result<(), TouchError> {
        self.check(x, y)?;
        let slot = self.check_slot(slot)?;
        // The mask book (night-cybergym-8): a re-press on an
        // ACTIVE slot replaces the contact (a fresh tracking id and
        // position — a legal protocol-B move) without a second bit
        // and without a second BTN_TOUCH edge; the book and the
        // wire cannot drift apart.
        let (new_mask, btn_edge) = mask_press(self.active_mask.get(), slot as usize);
        let tracking_id = advance_tracking_id(self.last_tracking_id.get());
        self.last_tracking_id.set(tracking_id);
        let events = touch_down_events(slot, tracking_id, x, y, btn_edge);
        self.emit(&events)?;
        self.active_mask.set(new_mask);
        Ok(())
    }

    /// Touch up (the hold lane's up half): reset the slot's tracking
    /// id to the inactive marker. Each hold bubble lifts its OWN
    /// slot on its own keyup — the retired one-button law's
    /// replacement (the last touch lifts BTN_TOUCH; every other lift
    /// is silent on the button).
    pub fn lift(&self, slot: usize) -> Result<(), TouchError> {
        let slot = self.check_slot(slot)?;
        // The mask book: a lift of an INACTIVE slot (a ghost — the
        // release of a press the wire never saw, or one already
        // lifted) is a NO-OP, idempotent by construction. The old
        // count book decremented anyway, and the drift it bred was
        // the ghost-contact class.
        if let Some((new_mask, last)) = mask_lift(self.active_mask.get(), slot as usize) {
            let events = touch_up_events(slot, last);
            self.emit(&events)?;
            self.active_mask.set(new_mask);
        }
        Ok(())
    }

    /// (night-cybergym-3) The tap twin — press, the schedule's hold
    /// pause, lift — retired with the tap mode: the multitouch lane
    /// is realtime (the key holds the finger, the keyup lifts it),
    /// and the single-touch virtual click schedule it paced is gone
    /// from the product. [`pause_ns`] still paces the pointer lane's
    /// own waits.
    /// Lift EVERY slot in one frame (the anti-tornado lift): the
    /// whole book drops atomically — the exit resync, the edit-mode
    /// entry, and the overflow resync all ride it, so the game
    /// never inherits a held finger from a lost event.
    pub fn lift_all(&self) -> Result<(), TouchError> {
        // The sweep ALWAYS runs (night-cybergym-8, the self-healing
        // resync): the wire ends with zero contacts whatever the
        // book said — the old early return on a zero count skipped
        // the sweep exactly when a desynced book needed it most (a
        // book that read zero while the wire still carried contacts
        // — the ghost that outlived its own anti-tornado law).
        let events = lift_all_events(self.slots, true);
        self.emit(&events)?;
        self.active_mask.set(0);
        Ok(())
    }
}

impl Drop for MultiTouch {
    fn drop(&mut self) {
        // The destroy is best-effort by the shared primitive's own
        // contract; the fd then closes itself (the OwnedFd field
        // drops after this runs).
        destroy_device(&self.fd);
    }
}

#[cfg(test)]
#[path = "../../test/mtouch_tests.rs"]
mod tests;
