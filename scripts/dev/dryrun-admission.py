#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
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

night-frontier-Z15 adds the FAMILY LAW's controls — the Z13
observation (the tag follows the verifier family) made a predictive
invariant. The families are DERIVED from the live seal table (the
dry-run pins the derivation against the table itself), the
prediction's four scopes are each planted (confirmed, the
boundary window at both of its ends, predicted, unobserved), the
window's self-narrowing is proven over planted bakes (a 6.13 pin on
either family moves the boundary; a third digest on 7.6 becomes a
family of its own), a table whose spans interleave is refused, and
the judge is red on every refutation shape (the 7.x line answering
the 6.x family's digest, a third digest inside the window, a short
tag, the unobserved range) and green on each scope with the scope
named.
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
        "v3 2026-12-28T00:00:00.000Z 089badd "
        + "a" * 64
        + " fentry 0123456789abcdef:114:912:880\n"
    )
    try:
        tag, why = sm_drift._last_attest_seal(healthy)
        check("a well-shaped v3 record answers its seal tag",
              tag == "0123456789abcdef", why or tag)
    finally:
        os.unlink(healthy)

    legacy = planted_log(
        "v2 2026-12-28T00:00:00.000Z 089badd "
        + "a" * 64
        + " unsigned fentry 0123456789abcdef:114:912:880 "
        + "b" * 64
        + " "
        + "c" * 64
        + "\n"
    )
    try:
        tag, why = sm_drift._last_attest_seal(legacy)
        check("a v2 record an earlier binary wrote still answers its seal tag",
              tag == "0123456789abcdef", why or tag)
    finally:
        os.unlink(legacy)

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
        "v3 2026-12-28T00:00:00.000Z 089badd "
        + "a" * 64
        + " fentry none\n"
    )
    try:
        tag, why = sm_drift._last_attest_seal(unsealed)
        check("a 'none' seal is named, never read as a tag",
              tag is None and "none" in why, why)
    finally:
        os.unlink(unsealed)

    malformed = planted_log("v3 2026-12-28T00:00:00.000Z 089badd half\n")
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

    # ── The log-line judge (the sig report's attest-log line) ─────
    ok_line, why = sm_drift._judge_log_line(
        "Binary SHA-256:\n             " + "a" * 64 + "\n\n"
        "attest-log  3 records on this host, last seal "
        "0123456789abcdef:114:912:880\n"
    )
    check("the attest-log line lifts off a healthy report",
          ok_line is not None and "3 records on this host" in ok_line, why or ok_line or "")
    ok_line, why = sm_drift._judge_log_line(
        "attest-log  1 record on this host, last seal none — the seat did not "
        "answer the admission query\n"
    )
    check("a read record with a none seal lifts — the seal rows judge the gap",
          ok_line is not None and "last seal none" in ok_line, why or ok_line or "")
    ok_line, why = sm_drift._judge_log_line(
        "attest-log  absent — attach has not run on this host\n"
    )
    check("an absent log is the named refusal",
          ok_line is None and "no read record" in why, why)
    ok_line, why = sm_drift._judge_log_line(
        "attest-log  2 records on this host, the last record is not a well-shaped "
        "v2 or v3 line: garbled\n"
    )
    check("a damaged last record is the named refusal",
          ok_line is None and "damaged" in why, why)
    ok_line, why = sm_drift._judge_log_line("verdict: verified\n")
    check("a report with no attest-log line is named",
          ok_line is None and "no attest-log line" in why, why)

    # ── The family law (night-frontier-Z15) ──────────────────────
    A, B, C = "67deda2234a6afd1", "2ac4fab20a3f9c9d", "c0ffee0000000000"

    # The derivation is the live table's own compression, pinned
    # against the table it is derived from.
    families = sm_drift._derive_families(sm_drift._SEAL_TABLE)
    check("the live seal table derives exactly two families, ordered by span",
          families == [(A, ((6, 6), (6, 12))), (B, ((7, 0), (7, 4)))],
          repr(families))
    check("the import-time derivation is the live table's",
          families == sm_drift._FAMILIES)
    check("the live families do not interleave",
          sm_drift._families_are_ordered(families))
    for line, digest in sm_drift._SEAL_TABLE.items():
        predicted, scope = sm_drift._predict_family(
            sm_drift._line_version(line), families)
        check(f"the pinned line {line} sits CONFIRMED inside its family's span",
              predicted == frozenset({digest}) and scope == "confirmed",
              f"{sorted(predicted or [])} {scope}")

    check("the RT line key keys back to its plain version",
          sm_drift._line_version("6.12-rt") == (6, 12))
    check("a line key that is not a line is named None",
          sm_drift._line_version("lts") is None)
    check("a table carrying an unparsable key is refused whole",
          sm_drift._derive_families({"6.8": A, "lts": B}) is None)

    def predict(release: str) -> tuple:
        return sm_drift._predict_family(
            sm_drift._release_version(release), families)

    check("a measured 6.x line is CONFIRMED to its family's digest alone",
          predict("6.8.0-155-generic") == (frozenset({A}), "confirmed"))
    check("the RT build keys to the plain line's family (the law's own evidence)",
          predict("6.12.117+deb13-rt-amd64") == (frozenset({A}), "confirmed"))
    check("the runner's 7.0 line is CONFIRMED to the second family",
          predict("7.0.0-1020-azure") == (frozenset({B}), "confirmed"))
    check("the boundary window is two-valued at its first line",
          predict("6.13.0") == (frozenset({A, B}), "boundary"))
    check("the boundary window is two-valued at its last line",
          predict("6.99.0") == (frozenset({A, B}), "boundary"))
    check("the line after the last measured is PREDICTED the last family",
          predict("7.5.0") == (frozenset({B}), "predicted"))
    check("a later major is PREDICTED the last family — the law's forward reach",
          predict("8.0.0") == (frozenset({B}), "predicted"))
    check("before the first measured family the law makes no prediction",
          predict("6.5.0") == (None, "unobserved"))
    check("a release that is not a version keys to None",
          sm_drift._release_version("not-a-kernel") is None)

    # The window narrows itself from the bake — nobody types a boundary.
    baked = sm_drift._derive_families({**sm_drift._SEAL_TABLE, "6.13": A})
    check("a 6.13 bake on the 6.x family moves the window's start to 6.14",
          sm_drift._predict_family((6, 13), baked) == (frozenset({A}), "confirmed")
          and sm_drift._predict_family((6, 14), baked) == (frozenset({A, B}), "boundary"))
    baked = sm_drift._derive_families({**sm_drift._SEAL_TABLE, "6.13": B})
    check("a 6.13 bake on the 7.x family closes the window — the switch pinned at 6.13",
          sm_drift._predict_family((6, 13), baked) == (frozenset({B}), "confirmed")
          and sm_drift._predict_family((6, 12), baked) == (frozenset({A}), "confirmed")
          # the window is gone: 6.14 is INSIDE the 7.x family's new
          # contiguous span (6.13..7.4), confirmed, never two-valued
          and sm_drift._predict_family((6, 14), baked) == (frozenset({B}), "confirmed"))
    baked = sm_drift._derive_families({**sm_drift._SEAL_TABLE, "7.6": C})
    check("a third digest on 7.6 is a family of its own: 7.5 the window, 7.6 confirmed, 7.7 predicted",
          sm_drift._predict_family((7, 5), baked) == (frozenset({B, C}), "boundary")
          and sm_drift._predict_family((7, 6), baked) == (frozenset({C}), "confirmed")
          and sm_drift._predict_family((7, 7), baked) == (frozenset({C}), "predicted"))

    interleaved = sm_drift._derive_families(
        {"6.6": A, "7.2": A, "7.0": B, "7.4": B})
    check("a digest whose span crosses another's is refused as interleaved",
          interleaved is not None and not sm_drift._families_are_ordered(interleaved))

    # The judge: each green shape names its scope.
    ok, detail = sm_drift._judge_family(frozenset({A}), "confirmed", A,
                                        "6.8", "6.8.0-155-generic")
    check("a confirmed line answering its family is green, the scope named",
          ok and "CONFIRMED" in detail, detail)
    ok, detail = sm_drift._judge_family(frozenset({A, B}), "boundary", A,
                                        "6.13", "6.13.0")
    check("a boundary reading inside the window is green and names the narrowing",
          ok and "NARROWS" in detail, detail)
    ok, detail = sm_drift._judge_family(frozenset({B}), "predicted", B,
                                        "7.6", "7.6.0-generic")
    check("a predicted line answering the family is green, the prediction named",
          ok and "PREDICTED" in detail, detail)

    # The judge: every refutation shape is red.
    ok, detail = sm_drift._judge_family(None, "unobserved", A,
                                        "6.1", "6.1.0-50-amd64")
    check("an unobserved range is red — the law refuses to guess backwards",
          not ok and "NO prediction" in detail, detail)
    ok, detail = sm_drift._judge_family(frozenset({B}), "predicted", A,
                                        "7.6", "7.6.0-generic")
    check("a 7.x line answering the 6.x family's digest REFUTES the law",
          not ok and "REFUTED" in detail and A in detail and B in detail, detail)
    ok, detail = sm_drift._judge_family(frozenset({A, B}), "boundary", C,
                                        "6.13", "6.13.0")
    check("a third digest inside the window REFUTES the law",
          not ok and "REFUTED" in detail and C in detail, detail)
    ok, detail = sm_drift._judge_family(frozenset({A}), "confirmed", "67deda2234a6afd",
                                        "6.8", "6.8.0-155-generic")
    check("a short (malformed) tag is outside every set",
          not ok and "OUTSIDE" in detail, detail)

    # The live row's backstops (the dry-run names them first).
    ok, detail = sm_drift._family_row(A, "not-a-kernel", "6.8")
    check("the live row refuses a release it cannot key",
          not ok and "cannot key" in detail, detail)
    saved = sm_drift._FAMILIES
    try:
        sm_drift._FAMILIES = None
        ok, detail = sm_drift._family_row(A, "6.8.0-155-generic", "6.8")
        check("the live row names a table the derivation refused",
              not ok and "cannot be derived" in detail, detail)
        sm_drift._FAMILIES = interleaved
        ok, detail = sm_drift._family_row(A, "7.2.0", "7.2")
        check("the live row names an interleaved table",
              not ok and "interleave" in detail, detail)
    finally:
        sm_drift._FAMILIES = saved
    ok, detail = sm_drift._family_row(A, "6.8.0-155-generic", "6.8")
    check("the live row is green again on the restored table", ok, detail)

    # ── The derived-walk law (night-frontier-Z18) ─────────────────
    # The cost's CENTER is arithmetic: the tracked object's census
    # plus the family's walk expansion. The census is pinned
    # against the REAL ELF every push (the same object the parity
    # gate holds against the source build); the expansion table
    # must explain every line the pin table carries; the judge is
    # planted on every shape — the exact green with the scope
    # named, the image-moved red, the kernel-moved red, and the
    # forcing red for a family the table does not carry.
    census, census_why = sm_drift._image_census()
    check("the tracked object's census reads from the real ELF",
          census is not None, census_why)
    if census is not None:
        check("the census is the shipped image's own: 83 logical, 88 slots",
              census.logical == 83 and census.slots == 88,
              repr(census))
        check("the census counts the 5 ldimm64 pairs as one walk unit each",
              census.pairs == 5, repr(census))
        check("the census names the branch structure the verifier re-walks",
              census.cond_jumps == 12 and census.gotos == 2, repr(census))
    for line, pin in sm_drift._DRIFT_TABLE.items():
        digest = sm_drift._SEAL_TABLE[line]
        expansion, baked_at = sm_drift._WALK_EXPANSION[digest]
        check(f"the pin table's {line} IS its family's derived center",
              pin == baked_at + expansion,
              f"pin {pin} against {baked_at}+{expansion}")
    check("every expansion is baked against the live census",
          all(baked_at == census.logical
              for _expansion, baked_at in sm_drift._WALK_EXPANSION.values()),
          repr(sm_drift._WALK_EXPANSION))

    # The judge: the exact green, both scopes named.
    ok, detail = sm_drift._judge_derived_walk(
        107, sm_drift._Census(83, 88, 5, 12, 2), B,
        "7.0.0-1020-azure", "7.0", sm_drift._WALK_EXPANSION, families)
    check("a measured 7.x reading IS the derived arithmetic, the span named",
          ok and "derived" in detail and "exact" in detail
          and "measured span" in detail, detail)
    ok, detail = sm_drift._judge_derived_walk(
        107, sm_drift._Census(83, 88, 5, 12, 2), B,
        "7.5.0-generic", "7.5", sm_drift._WALK_EXPANSION, families)
    check("a 7.5 reading IS the derived arithmetic, the forward reach named",
          ok and "forward reach" in detail, detail)
    ok, detail = sm_drift._judge_derived_walk(
        114, sm_drift._Census(83, 88, 5, 12, 2), A,
        "6.8.0-155-generic", "6.8", sm_drift._WALK_EXPANSION, families)
    check("a measured 6.x reading IS the derived arithmetic",
          ok and "31" in detail, detail)

    # The judge: the image moved — the census no longer matches the bake.
    ok, detail = sm_drift._judge_derived_walk(
        107, sm_drift._Census(90, 95, 5, 12, 2), B,
        "7.0.0-1020-azure", "7.0", sm_drift._WALK_EXPANSION, families)
    check("a changed census ATTRIBUTES the red to the image, never the kernel",
          not ok and "IMAGE moved" in detail and "90" in detail and "83" in detail,
          detail)
    # The judge: the kernel moved — the census stands, the count does not follow.
    ok, detail = sm_drift._judge_derived_walk(
        111, sm_drift._Census(83, 88, 5, 12, 2), B,
        "7.0.0-1020-azure", "7.0", sm_drift._WALK_EXPANSION, families)
    check("a reading off the expansion ATTRIBUTES the red to the kernel",
          not ok and "KERNEL moved" in detail and "111" in detail
          and "=107" in detail, detail)
    # The judge: a family the table does not carry is its own forcing row.
    ok, detail = sm_drift._judge_derived_walk(
        99, sm_drift._Census(83, 88, 5, 12, 2), C,
        "8.0.0", "8.0", sm_drift._WALK_EXPANSION, families)
    check("a new digest is the derived law's own forcing row, the bake named",
          not ok and "forcing" in detail and "99" in detail
          and "minus the census 83" in detail, detail)
    # A line past the family's span that does not follow: red, never a green.
    ok, detail = sm_drift._judge_derived_walk(
        110, sm_drift._Census(83, 88, 5, 12, 2), B,
        "7.5.0-generic", "7.5", sm_drift._WALK_EXPANSION, families)
    check("a predicted line off the arithmetic is red with the derived value named",
          not ok and "KERNEL moved" in detail and "110" in detail
          and "=107" in detail, detail)

    print()
    if FAILURES:
        print(f"{FAILURES} control(s) failed — the seal battery's judges are not proven")
        return 1
    print("all admission-seal controls green — the judges can fail as designed")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
