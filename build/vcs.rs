// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The commit-sha chain (night-dragon-maintenance-T1, the sibling
//! zejtron lineage, ported to zenictra's build lane; recomposed by
//! night-cyberblade-1): the commit-sha resolution so a registry
//! install never reports a bare "unknown", plus the dirty-tree
//! verdict that keeps a dirty work tree from presenting itself as
//! the clean commit (night-depth-hardening-1).
//!
//! The chain, first hit wins — see the step each lane serves:
//!   1. `git rev-parse --short=7 HEAD` — local/git checkouts, under
//!      the repo-root law below (the git CLI reads this repository's
//!      sha256 object format fine; only cargo's libgit2 lane
//!      cannot);
//!   2. `.cargo_vcs_info.json` — the native registry-tarball lane:
//!      cargo materializes the file beside the manifest when it
//!      packs a crate from a checkout its libgit2 can open, so a
//!      build without a `.git` directory still recovers the commit.
//!      Dead on this repository today: the object format is sha256,
//!      which cargo's libgit2 discovery cannot open, so the file is
//!      never written — the published v1.0.0 tarball rode crates.io
//!      with no vcs document at all, the live finding that spawned
//!      night-cyberblade-1. Kept intact: a checkout migrated to
//!      sha1 revives the step untouched;
//!   3. `assets/release-commit.txt` — the authored registry lane
//!      (night-cyberblade-1): the publish lane writes the exact
//!      release commit id into the file before `cargo package`
//!      (scripts/gates/check-package-vcs.py --write — the name
//!      cannot be `.cargo_vcs_info.json`, cargo reserves it), the
//!      manifest's include allowlist carries it into the tarball
//!      (verified live: cargo's git-blind sha256 walk packages an
//!      include-listed file even when gitignored), and a registry
//!      extract — no `.git`, no vcs document — reads it here.
//!
//! The retired lane: the `GITHUB_SHA` env step (the ported chain's
//! second step) is gone. Ambient CI identity is not package
//! provenance — a third-party runner that installs zenictra from the
//! registry inside its own workflow carries THAT project's commit
//! in the env, and the stamp would name a foreign sha. This repo's
//! own CI lanes always build from git checkouts, where the first
//! step answers anyway and the env step never decided anything;
//! what it could still decide, it decided wrong.
//!
//! The repo-root law (found live in the registry-lane simulation):
//! git's discovery walks UP from the working directory, so a bare
//! `git rev-parse HEAD` from a registry extract
//! (~/.cargo/registry/src/...) answers whatever repository first
//! encloses it — the dotfiles-managed home is the standing example —
//! and would stamp a foreign commit (and its dirt) over the real
//! provenance chain. Both git probes therefore ask for the
//! discovered repo's root first and treat anything that is not
//! exactly the package root (the package root IS the repo root,
//! build.rs's documented convention) as "no git here": the chain
//! falls to its registry steps, and build/gpg.rs's signature
//! classifier answers its honest no-vcs state instead of naming a
//! foreign HEAD.
//!
//! One normalizer keeps the sources in one canonical lowercase
//! 7-char shape, and the fallback survives only when every step
//! fails: a registry extract answers "unavailable (registry
//! package)" by name (night-critical-estate-20), a git-less source
//! checkout answers the plain "unknown" it always carried.
use std::process::Command;

/// The repo-root law's probe (night-cyberblade-1): `git rev-parse
/// --show-toplevel` answers the repository discovery's root for this
/// working directory, and the law accepts the answer only when it is
/// exactly the package root — the package root IS the repo root (the
/// documented convention the rerun wiring already assumes). Any other
/// root (the enclosing-dotfiles-home shape a registry extract can
/// build inside) means "no git here": the chain's registry steps
/// answer instead of a foreign sha, and gpg.rs's classifier answers
/// its no-vcs state. Also `false` when git is absent or discovery
/// fails — a missing answer is a missing answer, never a guess.
pub(super) fn git_toplevel_is_package_root() -> bool {
    let Ok(manifest_dir) = std::env::var("CARGO_MANIFEST_DIR") else {
        return false;
    };
    let manifest_dir = std::path::PathBuf::from(manifest_dir);
    let Ok(out) = Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
        .output()
    else {
        return false;
    };
    if !out.status.success() {
        return false;
    }
    let Ok(toplevel) = String::from_utf8(out.stdout) else {
        return false;
    };
    let canonical =
        |path: &std::path::Path| std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    canonical(std::path::Path::new(toplevel.trim())) == canonical(&manifest_dir)
}

/// First step of the commit-sha chain: `git rev-parse --short=7 HEAD`
/// from the repo root — under the repo-root law, so a repository that
/// merely encloses the package directory (a dotfiles home around a
/// registry extract) cannot answer for this package. Returns `None`
/// when git is absent, fails, answers a foreign root, or says
/// something other than usable hex.
pub(super) fn git_short_sha() -> Option<String> {
    if !git_toplevel_is_package_root() {
        return None;
    }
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
/// Under the repo-root law (night-cyberblade-1): a repository that
/// merely encloses the package directory cannot donate its dirt
/// either. `None` when git is absent, fails, or answers a foreign
/// root — the packaged lane answers instead.
pub(super) fn git_tree_dirty() -> Option<bool> {
    if !git_toplevel_is_package_root() {
        return None;
    }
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

/// Fourth step of the commit-sha chain (night-cyberblade-1): read
/// the authored `assets/release-commit.txt` from the package root.
/// The file is written by the publish lane's provenance step
/// (scripts/gates/check-package-vcs.py --write) because this
/// repository's sha256 object format blocks cargo's native
/// `.cargo_vcs_info.json` embedding — libgit2 cannot open the repo,
/// and the reserved name cannot be authored by hand — so the lane
/// carries the release commit id on the one surface cargo will
/// package: a plainly-named, include-listed, gitignored file. The
/// document is the bare commit id and nothing else: the whole
/// trimmed text must be one usable hex token, so a two-line note or
/// a stale comment answers `None` instead of a garbage stamp.
/// Returns `None` when the file is missing — every dev checkout,
/// where the git lane answered first anyway.
pub(super) fn authored_release_sha() -> Option<String> {
    let manifest_dir =
        std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(manifest_dir.join("assets/release-commit.txt")).ok()?;
    normalize_short_sha(text.trim())
}

/// Shared chain normalizer: a sha is usable when it is 7..=64 ASCII
/// hex characters — 40 hex is a sha1 object id, 64 hex is this
/// repository's sha256 object id (the authored release-commit file
/// carries full ids of either shape); the short form is the first 7,
/// lowercased — one canonical shape across all the chain sources.
/// Rejects everything else (`HEAD`, empty, truncated, non-hex noise).
pub(super) fn normalize_short_sha(s: &str) -> Option<String> {
    let n = s.trim();
    let len = n.len();
    if !(7..=64).contains(&len) || !n.bytes().all(|b| b.is_ascii_hexdigit()) {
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
        // The 64-hex ceiling — a full sha256 object id, the shape this
        // repository's commits and the authored carrier actually
        // carry (night-cyberblade-1's band widening).
        assert_eq!(
            normalize_short_sha("ED75CA61F1F05DA8788C0C04CD81094294707AEFF173D800ACB4369D38AAC5C3")
                .as_deref(),
            Some("ed75ca6")
        );
    }

    #[test]
    fn authored_commit_document_parses_the_bare_id_only() {
        // The lane's write shape: one full sha256 commit id with a
        // trailing newline — trimmed to the one token it is.
        assert_eq!(
            normalize_short_sha(
                "ed75ca61f1f05da8788c0c04cd81094294707aeff173d800acb4369d38aac5c3\n"
            )
            .as_deref(),
            Some("ed75ca6")
        );
        // A document carrying anything past the one token — a note,
        // a comment, a second line — is refused whole, never
        // partially parsed into a garbage stamp.
        assert_eq!(
            normalize_short_sha(
                "ed75ca61f1f05da8788c0c04cd81094294707aeff173d800acb4369d38aac5c3\n# a note\n"
            ),
            None
        );
        // An empty authored file answers nothing.
        assert_eq!(normalize_short_sha("\n"), None);
    }

    #[test]
    fn normalize_short_sha_rejects_out_of_band_shapes() {
        // Below the 7-char floor, above the 64-hex ceiling, the
        // detached-submodule literal `HEAD`, and hex-adjacent noise.
        for candidate in [
            "",
            "a1adb9",
            "HEAD",
            "a1adb97b91fbb32bd5f22bd85b8dbf2870ea53c1fffffffffffffffffffffffff",
        ] {
            assert!(
                normalize_short_sha(candidate).is_none(),
                "expected rejection for: {candidate}"
            );
        }
    }
}
