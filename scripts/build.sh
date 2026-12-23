#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zenictra is a Linux eBPF tool; no other OS is supported.
#
# zenictra build gatekeeper — local CI before commit/push.
# Usage:
#   ./scripts/build.sh check-all [-q]
#   ./scripts/build.sh miri [--filter <pat>] [--no-install] [--full]
#
# check-all runs five checks in order:
#   1. cargo fmt --check   — formatting must be clean.
#   2. cargo clippy        — zero warnings allowed (-D warnings).
#   3. cargo test          — all unit + doc tests must pass.
#   4. cargo audit         — supply-chain CVE scan, over every tracked
#                            Cargo.lock. Optional: a missing
#                            cargo-audit warns and skips instead of
#                            failing, so a fresh dev environment is
#                            usable. Enable it with:
#                              cargo install cargo-audit
#   5. cargo deny          — the graph gate (deny.toml): the serde
#                            family tripwire, the crates.io-only
#                            sources law, the wildcard refusal. The
#                            same soft-skip-when-absent contract as
#                            cargo-audit (the hard verdict lives in
#                            the Security Audit CI lane). Enable it
#                            with:  cargo install cargo-deny
#
# The eBPF boundary (the stable/nightly law, M0 shape): the ebpf/
# crate under ebpf/ is a detached workspace on its own dated nightly
# pin, and the ROOT manifest never resolves it — the stable lane's
# resolution stays stable-only. Since the M0 loader (build.rs), the
# root build DOES stage the eBPF object: build.rs drives a NESTED
# cargo invocation (rustup run <pin> cargo, cwd inside ebpf/) and
# embeds the built object into the binary — so this gate needs the
# eBPF prerequisites too (./scripts/dev/bootstrap-ebpf.sh), and a
# first-ever run pays the nested build (~1 min; the ebpf/target
# cache makes every later run fast). The standalone lane still
# exists unchanged:   cd ebpf && cargo build --release
# and CI (Dragon Guard) proves both lanes on every push.
#
# -q / --quiet is the essentials-only shape: the per-step banners
# are suppressed, verdict-bearing lines still emit. A quiet run
# that ends silently is a green run.
#
# miri (night-independent-2, the zylaxion runner shape ported):
# the undefined-behavior verification of the pure-Rust test
# families. The runner logic lives in scripts/lib/miri.sh (the
# audited-families list, the admission law, the stamp file
# target/miri-stamp) - one implementation, two surfaces: a
# contributor runs this same command locally that CI runs
# (.github/workflows/miri.yml installs the nightly + miri
# toolchain and calls this runner with --no-install). A stamp
# banner rides every invocation: VERIFIED / STALE / FAILED /
# NEVER RUN, read from the same file CI's verdict writes.

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
WORKSPACE_ROOT="${SCRIPT_DIR}/.."
MANIFEST="${WORKSPACE_ROOT}/Cargo.toml"

MODE="${1:---check-all}"
QUIET=0

case "$MODE" in
    check-all | --check-all)
        # Accept the bare `check-all` spelling next to the historical
        # `--check-all` so muscle memory and docs written for either
        # spelling work unchanged.
        shift || true
        ;;
    miri)
        # The Miri UB verification runner (the logic lives in
        # scripts/lib/miri.sh; this branch owns the flag parsing).
        shift || true
        while [ "$#" -gt 0 ]; do
            case "$1" in
            --filter)
                [ "$#" -ge 2 ] || {
                    echo "Usage: miri --filter <pattern>" >&2
                    exit 2
                }
                MIRI_FILTER="$2"
                shift 2
                ;;
            --no-install)
                MIRI_NO_INSTALL=1
                shift
                ;;
            --full)
                MIRI_FULL=1
                shift
                ;;
            *)
                echo "Usage: ./scripts/build.sh check-all [-q] | miri [--filter <pat>] [--no-install] [--full]" >&2
                exit 2
                ;;
            esac
        done
        ;;
    *)
        echo "Usage: ./scripts/build.sh check-all [-q] | miri [--filter <pat>] [--no-install] [--full]" >&2
        exit 1
        ;;
esac

# The quiet flag rides the second position: `check-all -q`.
if [ "${1:-}" = "-q" ] || [ "${1:-}" = "--quiet" ]; then
    QUIET=1
fi

# The Miri module rides every invocation: the stamp banner (quiet
# under -q) and, in miri mode, the audited-scope run itself. One
# implementation, two surfaces - the contributor and CI share it.
. "${SCRIPT_DIR}/lib/miri.sh"
if [ "$MODE" = "miri" ]; then
    run_miri
    exit 0
fi
show_miri_status

banner() {
    # Verdict-bearing lines always emit; step banners honor -q.
    if [ "$QUIET" -eq 0 ]; then
        echo "$1"
    fi
}

banner "==> [1/4] cargo fmt --check"
cargo fmt --manifest-path "$MANIFEST" --all -- --check

banner "==> [2/4] cargo clippy"
cargo clippy --manifest-path "$MANIFEST" --all-targets --all-features -- -D warnings

banner "==> [3/4] cargo test"
if [ "$QUIET" -eq 1 ]; then
    cargo test --manifest-path "$MANIFEST" --quiet
else
    cargo test --manifest-path "$MANIFEST"
fi

banner "==> [4/5] cargo audit (supply-chain CVE scan)"
if command -v cargo-audit >/dev/null 2>&1; then
    # Run cargo-audit against EVERY tracked Cargo.lock (root and
    # ebpf/) — the same surface CI owns, so the local gate can never
    # certify a tree a sibling lock is poisoning. `cargo audit` does
    # NOT accept --manifest-path — the --file flag names each lock
    # from the workspace root.
    while IFS= read -r -d '' lock; do
        echo "    auditing ${lock}"
        (cd "$WORKSPACE_ROOT" && cargo audit --file "$lock")
    done < <(git -C "$WORKSPACE_ROOT" ls-files -z -- '*Cargo.lock')
    echo "    OK  no vulnerabilities found."
else
    echo "    WARNING  cargo-audit not installed, skipping security scan."
    echo "    Install with:  cargo install cargo-audit"
    echo "    Then re-run:   ./scripts/build.sh check-all"
fi

banner "==> [5/5] cargo deny (the graph gate)"
if command -v cargo-deny >/dev/null 2>&1; then
    # --locked is a global flag on cargo-deny: the gate reads the
    # committed lockfile and never resolves a fresh one mid-verdict.
    # advisories (yanked), bans (the serde family tripwire,
    # wildcards, the monomorphic-version law), licenses (the
    # permissive-only axis, night-cybergym-2), sources
    # (crates.io-only) — deny.toml is the law's home. The detached
    # ebpf/ workspace is resolved by a different law:
    # scripts/gates/check-dep-bans.sh (gate-keepers section 8).
    (cd "$WORKSPACE_ROOT" && cargo deny --locked check advisories bans licenses sources)
    echo "    OK  the graph shape holds."
else
    echo "    WARNING  cargo-deny not installed, skipping the graph gate."
    echo "    Install with:  cargo install cargo-deny"
    echo "    Then re-run:   ./scripts/build.sh check-all"
fi

banner "==> All checks passed."
