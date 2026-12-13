// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR Commercial

//! Build script — stage the eBPF tap object into OUT_DIR (the
//! zylaxion lane, trimmed to zenictra's shape).
//!
//! The pure-Rust eBPF object is cross-compiled by a NESTED cargo
//! invocation under the ebpf/ directory's own dated nightly pin
//! (rustup run <pin> cargo), then staged into OUT_DIR as
//! `zenictra-tap.o` — the bytes the loader embeds via
//! include_bytes!. The root manifest's resolution stays stable-only
//! (the stable/nightly boundary law): the nested build is a separate
//! process, never a workspace edge.
//!
//! Prerequisites (the bootstrap installs both):
//!   ./scripts/dev/bootstrap-ebpf.sh
//! A missing prerequisite is a LOUD failure naming the fix — there is
//! no dormant binary and no silent skip.

use std::path::{Path, PathBuf};
use std::process::Command;

/// The dated nightly pin driving the nested cross-build — READ from
/// ebpf/rust-toolchain.toml (one source of truth: the toml, the
/// bootstrap script, and this lane all read the same pin).
fn ebpf_toolchain() -> String {
    let toml_path = Path::new(env!("CARGO_MANIFEST_DIR"))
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
/// target directory.
const TAP_BUILT_ARTIFACT: &str = "zenictra-tap";

/// The staged name inside OUT_DIR — the loader embeds exactly this.
const TAP_STAGED_OBJECT: &str = "zenictra-tap.o";

fn main() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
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
    if let Err(problem) = validate_ebpf_object(&data) {
        panic!(
            "the eBPF object {} failed structural validation ({problem}) — the artifact is \
             damaged; remove ebpf/target and rebuild",
            artifact.display()
        );
    }
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR"));
    let dst = out_dir.join(TAP_STAGED_OBJECT);
    std::fs::write(&dst, &data)
        .unwrap_or_else(|e| panic!("failed to stage {} into OUT_DIR: {e}", dst.display()));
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
