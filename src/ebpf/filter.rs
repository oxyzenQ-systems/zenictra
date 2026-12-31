// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The kernel-side key filter — the tap's observation domain,
//! single-sourced (the same discipline `args.rs` carries).
//!
//! The contract (the owner's key law, night-cybergym-3): `EV_KEY`
//! press AND release over the 50-key domain — the letters a..z, the
//! digit row, the ten no-shift symbols `-=[]\;',./`, and the four
//! arrow keys. Autorepeat (value 2) dies in the kernel. The release
//! half is the hold-mode contract: a hold bubble presses its touch on
//! keydown and lifts it on keyup, so the tap must carry BOTH halves.
//! The filter is a pure function over the keycode and the value so
//! the userspace tests pin the exact domain the kernel enforces —
//! the written domain and the tested domain cannot drift.
//!
//! What the domain REFUSES (the owner's design contract, engraved):
//! shift, esc, F1-F10, prt sc, poweroff, delete, tab, capslock, ctrl,
//! fn, super/windows, alt, space, enter, backspace. None of them
//! reaches the player — F1 left the domain in night-masterclass-5
//! (it collided with every app that owns it), and the rest never
//! joined: a modifier is a chord's grammar, not a button, and the
//! tap observes buttons.
//!
//! Single-source discipline: the userspace crate owns this file; the
//! ebpf crate includes the very same bytes via `#[path]` (`mod filter`
//! in ebpf/src/main.rs). Pure core Rust only — the file compiles in a
//! `no_std` BPF program and in the tested userspace library alike.
//! The userspace keycode table (src/keys) is pinned against this
//! predicate by the filter tests — two tables, one law. (The spelling
//! here avoids the crate-root path marker on purpose: this file rides
//! the fuzz include law, a crate-import-free source.)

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

/// True when `code` is one of the digit or symbol keycodes the owner's
/// key law added (night-cybergym-3): the digit row `1234567890`
/// (2..=11) with `-=` (12/13), the brackets `[` `]` (26/27) at the
/// top row's right end, `;` `'` (39/40) at the home row's, and the
/// `\ , . /` cluster (43, 51..=53). All no-shift keys — a US layout
/// types them bare.
#[allow(dead_code, reason = "the production caller lives in the ebpf crate")]
pub fn is_digit_or_symbol(code: u32) -> bool {
    (2..=13).contains(&code)
        || (26..=27).contains(&code)
        || (39..=40).contains(&code)
        || code == 43
        || (51..=53).contains(&code)
}

/// True when `code` is one of the four arrow keys — 103 (up), 105
/// (left), 106 (right), 108 (down). REAL arrows since
/// night-cybergym-3: an arrow bubble fires on the arrow key itself
/// (the owner binds one by retarget or the `inject` line), so the
/// tap must observe the arrow keys themselves.
#[allow(dead_code, reason = "the production caller lives in the ebpf crate")]
pub fn is_arrow(code: u32) -> bool {
    matches!(code, 103 | 105 | 106 | 108)
}

/// True when `code` is inside the observation domain: the 50-key law
/// — 26 letters, 10 digits, 10 no-shift symbols, 4 arrows, nothing
/// else. This is the exact predicate the tap applies after the gate
/// check — the kernel-side answer to "should this key reach the
/// player".
#[allow(dead_code, reason = "the production caller lives in the ebpf crate")]
pub fn is_observed_key(code: u32) -> bool {
    is_letter(code) || is_digit_or_symbol(code) || is_arrow(code)
}

#[cfg(test)]
#[path = "../../test/ebpf/filter_tests.rs"]
mod tests;
