#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The admission-image seal battery's local dry-run
(night-frontier-Z13).

The Z3/Z4/Z6/Z9 discipline, kept: before the push, every pure
judge proves itself against synthetic fixtures — the healthy case
pins, and every negative control FAILS as designed. The controls
here are the row's own honesty: a seal row that cannot catch an
edited record, a moved tag, or an unpinned line is a gimmick, and
these controls prove it can, before it ever rides a seat.

  - The record reader over planted log files: a well-shaped v2 line
    answers its tag; a v1 line (the pre-seal grammar) is named; a
    `none` seal is named; a malformed line is named; an empty file
    and a missing file each name their absence.
  - The agreement judge: the record and the live pin agreeing is
    the only green; a record reading a different tag (the edited
    log) is red with both values named; an unreadable record is
    red with its own reason carried.
  - The tag-pin judge: an unpinned line is the forcing row (the
    reading published for the bake); a moved tag is the drift; the
    exact match is the only green.
"""

from __future__ import annotations

import os
import sys
import tempfile

sys.dont_write_bytecode = True
_HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(_HERE, "..", "supermassive"))

import sm_drift  # noqa: E402

FAILURES = 0


def check(name: str, ok: bool, detail: str = "") -> None:
    global FAILURES
    mark = "PASS" if ok else "FAIL"
    print(f"[{mark}] {name}" + (f" — {detail}" if detail else ""))
    if not ok:
        FAILURES += 1


def planted_log(lines: str) -> str:
    fd, path = tempfile.mkstemp(prefix="zenictra-dryrun-attest-")
    with os.fdopen(fd, "w", encoding="utf-8") as fh:
        fh.write(lines)
    return path


def main() -> int:
    # ── The record reader ────────────────────────────────────────
    healthy = planted_log(
        "v2 2026-12-28T00:00:00.000Z 089badd "
        + "a" * 64
        + " unsigned fentry 0123456789abcdef:114:912:880 "
        + "b" * 64
        + " "
        + "c" * 64
        + "\n"
    )
    try:
        tag, why = sm_drift._last_attest_seal(healthy)
        check("a well-shaped v2 record answers its seal tag",
              tag == "0123456789abcdef", why or tag)
    finally:
        os.unlink(healthy)

    v1 = planted_log(
        "v1 2026-12-28T00:00:00.000Z 089badd "
        + "a" * 64
        + " unsigned fentry "
        + "b" * 64
        + " "
        + "c" * 64
        + "\n"
    )
    try:
        tag, why = sm_drift._last_attest_seal(v1)
        check("a v1 record is named as the pre-seal grammar",
              tag is None and "v1" in why, why)
    finally:
        os.unlink(v1)

    unsealed = planted_log(
        "v2 2026-12-28T00:00:00.000Z 089badd "
        + "a" * 64
        + " unsigned fentry none "
        + "b" * 64
        + " "
        + "c" * 64
        + "\n"
    )
    try:
        tag, why = sm_drift._last_attest_seal(unsealed)
        check("a 'none' seal is named, never read as a tag",
              tag is None and "none" in why, why)
    finally:
        os.unlink(unsealed)

    malformed = planted_log("v2 2026-12-28T00:00:00.000Z half\n")
    try:
        tag, why = sm_drift._last_attest_seal(malformed)
        check("a malformed line is named, never guessed at",
              tag is None and "not a well-shaped" in why, why)
    finally:
        os.unlink(malformed)

    empty = planted_log("")
    try:
        tag, why = sm_drift._last_attest_seal(empty)
        check("an empty log names its absence",
              tag is None and "empty" in why, why)
    finally:
        os.unlink(empty)

    missing = "/nonexistent/zenictra-dryrun-attestation.log"
    tag, why = sm_drift._last_attest_seal(missing)
    check("a missing log names its absence",
          tag is None and "does not read" in why, why)

    # ── The agreement judge ──────────────────────────────────────
    ok, detail = sm_drift._judge_agreement("0123456789abcdef", "0123456789abcdef")
    check("the agreeing record and pin are the only green", ok, detail)

    ok, detail = sm_drift._judge_agreement("fedcba9876543210", "0123456789abcdef")
    check("an edited record (a different tag) is red with both values named",
          not ok and "fedcba9876543210" in detail and "0123456789abcdef" in detail,
          detail)

    ok, detail = sm_drift._judge_agreement(None, "0123456789abcdef",
                                           "the log does not read")
    check("an unreadable record is red carrying its own reason",
          not ok and detail == "the log does not read", detail)

    # ── The tag-pin judge ────────────────────────────────────────
    ok, detail = sm_drift._judge_tag_pin("0123456789abcdef", "0123456789abcdef",
                                         "6.8", "6.8.0-155-generic")
    check("the exact tag match is the only green", ok, detail)

    ok, detail = sm_drift._judge_tag_pin(None, "0123456789abcdef",
                                         "6.8", "6.8.0-155-generic")
    check("an unpinned line is the forcing row, publishing the reading",
          not ok and "NOT in the seal table" in detail
          and "0123456789abcdef" in detail, detail)

    ok, detail = sm_drift._judge_tag_pin("0123456789abcdef", "fedcba9876543210",
                                         "6.8", "6.8.0-155-generic")
    check("a moved tag is the named drift",
          not ok and "MOVED" in detail and "fedcba9876543210" in detail, detail)

    # ── The chain-line judge (the sig report's attest-log line) ───
    ok_line, why = sm_drift._judge_chain_line(
        "verdict: verified\nattest-log  3 records, head b3:"
        + "a" * 64
        + " — chain intact\nnote: the self-hash is a fingerprint\n"
    )
    check("the attest-log line lifts off a healthy report",
          ok_line is not None and "chain intact" in ok_line, why or ok_line or "")
    ok_line, why = sm_drift._judge_chain_line(
        "attest-log  2 records, head b3:"
        + "b" * 64
        + " — TAMPERED HISTORY at line 2: the record's digest does not recompute\n"
    )
    check("a tampered history's line lifts too — the row judges the words",
          ok_line is not None and "TAMPERED" in ok_line, why or ok_line or "")
    ok_line, why = sm_drift._judge_chain_line("verdict: verified\n")
    check("a report with no attest-log line is named",
          ok_line is None and "no attest-log line" in why, why)

    print()
    if FAILURES:
        print(f"{FAILURES} control(s) failed — the seal battery's judges are not proven")
        return 1
    print("all admission-seal controls green — the judges can fail as designed")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
