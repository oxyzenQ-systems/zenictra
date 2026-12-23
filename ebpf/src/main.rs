// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

// zenictra eBPF tap, the pure-Rust BPF source (night-init-engine-2:
// the placeholder body is gone; this is the contracted M0 tap).
//
// One program, one job: watch the kernel's input core deliver
// keyboard events and — ONLY while the gate is on and the key is in
// the observation domain — publish a 16-byte record to a ring buffer
// the player drains. There is no daemon, no config, no IPC: the
// control plane is two pinned maps the userspace verbs open by name.
//
//   control  (Array<u32>)   — the control plane. Slot 0: the gate
//                             (1 while `on`); slot 1: the player pid.
//                             The kernel reads ONLY slot 0 — the gate
//                             is the whole cost of `off`. Introspectable
//                             with stock bpftool.
//   events   (RingBuf)      — the event stream: press and release
//                             records the player drains via poll(2).
//
// No stats map, no keymap map, no notice lane: the M2 contract names
// the control map and the ring buffer as the only kernel state, and
// the filter (the 50-key domain, presses AND releases) is
// compiled in, not written at runtime — nothing observes what the
// tap does not name.
//
// The tap is PASSIVE by construction: a probe on the exported
// input_event() function takes nothing away from the input path — no
// evdev grab, no /dev/input access, no udev rules, no interference
// with libinput or the compositor, and device hotplug/suspend/resume
// never matter because no device fd exists.
//
// One attach lane, the contract's law: fentry on input_event() via
// the BTF trampoline (BPF_PROG_TYPE_TRACING). Aya resolves the
// attach_btf_id at load time from /sys/kernel/btf/vmlinux. There is
// NO fallback chain — an attach that cannot ride this lane fails with
// the reason printed and nothing half-attached (the README's project
// contract: "if the attach fails, print the reason and exit — there
// is no fallback lane").
//
// The zero-warning law (the zylaxion lineage): every build of the
// kernel side fails on the first warning.
#![no_std]
#![no_main]
#![deny(warnings)]

use aya_ebpf::{
    helpers::bpf_ktime_get_ns,
    macros::{fentry, map},
    maps::{Array, RingBuf},
    programs::FEntryContext,
};

// The argument shim, single-sourced: the userspace crate owns the
// file (so its tests run in every gate lane) and this crate compiles
// the very same bytes via #[path]. See src/ebpf/args.rs for the
// contract and the discipline.
#[path = "../../src/ebpf/args.rs"]
mod args;

// The key filter, single-sourced the same way: the observation domain
// (EV_KEY press and release, the 50-key domain — the letters, the
// digit row, the no-shift symbols, and the four arrows; F1 left the
// domain in night-masterclass-5, when the edit mode moved off the
// keyboard)
// is a pure function the userspace tests pin. See src/ebpf/filter.rs.
#[path = "../../src/ebpf/filter.rs"]
mod filter;

// The ring's own arithmetic, single-sourced the same way
// (night-frontier-Z1): the byte size planted below is the same
// number the userspace tests, the kani lane's capacity laws, and
// the supermassive storm row's construction verdict read — the
// zero-drop law is arithmetic now, not an empirical surprise. See
// src/ebpf/ring.rs for the law's two halves (the burst half is
// lossless by construction; the sustained half is the counted
// ledger plus the anti-tornado resync, never a silent loss).
#[path = "../../src/ebpf/ring.rs"]
mod ring;

use args::InputEventArgs;

/// Control map slots (the index contract with the userspace loader —
/// src/ebpf/loader.rs reads and writes the same slots; keep both
/// sides in lockstep).
pub mod control_slots {
    /// 1 while the player runs. The kernel gate reads ONLY this slot.
    pub const ENABLED: u32 = 0;
    /// The player process pid — `off` reads it to wake the player.
    /// The kernel never reads it (a userspace-only slot).
    pub const PLAYER_PID: u32 = 1;
    /// The echo-suppression slot (night-cybergym-3, the 50-key law):
    /// while the player injects an ARROW key on its virtual pointer,
    /// the slot holds that arrow's keycode. uinput's write path IS
    /// input_event() (drivers/input/misc/uinput.c — the injected
    /// event re-enters this very probe), so without a discriminator
    /// the tap would observe the player's own echo, the player would
    /// re-inject it, and the loop would never end. The player arms
    /// the slot BEFORE the write (uinput calls input_event inside
    /// write(2), so the arm is always visible here) and clears it
    /// after; an arrow whose code matches the armed slot is the echo
    /// and dies in the kernel.
    pub const ECHO_SUPPRESS: u32 = 2;
}

/// The ring buffer record — layout contract with the userspace
/// player (src/ebpf/loader.rs KeyRingEvent). 16 bytes, naturally
/// aligned: repr(C) puts ts_us at 0 and the two u32s at 8/12 — the
/// identical shape on both sides is the contract (same repr, same
/// field order, same Rust ABI).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyRingEvent {
    /// CLOCK_MONOTONIC microseconds (bpf_ktime_get_ns / 1000).
    pub ts_us: u64,
    /// The evdev keycode (e.g. KEY_A = 30).
    pub keycode: u32,
    /// 1 = press, 0 = release (the M2 value law: a hold bubble needs
    /// both halves; autorepeat (2) never reaches the player — the
    /// filter died in-kernel).
    pub value: u32,
}

// The static names ARE the userspace contract (the loader opens each
// map by name), so they stay lowercase exactly like the object's
// symbols; the allow attribute suppresses the non-upper-case globals
// lint for that reason.

#[allow(non_upper_case_globals)]
#[map]
static control: Array<u32> = Array::with_max_entries(3, 0);

#[allow(non_upper_case_globals)]
#[map]
static events: RingBuf = RingBuf::with_byte_size(ring::RING_BYTE_SIZE, 0);

// The overflow ledger (night-masterzen-4, the owner's tornado): a
// failed reservation used to drop the event SILENTLY — a lost
// RELEASE leaked the held button on the virtual pointer and the
// desktop dragged until a real click reset it. The tap still
// drops (blocking the input path is never an option) but it
// COUNTS: the player reads this ledger every loop and resyncs the
// whole held state the moment it grows. One entry, grow-only.
#[allow(non_upper_case_globals)]
#[map]
static dropped: Array<u64> = Array::with_max_entries(1, 0);

/// The fentry program: the BTF trampoline calls this at
/// input_event()'s entry with the arguments exposed as register-width
/// slots. Section `fentry/input_event` — the loader resolves the
/// attach_btf_id from vmlinux BTF at load time.
#[fentry(function = "input_event")]
fn fentry_input_event(ctx: FEntryContext) -> i32 {
    // The one unsafe block lives inside `tap` — see its contract
    // note. The verifier re-proves the whole body at load time.
    tap(fentry_args(&ctx))
}

/// The fentry lane's extraction: the trampoline's typed argument
/// slots, read through the same shim the userspace tests pin. The
/// reads are the aya-ebpf API contract (slot array in, value out —
/// the trampoline guarantees the slot count matches the function's
/// prototype, which the BTF that loaded this program vouches for).
fn fentry_args(ctx: &FEntryContext) -> InputEventArgs {
    InputEventArgs::from_btf_slots(ctx.arg(0), ctx.arg(1), ctx.arg(2), ctx.arg(3))
}

/// The tap body. Every aya-ebpf call inside (map reads, the ktime
/// helper, the ringbuf reservation) is an `unsafe fn` — the unsafe
/// block below is that API contract, nothing more: every operation is
/// bounds-checked (map lookups return Option) and the verifier
/// re-proves the whole thing at load time anyway.
///
/// Filter order (cheapest early-out first, the zylaxion lesson):
/// event type, then value, then the gate, then the observation
/// domain. With the gate off the whole cost is three branches.
fn tap(a: InputEventArgs) -> i32 {
    // SAFETY: the tap body's helper calls are aya-ebpf's own unsafe
    // surface, driven only on bounds-checked reads (the args shim
    // hands over plain values); the verifier re-proves the body at
    // load time.
    unsafe {
        // EV_KEY (0x01) is the only event type observed.
        if a.kind != filter::EV_KEY {
            return 0;
        }

        // Press (1) and release (0) both pass — the hold-mode
        // contract's two halves. Autorepeat (2) and everything else
        // dies here, in the kernel — the player is never woken for it.
        if !filter::is_observed_value(a.value) {
            return 0;
        }

        // The kernel-side gate: with the gate off, NOTHING reaches the
        // player — no ringbuf reservation, no wakeup. The whole cost
        // of `off` is this branch.
        let Some(enabled) = control.get(control_slots::ENABLED) else {
            return 0;
        };
        if *enabled != 1 {
            return 0;
        }

        // The observation domain: the 50-key law (the letters, the
        // digit row, the no-shift symbols, the four arrows). Every
        // other keycode (F1 among them, since night-masterclass-5)
        // dies here — the tap records nothing about it.
        if !filter::is_observed_key(a.code) {
            return 0;
        }

        // The echo law (night-cybergym-3, the arrow lane): the
        // player's own virtual pointer injects arrow keys, and
        // uinput's write path re-enters input_event() — this probe.
        // The ECHO_SUPPRESS slot names the arrow the player is
        // injecting RIGHT NOW (armed before the write, cleared
        // after), so the echo is skipped and the loop never starts.
        // Only arrows need the check: they are the only domain keys
        // the virtual devices emit (the pointer's clicks are
        // BTN_*, the touchscreen's events are ABS_*).
        if filter::is_arrow(a.code)
            && let Some(suppressed) = control.get(control_slots::ECHO_SUPPRESS)
            && *suppressed == a.code
        {
            return 0;
        }

        // Publish to the ring buffer. A failed reservation (buffer
        // full — the player stalled past the ring's own capacity:
        // 2730 records in flight, the derived number, not a guess —
        // see src/ebpf/ring.rs, the burst/sustained law) drops the
        // event: dropping is always
        // preferable to blocking the input path, but since
        // night-masterzen-4 the drop is COUNTED — the player
        // resyncs everything it holds the moment the ledger grows,
        // so a lost release can never leave the button held. The
        // reservation derefs to MaybeUninit — write() completes the
        // record before submit().
        if let Some(mut entry) = events.reserve::<KeyRingEvent>(0) {
            entry.write(KeyRingEvent {
                ts_us: bpf_ktime_get_ns() / 1000,
                keycode: a.code,
                value: a.value as u32,
            });
            entry.submit(0);
        } else if let Some(count) = dropped.get_ptr_mut(0) {
            // SAFETY: the pointer is the map's own entry at index
            // 0, valid for the program's lifetime; this branch is
            // the only writer, and the reader treats the value as a
            // grow-only ledger.
            *count += 1;
        }

        0
    }
}

#[cfg(not(test))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}

// The license section must stay the literal string "GPL": the kernel
// verifier's gpl-only helper gate matches that family of strings, and
// an "AGPL" spelling is not on its list — a mismatch here would fail
// the program at load time on a real host. This is the kernel's
// naming convention for helper access, not the project's license:
// zenictra's source carries both doors (AGPL-3.0-only, or the
// Commercial License for closed-source use), and the string below is
// the knob that unlocks the gpl-only helpers the tap needs.
#[unsafe(no_mangle)]
#[unsafe(link_section = "license")]
static LICENSE: [u8; 4] = *b"GPL\0";
