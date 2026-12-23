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
//! - `is_observed_key` is exactly the composition of its parts —
//!   `is_letter`, `is_digit_or_symbol`, `is_arrow` (the 50-key
//!   law since night-cybergym-3: 26 letters, the digit row, the
//!   ten no-shift symbols, the four arrows; the composed predicate
//!   never outruns its parts),
//! - F1 is filtered like every other non-domain key (the key goes
//!   back to the apps that own it, browsers' help first),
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
// The userspace keycode table rides beside the kernel filter
// because the strongest domain law spans both files: what the
// kernel admits is exactly what the player's table answers (two
// tables, one law - the filter's own doc names it; this target
// is where the fuzzer enforces it).
#[allow(dead_code)]
#[path = "../../src/keys/mod.rs"]
mod keys;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    // The keycode: four little-endian bytes, the BTF slot shape the
    // fentry lane reads. Shorter inputs are not keycodes.
    let [a, b, c, d, ..] = data else {
        return;
    };
    let code = u32::from_le_bytes([*a, *b, *c, *d]);

    // The domain law, fuzzed: the observation predicate is exactly
    // the composition of its three parts — the 50-key law (letters,
    // the digit row, the no-shift symbols, the arrows), nothing
    // else. (The mirror once said letters-only; night-cybergym-3
    // widened the domain and the fuzzer named the drift on the
    // first digit it tried — exactly the job the lane exists for.)
    assert_eq!(
        filter::is_observed_key(code),
        filter::is_letter(code)
            || filter::is_digit_or_symbol(code)
            || filter::is_arrow(code),
        "the composed observation predicate drifted from its parts for code {code}"
    );

    // The cross-table law, fuzzed: what the KERNEL admits is exactly
    // what the USERSPACE table answers — the 50-key domain cannot
    // drift between the two sides of the wire (a key the kernel
    // passes but the table cannot name is a silent drop in the
    // player; a key the table names but the kernel filters is a
    // dead bubble).
    assert_eq!(
        filter::is_observed_key(code),
        keys::key_for_keycode(code).is_some(),
        "the kernel filter and the userspace keycode table disagree for code {code}"
    );

    // The F1 law: F1 belongs to the apps (browsers' help first),
    // never the tap — no part of the domain admits it.
    if code == 59 {
        assert!(
            !filter::is_letter(code),
            "F1 counted as a letter - it is not in the rows"
        );
        assert!(
            !filter::is_digit_or_symbol(code),
            "F1 counted as a digit or symbol - it is not in the rows"
        );
        assert!(
            !filter::is_arrow(code),
            "F1 counted as an arrow - it is not one"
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
