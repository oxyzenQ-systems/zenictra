#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The survival battery's local dry-run (night-frontier-Z3).

The Z2 discipline, kept: before the push, every parse-shaped
helper proves itself against synthetic fixtures — the healthy case
pins, and every negative control FAILS as designed. The sandbox
kernel is below the 6.6 floor (the standing posture — the full
battery stays CI-carried), so the rows here are the shapes the
sandbox CAN prove: the S3-cycle classifier over a fake sysfs tree
(thawed/absent/refused, each with its fail detail), the id
drift's comparison logic, and the dropped-row arithmetic. The
bpf(2) mechanics themselves were proven live by Z2's dry-run (the
kernel answers the unprivileged call with a named refusal) and
ride the same bytes here.
"""

from __future__ import annotations

import os
import sys
import tempfile
import time

sys.dont_write_bytecode = True
_HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(_HERE, "..", "supermassive"))
sys.path.insert(0, os.path.join(_HERE, "..", "..", "scripts", "proof"))

import sm_survival  # noqa: E402
from sm_report import Ledger  # noqa: E402

FAILURES = 0


def check(name: str, ok: bool, detail: str = "") -> None:
    global FAILURES
    mark = "PASS" if ok else "FAIL"
    print(f"[{mark}] {name}" + (f" — {detail}" if detail else ""))
    if not ok:
        FAILURES += 1


def fixture_sysfs(state_listed: str, wakealarm_writable: bool):
    """A fake /sys power surface: the state file's content is the
    supported list; the wakealarm exists per the flag."""
    root = tempfile.mkdtemp(prefix="zenz3-")
    os.makedirs(os.path.join(root, "sys", "power"), exist_ok=True)
    with open(os.path.join(root, "sys", "power", "state"), "w") as fh:
        fh.write(state_listed)
    rtc = os.path.join(root, "sys", "class", "rtc", "rtc0")
    if wakealarm_writable:
        os.makedirs(rtc, exist_ok=True)
        open(os.path.join(rtc, "wakealarm"), "w").close()
    return root


def classifier_dry_run() -> None:
    """The S3 classifier's three outcomes over a fake sysfs tree,
    with the real module's paths redirected into it."""
    # The module reads absolute /sys paths; the dry run swaps them
    # per case through the module's own constants being re-bound —
    # the classifier is refactored to take its paths from the
    # caller, so the battery keeps the real paths and the dry run
    # owns its own.
    import types

    # absent: no mem in the supported list
    root = fixture_sysfs("disk\n", True)
    outcome, detail = sm_survival._classify_s3(
        os.path.join(root, "sys", "power", "state"),
        os.path.join(root, "sys", "class", "rtc", "rtc0", "wakealarm"),
        fake_write=None,
    )
    check("the classifier names an S3-absent guest", outcome == "absent", detail)

    # absent: no state file at all
    outcome, detail = sm_survival._classify_s3(
        "/nonexistent/power/state",
        "/nonexistent/rtc/wakealarm",
        fake_write=None,
    )
    check("the classifier names a missing state file absent", outcome == "absent", detail)

    # refused: mem listed, wakealarm missing
    root = fixture_sysfs("freeze mem disk\n", False)
    outcome, detail = sm_survival._classify_s3(
        os.path.join(root, "sys", "power", "state"),
        os.path.join(root, "sys", "class", "rtc", "rtc0", "wakealarm"),
        fake_write=None,
    )
    check("the classifier names a missing wakealarm refused", outcome == "refused", detail)

    # refused: the mem write returns instantly (a no-op, never a freeze)
    root = fixture_sysfs("freeze mem disk\n", True)
    outcome, detail = sm_survival._classify_s3(
        os.path.join(root, "sys", "power", "state"),
        os.path.join(root, "sys", "class", "rtc", "rtc0", "wakealarm"),
        fake_write=lambda path, data: None,  # instant return: no freeze
    )
    check("the classifier catches a no-op mem write", outcome == "refused", detail)

    # refused: the mem write raises (the kernel refused the suspend)
    def boom(path, data):
        raise OSError(16, "Device or resource busy")

    root = fixture_sysfs("freeze mem disk\n", True)
    outcome, detail = sm_survival._classify_s3(
        os.path.join(root, "sys", "power", "state"),
        os.path.join(root, "sys", "class", "rtc", "rtc0", "wakealarm"),
        fake_write=boom,
    )
    check("the classifier names a refused mem write", outcome == "refused", detail)

    # refused on the BOOTTIME clock while monotonic reads small: the
    # first live run's exact shape — the kernel froze for real (its
    # own log carried the S3 wake, five dmesg seconds apart) while
    # CLOCK_MONOTONIC read 0.12 s, because monotonic STOPS under
    # suspend by design. The classifier must read the jump on
    # CLOCK_BOOTTIME (the clock that includes suspend time) or it
    # calls a real freeze a no-op; the dry run pins the fixed
    # behavior: boottime jumped, monotonic did not, the verdict is
    # thawed.
    root = fixture_sysfs("freeze mem disk\n", True)

    class SplitClock:
        """The live run's shape: monotonic stops under suspend,
        boottime carries it."""

        def __init__(self):
            self.small = 1000.0
            self.big = 1000.0

        def monotonic(self):
            return self.small

        def time(self):
            return self.small + 1700000000.0

        def boottime(self):
            return self.big

    split = SplitClock()

    def split_write(path, data):
        if path.endswith("/state"):
            split.small += 0.12   # monotonic: stopped under suspend
            split.big += 5.0      # boottime: carried the freeze

    outcome, detail = sm_survival._classify_s3(
        os.path.join(root, "sys", "power", "state"),
        os.path.join(root, "sys", "class", "rtc", "rtc0", "wakealarm"),
        fake_write=split_write,
        clock=split,
    )
    check("a real freeze reads thawed on the boottime clock",
          outcome == "thawed", detail)

    # thawed: the mem write "blocks" 6 s by every clock (the
    # uniform shape)
    root = fixture_sysfs("freeze mem disk\n", True)

    class FakeClock:
        def __init__(self):
            self.now = 1000.0

        def monotonic(self):
            return self.now

        def time(self):
            return self.now + 1700000000.0

        def boottime(self):
            return self.now

    clock = FakeClock()

    def slow_write(path, data):
        if path.endswith("/state"):
            clock.now += 6.0  # the freeze held six seconds

    outcome, detail = sm_survival._classify_s3(
        os.path.join(root, "sys", "power", "state"),
        os.path.join(root, "sys", "class", "rtc", "rtc0", "wakealarm"),
        fake_write=slow_write,
        clock=clock,
    )
    check("the classifier names a real freeze thawed", outcome == "thawed", detail)


def ledger_dry_run() -> None:
    """The dropped row's arithmetic against a patched ledger read
    (the sandbox has no pins — the battery's own reader is the
    thing being driven, both values injected)."""
    original = sm_survival._read_dropped
    try:
        # clean: before 0, after 0
        sm_survival._read_dropped = lambda: (0, "")
        led = Ledger("dry-run")
        sm_survival._dropped_row(led, (0, ""), "the dry-run churn")
        check("the dropped row passes on a clean ledger",
              led.rows[-1][0] == "PASS", led.rows[-1][2])
        # grown: before 0, after 3
        sm_survival._read_dropped = lambda: (3, "")
        led2 = Ledger("dry-run-2")
        sm_survival._dropped_row(led2, (0, ""), "the dry-run churn")
        check("the dropped row fails when the ledger grew",
              led2.rows[-1][0] == "FAIL", led2.rows[-1][2])
        # unreadable: the instrument lost its own read
        sm_survival._read_dropped = lambda: (None, "bpf(BPF_OBJ_GET, ...) failed")
        led3 = Ledger("dry-run-3")
        sm_survival._dropped_row(led3, (0, ""), "the dry-run churn")
        check("the dropped row fails when the read is lost",
              led3.rows[-1][0] == "FAIL", led3.rows[-1][2])
    finally:
        sm_survival._read_dropped = original


def id_drift_dry_run() -> None:
    """The survival ids' drift comparison (pure logic)."""
    before = {"tap": 10, "control": 20, "events": 30}
    same = {"tap": 10, "control": 20, "events": 30}
    drifted = {name: (before[name], after)
               for name, after in same.items() if after != before[name]}
    check("no drift on identical ids", not drifted)
    re_created = dict(before); re_created["tap"] = 11
    drifted = {name: (before[name], after)
               for name, after in re_created.items() if after != before[name]}
    check("a re-created program is named", drifted == {"tap": (10, 11)},
          str(drifted))


def main() -> int:
    classifier_dry_run()
    ledger_dry_run()
    id_drift_dry_run()
    if FAILURES:
        print(f"DRY-RUN: FAIL ({FAILURES} control(s) did not behave)")
        return 1
    print("DRY-RUN: PASS (every healthy case pinned, every control red)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
