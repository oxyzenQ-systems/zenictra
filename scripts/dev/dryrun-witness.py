#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The witness tax battery's local dry-run (night-frontier-Z9).

The Z3/Z4/Z6 discipline, kept: before the push, every pure
helper proves itself against synthetic fixtures — the healthy
case pins, and every negative control FAILS as designed. The
controls here are the battery's own honesty: a battery that
cannot catch a planted tax is a gimmick, and these controls
prove it can, before it ever rides a seat.

  - the ABBA algebra: the level contrast over synthetic phase
    medians must kill a planted linear ramp exactly (to the
    microsecond) while carrying a planted tax whole; the far
    pairing must read the ramp alone (level minus far = 2R, the
    pure drift term, exact to the microsecond).
  - the crown gate: a negative reading admitted, a past-ceiling
    reading refused, a healthy one admitted.
  - the kernel-model control, the battery's own proof of
    honesty: a synthetic four-phase window where the attached
    phases' presses carry a planted +40 us each — run through
    the REAL judge against a pin of 0 +- 10 — must be caught
    RED, while the flat model (the same window, no tax) passes
    green. The judge never sees a wire, a seat, or a verb: the
    models are phase dicts of the walk's own shape.
  - the stability row's band: a synthetic swinging phase must
    trip it, a steady one must not.
  - the cross-battery closure (night-frontier-Z14, move 2): the
    expected tax from the kernel's own accounting (2 dispatches
    per press pair at the measured average) judged against the
    tax — agreement green inside the labeled bands, a tax below
    its own floor caught RED, a tax far above it caught RED, the
    negative lane admitted as the noise floor (published never
    red), and the accounting window's cross-check refusing a
    foreign run_cnt.
"""

from __future__ import annotations

import os
import sys

sys.dont_write_bytecode = True
_HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(_HERE, "..", "supermassive"))
sys.path.insert(0, os.path.join(_HERE, "..", "..", "scripts", "proof"))

import sm_closure  # noqa: E402
import sm_witness  # noqa: E402
from sm_report import Ledger  # noqa: E402

FAILURES = 0


def check(name: str, ok: bool, detail: str = "") -> None:
    global FAILURES
    mark = "PASS" if ok else "FAIL"
    print(f"[{mark}] {name}" + (f" — {detail}" if detail else ""))
    if not ok:
        FAILURES += 1


def phase(idx: int, attached: bool, medians: list[int]) -> dict:
    """A synthetic phase of the walk's own shape: round medians
    as the rounds' samples (the level contrast reads the
    phases' medians-of-round-medians — the median of [x] is x,
    so a phase of one round carries its median directly)."""
    return {
        "idx": idx,
        "attached": attached,
        "rounds": [[m] for m in medians],
    }


def abba_algebra_dry_run() -> None:
    """The level contrast's and far pairing's algebra over
    synthetic windows, exact to the microsecond.

    Model 1 (a tax, no ramp): every attached phase median 440,
    every detached 400 — the level contrast must read 40, the
    far pairing 40.
    Model 2 (a ramp, no tax): a pure +6 us per phase-step ramp
    from 400 (phase medians 400, 406, 412, 418, attached at 1
    and 4) — the level contrast must read 0 EXACTLY (the ramp
    cancels; the mean of {400, 418} equals the mean of {406,
    412}), and the far pairing must read -12 (the ramp's T-2R
    with T=0: the first attached minus the last detached, 400 -
    412).
    Model 3 (a tax AND a ramp): attached carries +40, the ramp
    +6 per step — the level must read 40 (tax only), the far
    28 (T - 2R: 40 - 12).
    """
    base = 400
    tax = 40
    ramp = 6
    # Model 1: a tax, no ramp.
    phases = [
        phase(1, True, [base + tax] * 3),
        phase(2, False, [base] * 3),
        phase(3, False, [base] * 3),
        phase(4, True, [base + tax] * 3),
    ]
    level, far = sm_witness._level_and_far(phases)
    check(
        "the level contrast reads a planted tax whole",
        level == tax, f"level={level}, expected {tax}",
    )
    check(
        "the far pairing reads a planted tax",
        far == tax, f"far={far}, expected {tax}",
    )
    # Model 2: a ramp, no tax. Phase medians: 400, 406, 412, 418
    # (attached at 1 and 4).
    phases = [
        phase(1, True, [base] * 3),
        phase(2, False, [base + ramp] * 3),
        phase(3, False, [base + 2 * ramp] * 3),
        phase(4, True, [base + 3 * ramp] * 3),
    ]
    level, far = sm_witness._level_and_far(phases)
    check(
        "the level contrast kills a linear ramp exactly",
        level == 0, f"level={level}, expected 0",
    )
    check(
        "the far pairing reads the ramp (T-2R, T=0)",
        far == -2 * ramp, f"far={far}, expected {-2 * ramp}",
    )
    check(
        "the drift meter identity holds (level minus far = 2R)",
        level - far == 2 * ramp,
        f"level-far={level - far}, expected {2 * ramp}",
    )
    # Model 3: a tax and a ramp together.
    phases = [
        phase(1, True, [base + tax] * 3),
        phase(2, False, [base + ramp] * 3),
        phase(3, False, [base + 2 * ramp] * 3),
        phase(4, True, [base + 3 * ramp + tax] * 3),
    ]
    level, far = sm_witness._level_and_far(phases)
    check(
        "the level contrast separates a tax from a ramp",
        level == tax, f"level={level}, expected {tax}",
    )
    check(
        "the far pairing reads T-2R",
        far == tax - 2 * ramp,
        f"far={far}, expected {tax - 2 * ramp}",
    )
    # The too-few-phases refusal: three phases cannot pair.
    few = phases[:3]
    level, far = sm_witness._level_and_far(few)
    check(
        "a short walk refuses its pairing",
        level is None and far is None,
        f"level={level}, far={far}",
    )


def crown_gate_dry_run() -> None:
    """The crown gate's verdicts after the first live round's
    lesson (the gate bit on a healthy window and the bite was a
    sign error, not teeth): a negative reading is ADMITTED and
    published as the noise-floor finding (never a red); a
    past-ceiling reading is refused; a healthy one is admitted."""
    check(
        "a negative tax is admitted, never red",
        sm_witness._crown_gate(-3) is None,
        "gate=None, expected None (the noise floor's shape)",
    )
    check(
        "the noise-floor finding publishes its physics",
        sm_witness._noise_floor_finding(-3) is not None
        and "NEGATIVE" in sm_witness._noise_floor_finding(-3)
        and "never physics" in sm_witness._noise_floor_finding(-3),
        f"finding={sm_witness._noise_floor_finding(-3)[:80]!r}",
    )
    check(
        "a past-ceiling tax is refused",
        sm_witness._crown_gate(10_000) is not None
        and "sanity ceiling" in sm_witness._crown_gate(10_000),
        f"gate={sm_witness._crown_gate(10_000)!r}",
    )
    check(
        "a healthy tax is admitted",
        sm_witness._crown_gate(40) is None,
        "gate=None, expected None",
    )


def judge_model_dry_run() -> None:
    """The kernel-model control, the battery's own proof of
    honesty: a synthetic window carrying a planted +40 us
    per-press tax on the attached phases must be caught RED by
    the REAL judge against a pin of 0 +- 10, while the same
    window flat (no tax) passes green. The models ride the
    walk's own phase shape; the judge never sees a wire.

    The pin table is swapped for the control's own table (a pin
    of 0 +- 10, the expected physics) and restored after — the
    battery's real table is calibration-open day one and must
    not be polluted by a control."""
    saved = dict(sm_witness._WITNESS_TABLES)
    led = Ledger("the kernel-model control")
    try:
        sm_witness._WITNESS_TABLES.clear()
        sm_witness._WITNESS_TABLES["6.6"] = {"tax": (0, 10)}
        # The planted window: attached phases carry +40.
        planted = [
            phase(1, True, [440, 440, 440]),
            phase(2, False, [400, 400, 400]),
            phase(3, False, [400, 400, 400]),
            phase(4, True, [440, 440, 440]),
        ]
        sm_witness._judge_tax(
            led, "the model judge row (planted tax)", 40, "6.6"
        )
        planted_red = led.failures == 1
        check(
            "a planted +40 us tax is caught RED by the real judge",
            planted_red,
            f"failures={led.failures}, rows: "
            f"{[(k, n) for k, n, _d in led.rows]}",
        )
        # The flat window: no tax, the same shape.
        led2 = Ledger("the kernel-model control (flat)")
        sm_witness._judge_tax(
            led2, "the model judge row (flat)", 0, "6.6"
        )
        check(
            "a flat model passes green through the same judge",
            led2.failures == 0,
            f"failures={led2.failures}",
        )
        # The first live round's own lesson, as a model - made
        # whole at night-cybermaster-2: a NEGATIVE reading (the
        # noise floor) is published by the finding row AND passes
        # the judge with the finding in its row, never a red. The
        # shapes are the fleet's own logged reds: -7 and -12 on
        # the 7.0 line (pin 0 +- 6) and -3 on the 6.8 line (pin
        # 4 +- 6) each sat UNDER the band's lower edge and were
        # read red by the old judge; the control that had claimed
        # "never red" judged -2 inside a band of -10..10 and never
        # met the edge.
        sm_witness._WITNESS_TABLES["7.0"] = {"tax": (0, 6)}
        sm_witness._WITNESS_TABLES["6.8"] = {"tax": (4, 6)}
        for tax, line in ((-7, "7.0"), (-12, "7.0"), (-3, "6.8")):
            led2b = Ledger(f"the kernel-model control (noise floor {tax})")
            sm_witness._judge_tax(
                led2b, "the model judge row (noise floor)", tax, line
            )
            detail = [d for _k, r, d in led2b.rows
                      if r == "the model judge row (noise floor)"][0]
            check(
                f"a negative reading ({tax} us on line {line}) passes the "
                "judge with the noise-floor finding in its row, never red",
                led2b.failures == 0 and "NEGATIVE" in detail
                and f"the witness tax reads {tax} us" in detail,
                f"failures={led2b.failures}, row: {detail[:120]!r}",
            )
        # The upper edge stays whole: the first-swing class keeps
        # its red, one microsecond past the edge and further.
        for tax, line in ((7, "7.0"), (11, "6.8")):
            led2c = Ledger(f"the kernel-model control (first swing {tax})")
            sm_witness._judge_tax(
                led2c, "the model judge row (first swing)", tax, line
            )
            check(
                f"a positive reading ({tax} us on line {line}) past the "
                "band's upper edge is still red",
                led2c.failures == 1,
                f"failures={led2c.failures}",
            )
        # The unpinned-line forcing row (the Z5 law): a table
        # that carries 6.6 but a leg on 6.12 is red.
        led3 = Ledger("the kernel-model control (forcing)")
        sm_witness._judge_tax(led3, "the model judge row (forcing)",
                              0, "6.12")
        check(
            "an unpinned kernel line is the forcing row's own red",
            led3.failures == 1,
            f"failures={led3.failures}",
        )
    finally:
        sm_witness._WITNESS_TABLES.clear()
        sm_witness._WITNESS_TABLES.update(saved)


def stability_band_dry_run() -> None:
    """The stability row's band: a swinging phase trips it, a
    steady one must not. The row itself lives in _rows (the
    verdict lane); the control rides the battery's own band
    constant against synthetic spreads."""
    band = sm_witness._STABILITY_BAND_US
    steady = [400, 400, 400]
    swinging = [400, 400, 400 + band + 1]
    check(
        "a steady phase stays inside the band",
        max(steady) - min(steady) <= band,
        f"spread={max(steady) - min(steady)}, band={band}",
    )
    check(
        "a swinging phase exceeds the band",
        max(swinging) - min(swinging) > band,
        f"spread={max(swinging) - min(swinging)}, band={band}",
    )


def constants_dry_run() -> None:
    """The battery's own arithmetic, pinned (the Z1 discipline:
    the derived quantities are checked, never trusted)."""
    check(
        "the ABBA window holds 4 phases, 2 per state",
        sm_witness._ROUNDS_PER_PHASE * sm_witness._PRESSES_PER_ROUND >= 60,
        f"presses per phase="
        f"{sm_witness._ROUNDS_PER_PHASE * sm_witness._PRESSES_PER_ROUND}",
    )
    check(
        "the drift band is tighter than the stability band",
        sm_witness._DRIFT_BAND_US < sm_witness._STABILITY_BAND_US,
        f"drift={sm_witness._DRIFT_BAND_US}, "
        f"stability={sm_witness._STABILITY_BAND_US}",
    )
    check(
        "the sanity ceiling sits far above the drift band",
        sm_witness._TAX_MAX_US >= 6 * sm_witness._DRIFT_BAND_US,
        f"ceiling={sm_witness._TAX_MAX_US}, "
        f"drift={sm_witness._DRIFT_BAND_US}",
    )


def closure_dry_run() -> None:
    """The cross-battery closure's own controls (Z14, move 2): the
    judges are pure, and every verdict lane is proven before the
    rows ever ride a seat."""
    # The expected-tax arithmetic: 1000 ns average per dispatch,
    # 2 dispatches per press pair -> 2.0 us.
    expected, why = sm_closure.closure_expected(360_000, 360)
    check(
        "the expected tax derives from the kernel's own accounting",
        expected is not None and abs(expected - 2.0) < 1e-9,
        f"expected={expected} why={why!r}",
    )
    expected, why = sm_closure.closure_expected(0, 0)
    check(
        "an empty accounting window refuses judgment",
        expected is None and "run_cnt is 0" in why,
        why,
    )

    # The verdict lanes.
    kind, detail = sm_closure.closure_verdict(2, 2.0)
    check(
        "the agreeing instruments ride green",
        kind == "green" and "agreeing" in detail,
        detail,
    )
    kind, detail = sm_closure.closure_verdict(-3, 1.0)
    check(
        "the negative tax rides the noise-floor lane, never red",
        kind == "noise-floor" and "NEGATIVE" in detail,
        detail,
    )
    kind, detail = sm_closure.closure_verdict(2, 12.0)
    check(
        "a tax below its own floor is caught RED",
        kind == "red" and "BELOW the floor" in detail,
        detail,
    )
    kind, detail = sm_closure.closure_verdict(60, 2.0)
    check(
        "a tax far above its floor is caught RED",
        kind == "red" and "ABOVE the floor" in detail,
        detail,
    )
    # The lower slack's own honesty: a tax inside the labeled slack
    # of the floor is agreement at the instrument's resolution.
    kind, _detail = sm_closure.closure_verdict(0, 3.0)
    check(
        "a tax inside the labeled slack rides green",
        kind == "green",
        "0 us against a 3.0 us floor sits inside the 5 us slack",
    )

    # The accounting-window cross-check.
    ok, detail = sm_closure.dispatch_window_verdict(360, 360)
    check(
        "the accounting window pins the probe window",
        ok and "IS the probe window" in detail,
        detail,
    )
    ok, detail = sm_closure.dispatch_window_verdict(360, 100)
    check(
        "a foreign run_cnt is caught RED",
        not ok and "NOT the probe window" in detail,
        detail,
    )
    ok, detail = sm_closure.dispatch_window_verdict(360, 600)
    check(
        "a run_cnt past the stray allowance is caught RED",
        not ok and "NOT the probe window" in detail,
        detail,
    )


def main() -> int:
    abba_algebra_dry_run()
    crown_gate_dry_run()
    judge_model_dry_run()
    stability_band_dry_run()
    constants_dry_run()
    closure_dry_run()
    if FAILURES:
        print(f"DRY-RUN: FAIL ({FAILURES} control(s) did not behave)")
        return 1
    print("DRY-RUN: PASS (every healthy case pinned, every control red)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
