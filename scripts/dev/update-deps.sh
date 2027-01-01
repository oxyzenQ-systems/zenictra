#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zenictra is a Linux eBPF tool; no other OS is
# supported (the recipe is git + cargo + coreutils).
#
# update-deps.sh (night-independent-2, the zylaxion recipe ported) —
# refresh EVERY Cargo.lock in the repo, not just the root one. The
# weekly lane (oQs Guard - Dependency Maintenance) must never run
# a bare root-only `cargo update`: the ebpf/ workspace and the fuzz/
# workspace each carry their own lock, and a root-only refresh lets
# exactly those two drift silently. This script auto-detects every
# tracked manifest (git ls-files, so generated and target/ manifests
# are excluded by construction) and runs `cargo update` in each
# workspace directory.
#
# The toolchain note: every lock refresh resolves the toolchain the
# manifest beside it pins - the root's rust-toolchain.toml (the stable pin)
# and the ebpf/'s dated nightly. The maintenance workflow installs
# the stable pin and runs the eBPF bootstrap BEFORE this script, so
# every resolution rides an installed toolchain; the script itself
# adds ~/.cargo/bin and ~/.local/bin to PATH because cron runs
# non-login shells.
#
# The ebpf caveat (night-oQs-1's second pass - this line once said
# the tree had NO prebuilt lane): the committed prebuilt lane exists
# (ebpf-prebuilt/, night-independent-4) and its manifest pins the
# ebpf/ tree by digest, ebpf/Cargo.lock included. A refresh that
# moves that lock therefore lags the tree pin, and the parity gate
# reds this lane by name until scripts/dev/regenerate-ebpf-prebuilt.sh
# has rewritten the manifest - deliberately NOT automatic here: a
# rebuilt kernel payload inside an auto-merging lane is the owner's
# word (audit-night-oQs-1.md, section 5, item 2). The version mirror
# (gate-keepers section 4) stays the provenance law.
#
# Usage: scripts/dev/update-deps.sh
# Exit codes: 0 all locks refreshed; 1 a cargo update failed.
#
set -euo pipefail
cd "$(dirname "$0")/../.." # repo root

# The toolchains live outside the default PATH in some invocation
# contexts (cron runs non-login shells): the bootstrap installs cargo
# tools into ~/.cargo/bin and bpf-linker into ~/.local/bin.
for bin_dir in "${HOME}/.cargo/bin" "${HOME}/.local/bin"; do
    [ -d "${bin_dir}" ] && PATH="${bin_dir}:${PATH}"
done
export PATH

# Every tracked manifest is its own lock surface (the root package,
# fuzz/, ebpf/). git ls-files is the source of truth: only manifests
# the repo actually tracks get refreshed, and build outputs never
# leak into the list. The list stays null-delimited end to end: a
# future manifest under a directory whose name carries whitespace
# survives the iteration intact - a newline-joined list would split
# the path and run cargo update against the wrong directory.
manifest_count=0
while IFS= read -r -d '' manifest; do
    manifest_count=$((manifest_count + 1))
    dir=$(dirname "$manifest")
    echo "update-deps: cargo update in ${dir}"
    (cd "$dir" && cargo update)
done < <(git ls-files -z -- '*Cargo.toml' | LC_ALL=C sort -z)

echo "update-deps: ${manifest_count} manifest(s) refreshed"
