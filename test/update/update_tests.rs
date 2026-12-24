// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! night-cybergym-8 pins (the zyntralium reference contract
//! ported to zenictra's surface): the root refusal's wording, the
//! semver comparison, the tag extraction, and the
//! terminal-injection boundary the network tag dies at.

use super::*;

/// The root refusal wording is the owner-facing contract ("do not
/// use sudo for the check") — it must name the hazard (a network
/// fetch), the refusal (do not use sudo), and the fix (re-run
/// without sudo).
#[test]
fn update_check_refuses_root_with_do_not_use_sudo_tip() {
    let msg = root_refusal(true).expect("euid 0 must be refused");
    assert!(
        msg.contains("do not use sudo"),
        "refusal must carry the do-not-use-sudo verdict, got: {msg}"
    );
    assert!(
        msg.contains("network fetch"),
        "refusal must say why: network fetch as root, got: {msg}"
    );
    assert!(
        msg.contains("tip: re-run without sudo"),
        "refusal must carry the actionable tip, got: {msg}"
    );
}

/// The inverse contract: a normal user invocation passes the guard
/// untouched (None means proceed to the network fetch).
#[test]
fn update_check_allows_non_root() {
    assert!(
        root_refusal(false).is_none(),
        "non-root must pass the guard"
    );
}

#[test]
fn extracts_tag_name() {
    assert_eq!(
        extract_tag_name(r#"{"tag_name":"v2.6.0"}"#),
        Some("v2.6.0".to_string())
    );
}

/// The release tag is an untrusted network string (curl inherits
/// the user's proxy environment; the threat model includes a
/// MITM'd or compromised proxy response even over TLS). The
/// check_update pipeline must print it through
/// sanitize_release_tag: OSC 52 clipboard rewrites, ANSI
/// corruption, forged output lines, and the bidi direction-flips
/// all die at the boundary.
#[test]
fn release_tag_from_network_is_sanitized_before_printing() {
    // Forged response: the "tag" carries an OSC 52 clipboard-write
    // payload and a newline-forged verdict line. The body embeds
    // REAL control bytes — extract_tag_name is a substring parser,
    // it passes whatever sits between the quotes straight through.
    let forged = "{\"tag_name\":\"\u{1b}]52;p;SGVsbG8=\u{7}\nv99.0.0\"}";
    let raw = extract_tag_name(forged).expect("forged tag extracts");
    assert!(
        raw.chars().any(|c| c.is_control()),
        "precondition: the raw forged tag carries control chars"
    );
    assert_eq!(
        sanitize_release_tag(&raw),
        "?]52;p;SGVsbG8=??v99.0.0",
        "ESC, BEL, and the newline all die at the boundary (one ? each)"
    );
}

/// The Trojan-Source class (the reference's night-hunt-40
/// extension): the Unicode bidi formatting family that
/// `char::is_control` does NOT see — the embedding/override
/// family U+202A..=U+202E and the isolate family U+2066..=U+2069.
/// An RLO in the tag flips every following character's display
/// direction in the owner's terminal; the boundary catches it.
#[test]
fn bidi_formatting_characters_die_at_the_boundary() {
    let rlo = "v1\u{202E}0.0";
    assert_eq!(sanitize_release_tag(rlo), "v1?0.0", "RLO dies");
    let lri = "v1\u{2066}0.0";
    assert_eq!(sanitize_release_tag(lri), "v1?0.0", "LRI dies");
    // Clean tags ride through unchanged (the fast path).
    assert_eq!(sanitize_release_tag("v1.2.3"), "v1.2.3");
}

#[test]
fn compares_versions() {
    assert_eq!(compare_versions("2.6.0", "v2.6.0"), UpdateStatus::UpToDate);
    assert_eq!(
        compare_versions("2.5.0", "v2.6.0"),
        UpdateStatus::UpdateAvailable
    );
    assert_eq!(
        compare_versions("2.7.0", "v2.6.0"),
        UpdateStatus::CurrentIsNewer
    );
    assert_eq!(
        compare_versions("2.8.0", "v2.7.0"),
        UpdateStatus::CurrentIsNewer
    );
}

/// The prerelease shape the crate itself ships (1.1.0-alpha.1):
/// the stable core parses and compares; a prerelease never fails
/// the comparison into a false verdict. The reference contract
/// strips the prerelease (both sides compare on the stable core —
/// the port keeps the reference's exact behavior), and the SHIPPED
/// case pins the real world: an alpha build against the latest
/// stable release reads "current is newer".
#[test]
fn prerelease_versions_compare_on_the_stable_core() {
    assert_eq!(
        compare_versions("1.1.0-alpha.1", "v1.1.0-alpha.1"),
        UpdateStatus::UpToDate
    );
    assert_eq!(
        compare_versions("1.1.0-alpha.1", "v1.1.0"),
        UpdateStatus::UpToDate
    );
    assert_eq!(
        compare_versions("1.1.0-alpha.1", "v1.0.1"),
        UpdateStatus::CurrentIsNewer
    );
}

/// The throttle countdown wording: the last minute reads "under a
/// minute", everything above reads whole minutes — the frozen
/// "60 minute(s)" div bug the reference fixed must not return.
#[test]
fn throttle_window_words_the_last_minute_honestly() {
    assert_eq!(throttle_window(59), "under a minute");
    assert_eq!(throttle_window(1), "under a minute");
    assert_eq!(throttle_window(60), "1 minute(s)");
    assert_eq!(throttle_window(3300), "55 minute(s)");
}

/// The report field shape (the family column contract):
/// `  Label:<pad> value` — the same bytes zyntralium prints, so
/// the two siblings' reports align column for column.
#[test]
fn report_fields_carry_the_family_column_shape() {
    assert_eq!(
        field("Current:", "v1.1.0-alpha.1"),
        "  Current:    v1.1.0-alpha.1"
    );
    assert_eq!(
        field("Source:", "https://github.com/oxyzenQ-systems/zenictra"),
        "  Source:     https://github.com/oxyzenQ-systems/zenictra"
    );
}
