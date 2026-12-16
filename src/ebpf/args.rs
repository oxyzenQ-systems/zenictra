// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The input-event argument shim — the four arguments of the kernel's
//! exported `input_event()` function, the one contract the tap reads.
//!
//! The kernel ABI (drivers/input/input.c, stable across the 6.6 floor
//! and every kernel since):
//!
//! ```text
//! void input_event(struct input_dev *dev, unsigned int type,
//!                  unsigned int code, int value)
//! ```
//!
//! The fentry lane reads the args as register-width BTF slots
//! (argument 0..=3); scalars occupy the low bits of each slot.
//!
//! Single-source discipline (the zylaxion lineage's law): this file is
//! compiled by BOTH crates. The userspace crate owns it (a normal
//! module, so its tests run in every gate lane); the ebpf crate
//! includes the very same file via `#[path]` (`mod args` in
//! ebpf/src/main.rs) — the ebpf crate is never packaged and only
//! builds from a git checkout, so the cross-boundary include is safe,
//! and there is exactly one source of truth for the extraction.

/// The four arguments of `input_event()` the tap reads.
///
/// `dev` is extracted (it is argument 0 of the ABI and part of the
/// contract) but never dereferenced or otherwise used: the tap is a
/// passive observer of the event values and must never touch the
/// device object.
///
/// Dead-code note: the userspace crate compiles this module for its
/// tests and as the single source of truth the ebpf crate
/// `#[path]`-includes; the PRODUCTION constructor call lives on the
/// ebpf side, so a plain userspace build sees the items unused — the
/// allow is that cross-crate contract, not an accident.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InputEventArgs {
    /// The `struct input_dev *` (argument 0). Never dereferenced —
    /// the passive-tap law.
    pub dev: u64,
    /// The event type (argument 1). `EV_KEY == 0x01` is the only one
    /// the tap observes.
    pub kind: u32,
    /// The event code (argument 2) — the evdev keycode (e.g.
    /// KEY_A == 30).
    pub code: u32,
    /// The event value (argument 3): 1 press, 0 release, 2
    /// autorepeat (autorepeat never reaches the player — the
    /// keydown-only rule, enforced in the kernel).
    pub value: i32,
}

impl InputEventArgs {
    /// The fentry lane: the BTF trampoline's typed argument slots.
    ///
    /// The trampoline exposes each argument as a register-width slot;
    /// scalars arrive already narrowed to the C argument widths.
    #[allow(
        dead_code,
        reason = "the production caller lives in the ebpf crate (see the struct's dead-code note)"
    )]
    pub const fn from_btf_slots(dev: u64, kind: u32, code: u32, value: i32) -> Self {
        Self {
            dev,
            kind,
            code,
            value,
        }
    }
}

#[cfg(test)]
#[path = "../../test/ebpf/args_tests.rs"]
mod tests;
