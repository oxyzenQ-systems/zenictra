# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The idle witness battery (night-independent-3).

The parked player on a REAL seat, sampled from /proc: the idle CPU
contract (a zero-keystroke player is quiet — under 1 percent of one
core) and the settled RSS baseline (the calibration datum the
resource contract's first ceiling tightens from). The zero-timer law
with a witness: the player's poll loop wakes on events, never on
clocks.
"""

from __future__ import annotations

import os
import sys
import threading
import time

sys.dont_write_bytecode = True

from sm_report import Ledger, Step  # noqa: E402


def _ticks(pid: int) -> int | None:
    try:
        stat = open(f"/proc/{pid}/stat", encoding="utf-8").read()
        fields = stat.rsplit(")", 1)[1].split()
        return int(fields[11]) + int(fields[12])
    except (OSError, IndexError, ValueError):
        return None


def _rss_kb(pid: int) -> int | None:
    try:
        for line in open(f"/proc/{pid}/smaps_rollup", encoding="utf-8"):
            if line.startswith("Rss:"):
                return int(line.split()[1])
    except (OSError, ValueError):
        pass
    return None


def _thread_stats(pid: int) -> int:
    try:
        return int(open(f"/proc/{pid}/status", encoding="utf-8").read()
                   .split("Threads:")[1].split()[0])
    except (OSError, IndexError):
        return 0


def battery(led: Ledger, pid: int) -> None:
    with Step(led, f"the parked player (pid {pid}) holds the idle contract"):
        t0 = time.monotonic()
        tick0 = _ticks(pid)
        rss0 = _rss_kb(pid)
        time.sleep(10)
        t1 = time.monotonic()
        tick1 = _ticks(pid)
        rss1 = _rss_kb(pid)

        if tick0 is None or tick1 is None:
            led.fail_row("the player's /proc accounting reads",
                         f"ticks {tick0}..{tick1}")
            return
        clk = os.sysconf("SC_CLK_TCK")
        cpu = ((tick1 - tick0) / clk) / (t1 - t0) * 100.0
        if cpu < 1.0:
            led.pass_row(
                "the parked player's idle CPU is quiet",
                f"{cpu:.2f}% of one core over a 10 s window (bound 1%)",
            )
        else:
            led.fail_row(
                "the parked player's idle CPU is quiet",
                f"{cpu:.2f}% breaches the 1% bound (a timer woke it)",
            )

        if rss0 is not None and rss1 is not None:
            growth = rss1 - rss0
            if growth < 1024:
                led.pass_row(
                    "the parked player's RSS holds (no idle growth)",
                    f"{rss0} KB to {rss1} KB over 10 s ({growth:+d} KB)",
                )
            else:
                led.fail_row(
                    "the parked player's RSS holds (no idle growth)",
                    f"{growth:+d} KB of silent growth is a leak shape",
                )
            led.info(f"the settled RSS baseline: {rss1} KB (the calibration datum)")
        else:
            led.skip_row("the parked player's RSS holds",
                         "smaps_rollup unreadable for this pid")

        threads = _thread_stats(pid)
        if threads:
            led.info(f"the player runs {threads} thread(s) while parked")
