#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The kill-matrix battery's local dry-run (night-frontier-Z19).

The Z3/Z4 discipline, kept: before the push, every pure half the
live lane rides proves itself — the tamper editor against planted
logs (the seal rewritten on the last v2 record alone, the other
tokens untouched, the trailing shape preserved; a log with no v2
record is returned unchanged), the inert-constant finder against
the REAL object (the first non-map ldimm64 at its measured index)
and against a synthetic image with none (the named refusal), and
the fdinfo tag reader's honest refusal on a non-BPF fd. The live
rows themselves are the root lane's own (the CI chaos runs them
per push); these controls pin the halves the root lane shares with
every push's pre-flight.
"""

from __future__ import annotations

import os
import sys
import tempfile

sys.dont_write_bytecode = True
_HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(_HERE, "..", "supermassive"))

import sm_kill  # noqa: E402
from sm_mutate import elf_body_and_roles  # noqa: E402

FAILURES = 0
CHECKS = 0


def check(name: str, ok: bool, detail: str = "") -> None:
    global FAILURES, CHECKS
    CHECKS += 1
    mark = "PASS" if ok else "FAIL"
    print(f"[{mark}] {name}" + (f" — {detail}" if detail and not ok else ""))
    if not ok:
        FAILURES += 1


def main() -> int:
    # ── The tamper editor ────────────────────────────────────────
    # A planted log: the tamper rewrites the LAST v2 record's seal
    # token alone, the rest of the line and the other lines whole.
    log = (
        "v2 1767222345 tag-a 7.4.0 4 65 67deda2234a6afd1:sha256 "
        "admission ok\n"
        "v2 1767222350 tag-b 7.4.0 4 65 2ac4fab20a3f9c9d:sha256 "
        "admission ok\n"
    )
    planted = "deadbeefdeadbeef"
    out = sm_kill._tamper_last_seal(log, planted)
    lines = out.splitlines()
    check("the tamper rewrites the LAST v2 record's seal alone",
          len(lines) == 2
          and lines[0].endswith("67deda2234a6afd1:sha256 admission ok")
          and f"{planted}:sha256" in lines[1],
          out)
    check("the tamper touches nothing but the seal token",
          lines[1].replace(f"{planted}:sha256",
                           "2ac4fab20a3f9c9d:sha256") == log.splitlines()[1],
          out)
    check("the trailing newline's shape is preserved",
          out.endswith("\n") == log.endswith("\n"), repr(out[-4:]))
    check("a log with no v2 record is returned unchanged",
          sm_kill._tamper_last_seal("v1 legacy\nnothing here\n", planted)
          == "v1 legacy\nnothing here\n",
          "the editor must not invent a record to tamper")

    # ── The inert-constant finder ────────────────────────────────
    # The REAL object: the first non-map ldimm64 is the filter's own
    # arithmetic constant, at the index the image answers (word 34
    # of the shipped object — the dry-run re-derives it from the ELF
    # every push, so an object change moves the control with it).
    words, roles, why = elf_body_and_roles()
    check("the tracked object reads", bool(words), why)
    index, why = sm_kill._first_inert_constant(words, roles)
    check("the first non-map ldimm64 is found in the real object",
          index >= 0 and (words[index] & 0xFF) == 0x18
          and index not in roles, f"index {index}: {why}")
    # The synthetic image with none: every ldimm64 is a map load —
    # the finder names the refusal, never forces a mutation.
    synthetic = [0x1800000000000000, 0x0000000000000000, 0x95]
    synthetic_roles = {0: "events"}
    index, why = sm_kill._first_inert_constant(synthetic, synthetic_roles)
    check("an image with no inert constant is named, never forced",
          index == -1 and "no non-map ldimm64" in why, f"{index}: {why}")

    # ── The fdinfo tag reader's honest refusal ───────────────────
    # A non-BPF fd carries no prog_tag: the reader names the absence
    # (the positive shape needs a loaded program — the root lane's
    # own live row reads it there; the refusal is the dry-run's to
    # pin).
    with tempfile.TemporaryDirectory() as tmp:
        probe = os.path.join(tmp, "probe")
        with open(probe, "w", encoding="utf-8") as fh:
            fh.write("not a bpf program\n")
        with open(probe, "rb") as fh:
            tag, why = sm_kill._fdinfo_tag(fh.fileno())
        check("a non-BPF fd is named, never guessed at",
              tag is None and "no prog_tag" in why, why)

    print()
    if FAILURES:
        print(f"FAIL: {FAILURES} control(s) red — the kill matrix's judges are not proven")
        return 1
    print(f"PASS: all {CHECKS} kill-matrix controls green")
    return 0


if __name__ == "__main__":
    sys.exit(main())
