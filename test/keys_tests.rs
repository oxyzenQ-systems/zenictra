// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

// Tests for the evdev letter table (src/keys.rs).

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
fn f8_is_the_only_non_letter_the_domain_carries() {
    assert!(is_f8(66));
    assert!(!is_f8(59));
    assert!(!is_f8(67));
    assert!(!is_f8(30));
}

#[test]
fn every_letter_keycode_renders_a_letter() {
    // The filter's letter domain and the render table must agree:
    // every keycode the kernel admits renders a letter or the F8
    // marker — no orphan reaches the player.
    for code in 16..=50 {
        let rendered = letter_for_keycode(code).is_some() || is_f8(code);
        let observed = crate::ebpf::filter::is_observed_key(code);
        if observed {
            assert!(
                rendered,
                "keycode {code} is in the observation domain but renders nothing"
            );
        }
    }
}
