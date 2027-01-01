#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zenictra is a Linux input-tap tool; no other OS is supported.
#
# THE STDOUT WRITER LAW (night-oQs-1)
#
# Every stdout write that can run while the gate is OPEN rides the
# broken-pipe-safe writer (src/output/mod.rs: print_stdout_line and
# print_stdout_raw). A raw println!/print! on a dead reader
# (`zenictra on | head`) panics; the panic unwinds through the player
# loop, and `on`'s cleanup lane never runs — the gate is left open,
# the pid slot stale, the config left 0444. The cosmostrix sibling
# closed the same class behind the same kind of gate.
#
# The lane this gate polices: every file of the player
# (src/commands/player*.rs — the loop and its lanes), and
# src/commands/on.rs from the write that opens the gate to the end of
# the file. Before the gate opens a panic is harmless (nothing is open
# yet), so the earlier lines of `on` are left alone on purpose.
#
# Usage: bash scripts/gates/check-stdout-print.sh
set -uo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "${REPO_ROOT}" || exit 1

RAW='(^|[^a-zA-Z_])(println|print)!\('
HITS=""

for file in src/commands/player.rs src/commands/player_*.rs; do
    [ -f "$file" ] || continue
    found="$(grep -nE "${RAW}" "$file" | sed "s|^|${file}:|" || true)"
    [ -z "$found" ] || HITS="${HITS}${found}"$'\n'
done

# `on` from the gate-opening write to the end of the file: the line
# that reports "opening the gate failed" sits beside that write.
ON_FILE="src/commands/on.rs"
if [ -f "$ON_FILE" ]; then
    gate_line="$(grep -n 'opening the gate failed' "$ON_FILE" | head -1 | cut -d: -f1)"
    if [ -z "$gate_line" ]; then
        echo "FAIL: ${ON_FILE} no longer names the gate-opening write — the stdout gate cannot find its start; fix the marker"
        exit 1
    fi
    found="$(awk -v g="$gate_line" -v f="$ON_FILE" 'NR > g && /(^|[^a-zA-Z_])(println|print)!\(/ { print f ":" NR ": " $0 }' "$ON_FILE")"
    [ -z "$found" ] || HITS="${HITS}${found}"$'\n'
fi

if [ -n "${HITS}" ]; then
    echo "FAIL: raw stdout writes inside the player's open-gate lane — a dead reader panics past the cleanup:"
    printf '%s\n' "${HITS%"$'\n'"}" | sed 's/^/  /' | head -40
    echo "      ride crate::output::print_stdout_line / print_stdout_raw instead"
    exit 1
fi

echo "OK: stdout-writer - every open-gate stdout write rides the broken-pipe-safe writer"
