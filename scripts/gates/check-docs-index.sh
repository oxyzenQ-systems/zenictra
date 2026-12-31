#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zenictra is a Linux eBPF tool; no other OS is supported.
#
# zenictra docs index gate (night-cybermaster-6, the third read —
# the zyntralium check-audits-index twin, sized to this tree).
#
# The index is the map (docs/README.md); the files are the
# territory. The gate keeps the two equal, two laws:
#
#   1. COMPLETENESS — every tracked page directly under docs/ is
#      linked from docs/README.md by its own file name. The failure
#      mode is real, not theoretical: nine dated records and the
#      dependency ledger sat unindexed for two days because nothing
#      read the directory against the index.
#   2. RESOLUTION — every relative markdown link in a docs page or
#      the root README resolves to a tracked file. A link into a
#      moved or renamed page is a stale pointer the moment it lands.
#
# Absolute links (http:, https:, mailto:) are the web's business and
# are skipped; anchors (#section) are not this gate's to judge.
#
# Usage: bash scripts/gates/check-docs-index.sh
set -uo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT" || exit 1

python3 - <<'PYEOF'
import os
import re
import subprocess
import sys

INDEX = "docs/README.md"
LINK = re.compile(r"\]\(([^)\s]+)\)")


def tracked(*spec):
    out = subprocess.run(
        ["git", "ls-files", "-z", *spec], check=True, capture_output=True
    ).stdout
    return [p.decode("utf-8", "surrogateescape") for p in out.split(b"\0") if p]


findings = []

# ── 1. completeness ────────────────────────────────────────────────────────
index_text = open(INDEX, encoding="utf-8").read()
pages = [
    p for p in tracked("docs")
    if re.fullmatch(r"docs/[^/]+\.md", p) and p != INDEX
]
for page in pages:
    name = page[len("docs/"):]
    if f"]({name})" not in index_text:
        findings.append(f"  unindexed page: {page} (no link in {INDEX})")

# ── 2. resolution ──────────────────────────────────────────────────────────
readers = pages + [INDEX, "README.md"]
for reader in readers:
    if not os.path.isfile(reader):
        continue
    base = os.path.dirname(reader)
    for target in LINK.findall(open(reader, encoding="utf-8").read()):
        if re.match(r"^[a-zA-Z][a-zA-Z0-9+.-]*:", target):
            continue  # an absolute link: the web's business
        path = target.split("#", 1)[0]
        if not path:
            continue  # a bare anchor inside the same page
        if not path.endswith(".md"):
            # A non-page link (a directory, an image, a script): judged
            # by existence alone, relative to the reader.
            candidates = [os.path.normpath(os.path.join(base, path))]
        else:
            # A page link: relative to the reader, or to the root
            # (the root README's docs/x.md shape, also legal inside docs/).
            candidates = [
                os.path.normpath(os.path.join(base, path)),
                os.path.normpath(path),
            ]
        if not any(os.path.isfile(c) for c in candidates):
            findings.append(f"  dangling link: {reader} -> {target}")

if findings:
    print("FAIL: docs-index — the map and the territory disagree:")
    print("\n".join(findings))
    sys.exit(1)
print(f"OK: docs-index - {len(pages)} pages indexed, every relative link resolves")
PYEOF
