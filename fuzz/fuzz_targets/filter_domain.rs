// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

// The zero-warning law is UNCONDITIONAL - every build of this target
// (the #[path]-included zenictra sources it exercises included)
// fails on the first warning. The gate lives in the crate root, not
// in the environment.
#![deny(warnings)]

//! Fuzz target: the kernel-side observation domain (night-
//! independent-2).
//!
//! The tap's filter is the exact predicate the kernel applies to
//! every key event, and the predicate's input is an arbitrary u32
//! keycode - the single-source file compiles into the BPF program
//! and into the userspace tests alike, so any drift in its row
//! arithmetic changes what the kernel admits. The domain laws,
//! fuzzed over the whole u32 space:
//!
//! - `is_observed_key` is exactly `is_letter` (the composed
//!   predicate never outruns its parts; the domain is letters-only
//!   since night-masterclass-5, when the edit mode moved to the
//!   terminal lane and F1 left the domain),
//! - F1 is filtered like every other non-letter (the key goes back
//!   to the apps that own it, browsers' help first),
//! - the event-type and keydown ABI pins stay the constants the
//!   kernel contract names.
//!
//! The source is path-included, not copied (see fuzz/Cargo.toml for
//! the full rationale): the harness compiles the same bytes the
//! binary ships - and the same bytes the ebpf crate `#[path]`-
//! includes - so the guarantee the lane proves is the guarantee both
//! sides carry.

#![no_main]

// The include law pulls the whole file; the allow rides the HARNESS
// module (never the shipped source).
#[allow(dead_code)]
#[path = "../../src/ebpf/filter.rs"]
mod filter;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    // The keycode: four little-endian bytes, the BTF slot shape the
    // fentry lane reads. Shorter inputs are not keycodes.
    let [a, b, c, d, ..] = data else {
        return;
    };
    let code = u32::from_le_bytes([*a, *b, *c, *d]);

    // The domain law, fuzzed: the observation predicate is exactly
    // the letter predicate, nothing else.
    assert_eq!(
        filter::is_observed_key(code),
        filter::is_letter(code),
        "is_observed_key drifted from is_letter for code {code}"
    );

    // The F1 law: the edit mode rides `zenictra edit` (SIGUSR2), so
    // F1 is filtered exactly like every other non-letter.
    if code == 59 {
        assert!(
            !filter::is_letter(code),
            "F1 counted as a letter - it is not in the rows"
        );
        assert!(
            !filter::is_observed_key(code),
            "F1 still rides the tap - it left the domain in night-masterclass-5"
        );
    }

    // The ABI pins: the event type and the keydown value are the
    // kernel contract's constants, not variables.
    assert_eq!(filter::EV_KEY, 0x01, "EV_KEY drifted from the ABI pin");
    assert_eq!(filter::KEYDOWN, 1, "KEYDOWN drifted from the ABI pin");
});
