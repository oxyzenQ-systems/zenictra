// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Build script — stage the eBPF tap object into OUT_DIR and stamp
//! the compile-time facts the binary reports about itself.
//!
//! THE STAMP SUITE (the zylaxion estate's build.rs, ported to
//! zenictra's shape; every fallback degrades gracefully — a missing
//! fact renders as "unknown", never a failed build):
//!
//! - `GIT_HASH` — the short commit hash the crate was built from
//!   (consumed by the version report's `Build:` line), resolved by
//!   the three-step commit-sha chain recomposed by
//!   night-cyberblade-1 (the root-scoped git lane, cargo's native
//!   vcs document, and the authored registry carrier; the ambient
//!   CI-env lane retired — the chain lives in build/vcs.rs). A
//!   dirty work tree appends
//!   `-dirty` so it can never present itself as the clean commit
//!   (night-depth-hardening-1).
//! - `ZENICTRA_BUILD_TIME` — the UTC build timestamp, computed by
//!   Howard Hinnant's `civil_from_days` algorithm (night-improve-13)
//!   so the version report's `Build-time:` line never needs a time
//!   crate. Honors `SOURCE_DATE_EPOCH` (night-frontier-2B, the
//!   reproducible-build epoch law) — the release repro recipe pins
//!   the epoch, and the stamped bytes follow it.
//! - `ZENICTRA_EPOCH_SOURCE` / `ZENICTRA_LOCK_HASH` — which clock
//!   answered, and the FNV-1a 64 fingerprint over Cargo.lock (the
//!   dependency-set attestation).
//! - `ZENICTRA_BUILD` — the canonical build label forwarded from the
//!   environment (release.yml stamps the matrix platform id).
//! - `ZENICTRA_VCS_COMMIT_SIG` — the GPG commit-signature verdict
//!   over HEAD (night-netrunner-Z1, the zelynic night-solid-defense-2
//!   shape): `verified:<primary-fpr>` when the commit the binary is
//!   built from carries a GPG signature made by the pinned maintainer
//!   key (verified in an isolated throwaway keyring against the
//!   repo's own tracked public key), or the honest degraded state.
//!   The runtime's sig ladder's D5 row and the attestation record
//!   consume it. The lane lives in build/gpg.rs.
//! - `ZENICTRA_TAP_OBJECT_B3` — the blake3 over the staged eBPF
//!   object (night-depth-hardening-Z1 D2, the zejtron
//!   night-frontier-Z5 shape): the runtime's `sig` surface re-hashes
//!   the embedded object against this stamp (the D4 tap-object row),
//!   so a post-build patch of the ring-0 asset is refused by name.
//!   Stamped by build/tapstamp.rs the moment the object lands in
//!   OUT_DIR — both staging lanes funnel through one writer.
//!
//! TWO staging lanes, chosen by one fact — does `ebpf/Cargo.toml`
//! exist.
//!
//! THE SOURCE-BUILD LANE (every git checkout, every CI lane): the
//! pure-Rust eBPF object is cross-compiled by a NESTED cargo
//! invocation under the ebpf/ directory's own dated nightly pin
//! (rustup run <pin> cargo), then staged into OUT_DIR as
//! `zenictra-tap.o` — the bytes the loader embeds via
//! include_bytes!. The root manifest's resolution stays stable-only
//! (the stable/nightly boundary law): the nested build is a separate
//! process, never a workspace edge.
//!
//! THE REGISTRY LANE (a `cargo package` / `cargo install` extract
//! only): cargo's package walk cannot carry a nested package, so the
//! extract carries no ebpf/ tree at all. The maintainer-built object
//! staged by scripts/dev/regenerate-ebpf-prebuilt.sh (the one
//! writer, whose manifest pins the exact ebpf/ tree it was built
//! from) is read from ebpf-prebuilt/, structurally validated, and
//! staged into the same OUT_DIR path — a plain stable toolchain
//! builds the full binary, no nightly, no bpf-linker. The lane's
//! integrity law lives in scripts/gates/check-prebuilt-parity.sh
//! (the wholesale gate runs it on every push); build.rs verifies
//! what it can without dependencies — the manifest's size pin and
//! the ELF structure — and refuses loud otherwise.
//!
//! Prerequisites of the source-build lane (the bootstrap installs
//! both):
//!   ./scripts/dev/bootstrap-ebpf.sh
//! A missing prerequisite is a LOUD failure naming the fix — there
//! is no dormant binary and no silent skip. The registry lane has
//! no prerequisites beyond the stable toolchain.

use std::path::PathBuf;

// The stamp suite's lanes (the zylaxion build/ module precedent — the
// 600-LOC no-mercy cap demands the split; each concern owns its file):
#[path = "build/vcs.rs"]
mod vcs;

// The stamp's reproducibility helpers (night-frontier-2B): the epoch
// law, the lockfile fingerprint, the pure timestamp formatter.
#[path = "build/stamp.rs"]
mod stamp;

// The GPG commit-signature stamp lane (night-netrunner-Z1): verifies
// HEAD's commit signature against the pinned maintainer public key in
// an isolated throwaway keyring and stamps the verdict the runtime's
// sig ladder and attestation record consume.
#[path = "build/gpg.rs"]
mod gpg;

// The dependency-free BLAKE3 the tap digest stamp hashes with (the
// same vectors the reference b3sum binary answers to; the standalone
// build suite pins both sides).
#[path = "build/blake3.rs"]
mod blake3;

// The tap object's build-time digest stamp (night-depth-hardening-Z1
// D2): both staging lanes call this the moment the object lands in
// OUT_DIR, so the digest always describes the exact bytes the host
// crate embeds — one stamp per lane, one writer of the env.
#[path = "build/tapstamp.rs"]
mod tapstamp;

// The owner-mark writer (night-critical-estate-2): the embedded
// identity record, assembled from the canonical identity module and
// the stamps above, encoded by the shared codec, written to OUT_DIR
// for the crate to embed in its own ELF section.
#[path = "build/owner_mark.rs"]
mod owner_mark;

// The eBPF staging lane (night-cybercryo-3, the 600-LOC split): both
// staging lanes' whole eBPF half — the source-build's nested
// cross-compile, the registry lane's prebuilt staging, the shared
// validate-and-stage tail, the pre-flight and the constants — live
// here, one concern one file (the zyntralium no-mercy law's remedy).
#[path = "build/ebpf_build.rs"]
mod ebpf_build;

fn main() {
    let manifest_dir =
        PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));

    // ── The stamp suite ─────────────────────────────────────────────
    //
    // Re-run whenever HEAD (or the work tree state) changes so the
    // embedded hash stays in sync with what was actually compiled.
    // The paths follow the zejtron reference's convention (.git/HEAD
    // + .git/refs/heads): the package root IS the repo root.
    println!("cargo:rerun-if-changed=.git/HEAD");
    println!("cargo:rerun-if-changed=.git/refs/heads");

    // The commit-sha resolution chain, first hit wins (the module doc
    // names the lane each step serves). One normalizer keeps the
    // sources in one canonical 7-char lowercase shape.
    let hash = vcs::git_short_sha()
        .or_else(vcs::packaged_vcs_sha)
        .or_else(vcs::authored_release_sha)
        .unwrap_or_else(|| "unknown".to_string());

    // night-depth-hardening-1: provenance precision. A dirty work
    // tree must not present itself as the clean commit — the version
    // report and `sig` read this stamp as the binary's provenance.
    // The git-checkout lane answers `git status --porcelain`; the
    // registry lane answers the cargo-written `dirty` flag (git is
    // absent there). "unknown" stays untouched — there is no commit
    // to qualify.
    let tree_dirty = vcs::git_tree_dirty()
        .or_else(vcs::packaged_vcs_dirty)
        .unwrap_or(false);
    let hash = if hash != "unknown" && tree_dirty {
        format!("{hash}-dirty")
    } else {
        hash
    };

    println!("cargo:rustc-env=GIT_HASH={}", hash);
    // Watched so a registry extract and a dev checkout never share one
    // stale verdict: the file only exists on tarball builds, and its
    // bytes are the third chain source's whole truth.
    println!("cargo:rerun-if-changed=.cargo_vcs_info.json");
    // The authored lane's carrier, watched for the same reason
    // (night-cyberblade-1): the file exists only in a publish-lane
    // checkout and its package extracts, and its bytes are the
    // fourth chain source's whole truth — a dev tree and a package
    // extract must never share one stale verdict either.
    println!("cargo:rerun-if-changed=assets/release-commit.txt");

    // The UTC build timestamp (Hinnant civil-from-days, std clock only
    // — no time crate). Consumed by info::build::build_time().
    //
    // night-frontier-2B, the reproducible-build epoch law: the stamp
    // honors SOURCE_DATE_EPOCH (the reproducible-builds standard) when
    // the environment carries a valid value, and the wall clock
    // answers otherwise. The source is stamped alongside so the
    // surface names which clock produced the bytes on the tin.
    let (epoch_secs, epoch_source) = stamp::build_epoch_secs();
    println!(
        "cargo:rustc-env=ZENICTRA_BUILD_TIME={}",
        stamp::format_unix_secs_as_build_time(epoch_secs)
    );
    println!("cargo:rustc-env=ZENICTRA_EPOCH_SOURCE={epoch_source}");
    // A build that pins the epoch but never declared it would silently
    // keep the stale stamp — the env is a watched input, like the rest
    // of the chain.
    println!("cargo:rerun-if-env-changed=SOURCE_DATE_EPOCH");

    // night-frontier-2B, the lockfile attestation: FNV-1a 64 over the
    // workspace Cargo.lock bytes — the dependency-set fingerprint
    // riding the binary. Two builds of one commit stamp the same
    // hash; a manifest or registry drift shows up before any run.
    println!("cargo:rerun-if-changed=Cargo.lock");
    if let Some(lock) = stamp::lockfile_hash() {
        println!("cargo:rustc-env=ZENICTRA_LOCK_HASH={lock}");
    }

    // Forward the ZENICTRA_BUILD canonical label into the compile-time
    // env consumed by info::build::build_label(). The label is
    // exported by CI / release scripts (the release-matrix platform
    // id, e.g. `pro-linux-amd64-v3-musl`); plain `cargo build` leaves
    // it unset and the compile-time arch+libc detection answers
    // instead.
    println!("cargo:rerun-if-env-changed=ZENICTRA_BUILD");
    if let Ok(label) = std::env::var("ZENICTRA_BUILD") {
        println!("cargo:rustc-env=ZENICTRA_BUILD={label}");
    }

    // night-cybergym-13 (the zyntralium doctor parity): the BUILD
    // block's remaining facts — the rustc that compiled this binary,
    // the cargo profile mode, and the real optimization level. All
    // three are stamped from cargo's own environment (RUSTC, PROFILE,
    // OPT_LEVEL) the same lane the sibling stamps them, so the
    // doctor's Build rows are compile-time truth, never runtime
    // guesses, and a RUSTFLAGS override shows up honestly in the
    // opt-level row.
    println!(
        "cargo:rustc-env=ZENICTRA_RUSTC_VERSION={}",
        stamp::rustc_version_report()
    );
    println!(
        "cargo:rustc-env=ZENICTRA_PROFILE={}",
        std::env::var("PROFILE").unwrap_or_else(|_| "unknown".to_string())
    );
    println!(
        "cargo:rustc-env=ZENICTRA_OPT_LEVEL={}",
        std::env::var("OPT_LEVEL").unwrap_or_else(|_| "?".to_string())
    );
    // night-critical-estate-2: the cargo target triple, stamped so the
    // runtime and its tests name the exact target the owner mark and
    // the build label were resolved for (cargo exposes TARGET to the
    // build script alone, never to the crate's own compile-time env).
    println!(
        "cargo:rustc-env=ZENICTRA_TARGET={}",
        std::env::var("TARGET").unwrap_or_else(|_| "unknown".to_string())
    );

    // night-netrunner-Z1: the GPG commit-signature verdict over HEAD.
    // Stamped AFTER the commit-sha chain above — the signature verdict
    // is evidence ABOUT the commit that chain resolved, and the
    // runtime surfaces read the two stamps together (the sig ladder's
    // commit-signature row, the attestation record). The stamp grammar
    // and the isolated-keyring verification live in build/gpg.rs.
    gpg::stamp_commit_signature();

    // night-critical-estate-2: the owner-mark record — the canonical
    // identity plus the commit stamp, the build label, and the target
    // the build resolves for. Written after the commit stamp so the
    // record names the exact revision (the `-dirty` qualifier included).
    owner_mark::write_owner_mark(
        &PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR")),
        &hash,
        &std::env::var("TARGET").expect("TARGET"),
        std::env::var("ZENICTRA_BUILD").ok().as_deref(),
    );

    // The lane selector, one fact: does the nested package exist. A
    // git checkout and every CI lane carry it (source build); a
    // registry extract never does (cargo's package walk drops the
    // nested package) and takes the staged prebuilt object instead.
    if manifest_dir.join("ebpf").join("Cargo.toml").exists() {
        ebpf_build::stage_source_built(&manifest_dir);
    } else {
        ebpf_build::stage_prebuilt(&manifest_dir);
    }
}
