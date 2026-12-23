// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

// Tests for the evdev letter table (src/keys/mod.rs).

use super::*;

#[test]
fn the_letter_rows_render_the_evdev_layout() {
    let cases = [
        (16u32, 'q'),
        (17, 'w'),
        (25, 'p'),
        (30, 'a'),
        (38, 'l'),
        (44, 'z'),
        (50, 'm'),
    ];
    for (code, letter) in cases {
        assert_eq!(
            letter_for_keycode(code),
            Some(letter),
            "keycode {code} must render {letter}"
        );
    }
}

#[test]
fn non_letters_have_no_letter() {
    for code in [1u32, 28, 29, 42, 54, 57, 58, 59, 66, 67, 100] {
        assert_eq!(
            letter_for_keycode(code),
            None,
            "keycode {code} is not a letter"
        );
    }
}

#[test]
fn f1_left_the_domain_with_the_terminal_edit_lane() {
    // night-masterclass-5: the edit mode left the keyboard (its
    // lanes are the overlay's own now — the verb that once rode
    // SIGUSR2 retired with night-masterzen-1), so F1 (59) is just
    // another non-letter again — the
    // render table answers None and the filter never admits it.
    assert_eq!(letter_for_keycode(59), None, "F1 renders no letter");
    assert!(
        !crate::ebpf::filter::is_observed_key(59),
        "F1 must not ride the tap anymore — the mode's lanes are overlay-side"
    );
}

#[test]
fn every_letter_keycode_renders_a_letter() {
    // The filter's letter domain and the render table must agree:
    // every keycode the kernel admits renders a letter — no orphan
    // reaches the player.
    for code in 16..=50 {
        let rendered = letter_for_keycode(code).is_some();
        let observed = crate::ebpf::filter::is_observed_key(code);
        if observed {
            assert!(
                rendered,
                "keycode {code} is in the observation domain but renders nothing"
            );
        }
    }
}
