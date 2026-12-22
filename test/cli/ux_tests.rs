// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The UX bridge's render pins (night-masterzen-1, the zylaxion test
//! shape): the bridge renders through the same capability gate as
//! every other surface (the test process runs Mono — stderr
//! captured — so these pins hold byte-for-byte in every lane: text
//! identical, only the escape bytes differ).

use super::render_via_bridge;

#[test]
fn a_caps_typo_at_subcommand_level_rescues_from_the_pool_the_user_is_in() {
    // clap's case-SENSITIVE engine is silent on `--CHECK`; the
    // bridge's case-insensitive fallback scores the FAILING
    // command's pool (setup's own flags, not the root's) and tips
    // the exact spelling.
    let rendered = render_via_bridge(&["zenictra", "setup", "--CHECK"]);
    assert!(
        rendered.contains("--check"),
        "the case-insensitive rescue must tip --check: {rendered}"
    );
}

#[test]
fn a_root_authority_flag_typed_anywhere_tips_its_exact_surface() {
    // `--HELP` at subcommand position: the authority table wins over
    // any fuzzy score — the user means the help surface, and the tip
    // names the exact top-level spelling.
    let rendered = render_via_bridge(&["zenictra", "setup", "--HELP"]);
    assert!(
        rendered.contains("zenictra --help"),
        "the help authority must tip the top-level spelling: {rendered}"
    );
}

#[test]
fn the_bare_help_word_tips_the_reference_surface() {
    // `zenictra help`: the help subcommand is disabled (the
    // single-tier law), so the word would land tip-less — the
    // one-row table gives the instinct its redirect.
    let rendered = render_via_bridge(&["zenictra", "help"]);
    assert!(
        rendered.contains("zenictra --help"),
        "the help word must tip the reference: {rendered}"
    );
}

#[test]
fn a_stranger_subcommand_gets_no_invented_tip() {
    // A word that names nothing and no authority stays tip-less —
    // suggesting a removed surface (the retired `edit` verb) or a
    // guessed word would be its own lie.
    let rendered = render_via_bridge(&["zenictra", "zigzagwhen"]);
    assert!(
        !rendered.contains("did you mean"),
        "a stranger must stay tip-less: {rendered}"
    );
    assert!(
        rendered.contains("For more information, try '--help'."),
        "every fatal path ends with exactly one canonical footer: {rendered}"
    );
}

#[test]
fn the_footer_appears_exactly_once() {
    // The bridge appends the canonical footer because clap cannot
    // (no ArgAction::Help argument exists) — appended twice, the
    // surface reads like an error dump. Exactly once is the law.
    let rendered = render_via_bridge(&["zenictra", "setup", "--CHECK"]);
    assert_eq!(
        rendered
            .matches("For more information, try '--help'.")
            .count(),
        1,
        "the footer is appended exactly once: {rendered}"
    );
}
