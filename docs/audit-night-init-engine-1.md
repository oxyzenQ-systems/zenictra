<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-init-engine-1 — pipeline audit and verification

Task: initialize the build pipeline against the zylaxion reference
(the closest validated pipeline in the estate), verify the scaffold
is real, and record the bootstrap.

## Findings on the inherited scaffold (verified, not assumed)

The initial commit carried the manifest skeletons, but the eBPF lane
could not build at all:

1. `ebpf/src/main.rs` was absent while `ebpf/Cargo.toml` declared
   `[[bin]] path = "src/main.rs"` — the crate could never compile.
2. `ebpf/Cargo.toml` carried `version = "80.6.3"` (the zylaxion
   version, violating the version-mirror law the file's own header
   states) and `[[bin]] name = "zylaxion-tap"` (another project's
   binary name).
3. `ebpf/.cargo/config.toml` was absent although the toolchain
   header claimed the target/linker flags were "already set" there —
   a stale reference to a file that did not exist. Without it: no
   bpfel-unknown-none.json target, no -Z build-std, no
   json-target-spec, no bpf-linker invocation.
4. The root manifest declared `[workspace] members = [".", "ebpf"]`
   while ebpf/ declared a detached `[workspace]` — contradicting
   the stable/nightly boundary the comments described (the zylaxion
   shape has no root workspace table at all).
5. `bpfel-unknown-none.json` metadata still described zylaxion.
6. There was no CI, no gate scripts, no bootstrap.

## Changes

- Root: single-package manifest (no workspace table), edition 2024,
  `rust-version = "1.98.1"` mirroring the toolchain pin; the stable
  pin gains profile minimal + rustfmt + clippy (the zylaxion shape).
- ebpf/: version mirrors the root (0.1.0), bin renamed to
  `zenictra-tap`, the missing `.cargo/config.toml` (target spec +
  build-std + json-target-spec + target-cpu=v3), the JSON spec
  description fixed, and `src/main.rs` — the pipeline-validation
  placeholder: a minimal `fentry/input_event` probe with the GPL
  license section. The M0 task replaces the body with the
  contracted tap.
- scripts/: `build.sh` (fmt + clippy + tests, stable lane only,
  audit optional), `gate-keepers.sh` (prerequisites, permissions
  644/755, SPDX headers, version mirror, manifest hygiene, name
  casing, language discipline), `dev/bootstrap-ebpf.sh` (the nightly
  pin + bpf-linker 0.11.1 installer, checksum-pinned download).
- CI: Dragon Guard — the stable lane (`build.sh check-all -q`) and
  the eBPF lane (bootstrap, gate-keepers, fmt, release build with
  the committed lock, ELF structure validation).
- Docs: README rewritten (contract, layout, bootstrap, gates,
  roadmap); COMMERCIAL_LICENSE.md added so the LicenseRef-Commercial
  door names a real document; this audit file.

## Verification matrix (honest)

Verified for real, on a live machine, in this session:

- Root lane (stable 1.98.1): `cargo build` green; the full
  `./scripts/build.sh check-all -q` gate green (fmt, clippy with
  `-D warnings`, tests; the audit step soft-skipped — cargo-audit is
  not installed in the verifying environment, and the gate is
  designed to warn, not fail, there).
- eBPF lane (nightly-2026-09-18): `cd ebpf && cargo build --release`
  green — the aya-ebpf 0.3.0 stack compiled from source, core built
  with `-Z build-std=core`, object linked by bpf-linker 0.11.1
  (release artifact: 1424 bytes at
  `ebpf/target/bpfel-unknown-none/release/zenictra-tap`).
- Object structure, readelf-verified: ELF64 little-endian REL,
  Machine `Linux BPF`; sections `fentry/input_event` (PROGBITS,
  16 bytes) and `license` (4 bytes, `GPL\0`); symbols
  `fentry_input_event` (FUNC GLOBAL) and `LICENSE` (OBJECT GLOBAL).
- eBPF formatting: `cargo fmt --all -- --check` green inside ebpf/.
- Bootstrap: `./scripts/dev/bootstrap-ebpf.sh` green end to end —
  the bpf-linker 0.11.1 download matched the pinned sha256
  (e058a6aecc9e65fa4c977b298a8e4b738424d7629769fd352eed409fb57e16e8)
  before extraction, and the installed binary reports 0.11.1.
- gate-keepers.sh: all seven sections green on the staged tree.
- CI: both lanes must go green on the push commit; the verdict is
  observable in the Actions tab (Dragon Guard).

NOT verifiable in the verifying environment (no privileges there:
CapEff was empty and bpffs was not mounted):

- The runtime attach/lifecycle itself. Producing the object and
  loading it into a live kernel are different claims; M0's
  attach/on/off/detach verdicts must come from the owner's host
  (or the KVM micro-kernel sandbox lane, if the project adopts
  one).

Skipped, with reason:

- A/B benchmark: the change is pipeline-only; no benchmark suite
  exists in this repository yet.

## Known deferred work (deliberate, not forgotten)

- The root build.rs embedding lane (source-built object staged into
  OUT_DIR for the loader's include_bytes, the ebpf-prebuilt/ manifest
  lane, the version-report stamps) lands with the M0 loader, which
  is its consumer.
- The kprobe fallback program: the M0 loader chain.
- deny.toml / cargo-deny: with the first real dependency estate.
- The b3sum manifest digest tool: with the ebpf-prebuilt lane.

## Postscript (night-independent-1, 2026-12-13)

The dependency-estate items this audit deferred (deny.toml,
cargo-deny) landed with night-independent-1 as the serde family
law — see docs/audit-night-independent-1.md. The kprobe fallback
item above was later superseded by the project contract itself
(one fentry lane, no fallback chain), as audit-2 already records.
