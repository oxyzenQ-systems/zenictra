#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# OS: Linux only - zenictra is a Linux eBPF tool; no other OS is supported.
#
# The prebuilt eBPF parity check (night-independent-4, the zylaxion
# night-improve-31 gate shape ported).
#
# Guards the ebpf-prebuilt/ lane - the maintainer-built object that
# makes a registry extract (`cargo install zenictra`, the crates.io
# verify build) land a complete binary on a plain stable toolchain
# (cargo's package walk cannot carry the nested ebpf/ package, so
# the registry tarball ships this object instead; provenance:
# ebpf-prebuilt/manifest.toml, written only by
# scripts/dev/regenerate-ebpf-prebuilt.sh).
#
# What is checked, and why each row is load-bearing:
#   1. The manifest and the staged object exist. A missing piece
#      makes build.rs's registry lane panic on every registry build.
#   2. The staged object is a structurally sane ELF (magic + minimum
#      size). A truncated object would embed garbage and fail at
#      aya's load time instead of at build time.
#   3. The manifest [[object]] row matches the file on disk (blake3
#      + size). A tampered or partially refreshed directory fails
#      here instead of shipping an unaccounted artifact.
#   4. The manifest's ebpf_tree_blake3 equals the blake3 over the
#      LC_ALL=C byte-sorted (NUL-separated) b3sum listing of the
#      git-tracked ebpf/ files - the STALENESS killer: any change
#      under ebpf/ (sources, locks, pins, target spec) changes the
#      tree hash, and the gate fails until the lane is regenerated
#      (./scripts/dev/regenerate-ebpf-prebuilt.sh - the one writer).
#      The shipped object can never silently fall behind the sources
#      it claims to carry.
#   5. No tracked file under ebpf/ hides behind an assume-unchanged
#      or skip-worktree flag - the PHANTOM-PIN killer: the tree hash
#      reads on-disk content, so a hidden file's local churn hashes
#      into the pin while the commit stages the old bytes; the pin
#      then passes locally and fails CI's clean checkout.
#   6. The shipped object carries no .BTF/.BTF.ext sections - the
#      CO-RE posture row: no BTF sections means no type-relocation
#      surface in the shipped artifact; the loader resolves the
#      attach BTF id from the running kernel's vmlinux at load time
#      (the tap targets a single exported kernel function and needs
#      no compile-time CO-RE introspection). A future --btf build is
#      a conscious frontier move that must flip this row and the
#      manifest contract in the same commit.
#   7. The toolchain pin and the version mirror: the manifest's
#      toolchain equals ebpf/rust-toolchain.toml's channel, and the
#      manifest [contract] version equals ebpf/Cargo.toml's and the
#      root Cargo.toml's version - the same triple the bump law
#      holds everywhere else.
#
# The digest tool is the pinned reference b3sum (the bootstrap
# installs it beside the build pair); a missing b3sum is a named
# refusal, never a silent pass.
#
# Usage: bash scripts/gates/check-prebuilt-parity.sh
#
# Platform: UNIX-only (uses git, b3sum, stat, od). Not for Windows
# cmd.exe.

set -euo pipefail

# The root-owned __pycache__ wall, shell layer (the zylaxion
# night-cafe-1 law): any interpreter this script spawns inherits
# dont-write-bytecode, so no repo-local bytecode lands beside the
# scripts at any privilege level.
export PYTHONDONTWRITEBYTECODE=1

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT"

# The install locations are not on PATH in every invocation context
# (the pre-commit hook and cron run non-login shells): prepend the
# bootstrap's two bin dirs before any probe.
for bin_dir in "${HOME}/.cargo/bin" "${HOME}/.local/bin"; do
    [ -d "${bin_dir}" ] && PATH="${bin_dir}:${PATH}"
done
export PATH

B3SUM_VERSION="1.8.7"
STAGED_OBJECT="ebpf-prebuilt/zenictra-tap.o"
MANIFEST="ebpf-prebuilt/manifest.toml"

FAILED=0
fail() {
    echo "FAIL: $1"
    FAILED=$((FAILED + 1))
}

# The digest tool gate: both the object row and the tree pin recompute
# blake3 digests, so a wrong or missing b3sum is a hard refusal.
B3SUM_REPORT="$(b3sum --version 2>/dev/null || true)"
if ! printf '%s' "$B3SUM_REPORT" | grep -q "$B3SUM_VERSION"; then
    fail "the digest tool is b3sum ${B3SUM_VERSION} and it is not on PATH ('${B3SUM_REPORT:-no answer}') - one command: ./scripts/dev/bootstrap-ebpf.sh"
    echo ""
    echo "FAIL: $FAILED row(s) out of parity"
    exit 1
fi

# -- Row 1: the lane exists -------------------------------------------
[ -f "$MANIFEST" ] || fail "$MANIFEST is missing - regenerate the lane: ./scripts/dev/regenerate-ebpf-prebuilt.sh"
[ -f "$STAGED_OBJECT" ] || fail "$STAGED_OBJECT is missing - regenerate the lane: ./scripts/dev/regenerate-ebpf-prebuilt.sh"

if [ "$FAILED" -eq 0 ]; then
    # -- Row 2: the staged object is a structurally sane ELF ----------
    MAGIC="$(od -An -tx1 -N4 "$STAGED_OBJECT" | tr -d ' \n')"
    [ "$MAGIC" = "7f454c46" ] ||
        fail "the staged object is not an ELF (magic: $MAGIC) - a truncated or foreign file sits in the lane"
    OBJECT_SIZE="$(stat -c %s "$STAGED_OBJECT")"
    [ "$OBJECT_SIZE" -ge 64 ] ||
        fail "the staged object is ${OBJECT_SIZE} bytes - too small to hold an ELF header"

    # -- Row 3: the manifest [[object]] row matches the file ----------
    PIN_OBJ="$(awk -F'"' '/^blake3 = /{print $2; exit}' "$MANIFEST")"
    PIN_SIZE="$(awk -F' = ' '/^size = /{print $2; exit}' "$MANIFEST")"
    STAGED_SHA="$(b3sum "$STAGED_OBJECT" | awk '{print $1}')"
    [ -n "$PIN_OBJ" ] || fail "the manifest carries no [[object]] blake3 pin"
    [ -n "$PIN_SIZE" ] || fail "the manifest carries no [[object]] size pin"
    if [ -n "$PIN_OBJ" ] && [ "$STAGED_SHA" != "$PIN_OBJ" ]; then
        fail "the staged object is not the pinned object bytes ($PIN_OBJ -> $STAGED_SHA) - a tampered or half-refreshed lane"
    fi
    if [ -n "$PIN_SIZE" ] && [ "$OBJECT_SIZE" != "$PIN_SIZE" ]; then
        fail "the staged object size no longer matches the pin ($PIN_SIZE -> $OBJECT_SIZE)"
    fi

    # -- Row 4: the tree pin is the staleness killer ------------------
    TREE_NOW="$(git ls-files -z -- ebpf/ | LC_ALL=C sort -z | xargs -0 -r b3sum | b3sum | awk '{print $1}')"
    PIN_TREE="$(awk -F'"' '/^ebpf_tree_blake3 = /{print $2; exit}' "$MANIFEST")"
    [ -n "$PIN_TREE" ] || fail "the manifest carries no ebpf_tree_blake3 pin"
    if [ -n "$PIN_TREE" ] && [ "$TREE_NOW" != "$PIN_TREE" ]; then
        fail "manifest ebpf_tree_blake3 lags the ebpf/ tree ($PIN_TREE -> $TREE_NOW) - regenerate: ./scripts/dev/regenerate-ebpf-prebuilt.sh"
    fi

    # -- Row 5: the phantom-pin killer --------------------------------
    PHANTOMS="$(git ls-files -v -- ebpf/ | grep -c '^[aS]' || true)"
    [ "$PHANTOMS" -eq 0 ] ||
        fail "$PHANTOMS tracked ebpf/ file(s) carry assume-unchanged/skip-worktree flags - the tree pin reads bytes the commit would not stage"

    # -- Row 6: the CO-RE posture (no BTF sections in the artifact) ---
    if grep -aq '.BTF' "$STAGED_OBJECT"; then
        fail "the staged object carries .BTF sections - the shipped artifact must stay BTF-free (the CO-RE posture row); flip this row, the manifest contract, and the docs in the same commit if the build lane consciously changes"
    fi

    # -- Row 7: the toolchain pin and the version mirror --------------
    PIN_TOOLCHAIN="$(awk -F'"' '/^toolchain = /{print $2; exit}' "$MANIFEST")"
    TREE_TOOLCHAIN="$(awk -F'"' '/^channel/{print $2; exit}' ebpf/rust-toolchain.toml)"
    [ -n "$PIN_TOOLCHAIN" ] || fail "the manifest carries no toolchain pin"
    if [ -n "$PIN_TOOLCHAIN" ] && [ "$TREE_TOOLCHAIN" != "$PIN_TOOLCHAIN" ]; then
        fail "manifest toolchain lags ebpf/rust-toolchain.toml ($PIN_TOOLCHAIN -> $TREE_TOOLCHAIN)"
    fi
    MANIFEST_VERSION="$(awk -F'"' '/^version = /{print $2; exit}' "$MANIFEST")"
    TREE_VERSION="$(awk -F'"' '/^version = /{print $2; exit}' ebpf/Cargo.toml)"
    ROOT_VERSION="$(awk -F'"' '/^version = /{print $2; exit}' Cargo.toml)"
    [ -n "$MANIFEST_VERSION" ] || fail "the manifest carries no [contract] version"
    if [ -n "$MANIFEST_VERSION" ] && [ "$MANIFEST_VERSION" != "$TREE_VERSION" ]; then
        fail "manifest [contract] version lags ebpf/Cargo.toml ($MANIFEST_VERSION -> $TREE_VERSION)"
    fi
    if [ -n "$MANIFEST_VERSION" ] && [ "$ROOT_VERSION" != "$TREE_VERSION" ]; then
        fail "the version mirror is broken - root Cargo.toml ($ROOT_VERSION) != ebpf/Cargo.toml ($TREE_VERSION)"
    fi
fi

echo ""
if [ "$FAILED" -gt 0 ]; then
    echo "FAIL: $FAILED row(s) out of parity - the registry lane must not ship in this state"
    exit 1
else
    echo "OK: the prebuilt lane matches the ebpf/ tree, the pins hold, and the artifact is BTF-free"
    exit 0
fi
