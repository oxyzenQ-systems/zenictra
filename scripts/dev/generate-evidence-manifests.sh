#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zenictra is a Linux eBPF tool; no other OS is supported.
#
# zenictra IP-EVIDENCE SHA-256 MANIFEST GENERATOR
#
# Regenerates the evidence manifest under IP-EVIDENCE/manifests/
# (SHA256SUMS, the owner's single standard digest since
# night-critical-estate-2) over every evidence file except the
# manifest itself. The former three-lane set (BLAKE3, SHA-512,
# SHAKE256) verified the same bytes three ways; one standard digest
# from the platform's own coreutils verifies them once, and a
# second sidecar format would need an interoperability requirement
# the project does not have.
#
# The governance standard (docs/MASTER-ASSET-GOVERNANCE.md, section 5)
# requires recalculating the manifest whenever an evidence file
# changes; this script is the one recalculation recipe, so a hand-
# edited manifest can never drift from the bytes it covers.
#
# Manifest format: pure `DIGEST  RELATIVE-PATH` lines, paths relative
# to IP-EVIDENCE/, sorted byte-wise (LC_ALL=C) for stable diffs. No
# comment lines - `sha256sum -c` reads the file verbatim, and the
# format contract lives in the gate
# (scripts/gates/check-evidence-hashes.sh) and IP-EVIDENCE/README.md.
#
# Usage: run from the repository root:
#   bash scripts/dev/generate-evidence-manifests.sh
#
# Platform: UNIX-only (sha256sum). Not for Windows.


if ! command -v sha256sum >/dev/null 2>&1; then
	echo "FAIL: sha256sum not on PATH - the manifest lane needs coreutils' own sha256sum."
	exit 1
fi

cd IP-EVIDENCE || exit 1
# The manifests directory exists in the tree; a fresh checkout of a
# commit that removed the last manifest can leave it absent, and the
# one writer must be able to recreate its own output seat.
mkdir -p manifests

# The covered set: every evidence file, the manifest excluded, byte-sorted.
FILES=$(find . -type f ! -path './manifests/*' | sed 's|^\./||' | LC_ALL=C sort)
if [ -z "${FILES}" ]; then
	echo "FAIL: no evidence files under IP-EVIDENCE/ - refusing to write"
	echo "an empty manifest (an empty lane would verify nothing)."
	exit 1
fi

# The SHA-256 lane - coreutils' own sha256sum, the standard's digest.
# Intentional word splitting: FILES is the newline-sorted file list.
# shellcheck disable=SC2086
sha256sum ${FILES} >manifests/SHA256SUMS

echo "OK: manifests/SHA256SUMS regenerated over $(printf '%s\n' "${FILES}" | wc -l) evidence files:"
echo "  manifests/SHA256SUMS"
