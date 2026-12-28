// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

// Tests for the loader lane (src/ebpf/loader.rs): the wire contracts
// the userspace side shares with the kernel side, and the pure kernel
// facts the attach pre-flight reads. No real-path lane runs inside a
// test (no loading, no pinning) — those ride the target-machine lane.

use super::*;

#[test]
fn the_ring_record_is_the_16_byte_wire_shape() {
    // repr(C): ts_us at 0 (8 bytes), keycode at 8, value at 12 —
    // 16 bytes, naturally aligned, no trailing pad. The identical
    // shape on both sides is the contract; this pins the userspace
    // half against drift.
    assert_eq!(std::mem::size_of::<KeyRingEvent>(), 16);
    assert_eq!(std::mem::align_of::<KeyRingEvent>(), 8);
    let event = KeyRingEvent {
        ts_us: 1,
        keycode: 30,
        value: 1,
    };
    assert_eq!(event.keycode, 30);
}

#[test]
fn the_control_slots_mirror_the_kernel_side() {
    // ebpf/src/main.rs names the same two slots in control_slots;
    // keep both sides in lockstep (the loader writes, the kernel
    // gate reads).
    assert_eq!(control::ENABLED, 0);
    assert_eq!(control::PLAYER_PID, 1);
}

#[test]
fn the_kernel_floor_admits_the_floor_itself_and_every_newer_kernel() {
    // The night-independent-3 law: the 6.6 LTS line is the floor —
    // 6.6 admits, every newer 6.x/7.x admits, and the former
    // night-independent-1 6.1 floor is now below it (no 6.5-and-older,
    // no legacy systems).
    assert!(kernel_floor_verdict(Some("6.6.0-arch1-1")).is_none());
    assert!(kernel_floor_verdict(Some("6.8.0-1018-azure")).is_none());
    assert!(kernel_floor_verdict(Some("6.12.0-arch1-1")).is_none());
    assert!(kernel_floor_verdict(Some("7.0.0-42-default")).is_none());
}

#[test]
fn the_kernel_floor_refuses_older_kernels() {
    let verdict = kernel_floor_verdict(Some("6.5.0"));
    assert!(verdict.is_some(), "6.5 sits below the 6.6 LTS floor");
    // The superseded night-independent-1 floor (6.1) refuses under the
    // new law — the history entry in KERNEL_COMPATIBILITY.md names it.
    assert!(kernel_floor_verdict(Some("6.1.0-arch1-1")).is_some());
    assert!(kernel_floor_verdict(Some("6.0.0")).is_some());
    assert!(kernel_floor_verdict(Some("5.15.0-97-generic")).is_some());
    assert!(kernel_floor_verdict(Some("5.14.0")).is_some());
    assert!(kernel_floor_verdict(Some("5.10.0")).is_some());
    assert!(kernel_floor_verdict(Some("4.19.0")).is_some());
}

#[test]
fn the_kernel_floor_refuses_unparsable_releases_honestly() {
    assert!(kernel_floor_verdict(Some("")).is_some());
    assert!(kernel_floor_verdict(Some("not-a-kernel")).is_some());
    assert!(
        kernel_floor_verdict(None).is_some(),
        "an unreadable release cannot be verified — the safe direction refuses"
    );
}

#[test]
fn the_kernel_floor_reads_rc_shaped_releases_by_their_numeric_prefix() {
    // A git-built rc kernel reports the two-part shape ("6.13-rc5",
    // "6.13-rc5+" with LOCALVERSION_AUTO): the numeric prefix carries
    // the verdict, a suffix never does.
    assert!(kernel_floor_verdict(Some("6.13-rc5")).is_none());
    assert!(kernel_floor_verdict(Some("6.13-rc5+")).is_none());
    assert!(kernel_floor_verdict(Some("6.8-rc1")).is_none());
    // A 6.6-rc build rides the 6.6 line's numeric prefix — the floor
    // admits it the same way it admits the 6.6.0 release.
    assert!(kernel_floor_verdict(Some("6.6-rc1")).is_none());
    // The below-floor rc shapes refuse exactly like their released
    // twins (5.15 and the superseded 6.1 line).
    assert!(kernel_floor_verdict(Some("5.15-rc4")).is_some());
    assert!(kernel_floor_verdict(Some("6.5-rc9")).is_some());
    // A digit-free component stays a refusal — the safe direction.
    assert!(kernel_floor_verdict(Some("6.rc")).is_some());
    assert!(kernel_floor_verdict(Some("rc.1")).is_some());
}

#[test]
fn the_tested_ceiling_admits_the_tested_span_and_names_every_newer_line() {
    // night-cafe-5, the owner's two-sided contract's upper half: the
    // E2E matrix's newest proven line is 7.4 — every release at or
    // below it reads None (the span admits), and every NEWER line
    // reads BeyondTested: 7.5, 7.10, 8.0, a future 9.1. The patch
    // tail of the tested line is INSIDE the line (7.4.3 admits — a
    // patch release never widens the promise past its own line).
    use crate::ebpf::floor::{CeilingVerdict, TESTED_CEILING, kernel_ceiling_verdict};
    assert_eq!(
        TESTED_CEILING,
        (7, 4),
        "the owner's next tested line moves this constant"
    );
    // The tested span: the floor itself, the mid LTS lines, the
    // ceiling's own line and its patch tails.
    for release in [
        "6.6.0-arch1-1",
        "6.8.0-1018-azure",
        "6.12.0-arch1-1",
        "7.0.0-42-default",
        "7.4.0",
        "7.4.1-zen",
        "7.4.12-custom",
    ] {
        assert!(
            kernel_ceiling_verdict(Some(release)).is_none(),
            "{release} sits inside the tested span"
        );
    }
    // The beyond lines: minor past the ceiling, the next major, a
    // far future — all named, none refused.
    for release in ["7.5.0", "7.10.5-generic", "8.0.0", "9.1.2-future"] {
        assert!(
            matches!(
                kernel_ceiling_verdict(Some(release)),
                Some(CeilingVerdict::BeyondTested { .. })
            ),
            "{release} is beyond the newest tested line — the caution names it"
        );
    }
    // The rc shape rides the same numeric-prefix law as the floor.
    assert!(kernel_ceiling_verdict(Some("7.5-rc1")).is_some());
    assert!(kernel_ceiling_verdict(Some("7.4-rc7+")).is_none());
}

#[test]
fn the_tested_ceiling_is_silent_where_it_cannot_speak() {
    // night-cafe-5: the ceiling is a CAUTION, never a refusal — an
    // unreadable release (None, empty, unparsable) is the FLOOR's
    // refusal to make; the ceiling stays silent there, because a
    // warning that guesses is the fake hope this contract refuses.
    use crate::ebpf::floor::kernel_ceiling_verdict;
    assert!(kernel_ceiling_verdict(None).is_none());
    assert!(kernel_ceiling_verdict(Some("")).is_none());
    assert!(kernel_ceiling_verdict(Some("not-a-kernel")).is_none());
}
