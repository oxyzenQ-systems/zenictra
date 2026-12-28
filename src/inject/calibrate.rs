// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The adaptive profile's self-calibration (night-frontier-Z14,
//! move 4) — the seat's own wake jitter, measured once at boot,
//! sets the tail.
//!
//! The three oxyzenQ-77ADC profiles shipped fixed tails since
//! night-masterzen-2 (adaptive 200 us, low-latency 600, balance
//! 120): the words promised adaptation, the number was a
//! constant. This file makes the name true without moving any
//! surface: the ADAPTIVE profile's live tail becomes the seat's
//! own measured law —
//!
//! - `measure()`: 24 absolute `clock_nanosleep` waits of 2 ms,
//!   no spin, the worst wake overshoot the seat produced (the
//!   raw-wake jitter the engine table publishes as the floor
//!   row — the same measurement shape, now the product's own
//!   boot step);
//! - the pure law `calibrated_tail_ns`: the worst sample plus a
//!   labeled 50 us margin, clamped into the family's own span
//!   [50 us, 600 us] (the floor keeps the spin's dignity, the
//!   cap is the low-latency profile's own ceiling — adaptive
//!   never out-spins the gamer posture; a seat whose jitter
//!   rides past the cap keeps the cap and the breach is the
//!   labeled engineering scope, never a hidden promise);
//! - `adopt()`: the boot's one call — the tail lands in the
//!   live atomic (`set_spin_tail_ns`, the instant-switch law's
//!   own lane) and in this module's boot cache.
//!
//! The guarantee the law buys, stated with its scopes: with the
//! tail at the seat's own measured worst-plus-margin, a wait's
//! median overshoot lands in the clock-read granularity class
//! (the measured table's own law) BY CONSTRUCTION on any seat —
//! the fixed 200 us only bought it on seats whose jitter rode
//! under 200 us. The margin absorbs the tail risk a 24-sample
//! window cannot see (the empirical worst is a sample of the
//! distribution's worst, not its bound — labeled, stated). The
//! whole-space proof is the pure law's own arithmetic (the
//! bounds and the coverage hold for every input, the unit pins
//! the boundary cells including u64::MAX's saturating path);
//! the per-seat guarantee is measured (the engine row's own
//! instrument, re-run under the calibrated tail).
//!
//! The other two profiles keep their fixed tails — their
//! contract is a number, and the sheet's words stay true. A
//! mid-session switch to adaptive rides the BOOT's calibration
//! (one number per boot, whatever the sheet clicks in between)
//! or the nominal 200 us law when the boot ran another profile:
//! no click ever blocks on a 48 ms calibration, and the verbose
//! ledger names which number is live.

use crate::inject::pacing::{now_ns, set_spin_tail_ns};

/// The calibration's sample count — 24 absolute waits, the
/// bounded one-time boot cost (~48 ms).
pub const SAMPLES: usize = 24;

/// Each sample's wait, nanoseconds — the aim-settle's own scale
/// (15 ms waits paced by the engine in production, 2 ms here:
/// the scheduler's wake behavior the tail must cover).
pub const SAMPLE_WAIT_NS: u64 = 2_000_000;

/// The labeled engineering margin over the sample window's own
/// worst: the tail risk a 24-sample window cannot see.
pub const MARGIN_NS: u64 = 50_000;

/// The calibration's floor — the spin's own dignity; below this
/// the tail refuses to go even on a clock-tight seat.
pub const FLOOR_NS: u64 = 50_000;

/// The calibration's cap — the low-latency profile's own ceiling:
/// adaptive never out-spins the gamer posture.
pub const CAP_NS: u64 = 600_000;

/// The boot's calibration cache: 0 means "no calibration this
/// boot" (the nominal law answers); any other value is the tail
/// the boot adopted. Relaxed ordering — the player is
/// single-threaded at every reader and writer.
static CALIBRATED: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);

/// The pure law: the samples' own worst plus the margin, clamped
/// into the family's span. Whole-space by arithmetic — the bounds
/// hold for every input (the saturating add carries u64::MAX),
/// and the coverage law holds whenever the clamp does not bite:
/// the tail is at least the worst sample plus the margin.
pub fn calibrated_tail_ns(samples: &[u64]) -> u64 {
    const {
        assert!(
            FLOOR_NS <= CAP_NS,
            "the family's own span must be well-ordered"
        );
    }
    let worst = samples.iter().copied().fold(0u64, u64::max);
    worst.saturating_add(MARGIN_NS).clamp(FLOOR_NS, CAP_NS)
}

/// One raw-wake sample: an absolute `clock_nanosleep` of
/// `wait_ns` with no spin tail, the wake overshoot past the
/// deadline in nanoseconds (TIMER_ABSTIME never wakes early, so
/// the sample is one-sided by the kernel's own semantics).
fn sample_raw_wake_ns(wait_ns: u64) -> u64 {
    let start = now_ns();
    let deadline = start.saturating_add(wait_ns);
    // SAFETY: the same call the precise wait itself rides — the
    // timespec is read by reference, nothing is written (the
    // remainder pointer is NULL), and the clock id and flags are
    // the kernel's own constants.
    let req = libc::timespec {
        tv_sec: (deadline / 1_000_000_000) as i64,
        tv_nsec: (deadline % 1_000_000_000) as libc::c_long,
    };
    unsafe {
        libc::clock_nanosleep(
            libc::CLOCK_MONOTONIC,
            libc::TIMER_ABSTIME,
            &req,
            std::ptr::null_mut(),
        );
    }
    now_ns().saturating_sub(deadline)
}

/// The boot's measurement: (the samples' worst, the calibrated
/// tail). Pure sampling — no state moves; the caller decides
/// what to adopt.
pub fn measure() -> (u64, u64) {
    let mut worst = 0u64;
    for _ in 0..SAMPLES {
        let sample = sample_raw_wake_ns(SAMPLE_WAIT_NS);
        worst = worst.max(sample);
    }
    (worst, calibrated_tail_ns(&[worst]))
}

/// The boot's one adoption: the tail lands in the live atomic
/// (the instant-switch law's own lane) and in the boot cache
/// every later switch to adaptive reads.
pub fn adopt(tail_ns: u64) {
    CALIBRATED.store(tail_ns, std::sync::atomic::Ordering::Relaxed);
    set_spin_tail_ns(tail_ns);
}

/// The adaptive profile's live tail: the boot's calibration when
/// this boot ran one, the nominal 200 us law otherwise (a
/// session that booted on another profile and switched in
/// mid-flight — the verbose ledger names which number is live).
pub fn adaptive_tail_ns() -> u64 {
    let cached = CALIBRATED.load(std::sync::atomic::Ordering::Relaxed);
    if cached == 0 {
        crate::inject::pacing::SPIN_TAIL_NS
    } else {
        cached
    }
}
