#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zenictra is a Linux eBPF tool; no other OS is supported.
#
# zenictra scripts file LOC CHECK (night-cybercryo-3)
#
# Ensures every script under scripts/ (shell AND python, recursive)
# stays under the hard LOC cap. Owner rule (the zyntralium twin,
# NIGHT-lts-2's law carried over): the cap is 1000 lines, and a
# script over the cap SHOULD SPLIT INTO MODULES (the policy's own
# remedy — the split is the fix, the marker below is only the
# honest IOU while it waits; see docs/RULES.md "File size caps" —
# the scripts twin of the 600 no-mercy Rust cap owned by
# check-loc.sh; scripts get the wider budget because a one-shot
# harness legitimately bundles its constants, its stage table, and
# its verdict plumbing, but NO script grows unbounded).
#
# Exemption mechanism: NO hardcoded file list. Instead, each file
# that exceeds 1000 LOC and cannot split the same hour self-declares
# with a marker comment (hash syntax — the sh/py comment convention):
#
#   # LOC_EXEMPT: <one-line justification>
#
# The marker is tracked migration debt: the exemption lives WITH the
# file it exempts, removing it means deleting the comment, and the
# justification is visible at the top of the exempt file.
#
# Usage: scripts/gates/check-scripts-loc.sh [MAX_LINES]
#   MAX_LINES: override the default limit (default: 1000)
#
# Platform: UNIX-only (uses `find`, `wc -l`, `grep`). Not for
# Windows cmd.exe.

set -euo pipefail

MAX_LINES="${1:-1000}"
FAILED=0
FOUND=0
EXEMPT_VIOLATIONS=0

# Marker that a file uses to self-declare an LOC exemption.
# Must be followed by a justification (one line, free-form text).
EXEMPT_MARKER='# LOC_EXEMPT:'

echo "Scripts file line counts (max ${MAX_LINES}):"
echo ""

# Dynamically collect all .sh and .py files under scripts/
# (recursive). No hardcoding — new directories are covered the day
# they land. The */target/* exclusion is defensive only (a cargo
# invocation from a script never runs with cwd inside scripts/).
FILES=$(find scripts -type f \( -name '*.sh' -o -name '*.py' \) \
	-not -path '*/target/*' 2>/dev/null | sort)

if [ -z "$FILES" ]; then
	echo "No scripts found under scripts/"
	exit 0
fi

while IFS= read -r f; do
	LINES=$(wc -l <"$f")
	# The exemption law: a file over the cap passes ONLY with the
	# marker and a one-line justification on the SAME line (a bare
	# marker with nothing after the colon is a malformed IOU and
	# fails).
	EXEMPT=''
	if [ "$LINES" -gt "$MAX_LINES" ]; then
		MARKED=$(grep -F "$EXEMPT_MARKER" "$f" 2>/dev/null | head -1 || true)
		if [ -n "$MARKED" ] && [ "${#MARKED}" -gt "${#EXEMPT_MARKER}" ]; then
			EXEMPT='yes'
		else
			EXEMPT_VIOLATIONS=$((EXEMPT_VIOLATIONS + 1))
		fi
	fi
	if [ -n "$EXEMPT" ]; then
		printf "  %5d  %s  [LOC_EXEMPT]\n" "$LINES" "$f"
	else
		printf "  %5d  %s\n" "$LINES" "$f"
	fi
	if [ -z "$EXEMPT" ] && [ "$LINES" -gt "$MAX_LINES" ]; then
		FAILED=$((FAILED + 1))
		echo "    ^^^ VIOLATES ${MAX_LINES} limit (split it, or carry"
		echo "           the marker with a one-line justification)"
	fi
	FOUND=$((FOUND + 1))
done <<<"$FILES"

echo ""
echo "Total scripts: ${FOUND}"
echo "Files over ${MAX_LINES} (no marker): ${FAILED}"
echo "Malformed exemptions: ${EXEMPT_VIOLATIONS}"

if [ "$FAILED" -gt 0 ] || [ "$EXEMPT_VIOLATIONS" -gt 0 ]; then
	echo ""
	echo "FAIL: ${FAILED} script(s) exceed ${MAX_LINES} lines without a"
	echo "valid exemption marker, ${EXEMPT_VIOLATIONS} malformed marker(s)."
	echo "The remedy is the split; the marker is only the honest IOU."
	exit 1
fi

echo ""
echo "OK: all ${FOUND} scripts are within the ${MAX_LINES}-line cap or"
echo "carry a declared exemption."
exit 0
