#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zenictra is a Linux eBPF tool; no other OS is supported.
#
# zenictra commit-time gate (night-independent-2, the zylaxion
# commit-gate shape sized to this repo).
#
# The commit-time arm of the estate's gates. git requires the hook at
# .githooks/pre-commit (core.hooksPath=.githooks, self-installed by
# gate-keepers.sh section 0), and the shim execs THIS script - so
# every commit on the clone runs the commit gate even when the
# wholesale gates are forgotten. The wholesale push-time gates
# (gate-keepers.sh, CI) stay the real verdict; this arm catches the
# drift the moment a commit is created.
#
# What it enforces at the moment a commit is created (the local facts
# this machine can always prove, fail-closed):
#
#   1. The version mirror + MSRV pairing (the gate-keepers section-4
#      law, re-checked at commit time: root Cargo.toml version ==
#      ebpf/Cargo.toml version, rust-version == the stable channel
#      pin).
#   2. The staged permissions law (the gate-keepers section-2 law,
#      staged-file scoped: a staged *.sh must be executable with a
#      shebang; a staged non-script must not be executable - the
#      644/755 contract cannot be broken by a commit that stages a
#      wrong mode).
#   3. The actions-pin freshness sweep (ADVISORY by default - the
#      delegated verdict of scripts/gates/check-actions-pins.sh, warn
#      mode: pin freshness is a REMOTE fact that needs the network,
#      and a gate that blocks a commit on facts it cannot reach would
#      be a dishonest gate).
#
# The zenictra shape note: the commit gate arms the prebuilt lane's
# --check verdict as an ADVISORY row (warn mode, like the actions
# pin sweep below) — the ebpf-prebuilt/ lane serves the REGISTRY
# lane only (a git checkout source-builds; the wholesale gate runs
# the full parity battery on every push), and its verdict needs the
# pinned b3sum, which a fresh clone may not carry yet. An honest
# skip is reported, never silent: the wholesale gate is the real
# verdict.
#
# The escape hatch is git's own --no-verify (skips any local hook - a
# git contract, not a hole here: the wholesale push gate and CI still
# block the push).
#
# Usage:
#   bash scripts/gates/check-commit-gate.sh    # same checks, preview
set -uo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT"

GATE_FAILED=0

# ── 1. the version mirror + MSRV pairing (local fact, fail-closed) ────────
STABLE_PIN="$(sed -n 's/^[[:space:]]*channel[[:space:]]*=[[:space:]]*"\([^"]*\)".*/\1/p' rust-toolchain.toml | head -n 1)"
ROOT_VERSION="$(sed -n 's/^version = "\([^"]*\)".*/\1/p' Cargo.toml | head -n 1)"
EBPF_VERSION="$(sed -n 's/^version = "\([^"]*\)".*/\1/p' ebpf/Cargo.toml | head -n 1)"
RUST_VERSION="$(sed -n 's/^rust-version = "\([^"]*\)".*/\1/p' Cargo.toml | head -n 1)"

if [ "$ROOT_VERSION" != "$EBPF_VERSION" ]; then
    echo "FAIL: version mirror broken: root ${ROOT_VERSION} vs ebpf ${EBPF_VERSION}"
    GATE_FAILED=1
fi
if [ "$RUST_VERSION" != "$STABLE_PIN" ]; then
    echo "FAIL: MSRV pairing broken: rust-version ${RUST_VERSION} vs channel ${STABLE_PIN}"
    GATE_FAILED=1
fi
if [ "$GATE_FAILED" -eq 0 ]; then
    echo "OK: version mirror intact (${ROOT_VERSION}), MSRV pairing intact (${RUST_VERSION})"
fi

# ── 2. the staged permissions law (local fact, fail-closed) ───────────────
staged_bad=0
while IFS= read -r -d '' path; do
    [ -f "$path" ] || continue
    case "$path" in
    *.sh)
        if [ ! -x "$path" ]; then
            echo "FAIL: staged ${path}: a shell script must stay executable (755)"
            staged_bad=1
        elif [ "$(head -c 2 "$path" 2>/dev/null)" != '#!' ]; then
            echo "FAIL: staged ${path}: 755 without a shebang on the first line"
            staged_bad=1
        fi
        ;;
    .githooks/pre-commit | .githooks/commit-msg)
        # The named extension-less exceptions: git requires its hooks
        # at .githooks/<name> with no extension, executable
        # (night-independent-2, the zylaxion commit-gate shape; the
        # commit-msg shim joined at night-cybermaster-2).
        if [ ! -x "$path" ]; then
            echo "FAIL: staged ${path}: a git hook must stay executable (755)"
            staged_bad=1
        fi
        ;;
    *)
        if [ -x "$path" ]; then
            echo "FAIL: staged ${path}: only shell scripts may carry 755 (the 644 law)"
            staged_bad=1
        fi
        ;;
    esac
done < <(git diff --cached --name-only -z)

if [ "$staged_bad" -ne 0 ]; then
    GATE_FAILED=1
else
    echo "OK: staged permissions hold the 644/755 contract"
fi

# ── 3. the prebuilt lane verdict (advisory, warn mode) ────────────────
# The registry lane's pins, re-checked at commit time when the digest
# tool is present. An advisory row: a stale lane here is caught for
# sure by the wholesale gate (gate-keepers section 13) on push.
if bash scripts/dev/regenerate-ebpf-prebuilt.sh --check; then
    :
else
    echo "WARN: the prebuilt lane is stale or unreadable (advisory) - regenerate: ./scripts/dev/regenerate-ebpf-prebuilt.sh"
fi

# ── 4. the actions-pin freshness sweep (advisory, warn mode) ─────────────
if ! bash scripts/gates/check-actions-pins.sh; then
    GATE_FAILED=1
fi

if [ "$GATE_FAILED" -ne 0 ]; then
    echo "FAIL: commit gate - the tree is not committable in this state"
    exit 1
fi

echo "OK: commit gate - the mirror holds, the staged modes hold, the pin sweep reported"
