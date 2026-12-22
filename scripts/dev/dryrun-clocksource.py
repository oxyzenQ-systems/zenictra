#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The clocksource witness battery's local dry-run
(night-frontier-Z10 row C).

The Z3/Z4/Z6/Z9 discipline, kept: before the push, every pure
helper proves itself against synthetic fixtures — the healthy
case pins, and every negative control FAILS as designed. The
controls here are the row's own honesty: a battery that cannot
catch a changed ruler or a coarse clocksource is a gimmick, and
these controls prove it can, before it ever rides a seat.

  - The name judge: a pinned set admits its members (a fleet
    set of two admits both), refuses a changed ruler, refuses an
    unpinned line while other lines are pinned (the forcing
    row), and publishes itself green on the calibration-open
    day (the empty table).
  - The floor judge: a tsc-shaped floor passes, an hpet-shaped
    floor passes UNDER the ceiling (the name row owns hpet's
    honesty, the ceiling owns the disaster), a refined-jiffies
    floor is caught RED, and an instrument that produced
    nothing is red as the instrument's own failure.
  - The stats arithmetic: the minimal, the median, and the
    count over a planted series, exact.
  - The line parse (the sm_drift keying, borrowed whole):
    the floor legs, the runner's -aws shape, the refusal-era
    bookworm shape, and the garbage refusal.
  - The sampler itself runs live (it is pure userspace, no
    privilege, no kernel state): its own output must be
    nonempty and honest on a healthy host.
"""

from __future__ import annotations

import os
import sys

sys.dont_write_bytecode = True
_HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(_HERE, "..", "supermassive"))

import sm_clocksource  # noqa: E402
import sm_drift  # noqa: E402
from sm_report import Ledger  # noqa: E402

FAILURES = 0


def check(name: str, ok: bool, detail: str = "") -> None:
    global FAILURES
    mark = "PASS" if ok else "FAIL"
    print(f"[{mark}] {name}" + (f" — {detail}" if detail else ""))
    if not ok:
        FAILURES += 1


def judge(name: str, table: dict[str, tuple[str, ...]],
          reading: str, line: str) -> Ledger:
    led = Ledger(f"the name judge control ({name})")
    sm_clocksource._judge_name(led, reading, line, table)
    return led


def name_judge_dry_run() -> None:
    """The name row's judge over planted tables and readings."""
    led = judge("calibration-open", {}, "tsc", "6.6")
    check(
        "the empty table publishes and passes (calibration-open day)",
        led.failures == 0 and led.rows and led.rows[0][0] == "PASS"
        and "calibration-open" in led.rows[0][2],
        f"failures={led.failures}",
    )
    led = judge("healthy member", {"6.6": ("tsc",)}, "tsc", "6.6")
    check(
        "a pinned set admits its member",
        led.failures == 0,
        f"failures={led.failures}",
    )
    led = judge("fleet set", {"7.0": ("tsc", "kvm-clock")},
                "kvm-clock", "7.0")
    check(
        "a fleet's allowed set admits every honest member",
        led.failures == 0,
        f"failures={led.failures}",
    )
    led = judge("ruler change", {"6.6": ("tsc",)}, "hpet", "6.6")
    check(
        "a changed ruler is caught RED",
        led.failures == 1 and "RULER CHANGED" in led.rows[0][2],
        f"failures={led.failures}",
    )
    led = judge("forcing row", {"6.6": ("tsc",)}, "tsc", "6.12")
    check(
        "an unpinned line is the forcing row's own red",
        led.failures == 1 and "NOT in the clocksource pin table" in led.rows[0][2],
        f"failures={led.failures}",
    )
    # The battery reads the MODULE's own table at call time — the
    # swap pattern proves it (the planted table drives the real
    # judge through the module global, restored after).
    saved = dict(sm_clocksource._CLOCKSOURCE_TABLE)
    try:
        sm_clocksource._CLOCKSOURCE_TABLE.clear()
        sm_clocksource._CLOCKSOURCE_TABLE["6.6"] = ("tsc",)
        led = Ledger("the module-table control")
        sm_clocksource._judge_name(
            led, "refined-jiffies", "6.6",
            sm_clocksource._CLOCKSOURCE_TABLE,
        )
        check(
            "a coarse ruler is refused through the module's own table",
            led.failures == 1 and "RULER CHANGED" in led.rows[0][2],
            f"failures={led.failures}",
        )
    finally:
        sm_clocksource._CLOCKSOURCE_TABLE.clear()
        sm_clocksource._CLOCKSOURCE_TABLE.update(saved)


def floor_judge_dry_run() -> None:
    """The floor row's judge over planted granularity readings."""
    led = Ledger("the floor judge control (tsc)")
    sm_clocksource._judge_granularity(led, 41, 209, 195_000)
    check(
        "a tsc-shaped floor passes and publishes",
        led.failures == 0 and "41 ns" in led.rows[0][2],
        f"failures={led.failures}",
    )
    led = Ledger("the floor judge control (hpet)")
    sm_clocksource._judge_granularity(led, 2_500, 6_800, 120_000)
    check(
        "an hpet-shaped floor passes under the ceiling (the name row owns it)",
        led.failures == 0,
        f"failures={led.failures}",
    )
    led = Ledger("the floor judge control (jiffies)")
    sm_clocksource._judge_granularity(led, 3_900_000, 4_100_000, 60)
    check(
        "a refined-jiffies floor is caught RED",
        led.failures == 1 and "coarse clocksource" in led.rows[0][2],
        f"failures={led.failures}",
    )
    led = Ledger("the floor judge control (no samples)")
    sm_clocksource._judge_granularity(led, 0, 0, 0)
    check(
        "an empty sample is the instrument's own red",
        led.failures == 1,
        f"failures={led.failures}",
    )


def stats_dry_run() -> None:
    """The pure stats half, exact over a planted series."""
    stats = sm_clocksource._granularity_stats([5, 5, 7, 9])
    check(
        "the stats tuple is (min, median, count), exact",
        stats == (5, 6, 4),
        f"stats={stats}",
    )
    check(
        "an empty series refuses its stats",
        sm_clocksource._granularity_stats([]) is None,
    )


def line_parse_dry_run() -> None:
    """The borrowed keying, pinned to the shapes the fleet rides."""
    cases = [
        ("6.6.162", "6.6"),
        ("6.8.0-155-generic", "6.8"),
        ("7.0.0-1018-aws", "7.0"),
        ("6.1.0-50-amd64", "6.1"),
        # The RT lines key as their OWN line (night-frontier-Z10
        # row B): Debian's '-rt' and Ubuntu's 'realtime' markers
        # both carry the suffix, so a plain line's pins never
        # judge an RT seat and an RT pin never judges a plain one.
        ("6.12.117+deb13-rt-amd64", "6.12-rt"),
        ("6.8.1-1015-realtime", "6.8-rt"),
    ]
    for release, want in cases:
        check(
            f"the line parse keys {release!r}",
            sm_drift._major_minor(release) == want,
            f"got {sm_drift._major_minor(release)!r}, want {want!r}",
        )
    check(
        "the line parse refuses garbage",
        sm_drift._major_minor("not-a-kernel") is None,
    )
    check(
        "a plain line never carries the rt suffix",
        "-rt" not in (sm_drift._major_minor("6.8.0-155-generic") or ""),
    )


def sampler_dry_run() -> None:
    """The sampler runs live (pure userspace): its own output
    must be nonempty and honest on a healthy host — the dry-run
    host's clock is the control seat."""
    diffs = sm_clocksource._sample_granularity()
    stats = sm_clocksource._granularity_stats(diffs)
    check(
        "the live sampler produces its sample",
        stats is not None and stats[2] > 0,
        f"stats={stats}",
    )
    if stats is not None:
        check(
            "the live sampler's minimum is positive",
            stats[0] > 0,
            f"min={stats[0]} ns",
        )
        check(
            "the live sampler's minimum stays sane (under 10 ms)",
            stats[0] < 10_000_000,
            f"min={stats[0]} ns",
        )


def constants_dry_run() -> None:
    """The battery's own arithmetic, pinned (the Z1 discipline)."""
    check(
        "the ceiling sits below one jiffy (the disaster is catchable)",
        1_000 <= sm_clocksource._GRANULARITY_CEILING_NS < 1_000_000,
        f"ceiling={sm_clocksource._GRANULARITY_CEILING_NS} ns",
    )
    check(
        "the sample budget is bounded on both axes",
        sm_clocksource._SAMPLES_CAP >= 1_000
        and sm_clocksource._TIME_BUDGET_S <= 1.0,
        f"cap={sm_clocksource._SAMPLES_CAP}, "
        f"budget={sm_clocksource._TIME_BUDGET_S} s",
    )
    check(
        "the table ships calibration-open (the Z6 law)",
        sm_clocksource._CLOCKSOURCE_TABLE == {},
        f"table={sm_clocksource._CLOCKSOURCE_TABLE}",
    )


def main() -> int:
    name_judge_dry_run()
    floor_judge_dry_run()
    stats_dry_run()
    line_parse_dry_run()
    sampler_dry_run()
    constants_dry_run()
    if FAILURES:
        print(f"DRY-RUN: FAIL ({FAILURES} control(s) did not behave)")
        return 1
    print("DRY-RUN: PASS (every healthy case pinned, every control red)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
