// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

// Tests for the evdev keycode table — the 50-key domain
// (src/keys/mod.rs), night-cybergym-3.

use super::*;

#[test]
fn the_letter_rows_render_the_evdev_layout() {
    let cases = [
        (16u32, Key::Char('q')),
        (17, Key::Char('w')),
        (25, Key::Char('p')),
        (30, Key::Char('a')),
        (38, Key::Char('l')),
        (44, Key::Char('z')),
        (50, Key::Char('m')),
    ];
    for (code, key) in cases {
        assert_eq!(
            key_for_keycode(code),
            Some(key),
            "keycode {code} must render {key}"
        );
    }
}

#[test]
fn the_digit_and_symbol_islands_render_the_evdev_layout() {
    let cases = [
        (2u32, Key::Char('1')),
        (11, Key::Char('0')),
        (12, Key::Char('-')),
        (13, Key::Char('=')),
        (26, Key::Char('[')),
        (27, Key::Char(']')),
        (39, Key::Char(';')),
        (40, Key::Char('\'')),
        (43, Key::Char('\\')),
        (51, Key::Char(',')),
        (52, Key::Char('.')),
        (53, Key::Char('/')),
    ];
    for (code, key) in cases {
        assert_eq!(
            key_for_keycode(code),
            Some(key),
            "keycode {code} must render {key}"
        );
    }
}

#[test]
fn the_arrows_are_first_class_keys() {
    // night-cybergym-3, the owner's law: the four arrows are their
    // own keys (103/105/106/108) — first-class members of the
    // 50-key domain, bindable like any letter (the default pad
    // since night-cybermaster-7 spends a, b, c, d instead; an arrow
    // bubble is one retarget away).
    let cases = [
        (103u32, Key::Arrow(Arrow::Up)),
        (105, Key::Arrow(Arrow::Left)),
        (106, Key::Arrow(Arrow::Right)),
        (108, Key::Arrow(Arrow::Down)),
    ];
    for (code, key) in cases {
        assert_eq!(
            key_for_keycode(code),
            Some(key),
            "keycode {code} must render {key}"
        );
    }
    assert_eq!(Arrow::Up.keycode(), 103);
    assert_eq!(Arrow::Down.keycode(), 108);
    assert_eq!(Arrow::Left.keycode(), 105);
    assert_eq!(Arrow::Right.keycode(), 106);
}

#[test]
fn non_domain_keys_answer_none() {
    // The owner's refusal list, engraved: shift (42/54), enter (28),
    // space (57), capslock (58), F1 (59), the function row beyond,
    // delete (111), tab (15), ctrl (29), alt (56/100), and the rest.
    for code in [
        1u32, 15, 28, 29, 41, 42, 54, 55, 56, 57, 58, 59, 60, 68, 87, 96, 99, 100, 111, 183,
    ] {
        assert_eq!(
            key_for_keycode(code),
            None,
            "keycode {code} is outside the 50-key domain"
        );
    }
}

#[test]
fn f1_left_the_domain_with_the_terminal_edit_lane() {
    // night-masterclass-5: the edit mode left the keyboard (its
    // lanes are the overlay's own now — the verb that once rode
    // SIGUSR2 retired with night-masterzen-1), so F1 (59) is just
    // another non-domain key again — the table answers None and the
    // filter never admits it (the filter-side pin rides the filter
    // tests; this file stays crate-pure — the spike bin compiles it
    // too).
    assert_eq!(key_for_keycode(59), None, "F1 renders no key");
}

#[test]
fn the_domain_is_exactly_fifty_keys() {
    // The owner's 50-bubble ceiling IS the domain size — every
    // bubble owns its own key with none left over (the
    // MAX_BUBBLES-equality pin rides the config tests).
    let domain = domain();
    assert_eq!(domain.len(), 50, "the domain carries exactly 50 keys");
    assert_eq!(DOMAIN_SIZE, 50);
    // No duplicates in the domain walk.
    let mut seen = std::collections::BTreeSet::new();
    for key in &domain {
        assert!(seen.insert(*key), "{key} rides the domain twice");
    }
}

#[test]
fn the_domain_walk_is_letters_then_digits_then_symbols_then_arrows() {
    // The add lane's bind order: the 26 letters first (the owner's
    // first instinct), the ten digits, the ten no-shift symbols, the
    // four arrows last.
    let domain = domain();
    assert_eq!(domain[0], Key::Char('a'));
    assert_eq!(domain[25], Key::Char('z'));
    assert_eq!(domain[26], Key::Char('1'));
    assert_eq!(domain[35], Key::Char('0'));
    assert_eq!(domain[36], Key::Char('-'));
    assert_eq!(domain[45], Key::Char('/'));
    assert_eq!(domain[46], Key::Arrow(Arrow::Up));
    assert_eq!(domain[49], Key::Arrow(Arrow::Right));
}

#[test]
fn the_keycode_round_trip_covers_the_whole_domain() {
    // Key::keycode and key_for_keycode are inverses over the whole
    // domain — the ABI contract the ring record and the injector
    // share.
    for key in domain() {
        let code = key.keycode();
        assert_ne!(code, 0, "{key} carries no keycode");
        assert_eq!(
            key_for_keycode(code),
            Some(key),
            "the round trip lost {key} at keycode {code}"
        );
    }
}

#[test]
fn key_parse_accepts_the_domain_and_refuses_the_rest() {
    // The file spelling: one character or one arrow word, uppercase
    // normalized by the caller (the config's own law).
    for key in domain() {
        let spelling = key.file_spelling();
        assert_eq!(
            Key::parse(&spelling),
            Ok(key),
            "the spelling {spelling} must parse back to {key}"
        );
    }
    // The refusals, engraved: the not-supported list and the
    // nonsense spellings.
    for text in [
        "",
        "ab",
        "A",
        "!",
        "shift",
        "esc",
        "f1",
        "tab",
        "space",
        "enter",
        "backspace",
        "ctrl",
        "alt",
        "UP",
        "Left",
        "north",
    ] {
        assert!(
            Key::parse(text).is_err(),
            "`{text}` must be refused — it is not a domain key"
        );
    }
}

#[test]
fn key_for_char_pins_the_domain_memberships() {
    for c in 'a'..='z' {
        assert_eq!(key_for_char(c), Some(Key::Char(c)), "{c} is a letter");
    }
    for c in "1234567890".chars().chain(SYMBOLS.iter().copied()) {
        assert_eq!(key_for_char(c), Some(Key::Char(c)), "{c} is in the domain");
    }
    for c in ['A', 'Z', '!', ' ', '_', '~'] {
        assert_eq!(key_for_char(c), None, "{c} is not a domain character");
    }
}

#[test]
fn the_display_is_the_file_spelling() {
    // The player's honest messages print the key the way the file
    // spells it.
    assert_eq!(Key::Char('a').to_string(), "a");
    assert_eq!(Key::Char('-').to_string(), "-");
    assert_eq!(Key::Arrow(Arrow::Left).to_string(), "left");
    assert_eq!(Arrow::Up.to_string(), "up");
}
