# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The kernel-side drift ledger builder (night-frontier-Z5).

A DEV TOOL, not a CI battery: it enumerates the upstream commits
that touched the three files whose behavior the estate's drift
signal rides — kernel/bpf/verifier.c (the admission cost's own
source), drivers/input/input.c (the fentry target's own source,
whose drift can break the attach itself), and
drivers/input/evdev.c (the stamp's own birthplace) — between
two kernel LINE tags, and prints a ledger the living doc
(VERIFIER_DRIFT_LEDGER.md) quotes. Every line it prints is a
commit the API actually returned; if the API answers nothing, it
prints nothing and says so — the ledger never invents a name.

The instrument, named: GitHub's commits-with-path listing
(/repos/torvalds/linux/commits?path=FILE&since=DATE&until=DATE).
The compare API was tried first and refused the range honestly
(a 404 "Not Found" — the documented too-large-range behavior for
a whole release cycle's compare); the commits+path listing is the
native per-file enumeration and answers fine. The tag dates come
from the API itself (the tag object's commit, that commit's own
committer date) — no date is ever guessed.

Usage:
  GH_TOKEN=... python3 scripts/dev/build_drift_ledger.py \
      FROM_TAG TO_TAG [--files A,B]

The default files are the three above. The output shape, one block
per file: the file's path, the tag dates the API returned, the
count, and each commit's sha (12-char), date, and title. The tool
is read-only, networked, and never runs in CI (the CI legs
measure the LIVE kernels; this tool reads the UPSTREAM history
between the lines).
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
import time
from urllib.parse import quote

_API_ROOT = "https://api.github.com"
_REPO = "torvalds/linux"
# The three files whose drift the estate's signal rides; the tap's
# admission cost is born in verifier.c, the fentry target
# input_event() itself is defined in the input core's input.c (the
# one file whose change can break the attach), and every input
# event the tap filters is born in evdev's input_event section.
_DEFAULT_FILES = ("kernel/bpf/verifier.c", "drivers/input/evdev.c",
                  "drivers/input/input.c")
_TIMEOUT_S = 30
_MAX_PAGES = 10  # a release cycle's file traffic; the 6.8-to-7.0
# verifier.c window measured 400+ commits (10 pages of 100); the
# cap is named in the output when it bites.


def _gh(path: str, token: str | None) -> dict | list | None:
    """One GET against the GitHub API, or None if it does not
    answer. Never retries past twice (a rate limit is a named
    outcome, not a hang)."""
    headers = ["-s", "--max-time", str(_TIMEOUT_S)]
    if token:
        headers += ["-H", f"Authorization: Bearer {token}"]
    for attempt in (1, 2):
        proc = subprocess.run(
            ["curl", *headers, f"{_API_ROOT}{path}"],
            capture_output=True, text=True, timeout=_TIMEOUT_S + 5,
        )
        if proc.returncode != 0 or not proc.stdout.strip():
            if attempt == 2:
                return None
            time.sleep(2)
            continue
        try:
            payload = json.loads(proc.stdout)
        except json.JSONDecodeError:
            if attempt == 2:
                return None
            time.sleep(2)
            continue
        if isinstance(payload, dict) and payload.get("message") \
                and "rate limit" in str(payload.get("message", "")).lower():
            return payload
        return payload
    return None


def _tag_date(tag: str, token: str | None) -> str | None:
    """The tag's own commit date, from the API: the annotated tag
    object, the commit it points to, that commit's committer
    date. None with the reason printed if any hop refuses."""
    ref = _gh(f"/repos/{_REPO}/git/ref/tags/{quote(tag)}", token)
    if not isinstance(ref, dict) or "object" not in ref:
        print(f"# tag {tag}: the ref did not answer")
        return None
    sha = ref["object"].get("sha")
    otype = ref["object"].get("type")
    if otype == "commit":
        commit_sha = sha
    else:
        # An annotated tag: one more hop to the commit it names.
        tag_obj = _gh(f"/repos/{_REPO}/git/tags/{sha}", token)
        if not isinstance(tag_obj, dict) or "object" not in tag_obj:
            print(f"# tag {tag}: the tag object did not answer")
            return None
        commit_sha = tag_obj["object"].get("sha")
    if not commit_sha:
        print(f"# tag {tag}: no commit sha")
        return None
    commit = _gh(f"/repos/{_REPO}/commits/{commit_sha}", token)
    if not isinstance(commit, dict) or "commit" not in commit:
        print(f"# tag {tag}: the commit did not answer")
        return None
    date = (commit.get("commit", {}).get("committer") or {}).get("date")
    if not date:
        print(f"# tag {tag}: the commit carries no committer date")
        return None
    return date


def _file_commits(file_path: str, since: str, until: str,
                  token: str | None) -> list[dict] | None:
    """The commits that touched one file inside the date window,
    through the commits-with-path listing, capped at _MAX_PAGES
    (a single release cycle's file traffic; the cap is named in
    the output when it bites)."""
    out: list[dict] = []
    for page in range(1, _MAX_PAGES + 1):
        path = (
            f"/repos/{_REPO}/commits?path={quote(file_path)}"
            f"&since={quote(since)}&until={quote(until)}"
            f"&per_page=100&page={page}"
        )
        payload = _gh(path, token)
        if payload is None:
            print(f"# {file_path}: page {page} did not answer")
            return None if not out else out
        if isinstance(payload, dict) and payload.get("message"):
            print(f"# {file_path}: the API answered: {payload['message']}")
            return None if not out else out
        if not isinstance(payload, list):
            print(f"# {file_path}: page {page} is not a list")
            return None if not out else out
        out.extend(payload)
        if len(payload) < 100:
            return out
    print(f"# {file_path}: the page cap of {_MAX_PAGES} bit — the "
          "listing is truncated, named here")
    return out


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Enumerate upstream commits between two kernel "
        "line tags for the drift ledger's files."
    )
    parser.add_argument("from_tag")
    parser.add_argument("to_tag")
    parser.add_argument(
        "--files", default=",".join(_DEFAULT_FILES),
        help="Comma-separated file paths (default: verifier.c,evdev.c,input.c)"
    )
    parser.add_argument(
        "--token", default=None,
        help="Optional GitHub token (GH_TOKEN from the environment "
        "if omitted)"
    )
    args = parser.parse_args()

    token = args.token
    if not token:
        try:
            with open("/proc/self/environ", "rb") as fh:
                for entry in fh.read().split(b"\0"):
                    if entry.startswith(b"GH_TOKEN="):
                        token = entry.decode().split("=", 1)[1]
                        break
        except OSError:
            pass

    files = [f.strip() for f in args.files.split(",") if f.strip()]
    from_date = _tag_date(args.from_tag, token)
    to_date = _tag_date(args.to_tag, token)
    if not from_date or not to_date:
        print(
            "# the ledger prints nothing: a tag date did not answer"
        )
        return 1
    print(
        f"# range {args.from_tag} ({from_date[:10]}) ..."
        f" {args.to_tag} ({to_date[:10]})"
    )
    for file_path in files:
        commits = _file_commits(file_path, from_date, to_date, token)
        print(f"# file: {file_path}")
        if commits is None:
            print("#   nothing is quoted for this file (the API "
                  "did not answer)")
            continue
        print(f"#   commits that touched it in the window: "
              f"{len(commits)}")
        for commit in commits:
            sha = (commit.get("sha") or "")[:12]
            message = commit.get("commit", {}) or {}
            title = (message.get("message", "") or "").splitlines()
            title = title[0] if title else ""
            date = (message.get("committer", {}) or {}).get("date", "")
            print(f"  {sha} {date[:10]} {title[:96]}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
