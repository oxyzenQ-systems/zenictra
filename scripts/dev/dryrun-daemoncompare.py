#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The daemon comparison battery's local dry-run
(night-frontier-Z10 row A).

The Z3/Z4/Z6/Z9 discipline, kept: before the push, every pure
helper proves itself against synthetic fixtures — the healthy
case pins, and every negative control FAILS as designed. The
controls here are the battery's own honesty: a census that
cannot catch a grown held surface, a drifted residency, or a
planted estate residue is a gimmick, and these controls prove
it can, before it ever rides a seat. The judges never see a
process, a socket, or a kernel — the fixtures are the shapes
the live battery reads.

  - The fd categorization: the socket, the uinput device, the
    anon inodes, and the null/urandom devices all name their
    categories; a planted backdoor fd (/etc/passwd, /etc/shadow)
    falls outside and is the held-surface red's own material.
  - The census judge: the empty table publishes and passes
    (calibration-open day); a pinned line admits its readings;
    an RSS drift past the band is caught RED; an unpinned line
    while others are pinned is the forcing row's red.
  - The /proc parsers: the stat line's utime/stime (robust to
    a comm with parens), the status's VmRSS and context
    switches, and the kernel's unix table census (the daemon's
    live socket counted, a planted zenictra socket counted —
    the estate-side census's own material).
  - The socket-path hygiene: the battery's private socket home
    never contains the estate's name (the estate-side census
    scans for it; a false positive would be a lying row).
"""

from __future__ import annotations

import os
import sys

sys.dont_write_bytecode = True
_HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(_HERE, "..", "supermassive"))
sys.path.insert(0, os.path.join(_HERE, "..", "..", "scripts", "proof"))

import sm_daemoncompare  # noqa: E402
from sm_report import Ledger  # noqa: E402

FAILURES = 0


def check(name: str, ok: bool, detail: str = "") -> None:
    global FAILURES
    mark = "PASS" if ok else "FAIL"
    print(f"[{mark}] {name}" + (f" — {detail}" if detail else ""))
    if not ok:
        FAILURES += 1


def categorize_dry_run() -> None:
    cases = [
        ("socket:[4242]", "socket"),
        ("/dev/uinput", "uinput"),
        ("anon_inode:[eventpoll]", "anon_inode"),
        ("anon_inode:[signalfd]", "anon_inode"),
        ("/dev/null", "/dev/null"),
        ("/dev/urandom", "/dev/urandom"),
    ]
    for target, want in cases:
        check(
            f"the fd {target!r} names its category",
            sm_daemoncompare._categorize_fd(target) == want,
            f"got {sm_daemoncompare._categorize_fd(target)!r}",
        )
    for target in ("/etc/passwd", "/etc/shadow", "/home/zed/.ssh/id_rsa"):
        check(
            f"the planted backdoor fd {target!r} falls outside",
            sm_daemoncompare._categorize_fd(target)
            == sm_daemoncompare._FD_UNKNOWN,
            "the held-surface red's own material",
        )


def census_judge_dry_run() -> None:
    led = Ledger("the census judge control (calibration-open)")
    sm_daemoncompare._judge_census(led, "6.6", 1184, 5, {})
    check(
        "the empty table publishes and passes (calibration-open day)",
        led.failures == 0 and led.rows[0][0] == "PASS"
        and "1184 kB RSS" in led.rows[0][2],
        f"failures={led.failures}",
    )
    table = {"6.6": {"rss_kb": (1200, 400), "fds": (5, 2)}}
    led = Ledger("the census judge control (healthy)")
    sm_daemoncompare._judge_census(led, "6.6", 1184, 5, table)
    check(
        "a pinned line admits its readings",
        led.failures == 0,
        f"failures={led.failures}",
    )
    led = Ledger("the census judge control (rss drift)")
    sm_daemoncompare._judge_census(led, "6.6", 4000, 5, table)
    check(
        "an RSS drift past the band is caught RED",
        led.failures == 1 and "rss_kb" in led.rows[0][2],
        f"failures={led.failures}",
    )
    led = Ledger("the census judge control (fd drift)")
    sm_daemoncompare._judge_census(led, "6.6", 1184, 10, table)
    check(
        "an fd-count drift past the band is caught RED",
        led.failures == 1 and "fds" in led.rows[0][2],
        f"failures={led.failures}",
    )
    led = Ledger("the census judge control (forcing)")
    sm_daemoncompare._judge_census(led, "6.12", 1184, 5, table)
    check(
        "an unpinned line is the forcing row's red",
        led.failures == 1
        and "NOT in the daemon pin table" in led.rows[0][2],
        f"failures={led.failures}",
    )


def parsers_dry_run() -> None:
    stat = ("4242 (ydotoold) S 1 0 1 1 0 1 0 0 0 0 3 7 0 0 0 1 0 0 "
            "1 0 0")
    check(
        "the stat parse reads utime/stime, robust to the comm",
        sm_daemoncompare._stat_cpu_ticks(stat) == (3, 7),
        f"got {sm_daemoncompare._stat_cpu_ticks(stat)}",
    )
    stat_paren = ("4242 (a (weird) name) S 1 0 1 1 0 1 0 0 0 0 "
                  "11 13 0 0")
    check(
        "the stat parse survives a comm with parens",
        sm_daemoncompare._stat_cpu_ticks(stat_paren) == (11, 13),
        f"got {sm_daemoncompare._stat_cpu_ticks(stat_paren)}",
    )
    check(
        "the stat parse refuses a shapeless line",
        sm_daemoncompare._stat_cpu_ticks("garbage") is None,
    )
    status = (
        "Name:\tydotoold\n"
        "VmPeak:\t   2200 kB\n"
        "VmRSS:\t   1184 kB\n"
        "voluntary_ctxt_switches:\t12\n"
        "nonvoluntary_ctxt_switches:\t3\n"
    )
    check(
        "the status parse reads VmRSS and both switch counts",
        sm_daemoncompare._status_facts(status) == {
            "rss_kb": 1184,
            "voluntary_ctxt_switches": 12,
            "nonvoluntary_ctxt_switches": 3,
        },
        f"got {sm_daemoncompare._status_facts(status)}",
    )
    check(
        "the status parse refuses a shapeless text",
        sm_daemoncompare._status_facts("nothing here") is None,
    )
    unix = (
        "Num       RefCount Protocol Flag    Type St Inode Path\n"
        f" 0: 3 00000001 00000000 0001 01  99999 {sm_daemoncompare._SOCKET_PATH}\n"
        " 0: 2 00000001 00000000 0001 01  99998 /tmp/.some.other.sock\n"
        " 1: 5 00000001 00000000 0002 01  99997 /run/zenictra/never.sock\n"
    )
    counts = sm_daemoncompare._unix_table_sockets(unix)
    check(
        "the unix table counts the daemon's live socket once",
        counts.get(sm_daemoncompare._SOCKET_PATH) == 1,
        f"counts={counts}",
    )
    check(
        "the unix table counts a planted zenictra socket (the estate-side material)",
        counts.get("zenictra") == 1,
        f"counts={counts}",
    )
    empty = sm_daemoncompare._unix_table_sockets("")
    check(
        "the unix table refuses to count an empty table",
        not empty,
        f"counts={empty}",
    )


def hygiene_dry_run() -> None:
    """The battery's own paths never collide with the estate's
    name (the estate-side census scans for it)."""
    check(
        "the socket home carries no zenictra-shaped name",
        "zenictra" not in sm_daemoncompare._SOCKET_DIR
        and "zenictra" not in sm_daemoncompare._SOCKET_PATH,
        f"dir={sm_daemoncompare._SOCKET_DIR}",
    )
    check(
        "the idle window is bounded on every seat",
        1 <= sm_daemoncompare._WINDOW_S <= 15
        and 0 < sm_daemoncompare._SETTLE_S < 3,
        f"window={sm_daemoncompare._WINDOW_S}s "
        f"settle={sm_daemoncompare._SETTLE_S}s",
    )
    check(
        "the fd categories are a real pinned set",
        len(sm_daemoncompare._FD_CATEGORIES) >= 3,
        f"categories={sorted(sm_daemoncompare._FD_CATEGORIES.values())}",
    )
    check(
        "the pin table ships calibration-open (the Z6 law)",
        sm_daemoncompare._DAEMON_TABLE == {},
        f"table={sm_daemoncompare._DAEMON_TABLE}",
    )


def estate_census_dry_run() -> None:
    """The estate-side census's own filter: the engine's row
    (a python process whose argv references the tree), the
    witness's row (a ydotoold under /opt/zenictra/), and the
    sudo row must NOT count; a planted player row and a
    planted transient verb row must count — the filter judges
    the estate's VERB shape, never the path's name."""
    ps = "\n".join([
        "root      101  0.0  python3 /opt/zenictra/scripts/supermassive/supermassive-test.py --full --binary /usr/bin/zenictra --user zed",
        "root      102  0.0  sudo -n -u zed /opt/zenictra/ydotoold -p /tmp/zenmass-daemon/ctl.sock",
        "zed       103  0.0  /opt/zenictra/ydotoold -p /tmp/zenmass-daemon/ctl.sock",
        "root      104  0.0  /bin/bash /opt/zenictra/scripts/supermassive/supermassive-test.sh --full",
    ])
    check(
        "the engine's own rows never count",
        sm_daemoncompare._estate_process_rows(ps) == 0,
        f"counted={sm_daemoncompare._estate_process_rows(ps)}",
    )
    planted = ps + "\nzed       105  0.0  /usr/bin/zenictra on"
    check(
        "a planted player row counts",
        sm_daemoncompare._estate_process_rows(planted) == 1,
        f"counted={sm_daemoncompare._estate_process_rows(planted)}",
    )
    planted2 = ps + "\nroot      106  0.0  sudo -n -u zed /usr/bin/zenictra status"
    check(
        "a planted transient verb row counts",
        sm_daemoncompare._estate_process_rows(planted2) == 1,
        f"counted={sm_daemoncompare._estate_process_rows(planted2)}",
    )
    check(
        "an empty table counts nothing",
        sm_daemoncompare._estate_process_rows("") == 0,
    )


def stdio_exclusion_dry_run() -> None:
    """The launcher's stdio triple: the census's fd walk reads
    /proc, so the control pins the EXCLUSION's own contract by
    number — the triple is the battery's plumbing, the judge
    never sees it, and the source's own idle set (the uinput
    fd, the control socket, nothing else) is what the
    categories admit."""
    held = [
        "/dev/uinput",
        "socket:[4242]",
    ]
    check(
        "the witness's source-read idle set is fully categorized",
        all(
            sm_daemoncompare._categorize_fd(t) != sm_daemoncompare._FD_UNKNOWN
            for t in held
        ),
        f"held={held}",
    )
    check(
        "the launcher's plumbing shapes are not the artifact's surface",
        all(
            sm_daemoncompare._categorize_fd(t) in (
                "/dev/null", sm_daemoncompare._FD_UNKNOWN,
            )
            for t in ("pipe:[999]", "/dev/null")
        ),
        "the pipe would be red if it rode the census — excluded "
        "by number, named in the walk's own docstring",
    )


def main() -> int:
    categorize_dry_run()
    census_judge_dry_run()
    parsers_dry_run()
    estate_census_dry_run()
    stdio_exclusion_dry_run()
    hygiene_dry_run()
    if FAILURES:
        print(f"DRY-RUN: FAIL ({FAILURES} control(s) did not behave)")
        return 1
    print("DRY-RUN: PASS (every healthy case pinned, every control red)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
