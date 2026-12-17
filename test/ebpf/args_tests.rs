// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

// Tests for the input-event argument shim (src/ebpf/args.rs). The
// extraction is the wire contract both attach lanes read — these pin
// it from the userspace side, in every gate lane.

use super::*;

#[test]
fn from_btf_slots_carries_all_four_arguments() {
    let a = InputEventArgs::from_btf_slots(0xdead_beef, 0x01, 30, 1);
    assert_eq!(a.dev, 0xdead_beef);
    assert_eq!(a.kind, 0x01);
    assert_eq!(a.code, 30);
    assert_eq!(a.value, 1);
}

#[test]
fn from_btf_slots_is_the_abi_shape_of_input_event() {
    // The C prototype: (struct input_dev *, unsigned int type,
    // unsigned int code, int value). A press of KEY_A on the fentry
    // lane reads exactly this.
    let press = InputEventArgs::from_btf_slots(0xffff_8000_0000_0000, 1, 30, 1);
    assert_eq!(
        (press.kind, press.code, press.value),
        (1, 30, 1),
        "the trampoline's typed slots arrive as the C argument widths"
    );
}

#[test]
fn from_btf_slots_is_copy_and_pure() {
    // A press of KEY_F1 (59, the edit key) — any event shape works,
    // the pin is the Copy semantics.
    let a = InputEventArgs::from_btf_slots(1, 1, 59, 1);
    let b = a;
    assert_eq!(a, b, "the shim is plain Copy data, no hidden state");
}
