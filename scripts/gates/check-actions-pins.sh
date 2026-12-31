#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zenictra is a Linux eBPF tool; no other OS is supported.
#
# zenictra actions-pin health check (night-independent-2, the zylaxion
# engine's final form sized to this repo)
#
# The actions-pin freshness contract: every `uses:` pin in
# .github/workflows/ carries a release-commit SHA, and THIS script is
# the one engine that reads that freshness against upstream - the
# same SHA-pins law docs/RULES.md names, given its automatic seat.
#
# Version truth: GitHub releases/latest (stable releases only), with
# the newest tag ref resolved to its commit. The pin's identity is
# the SHA: a pin sitting on the latest release commit is CURRENT in
# every form its comment token takes.
#
# Honesty rules (the estate lineage): a verdict that cannot be
# reached (offline, rate limit, unparsable answer) is an honest SKIP
# - never a fake "current", and never a block. Only a fully parsed
# behind-verdict can block (strict). Pin freshness is a REMOTE fact;
# a gate that blocks a commit on facts it cannot reach would be a
# dishonest gate.
#
# Speed contract: a read must not wait on the network twice. The
# CURRENT verdicts are cached under the git dir
# (zenictra/actions-pins/cache.json) keyed on the workflows' content
# hash with a TTL (upstream releases re-check even without edits);
# every non-CURRENT verdict re-resolves live every run - upstream
# truth can move under a TTL-old cache.
#
# The moving-tag exception is a workflow-header law, not this
# engine's: github/codeql-action rides @v4 on purpose (its value is
# tracking the current analyzers). This engine sweeps SHA pins only;
# a moving tag is invisible to it by construction.
#
# Modes (off | warn | strict; default warn):
#   ZENICTRA_ACTIONS_HEALTH                 one-shot, beats git config
#   git config zenictra.actionsHealthCheck  repo-local, persistent
#
# Tunables (env, optional):
#   ZENICTRA_ACTIONS_HEALTH_TTL       cache seconds (default 21600 = 6h)
#   GITHUB_TOKEN / GH_TOKEN           authenticated API reads (1000
#                                     req/hour instead of the shared
#                                     60/h pool); when absent the
#                                     reads go unauthenticated and a
#                                     rate-limited read is an honest
#                                     SKIP
#
# Usage:
#   bash scripts/gates/check-actions-pins.sh   # read (warn default)
# Exit codes: 0 healthy or honest skip or warn mode; 1 known-stale
# block (strict only); 2 indeterminate - never blocks, never heals.

set -uo pipefail

export PYTHONDONTWRITEBYTECODE=1

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT"

MODE="${ZENICTRA_ACTIONS_HEALTH:-}"
if [ -z "$MODE" ]; then
    MODE="$(git config --local --get zenictra.actionsHealthCheck 2>/dev/null || echo warn)"
fi
case "$MODE" in
off)
    echo "[actions-pins] off (ZENICTRA_ACTIONS_HEALTH / git config) - skipped by contract"
    exit 0
    ;;
warn | strict) ;;
*)
    echo "[actions-pins] unknown mode '${MODE}' - honest skip, nothing blocked" >&2
    exit 0
    ;;
esac

python3 - "$MODE" <<'PYEOF'
import hashlib
import json
import os
import re
import sys
import time
import urllib.request
from pathlib import Path

mode = sys.argv[1]
ttl = int(os.environ.get("ZENICTRA_ACTIONS_HEALTH_TTL", "21600"))
token = os.environ.get("GITHUB_TOKEN") or os.environ.get("GH_TOKEN") or ""

PIN_RE = re.compile(r"uses:\s*([A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+)@([0-9a-f]{40})")

def api_get(url, timeout=10):
    """One authenticated-when-possible API read. Returns (status, json_or_None)."""
    request = urllib.request.Request(url)
    request.add_header("Accept", "application/vnd.github+json")
    request.add_header("X-GitHub-Api-Version", "2022-11-28")
    if token:
        request.add_header("Authorization", f"Bearer {token}")
    try:
        with urllib.request.urlopen(request, timeout=timeout) as response:
            return response.status, json.loads(response.read().decode("utf-8"))
    except urllib.error.HTTPError as error:
        try:
            body = error.read().decode("utf-8", "replace")
        except OSError:
            body = ""
        return error.code, (json.loads(body) if body.strip().startswith("{") else None)
    except (urllib.error.URLError, OSError, json.JSONDecodeError):
        return 0, None

def latest_release_commit(repo):
    """The commit SHA the repo's latest release points at, or (None, reason)."""
    status, release = api_get(f"https://api.github.com/repos/{repo}/releases/latest")
    if status == 403:
        return None, "rate-limited or forbidden (an honest skip)"
    if status == 404:
        # Release-less repos: fall back to the newest tag ref.
        status2, tags = api_get(f"https://api.github.com/repos/{repo}/tags?per_page=1")
        if status2 == 200 and isinstance(tags, list) and tags:
            name = tags[0].get("name")
            status3, ref = api_get(f"https://api.github.com/repos/{repo}/git/ref/tags/{name}")
            if status3 == 200 and ref and ref.get("object"):
                sha = ref["object"]["sha"]
                if ref["object"].get("type") == "tag":
                    status4, tag = api_get(f"https://api.github.com/repos/{repo}/git/tags/{sha}")
                    if status4 == 200 and tag and tag.get("object"):
                        sha = tag["object"]["sha"]
                return sha, None
        return None, "no release and no resolvable tag"
    if status != 200 or not release:
        return None, f"releases/latest answered HTTP {status}"
    tag_name = release.get("tag_name")
    if not tag_name:
        return None, "releases/latest carries no tag_name"
    status, ref = api_get(f"https://api.github.com/repos/{repo}/git/ref/tags/{tag_name}")
    if status != 200 or not ref or not ref.get("object"):
        return None, f"the tag ref answered HTTP {status}"
    sha = ref["object"]["sha"]
    if ref["object"].get("type") == "tag":
        # Annotated tag: dereference to the commit the pin would ride.
        status, tag = api_get(f"https://api.github.com/repos/{repo}/git/tags/{sha}")
        if status == 200 and tag and tag.get("object"):
            sha = tag["object"]["sha"]
    return sha, None

# ── collect the pins ────────────────────────────────────────────────────
# EVERY occurrence verdicts on its own sha (the night-independent-3
# lesson, live: a first-wins collapse hid one stale pin behind
# another file's fresh one, and an invalid sha can only be seen by
# asking the repo whether the commit exists at all).
pins = {}
workflows = sorted(Path(".github/workflows").glob("*.yml"))

# ── the pin-shape law (night-oQs-1) ────────────────────────────────────
# Every `uses:` in the tree is one of exactly three shapes: a remote
# action pinned to a full 40-hex commit SHA, a local action under
# ./.github/actions/, or the ONE documented moving-tag exception
# (github/codeql-action on a major @vN tag — codeql.yml's own header
# names the reason: SHA-pinning would freeze the security scanner).
# Anything else — @v1, @main, a short sha, an image by tag — is an
# action an upstream push can change under a green lane. The sweep
# below only ever SAW sha-shaped pins (its regex demands 40 hex
# digits), so a workflow with one real pin and five moving tags
# reported "pins=1" and passed. This is a local fact: it refuses in
# every mode, before any network verdict.
USES_RE = re.compile(r"^\s*(?:-\s*)?uses:\s*([^\s#]+)", re.M)
SHA_PIN_RE = re.compile(r"^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+@[0-9a-f]{40}$")
LOCAL_ACTION_RE = re.compile(r"^\.?/\.github/actions/[A-Za-z0-9_./-]+$")
CODEQL_EXCEPTION_RE = re.compile(r"^github/codeql-action/[A-Za-z0-9_.-]+@v[0-9]+$")
unpinned = []
for workflow in workflows:
    text = workflow.read_text(encoding="utf-8", errors="replace")
    for uses in USES_RE.findall(text):
        if SHA_PIN_RE.match(uses) or LOCAL_ACTION_RE.match(uses) or CODEQL_EXCEPTION_RE.match(uses):
            continue
        unpinned.append(f"{workflow}: uses: {uses}")
if unpinned:
    print(f"[actions-pins] FAIL: {len(unpinned)} action reference(s) ride no commit SHA - blocking in every mode:", file=sys.stderr)
    for line in unpinned:
        print(f"  {line}", file=sys.stderr)
    sys.exit(1)

for workflow in workflows:
    text = workflow.read_text(encoding="utf-8", errors="replace")
    for repo, sha in PIN_RE.findall(text):
        pins.setdefault(repo, {})
        pins[repo][sha] = pins[repo].get(sha, 0) + 1

if not pins:
    print("[actions-pins] no SHA pins found under .github/workflows - nothing to sweep")
    sys.exit(0)

# ── the cache (CURRENT verdicts only; everything else re-resolves) ─────
git_dir = (
    os.popen("git rev-parse --git-dir").read().strip() or ".git"
)
cache_dir = Path(git_dir) / "zenictra" / "actions-pins"
cache_file = cache_dir / "cache.json"
digest = hashlib.sha256(b"".join(w.read_bytes() for w in workflows)).hexdigest()

cached = {}
if cache_file.is_file():
    try:
        data = json.loads(cache_file.read_text(encoding="utf-8"))
        # A cache this script did not write the shape of (a list, a
        # bare string) is ignored, never allowed to raise: the cache
        # is an optimization, and a malformed one must not refuse a
        # commit through the hook that runs this gate.
        if isinstance(data, dict) and data.get("digest") == digest and (time.time() - data.get("ts", 0)) < ttl:
            verdicts = data.get("verdicts", {})
            cached = verdicts if isinstance(verdicts, dict) else {}
    except (OSError, json.JSONDecodeError, ValueError, TypeError):
        cached = {}

# ── resolve, classify, report ───────────────────────────────────────────
rows = []
cached_current = {}
latest_sha_cache = {}
for repo in sorted(pins):
    for sha in sorted(pins[repo]):
        verdict = None
        reason = None
        cache_key = f"{repo}@{sha}"
        if cached.get(cache_key, {}).get(
            "latest_sha"
        ) == sha or cached.get(cache_key, {}).get("verdict") == "current":
            verdict = "current"
            latest = cached[cache_key].get("latest_sha", sha)
        else:
            latest, reason = latest_sha_cache.get(repo, (None, None))
            if repo not in latest_sha_cache:
                latest, reason = latest_release_commit(repo)
                latest_sha_cache[repo] = (latest, reason)
            if latest is None:
                verdict = "skip"
            elif latest == sha:
                verdict = "current"
            else:
                # The sha is not the latest release commit — but does
                # it EXIST on the repo at all? A pin that resolves
                # nowhere is a broken lane waiting for its first run
                # (the live finding: an invalid sha rode nine green
                # pushes because the step carrying it never fired).
                status, _ = api_get(
                    f"https://api.github.com/repos/{repo}/commits/{sha}"
                )
                if status in (404, 422):
                    verdict = "unknown"
                    reason = (
                        "the pinned sha does not exist on the upstream "
                        "repo (a broken pin, worse than behind)"
                    )
                else:
                    verdict = "behind"
        if verdict == "current":
            cached_current[cache_key] = {
                "verdict": "current",
                "latest_sha": latest or sha,
            }
        rows.append((repo, sha[:12], (latest or "-")[:12], verdict, reason or ""))

width = max(len(r[0]) for r in rows) + 2
print(f"[actions-pins] mode={mode} pins={len(rows)} (cache: {len(cached_current)} current)")
for repo, pin_sha, latest, verdict, reason in rows:
    line = f"  {repo:<{width}} pin {pin_sha}  latest {latest}  {verdict}"
    if reason:
        line += f"  ({reason})"
    print(line)

# The cache write rides the read: only CURRENT verdicts are stored
# (a stale verdict is never trusted from a TTL-old cache).
try:
    cache_dir.mkdir(parents=True, exist_ok=True)
    cache_file.write_text(
        json.dumps({"digest": digest, "ts": time.time(), "verdicts": cached_current}),
        encoding="utf-8",
    )
except OSError:
    pass  # the cache is an optimization, never a verdict

behind = [r for r in rows if r[3] == "behind"]
unknown = [r for r in rows if r[3] == "unknown"]
skipped = [r for r in rows if r[3] == "skip"]
if skipped:
    print(
        f"[actions-pins] {len(skipped)} verdict(s) unreachable - honest skips, nothing blocked"
    )
if unknown:
    print(
        f"[actions-pins] {len(unknown)} pin(s) UNKNOWN - the pinned sha does not "
        "exist upstream; a broken pin is a red lane waiting for its first run, "
        "and blocks in every mode",
        file=sys.stderr,
    )
    sys.exit(1)
if mode == "strict" and behind:
    print(f"[actions-pins] STRICT: {len(behind)} pin(s) behind upstream - blocking", file=sys.stderr)
    sys.exit(1)
sys.exit(0)
PYEOF
rc=$?
if [ "$rc" -eq 2 ]; then
    exit 0
fi
exit "$rc"
