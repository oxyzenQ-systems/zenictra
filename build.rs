// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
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

use std::path::{Path, PathBuf};
use std::process::Command;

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

/// The dated nightly pin driving the nested cross-build — READ from
/// ebpf/rust-toolchain.toml (one source of truth: the toml, the
/// bootstrap script, and this lane all read the same pin).
fn ebpf_toolchain() -> String {
    // The manifest dir rides the RUNTIME env (std::env::var, not
    // env!): the standalone test suite (rustc --edition 2024 --test
    // build.rs) compiles this file outside a cargo build, where the
    // compile-time env does not exist — the zylaxion contract keeps
    // that suite compilable, so the chain's pins stay verified.
    let toml_path = Path::new(&std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"))
        .join("ebpf")
        .join("rust-toolchain.toml");
    let text = std::fs::read_to_string(&toml_path).unwrap_or_else(|e| {
        panic!(
            "cannot read {} — the eBPF toolchain pin has no source of truth: {e}",
            toml_path.display()
        )
    });
    for line in text.lines() {
        let line = line.trim();
        // The flat let-else ladder (the zylaxion clippy lesson: nested
        // if-let collapses under -D warnings).
        let Some(rest) = line.strip_prefix("channel") else {
            continue;
        };
        let Some(value) = rest.trim_start().strip_prefix('=') else {
            continue;
        };
        let value = value.trim().trim_matches('"');
        if !value.is_empty() {
            return value.to_string();
        }
    }
    panic!(
        "{} carries no channel = line — the eBPF toolchain pin has no source of truth",
        toml_path.display()
    )
}

/// The pinned bpf-linker release the nested build links with — the
/// validated pair with the nightly pin.
const BPF_LINKER_VERSION: &str = "0.11.1";

/// The nested cargo build's artifact, published under the ebpf/
/// target directory (the source-build lane).
const TAP_BUILT_ARTIFACT: &str = "zenictra-tap";

/// The staged name inside OUT_DIR — the loader embeds exactly this
/// (both lanes stage under it).
const TAP_STAGED_OBJECT: &str = "zenictra-tap.o";

/// The registry lane's staged object (the maintainer-built bytes the
/// regenerate script wrote) and its provenance manifest.
const PREBUILT_DIR: &str = "ebpf-prebuilt";
const PREBUILT_OBJECT: &str = "ebpf-prebuilt/zenictra-tap.o";
const PREBUILT_MANIFEST: &str = "ebpf-prebuilt/manifest.toml";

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

    // night-netrunner-Z1: the GPG commit-signature verdict over HEAD.
    // Stamped AFTER the commit-sha chain above — the signature verdict
    // is evidence ABOUT the commit that chain resolved, and the
    // runtime surfaces read the two stamps together (the sig ladder's
    // commit-signature row, the attestation record). The stamp grammar
    // and the isolated-keyring verification live in build/gpg.rs.
    gpg::stamp_commit_signature();

    // The lane selector, one fact: does the nested package exist. A
    // git checkout and every CI lane carry it (source build); a
    // registry extract never does (cargo's package walk drops the
    // nested package) and takes the staged prebuilt object instead.
    if manifest_dir.join("ebpf").join("Cargo.toml").exists() {
        stage_source_built(&manifest_dir);
    } else {
        stage_prebuilt(&manifest_dir);
    }
}

/// The source-build lane: the nested nightly cross-compile, exactly
/// the shape every git-checkout build has always taken.
fn stage_source_built(manifest_dir: &Path) {
    let ebpf_dir = manifest_dir.join("ebpf");

    // The freshness contract: the nested cargo owns ebpf/target; this
    // build script watches only the sources that feed it. A tree
    // change re-runs the nested build; a target/ change does not.
    for rel in [
        "src/main.rs",
        "Cargo.toml",
        "Cargo.lock",
        "rust-toolchain.toml",
        ".cargo/config.toml",
        "bpfel-unknown-none.json",
    ] {
        println!("cargo:rerun-if-changed={}", ebpf_dir.join(rel).display());
    }

    // The pre-flight: the nightly pin resolves and bpf-linker on PATH
    // reports the validated version. A missing prerequisite is a loud
    // panic naming the bootstrap — never a silent skip.
    preflight(&ebpf_dir);

    // The nested cross-build: rustup run <pin> cargo build, cwd
    // inside ebpf/ so the crate's own .cargo/config.toml stays in
    // effect, --locked so the committed Cargo.lock is authoritative.
    run_nested_ebpf_build(&ebpf_dir);

    // Stage the built object into OUT_DIR after validating its ELF
    // structure — a damaged artifact is a loud failure, not a
    // silent embed.
    let artifact = ebpf_dir
        .join("target")
        .join("bpfel-unknown-none")
        .join("release")
        .join(TAP_BUILT_ARTIFACT);
    let data = std::fs::read(&artifact).unwrap_or_else(|e| {
        panic!(
            "the nested eBPF build reported success but {} is unreadable: {e} — remove \
             ebpf/target and rebuild if this persists",
            artifact.display()
        )
    });
    validate_and_stage(&data, manifest_dir);
    // The lane marker (night-cybergym-13): this build baked the eBPF
    // object from the nested source crate — the doctor's Build row
    // names the lane the binary actually rode.
    println!("cargo:rustc-env=ZENICTRA_EBPF_LANE=source-built");
}

/// The registry lane: stage the maintainer-built object from
/// ebpf-prebuilt/ (no ebpf/ tree exists in a registry extract —
/// cargo's package walk cannot carry the nested package). Verifies
/// what a dependency-free build script can — the manifest's size
/// pin and the bytes' ELF structure — and refuses loud otherwise;
/// the hash pins are the committed-time law
/// (scripts/gates/check-prebuilt-parity.sh, run by the wholesale
/// gate on every push).
fn stage_prebuilt(manifest_dir: &Path) {
    println!("cargo:rerun-if-changed={PREBUILT_OBJECT}");
    println!("cargo:rerun-if-changed={PREBUILT_MANIFEST}");

    let staged = manifest_dir.join(PREBUILT_DIR).join("zenictra-tap.o");
    let manifest = manifest_dir.join(PREBUILT_DIR).join("manifest.toml");

    let manifest_text = std::fs::read_to_string(&manifest).unwrap_or_else(|e| {
        panic!(
            "cannot read {} — the registry extract's prebuilt lane has no provenance manifest: {e}. \
             Build from a git checkout instead (./scripts/dev/bootstrap-ebpf.sh first)",
            manifest.display()
        )
    });
    // The [[object]] row for the tap: name, blake3, size. The size
    // pin is what build.rs can verify without dependencies; the
    // blake3 pin is parsed alongside it so a truncated manifest row
    // is loud here too (the committed-time gate enforces the value).
    let mut pinned_size: Option<u64> = None;
    let mut pinned_blake3 = String::new();
    let mut in_object_row = false;
    for line in manifest_text.lines() {
        let trimmed = line.trim();
        if trimmed == "[[object]]" {
            in_object_row = true;
            continue;
        }
        if trimmed.starts_with('[') && trimmed != "[[object]]" {
            in_object_row = false;
            continue;
        }
        if !in_object_row {
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("size = ") {
            pinned_size = rest.trim().parse::<u64>().ok();
        }
        if let Some(rest) = trimmed.strip_prefix("blake3 = ") {
            pinned_blake3 = rest.trim().trim_matches('"').to_string();
        }
    }
    if pinned_blake3.is_empty() || pinned_size.is_none() {
        panic!(
            "{} carries no complete [[object]] row (name/blake3/size) — the prebuilt lane's \
             provenance is broken; regenerate it: ./scripts/dev/regenerate-ebpf-prebuilt.sh",
            manifest.display()
        )
    }

    let data = std::fs::read(&staged).unwrap_or_else(|e| {
        panic!(
            "cannot read {} — the registry extract's prebuilt object is missing: {e}. \
             The object is written only by ./scripts/dev/regenerate-ebpf-prebuilt.sh on a \
             full checkout; build from a git checkout instead",
            staged.display()
        )
    });
    if let Some(expected) = pinned_size
        && data.len() as u64 != expected
    {
        panic!(
            "{} is {} bytes but the manifest pins {expected} — the staged copy does not match \
             its own provenance; regenerate the lane: ./scripts/dev/regenerate-ebpf-prebuilt.sh",
            staged.display(),
            data.len()
        );
    }
    // The blake3 pin, verified HERE now that the build lane carries
    // its own dependency-free blake3 (night-dragon-maintenance-0):
    // the registry extract's staged copy must hash to exactly the
    // manifest's object pin — the committed-time gate
    // (scripts/gates/check-prebuilt-parity.sh) enforces the pin at
    // commit time, this enforces it at build time, and the two can
    // never disagree about the same bytes.
    let computed = blake3::blake3_hex(&data);
    if computed != pinned_blake3 {
        panic!(
            "{} hashes to b3:{computed} but the manifest pins b3:{pinned_blake3} — the \
             staged copy does not match its own provenance; regenerate the lane: \
             ./scripts/dev/regenerate-ebpf-prebuilt.sh",
            staged.display()
        );
    }
    validate_and_stage(&data, manifest_dir);
    // The lane marker (night-cybergym-13): this build staged the
    // maintainer-built prebuilt object — the doctor's Build row names
    // the lane the binary actually rode, the parity gate's pins
    // having verified the bytes above.
    println!("cargo:rustc-env=ZENICTRA_EBPF_LANE=prebuilt-staged");
}

/// The shared tail of both lanes: validate the object's ELF
/// structure and stage it into OUT_DIR under the loader's name.
fn validate_and_stage(data: &[u8], _manifest_dir: &Path) {
    if let Err(problem) = validate_ebpf_object(data) {
        panic!(
            "the staged eBPF object failed structural validation ({problem}) — the artifact is \
             damaged; regenerate the prebuilt lane or rebuild from source",
        );
    }
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR"));
    let dst = out_dir.join(TAP_STAGED_OBJECT);
    std::fs::write(&dst, data)
        .unwrap_or_else(|e| panic!("failed to stage {} into OUT_DIR: {e}", dst.display()));
    // The digest stamp (night-depth-hardening-Z1 D2): the moment the
    // object lands in OUT_DIR, both lanes stamp the blake3 the
    // runtime's D4 sig row re-hashes against.
    tapstamp::stamp_tap_digest(&out_dir);
}

/// The nested-build pre-flight: the pinned toolchain resolvable and
/// the pinned bpf-linker reporting on PATH.
fn preflight(ebpf_dir: &Path) {
    let toolchain = ebpf_toolchain();
    let resolved = Command::new("rustup")
        .args(["run", &toolchain, "cargo", "--version"])
        .current_dir(ebpf_dir)
        .output();
    match resolved {
        Ok(output) if output.status.success() => {}
        Ok(output) => panic!(
            "the pinned eBPF toolchain {toolchain} is not usable (cargo --version exited \
             with {}); install it with ./scripts/dev/bootstrap-ebpf.sh",
            output.status
        ),
        Err(e) => panic!(
            "rustup is not on PATH — it is a hard prerequisite of the pure-Rust eBPF \
             build: {e}"
        ),
    }
    let linker = Command::new("bpf-linker")
        .arg("--version")
        .output()
        .map(|o| {
            String::from_utf8_lossy(if o.stdout.is_empty() {
                &o.stderr
            } else {
                &o.stdout
            })
            .trim()
            .to_string()
        })
        .unwrap_or_else(|e| {
            panic!(
                "bpf-linker is not on PATH — install the pinned release \
                 (./scripts/dev/bootstrap-ebpf.sh): {e}"
            )
        });
    if !linker.contains(BPF_LINKER_VERSION) {
        panic!(
            "bpf-linker on PATH reports '{linker}', expected {BPF_LINKER_VERSION} — the \
             toolchain/linker pair is validated together; install the pinned release \
             (./scripts/dev/bootstrap-ebpf.sh)"
        );
    }
}

/// The nested eBPF cross-build invocation.
///
/// The toolchain is forced through `rustup run <pin> cargo` (the
/// CARGO env var handed to build scripts points at the resolved
/// stable cargo, which would silently drop the nightly-only -Z
/// flags); cwd inside ebpf/ keeps the crate's own .cargo/config.toml
/// in effect; target and build-std are ALSO passed explicitly so the
/// invocation is correct even without the config. Environment: the
/// parent's RUSTC/RUSTC_WRAPPER are poison for the sub-build (the
/// stable compiler would compile build-std core); the inherited
/// RUSTFLAGS are dropped — INCLUDING the encoded variants, which
/// cargo prefers over the plain var and which the verifier and
/// release lanes set (night-independent-3's live finding: kani's
/// --kani-compiler and the release matrix's x86-64-v3 both reached
/// the nested bpf-linker through CARGO_ENCODED_RUSTFLAGS) — and the
/// v3 codegen level is forced onto the clean slate. --locked keeps
/// the committed Cargo.lock authoritative; stdio is inherited so the
/// nested compiler output streams through to the build log.
fn run_nested_ebpf_build(ebpf_dir: &Path) {
    let toolchain = ebpf_toolchain();
    let mut nested = Command::new("rustup");
    nested
        .args(["run", &toolchain, "cargo"])
        .current_dir(ebpf_dir)
        .args([
            "build",
            "--release",
            "--locked",
            "--target",
            "bpfel-unknown-none.json",
        ])
        .args(["-Z", "build-std=core"])
        .args(["-Z", "json-target-spec"])
        .env_remove("RUSTC")
        .env_remove("RUSTC_WORKSPACE_WRAPPER")
        .env_remove("RUSTC_WRAPPER")
        .env_remove("RUSTFLAGS")
        .env_remove("CARGO_ENCODED_RUSTFLAGS")
        .env_remove("CARGO_TARGET_BPFEL_UNKNOWN_NONE_RUSTFLAGS")
        .env("RUSTFLAGS", "-C target-cpu=v3");
    let status = nested.status().unwrap_or_else(|e| {
        panic!(
            "failed to launch `rustup run {toolchain} cargo` — rustup is a hard \
             prerequisite of the pure-Rust eBPF build: {e}"
        )
    });
    if !status.success() {
        panic!(
            "the pure-Rust eBPF build failed with prerequisites present ({toolchain} and \
             bpf-linker {BPF_LINKER_VERSION} were both verified) — the nested compiler \
             output above is the diagnosis"
        );
    }
}

/// Structural validation of one staged eBPF object — enough ELF law to
/// catch every on-disk damage mode that would make aya's parser
/// reject the bytes, with zero build-dependencies: identity (magic,
/// ELFCLASS64, little-endian, version 1), ET_REL + EM_BPF (the only
/// shape bpf-linker emits), and a section header table that exists,
/// uses 64-byte entries, and lies fully inside the file (bpf-linker
/// places it LAST, which makes this the truncation guard).
/// Deliberately not checked: semantic content (programs, maps,
/// relocations) — that is aya's own job at load time.
fn validate_ebpf_object(data: &[u8]) -> Result<(), String> {
    if data.len() < 64 {
        return Err(format!(
            "too short to hold an ELF64 header: {} bytes",
            data.len()
        ));
    }
    if !data.starts_with(&[0x7f, b'E', b'L', b'F']) {
        return Err("not an ELF (the magic is wrong)".to_string());
    }
    let class = data[4];
    let endian = data[5];
    let version = data[6];
    if class != 2 {
        return Err(format!("not ELFCLASS64 (class byte {class})"));
    }
    if endian != 1 {
        return Err(format!("not little-endian (endian byte {endian})"));
    }
    if version != 1 {
        return Err(format!("ELF version byte {version} is not 1"));
    }
    let etype = u16::from_le_bytes([data[16], data[17]]);
    if etype != 1 {
        return Err(format!(
            "not ET_REL (type {etype}) — bpf-linker emits relocatable objects"
        ));
    }
    let machine = u16::from_le_bytes([data[18], data[19]]);
    if machine != 247 {
        return Err(format!("not EM_BPF (machine {machine})"));
    }
    let e_shoff = u64::from_le_bytes([
        data[40], data[41], data[42], data[43], data[44], data[45], data[46], data[47],
    ]);
    if e_shoff == 0 {
        return Err("no section header table".to_string());
    }
    let e_shentsize = u16::from_le_bytes([data[58], data[59]]);
    if e_shentsize != 64 {
        return Err(format!(
            "section header entries are {e_shentsize} bytes, not 64"
        ));
    }
    let e_shnum = u16::from_le_bytes([data[60], data[61]]);
    let end_of_table = e_shoff as usize + 64 * e_shnum as usize;
    if end_of_table > data.len() {
        return Err(format!(
            "the section header table (offset {e_shoff}, {e_shnum} entries) runs past the \
             file end {} — the object is truncated",
            data.len()
        ));
    }
    Ok(())
}
