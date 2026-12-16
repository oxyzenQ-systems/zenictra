#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zenictra is a Linux input-tap tool; no other OS is supported.
#
# repro-build.sh — night-independent-3, the reproducible release chain's
# process half. ONE deterministic recipe that any independent host can
# follow — the exact recipe the CI two-host lane (reproducible.yml) runs
# on both sides before the verify job `cmp`s the two binaries
# byte-for-byte. The published hash must be the hash anyone can rebuild
# from source — the "modified build without a trace" class retires here.
#
# What is pinned on every host that runs this recipe:
#   - toolchain: rust-toolchain.toml (1.98.1, the repo's single version
#     source), the x86_64-unknown-linux-musl target (rustup — the
#     exact rust-std the pin carries), and the dated
#     nightly + bpf-linker the nested eBPF staging needs (the
#     bootstrap installs both);
#   - epoch: SOURCE_DATE_EPOCH = the HEAD commit timestamp (git log -1
#     %ct), the reproducible-builds standard;
#   - flags: -C target-cpu=x86-64-v3 +
#     redacted path prefixes (${HOME}/.cargo and the work tree never
#     enter the bytes). The SAME flag string the release matrix
#     carries — so a rebuilt binary and a release binary are the same
#     bytes, not merely each internally stable;
#   - deps: --locked (Cargo.lock), no shared build cache;
#   - the nested eBPF staging is deterministic by construction:
#     build.rs env-cleans the outer RUSTFLAGS away and forces its own
#     pinned lane (the stable/nightly boundary law), so the embedded
#     tap object cannot drift with the host's environment.
#
# Honesty notes (recorded, not hidden): the shape is the STATIC musl
# release contract (night-supercharger-musl) — static-pie, no
# dynamic loader, no glibc floor. The tree carries no C dependency
# (pure Rust; the libc crate ships declared bindings, not C
# sources), so rustc's self-contained linking supplies the whole
# musl runtime from the rust-std component and no host musl-gcc is
# needed. Static makes the reproducibility contract TIGHTER than the
# gnu shape it replaced: the bytes carry no host glibc version at
# all. No RELRO token rides the flags — a static binary has no GOT
# for -Wl,-z,now to protect; the release lane verifies the static
# posture (no INTERP + ldd's refusal) instead. The recipe is the
# identity instrument, not a new release shape; zero new release
# surface ships with this lane.
#
# Usage:
#   scripts/release/repro-build.sh                  # one build (the CI lane)
#   scripts/release/repro-build.sh --cold-two-pass  # same host, two cold builds + cmp
#
# Exit code: 0 when the requested proof holds (or the single build
# completed), 1 on any pinned-input mismatch, refusal, or build failure.

set -euo pipefail
cd "$(dirname "$0")/../.."

TARGET="x86_64-unknown-linux-musl"
BIN_REL="target/${TARGET}/release/zenictra"

# The tree must present ONE state to the build: a dirty work tree
# stamps local edits into the bytes, so the run measures noise instead
# of the process. The refusal names the fix.
if [ -n "$(git status --porcelain)" ]; then
    echo "REFUSED: the work tree is dirty - commit or stash first (one tree, one stamp)"
    exit 1
fi

# -- tools, each failure named with its fix --
# gpg rides the list for the commit-signature stamp lane
# (build/gpg.rs): the D5 stamp classifies the release commit's
# signature, and a signed-commit build verified by the release host
# must verify the SAME verdict here or the bytes drift. An unsigned
# commit never spawns a keyring (the cat-file probe answers first),
# so the tool is a prerequisite of honesty, not of every run.
for tool in cargo rustup sha256sum cmp gpg; do
    command -v "$tool" >/dev/null 2>&1 || {
        echo "REPRO FAIL: missing tool '$tool'"
        exit 1
    }
done
if ! command -v bpf-linker >/dev/null 2>&1 && [ ! -x "${HOME}/.local/bin/bpf-linker" ]; then
    echo "REPRO FAIL: bpf-linker not on PATH - the nested eBPF staging needs it"
    echo "  Fix: ./scripts/dev/bootstrap-ebpf.sh"
    exit 1
fi

# -- the epoch pin (the commit's own timestamp, stable on every host) --
EPOCH="$(git log -1 --format=%ct HEAD)"
export SOURCE_DATE_EPOCH="$EPOCH"
export CARGO_INCREMENTAL=0
echo "repro epoch: SOURCE_DATE_EPOCH=$EPOCH (HEAD commit time, the reproducible-builds pin)"

# -- the pinned flag composition (the release matrix's own string) --
export RUSTFLAGS="-C target-cpu=x86-64-v3 --remap-path-prefix=${HOME}/.cargo=redacted --remap-path-prefix=$(pwd)=redacted"
echo "repro flags: $RUSTFLAGS"

# -- the canonical build label (night-signature-advanced-1) --
# release.yml stamps ZENICTRA_BUILD=pro-<platform> on the release
# build; the recipe stamps the SAME label so the rebuilt bytes stay
# the release bytes (info::build::build_label rides both - the
# reproducible chain's byte-equality claim covers every stamp input,
# the label among them). The value is the one live matrix leg.
export ZENICTRA_BUILD="pro-linux-amd64-v3-musl"
echo "repro label: $ZENICTRA_BUILD"

build_once() {
    local label="$1" dest="$2"
    echo "== repro build: $label =="
    cargo build --release --locked --target "$TARGET"
    mkdir -p "$(dirname "$dest")"
    cp "$BIN_REL" "$dest"
}

if [ "${1:-}" = "--cold-two-pass" ]; then
    # The local process proof, same host, two COLD builds: the build
    # directory is wiped between passes so the whole graph recompiles
    # from the lockfile (the cache-free CI shape). The stronger proof
    # - two truly independent hosts - lives in CI (reproducible.yml);
    # this verdict is the local half.
    STAGE="$(mktemp -d)"
    trap 'rm -rf "$STAGE"' EXIT
    build_once "pass 1 of 2 (cold)" "$STAGE/pass-a/zenictra"
    rm -rf target
    build_once "pass 2 of 2 (cold)" "$STAGE/pass-b/zenictra"
    sha256sum "$STAGE/pass-a/zenictra" "$STAGE/pass-b/zenictra"
    if cmp -s "$STAGE/pass-a/zenictra" "$STAGE/pass-b/zenictra"; then
        echo "REPRODUCIBLE RELEASE CHAIN (local, same host): PASS - two cold builds are byte-identical"
    else
        echo "REPRODUCIBLE RELEASE CHAIN (local, same host): FAIL - the two builds differ"
        cmp -l "$STAGE/pass-a/zenictra" "$STAGE/pass-b/zenictra" | head -20 || true
        exit 1
    fi
    exit 0
fi

# The single-build shape the CI two-host lane runs (one pass per host);
# the artifact stages FLAT in the workspace root so the verify job's
# paths stay trivial. The sha verdict is printed, never swallowed.
STAGE="$(mktemp -d)"
trap 'rm -rf "$STAGE"' EXIT
build_once "single pass (the CI host shape)" "$STAGE/zenictra-throwaway"
cp "$BIN_REL" reproducible-zenictra
chmod 755 reproducible-zenictra
sha256sum reproducible-zenictra
echo "REPRODUCIBLE RELEASE CHAIN: this host's half is done - the CI verify job owns the cmp"
