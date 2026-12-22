// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The kernel-side key filter — the tap's observation domain,
//! single-sourced (the same discipline `args.rs` carries).
//!
//! The contract (README, the project contract): `EV_KEY` press AND
//! release, the letters A-Z — autorepeat (value 2) dies in the
//! kernel. The release half is the hold-mode contract: a hold bubble
//! presses the button on keydown and releases it on keyup, so the
//! tap must carry BOTH halves of the key event. The filter is a
//! pure function over the keycode and the value so the userspace
//! tests pin the exact domain the kernel enforces — the written
//! domain and the tested domain cannot drift.
//!
//! F1 left the domain in night-masterclass-5: the edit mode moved
//! off the keyboard because the key collided with every app that
//! owns it — browsers open their help on F1 first. The kernel never
//! wakes for it again; the tap's observation story is letters-only,
//! stricter than it ever was. (The mode's toggle lanes are the
//! overlay's own now — the console bubble's option menu and the ring
//! gesture; the terminal verb retired with its bell,
//! night-masterzen-1.)
//!
//! Single-source discipline: the userspace crate owns this file; the
//! ebpf crate includes the very same bytes via `#[path]` (`mod filter`
//! in ebpf/src/main.rs). Pure core Rust only — the file compiles in a
//! `no_std` BPF program and in the tested userspace library alike.

/// `EV_KEY` from linux/input-event-codes.h — the only event type the
/// tap observes.
pub const EV_KEY: u32 = 0x01;

/// The keydown value: a press. With the M2 value law a release (0)
/// passes too — a hold bubble needs the up half — while autorepeat
/// (2) is filtered in the kernel exactly like the libinput parity
/// rule the zylaxion lineage set.
pub const KEYDOWN: i32 = 1;

/// The keyup value: a release. The hold-mode contract's second half.
pub const KEYUP: i32 = 0;

/// True when `value` is one of the two EV_KEY states the tap carries
/// to the player: the press (1) and the release (0). Autorepeat (2)
/// and every other value die here, in the kernel.
#[allow(dead_code, reason = "the production caller lives in the ebpf crate")]
pub fn is_observed_value(value: i32) -> bool {
    value == KEYDOWN || value == KEYUP
}

/// True when `code` is one of the letter keycodes the tap observes.
///
/// The evdev letter layout (linux/input-event-codes.h) is three
/// contiguous rows, not one range:
///
/// - `KEY_Q..=KEY_P` (16..=25) — the top row,
/// - `KEY_A..=KEY_L` (30..=38) — the home row,
/// - `KEY_Z..=KEY_M` (44..=50) — the bottom row.
///
/// Everything between those rows is not a letter (Enter 28, the
/// shifts 42/54, Space 57, CapsLock 58, F1 59) and dies in the
/// kernel — the tap is never woken for it.
#[allow(dead_code, reason = "the production caller lives in the ebpf crate")]
pub fn is_letter(code: u32) -> bool {
    (16..=25).contains(&code) || (30..=38).contains(&code) || (44..=50).contains(&code)
}

/// True when `code` is inside the observation domain: the letters
/// A-Z, nothing else. This is the exact predicate the tap applies
/// after the gate check — the kernel-side answer to "should this key
/// reach the player".
#[allow(dead_code, reason = "the production caller lives in the ebpf crate")]
pub fn is_observed_key(code: u32) -> bool {
    is_letter(code)
}

#[cfg(test)]
#[path = "../../test/ebpf/filter_tests.rs"]
mod tests;
