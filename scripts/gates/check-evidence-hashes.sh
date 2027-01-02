#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zenictra is a Linux eBPF tool; no other OS is supported.
#
# IP-EVIDENCE SHA-256 AND MASTER-IMMUTABILITY CHECK
#
# The enforcement seat of the asset-governance standard
# (docs/MASTER-ASSET-GOVERNANCE.md): the owner-approved master is
# frozen for the project's lifetime, and the evidence system under
# IP-EVIDENCE/ carries its provenance under one hash lane
# (IP-EVIDENCE/manifests/SHA256SUMS, coreutils' sha256sum - the
# owner's single standard digest since night-critical-estate-2,
# which retired the three-lane BLAKE3 / SHA-512 / SHAKE256 set).
# This gate verifies, in order:
#
#   1. the evidence structure is present (the raw pick, the selected
#      master, the prose records, the manifest, the timeline, the
#      README);
#   2. the SHA-256 lane verifies (sha256sum -c);
#   3. the coverage law: the manifest's path set EQUALS the tracked
#      evidence files (a row deleted from the manifest verified
#      green while the file it named stood unhashed - night-oQs-1);
#   4. the selected master stays byte-identical to the active asset
#      - an edit to either copy of the frozen master turns the build
#      red here, which is the freeze working as a rule instead of a
#      sentence.
#
# The manifest must be pure `DIGEST  RELATIVE-PATH` lines (paths
# relative to IP-EVIDENCE/, byte-sorted); the one recalculation
# recipe is scripts/dev/generate-evidence-manifests.sh, and a hand-
# edited manifest that disagrees with the bytes fails here.
#
# Usage: bash scripts/gates/check-evidence-hashes.sh
# Platform: UNIX-only (sha256sum, cmp). Not for Windows.

set -euo pipefail

EVIDENCE_DIR="IP-EVIDENCE"
SELECTED="02-selected-master/zenictra-original-logo-2027.png"
ACTIVE_ASSET="assets/zenictra-original-logo-2027.png"
MANIFEST="${EVIDENCE_DIR}/manifests/SHA256SUMS"

FAILED=0

fail_line() {
	echo "  FAIL: $1"
	FAILED=1
}

# 1. The structure. A missing piece is a finding, not a re-creation:
# the evidence set is deliberately this exact list.
for required in \
	"${EVIDENCE_DIR}/00-original-master/zenictra-logo-master.png" \
	"${EVIDENCE_DIR}/${SELECTED}" \
	"${EVIDENCE_DIR}/03-human-design-contributions/HUMAN-RECORD.md" \
	"${EVIDENCE_DIR}/04-prompts-and-decisions/DECISIONS.md" \
	"${EVIDENCE_DIR}/05-source-files/CONVERSION.md" \
	"${MANIFEST}" \
	"${EVIDENCE_DIR}/timeline.md" \
	"${EVIDENCE_DIR}/README.md" \
	"${ACTIVE_ASSET}"; do
	if [ ! -f "${required}" ]; then
		fail_line "evidence structure missing: ${required}"
	fi
done
if [ "${FAILED}" -eq 1 ]; then
	echo "FAIL: the evidence structure is incomplete (every file in the"
	echo "  standard's layout must exist; restore it or regenerate the"
	echo "  manifest after a documented, owner-approved change)."
	exit 1
fi
echo "  evidence structure: 7 files + the active master present"

# 2. The SHA-256 lane. sha256sum resolves manifest paths against the
# current directory, so the check runs from IP-EVIDENCE/, the same
# base the generator wrote the paths against. The count is READ from
# the manifest (night-oQs-1: it used to be a literal, so a manifest
# that lost a row still printed a full house).
SHA_ROWS="$(wc -l < "${MANIFEST}")"
if (cd "${EVIDENCE_DIR}" && sha256sum -c --quiet manifests/SHA256SUMS); then
	echo "  SHA-256 lane: ${SHA_ROWS}/${SHA_ROWS} files OK"
else
	if ! (cd "${EVIDENCE_DIR}" && sha256sum -c manifests/SHA256SUMS >/dev/null); then
		(cd "${EVIDENCE_DIR}" && sha256sum -c manifests/SHA256SUMS 2>/dev/null | grep -v ': OK$') | sed 's/^/    /'
	fi
	fail_line "SHA-256 lane mismatch - regenerate with scripts/dev/generate-evidence-manifests.sh after a documented change, or restore the bytes"
fi

# 3. The coverage law (night-oQs-1): the lane above verifies the
# rows the manifest CARRIES, so a row deleted from the manifest
# verifies green while the file it names stands unhashed. The
# covered set - the manifest's paths - must EQUAL the tracked
# evidence files: everything under IP-EVIDENCE/ but the manifests
# directory itself.
COVERED="$(awk 'NF { print $2 }' "${MANIFEST}" | sort)"
TRACKED="$(git ls-files "${EVIDENCE_DIR}" | grep -v "^${EVIDENCE_DIR}/manifests/" | sed "s|^${EVIDENCE_DIR}/||" | sort)"
if [ "${COVERED}" = "${TRACKED}" ]; then
	echo "  coverage: every tracked evidence file is hashed ($(printf '%s\n' "${COVERED}" | wc -l) files, one path set)"
else
	fail_line "coverage - the manifest and the tracked evidence files disagree:"
	diff <(printf '%s\n' "${TRACKED}") <(printf '%s\n' "${COVERED}") | sed 's/^/    /'
fi

# 4. The frozen master's byte identity with the active asset.
if cmp -s "${EVIDENCE_DIR}/${SELECTED}" "${ACTIVE_ASSET}"; then
	echo "  master immutability: evidence copy == active asset (byte-identical)"
else
	fail_line "the frozen master diverged from the active asset - the governance standard forbids editing either; restore both to the approved bytes"
fi

if [ "${FAILED}" -eq 1 ]; then
	echo ""
	echo "FAIL: the evidence system disagrees with itself or with the"
	echo "  frozen master. The freeze is enforced: fix the bytes back to"
	echo "  the approved state (or regenerate the manifest through the one"
	echo "  recipe after a documented, owner-approved identity change)."
	exit 1
fi

echo ""
echo "OK: the SHA-256 lane verifies and the frozen master is intact."
exit 0
