// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The touch lane's tests — the pure contract only. The device
//! itself (/dev/uinput) is root-gated hardware, so the unit lane
//! pins the protocol frames and the guard logic; the real device is
//! the proof battery's job (the no-claims-without-proof lane — the
//! click battery reads the touchscreen's own evdev node back).

use super::*;

/// Decode one encoded event back into its (type, code, value) — the
/// assertions' eyes on the wire.
fn decode(event: &[u8; 24]) -> (u16, u16, i32) {
    (
        u16::from_le_bytes([event[16], event[17]]),
        u16::from_le_bytes([event[18], event[19]]),
        i32::from_le_bytes([event[20], event[21], event[22], event[23]]),
    )
}

#[test]
fn constants_match_the_kernel_headers() {
    // linux/input-event-codes.h — the multitouch protocol-B ABI the
    // touchscreen writes against.
    assert_eq!(ABS_MT_SLOT, 0x2f);
    assert_eq!(ABS_MT_TRACKING_ID, 0x39);
    assert_eq!(ABS_MT_POSITION_X, 0x35);
    assert_eq!(ABS_MT_POSITION_Y, 0x36);
    assert_eq!(BTN_TOUCH, 0x14a);
}

#[test]
fn a_touch_down_carries_slot_identity_place_and_the_first_touch_flag() {
    // The down frame, in protocol-B order: the slot first, the fresh
    // tracking id, the position, and BTN_TOUCH only when the screen
    // was empty behind the press. NO motion event rides the frame —
    // a touch lands where it lives, and that absence is the
    // aim-jump retirement itself.
    let events = touch_down_events(2, 7, 724, 324, true);
    let wire: Vec<(u16, u16, i32)> = events.iter().map(decode).collect();
    assert_eq!(
        wire,
        vec![
            (EV_ABS, ABS_MT_SLOT, 2),
            (EV_ABS, ABS_MT_TRACKING_ID, 7),
            (EV_ABS, ABS_MT_POSITION_X, 724),
            (EV_ABS, ABS_MT_POSITION_Y, 324),
            (EV_KEY, BTN_TOUCH, 1),
        ],
        "the down frame is slot, tracking id, position, and the first-touch flag"
    );

    // A second concurrent touch rides NO button event.
    let mid = touch_down_events(1, 8, 384, 424, false);
    assert!(!mid.iter().any(|e| decode(e).0 == EV_KEY));
    // And no frame ever carries the pointer's motion axes — the
    // wire cannot hold a swipe the protocol never wrote.
    assert!(
        !events
            .iter()
            .chain(mid.iter())
            .any(|e| matches!(decode(e), (t, c, _) if t == EV_ABS && c < ABS_MT_SLOT)),
        "no legacy motion axis ever rides the touch frames"
    );
}

#[test]
fn a_touch_lift_resets_the_identity_only() {
    // The up frame: the slot, the inactive marker, and BTN_TOUCH only
    // when the last touch lifts. No position rides a lift — the
    // contact ended where it lived.
    let events = touch_up_events(3, false);
    let wire: Vec<(u16, u16, i32)> = events.iter().map(decode).collect();
    assert_eq!(
        wire,
        vec![(EV_ABS, ABS_MT_SLOT, 3), (EV_ABS, ABS_MT_TRACKING_ID, -1),],
        "a mid-flight lift is exactly the slot and the inactive marker"
    );

    let last = touch_up_events(3, true);
    let wire: Vec<(u16, u16, i32)> = last.iter().map(decode).collect();
    assert_eq!(
        wire,
        vec![
            (EV_ABS, ABS_MT_SLOT, 3),
            (EV_ABS, ABS_MT_TRACKING_ID, -1),
            (EV_KEY, BTN_TOUCH, 0),
        ],
        "the last lift adds the button's 0"
    );
}

#[test]
fn the_btn_touch_edge_law() {
    // BTN_TOUCH rides the first down and the last up — the phone's
    // own discipline, pinned where no device is needed.
    assert!(btn_touch_on_down(0));
    assert!(!btn_touch_on_down(1));
    assert!(!btn_touch_on_down(2));
    assert!(btn_touch_on_lift(0));
    assert!(!btn_touch_on_lift(1));
    assert!(!btn_touch_on_lift(2));
}

#[test]
fn tracking_ids_advance_and_wrap_clean() {
    // Monotonic inside the band, and the wrap lands on 1 — never 0
    // (a slot index lookalike), never -1 (the inactive marker).
    assert_eq!(advance_tracking_id(0), 1);
    assert_eq!(advance_tracking_id(1), 2);
    assert_eq!(advance_tracking_id(TRACKING_ID_MAX - 1), TRACKING_ID_MAX);
    assert_eq!(advance_tracking_id(TRACKING_ID_MAX), 1);
    let mut id = 0;
    for _ in 0..100_000 {
        id = advance_tracking_id(id);
        assert!((1..=TRACKING_ID_MAX).contains(&id), "id {id} left the band");
    }
}

#[test]
fn the_lift_all_frame_resets_every_slot_in_one_report() {
    // The anti-tornado lift: every slot's identity reset, the
    // button's 0 — one frame, the whole book gone.
    let events = lift_all_events(4, true);
    let wire: Vec<(u16, u16, i32)> = events.iter().map(decode).collect();
    assert_eq!(
        wire,
        vec![
            (EV_ABS, ABS_MT_SLOT, 0),
            (EV_ABS, ABS_MT_TRACKING_ID, -1),
            (EV_ABS, ABS_MT_SLOT, 1),
            (EV_ABS, ABS_MT_TRACKING_ID, -1),
            (EV_ABS, ABS_MT_SLOT, 2),
            (EV_ABS, ABS_MT_TRACKING_ID, -1),
            (EV_ABS, ABS_MT_SLOT, 3),
            (EV_ABS, ABS_MT_TRACKING_ID, -1),
            (EV_KEY, BTN_TOUCH, 0),
        ],
        "the lift-all walks every slot then lifts the button"
    );
    // The frame law holds at the letter-domain ceiling: 26 slots
    // ride one report inside the writer's buffer law.
    let worst = lift_all_events(26, true);
    assert_eq!(worst.len(), 26 * 2 + 1);
    assert!(worst.len() < crate::inject::MAX_FRAME_EVENTS);
    // night-cybergym-5, the realtime slot law: the device now arms
    // the DOMAIN's ceiling (50), so the anti-tornado lift must hold
    // its one-report law at the law's own worst case — every slot
    // the config lane could ever park walks one frame, and the
    // writer's buffer law must cover it (the 64-event law of the
    // retired 26-letter domain would have torn right here).
    let ceiling = lift_all_events(crate::keys::DOMAIN_SIZE, true);
    assert_eq!(
        ceiling.len(),
        crate::keys::DOMAIN_SIZE * 2 + 1,
        "the lift-all covers every armed slot"
    );
    assert!(
        ceiling.len() < crate::inject::MAX_FRAME_EVENTS,
        "the 50-slot lift-all stays inside the writer's buffer law ({} >= {})",
        ceiling.len(),
        crate::inject::MAX_FRAME_EVENTS
    );
}

#[test]
fn the_device_name_rides_the_kernel_char_width() {
    // The shared builder (the arm64 parity lane's law — C `char` is
    // i8 on x86 and u8 on aarch64, and the name is never built as a
    // hard-coded either).
    let name = name_array(DEVICE_NAME).expect("the name is well under 80 bytes");
    let bytes = DEVICE_NAME.as_bytes();
    assert!(bytes.len() < 80, "the name keeps a NUL of room");
    for (slot, byte) in name.iter().zip(bytes) {
        assert_eq!(*slot as u8, *byte, "the name bytes land in order");
    }
    let tail = &name[bytes.len()..];
    assert!(
        tail.iter().all(|&c| c == 0),
        "the name's C-string tail stays zero"
    );
}

#[test]
fn error_messages_name_the_fix() {
    // The Open detail is the grant lane's own refusal sentence,
    // shaped at the open's call site (night-latenight-1 — pinned in
    // test/inject/grant_node_tests.rs); the refusal itself still
    // names the device and carries the sentence verbatim.
    let text = TouchError::Open(crate::inject::grant_node::refusal(
        &std::io::Error::from_raw_os_error(libc::EACCES),
    ))
    .to_string();
    assert!(
        text.contains("cannot open /dev/uinput"),
        "the refusal names the device: {text}"
    );
    assert!(
        text.contains("Permission denied (os error 13) — this user holds no grant"),
        "the refusal carries the grant's sentence verbatim: {text}"
    );

    let text = TouchError::Setup("zero slots".to_string()).to_string();
    assert!(
        text.contains("virtual touchscreen"),
        "the refusal names the touchscreen: {text}"
    );
}

#[test]
fn out_of_range_names_both_axes_and_slots() {
    let e = TouchError::OutOfRange {
        x: 5000,
        y: 0,
        max_x: 1919,
        max_y: 1079,
    }
    .to_string();
    assert!(e.contains("1919"), "the refusal names the x ceiling: {e}");
    assert!(e.contains("1079"), "the refusal names the y ceiling: {e}");

    let e = TouchError::SlotOutOfRange { slot: 7, slots: 3 }.to_string();
    assert!(e.contains("7"), "the refusal names the slot: {e}");
    assert!(
        e.contains("2"),
        "the refusal names the last legal slot: {e}"
    );
    assert!(
        e.contains("touchscreen"),
        "the refusal names the device: {e}"
    );
}

// ── night-cybergym-8, the anti-tornado hardening — the mask book ──

#[test]
fn the_mask_book_presses_without_ever_double_booking() {
    // A press on an ACTIVE slot replaces the contact (the bit stays,
    // no second BTN_TOUCH edge) — the old count book incremented
    // again, and the drift it bred left BTN_TOUCH riding a 1 with
    // zero contacts: the ghost contact class.
    let (m0, edge0) = mask_press(0, 3);
    assert_eq!(
        (m0, edge0),
        (1 << 3, true),
        "the first press sets the bit and the edge"
    );
    let (m1, edge1) = mask_press(m0, 3);
    assert_eq!(
        (m1, edge1),
        (1 << 3, false),
        "the re-press keeps one bit, no edge"
    );
    // A second slot's press mid-flight: no edge (the screen was not
    // empty behind it).
    let (m2, edge2) = mask_press(m1, 7);
    assert_eq!((m2, edge2), ((1 << 3) | (1 << 7), false));
    // The empty screen again after both lift: the next press re-edges.
    let (m3, _) = mask_lift(m2, 3).expect("an active slot lifts");
    let (m4, last) = mask_lift(m3, 7).expect("an active slot lifts");
    assert_eq!((m4, last), (0, true), "the last lift carries the edge");
    let (_, edge5) = mask_press(m4, 7);
    assert!(edge5, "the empty screen edges again");
}

#[test]
fn the_mask_book_lifts_idempotently() {
    // A ghost lift (the release of a press the wire never saw, or
    // one already lifted) is a NO-OP — the book can never go
    // negative, and the wire's contact count can never drift from
    // the book. The old count book decremented anyway: one ghost
    // lift and every later edge lied.
    assert_eq!(mask_lift(0, 2), None, "an empty book has no ghost to lift");
    let (m, _) = mask_press(0, 2);
    assert_eq!(mask_lift(m, 5), None, "an inactive slot is a no-op");
    let (m, last) = mask_lift(m, 2).expect("the active slot lifts");
    assert_eq!((m, last), (0, true), "the contact is gone, the edge rode");
    assert_eq!(mask_lift(m, 2), None, "the second lift is the ghost no-op");
}

#[test]
fn the_mask_book_covers_the_50_key_domain() {
    // The 50-key law's ceiling fits the u64 book with room to spare
    // — every slot the config lane could ever park is a bit.
    let mut mask = 0u64;
    for slot in 0..crate::keys::DOMAIN_SIZE {
        let (m, edge) = mask_press(mask, slot);
        assert_eq!(edge, slot == 0, "only the first press edges");
        mask = m;
    }
    assert_eq!(mask.count_ones() as usize, crate::keys::DOMAIN_SIZE);
    // The whole domain lifts clean, slot by slot, the last edge
    // riding the final lift.
    for slot in 0..crate::keys::DOMAIN_SIZE - 1 {
        mask = mask_lift(mask, slot).expect("every domain slot lifts").0;
    }
    let (mask, last) = mask_lift(mask, crate::keys::DOMAIN_SIZE - 1).expect("the last lifts");
    assert_eq!((mask, last), (0, true));
}

// ── night-cybergym-13, the blank-touch hardening ────────────────────

#[test]
fn a_blank_screen_never_raises_btn_touch() {
    // The owner's ask: "total hardening if blank no touch don't make
    // ghost touch" — an EMPTY book never emits a button edge, and no
    // sequence of ghost lifts or blank presses can leave the wire
    // believing a contact stands. Every lane is checked over the
    // whole 50-key domain.
    let mut mask = 0u64;
    for slot in 0..crate::keys::DOMAIN_SIZE {
        // A ghost lift on a blank book is a no-op (no event frame at
        // all — the wire never hears a release it never saw a press
        // for).
        assert_eq!(
            mask_lift(mask, slot),
            None,
            "slot {slot}: a blank book has no contact to lift"
        );
        // A press on the blank book edges exactly once: the first
        // touch flips BTN_TOUCH to 1, never before.
        let (pressed, edge) = mask_press(mask, slot);
        assert!(edge, "slot {slot}: the first press is the edge");
        assert_eq!(pressed.count_ones(), 1, "one contact, one bit");
        let (lifted, last) = mask_lift(pressed, slot).expect("the only contact lifts");
        assert_eq!((lifted, last), (0, true), "the screen is blank again");
        mask = lifted;
        // A second lift of the same slot is the ghost no-op.
        assert_eq!(
            mask_lift(mask, slot),
            None,
            "slot {slot}: the release of a released contact is no-op"
        );
    }
    // The whole book's blank sweep: lift_all over an empty estate
    // writes NO button press — only the inactive markers and the
    // final 0 (a 1 with zero contacts is the ghost class this lane
    // retired).
    let events = lift_all_events(4, false);
    let tcv = |e: &[u8; 24]| {
        (
            u16::from_le_bytes([e[16], e[17]]),
            u16::from_le_bytes([e[18], e[19]]),
            i32::from_le_bytes([e[20], e[21], e[22], e[23]]),
        )
    };
    assert!(
        events.iter().all(|e| tcv(e) != (EV_KEY, BTN_TOUCH, 1)),
        "the blank sweep never raises BTN_TOUCH"
    );
    assert!(btn_touch_on_down(0), "only a blank screen edges");
    assert!(!btn_touch_on_down(1), "a live screen never re-edges");
    assert!(btn_touch_on_lift(0), "the last lift clears");
    assert!(!btn_touch_on_lift(1), "a remaining contact keeps it");
}

// ── night-caffeine-3, the adaptive slot band ─────────────────────

/// The band halving follows the kernel's word down to the floor and
/// no further: a kernel that refuses every honest shape is named,
/// never silently shrunk past usefulness.
#[test]
fn the_adaptive_band_halves_to_the_floor() {
    assert_eq!(super::next_slot_band(50), Some(25));
    assert_eq!(super::next_slot_band(25), Some(12));
    assert_eq!(
        super::next_slot_band(12),
        None,
        "6 is below the eight-slot floor — the kernel is named, not obeyed into uselessness"
    );
    assert_eq!(
        super::next_slot_band(8),
        None,
        "the floor itself has no lower honest band"
    );
}

/// A held-keys session over the pure lane (night-cafe-1, the audit's
/// instrument): every step is one frame, built exactly as
/// `MultiTouch::press` and `lift` build it (the mask book decides the
/// button edges, the wheel hands fresh ids), so the wire a set of
/// held keys produces is readable without a device. `true` = a key
/// down on the slot, `false` = its keyup.
fn drain(steps: &[(usize, bool)]) -> Vec<Vec<(u16, u16, i32)>> {
    let mut mask: u64 = 0;
    let mut id: i32 = 0;
    let mut frames = Vec::new();
    for &(slot, down) in steps {
        let events = if down {
            let (next, edge) = mask_press(mask, slot);
            mask = next;
            id = advance_tracking_id(id);
            touch_down_events(slot as i32, id, 100 + slot as i32 * 10, 200, edge)
        } else {
            match mask_lift(mask, slot) {
                Some((next, last)) => {
                    mask = next;
                    touch_up_events(slot as i32, last)
                }
                None => continue,
            }
        };
        frames.push(events.iter().map(decode).collect());
    }
    frames
}

#[test]
fn two_held_keys_are_two_independent_fingers_through_any_interleaving() {
    // night-cafe-1, the owner's report (a MOBA on Waydroid: "button a
    // and b together still collide"). The audit's first half, on the
    // wire: two keys held together are two contacts on two slots,
    // each frame names ONE slot, the button rides exactly the screen's
    // edges (1 on the first down, nothing in between, 0 on the last
    // lift), and the lift of one finger never touches the other's
    // slot — whichever order the keys arrive and leave in.
    let (a, b) = (0usize, 1usize);
    let both_then_a_first = drain(&[(a, true), (b, true), (a, false), (b, false)]);
    assert_eq!(both_then_a_first.len(), 4, "four steps, four frames");
    // a down: the first finger raises the button.
    assert_eq!(both_then_a_first[0][0], (EV_ABS, ABS_MT_SLOT, 0));
    assert!(both_then_a_first[0].contains(&(EV_KEY, BTN_TOUCH, 1)));
    // b down: the second finger rides NO button event, names slot 1 only.
    assert!(!both_then_a_first[1].iter().any(|e| e.0 == EV_KEY));
    assert!(
        both_then_a_first[1]
            .iter()
            .all(|e| e.1 != ABS_MT_SLOT || e.2 == 1),
        "the second finger's frame names its own slot alone"
    );
    // a up while b stands: the button STAYS down (no BTN_TOUCH 0), slot 0 alone.
    assert!(!both_then_a_first[2].iter().any(|e| e.1 == BTN_TOUCH));
    assert!(
        both_then_a_first[2]
            .iter()
            .all(|e| e.1 != ABS_MT_SLOT || e.2 == 0),
        "the lift names the lifted slot alone"
    );
    // b up: the last finger lowers the button.
    assert!(both_then_a_first[3].contains(&(EV_KEY, BTN_TOUCH, 0)));
    // The other lift order: b first, a last - the same independence.
    let b_first = drain(&[(a, true), (b, true), (b, false), (a, false)]);
    assert!(
        !b_first[2].iter().any(|e| e.1 == BTN_TOUCH),
        "b's lift leaves a's finger on the wire"
    );
    assert!(
        b_first[3].contains(&(EV_KEY, BTN_TOUCH, 0)),
        "a's lift is the screen's edge"
    );
    // Distinct identities: the two downs carry two different tracking ids.
    let id_of = |frame: &[(u16, u16, i32)]| {
        frame
            .iter()
            .find(|e| e.1 == ABS_MT_TRACKING_ID)
            .map(|e| e.2)
            .expect("a down frame carries its id")
    };
    assert_ne!(id_of(&both_then_a_first[0]), id_of(&both_then_a_first[1]));
}

#[test]
fn seven_held_keys_stay_seven_fingers_in_any_lift_order() {
    // night-cafe-1, the owner's exact shape: a, w, d, s (movement)
    // and i, o, k (attack and skills) held together - seven keys,
    // seven slots, lifted in a shuffled order. Every frame names one
    // slot; the button rises once and falls once; a finger's lift
    // never carries another slot's number.
    let slots = [0usize, 1, 2, 3, 8, 9, 10];
    let mut steps: Vec<(usize, bool)> = slots.iter().map(|&s| (s, true)).collect();
    let lift_order = [3usize, 9, 0, 10, 1, 8, 2];
    steps.extend(lift_order.iter().map(|&s| (s, false)));
    let frames = drain(&steps);
    assert_eq!(
        frames.len(),
        14,
        "seven downs and seven lifts, one frame each"
    );
    let buttons: Vec<i32> = frames
        .iter()
        .flatten()
        .filter(|e| e.1 == BTN_TOUCH)
        .map(|e| e.2)
        .collect();
    assert_eq!(
        buttons,
        vec![1, 0],
        "the button rides the screen's edges alone"
    );
    for (frame, &(slot, down)) in frames.iter().zip(steps.iter()) {
        let slot_events: Vec<i32> = frame
            .iter()
            .filter(|e| e.1 == ABS_MT_SLOT)
            .map(|e| e.2)
            .collect();
        assert_eq!(
            slot_events,
            vec![slot as i32],
            "a frame names its own slot alone"
        );
        let ids: Vec<i32> = frame
            .iter()
            .filter(|e| e.1 == ABS_MT_TRACKING_ID)
            .map(|e| e.2)
            .collect();
        assert_eq!(ids.len(), 1, "one identity per frame");
        if down {
            assert!(ids[0] > 0, "a down carries a fresh positive id");
        } else {
            assert_eq!(ids[0], -1, "a lift carries the inactive marker");
        }
    }
    let ids: std::collections::BTreeSet<i32> = frames[..7]
        .iter()
        .map(|f| {
            f.iter()
                .find(|e| e.1 == ABS_MT_TRACKING_ID)
                .map(|e| e.2)
                .unwrap()
        })
        .collect();
    assert_eq!(ids.len(), 7, "seven fingers, seven distinct identities");
}
