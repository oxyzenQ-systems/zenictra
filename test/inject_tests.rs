// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The injection lane's tests — the pure contract only. The device
//! itself (/dev/uinput) is root-gated hardware, so the unit lane
//! pins the encoding and the guard logic; the real device is the
//! proof battery's job (the no-claims-without-proof lane).

use super::*;

#[test]
fn constants_match_the_kernel_headers() {
    // linux/input-event-codes.h and linux/uinput.h — the ABI the
    // injector writes against.
    assert_eq!(EV_SYN, 0x00);
    assert_eq!(EV_KEY, 0x01);
    assert_eq!(EV_ABS, 0x03);
    assert_eq!(SYN_REPORT, 0);
    assert_eq!(ABS_X, 0x00);
    assert_eq!(ABS_Y, 0x01);
    assert_eq!(BTN_LEFT, 0x110);
}

#[test]
fn encoded_events_are_24_byte_le_frames() {
    let frame = encode_event(EV_KEY, BTN_LEFT, 1);
    // The timeval is zeroed (the kernel stamps its own).
    assert!(
        frame[..16].iter().all(|b| *b == 0),
        "the timeval stays zero"
    );
    // Type, code, value: little-endian at the documented offsets.
    assert_eq!(&frame[16..18], &EV_KEY.to_le_bytes());
    assert_eq!(&frame[18..20], &BTN_LEFT.to_le_bytes());
    assert_eq!(&frame[20..24], &1i32.to_le_bytes());

    let move_frame = encode_event(EV_ABS, ABS_Y, 1234);
    assert_eq!(&move_frame[16..18], &EV_ABS.to_le_bytes());
    assert_eq!(&move_frame[18..20], &ABS_Y.to_le_bytes());
    assert_eq!(&move_frame[20..24], &1234i32.to_le_bytes());

    let release = encode_event(EV_KEY, BTN_LEFT, 0);
    assert_eq!(&release[20..24], &0i32.to_le_bytes());
}

#[test]
fn a_tap_sequence_encodes_as_move_press_release() {
    // The tap mode's three frames, spelled out in order — this is the
    // sequence the device emits for one click.
    let tap = [
        encode_event(EV_ABS, ABS_X, 100),
        encode_event(EV_ABS, ABS_Y, 200),
        encode_event(EV_SYN, SYN_REPORT, 0),
        encode_event(EV_KEY, BTN_LEFT, 1),
        encode_event(EV_SYN, SYN_REPORT, 0),
        encode_event(EV_KEY, BTN_LEFT, 0),
        encode_event(EV_SYN, SYN_REPORT, 0),
    ];
    assert_eq!(tap.len(), 7);
    assert_eq!(&tap[0][20..24], &100i32.to_le_bytes());
    assert_eq!(&tap[1][20..24], &200i32.to_le_bytes());
}

#[test]
fn the_click_schedule_spaces_move_press_and_release() {
    // The schedule the tap loop runs: the aim, a settle, the press,
    // a hold, the release — in that order, with the two pauses
    // between the three writes and none after the release (the next
    // key's click must not inherit a delay).
    let schedule = Injector::click_schedule();
    let names: Vec<&str> = schedule.iter().map(|step| step.step).collect();
    assert_eq!(names, ["move", "settle", "press", "hold", "release"]);
    let pauses: Vec<u64> = schedule.iter().map(|step| step.pause_ms).collect();
    assert_eq!(
        pauses,
        [0, AIM_SETTLE_MS, 0, CLICK_HOLD_MS, 0],
        "only the settle and the hold pause"
    );
    // Both pauses are real (a zero pause is the old instant click)
    // and bounded: the whole tap stays far under a human key tap.
    assert!(pauses[1] >= 8, "the settle spans most of a 60 Hz frame");
    assert!(pauses[3] >= 25, "the hold outlasts a 60 Hz frame");
    assert!(pauses[1] + pauses[3] <= 100, "the tap stays imperceptible");
}

#[test]
fn the_aim_frame_carries_both_axes() {
    // One aim frame: ABS_X and ABS_Y share a single SYN_REPORT (72
    // bytes: two events plus the report) — no intermediate corner.
    let aim = [
        encode_event(EV_ABS, ABS_X, 324),
        encode_event(EV_ABS, ABS_Y, 424),
        encode_event(EV_SYN, SYN_REPORT, 0),
    ];
    assert_eq!(aim.len() * 24, 72);
    assert_eq!(&aim[0][16..18], &EV_ABS.to_le_bytes());
    assert_eq!(&aim[0][18..20], &ABS_X.to_le_bytes());
    assert_eq!(&aim[1][18..20], &ABS_Y.to_le_bytes());
    assert_eq!(&aim[2][16..18], &EV_SYN.to_le_bytes());
}

#[test]
fn error_messages_name_the_fix() {
    // The Open refusal carries the uaccess-rule recipe — the one
    // permission the player needs.
    let text = InjectError::Open("permission denied".to_string()).to_string();
    assert!(
        text.contains("uinput"),
        "the refusal names the device: {text}"
    );
    assert!(
        text.contains("udev"),
        "the refusal names the grant lane: {text}"
    );
    assert!(
        text.contains("rules.d"),
        "the refusal names the rule path: {text}"
    );

    let text = InjectError::OutOfRange {
        x: -1,
        y: 2,
        max_x: 100,
        max_y: 200,
    }
    .to_string();
    assert!(
        text.contains("(-1, 2)"),
        "the refusal names the point: {text}"
    );
}

#[test]
fn out_of_range_names_both_axes() {
    let e = InjectError::OutOfRange {
        x: 5000,
        y: 0,
        max_x: 1919,
        max_y: 1079,
    }
    .to_string();
    assert!(e.contains("1919"), "the refusal names the x ceiling: {e}");
    assert!(e.contains("1079"), "the refusal names the y ceiling: {e}");
}

#[test]
fn the_device_name_rides_the_kernel_char_width() {
    // libc::c_char is i8 on x86 and u8 on aarch64: the pure builder
    // is pinned by CONTENT (the bytes land in order, the C-string
    // tail stays zero) while the arm64 parity lane owns the type
    // check itself (the first M2 push died there on a hard-coded
    // `[i8; 80]`).
    let name = device_name_array().expect("the name is well under 80 bytes");
    let bytes = DEVICE_NAME.as_bytes();
    assert!(bytes.len() < 80, "the name keeps a NUL of room");
    for (slot, byte) in name.iter().zip(bytes) {
        // The cast reinterprets, never mangles: every name byte is
        // ASCII (below 128, sign-free in either char width).
        assert_eq!(*slot as u8, *byte, "the name bytes land in order");
    }
    let tail = &name[bytes.len()..];
    assert!(
        tail.iter().all(|&c| c == 0),
        "the name's C-string tail stays zero"
    );
}
