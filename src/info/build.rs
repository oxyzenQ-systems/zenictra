// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The build-facts lane — everything the binary knows about its own
//! construction (the zelynic `info/build.rs` lineage, ported to
//! zenictra's surface): the canonical build label chain (build_target,
//! build_string, build_label), the git-sha and build-time stamps
//! build.rs injects, and the commit-signature verdict stamp.
//!
//! Every field is compile-time truth that already rode the binary —
//! assembly, not runtime probing. No new dependencies, no bloat: just
//! the facts an owner needs before trusting a downloaded binary.

/// `CARGO_PKG_VERSION` — the crate version this binary was cut from.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Dynamic build target: detects arch + libc env at compile time.
/// Returns the `<arch>-<libc>` token — "amd64-musl" (musl, static)
/// for the shipping lane, "amd64-gnu" (glibc, dynamic) for a host
/// gnu build — WITHOUT the OS prefix: [`build_string`] composes the
/// full `local-linux-amd64-musl`-shape label by joining
/// `std::env::consts::OS` in front and the local- marker around it
/// (the zelynic chain shape; keeping an OS prefix here produced the
/// double-`linux` label the sibling's smoke run caught). Both Linux
/// libcs name their arms — a musl build must self-report its libc
/// honestly — and any other env falls back to the bare arch token so
/// the function stays total on every target.
pub fn build_target() -> &'static str {
    #[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
    {
        "amd64-gnu"
    }
    #[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "musl"))]
    {
        "amd64-musl"
    }
    #[cfg(all(
        target_os = "linux",
        target_arch = "x86_64",
        not(any(target_env = "gnu", target_env = "musl"))
    ))]
    {
        "amd64"
    }
    #[cfg(all(target_os = "linux", target_arch = "aarch64", target_env = "gnu"))]
    {
        "aarch64-gnu"
    }
    #[cfg(all(target_os = "linux", target_arch = "aarch64", target_env = "musl"))]
    {
        "aarch64-musl"
    }
    #[cfg(all(
        target_os = "linux",
        target_arch = "aarch64",
        not(any(target_env = "gnu", target_env = "musl"))
    ))]
    {
        "aarch64"
    }
    #[cfg(not(any(
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "linux", target_arch = "aarch64"),
    )))]
    {
        "unknown"
    }
}

/// The detected fallback label — the local- os-arch-libc shape the
/// night-dragon-maintenance-T1 label grammar promises
/// (`local-linux-amd64-musl` style). The local- marker marks every
/// build that carried no `ZENICTRA_BUILD` env stamp: compiled on this
/// machine, not a downloaded release artifact.
fn build_string() -> String {
    format!("local-{}-{}", std::env::consts::OS, build_target())
}

/// Canonical build label for the `Build:` line of the version report —
/// the night-dragon-maintenance-T1 grammar:
///
/// - `local-pro-<shape>` — a local alias build (the alias stamps
///   ZENICTRA_BUILD itself, the local- marker already inside);
/// - `pro-<shape>` — a downloaded release artifact (release.yml stamps
///   the release-matrix platform id, prefixed pro-);
/// - `local-<os>-<arch>-<libc>` — a plain `cargo build` (no env):
///   the compile-time detection with the local- marker (see
///   [`build_string`]).
///
/// Source of truth: the `ZENICTRA_BUILD` env var forwarded at compile
/// time by build.rs — exported by CI/release scripts and the cargo
/// aliases. When unset, it falls back to the compile-time arch+libc
/// detection under the local- marker.
pub(crate) fn build_label() -> String {
    match option_env!("ZENICTRA_BUILD") {
        Some(label) if !label.is_empty() => label.to_string(),
        _ => build_string(),
    }
}

/// The git commit hash injected at build time by build.rs.
pub(crate) fn build_hash() -> &'static str {
    option_env!("GIT_HASH").unwrap_or("unknown")
}

/// The GPG commit-signature verdict build/gpg.rs stamped over the
/// commit [`build_hash`] names (night-netrunner-Z1, the zelynic
/// night-solid-defense-2 shape): `verified:<primary-fpr>` when HEAD's
/// signature verified against the pinned maintainer key in the
/// isolated keyring, or the honest degraded state (`unsigned`,
/// `no-vcs`, `wrong-key:<fpr>`, `no-key[:<fpr>]`, `bad-signature`,
/// `unavailable`). "unstamped" survives only for an out-of-tree
/// compile that bypassed build.rs — the sig ladder's D5 row and the
/// loader's attestation record fail closed on it, never a silent
/// pass.
pub(crate) fn vcs_commit_sig() -> &'static str {
    option_env!("ZENICTRA_VCS_COMMIT_SIG").unwrap_or("unstamped")
}

/// The build timestamp injected at build time by build.rs.
///
/// Computed by Howard Hinnant's civil_from_days algorithm inside
/// build.rs (night-improve-13, the zelynic NIGHT-hunt-6 lineage) —
/// `YYYY-MM-DD HH:MMZ` (ISO 8601, UTC) — so no time crate (chrono/jiff
/// and friends) is needed anywhere in the dependency tree. Falls back
/// to "unknown" only when the build script could not read the system
/// clock (pre-UNIX_EPOCH host clock).
pub(crate) fn build_time() -> &'static str {
    option_env!("ZENICTRA_BUILD_TIME").unwrap_or("unknown")
}

#[cfg(test)]
#[path = "../../test/info/build_tests.rs"]
mod tests;
