// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

// build_tests.rs — the info/build.rs test pins (the zylaxion Pattern C
// test tree: every *.rs test file lives under the crate's test/
// directory, wired via #[path]). The module position is unchanged, so
// super::* still resolves.

use super::*;

/// Fallback contract: in a plain `cargo test` build ZENICTRA_BUILD is
/// not forwarded by build.rs, so the canonical label must equal the
/// compile-time arch+libc detection. The override path (CI builds
/// reporting the release-matrix platform id) is verified live by
/// reading `zenictra -V` on such a build.
#[test]
fn build_label_falls_back_to_detected_target_when_env_unset() {
    match option_env!("ZENICTRA_BUILD") {
        Some(_) => { /* CI/override path, verified live */ }
        None => assert_eq!(build_label(), build_string()),
    }
}

/// The detected fallback label must stay lowercase and carry the
/// dash-joined single-token `linux-<arch>-<libc>` shape the docs
/// promise, so a drift in build_target()/build_string() cannot
/// silently reshape the Build: line — and it must never double the
/// OS prefix (the `linux-linux-` regression the sibling's -V smoke
/// caught).
#[test]
fn detected_build_label_shape_is_os_arch_libc() {
    let label = build_string();
    assert!(label.contains('-'), "label must be dash-joined: {label}");
    assert!(
        !label.contains(char::is_whitespace),
        "label must be a single token: {label}"
    );
    assert_eq!(label, label.to_lowercase());
    assert_eq!(
        label.matches("linux").count(),
        1,
        "OS prefix must appear exactly once: {label}"
    );
    assert!(
        !build_target().starts_with("linux-"),
        "build_target is the arch-libc token, OS-free: {}",
        build_target()
    );
}

/// The commit hash stamp is either the canonical 7-hex shape (with an
/// optional `-dirty` suffix) or the documented "unknown" — never
/// empty, never a foreign grammar, so the `Build:` line and the sig
/// report's commit line stay machine-parseable.
#[test]
fn build_hash_shape_is_short_hex_or_unknown() {
    let h = build_hash();
    if h == "unknown" {
        return; // degraded path, documented
    }
    let (base, dirty) = match h.strip_suffix("-dirty") {
        Some(base) => (base, true),
        None => (h, false),
    };
    assert_eq!(base.len(), 7, "7-char short sha: {h}");
    assert!(
        base.bytes().all(|b| b.is_ascii_hexdigit()),
        "hex-only sha: {h}"
    );
    assert!(
        base.bytes().all(|b| !b.is_ascii_uppercase()),
        "lowercase: {h}"
    );
    let _ = dirty; // the suffix is the documented dirty marker
}

/// The build-time stamp carries the Hinnant ISO 8601 shape
/// `YYYY-MM-DD HH:MMZ` (or the documented "unknown" fallback) — the
/// same grammar the version report's `Build-time:` line renders.
#[test]
fn build_time_shape_is_iso8601_or_unknown() {
    let stamp = build_time();
    if stamp == "unknown" {
        return; // degraded path, documented
    }
    assert!(stamp.ends_with('Z'), "shape: {stamp}");
    let body = stamp.trim_end_matches('Z');
    let (date, time) = body.split_once(' ').expect("YYYY-MM-DD HH:MM split");
    let parts: Vec<&str> = date.split('-').collect();
    assert_eq!(parts.len(), 3, "YYYY-MM-DD shape: {date}");
    assert_eq!(parts[0].len(), 4, "YYYY shape: {date}");
    assert_eq!(parts[1].len(), 2, "MM shape: {date}");
    assert_eq!(parts[2].len(), 2, "DD shape: {date}");
    assert_eq!(time.matches(':').count(), 1, "HH:MM shape: {time}");
}

/// The commit-signature stamp rides the documented stamp grammar —
/// one of the seven states build/gpg.rs emits (or the documented
/// "unstamped" fallback for an out-of-tree compile). The sig ladder's
/// D5 row dispatches on this grammar, so a foreign shape would fail
/// closed there; the pin here keeps the grammar surface honest.
#[test]
fn vcs_commit_sig_rides_the_documented_grammar() {
    let stamp = vcs_commit_sig();
    const STATES: [&str; 8] = [
        "verified:",
        "wrong-key:",
        "no-key",
        "bad-signature",
        "unsigned",
        "no-vcs",
        "unavailable",
        "unstamped",
    ];
    assert!(
        STATES.iter().any(|s| stamp.starts_with(s)),
        "documented stamp states only, got: {stamp}"
    );
}
