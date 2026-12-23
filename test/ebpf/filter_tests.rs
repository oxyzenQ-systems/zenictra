// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

// Tests for the kernel-side key filter (src/ebpf/filter.rs). The
// observation domain is the contract itself — EV_KEY press AND
// release over the 50-key domain (the letters, the digit row, the
// no-shift symbols, the four arrows; F1 left the domain in
// night-masterclass-5, when the edit mode moved to the terminal
// lane) — and these tests pin the exact domain the kernel enforces
// against the userspace keycode table (crate::keys): the written
// domain, the tested domain, and the rendered domain are one.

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
    // letter span, none a letter. (The digit/symbol/arrow islands
    // ARE letters' neighbors now — but they are their own predicates;
    // this pin keeps the LETTER predicate honest.)
    for code in [1, 14, 15, 28, 29, 41, 42, 54, 55, 56, 57, 58] {
        assert!(
            !is_letter(code),
            "keycode {code} is not a letter and must not pass the letter rows"
        );
    }
}

#[test]
fn the_digit_row_and_the_no_shift_symbols_are_observed() {
    // night-cybergym-3, the owner's key law: the digit row (2..=11)
    // with - and = (12/13), the brackets (26/27), ; and ' (39/40),
    // the \ , . / cluster (43, 51..=53).
    let expected = [
        2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 26, 27, 39, 40, 43, 51, 52, 53,
    ];
    for code in expected {
        assert!(
            is_digit_or_symbol(code),
            "keycode {code} is a digit or a no-shift symbol — the owner's domain"
        );
        assert!(is_observed_key(code), "keycode {code} must ride the tap");
    }
}

#[test]
fn the_four_arrows_are_observed() {
    // night-cybergym-3: the arrows are first-class keys — the
    // default movement pad fires on them.
    for code in [103, 105, 106, 108] {
        assert!(is_arrow(code), "keycode {code} is an arrow");
        assert!(is_observed_key(code), "the arrows must ride the tap");
    }
    // The arrow neighbors are not arrows.
    for code in [102, 104, 107, 109] {
        assert!(!is_arrow(code), "keycode {code} is not an arrow");
    }
}

#[test]
fn the_owner_refusal_list_stays_refused() {
    // The engraved design contract: shift keys (42/54), esc (1),
    // F1-F10 (59..=68), prt sc (99), poweroff (116), delete (111),
    // tab (15), capslock (58), ctrl (29/97), fn (464), super (125),
    // alt (56/100), space (57), enter (28), backspace (14) — none
    // of them reaches the player.
    for code in [
        1, 14, 15, 28, 29, 42, 54, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 97, 99, 100,
        111, 116, 125, 464,
    ] {
        assert!(
            !is_observed_key(code),
            "keycode {code} is on the owner's refusal list — it must never ride the tap"
        );
    }
}

#[test]
fn the_filter_and_the_userspace_table_are_one_domain() {
    // The drift law, the whole 16-bit keycode space: the kernel
    // predicate and the userspace table (crate::keys) answer the
    // same verdict for every keycode — two tables, one law.
    for code in 0..=u32::from(u16::MAX) {
        let observed = is_observed_key(code);
        let rendered = crate::keys::key_for_keycode(code).is_some();
        assert_eq!(
            observed, rendered,
            "keycode {code}: the filter and the keys table disagree"
        );
    }
}

#[test]
fn the_domain_size_is_exactly_fifty() {
    // The owner's arithmetic: 26 letters + 10 digits + 10 symbols +
    // 4 arrows. Counted through the kernel predicate itself.
    let count = (0..=u32::from(u16::MAX))
        .filter(|code| is_observed_key(*code))
        .count();
    assert_eq!(count, 50, "the observation domain carries exactly 50 keys");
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
