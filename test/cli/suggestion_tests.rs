// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The suggestion engine's pins (night-masterzen-1, the zylaxion
//! test shape): the edit-distance family that rescues a typo'd
//! `setup --emit` value, and the Jaro family that rescues a typo'd
//! flag behind clap's own engine.

use super::{closest_long_flag_ci, closest_value_match, jaro_ci};

#[test]
fn exact_values_match_despite_case_and_space_drift() {
    // The vocabulary's own spellings are authoritative — the tip
    // quotes the exact name the flag accepts — but a case or space
    // drift on the input still scores.
    assert_eq!(
        closest_value_match("systemd", &["udev", "systemd", "all"]).as_deref(),
        Some("systemd")
    );
    assert_eq!(
        closest_value_match("  UDEV  ", &["udev", "systemd", "all"]).as_deref(),
        Some("udev")
    );
}

#[test]
fn near_typos_rescue_within_distance_two() {
    // One edit (substitution), one transposition (= two plain
    // edits), and one deletion all rescue; distance 3 does not —
    // suggesting an unrelated value would be its own lie.
    assert_eq!(
        closest_value_match("sustemd", &["udev", "systemd", "all"]).as_deref(),
        Some("systemd")
    );
    assert_eq!(
        closest_value_match("al", &["udev", "systemd", "all"]).as_deref(),
        Some("all")
    );
    assert_eq!(
        closest_value_match("zzzzz", &["udev", "systemd", "all"]),
        None
    );
    assert_eq!(closest_value_match("", &["udev"]), None);
}

#[test]
fn ties_resolve_to_the_first_candidate() {
    // Deterministic given a stable candidate order: the FIRST
    // candidate at the best distance wins (two candidates, each one
    // edit away — the first in the slice is the tip).
    assert_eq!(
        closest_value_match("atx", &["attx", "atx3"]).as_deref(),
        Some("attx")
    );
}

#[test]
fn jaro_scores_case_insensitively_and_peaks_at_identity() {
    assert!((jaro_ci("check", "check") - 1.0).abs() < 1e-9);
    assert!((jaro_ci("CHECK", "check") - 1.0).abs() < 1e-9);
    assert!(jaro_ci("CHECK", "check") > jaro_ci("check", "emit"));
    assert_eq!(jaro_ci("", "check"), 0.0);
    assert!((jaro_ci("", "") - 1.0).abs() < 1e-9);
}

#[test]
fn the_flag_rescue_holds_claps_confidence_bar() {
    // The engine mirrors clap's own bar (> 0.7) so the fallback can
    // never suggest a flag clap would have rejected for the same
    // lowercase input: identical names clear it, distant names do
    // not. A case-variant typo of a known flag clears it too — the
    // rescue is for a typo'd INTENT, and the case drift must not
    // hide the intent.
    let pool = ["check", "emit", "json", "help", "version"];
    assert_eq!(
        closest_long_flag_ci("check", &pool).as_deref(),
        Some("check")
    );
    assert_eq!(
        closest_long_flag_ci("CHECK", &pool).as_deref(),
        Some("check")
    );
    assert_eq!(closest_long_flag_ci("emti", &pool).as_deref(), Some("emit"));
    assert_eq!(closest_long_flag_ci("zzzzzz", &pool), None);
    assert_eq!(closest_long_flag_ci("", &pool), None);
}

#[test]
fn equal_confidence_ties_break_late_like_clap() {
    // The LAST candidate at the best confidence wins — mirroring
    // clap's ascending-sort-then-pop tie-break, so the lowercase
    // twin of a rescued typo suggests the same flag clap would have.
    let pool = ["jason", "jsonn"];
    assert_eq!(
        closest_long_flag_ci("json", &pool).as_deref(),
        Some("jsonn")
    );
}
