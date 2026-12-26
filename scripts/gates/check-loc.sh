#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zenictra is a Linux eBPF tool; no other OS is supported.
#
# ZENICTRA RUST SOURCE FILE LOC CHECK (night-cybercryo-3)
#
# Ensures every Rust source file in the tree stays under the hard LOC
# cap. Owner rule (the zyntralium twin, NIGHT-improve-44's no-mercy
# era carried over): the cap is 600 lines, it applies to EVERY
# tracked *.rs file ANYWHERE in the tree — the checker autodetects
# the file type and walks the whole git index, not a hand-listed
# directory set (src/ and test/ and build.rs are one scope; the
# tree-wide walk covers ebpf/src/**, build/**, and any future .rs
# home the day it lands). NO file is exempt: over the cap means
# SPLIT, the same hour, no marker, no mercy (the owner's wording),
# with precision kept (the split is a pure move, gates green in
# between).
#
# The src/ root single-file policy rides the same walk (the
# cosmostrix Single-File Policy convention): src/ root holds exactly
# ONE .rs file, main.rs. Every other module lives in its subsystem
# directory as dir/mod.rs. Same scope, same walk, one more
# invariant.
#
# Usage: scripts/gates/check-loc.sh [MAX_LINES]
#   MAX_LINES: override the default limit (default: 600)
#
# Platform: UNIX-only (uses `git`, `wc -l`). Not for Windows cmd.exe.

set -euo pipefail

MAX_LINES="${1:-600}"
FAILED=0
FOUND=0

# ── src/ root single-file policy ────────────────────────────────────────────
# Checked FIRST: a stray root module is a layout failure, not a size
# one — it fails before any line is counted.
ROOT_STRAYS=$(find src -maxdepth 1 -name '*.rs' ! -name 'main.rs' 2>/dev/null || true)
if [ -n "$ROOT_STRAYS" ]; then
	echo "FAIL: src/ root must contain only main.rs (single-file policy)."
	echo "Stray root module(s) found:"
	while IFS= read -r stray; do
		echo "    ${stray}"
	done <<<"$ROOT_STRAYS"
	echo ""
	echo "Move each into its subsystem directory (dir/mod.rs style):"
	echo "    git mv src/<module>.rs src/<module>/mod.rs"
	echo "(a moved module's relative #[path] wirings gain one ../ level)"
	exit 1
fi

echo "Rust source file line counts, tree-wide by type (max ${MAX_LINES}):"
echo ""

# Autodetect by FILE TYPE, not by directory. Every git-tracked *.rs
# file anywhere in the repo (plus untracked-but-present, respecting
# .gitignore, so a new over-cap file fails BEFORE the commit — the
# pre-commit proxy parity discipline). Cargo build dirs are excluded
# by .gitignore already; the guard below is defensive.
FILES=$(git ls-files --cached --others --exclude-standard -- '*.rs' 2>/dev/null |
	grep -v -E '^(target|ebpf/target|fuzz/target)/' | sort)

if [ -z "$FILES" ]; then
	echo "No .rs files found in the tree"
	exit 0
fi

# Compute and display line counts sorted descending
while IFS= read -r f; do
	LINES=$(wc -l <"$f")
	printf "  %5d  %s\n" "$LINES" "$f"
	if [ "$LINES" -gt "$MAX_LINES" ]; then
		FAILED=$((FAILED + 1))
		echo "    ^^^ VIOLATES ${MAX_LINES} limit (the no-mercy law:"
		echo "           over the cap means SPLIT, precision kept)"
	fi
	FOUND=$((FOUND + 1))
done <<<"$FILES"

echo ""
echo "Total files: ${FOUND}"
echo "Files over ${MAX_LINES}: ${FAILED} (the 600-era law: zero allowed)"

if [ "$FAILED" -gt 0 ]; then
	echo ""
	echo "FAIL: ${FAILED} file(s) exceed ${MAX_LINES} lines."
	echo "The rule: no exemptions, no markers — split the file into"
	echo "modules (a pure move, gates green in between)."
	exit 1
fi

echo ""
echo "OK: all ${FOUND} .rs files are within the ${MAX_LINES}-line cap."
exit 0
