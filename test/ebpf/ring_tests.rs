// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The ring arithmetic's tests — the zero-drop law's numbers, pinned
//! where the numbers live (night-frontier-Z1). The kani lane proves
//! the floor law over the whole (ring, record) space; these rows pin
//! the shipped constants and the cells the law turns at.

use super::*;
use crate::ebpf::loader::KeyRingEvent;

#[test]
fn the_shipped_constants_and_their_capacity() {
    // The single-sourced trio: 65536 bytes of ring data, 8 bytes of
    // kernel header per record, 16 bytes of record — 24-byte stride.
    assert_eq!(RING_BYTE_SIZE, 65536);
    assert_eq!(RECORD_BYTES, 16);
    assert_eq!(RINGBUF_HDR_BYTES, 8);
    // The capacity is the floor of the fit: 65536 / 24 = 2730
    // (2730 * 24 = 65520 fits; 2731 * 24 = 65544 does not).
    assert_eq!(burst_capacity(RING_BYTE_SIZE, RECORD_BYTES), 2730);
    assert_eq!(2730 * (RECORD_BYTES + RINGBUF_HDR_BYTES), 65520);
    assert!(65520 <= RING_BYTE_SIZE as usize);
    assert!(65544 > RING_BYTE_SIZE as usize);
}

#[test]
fn the_record_bytes_are_the_records_own_size() {
    // The ABI pin: RECORD_BYTES is KeyRingEvent's own size, so a
    // record that grows must re-derive the capacity in the same
    // commit — the capacity row in the storm battery and this row
    // both go red on the drift.
    assert_eq!(RECORD_BYTES, core::mem::size_of::<KeyRingEvent>());
    assert_eq!(core::mem::align_of::<KeyRingEvent>(), 8);
}

#[test]
fn the_floor_law_cells() {
    // The cells the floor law turns at (the kani lane owns the
    // whole space; these rows pin the boundaries a reader can check
    // by eye): a ring one byte short of a stride holds nothing, a
    // ring of exactly one stride holds one, and a stride of nine
    // rides the smallest possible record.
    assert_eq!(burst_capacity(0, 16), 0);
    assert_eq!(burst_capacity(23, 16), 0);
    assert_eq!(burst_capacity(24, 16), 1);
    assert_eq!(burst_capacity(47, 16), 1);
    assert_eq!(burst_capacity(48, 16), 2);
    // A record with no bytes at all still rides the header: the
    // stride is the header, and the ring holds header-many records.
    assert_eq!(burst_capacity(80, 0), 10);
}

#[test]
fn the_storms_demand_family_fits_under_the_capacity() {
    // The demand law at the shipped ring: every storm this estate
    // runs — the proof battery's 60-key burst (120 records), the
    // supermassive 500-key storm (1000 records) — rides under the
    // 2730 capacity even as ONE instantaneous burst, with the
    // margin growing as the storm shrinks.
    let capacity = burst_capacity(RING_BYTE_SIZE, RECORD_BYTES);
    for storm_keys in [60, 500] {
        let demand = storm_keys * 2;
        assert!(
            demand < capacity,
            "a {storm_keys}-key storm's {demand} records must fit under {capacity}"
        );
    }
}
