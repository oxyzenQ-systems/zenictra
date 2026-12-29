# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The cross-battery closure (night-frontier-Z14, move 2).

The tax, EXPLAINED: the witness battery (night-frontier-Z9)
measured the tap's presence as the host's own input path paying it
(the ABBA level contrast), and the tap battery (night-frontier-Z1,
the budget rows) measured the tap's execution on the kernel's own
clock (bpf_stats run_time_ns) — two instruments over the same
physics, never once compared on the same window. This module is
the comparison, and it lives in its own file by the pacing.rs
discipline (one concern one file): the witness's window arms the
kernel's own accounting, the walk's last attach loads a FRESH
program whose whole-life run_cnt and run_time_ns are exactly the
last phase's dispatches, and the closure rows judge the tax
against the floor derived from that same window.

The algebra, named: one probe iteration is injector.release (KEY +
SYN) + injector.press (KEY + SYN) = 4 input_event dispatches; only
the press's 2 ride inside the w_r bracket, but all 4 ride the
program's run_cnt — the cross-check row pins that the accounting
window IS the probe window before any comparison rides it.

The law the rows carry, with its scopes stated: the tap's own
measured execution is a FLOOR of the tax (the host's path pays it
inside the pair-spanning interval by construction — a tax below
its own floor past the labeled slack catches a broken estimator or
an accounting that never saw the window, red), and the residue
above the floor is the fentry trampoline's dispatch cost (the
unmeasured residue of the run-time clock, which brackets the
program body alone) plus the loaded-day marginal dispatch cost the
Z11 first-swing record taught — bounded by a labeled engineering
band, never a law. A NEGATIVE tax rides the noise-floor lane
published, never red (the Z9 discipline, kept whole).

Since night-frontier-Z17 (move 3) the dispatch is MEASURED, and the
residue the band once labeled is pinned: sm_trampoline.py loads a
NULL fentry program beside the tap, walks the same ABBA estimator
around it, and closes the identity per line — tax = body + measured
dispatch + residual. This module's rows stand as the floor's own
judge; the identity rides after them, in the same stats-armed
window.

The instrument's own controls ride scripts/dev/dryrun-witness.py
with the witness battery's own: the planted disagreement caught
RED on both sides, the noise floor admitted, and the accounting
window's cross-check refusing a foreign count.
"""

from __future__ import annotations

import json
import sys

sys.dont_write_bytecode = True

import os  # noqa: E402

_HERE = os.path.dirname(os.path.abspath(__file__))
if _HERE not in sys.path:
    sys.path.insert(0, _HERE)

from sm_env import run  # noqa: E402
from sm_report import Ledger  # noqa: E402
from sm_tap import _FENTRY_PREFIX, _resolve_bpftool  # noqa: E402

# The dispatch arithmetic, named: one probe iteration is
# injector.release (KEY + SYN) + injector.press (KEY + SYN) = 4
# input_event dispatches; only the press's 2 ride inside the w_r
# bracket, but all 4 ride the program's run_cnt.
DISPATCHES_PER_ITERATION = 4

# The closure bands, each a LABELED ENGINEERING BAND (stated as
# one, never a law):
CLOSURE_LOWER_SLACK_US = 5   # the estimator's own noise floor —
# the w_r medians quantize at 1 us and the fleet's observed
# spread of the tax readings spans +-6; a tax inside this slack
# of the floor is agreement at the instrument's own resolution.
CLOSURE_UPPER_BAND_US = 40   # the residue above the floor — the
# fentry trampoline's own dispatch cost (the unmeasured residue
# of the run-time clock, which brackets the program body alone)
# plus the loaded-day marginal dispatch cost the Z11 first-swing
# record taught (a loaded seat paid 15 us of it in one window).
DISPATCH_SLACK = 120         # the run_cnt cross-check's stray
# allowance — the headless seat's own noise, labeled.


def closure_expected(run_time_ns: int, run_cnt: int) -> tuple[float | None, str]:
    """The expected tax from the kernel's own accounting, pure:
    two dispatches per press pair at the measured average, in
    microseconds. (None, the named reason) when the accounting
    window is empty — the judge refuses to divide by zero."""
    if run_cnt <= 0:
        return None, "the accounting window is empty — run_cnt is 0"
    avg_ns = run_time_ns / run_cnt
    return 2.0 * avg_ns / 1000.0, ""


def closure_verdict(tax_us: int, expected_us: float) -> tuple[str, str]:
    """The closure judge, pure: 'noise-floor' | 'green' | 'red'
    with the row's detail. The negative tax rides the noise-floor
    lane (the Z9 discipline, the first live round's own lesson —
    published as the finding, never a red); everything else must
    agree with the kernel's own accounting inside the labeled
    bands."""
    if tax_us < 0:
        return "noise-floor", (
            f"the tax reads {tax_us} us against the floor "
            f"{expected_us:.1f} us — NEGATIVE: the window's noise "
            "floor dominating a sub-resolution tax, published as "
            "the finding (the tap cannot make the host's path "
            "faster; a negative is the noise's shape, never "
            "physics — the Z9 lesson, kept whole)"
        )
    if tax_us < expected_us - CLOSURE_LOWER_SLACK_US:
        return "red", (
            f"the tax reads {tax_us} us against its own floor "
            f"{expected_us:.1f} us — BELOW the floor by "
            f"{expected_us - tax_us:.1f} us past the labeled slack "
            f"{CLOSURE_LOWER_SLACK_US}: the tap's own measured "
            "execution vanished from the host's path — a broken "
            "estimator or an accounting that never saw the window, "
            "named red"
        )
    if tax_us > expected_us + CLOSURE_UPPER_BAND_US:
        return "red", (
            f"the tax reads {tax_us} us against its own floor "
            f"{expected_us:.1f} us — ABOVE the floor by "
            f"{tax_us - expected_us:.1f} us past the labeled band "
            f"{CLOSURE_UPPER_BAND_US}: a cost nobody accounted for "
            "rides the host's input path, named red"
        )
    return "green", (
        f"the tax reads {tax_us} us against its own floor "
        f"{expected_us:.1f} us (2 dispatches per press pair at the "
        "kernel's own measured average, the same window) — the "
        f"residue {tax_us - expected_us:+.1f} us rides inside the "
        "labeled band (the trampoline's dispatch cost plus the "
        "window's noise), the two instruments agreeing"
    )


def dispatch_window_verdict(
    expected_dispatches: int, run_cnt: int
) -> tuple[bool, str]:
    """The accounting-window cross-check, pure: the program's own
    run_cnt must cover the probe's dispatches (the walk's last
    phase is the program's whole life — the walk ends attached,
    and the walk's attach loaded it fresh). Strays beyond the
    probe's own count are the seat's noise, bounded and labeled."""
    ok = (
        expected_dispatches
        <= run_cnt
        <= expected_dispatches + DISPATCH_SLACK
    )
    return ok, (
        f"expected {expected_dispatches} dispatches (the phase's "
        "rounds x presses x "
        f"{DISPATCHES_PER_ITERATION} per iteration), the program's "
        f"own run_cnt reads {run_cnt} — "
        + ("the accounting window IS the probe window"
           if ok else
           "the accounting window is NOT the probe window — the "
           "closure refuses to ride an accounting that saw "
           "something else")
    )


def prog_stats() -> tuple[tuple[int, int] | None, str]:
    """The live tap program's own accounting: (run_cnt,
    run_time_ns) via the stock bpftool's JSON, or (None, the named
    reason). The walk ends attached (the leave-standing law), so
    exactly one fentry program is live — the walk's own attach."""
    bpftool = _resolve_bpftool()
    if bpftool is None:
        return None, (
            "no bpftool on PATH or /usr/lib/linux-tools/* — the "
            "instrument, not the tap, is missing"
        )
    rc, out = run([bpftool, "-j", "prog", "show"], timeout=30)
    if rc != 0:
        return None, f"bpftool prog show refused: {out[:160]}"
    try:
        progs = json.loads(out)
    except ValueError as exc:
        return None, f"bpftool's JSON did not parse: {exc}"
    if isinstance(progs, dict):
        progs = [progs]
    ours = [
        p for p in progs
        if str(p.get("name", "")).startswith(_FENTRY_PREFIX)
    ]
    if len(ours) != 1:
        return None, (
            f"expected one live {_FENTRY_PREFIX}* program (the walk "
            f"ends attached), found {len(ours)}"
        )
    prog = ours[0]
    run_cnt = prog.get("run_cnt")
    run_time_ns = prog.get("run_time_ns")
    if run_cnt is None or run_time_ns is None:
        return None, (
            "the run_cnt/run_time_ns fields are absent — the stats "
            "clock never armed"
        )
    return (int(run_cnt), int(run_time_ns)), ""


def closure_rows(
    led: Ledger, tax_us: int, rounds_in_last_phase: int,
    presses_per_round: int,
) -> None:
    """The cross-battery closure rows: the walk's level contrast
    (the tax, computed by the witness battery over its own phases)
    judged against the kernel's own accounting of the SAME
    window."""
    stats, why = prog_stats()
    if stats is None:
        led.fail_row(
            "the witness tax is explained by the tap's own execution",
            f"the tap's own accounting never read: {why}",
        )
        return
    run_cnt, run_time_ns = stats
    # The accounting-window cross-check: the walk's LAST attached
    # phase is the live program's whole life.
    expected_dispatches = (
        rounds_in_last_phase * presses_per_round
        * DISPATCHES_PER_ITERATION
    )
    window_ok, window_detail = dispatch_window_verdict(
        expected_dispatches, run_cnt
    )
    if window_ok:
        led.pass_row(
            "the accounting window is the probe window",
            window_detail,
        )
    else:
        led.fail_row(
            "the accounting window is the probe window",
            window_detail,
        )
        return
    expected, why = closure_expected(run_time_ns, run_cnt)
    if expected is None:
        led.fail_row(
            "the witness tax is explained by the tap's own execution",
            why,
        )
        return
    kind, detail = closure_verdict(tax_us, expected)
    if kind == "noise-floor":
        led.info(
            "the witness tax is explained by the tap's own execution "
            "(the noise floor finding, published never red)",
            detail + " — the floor reading rides this row: "
            f"{run_time_ns} ns over {run_cnt} dispatches",
        )
    elif kind == "green":
        led.pass_row(
            "the witness tax is explained by the tap's own execution",
            detail + f" (the accounting: {run_time_ns} ns over "
            f"{run_cnt} dispatches; the closure window's own arming "
            "cost — the stats clock's tens of ns — rides inside "
            "both instruments, named)",
        )
    else:
        led.fail_row(
            "the witness tax is explained by the tap's own execution",
            detail + f" (the accounting: {run_time_ns} ns over "
            f"{run_cnt} dispatches)",
        )
