// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The build-facts lane — everything the binary knows about its own
//! construction (the zelynic `info/build.rs` lineage, ported to
//! zenictra's surface): the canonical build label chain (build_target,
//! build_string, build_label) and the git-sha, build-time, toolchain
//! and profile stamps build.rs injects.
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
pub(crate) fn build_string() -> String {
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

/// The rustc that compiled this binary (night-cybergym-13, the
/// zyntralium doctor parity), stamped by build.rs from the `RUSTC`
/// env cargo itself drives — "rustc 1.101.0 (4fe83d837 2026-12-22)"
/// shape, or "unknown" only when the compiler could not answer
/// `--version` (which cannot produce a binary either).
pub(crate) fn rustc_version() -> &'static str {
    option_env!("ZENICTRA_RUSTC_VERSION").unwrap_or("unknown")
}

/// The cargo profile mode this binary was built through
/// (night-cybergym-13): "release" or "debug", stamped by build.rs
/// from cargo's own PROFILE env — compile-time truth, never a runtime
/// guess. The "unknown" fallback only guards a build without
/// build.rs stamping (which fails anyway).
pub(crate) fn profile_mode() -> &'static str {
    option_env!("ZENICTRA_PROFILE").unwrap_or("unknown")
}

/// The actual optimization level cargo used (night-cybergym-13):
/// "3" for the shipping release contract, "0" for development
/// builds. Stamped by build.rs from cargo's OPT_LEVEL env — the real
/// number, so a RUSTFLAGS override shows up honestly.
pub(crate) fn opt_level() -> &'static str {
    option_env!("ZENICTRA_OPT_LEVEL").unwrap_or("?")
}

/// The [profile.release] contract as ONE composed literal
/// (night-cybergym-13, the sibling's release_profile_consts law):
/// the four facts cargo exposes no env for, read off Cargo.toml's
/// pinned section and drift-guarded by the
/// `release_profile_consts_pin_the_manifest_contract` test in the
/// build test family — if the manifest changes, the test fails
/// before the doctor can report a stale contract. Rendered only for
/// release builds; a debug build must not claim the release
/// contract (see [`profile_line`]).
const RELEASE_PROFILE_CONTRACT: &str = "lto=fat, codegen-units=1, panic=unwind, strip=yes";

/// The one-line profile verdict for the doctor's BUILD block
/// (night-cybergym-13, the sibling's profile_line law). Release
/// builds state the full contract — mode, the actual opt-level
/// cargo used, then the pinned optimization facts. Every other mode
/// (debug, unknown) states what it is WITHOUT claiming the release
/// contract: a development build reporting "lto=fat" would be the
/// exact provenance lie the claims discipline (QA.md) forbids.
pub(crate) fn profile_line() -> String {
    match profile_mode() {
        "release" => format!(
            "release, opt-level={}, {RELEASE_PROFILE_CONTRACT}",
            opt_level()
        ),
        other => format!(
            "{other}, opt-level={} (not the release contract)",
            opt_level()
        ),
    }
}

/// The eBPF object lane this binary's tap rode (night-cybergym-13):
/// "source-built" when build.rs baked the object from the nested
/// source crate (every git checkout and CI lane), "prebuilt-staged"
/// when it staged the maintainer-built object from ebpf-prebuilt/
/// (a registry extract). "unstamped" only guards an out-of-tree
/// compile that bypassed build.rs.
pub(crate) fn ebpf_lane() -> &'static str {
    option_env!("ZENICTRA_EBPF_LANE").unwrap_or("unstamped")
}

/// The eBPF Rust toolchain the embedded object was built under
/// (night-critical-estate-14): the dated nightly channel — the
/// project's exact version identity for the BPF side, read by the
/// source lane off `ebpf/rust-toolchain.toml` and by the registry
/// lane off the prebuilt manifest's pin. `None` only for a build
/// outside this tree's build script; no rustc is ever invoked at
/// runtime.
pub(crate) fn ebpf_rustc_toolchain() -> Option<&'static str> {
    option_env!("ZENICTRA_EBPF_TOOLCHAIN").filter(|s| !s.is_empty())
}

/// The bpf-linker version the embedded object was linked with
/// (night-critical-estate-14): the pin the source lane's pre-flight
/// verified on PATH, or the prebuilt manifest's — the same number.
pub(crate) fn bpf_linker_version() -> Option<&'static str> {
    option_env!("ZENICTRA_BPF_LINKER_VERSION").filter(|s| !s.is_empty())
}

/// The compiler story of one binary (night-critical-estate-14): the
/// rustc that compiled the userspace binary, and — where the build
/// stamped them — the eBPF Rust toolchain and the bpf-linker the
/// embedded object was built with. Three rows, one fact each; the
/// identity surfaces render them in this order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Toolchain {
    /// The userspace rustc ("rustc 1.101.0 (...)").
    pub rustc: &'static str,
    /// The eBPF dated nightly channel.
    pub ebpf_rustc: Option<&'static str>,
    /// The bpf-linker version.
    pub bpf_linker: Option<&'static str>,
}

impl Toolchain {
    /// This binary's toolchain, from the compile-time stamps.
    #[must_use]
    pub(crate) fn current() -> Self {
        Self {
            rustc: rustc_version(),
            ebpf_rustc: ebpf_rustc_toolchain(),
            bpf_linker: bpf_linker_version(),
        }
    }

    /// The three rows' values, in order; a stamp the build did not
    /// carry renders as "unknown", never as a guess.
    #[must_use]
    pub(crate) fn values(&self) -> [&str; 3] {
        [
            self.rustc,
            self.ebpf_rustc.unwrap_or("unknown"),
            self.bpf_linker.unwrap_or("unknown"),
        ]
    }
}

#[cfg(test)]
#[path = "../../test/info/build_tests.rs"]
mod tests;
