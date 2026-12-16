// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The commit-sha chain (night-dragon-maintenance-T1, the sibling
//! zejtron lineage, ported to zenictra's build lane): the three-step
//! commit-sha resolution so a registry install never reports a bare
//! "unknown", plus the dirty-tree verdict that keeps a dirty work
//! tree from presenting itself as the clean commit
//! (night-depth-hardening-1).
//!
//! The chain, first hit wins — see the step each lane serves:
//!   1. `git rev-parse --short=7 HEAD` — local/git checkouts;
//!   2. `GITHUB_SHA` env — CI environments (full 40-hex sha,
//!      normalized to the same 7-char short shape);
//!   3. `.cargo_vcs_info.json` — registry tarball builds (`cargo
//!      install zenictra`): cargo materializes this file beside the
//!      manifest when it packs the crate, carrying the sha of the
//!      commit the release was cut from, so builds without a `.git`
//!      directory still recover the real commit.
//!
//! One normalizer keeps the three sources in one canonical lowercase
//! 7-char shape, and "unknown" survives only when all three steps
//! fail (a tarball built from a non-git source, unreachable in the
//! shipping pipeline).

use std::process::Command;

/// First step of the commit-sha chain: `git rev-parse --short=7 HEAD`
/// from the repo root. Returns `None` when git is absent, fails
/// (no `.git` — a registry extract), or answers something other than
/// usable hex.
pub(super) fn git_short_sha() -> Option<String> {
    let output = Command::new("git")
        .args(["rev-parse", "--short=7", "HEAD"])
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let stdout = String::from_utf8(output.stdout).ok()?;
    normalize_short_sha(&stdout)
}

/// Second step of the commit-sha chain: a full sha from the CI env
/// (`GITHUB_SHA`), normalized to the same 7-char short shape.
pub(super) fn env_short_sha(var: &str) -> Option<String> {
    normalize_short_sha(&std::env::var(var).ok()?)
}

/// Parses the `sha1` field out of a `.cargo_vcs_info.json` document.
/// Pure string extraction — build.rs stays dependency-free (std
/// only), so there is no JSON crate here. The document shape is
/// stable: `{"git":{"sha1":"<40 hex>","dirty":bool},"path_in_vcs":""}`
/// (field order is not guaranteed, so the parse anchors on the
/// `"sha1"` key, not on byte offsets).
fn parse_vcs_sha_json(text: &str) -> Option<String> {
    let key = "\"sha1\"";
    let key_at = text.find(key)?;
    let after_key = &text[key_at + key.len()..];
    let colon_at = after_key.find(':')?;
    let value = after_key[colon_at + 1..].trim_start();
    let value = value.strip_prefix('"')?;
    let end = value.find('"')?;
    normalize_short_sha(&value[..end])
}

/// Third step of the commit-sha chain: read `.cargo_vcs_info.json`
/// from the package root (cargo materializes the file beside the
/// manifest when it packs the crate). Returns `None` when the file is
/// missing (ordinary dev builds — the normal case) or unusable.
pub(super) fn packaged_vcs_sha() -> Option<String> {
    let manifest_dir =
        std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(manifest_dir.join(".cargo_vcs_info.json")).ok()?;
    parse_vcs_sha_json(&text)
}

/// The git-checkout dirty verdict (night-depth-hardening-1):
/// `git status --porcelain` output is non-empty when any tracked file
/// differs from HEAD or any untracked file is present — build outputs
/// live in .gitignore'd paths, so a normal build tree stays clean.
/// `None` when git is absent or fails — the packaged lane answers
/// instead.
pub(super) fn git_tree_dirty() -> Option<bool> {
    let output = Command::new("git")
        .args(["status", "--porcelain"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    Some(!output.stdout.is_empty())
}

/// Third step's dirty twin (night-depth-hardening-1): extracts the
/// `"dirty"` flag out of a `.cargo_vcs_info.json` document with the
/// same pure-string law as [`parse_vcs_sha_json`] (anchor on the key,
/// no JSON crate). `None` when the flag is absent — clean publishes
/// omit it.
pub(super) fn packaged_vcs_dirty() -> Option<bool> {
    let manifest_dir =
        std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(manifest_dir.join(".cargo_vcs_info.json")).ok()?;
    parse_vcs_dirty_json(&text)
}

/// Parses the `"dirty"` boolean out of a `.cargo_vcs_info.json`
/// document. Pure string extraction — the value must be the literal
/// `true` or `false` token right after the key's colon; anything else
/// falls through as absent.
fn parse_vcs_dirty_json(text: &str) -> Option<bool> {
    let key = "\"dirty\"";
    let key_at = text.find(key)?;
    let after_key = &text[key_at + key.len()..];
    let colon_at = after_key.find(':')?;
    let value = after_key[colon_at + 1..].trim_start();
    if value.starts_with("true") {
        Some(true)
    } else if value.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

/// Shared chain normalizer: a sha is usable when it is 7..=40 ASCII
/// hex characters; the short form is the first 7, lowercased — one
/// canonical shape across all three chain sources. Rejects everything
/// else (`HEAD`, empty, truncated, non-hex noise).
pub(super) fn normalize_short_sha(s: &str) -> Option<String> {
    let n = s.trim();
    let len = n.len();
    if !(7..=40).contains(&len) || !n.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let short: String = n.chars().take(7).collect();
    Some(short.to_ascii_lowercase())
}

// The build script's own test suite is NOT executed by `cargo test`
// (cargo never runs build-script tests) — it is a standing contract
// verified standalone via:
//   rustc --edition 2024 --test build.rs -o /tmp/zenictra-build-test
//     && /tmp/zenictra-build-test
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vcs_sha_json_parses_the_canonical_document() {
        // Byte-for-byte the shape cargo writes when it packs a crate
        // from a dirty tree (the `dirty` flag rides along).
        let doc = r#"{"git":{"sha1":"a1adb97b91fbb32bd5f22bd85b8dbf2870ea53c1","dirty":true},"path_in_vcs":""}"#;
        assert_eq!(parse_vcs_sha_json(doc).as_deref(), Some("a1adb97"));
    }

    #[test]
    fn vcs_sha_json_tolerates_field_order_and_dirty_absence() {
        // Clean publishes omit `dirty`; key order is not contractual.
        // Uppercase hex exercises the shared lowercasing too.
        let doc = r#"{"path_in_vcs":"","git":{"dirty":false,"sha1":"A1ADB97B91FBB32BD5F22BD85B8DBF2870EA53C1"}}"#;
        assert_eq!(parse_vcs_sha_json(doc).as_deref(), Some("a1adb97"));
    }

    #[test]
    fn vcs_dirty_json_parses_both_polarities() {
        // Byte-for-byte the two shapes cargo writes: a dirty pack and a
        // clean publish, with the key order flipped between them.
        let dirty = r#"{"git":{"sha1":"a1adb97b91fbb32bd5f22bd85b8dbf2870ea53c1","dirty":true},"path_in_vcs":""}"#;
        assert_eq!(parse_vcs_dirty_json(dirty), Some(true));
        let clean = r#"{"path_in_vcs":"","git":{"dirty":false,"sha1":"a1adb97b91fbb32bd5f22bd85b8dbf2870ea53c1"}}"#;
        assert_eq!(parse_vcs_dirty_json(clean), Some(false));
    }

    #[test]
    fn vcs_dirty_json_falls_through_on_absent_or_garbled_flag() {
        // No `dirty` key at all, a null flag, and a garbled value all
        // answer None — the caller treats them as "not dirty" via the
        // `unwrap_or(false)` law, and a hex-only document can never
        // collide with the `"dirty"` key anchor.
        for doc in [
            "",
            "{}",
            r#"{"git":{"sha1":"a1adb97b91fbb32bd5f22bd85b8dbf2870ea53c1"}}"#,
            r#"{"git":{"dirty":null,"sha1":"a1adb97b91fbb32bd5f22bd85b8dbf2870ea53c1"}}"#,
            r#"{"git":{"dirty":"true","sha1":"a1adb97b91fbb32bd5f22bd85b8dbf2870ea53c1"}}"#,
        ] {
            assert!(
                parse_vcs_dirty_json(doc).is_none(),
                "expected absence for: {doc}"
            );
        }
    }

    #[test]
    fn vcs_sha_json_rejects_unusable_payloads() {
        // The empty document, a missing sha1 key, a truncated sha, and
        // non-hex noise all fall through — the chain's next source (or
        // the "unknown" verdict) answers instead of a garbage stamp.
        for doc in [
            "",
            "{}",
            r#"{"git":{"sha":"a1adb97b91fbb32bd5f22bd85b8dbf2870ea53c1"}}"#,
            r#"{"git":{"sha1":"short"}}"#,
            r#"{"git":{"sha1":"zzzzzzzz91fbb32bd5f22bd85b8dbf2870ea53c1"}}"#,
        ] {
            assert!(
                parse_vcs_sha_json(doc).is_none(),
                "expected rejection for: {doc}"
            );
        }
    }

    #[test]
    fn normalize_short_sha_accepts_the_whole_hex_band() {
        // The 7-char floor, a mid-band 40-hex full sha, uppercase
        // input lowercased, and surrounding whitespace trimmed.
        assert_eq!(normalize_short_sha("a1adb97").as_deref(), Some("a1adb97"));
        assert_eq!(
            normalize_short_sha("A1ADB97B91FBB32BD5F22BD85B8DBF2870EA53C1").as_deref(),
            Some("a1adb97")
        );
        assert_eq!(
            normalize_short_sha("  a1adb97b91fbb32bd5f22bd85b8dbf2870ea53c1\n").as_deref(),
            Some("a1adb97")
        );
    }

    #[test]
    fn normalize_short_sha_rejects_out_of_band_shapes() {
        // Below the 7-char floor, above the 40-hex ceiling, the
        // detached-submodule literal `HEAD`, and hex-adjacent noise.
        for candidate in [
            "",
            "a1adb9",
            "HEAD",
            "a1adb97b91fbb32bd5f22bd85b8dbf2870ea53c1ff",
        ] {
            assert!(
                normalize_short_sha(candidate).is_none(),
                "expected rejection for: {candidate}"
            );
        }
    }
}
