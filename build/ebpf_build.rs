// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The eBPF staging lane (night-cybercryo-3, the 600-LOC split):
//! BOTH staging lanes' whole eBPF half — the source-build lane's
//! nested cross-compile and the registry lane's prebuilt staging,
//! the shared validate-and-stage tail, the pre-flight, and the
//! constants — moved here verbatim from build.rs. The parent keeps
//! the stamp suite and the lane SELECTOR (one fact: does the nested
//! package exist); everything below that fact lives here.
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
//! (the wholesale gate runs it on every push); the parent verifies
//! what it can without dependencies — the manifest's size pin and
//! the ELF structure — and refuses loud otherwise.
//!
//! Prerequisites of the source-build lane (the bootstrap installs
//! both):
//!   ./scripts/dev/bootstrap-ebpf.sh
//! A missing prerequisite is a LOUD failure naming the fix — there
//! is no dormant binary and no silent skip. The registry lane has
//! no prerequisites beyond the stable toolchain.

use std::path::Path;
use std::process::Command;

use sha2::Digest as _;

/// The pinned bpf-linker release the nested build links with — the
/// validated pair with the nightly pin.
const BPF_LINKER_VERSION: &str = "0.11.1";

/// The nested cargo build's artifact, published under the ebpf/
/// target directory (the source-build lane).
const TAP_BUILT_ARTIFACT: &str = "zenictra-tap";

/// The staged name inside OUT_DIR — the loader embeds exactly this
/// (both lanes stage under it).
pub(super) const TAP_STAGED_OBJECT: &str = "zenictra-tap.o";

/// The registry lane's staged object (the maintainer-built bytes the
/// regenerate script wrote) and its provenance manifest.
const PREBUILT_DIR: &str = "ebpf-prebuilt";
const PREBUILT_OBJECT: &str = "ebpf-prebuilt/zenictra-tap.o";
const PREBUILT_MANIFEST: &str = "ebpf-prebuilt/manifest.toml";

/// The dated nightly pin driving the nested cross-build — READ from
/// ebpf/rust-toolchain.toml (one source of truth: the toml, the
/// bootstrap script, and this lane all read the same pin).
pub(super) fn ebpf_toolchain() -> String {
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

/// The source-build lane: pre-flight, nested cross-build, stage the
/// artifact into OUT_DIR after validating its ELF structure — a
/// damaged artifact is a loud failure, not a silent embed.
pub(super) fn stage_source_built(manifest_dir: &Path) {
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
    validate_and_stage(&data);
    // The lane marker (night-cybergym-13): this build baked the eBPF
    // object from the nested source crate — the doctor's Build row
    // names the lane the binary actually rode.
    println!("cargo:rustc-env=ZENICTRA_EBPF_LANE=source-built");
    // The toolchain stamps (night-critical-estate-14): the dated
    // nightly the nested build ran under and the bpf-linker the
    // pre-flight just verified on PATH — the compiler story of the
    // embedded object, bound into the binary's build metadata.
    stamp_toolchain(&ebpf_toolchain(), BPF_LINKER_VERSION);
}

/// The registry lane: stage the maintainer-built object from
/// ebpf-prebuilt/ (no ebpf/ tree exists in a registry extract —
/// cargo's package walk cannot carry the nested package). Verifies
/// what the build script can — the manifest's size pin, the
/// object's SHA-256 pin (coreutils-standard sha2), and the bytes'
/// ELF structure — and refuses loud otherwise; the tree pin is the
/// committed-time law (scripts/gates/check-prebuilt-parity.sh, run
/// by the wholesale gate on every push).
pub(super) fn stage_prebuilt(manifest_dir: &Path) {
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
    // The [[object]] row for the tap: name, sha256, size. Both pins
    // are verified below (the sha2 crate is the build script's one
    // digest dependency), so a truncated manifest row and a staged
    // copy that does not match its pin are both loud here.
    let mut pinned_size: Option<u64> = None;
    let mut pinned_sha256 = String::new();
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
        if let Some(rest) = trimmed.strip_prefix("sha256 = ") {
            pinned_sha256 = rest.trim().trim_matches('"').to_string();
        }
    }
    if pinned_sha256.is_empty() || pinned_size.is_none() {
        panic!(
            "{} carries no complete [[object]] row (name/sha256/size) — the prebuilt lane's \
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
    // The SHA-256 pin, verified here through the standard sha2
    // crate: the registry extract's staged copy must hash to exactly
    // the manifest's object pin — the committed-time gate
    // (scripts/gates/check-prebuilt-parity.sh) enforces the pin at
    // commit time, this enforces it at build time, and the two can
    // never disagree about the same bytes.
    let computed = hex32(&sha2::Sha256::digest(&data));
    if computed != pinned_sha256 {
        panic!(
            "{} hashes to sha256:{computed} but the manifest pins sha256:{pinned_sha256} — the \
             staged copy does not match its own provenance; regenerate the lane: \
             ./scripts/dev/regenerate-ebpf-prebuilt.sh",
            staged.display()
        )
    }
    validate_and_stage(&data);
    // The lane marker (night-cybergym-13): this build staged the
    // maintainer-built prebuilt object — the doctor's Build row names
    // the lane the binary actually rode, the parity gate's pins
    // having verified the bytes above.
    println!("cargo:rustc-env=ZENICTRA_EBPF_LANE=prebuilt-staged");
    // The toolchain stamps, from the manifest's own pins: the
    // maintainer built the embedded object under exactly this
    // nightly and this bpf-linker, and the parity gate holds the
    // pins equal to the source tree's on every push.
    let toolchain = manifest_pin(&manifest_text, "toolchain").unwrap_or_else(|| {
        panic!(
            "{} carries no toolchain pin — the prebuilt lane's provenance is broken; \
             regenerate it: ./scripts/dev/regenerate-ebpf-prebuilt.sh",
            manifest.display()
        )
    });
    let linker = manifest_pin(&manifest_text, "bpf_linker").unwrap_or_else(|| {
        panic!(
            "{} carries no bpf_linker pin — the prebuilt lane's provenance is broken; \
             regenerate it: ./scripts/dev/regenerate-ebpf-prebuilt.sh",
            manifest.display()
        )
    });
    stamp_toolchain(&toolchain, &linker);
}

/// A top-level `key = "value"` pin of the prebuilt manifest
/// (night-critical-estate-14): the toolchain and bpf-linker pins
/// sit above the first table header; `None` when the key is absent.
fn manifest_pin(manifest_text: &str, key: &str) -> Option<String> {
    let prefix = format!("{key} = ");
    manifest_text.lines().find_map(|line| {
        line.trim()
            .strip_prefix(&prefix)
            .map(|rest| rest.trim().trim_matches('"').to_string())
    })
}

/// Bind the eBPF toolchain into the binary's build metadata
/// (night-critical-estate-14): the dated nightly channel and the
/// bpf-linker version the embedded object was built with — stamped
/// by both lanes, so `-V` and `sig` state them as compile-time
/// truth, never a runtime probe.
fn stamp_toolchain(toolchain: &str, bpf_linker: &str) {
    println!("cargo:rustc-env=ZENICTRA_EBPF_TOOLCHAIN={toolchain}");
    println!("cargo:rustc-env=ZENICTRA_BPF_LINKER_VERSION={bpf_linker}");
}

/// The shared tail of both lanes: validate the object's ELF
/// structure and stage it into OUT_DIR under the loader's name.
fn validate_and_stage(data: &[u8]) {
    if let Err(problem) = validate_ebpf_object(data) {
        panic!(
            "the staged eBPF object failed structural validation ({problem}) — the artifact is \
             damaged; regenerate the prebuilt lane or rebuild from source",
        );
    }
    let out_dir = std::path::PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR"));
    let dst = out_dir.join(TAP_STAGED_OBJECT);
    std::fs::write(&dst, data)
        .unwrap_or_else(|e| panic!("failed to stage {} into OUT_DIR: {e}", dst.display()));
    // D4 (night-critical-estate-13): the staged object's SHA-256,
    // bound into the binary as the expected digest of exactly the
    // bytes written above — the crate embeds that file and `sig`
    // re-hashes the embedded bytes against this stamp. Both lanes
    // pass through here, so a source build and a registry build
    // carry the same law. Coreutils-standard SHA-256 (sha2), the
    // project's one digest.
    println!(
        "cargo:rustc-env=ZENICTRA_TAP_OBJECT_SHA256={}",
        hex32(&sha2::Sha256::digest(data))
    );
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
/// env-clean walk below scrubs them from the child.
pub(super) fn run_nested_ebpf_build(ebpf_dir: &Path) {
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

/// Lowercase hex for the object pin's comparison and panic text.
fn hex32(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}
