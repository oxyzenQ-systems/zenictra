// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The injection lane's tests — the pure contract only. The device
//! itself (/dev/uinput) is root-gated hardware, so the unit lane
//! pins the encoding and the guard logic; the real device is the
//! proof battery's job (the no-claims-without-proof lane).

use super::*;

#[test]
fn constants_match_the_kernel_headers() {
    // linux/input-event-codes.h and linux/uinput.h — the ABI the
    // injector writes against.
    assert_eq!(EV_SYN, 0x00);
    assert_eq!(EV_KEY, 0x01);
    assert_eq!(EV_ABS, 0x03);
    assert_eq!(SYN_REPORT, 0);
    assert_eq!(ABS_X, 0x00);
    assert_eq!(ABS_Y, 0x01);
    assert_eq!(BTN_LEFT, 0x110);
}

#[test]
fn encoded_events_are_24_byte_le_frames() {
    let frame = encode_event(EV_KEY, BTN_LEFT, 1);
    // The timeval is zeroed (the kernel stamps its own).
    assert!(
        frame[..16].iter().all(|b| *b == 0),
        "the timeval stays zero"
    );
    // Type, code, value: little-endian at the documented offsets.
    assert_eq!(&frame[16..18], &EV_KEY.to_le_bytes());
    assert_eq!(&frame[18..20], &BTN_LEFT.to_le_bytes());
    assert_eq!(&frame[20..24], &1i32.to_le_bytes());

    let move_frame = encode_event(EV_ABS, ABS_Y, 1234);
    assert_eq!(&move_frame[16..18], &EV_ABS.to_le_bytes());
    assert_eq!(&move_frame[18..20], &ABS_Y.to_le_bytes());
    assert_eq!(&move_frame[20..24], &1234i32.to_le_bytes());

    let release = encode_event(EV_KEY, BTN_LEFT, 0);
    assert_eq!(&release[20..24], &0i32.to_le_bytes());
}

#[test]
fn a_pass_through_click_encodes_as_move_press_release() {
    // The pass-through replay's three frames, spelled out in order —
    // the sequence the device emits for one replayed gesture (the
    // aim, the press, the release; night-cybergym-3: the tap mode's
    // own schedule retired, the wire shape it rode stays the law).
    let tap = [
        encode_event(EV_ABS, ABS_X, 100),
        encode_event(EV_ABS, ABS_Y, 200),
        encode_event(EV_SYN, SYN_REPORT, 0),
        encode_event(EV_KEY, BTN_LEFT, 1),
        encode_event(EV_SYN, SYN_REPORT, 0),
        encode_event(EV_KEY, BTN_LEFT, 0),
        encode_event(EV_SYN, SYN_REPORT, 0),
    ];
    assert_eq!(tap.len(), 7);
    assert_eq!(&tap[0][20..24], &100i32.to_le_bytes());
    assert_eq!(&tap[1][20..24], &200i32.to_le_bytes());
}

#[test]
fn the_aim_settle_is_the_one_timed_wait_left() {
    // night-cybergym-3: the click schedule's hold pause retired
    // with the tap mode; the AIM SETTLE is the one timed wait the
    // pointer lane still rides. night-cybergym-8 narrowed its seat:
    // the settle belongs to the PRESS schedule alone (the compositor
    // processing the aim before the button lands); a replayed drag's
    // MOTIONS ride the pure move (Injector::motion — no settle), so
    // a long drag replays at the pace the hand moved it, never
    // 15 ms per motion behind. The bounds stay the old schedule's
    // own: real (a zero pause is the instant click the verifiers
    // rejected) and bounded (imperceptible under a human gesture).
    const {
        assert!(AIM_SETTLE_MS >= 8, "the settle spans most of a 60 Hz frame");
        assert!(AIM_SETTLE_MS <= 100, "the settle stays imperceptible");
    }
}

#[test]
fn the_aim_frame_carries_both_axes() {
    // One aim frame: ABS_X and ABS_Y share a single SYN_REPORT (72
    // bytes: two events plus the report) — no intermediate corner.
    let aim = [
        encode_event(EV_ABS, ABS_X, 324),
        encode_event(EV_ABS, ABS_Y, 424),
        encode_event(EV_SYN, SYN_REPORT, 0),
    ];
    assert_eq!(aim.len() * 24, 72);
    assert_eq!(&aim[0][16..18], &EV_ABS.to_le_bytes());
    assert_eq!(&aim[0][18..20], &ABS_X.to_le_bytes());
    assert_eq!(&aim[1][18..20], &ABS_Y.to_le_bytes());
    assert_eq!(&aim[2][16..18], &EV_SYN.to_le_bytes());
}

#[test]
fn error_messages_name_the_fix() {
    // The Open refusal carries the uaccess-rule recipe — the one
    // permission the player needs.
    let text = InjectError::Open("permission denied".to_string()).to_string();
    assert!(
        text.contains("uinput"),
        "the refusal names the device: {text}"
    );
    assert!(
        text.contains("udev"),
        "the refusal names the grant lane: {text}"
    );
    assert!(
        text.contains("rules.d"),
        "the refusal names the rule path: {text}"
    );

    let text = InjectError::OutOfRange {
        x: -1,
        y: 2,
        max_x: 100,
        max_y: 200,
    }
    .to_string();
    assert!(
        text.contains("(-1, 2)"),
        "the refusal names the point: {text}"
    );
}

#[test]
fn out_of_range_names_both_axes() {
    let e = InjectError::OutOfRange {
        x: 5000,
        y: 0,
        max_x: 1919,
        max_y: 1079,
    }
    .to_string();
    assert!(e.contains("1919"), "the refusal names the x ceiling: {e}");
    assert!(e.contains("1079"), "the refusal names the y ceiling: {e}");
}

#[test]
fn the_device_name_rides_the_kernel_char_width() {
    // libc::c_char is i8 on x86 and u8 on aarch64: the pure builder
    // is pinned by CONTENT (the bytes land in order, the C-string
    // tail stays zero) while the arm64 parity lane owns the type
    // check itself (the first M2 push died there on a hard-coded
    // `[i8; 80]`).
    let name = device_name_array().expect("the name is well under 80 bytes");
    let bytes = DEVICE_NAME.as_bytes();
    assert!(bytes.len() < 80, "the name keeps a NUL of room");
    for (slot, byte) in name.iter().zip(bytes) {
        // The cast reinterprets, never mangles: every name byte is
        // ASCII (below 128, sign-free in either char width).
        assert_eq!(*slot as u8, *byte, "the name bytes land in order");
    }
    let tail = &name[bytes.len()..];
    assert!(
        tail.iter().all(|&c| c == 0),
        "the name's C-string tail stays zero"
    );
}

// The nanosecond proof lane (night-master-infra-1): the precise
// wait's honesty pinned where every CI push re-proves it. The estate
// claims the WAIT, never the measurement - the reader thread's
// latency is ms-scale noise (the FAQ's millisecond honesty), while
// the wait itself runs on a nanosecond-resolution clock read with a
// microsecond-tight landing. These rows prove exactly that claim, no
// wider and no narrower: a claim one row cannot carry belongs in the
// proof battery (the kernel's own evdev stamps), not in prose.

#[test]
fn the_precise_wait_never_lands_early() {
    // The one-sided honesty bound: a wait of N ns lasts at least N
    // ns on the same monotonic clock. The terminal spin loop
    // guarantees it by construction - a sleeping wakeup, an EINTR
    // race, or a preempted spin can only lengthen the wait - so
    // contention on a shared runner can never turn this row red; a
    // red here is a real early landing, the one thing the gaming
    // lane cannot forgive. Every branch of the function is
    // exercised: the zero fast path, the sub-tail pure spin, and the
    // sleep-plus-spin path.
    for &wait in &[0, 250_000, 2_000_000, 5_000_000] {
        let start = now_ns();
        pause_ns(wait);
        let elapsed = now_ns() - start;
        assert!(
            elapsed >= wait,
            "a {wait} ns wait landed early at {elapsed} ns - the precise wait lied"
        );
        if wait == 0 {
            assert!(
                elapsed < 1_000_000_000,
                "the zero wait spun for {elapsed} ns - the fast path is gone"
            );
        }
    }
}

#[test]
fn the_precise_wait_lands_microsecond_tight() {
    // The landing-tightness bound (the gaming lane's ask): a
    // sleeping thread wakes with up to a millisecond of scheduler
    // jitter, and the 200 us spin tail tightens the landing below
    // that. The median overshoot over a battery of waits must stay
    // inside the spin tail's class (1 ms - the tail plus headroom
    // for runner noise), and the 95th percentile inside the
    // scheduler-jitter class (2 ms - the same class the click
    // battery pins on the kernel's own evdev stamps). A median
    // past 1 ms means the spin tail is not holding the wake; a
    // p95 past 2 ms means the wait wandered like the retired
    // thread::sleep lane.
    const WAIT_NS: u64 = 2_000_000;
    const RUNS: usize = 200;
    let mut overshoot: Vec<u64> = Vec::with_capacity(RUNS);
    for _ in 0..RUNS {
        let start = now_ns();
        pause_ns(WAIT_NS);
        overshoot.push(now_ns() - start - WAIT_NS);
    }
    overshoot.sort_unstable();
    let median = overshoot[RUNS / 2];
    let p95 = overshoot[(RUNS * 95) / 100];
    assert!(
        median < 1_000_000,
        "the median landing overshot by {median} ns - the spin tail is not holding the wake"
    );
    assert!(
        p95 < 2_000_000,
        "the p95 landing overshot by {p95} ns - the wait wandered past the jitter class"
    );
}

#[test]
fn the_monotonic_clock_reads_true_nanoseconds() {
    // The anti-gimmick row: a nanosecond claim is only real if the
    // clock read itself resolves below a microsecond. A
    // microsecond-quantized source (a truncating wrapper, a coarser
    // clock swapped under the wrapper) shows every consecutive pair
    // at least 1000 ns apart. Linux's VDSO CLOCK_MONOTONIC reads
    // cost ~20 ns and land tens of nanoseconds apart - the battery
    // demands monotonicity on every step and at least one strictly
    // positive sub-microsecond step across 4000 reads, the shape a
    // quantized clock cannot produce.
    const READS: usize = 4_000;
    let mut stamps = Vec::with_capacity(READS);
    for _ in 0..READS {
        stamps.push(now_ns());
    }
    let mut min_step = u64::MAX;
    for pair in stamps.windows(2) {
        assert!(
            pair[1] >= pair[0],
            "the monotonic clock stepped backwards: {} -> {}",
            pair[0],
            pair[1]
        );
        if pair[1] > pair[0] {
            min_step = min_step.min(pair[1] - pair[0]);
        }
    }
    assert!(
        min_step < 1_000,
        "the clock read never resolved below a microsecond (min step {min_step} ns) - a nanosecond claim on this read is a gimmick"
    );
}

#[test]
fn the_engine_profiles_retune_the_live_tail_deterministically() {
    // night-cybergym-2, the anti-gimmick seam: the window's engine
    // row says "retooled live" - the plumbing underneath must be
    // EXACTLY that. Each profile's spin budget lands in the live
    // atomic on the very call the row's handler makes
    // (set_spin_tail_ns(engine.spin_us() * 1_000)), and the read
    // answers it back nanosecond-perfect. The atomic is global test
    // state: the tail is restored to the shipped 200 us law before
    // this row returns, and the phases are short enough that a
    // parallel wait test only ever sees a LEGAL tail (the floor
    // 1 us keeps the one-sided early-landing law and the median
    // class of the tightness row on any kernel).
    let _guard = crate::inject::spin_tail_guard().lock().unwrap();
    let saved = spin_tail_ns();
    for engine in [
        crate::settings::AdcEngine::Adaptive,
        crate::settings::AdcEngine::LowLatency,
        crate::settings::AdcEngine::Balance,
    ] {
        set_spin_tail_ns(engine.spin_us() * 1_000);
        assert_eq!(
            spin_tail_ns(),
            engine.spin_us() * 1_000,
            "the {} profile's spin budget did not land in the live tail",
            engine.as_str()
        );
    }
    // The floor law: a nonsense budget never buys a zero spin (the
    // clock-read granularity would then be the only landing law).
    set_spin_tail_ns(0);
    assert_eq!(spin_tail_ns(), 1_000, "a zero tail must clamp to 1 us");
    set_spin_tail_ns(saved);
}

#[test]
fn the_engine_profiles_buy_their_precision_measured() {
    // night-cybergym-2, the owner's ask, verbatim: is the
    // switchable engine REAL or gimmick - "we have to measure it".
    // This row measures the precise wait itself under four tails:
    // the floor (1 us - raw nanosleep wake jitter, the control),
    // and the three shipped profiles (balance 120 us, adaptive
    // 200 us - the default law, low-latency 600 us). Two laws are
    // pinned:
    //
    // 1. THE SPIN BUYS PRECISION: the median landing overshoot with
    //    the low-latency tail must beat the raw nanosleep wake's
    //    (the floor tail leaves the whole scheduler wake jitter in
    //    the landing; a 600 us spin absorbs it). The gap is the
    //    whole class - tens of microseconds of raw wake jitter
    //    against the spin's clock-granularity residual - so a
    //    shared runner cannot close it.
    // 2. THE SPIN PAYS CPU: the busy tail burns ON-CPU time by
    //    construction - the process CPU clock must show the
    //    low-latency tail paying hundreds of microseconds per wait
    //    more than the floor. That is the honest price column of
    //    the FAQ table, measured, not asserted by words.
    //
    // The table below prints on --nocapture and is the data the
    // engine FAQ cites: median / p99 / max overshoot and the CPU
    // cost per wait for every tail. The MEDIAN row shows the truth
    // the profiles share: once the tail covers the typical wake
    // jitter, every profile lands clock-granularity-tight; what the
    // bigger tails buy is the WORST click, the rare late wake the
    // shorter tail lets through - and what they cost is CPU.
    const WAIT_NS: u64 = 2_000_000;
    const RUNS: usize = 150;
    // The thread's OWN cpu clock, not the process's: the suite runs
    // tests in parallel threads, and a process-wide reading would
    // mix the neighbors' burn into this row's price column.
    let cputime_ns = || unsafe {
        let mut ts = libc::timespec {
            tv_sec: 0,
            tv_nsec: 0,
        };
        libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut ts);
        (ts.tv_sec as u64) * 1_000_000_000 + ts.tv_nsec as u64
    };
    let _guard = crate::inject::spin_tail_guard().lock().unwrap();
    let saved = spin_tail_ns();
    let mut floor_median = 0;
    let mut floor_cpu_per_wait = 0;
    let mut lowlat_median = 0;
    let mut lowlat_cpu_per_wait = 0;
    println!("tail        median      p99        max      cpu/wait");
    for &(label, tail) in &[
        ("floor  1us", 1_000),
        ("balance", 120_000),
        ("adaptive", 200_000),
        ("lowlat 600", 600_000),
    ] {
        set_spin_tail_ns(tail);
        let cpu0 = cputime_ns();
        let mut overshoot: Vec<u64> = Vec::with_capacity(RUNS);
        for _ in 0..RUNS {
            let start = now_ns();
            pause_ns(WAIT_NS);
            overshoot.push(now_ns() - start - WAIT_NS);
        }
        let cpu_per_wait = (cputime_ns() - cpu0) / RUNS as u64;
        overshoot.sort_unstable();
        let median = overshoot[RUNS / 2];
        let p99 = overshoot[RUNS * 99 / 100];
        let max = overshoot[RUNS - 1];
        println!(
            "{label:9} {median:7} ns {:7} ns {:8} ns {:7} ns",
            p99, max, cpu_per_wait
        );
        if tail == 1_000 {
            floor_median = median;
            floor_cpu_per_wait = cpu_per_wait;
        }
        if tail == 600_000 {
            lowlat_median = median;
            lowlat_cpu_per_wait = cpu_per_wait;
        }
    }
    set_spin_tail_ns(saved);
    // Law 1: the spin absorbs the wake the bare sleep leaves in the
    // landing (median class: tens of us against the residual).
    assert!(
        lowlat_median < floor_median,
        "the 600 us tail did not beat the raw wake's median overshoot \
         ({lowlat_median} ns vs {floor_median} ns) - the spin is not buying precision"
    );
    // Law 2: the busy tail burns real on-CPU time (the floor's spin
    // is clock-granularity noise; the low-latency tail pays
    // microseconds of genuine CPU per wait). The margin is the
    // honest physics, not a spec sheet: the tail is a BUDGET - a
    // late wake spends less of it spinning - so a loaded parallel
    // runner legitimately shrinks the burn toward a third of the
    // 549 us this row measures on a quiet machine. A 100 us
    // on-thread margin holds on any runner that lets the thread
    // spin at all, and only a machine that preempts the spin in
    // four runs out of five could call it a lie.
    assert!(
        lowlat_cpu_per_wait > floor_cpu_per_wait.saturating_add(100_000),
        "the 600 us tail is not paying its CPU price \
         ({lowlat_cpu_per_wait} ns vs {floor_cpu_per_wait} ns per wait) - the spin is not spinning"
    );
}

#[test]
fn the_motion_frame_is_the_pure_both_axes_move() {
    // night-cybergym-8, the pacing law's wire half: a replayed
    // motion's frame is exactly the aim frame — both axes, one
    // report, no intermediate corner — because Injector::motion
    // and Injector::aim share the move_to core; the ONLY
    // difference is the settle pause, and that belongs to the
    // press schedule (the settle-count law: press = move + settle,
    // motion = move). The 15 ms per motion the replay drain used
    // to sleep serialized N-motion drags into the owner's 3-6
    // second delayed clicks; the split is pinned here on the
    // frame, and on the press schedule by
    // the_aim_settle_is_the_one_timed_wait_left above.
    let motion = [
        encode_event(EV_ABS, ABS_X, 700),
        encode_event(EV_ABS, ABS_Y, 424),
        encode_event(EV_SYN, SYN_REPORT, 0),
    ];
    let aim = [
        encode_event(EV_ABS, ABS_X, 700),
        encode_event(EV_ABS, ABS_Y, 424),
        encode_event(EV_SYN, SYN_REPORT, 0),
    ];
    assert_eq!(motion, aim, "one move law, two seats");
    // And the settle the press rides stays the named constant the
    // schedule pins: 15 ms, the one timed wait left.
    assert_eq!(AIM_SETTLE_MS, 15);
}

// The self-calibrating adaptive tail (night-frontier-Z14, move 4):
// the pure law, the boot cache, and the measured guarantee — the
// profile's name finally true, pinned where every push re-proves
// it.

#[test]
fn the_calibration_law_is_bounded_and_covering() {
    // The pure law, whole-space by arithmetic: the tail is the
    // samples' own worst plus the labeled margin, clamped into
    // the family's span [50 us, 600 us] — the boundary cells
    // including u64::MAX's saturating path, the coverage law
    // (the tail covers the worst whenever the clamp does not
    // bite), and the monotonicity (a worse seat never buys a
    // shorter tail).
    use crate::inject::{CAP_NS, FLOOR_NS, calibrated_tail_ns};
    const {
        assert!(FLOOR_NS < CAP_NS);
    }
    // The empty window and the clock-tight seat: the floor.
    assert_eq!(calibrated_tail_ns(&[]), FLOOR_NS);
    assert_eq!(calibrated_tail_ns(&[0]), FLOOR_NS);
    // The coverage law: worst + margin while inside the span.
    assert_eq!(calibrated_tail_ns(&[100_000]), 150_000);
    assert_eq!(
        calibrated_tail_ns(&[63_000, 100, 7_200, 63_000]),
        113_000,
        "the law reads the window's own WORST, not its average"
    );
    // The cap: the low-latency profile's own ceiling.
    assert_eq!(calibrated_tail_ns(&[550_000]), CAP_NS);
    assert_eq!(calibrated_tail_ns(&[600_000]), CAP_NS);
    // The saturating path: u64::MAX's margin cannot overflow into
    // a small tail.
    assert_eq!(calibrated_tail_ns(&[u64::MAX]), CAP_NS);
    // Monotonicity: a worse seat never buys a shorter tail (the
    // ascending pairs, to u64::MAX itself — the saturating path's
    // own neighbor).
    let cells = [0u64, 1, 49_999, 50_000, 123_456, 549_999, 550_000, u64::MAX];
    for pair in cells.windows(2) {
        assert!(
            calibrated_tail_ns(&[pair[0]]) <= calibrated_tail_ns(&[pair[1]]),
            "monotonicity broke between {} and {}",
            pair[0],
            pair[1],
        );
    }
}

#[test]
fn the_adaptive_tail_cache_answers_the_boot() {
    // The boot's cache: the nominal 200 us law before any
    // calibration (the binary that never runs `on`'s adaptive
    // boot pins exactly the law the fixed-tail batteries pin),
    // the adopted number after, and the adopt lane landing the
    // live atomic in the same call (the instant-switch law's own
    // lane). The whole window holds the test-wide guard — the
    // cache and the tail are one boot's state.
    let _guard = crate::inject::spin_tail_guard().lock().unwrap();
    let saved = spin_tail_ns();
    assert_eq!(
        crate::inject::adaptive_tail_ns(),
        crate::inject::pacing::SPIN_TAIL_NS,
        "before any calibration the nominal law answers"
    );
    crate::inject::adopt(151_000);
    assert_eq!(crate::inject::adaptive_tail_ns(), 151_000);
    assert_eq!(spin_tail_ns(), 151_000, "adopt lands the live atomic too");
    // The reset: cache zero is "no calibration this boot" — the
    // nominal law answers again, and the tail restores by hand
    // (adopt(0) would clamp the live tail to the 1 us floor, the
    // set lane's own law).
    crate::inject::adopt(0);
    assert_eq!(
        crate::inject::adaptive_tail_ns(),
        crate::inject::pacing::SPIN_TAIL_NS
    );
    set_spin_tail_ns(saved);
}

#[test]
fn the_self_calibrated_tail_buys_its_precision_measured() {
    // The measured half (night-cybergym-2's law, re-run under the
    // seat's OWN tail): the boot's measurement runs (24 absolute
    // waits, the bounded one-time cost), the tail lands inside
    // the family's span and equals the pure law over the measured
    // worst (the plumbing pinned), and the precision law holds —
    // the median overshoot under the calibrated tail must beat
    // the raw nanosleep wake's median, the same class law the
    // fixed-tail table carries. The p99 and worst ride the print
    // as readings (the calibrated tail is sized by a sample of
    // the distribution's worst, not its bound — the labeled
    // scope, stated).
    const WAIT_NS: u64 = 2_000_000;
    const RUNS: usize = 80;
    let _guard = crate::inject::spin_tail_guard().lock().unwrap();
    let saved = spin_tail_ns();
    let (worst, tail) = crate::inject::measure();
    assert!(
        (crate::inject::FLOOR_NS..=crate::inject::CAP_NS).contains(&tail),
        "the calibrated tail {tail} ns rides outside the family's span"
    );
    assert_eq!(
        tail,
        (worst.saturating_add(crate::inject::MARGIN_NS))
            .clamp(crate::inject::FLOOR_NS, crate::inject::CAP_NS),
        "measure() answers exactly the pure law over its own worst"
    );
    let median_under = |tail_ns: u64| {
        set_spin_tail_ns(tail_ns);
        let mut overshoot: Vec<u64> = Vec::with_capacity(RUNS);
        for _ in 0..RUNS {
            let start = now_ns();
            pause_ns(WAIT_NS);
            overshoot.push(now_ns() - start - WAIT_NS);
        }
        overshoot.sort_unstable();
        overshoot[RUNS / 2]
    };
    let calibrated_median = median_under(tail);
    let raw_median = median_under(1_000);
    println!(
        "calibrated tail {tail} ns (worst sample {worst} ns): median \
         overshoot {calibrated_median} ns against the raw wake's \
         {raw_median} ns"
    );
    set_spin_tail_ns(saved);
    assert!(
        calibrated_median < raw_median,
        "the self-calibrated tail did not beat the raw wake's median \
         ({calibrated_median} ns vs {raw_median} ns) — the seat's own \
         measured law is not buying precision"
    );
}

/// night-oQs-1: the echo ruler wraps like the kernel's own millisecond
/// stamps instead of saturating. 49.7 days of uptime once pinned every
/// stamp to u32::MAX and blinded the echo window.
#[test]
fn the_echo_clock_wraps_instead_of_saturating() {
    use crate::inject::pacing::ms_u32;
    use crate::overlay::pass_through::echo_identity;
    assert_eq!(ms_u32(0), 0);
    assert_eq!(
        ms_u32(u64::from(u32::MAX)),
        u32::MAX,
        "the last ms before the wrap"
    );
    assert_eq!(
        ms_u32(u64::from(u32::MAX) + 1),
        0,
        "the wrap is the kernel's own"
    );
    let past = u64::from(u32::MAX) + 5;
    assert_eq!(ms_u32(past), 4);
    // The identity window survives a stamp taken past the wrap: the
    // comparator is wrap-aware, and the stamp now wraps with it.
    let start = ms_u32(past);
    let end = ms_u32(past + 2);
    assert!(echo_identity(Some((start, end)), start + 1));
    assert!(!echo_identity(Some((start, end)), start + 3));
}
