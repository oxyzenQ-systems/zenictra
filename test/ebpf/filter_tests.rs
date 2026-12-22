// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

// Tests for the kernel-side key filter (src/ebpf/filter.rs). The
// observation domain is the contract itself — EV_KEY press AND
// release, A-Z, autorepeat dying in-kernel (F1 left the domain in
// night-masterclass-5, when the edit mode moved to the terminal
// lane) — and these tests pin the exact domain the kernel enforces.

use super::*;

#[test]
fn constants_match_the_kernel_headers() {
    // linux/input-event-codes.h: EV_KEY is 0x01.
    assert_eq!(EV_KEY, 0x01);
    assert_eq!(KEYDOWN, 1);
    assert_eq!(KEYUP, 0);
}

#[test]
fn presses_and_releases_pass_autorepeat_dies() {
    // The M2 value law: a hold bubble needs BOTH halves of the key
    // event — down (1) opens the press, up (0) closes it. Autorepeat
    // (2) is the kernel's echo of a held key and dies here; any other
    // value is not a key event the player asked for.
    assert!(is_observed_value(KEYDOWN));
    assert!(is_observed_value(KEYUP));
    assert!(!is_observed_value(2), "autorepeat never reaches the player");
    assert!(!is_observed_value(3));
    assert!(!is_observed_value(-1));
}

#[test]
fn every_letter_key_is_a_letter() {
    // The three evdev rows, spelled out: if this test passes, the
    // compiled ranges cover exactly the alphabet.
    let rows = [(16, "qwertyuiop"), (30, "asdfghjkl"), (44, "zxcvbnm")];
    for (base, letters) in rows {
        for (offset, _) in letters.char_indices() {
            let code = base + offset as u32;
            assert!(
                is_letter(code),
                "keycode {code} should be a letter (row starting at {base})"
            );
        }
    }
}

#[test]
fn the_non_letter_neighbors_inside_the_ranges_are_excluded() {
    // The gaps between the evdev rows: Enter (28), LeftCtrl (29),
    // LeftShift (42), RightShift (54), KP Asterisk (55), LeftAlt (56),
    // Space (57), CapsLock (58) — all inside or adjacent to the
    // letter span, none a letter.
    for code in [
        1, 14, 15, 26, 27, 28, 29, 39, 40, 41, 42, 43, 51, 52, 53, 54, 55, 56, 57, 58,
    ] {
        assert!(
            !is_letter(code),
            "keycode {code} is not a letter and must not pass the filter"
        );
    }
}

#[test]
fn f1_is_filtered_like_every_other_non_letter() {
    // night-masterclass-5: the edit mode left the keyboard (the
    // terminal verb retired with night-masterzen-1) and F1 (59)
    // left the observation domain — the key
    // goes back to the apps that own it (a browser's help, first)
    // and the tap never wakes for it.
    assert!(
        !is_observed_key(59),
        "F1 must not ride the tap anymore — the edit lane is terminal-side"
    );
    assert!(!is_letter(59), "F1 is not a letter");
}

#[test]
fn no_function_key_is_observed() {
    // F1 through F11: none of them ride the tap.
    for code in [59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70] {
        assert!(
            !is_observed_key(code),
            "no function key is observed, not {code}"
        );
    }
}

#[test]
fn mouse_and_vendor_codes_are_not_observed() {
    // BTN_LEFT (0x110) and friends sit far above the keyboard domain.
    for code in [0x100, 0x110, 0x111, 0x2f0] {
        assert!(!is_observed_key(code));
    }
}
