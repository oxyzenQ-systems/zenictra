// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The scene lane's tests, part thirteen: the typed lanes' own seat
//! (night-cafe-5's split of part three at the 600-LOC law) — the
//! keyboard form's cap law and the commit judges' verdict corpus.
//! Every test byte-identical.

use super::*;

#[test]
fn the_keyboard_form_answers_presses_under_its_cap() {
    // The form never crashes on input (the owner's law): presses
    // land under the lane's cap, the del empties whole, a stale
    // refusal clears on the next press, the arrow words land whole.
    let mut form = KbdForm::new(KbdLane::Keys);
    for ch in ['a', 'b'] {
        form.press(ch);
    }
    assert_eq!(form.buffer, "ab");
    form.press('c');
    assert_eq!(form.buffer, "abc");
    form.clear();
    assert!(form.buffer.is_empty(), "the del empties whole");
    let mut color = KbdForm::new(KbdLane::Color);
    for ch in ['#', 'a', '8', '5', '5', 'f', '7'] {
        color.press(ch);
    }
    assert_eq!(color.buffer, "#a855f7");
    color.press('f');
    assert_eq!(
        color.buffer, "#a855f7",
        "the cap holds at seven — an eighth char is the no-op the cap names"
    );
}

#[test]
fn the_commit_law_judges_the_owners_own_examples() {
    // The owner's contract, carried (night-cybercryo-2): "#ffff" is
    // a REFUSAL on the debug row ("wrong format colors" — no
    // crash), "#a1b2c3" applies realtime and saves a slot, the
    // duplicate refuses ("duplicate colors" — the owner's new law),
    // and a full palette names the slot law while the color still
    // applies.
    let purple = crate::config::Rgb::parse("#a855f7").unwrap();
    let colors = vec![purple];
    match color_commit_judge("#ffff", &colors) {
        ColorVerdict::Refuse(word) => assert_eq!(word, verdicts::WRONG_FORMAT),
        other => panic!("#ffff must refuse, not commit: {other:?}"),
    }
    match color_commit_judge("a1b2c3", &colors) {
        ColorVerdict::Refuse(word) => assert_eq!(word, verdicts::WRONG_FORMAT),
        other => panic!("a bare hex string must refuse (the # is the contract): {other:?}"),
    }
    match color_commit_judge("#a1b2c3", &colors) {
        ColorVerdict::Apply {
            color,
            push_slot,
            refusal,
        } => {
            assert_eq!(color, crate::config::Rgb::parse("#a1b2c3").unwrap());
            assert!(push_slot, "a new color saves a slot while there is room");
            assert_eq!(refusal, None, "a clean commit resolves the form");
        }
        other => panic!("#a1b2c3 must commit: {other:?}"),
    }
    // The owner's duplicate law (night-cybercryo-2): the debug row
    // says "duplicate colors" — the re-apply lane retired with the
    // del-colors verb owning the cleanup.
    match color_commit_judge("#a855f7", &colors) {
        ColorVerdict::Refuse(word) => {
            assert_eq!(word, verdicts::DUPLICATE_COLOR, "the owner's own word")
        }
        other => panic!("a saved duplicate must refuse now: {other:?}"),
    }
    // The fifty-slot law (night-cybercryo-21; ten before): a full palette still applies a NEW color
    // (realtime), and the verdict names the slot law.
    let mut full_colors = vec![purple; crate::settings::COLOR_SLOTS_MAX];
    full_colors[9] = crate::config::Rgb::parse("#010203").unwrap();
    match color_commit_judge("#010204", &full_colors) {
        ColorVerdict::Apply {
            color,
            push_slot,
            refusal,
        } => {
            assert_eq!(color, crate::config::Rgb::parse("#010204").unwrap());
            assert!(!push_slot, "the law refuses the slot past the cap");
            assert_eq!(refusal, Some(verdicts::SLOTS_FULL));
        }
        other => panic!("a full palette still applies realtime: {other:?}"),
    }
    // The name laws: the band, the all-spaces refusal, the owner's
    // own examples, the duplicate law (night-cybercryo-2: a
    // same-named session REFUSES — "duplicate name session found"),
    // and the slot ceiling.
    match session_commit_judge("   ", &[]) {
        SessionVerdict::Refuse(word) => assert_eq!(word, verdicts::NAME_BAND),
        other => panic!("an all-spaces name must refuse: {other:?}"),
    }
    let long = "x".repeat(crate::settings::SESSION_NAME_MAX + 1);
    match session_commit_judge(&long, &[]) {
        SessionVerdict::Refuse(word) => assert_eq!(word, verdicts::NAME_BAND),
        other => panic!("a 25-char name must refuse: {other:?}"),
    }
    match session_commit_judge("my pubg setup 1", &[]) {
        SessionVerdict::Save { name } => {
            assert_eq!(
                name, "my pubg setup 1",
                "the owner's own example name commits"
            )
        }
        other => panic!("'my pubg setup 1' must save: {other:?}"),
    }
    let full: Vec<crate::settings::Session> = (0..crate::settings::SESSION_SLOTS_MAX)
        .map(|i| crate::settings::Session {
            name: format!("setup {i}"),
            layout: vec![],
            theme: None,
            style: None,
            engine: None,
            opening: None,
            motion: None,
        })
        .collect();
    match session_commit_judge("my cod setup", &full) {
        SessionVerdict::Refuse(word) => assert_eq!(word, verdicts::SESSIONS_FULL),
        other => panic!("a fifty-first session must refuse: {other:?}"),
    }
    // The duplicate law: "setup 3" is taken — the owner's own word
    // refuses it (the re-save lane retired with del-session).
    match session_commit_judge("setup 3", &full) {
        SessionVerdict::Refuse(word) => {
            assert_eq!(word, verdicts::DUPLICATE_SESSION, "the owner's own word")
        }
        other => panic!("a same-named save must refuse now: {other:?}"),
    }
}
