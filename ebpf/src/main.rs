// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR Commercial

// night-init-engine-1: the pipeline-validation placeholder.
//
// This file exists so the eBPF lane proves itself end to end on
// real toolchains: the pinned nightly, the JSON target spec, -Z
// build-std=core, and bpf-linker producing a loadable BPF ELF
// object with the contracted attach section. The M0 task replaces
// the body with the contracted tap: an EV_KEY keydown gate for A-Z
// and F8 against the pinned control map, publishing presses to the
// pinned ring buffer — never text, never statistics (see the
// project contract in README.md).
//
// The tap is PASSIVE by construction: a probe on the exported
// input_event() function takes nothing away from the input path —
// no evdev grab, no /dev/input access, no udev rules, no
// interference with libinput or the compositor.
//
// The zero-warning law (the zylaxion lineage): every build of the
// kernel side fails on the first warning.
#![no_std]
#![no_main]
#![deny(warnings)]

use aya_ebpf::{macros::fentry, programs::FEntryContext};

/// The BTF lane's program: section `fentry/input_event` — the
/// loader resolves the attach_btf_id from vmlinux BTF at load time
/// (the kprobe fallback arrives with the M0 loader chain). The
/// placeholder body returns 0 and touches nothing; the M0 tap
/// replaces it.
#[fentry(function = "input_event")]
fn fentry_input_event(_ctx: FEntryContext) -> i32 {
    0
}

#[cfg(not(test))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}

// The license section must stay the literal string "GPL": the
// kernel verifier's gpl-only helper gate matches that family of
// strings, and an "AGPL" spelling is not on its list — a mismatch
// here would fail the program at load time on a real host. This is
// the kernel's naming convention for helper access, not the
// project's license: zenictra's source carries both doors
// (AGPL-3.0-only, or the Commercial License for closed-source use),
// and the string below is the knob that unlocks the gpl-only
// helpers the M0 tap needs.
#[unsafe(no_mangle)]
#[unsafe(link_section = "license")]
static LICENSE: [u8; 4] = *b"GPL\0";
