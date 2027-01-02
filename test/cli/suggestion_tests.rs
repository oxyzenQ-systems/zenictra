// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The suggestion engine's pins (night-masterzen-1, the zylaxion
//! test shape): the Jaro family that rescues a typo'd flag behind
//! clap's own engine.

use super::{closest_long_flag_ci, jaro_ci};

#[test]
fn jaro_scores_case_insensitively_and_peaks_at_identity() {
    assert!((jaro_ci("check", "check") - 1.0).abs() < 1e-9);
    assert!((jaro_ci("CHECK", "check") - 1.0).abs() < 1e-9);
    assert!(jaro_ci("CHECK", "check") > jaro_ci("check", "verbose"));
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
    let pool = ["verbose", "help", "version"];
    assert_eq!(
        closest_long_flag_ci("verbose", &pool).as_deref(),
        Some("verbose")
    );
    assert_eq!(
        closest_long_flag_ci("VERBOSE", &pool).as_deref(),
        Some("verbose")
    );
    assert_eq!(
        closest_long_flag_ci("vrebose", &pool).as_deref(),
        Some("verbose")
    );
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
