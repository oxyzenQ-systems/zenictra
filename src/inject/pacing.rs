// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The injector's pacing lane (night-cybercryo-3, the 600-LOC
//! split): the pause/spin-tail/clock cluster moved whole from
//! inject/mod.rs — the aim-settle pause, the LIVE spin tail (the
//! engine profile's runtime knob), the guarded pause and the
//! monotonic clock. One concern one file: mod.rs owns the device
//! and the frames, this file owns the time.

/// The pause between the aim frame and the press, whole milliseconds
/// (see [`Injector::click_schedule`]).
pub const AIM_SETTLE_MS: u64 = 15;
/// The pause between the aim frame and the press (see
/// [`Injector::aim`]).
/// The busy-spin tail of the precise wait, whole nanoseconds
/// (night-masterzen-4, the owner's gaming ask): the scheduler wakes
/// a sleeping thread with up to ~a millisecond of jitter; the spin
/// tightens the landing to microseconds on any kernel, RT or not.
/// A 200 µs tail costs nothing measurable on a modern core and
/// buys the precision the gaming lane asked for.
///
/// Since night-masterzen-2 the tail is the oQs-ZADC profile's own
/// knob (adaptive 200 µs — the shipped law the battery pins,
/// low-latency 600 µs, balance 120 µs): a live atomic the player
/// retunes realtime from the settings store, [`set_spin_tail_ns`]. The
/// default stays the adaptive law's 200 µs — a binary that never
/// loads settings pins exactly the law the click battery pins.
///
/// Since night-frontier-Z14 (move 4) the ADAPTIVE profile's live
/// tail is the seat's own measured law: the boot measures the
/// raw wake jitter once ([`crate::inject::calibrate`]) and adopts
/// worst-plus-margin clamped into [50 µs, 600 µs] — the nominal
/// 200 µs stays the law before any calibration, the law a
/// mid-session switch rides when the boot ran another profile,
/// and the law every fixed-tail pin still names.
pub const SPIN_TAIL_NS: u64 = 200_000;

/// The live spin tail (see [`SPIN_TAIL_NS`]): the player sets it
/// from the oQs-ZADC profile at startup and on every sheet change.
/// Relaxed ordering — one writer, one reader, same thread.
static LIVE_SPIN_TAIL_NS: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(SPIN_TAIL_NS);

/// Set the live spin tail (the oQs-ZADC profile's knob).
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
pub(crate) fn now_ns() -> u64 {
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

/// `CLOCK_MONOTONIC` now, whole milliseconds (night-cybergym-18): the
/// ruler of the echo identity. The kernel stamps an event with this
/// same clock as it passes the write down, and the compositor hands
/// that stamp to the client as the event's time — so a stamp read
/// just before a write brackets the stamp the write comes home with.
pub fn monotonic_ms() -> u32 {
    ms_u32(now_ns() / 1_000_000)
}

/// Nanoseconds-over-milliseconds as the u32 the kernel's own stamps
/// use (night-oQs-1): the value WRAPS at 2^32 ms, exactly like the
/// CLOCK_MONOTONIC millisecond the compositor hands back — the
/// comparator that reads it (`echo_identity`) is wrap-aware. The old
/// lane saturated at u32::MAX instead, so after 49.7 days of uptime
/// every stamp read the same number, no injected arrow matched its
/// echo window any more, and the re-injection loop the echo law
/// exists to prevent came back on every long-lived machine.
#[must_use]
pub const fn ms_u32(ms: u64) -> u32 {
    ms as u32
}
