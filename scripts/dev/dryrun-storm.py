#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The storm battery's local dry-run (night-frontier-Z7).

The Z3/Z6 discipline, kept: before the push, every parse-shaped
and arithmetic-shaped helper proves itself against synthetic
fixtures — the healthy case pins, and every negative control
FAILS as designed. The sandbox kernel is below the 6.6 floor (the
standing posture — the full battery stays CI-carried), so the rows
here are the shapes the sandbox CAN prove: the drain floor's
whole-window arithmetic over synthetic letter streams (the slow
leg's saturated drain, the fast leg's pacing-bound floor, the
degenerate spans), the post-injection tail's honest refusal to
name a tail where the drain kept pace, the knee judge's every
verdict shape (calibration-open, the forcing red, the drift, the
in-band pass), and the ladder's own ring arithmetic (the whole
demand far under the capacity, so a dropped record on a healthy
leg is impossible by construction).
"""

from __future__ import annotations

import os
import sys

sys.dont_write_bytecode = True
_HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(_HERE, "..", "supermassive"))
sys.path.insert(0, os.path.join(_HERE, "..", "..", "scripts", "proof"))

import sm_storm  # noqa: E402
from sm_report import Ledger  # noqa: E402

FAILURES = 0


def check(name: str, ok: bool, detail: str = "") -> None:
    global FAILURES
    mark = "PASS" if ok else "FAIL"
    print(f"[{mark}] {name}" + (f" — {detail}" if detail else ""))
    if not ok:
        FAILURES += 1


def drain_dry_run() -> None:
    """The drain floor over synthetic letter streams: the slow
    leg's saturated drain (the whole window paced by the
    consumer), the fast leg's pacing-bound floor (an honest floor,
    bounded by the injector's own pace), and the degenerate
    spans the row refuses to guess on."""
    # The slow leg: 500 letters arriving 62 ms apart — a 16.1/s
    # consumer the storm's pacing saturated. The window opens at
    # the injection's start (night-cybergym-3's `since`): the
    # letters at or after it are the drain.
    slow = [("q", 100.0 + i * 0.062) for i in range(500)]
    floor, span = sm_storm._drain_floor(slow, 100.0)
    check("the slow leg's saturated drain is the whole-window rate",
          floor == 16 and abs(span - 31.0) < 0.1,
          f"floor={floor} keys/s, span={span:.1f} s")

    # The instrument's window: a banner's letters BEFORE the
    # injection began are not the drain (the clean `on` banner
    # carries hundreds of a-z characters) — the same slow stream
    # behind a banner reads the same floor, never the banner's rate.
    banner = [("z", 90.0 + i * 0.001) for i in range(300)] + slow
    floor, span = sm_storm._drain_floor(banner, 100.0)
    check("a banner before the injection is not the drain",
          floor == 16 and abs(span - 31.0) < 0.1,
          f"floor={floor} keys/s, span={span:.1f} s")
    floor, _span = sm_storm._drain_floor(banner, 90.0)
    check("a window opened before the banner reads the banner too — the control that can fail",
          floor != 16, f"floor={floor} keys/s")

    # The fast leg: the drain kept pace with the injector — the
    # floor reads the injector's own pacing (an honest lower
    # bound on the consumer, never a claim about its ceiling).
    fast = [("q", 100.0 + i * 0.005) for i in range(500)]
    floor, _span = sm_storm._drain_floor(fast, 100.0)
    check("the fast leg's floor is bounded by the injector's pacing",
          floor == 200, f"floor={floor} keys/s")

    # The degenerate shapes refuse to guess.
    floor, _span = sm_storm._drain_floor([("q", 1.0)], 1.0)
    check("a single letter refuses to name a drain",
          floor is None)
    floor, _span = sm_storm._drain_floor([], 0.0)
    check("an empty stream refuses to name a drain",
          floor is None)
    floor, _span = sm_storm._drain_floor(slow, 200.0)
    check("a window past every letter refuses to name a drain",
          floor is None)


def tail_dry_run() -> None:
    """The post-injection tail: the backlog-only phase measured
    where one exists, honestly refused where the drain kept
    pace."""
    # A backlog tail: the injection ended at 100.5, the letters
    # keep arriving at the drain's own pace for seconds after.
    tail_stream = [("q", 100.5 + i * 0.062) for i in range(200)]
    rate = sm_storm._tail_rate(tail_stream, 100.5)
    check("the backlog tail measures the steady-state drain",
          rate == 16, f"tail={rate} keys/s")

    # No tail: the drain kept pace — a handful of letters inside
    # the last press's wake, never a phase.
    kept_pace = [("q", 100.0 + i * 0.005) for i in range(500)]
    check("a drain that kept pace has no tail to name",
          sm_storm._tail_rate(kept_pace, 100.0 + 500 * 0.005) is None)

    # A too-short phase is not a phase either.
    short = [("q", 100.5 + i * 0.01) for i in range(20)]
    check("a sub-half-second tail is refused as a phase",
          sm_storm._tail_rate(short, 100.5) is None)


def judge_dry_run() -> None:
    """The knee judge's every verdict shape, over the module's own
    table patched per case (the ledger_dry_run idiom)."""
    original = sm_storm._KNEE_TABLES
    try:
        # Calibration-open day: the empty table passes with the
        # reading published.
        sm_storm._KNEE_TABLES = {}
        led = Ledger("dry-run-knee")
        out = sm_storm._judge_knee(led, "7.0", 22,
                                   "500 letters over 22.7 s")
        check("calibration-open publishes and passes",
              led.rows[-1][0] == "PASS" and out == 22
              and ">= 22 keys/s" in led.rows[-1][2],
              led.rows[-1][2])

        # A baked table: inside the band passes.
        sm_storm._KNEE_TABLES = {"7.0": (22, 8)}
        led2 = Ledger("dry-run-knee-2")
        sm_storm._judge_knee(led2, "7.0", 25, "detail")
        check("a floor inside the band passes",
              led2.rows[-1][0] == "PASS", led2.rows[-1][2])

        # A drift below the band is red the push it moves — the
        # knee's own teeth (a slowed consumer).
        led3 = Ledger("dry-run-knee-3")
        sm_storm._judge_knee(led3, "7.0", 8, "detail")
        check("a floor below the band fails",
              led3.rows[-1][0] == "FAIL", led3.rows[-1][2])

        # The forcing red: an unpinned line under a baked table.
        led4 = Ledger("dry-run-knee-4")
        sm_storm._judge_knee(led4, "6.8", 16, "detail")
        check("an unpinned line under a baked table fails",
              led4.rows[-1][0] == "FAIL", led4.rows[-1][2])

        # A missing floor never guesses.
        led5 = Ledger("dry-run-knee-5")
        sm_storm._judge_knee(led5, "7.0", None, "detail")
        check("a missing floor refuses to be judged",
              led5.rows[-1][0] == "FAIL", led5.rows[-1][2])

        # A missing line never keys the table.
        led6 = Ledger("dry-run-knee-6")
        sm_storm._judge_knee(led6, None, 22, "detail")
        check("a missing kernel line refuses to key the table",
              led6.rows[-1][0] == "FAIL", led6.rows[-1][2])
    finally:
        sm_storm._KNEE_TABLES = original


def ladder_dry_run() -> None:
    """The ladder's own ring arithmetic: the three rounds' whole
    demand (and the storm's before it) sits far under the ring's
    capacity, so a dropped record on a healthy leg is impossible
    by construction and a growth in the ledger is the drain's own
    collapse — the row's catching power, stated as arithmetic."""
    capacity, _stride, _ring_bytes, drift = sm_storm._ring_capacity()
    check("the ring's constants still parse", not drift, drift)
    storm_demand = sm_storm.STORM_SIZE * 2
    ladder_demand = sum(
        round(rate * sm_storm._LADDER_ROUND_S) for rate in sm_storm._LADDER_RATES
    )
    check("the ladder's whole demand stays under the ring",
          ladder_demand + storm_demand < capacity,
          f"storm {storm_demand} + ladder {ladder_demand} records "
          f"vs capacity {capacity}")
    # The pacing constants: each round's interval is achievable by
    # the injector's own pacing loop (the storm's 5 ms pacing is
    # the estate's proven shape; every ladder interval is slower).
    check("every ladder interval is at or above the proven pacing",
          all(1.0 / rate >= 0.005 for rate in sm_storm._LADDER_RATES),
          ", ".join(f"{1.0 / rate * 1000:.2f} ms" for rate in
                    sm_storm._LADDER_RATES))


def main() -> int:
    drain_dry_run()
    tail_dry_run()
    judge_dry_run()
    ladder_dry_run()
    if FAILURES:
        print(f"DRY-RUN: FAIL ({FAILURES} control(s) did not behave)")
        return 1
    print("DRY-RUN: PASS (every healthy case pinned, every control red)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
