#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zenictra is a Linux input-tap tool; no other OS is supported.
#
# wait-for-ci.sh — the publish gate's watcher (night-independent-3,
# semantics corrected to the zylaxion shape in night-independent-4).
# crates-io.yml's gate job runs this BEFORE any publish attempt: the
# estate's law is that a tag never publishes ahead of its own CI —
# the gate polls the tagged commit's BRANCH CI lane (ci.yml) through
# the API and releases only on its green verdict. The tag-event
# lanes (Release, the publish itself, the tag legs) run IN PARALLEL
# with this gate and carry their own verdicts; counting them would
# be self-defeating — the board can never be all-green while the
# gate still polls (the second live run's finding, fixed to the
# sibling's proven shape). A red or timed-out CI lane is a refused
# publish, never a retry-around.
#
# The poll reads the ci.yml runs only, matched by their workflow
# path, not by name: a rename of the lane never silences the gate.
#
# Usage:
#   scripts/release/wait-for-ci.sh --sha <commit> [--timeout 900]
#
# Exit: 0 when the ci.yml run on <sha> is completed success, 1 on
# any failure or on timeout. Requires GITHUB_TOKEN in the env (the
# calling workflow exports the job's own token) and curl/jq-free
# parsing (python3, the runner's own).

set -euo pipefail

SHA=""
TIMEOUT=900
INTERVAL=15
while [ $# -gt 0 ]; do
    case "$1" in
        --sha) SHA="$2"; shift 2 ;;
        --timeout) TIMEOUT="$2"; shift 2 ;;
        *) echo "unknown argument: $1"; exit 2 ;;
    esac
done
[ -n "$SHA" ] || { echo "usage: wait-for-ci.sh --sha <commit> [--timeout 900]"; exit 2; }

REPO="${GITHUB_REPOSITORY:?GITHUB_REPOSITORY must be set by the calling workflow}"
TOKEN="${GITHUB_TOKEN:?GITHUB_TOKEN must be exported by the calling workflow}"
API="https://api.github.com/repos/${REPO}/actions/runs"

echo "wait-for-ci: polling ${REPO} runs on ${SHA:0:7} (budget ${TIMEOUT}s)"
deadline=$(( $(date +%s) + TIMEOUT ))

while :; do
    # The API response is parsed with the runner's python3 - no jq
    # dependency, the same curl retry contract the gates carry.
    verdict="$(curl -fsSL --retry 5 --retry-all-errors \
        --connect-timeout 30 --max-time 120 \
        -H "Authorization: Bearer ${TOKEN}" \
        -H "Accept: application/vnd.github+json" \
        "${API}?head_sha=${SHA}&per_page=100" \
        | python3 -c '
import json, sys
data = json.load(sys.stdin)
runs = data.get("workflow_runs", [])
# The gate waits for the BRANCH CI lane only (the ci.yml run on the
# tagged commit, the zylaxion shape). The other Dragon Guard lanes
# on a tag push run IN PARALLEL with this gate - Release, the
# publish itself, the tag-event legs - so counting them would be
# self-defeating: the board can never be all-green while the gate
# still polls. The tag lanes carry their own verdicts; this gate
# carries one: the code the tag points at passed the branch CI.
family = [r for r in runs if r.get("path") == ".github/workflows/ci.yml"]
if not family:
    print("EMPTY")
else:
    pending = [r for r in family if r.get("status") != "completed"]
    bad = [r for r in family if r.get("status") == "completed" and r.get("conclusion") != "success"]
    if bad:
        for r in bad:
            # The subscripts live OUTSIDE the f-string expressions: a
            # quote inside an f-string expression is a syntax error on
            # every CPython (a backslash escape is banned outright,
            # and pre-3.12 forbids even the bare quote). The first
            # live run died exactly there - the tag-lane bug the
            # first release cut surfaced.
            name = r["name"]
            conclusion = r["conclusion"]
            url = r["html_url"]
            print(f"FAILED {name} ({conclusion}) {url}")
    elif pending:
        print(f"PENDING {len(pending)} lane(s) still running")
    else:
        print(f"GREEN {len(family)} lane(s) success")
')"

    case "$verdict" in
        GREEN*)
            echo "wait-for-ci: ${verdict} on ${SHA:0:7} - the publish gate opens"
            exit 0
            ;;
        EMPTY)
            # The runs may not exist yet in the first seconds after a
            # push; an empty board is a wait, not a verdict.
            echo "wait-for-ci: no Dragon Guard runs visible yet - keep waiting"
            ;;
        FAILED*)
            echo "wait-for-ci: ${verdict}"
            echo "wait-for-ci: the board is red - the publish gate stays shut"
            exit 1
            ;;
        *)
            echo "wait-for-ci: ${verdict}"
            ;;
    esac

    if [ "$(date +%s)" -ge "$deadline" ]; then
        echo "wait-for-ci: the ${TIMEOUT}s budget expired on ${SHA:0:7} - the gate stays shut"
        exit 1
    fi
    sleep "$INTERVAL"
done
