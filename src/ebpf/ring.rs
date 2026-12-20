// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The ring's own arithmetic — the zero-drop law's numbers,
//! single-sourced (night-frontier-Z1).
//!
//! The 500-key storm's zero-drop row used to be an empirical
//! surprise: a storm passed, the ledger read zero. This file makes
//! it arithmetic: the ring's data size and the record's wire shape
//! are the ONLY inputs, the capacity is their floor division, and
//! every demand under that capacity is lossless by construction —
//! the ring holds it whole, however instantaneously it arrives.
//!
//! The two halves of the law, both honest:
//!
//! - the BURST half: a demand of at most `burst_capacity` records
//!   is lossless BY CONSTRUCTION (the ring is the buffer for exactly
//!   that many records; the kernel-side reservation cannot fail
//!   before the capacity is exhausted). The 500-key storm's whole
//!   demand is 1000 records (press and release each ride their own
//!   record) — 1000 < 2730 with 1730 records of margin.
//! - the SUSTAINED half: a rate past the consumer's drain is the
//!   kernel's honest backpressure, never a silent loss — the
//!   reservation fails, the tap COUNTS it in the dropped ledger,
//!   and the player lifts everything it holds the moment the ledger
//!   grows (the anti-tornado resync). The 6.8 KVM leg's measured
//!   214-drop finding under an unpaced injector was exactly this
//!   shape, named when it was found.
//!
//! Single-source discipline (the `filter.rs` shape): the userspace
//! crate owns this file; the ebpf crate compiles the very same
//! bytes via `#[path]` and plants the ring at `RING_BYTE_SIZE`. Pure
//! core Rust only — no_std-safe, no std surface, so the file builds
//! in the BPF program and in the tested userspace library alike.
//! The constants carry `dead_code` allowances for the builds whose
//! production caller is the other crate (the ebpf build consumes
//! only `RING_BYTE_SIZE`; the userspace production build consumes
//! none of them — the tests, the kani lane, and the supermassive
//! storm row are the readers).

/// The ring buffer's data size in bytes — the number the ebpf crate
/// plants (`RingBuf::with_byte_size(RING_BYTE_SIZE, 0)`), the number
/// the storm battery's construction row reads back, and the number
/// the kani lane's capacity cell derives: 65536.
#[allow(
    dead_code,
    reason = "the ebpf crate's ring plant is the production caller"
)]
pub const RING_BYTE_SIZE: u32 = 65536;

/// The kernel's per-record ringbuf header, `struct bpf_ringbuf_hdr`
/// (`__u32 len`, `__u32 pg_off` — 8 bytes on every 64-bit build):
/// every record the ring carries rides its header, so the stride a
/// record occupies is its own bytes plus these.
#[allow(
    dead_code,
    reason = "the kani lane and the storm row are the production readers"
)]
pub const RINGBUF_HDR_BYTES: usize = 8;

/// The ring record's wire size — `KeyRingEvent`'s 16 bytes
/// (repr(C): u64 ts_us at 0, u32 keycode at 8, u32 value at 12).
/// The unit suite pins this against `size_of::<KeyRingEvent>()`
/// itself, so a record that grows must re-derive the capacity in
/// the same commit that grew it — the drift cannot land silently.
#[allow(
    dead_code,
    reason = "the unit suite, the kani lane, and the storm row are the readers"
)]
pub const RECORD_BYTES: usize = 16;

/// The number of whole records the ring can hold in flight between
/// drains: the data size, floor-divided by the stride (record bytes
/// plus the kernel's per-record header). The floor is the law —
/// every counted record fits, the next one does not — and the kani
/// lane proves the floor over the whole (ring, record) space while
/// the shipped cell pins 65536 / 24 = 2730.
#[allow(
    dead_code,
    reason = "the kani lane and the storm row are the production readers"
)]
pub const fn burst_capacity(ring_bytes: u32, record_bytes: usize) -> u32 {
    let stride = record_bytes + RINGBUF_HDR_BYTES;
    if (ring_bytes as usize) >= stride {
        (ring_bytes as usize / stride) as u32
    } else {
        0
    }
}

#[cfg(test)]
#[path = "../../test/ebpf/ring_tests.rs"]
mod tests;
