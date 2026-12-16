# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The tap metrics battery (night-independent-3).

The tap measured as an instrument, not a story: the full observation
domain typed once (all 26 letters through the kernel filter), the
tap-to-player latency measured per key with percentiles, and the
per-letter delivery asserted loss-free. The proof battery proves the
letters arrive (10 keys); this battery measures the whole domain and
its latency distribution (26 keys, p50/p95/max against the 200 ms
bound the proof lane publishes).
"""

from __future__ import annotations

import os
import subprocess
import sys
import time

sys.dont_write_bytecode = True

_PROOF_DIR = os.path.join(
    os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))),
    "scripts", "proof",
)
if _PROOF_DIR not in sys.path:
    sys.path.insert(0, _PROOF_DIR)

from pr_inject import UinputKeyboard, _letter_codes, letter_for_code  # noqa: E402
from pr_window import _PlayerReader  # noqa: E402
from sm_env import run  # noqa: E402
from sm_report import Ledger, Step  # noqa: E402

LATENCY_BOUND_MS = 200.0


def _pin_facts() -> str:
    """The pin plane's ownership facts at the moment of a failed spawn:
    the modes, the owners, and the bpffs mount line - the read/write
    polarity the control map needs, named as bytes. The sudo warning
    lines are stripped (the guest's hostname noise drowns the verdict
    otherwise) and the ls verdict rides UNTRUNCATED: the difference
    between ENOENT and EACCES on the pin directory IS the diagnosis."""
    rc, out = run(
        ["sudo", "-n", "stat", "-c", "%A %U:%G %n",
         "/sys/fs/bpf", "/sys/fs/bpf/zenictra",
         "/sys/fs/bpf/zenictra/control", "/sys/fs/bpf/zenictra/events"],
        timeout=15,
    )
    lines = [
        line for line in out.splitlines()
        if line and "unable to resolve host" not in line
    ]
    mount = ""
    mounts = 0
    try:
        for line in open("/proc/mounts", encoding="utf-8"):
            if "/sys/fs/bpf" in line:
                mount = line.strip()
                mounts += 1
    except OSError:
        pass
    return (f"pinstat [{'; '.join(lines) or '(empty)'}] "
            f"mount [{mount}] bpf-mounts [{mounts}]")



def battery(led: Ledger, binary: str, seat_env: list[str],
            injector: UinputKeyboard) -> None:
    with Step(led, "the tap metrics ride the live seat"):
        player = subprocess.Popen(seat_env + [binary, "on"],
                                  stdout=subprocess.PIPE,
                                  stderr=subprocess.STDOUT)
        try:
            assert player.stdout is not None
            reader = _PlayerReader(player.stdout.fileno())
            if not reader.gate_on_seen.wait(10):
                led.fail_row(
                    "the player spawns for the metrics window",
                    f"the gate-on banner never arrived within 10 s; "
                    f"the player's own words: {reader.text[-1][-160:] if reader.text else '(none)'}; "
                    f"{_pin_facts()}",
                )
                return
            time.sleep(0.5)

            latencies: list[float] = []
            for code in _letter_codes():
                ch = letter_for_code(code)
                if ch is None:
                    led.fail_row("the injection table covers the whole domain",
                                 f"keycode {code} has no letter")
                    return
                t0 = time.monotonic()
                injector.press(code)
                seen = reader.await_letter(ch, since=t0, timeout=2.0)
                if seen is None:
                    led.fail_row("the tap delivers every observed letter",
                                 f"{ch} never reached the player")
                    return
                latencies.append((seen - t0) * 1000.0)

            latencies.sort()
            p50 = latencies[len(latencies) // 2]
            p95 = latencies[max(0, int(len(latencies) * 0.95) - 1)]
            worst = latencies[-1]
            delivered = len(latencies)
            # The delivery measure is the AWAIT COUNT, not the queue
            # depth: await_letter CONSUMES each row it answers (the
            # reader's own contract), so a queue depth of 0 after 26
            # successful awaits is 26 deliveries, not zero (the live
            # finding the first fleet run named).
            if delivered >= 26:
                led.pass_row(
                    "the tap delivers every observed letter",
                    f"26/26 letters typed, {delivered} awaited by the player",
                )
            else:
                led.fail_row(
                    "the tap delivers every observed letter",
                    f"26 typed, only {delivered} awaited",
                )
                return

            if worst < LATENCY_BOUND_MS:
                led.pass_row(
                    "the tap-to-player path is fast across the whole domain",
                    f"p50 {p50:.1f} ms, p95 {p95:.1f} ms, max {worst:.1f} ms "
                    f"(bound {LATENCY_BOUND_MS:.0f} ms)",
                )
            else:
                led.fail_row(
                    "the tap-to-player path is fast across the whole domain",
                    f"max {worst:.1f} ms breaches the {LATENCY_BOUND_MS:.0f} ms bound",
                )
        finally:
            # off rides the seat as the session user; the player exits
            # through its own banner and the pipe drains with it.
            subprocess.run(seat_env + [binary, "off"], capture_output=True,
                           timeout=30)
            try:
                player.wait(timeout=10)
            except subprocess.TimeoutExpired:
                player.kill()
