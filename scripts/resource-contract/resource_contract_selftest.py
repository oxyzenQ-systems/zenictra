#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The resource contract engine's selftest (night-independent-3).

The pure-parser tier: every measurement helper the engine reads
/proc with is pinned here against hand-computed expectations, on
stable python, no root, no kernel, no binary — the instrument proves
itself before the instrument proves the player. A red here is a
broken measurement, never a slow player.

Rides the same import-free posture the estate's selftests carry:
this file imports only stdlib and the engine module beside it, and
runs anywhere a python3 exists — including a sandbox without a tap.
"""

from __future__ import annotations

import os
import sys

sys.dont_write_bytecode = True
os.environ["PYTHONDONTWRITEBYTECODE"] = "1"

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from resource_contract import (  # noqa: E402
    Ledger,
    Sample,
    categorize_fd,
    fd_census,
    find_player_pid,
    judge_fd_census,
    unix_table_inodes,
    kernel_floor_ok,
    parse_kernel_release,
    player_alive,
    player_words,
    window_cpu_pct,
    window_rss,
)

FAILURES = 0


def check(name: str, ok: bool, detail: str = "") -> None:
    global FAILURES
    mark = "PASS" if ok else "FAIL"
    if not ok:
        FAILURES += 1
    tail = f" — {detail}" if detail else ""
    print(f"[{mark}] {name}{tail}", flush=True)


def main() -> int:
    print("── the release parser " + "─" * 40, flush=True)
    check("parse 6.8.0-1018-azure", parse_kernel_release("6.8.0-1018-azure") == (6, 8))
    check("parse 6.6.162", parse_kernel_release("6.6.162") == (6, 6))
    check("parse rc shape", parse_kernel_release("6.13-rc5") == (6, 13))
    check("parse garbage answers None", parse_kernel_release("not-a-kernel") is None)
    check("floor admits 6.6.0", kernel_floor_ok("6.6.0-arch1-1"))
    check("floor admits 6.8", kernel_floor_ok("6.8.0-1018-azure"))
    check("floor refuses 6.5", not kernel_floor_ok("6.5.0"))
    check("floor refuses the superseded 6.1", not kernel_floor_ok("6.1.0-arch1-1"))
    check("floor refuses garbage", not kernel_floor_ok("unreadable"))

    print("── the cpu window math " + "─" * 41, flush=True)
    # 50 ticks at 100 Hz across 5 s = 10% of one core.
    win = [Sample(0.0, 100, 12000), Sample(5.0, 150, 12500)]
    pct, measured = window_cpu_pct(win, 100)
    check("cpu pct 10% over 5s", measured and abs(pct - 10.0) < 0.01,
          f"measured {pct:.2f}%")
    # Zero delta ticks = 0%.
    win = [Sample(0.0, 100, 12000), Sample(5.0, 100, 12000)]
    pct, measured = window_cpu_pct(win, 100)
    check("cpu pct 0% idle", measured and pct == 0.0)
    # A one-sample window is not a measurement (the honest SKIP).
    pct, measured = window_cpu_pct([Sample(0.0, 100, 12000)], 100)
    check("cpu pct refuses a one-sample window", not measured)
    # 20 ticks at 250 Hz across 4 s = 2%.
    win = [Sample(0.0, 0, 8000), Sample(4.0, 20, 8000)]
    pct, measured = window_cpu_pct(win, 250)
    check("cpu pct honors SC_CLK_TCK", measured and abs(pct - 2.0) < 0.01)

    print("── the rss window math " + "─" * 42, flush=True)
    win = [Sample(0.0, 0, 12000), Sample(1.0, 5, 14000),
           Sample(2.0, 10, 13000), Sample(3.0, 15, None)]
    peak, last = window_rss(win)
    check("rss peak is the max", peak == 14000, f"peak {peak}")
    check("rss settled is the last read", last == 13000, f"last {last}")
    peak, last = window_rss([Sample(0.0, 0, None)])
    check("rss window without reads answers None", peak is None and last is None)

    print("── the ledger verdicts " + "─" * 42, flush=True)
    led = Ledger()
    led.result("a probe", "PASS")
    led.contract("a contract", "< 1", "0.5", True)
    line = led.verdict_line(True)
    check("green verdict says PASS", line.startswith("RRC-VERDICT: PASS"), line)
    led2 = Ledger()
    led2.result("a probe", "FAIL", "the reason names itself")
    line = led2.verdict_line(False)
    check("red verdict says FAIL", line.startswith("RRC-VERDICT: FAIL"), line)
    led3 = Ledger()
    led3.result("a probe", "SKIP", "the instrument is missing")
    line = led3.verdict_line(True)
    check("skip verdict stays PASS and names the skip",
          line.startswith("RRC-VERDICT: PASS") and "1 honest skip" in line, line)

    print("── the liveness law " + "─" * 44, flush=True)
    # night-cybergym-1: a dead player is a RED row with its own
    # words, never a quiet "too few snapshots" skip — the helpers
    # the phase boundaries gate on, pinned here.
    check("a None pid is not alive", not player_alive(None))
    check("a dead pid is not alive",
          not player_alive(4000000), "/proc/4000000 must not exist")
    self_pid = os.getpid()
    check("the selftest's own pid is alive", player_alive(self_pid))
    import tempfile
    with tempfile.NamedTemporaryFile("w+b", suffix=".err", delete=False) as fh:
        fh.write(b"the gate: off\n")
        err_path = fh.name
    try:
        check("the player's words read from the capture",
              player_words(err_path) == "the gate: off")
        check("a missing capture answers honestly",
              player_words("/nonexistent/zenrrc/words") == "(no captured words)")
    finally:
        os.unlink(err_path)
    with tempfile.NamedTemporaryFile("w+b", suffix=".err", delete=False) as fh:
        pass
    try:
        check("an empty capture names its silence",
              player_words(err_path := fh.name) == "(silent)")
    finally:
        os.unlink(fh.name)

    print("── the player scan posture " + "─" * 40, flush=True)
    check("the player scan answers None on a clean host",
          find_player_pid("definitely-not-a-real-user-zenrrc") is None)

    print("── the held-fd surface " + "─" * 41, flush=True)
    # The categorizer: every pinned shape answers its category, every
    # foreign shape answers unknown (the row's red is born here).
    for target, category in (
        ("/sys/fs/bpf/zenictra/control", "pin"),
        ("/dev/uinput", "uinput"),
        ("socket:[12345]", "socket"),
        ("memfd:zenictra-canvas (deleted)", "memfd"),
        ("pipe:[67890]", "pipe"),
        ("/dev/null", "stdio"),
        ("/dev/pts/3", "stdio"),
        ("anon_inode:[eventpoll]", "anon"),
    ):
        check(f"categorize {target!r}", categorize_fd(target) == category,
              category)
    # (A socket's FAMILY is not visible in the fd target — every
    # socket reads "socket:[inode]"; the family witness is the unix
    # table row below, never the categorizer's guess.)
    check("the harness's own capture file under the session workdir is a named category",
          categorize_fd("/home/runner/.zt-battery/zenrrc-54ysixdd/player.err",
                        "/home/runner/.zt-battery/zenrrc-54ysixdd") == "harness")
    for target in (
        "/dev/input/event3",    # a device grab the contract forbids
        "/home/user/.config/zenictra/zenictra.toml",  # a held config file
        "anon_inode",           # a truncated target
    ):
        check(f"the foreign target {target!r} answers unknown",
              categorize_fd(target) == "unknown")

    # The judge: a census inside the categories is green with the
    # counts named; an fd outside them is red with the target named;
    # a held socket outside the unix family is red with the inode named.
    ok, detail = judge_fd_census({"pin": 3, "uinput": 2, "socket": 1,
                                  "memfd": 4, "pipe": 2}, [])
    check("a clean census is green with the counts named",
          ok and "pin 3" in detail and "uinput 2" in detail, detail)
    ok, detail = judge_fd_census({"pin": 3, "unknown": 1},
                                 ["/dev/input/event3"])
    check("a device grab is red with the target named",
          not ok and "/dev/input/event3" in detail, detail)
    ok, detail = judge_fd_census({"socket": 2}, [], ["12345"])
    check("a socket outside the unix family is red with the inode named",
          not ok and "12345" in detail and "unix family" in detail, detail)

    # The unix-table parser over a planted table: the inode column
    # parsed, the header skipped, a short table answering empty.
    with tempfile.NamedTemporaryFile("w", suffix=".unix", delete=False) as fh:
        fh.write(
            "Num       RefCount Protocol Flags    Type St Inode Path\n"
            "0000000000000000: 00000002 00000000 00010000 0001 01 4210 /run/user/1000/wayland-0\n"
            "0000000000000001: 00000001 00000000 00000000 0001 01 4211\n"
        )
        planted = fh.name
    try:
        parsed = unix_table_inodes(planted)
        check("the unix table's inode column parses",
              parsed == {"4210", "4211"}, ", ".join(sorted(parsed)))
    finally:
        os.unlink(planted)
    check("a missing unix table answers empty",
          unix_table_inodes("/nonexistent/net/unix") == set())

    # The live census over the selftest's own pid: it runs, it counts,
    # and its reason lane stays silent (the reader's own proof).
    counts, unknown, sockets, why = fd_census(os.getpid())
    check("the census of a living pid answers counts, not a reason",
          not why and bool(counts), why or ", ".join(
              f"{k} {v}" for k, v in sorted(counts.items())))
    _, _, _, why = fd_census(999_999_999)
    check("the census of a dead pid names its absence",
          "does not read" in why, why)

    if FAILURES:
        print(f"SELFTEST-VERDICT: FAIL ({FAILURES} check(s) failed)", flush=True)
        return 1
    print("SELFTEST-VERDICT: PASS (the instrument measures what it claims)", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
