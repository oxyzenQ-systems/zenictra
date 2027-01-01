// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

// Tests for the status report's pure rows (src/commands/status.rs):
// every verdict text the report can print, pinned byte-for-byte — the
// row is a contract, and these rows are where the words are enforced.

use super::*;

#[test]
fn the_kernel_row_says_verified_supported_when_all_four_surfaces_hold() {
    assert_eq!(
        kernel_support_line(Some("6.18.68-1-cachyos-lts"), false, true, true),
        "kernel: 6.18.68-1-cachyos-lts (verified supported)"
    );
    // The rc shape the merge window builds parses by its line, not by
    // its suffix (the floor suite's own law).
    assert_eq!(
        kernel_support_line(Some("6.13-rc5"), false, true, true),
        "kernel: 6.13-rc5 (verified supported)"
    );
}

#[test]
fn the_kernel_row_names_the_release_when_the_floor_refuses() {
    // night-cafe-5, the owner's cold refusal wording: professional,
    // named, clean — never a crash.
    assert_eq!(
        kernel_support_line(Some("5.15.0-1027-aws"), false, true, true),
        "kernel: 5.15.0-1027-aws (below the 6.6 LTS minimum — zenictra refuses to run here)"
    );
    // The superseded 6.1 floor (night-independent-3's pinned case):
    // below 6.6, refused by name.
    assert_eq!(
        kernel_support_line(Some("6.1.0-vanilla"), false, true, true),
        "kernel: 6.1.0-vanilla (below the 6.6 LTS minimum — zenictra refuses to run here)"
    );
}

#[test]
fn the_kernel_row_carries_the_beyond_tested_caution_never_a_refusal() {
    // night-cafe-5, the upper half of the owner's contract: a kernel
    // newer than the newest tested line runs ON — the row carries
    // the honest caution, no smooth-run promise, and the refusal
    // vocabulary never fires there.
    assert_eq!(
        kernel_support_line(Some("7.5.0-arch1-1"), false, true, true),
        "kernel: 7.5.0-arch1-1 (beyond the newest tested line 7.4 — too latest, no \
         smooth-run promise; running with care, as tuned)"
    );
    assert_eq!(
        kernel_support_line(Some("8.0.0-future"), false, true, true),
        "kernel: 8.0.0-future (beyond the newest tested line 7.4 — too latest, no \
         smooth-run promise; running with care, as tuned)"
    );
    // The tested span itself keeps the quiet row.
    assert_eq!(
        kernel_support_line(Some("7.4.0-mainline"), false, true, true),
        "kernel: 7.4.0-mainline (verified supported)"
    );
}

#[test]
fn the_kernel_row_refuses_the_safe_direction_when_the_release_is_unreadable() {
    assert_eq!(
        kernel_support_line(None, false, true, true),
        "kernel: unreadable (/proc/sys/kernel/osrelease — the 6.6 floor cannot be verified)"
    );
}

#[test]
fn the_kernel_row_names_the_first_failing_probe_in_the_attach_order() {
    // The attach order: floor, lockdown, bpffs, BTF. The row names the
    // FIRST failing probe, so the refusal order is the attach order,
    // not the print order of convenience.
    assert_eq!(
        kernel_support_line(Some("6.8.0-40-generic"), true, false, false),
        "kernel: 6.8.0-40-generic (floor holds; lockdown blocks BPF program load)"
    );
    assert_eq!(
        kernel_support_line(Some("6.8.0-40-generic"), false, false, false),
        "kernel: 6.8.0-40-generic (bpffs is not mounted at /sys/fs/bpf)"
    );
    assert_eq!(
        kernel_support_line(Some("6.8.0-40-generic"), false, true, false),
        "kernel: 6.8.0-40-generic (vmlinux BTF is not readable — the fentry lane needs it)"
    );
}

#[test]
fn the_tap_row_prints_the_inventory_size_under_the_pin_directory() {
    // The exact shape is the contract: if the pin inventory grows (a
    // new map joins ALL_PINS), this row must move deliberately, not
    // drift silently.
    assert_eq!(
        tap_attached_line(),
        "tap: attached via fentry:input_event (5 pins under /sys/fs/bpf/zenictra)"
    );
    assert_eq!(pin::ALL_PINS.len(), 5);
}

#[test]
fn the_introspection_row_names_the_control_map_pin() {
    assert_eq!(
        introspection_line(),
        "introspection: bpftool map dump pinned /sys/fs/bpf/zenictra/control"
    );
}
