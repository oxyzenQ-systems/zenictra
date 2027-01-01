#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The tornado drill's local dry-run (night-frontier-Z12).

The Z3/Z4/Z6/Z9 discipline, kept: before the push, every pure
judge proves itself against synthetic fixtures — the healthy case
pins, and every negative control FAILS as designed. The controls
here are the drill's own honesty: a drill whose judges cannot
catch a finger that never reached the wire, an overflow that never
happened, a lift that left the finger held, or a recovery that does
not answer is a gimmick.

  - The held-finger judge: a wire answering 1 is the only green; a
    0 is red (nothing to lift); an unreadable node is red carrying
    its own reason.
  - The overflow judge: the ledger growing through the stopped
    consumer is the only green; a ledger that never grew is the
    instrument's own red; an unreadable ledger is red.
  - The resync judge: the words AND the wire answering 0 — both
    halves; an unannounced lift, an unreadable wire, and a finger
    that survived the lift are each red by name.
  - The recovery judge: a fresh press landing its own down and up
    is the only green; a press that never reached the wire and a
    release that never lifted are each red.
  - The live refusal lanes on a seat with no tap: the control map's
    slot read and the touchscreen's BTN_TOUCH read name their
    absences honestly, never a crash.
"""

from __future__ import annotations

import os
import sys

sys.dont_write_bytecode = True
_HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(_HERE, "..", "supermassive"))

import sm_tornado  # noqa: E402

FAILURES = 0


def check(name: str, ok: bool, detail: str = "") -> None:
    global FAILURES
    mark = "PASS" if ok else "FAIL"
    print(f"[{mark}] {name}" + (f" — {detail}" if detail else ""))
    if not ok:
        FAILURES += 1


def main() -> int:
    # ── The held-finger judge ────────────────────────────────────
    ok, detail = sm_tornado.judge_held(True)
    check("a wire answering 1 is the only green", ok, detail)
    ok, detail = sm_tornado.judge_held(False)
    check("a wire answering 0 is red — nothing to lift",
          not ok and "never reached the wire" in detail, detail)
    ok, detail = sm_tornado.judge_held(None, "/dev/input/event9 does not open")
    check("an unreadable node is red carrying its own reason",
          not ok and detail == "/dev/input/event9 does not open", detail)

    # ── The overflow judge ───────────────────────────────────────
    ok, detail = sm_tornado.judge_overflow(0, 1270, 4000)
    check("a ledger that grew through the stopped consumer is green",
          ok and "1270" in detail, detail)
    ok, detail = sm_tornado.judge_overflow(0, 0, 4000)
    check("a ledger that never grew is the instrument's own red",
          not ok and "never happened" in detail, detail)
    ok, detail = sm_tornado.judge_overflow(None, 5, 4000)
    check("an unreadable ledger is red",
          not ok and "did not read" in detail, detail)

    # ── The resync judge ────────────────────────────────────────
    ok, detail = sm_tornado.judge_resync(True, False)
    check("the words and a wire answering 0 are both green", ok, detail)
    ok, detail = sm_tornado.judge_resync(False, False)
    check("an unannounced lift is red",
          not ok and "never printed" in detail, detail)
    ok, detail = sm_tornado.judge_resync(True, None)
    check("an unreadable wire after the resync is red",
          not ok and "did not read" in detail, detail)
    ok, detail = sm_tornado.judge_resync(True, True)
    check("a finger that survived the lift is red — the desktop would drag",
          not ok and "STILL answers 1" in detail, detail)
    ok, detail = sm_tornado.judge_resync(True, False, None)
    check("an unreadable pointer after the resync is red",
          not ok and "did not read" in detail, detail)
    ok, detail = sm_tornado.judge_resync(True, False, False)
    check("an arrow that survived the lift is red — the desktop would keep moving",
          not ok and "STILL down" in detail, detail)

    # ── The recovery judge ──────────────────────────────────────
    ok, detail = sm_tornado.judge_recovery(True, True)
    check("a fresh press landing its own down and up is green", ok, detail)
    ok, detail = sm_tornado.judge_recovery(False, True)
    check("a press that never reached the wire is red",
          not ok and "never reached the wire" in detail, detail)
    ok, detail = sm_tornado.judge_recovery(True, False)
    check("a release that never lifted is red — a new hold leaked",
          not ok and "never lifted" in detail, detail)

    # ── The live refusal lanes (no tap on this seat) ─────────────
    value, why = sm_tornado._read_control_slot(1)
    check("the control slot read names a missing pin plane",
          value is None and why != "", why)
    down, why = sm_tornado._btn_touch("/dev/input/event-not-there")
    check("the BTN_TOUCH read names a missing node",
          down is None and "does not open" in why, why)

    print()
    if FAILURES:
        print(f"{FAILURES} control(s) failed — the drill's judges are not proven")
        return 1
    print("all tornado-drill controls green — the judges can fail as designed")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
