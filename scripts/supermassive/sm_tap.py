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

Since night-frontier-Z1 the battery also carries the per-event kernel
budget, the construction half of the tap's own cost: the kernel's
BPF run-time accounting (bpf_stats_enabled, armed for the typing
window and restored after it — the leave-no-residue law) beside the
xlated instruction count of the loaded program, read with the stock
bpftool (named, never wrapped — the elegance-3 discipline). The
count is the construction: a straight-line body with no loops, so
the per-event work is bounded by a body that cannot walk; the
measured average rides under the counted ceiling with the margin
labeled conservative — an engineering margin, stated as one.
"""

from __future__ import annotations

import glob
import json
import os
import re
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

# The budget clock's seat (night-frontier-Z1): the kernel's own BPF
# run-time accounting, armed for the typing window and restored
# after — never left on, the leave-no-residue law.
_BPF_STATS = "/proc/sys/kernel/bpf_stats_enabled"

# The loaded tap program's name, as the kernel's BPF_NAME_LEN window
# truncates it ("fentry_input_event" -> "fentry_input_ev"): the
# prefix is the honest matcher, truncation-agnostic.
_FENTRY_PREFIX = "fentry_input"


def _resolve_bpftool() -> str | None:
    """The stock instrument, named not wrapped — but PROBED, never
    trusted: the linux-tools dispatcher keys on `uname -r` and
    refuses on mainline kernel builds (the KVM guest's 6.6.162
    measured exactly that: "bpftool not found for kernel 6.6.162"),
    so a candidate must actually run before it serves. The PATH
    binary probes first, the versioned binary second — any version
    speaks the same netlink ABI to any kernel."""
    candidates = ["bpftool"]
    candidates += sorted(glob.glob("/usr/lib/linux-tools/*/bpftool"))
    for cand in candidates:
        rc, out = run([cand, "--version"], timeout=10)
        if rc == 0 and out.strip():
            return cand
    return None


def _budget_rows(led: Ledger) -> None:
    """The per-event kernel budget (night-frontier-Z1): the xlated
    instruction count (the construction — a straight-line body the
    verifier admits, so the per-event work is bounded by a body that
    cannot walk) beside the kernel's own measured average run time
    on the same window. The ceiling is the count times a labeled
    conservative margin of one microsecond per instruction — an
    engineering margin, stated as one, never sold as a law."""
    bpftool = _resolve_bpftool()
    if bpftool is None:
        led.fail_row(
            "the tap's per-event budget instrument resolves",
            "no bpftool on PATH or /usr/lib/linux-tools/* — the "
            "instrument, not the tap, is missing",
        )
        return
    rc, out = run([bpftool, "-j", "prog", "show"], timeout=30)
    if rc != 0:
        led.fail_row(
            "the tap's program accounting reads",
            f"bpftool prog show refused: {out[:160]}",
        )
        return
    try:
        progs = json.loads(out)
    except ValueError as exc:
        led.fail_row(
            "the tap's program accounting reads",
            f"bpftool's JSON did not parse: {exc}",
        )
        return
    if isinstance(progs, dict):
        progs = [progs]
    ours = [p for p in progs if str(p.get("name", "")).startswith(_FENTRY_PREFIX)]
    if len(ours) != 1:
        led.fail_row(
            "the tap's program accounting reads",
            f"expected one fentry_input* program, found {len(ours)}: "
            f"{[str(p.get('name')) for p in ours]}",
        )
        return
    prog = ours[0]
    prog_id = prog.get("id")
    run_cnt = prog.get("run_cnt")
    run_time_ns = prog.get("run_time_ns")
    if prog_id is None or run_cnt is None or run_time_ns is None:
        led.fail_row(
            "the tap's program accounting reads",
            "the run_cnt/run_time_ns fields are absent — the stats "
            "clock did not arm or the tool predates them",
        )
        return
    rc, out = run([bpftool, "prog", "dump", "xlated", "id", str(prog_id)], timeout=30)
    if rc != 0:
        led.fail_row(
            "the tap's xlated body dumps",
            f"bpftool prog dump xlated refused: {out[:160]}",
        )
        return
    insns = re.findall(r"^\s*\d+:\s+\(", out, re.MULTILINE)
    if not insns:
        led.fail_row(
            "the tap's xlated body dumps",
            "no instruction lines parsed from the dump",
        )
        return
    count = len(insns)
    avg_ns = run_time_ns / run_cnt if run_cnt else 0.0
    # The labeled conservative margin: one microsecond per instruction
    # (~3000 cycles at runner clocks) — enormous against a JIT'd
    # straight line, and stated as the engineering margin it is.
    ceiling_ns = count * 1000.0
    led.pass_row(
        "the tap's per-event kernel budget is a counted straight line",
        f"{count} xlated instructions (id {prog_id}) — no loops to "
        "walk, so the input path is never blocked by anything but a "
        "bounded body",
    )
    if 0 < avg_ns <= ceiling_ns and run_cnt >= 52:
        led.pass_row(
            "the tap's per-event kernel time rides under its own ceiling",
            f"avg {avg_ns:.0f} ns over {run_cnt} input_event runs; the "
            f"construction ceiling {count} insns x 1000 ns = "
            f"{ceiling_ns:.0f} ns — margin {ceiling_ns / avg_ns:.0f}x "
            "against the labeled conservative margin",
        )
    else:
        led.fail_row(
            "the tap's per-event kernel time rides under its own ceiling",
            f"avg {avg_ns:.0f} ns over {run_cnt} runs against the "
            f"ceiling {ceiling_ns:.0f} ns — the budget row's own bound "
            "breached (the 26-letter window demands at least 52 runs)",
        )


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
        # The budget clock's prior value (night-frontier-Z1): armed
        # after the gate-on wait, restored in the finally below —
        # the leave-no-residue law holds for sysctls too.
        stats_prior: str | None = None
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

            # Arm the kernel's own BPF run-time accounting for the
            # typing window (night-frontier-Z1). The budget rows below
            # read it; the finally restores the prior value.
            try:
                with open(_BPF_STATS, encoding="utf-8") as fh:
                    stats_prior = fh.read().strip()
                with open(_BPF_STATS, "w", encoding="utf-8") as fh:
                    fh.write("1")
            except OSError as exc:
                stats_prior = None
                led.fail_row(
                    "the tap's budget clock arms",
                    f"{_BPF_STATS}: {exc} — the kernel's own accounting, "
                    "not the tap, is missing",
                )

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

            # The per-event kernel budget (night-frontier-Z1): the
            # count beside the clock, read while the accounting is
            # still armed.
            if stats_prior is not None:
                _budget_rows(led)
        finally:
            # The budget clock's restore rides FIRST (the
            # leave-no-residue law): whatever the typing window did,
            # the kernel's accounting returns to the value it held.
            if stats_prior is not None:
                try:
                    with open(_BPF_STATS, "w", encoding="utf-8") as fh:
                        fh.write(stats_prior)
                except OSError as exc:
                    led.fail_row(
                        "the tap's budget clock restores",
                        f"{_BPF_STATS}: {exc} — the sysctl residue stands, "
                        "named, not hidden",
                    )
            # off rides the seat as the session user; the player exits
            # through its own banner and the pipe drains with it.
            subprocess.run(seat_env + [binary, "off"], capture_output=True,
                           timeout=30)
            try:
                player.wait(timeout=10)
            except subprocess.TimeoutExpired:
                player.kill()
