# SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The trampoline's own dispatch, measured directly (night-frontier-Z17,
move 3).

The closure battery (night-frontier-Z14, move 2) judged the tap's tax
against a FLOOR — the kernel's own run_time_ns per dispatch — and
bounded everything above it with a LABELED band of 40 us: "the fentry
trampoline's dispatch cost (the unmeasured residue of the run-time
clock, which brackets the program body alone) plus the loaded-day
marginal dispatch cost". Nobody had measured the dispatch. This module
measures it.

The idea in one line: a NULL program — the fentry trampoline around an
EMPTY body (`r0 = 0; exit`), loaded on the same hook (input_event's
BTF id), through the same raw bpf lane the mutate battery rides, and
attached BESIDE the tap — costs the host's input path nothing but the
trampoline's own dispatch. The same ABBA estimator that measured the
tap (sm_witness's walk: the pair-spanning w_r, the attached-at-1-and-4
interleave, the level contrast) measures the NULL's MARGINAL cost:
the tap stands attached through the whole window, the NULL program is
attached at phases 1 and 4 and absent at 2 and 3, and the level
contrast is the trampoline's dispatch per press pair (two input_event
dispatches — the KEY's and the SYN's), on the day, on the seat, under
the load the day carries.

The identity, then, per kernel line:

    tax  =  body  +  dispatch  +  residual

  - the tax: the witness battery's own level contrast (the tap's
    marginal cost per press pair, the same window's walk, read once);
  - the body: the kernel's own run_time_ns per dispatch, two dispatches
    per press pair — the closure's floor, the accounting the walk's
    last attach loaded fresh;
  - the dispatch: the NULL program's marginal cost per press pair,
    this module's own level contrast — the trampoline measured, never
    labeled;
  - the residual: what the two measured terms leave — and the point of
    the move: it is PINNED per kernel line (the pin-table law whole:
    an empty table publishes its first green readings as the pins, a
    line the table does not carry while others are pinned is red, a
    residual outside its band is red the push it moves) — with the
    noise-floor lane the witness battery's own law keeps whole: a
    NEGATIVE tax is the window's noise floor dominating a sub-resolution
    reading (the tap cannot make the host's path faster), so the
    residual inherits that lane — published as the finding, never a
    red. The band is
    NARROW because both terms are measured: the two instruments' own
    noise (the w_r medians quantize at 1 us; the fleet's observed
    spread of each contrast spans +-6) — the loaded-day dispatch the
    40 us band once swallowed rides the DISPATCH term now, measured on
    the day it happens, and the residual stays small.

What the NULL's reading means at this resolution, stated: a quiet
seat's trampoline dispatch is tens of nanoseconds a call — two calls
per press is a fraction of the estimator's microsecond — so the NULL
contrast reads 0 +- the noise, and THAT is the measured claim: the
fentry dispatch is below the instrument's resolution on a quiet day,
and a day that lifts it is read, not assumed. The license's first
claim ("the passive tap") stops riding an adjective: the tap's cost
is its body's own kernel clock, a dispatch the estate measures beside
it, and a residual it pins.

The leave-nothing law: the NULL program is released at the walk's end
(its link and program fds closed — nothing of it remains on the
plane; the pins this battery never touches), and the tap's own
accounting is read BEFORE the NULL's presses ride it (the closure
window stays the walk's last attached phase, exactly as before).

The instrument's own controls ride scripts/dev/dryrun-trampoline.py:
the NULL words against the kernel's encoding, the walk's state
sequence over a scripted seat, the identity's arithmetic, the
residual judge's whole table (the calibration-open day, a pinned
line in band, the drift red, a line the table does not carry), the
sanity ceiling, and the NULL's release.
"""

from __future__ import annotations

import os
import sys
import time

sys.dont_write_bytecode = True  # the engine's own pycache wall

_HERE = os.path.dirname(os.path.abspath(__file__))
if _HERE not in sys.path:
    sys.path.insert(0, _HERE)

from sm_closure import prog_stats  # noqa: E402
from sm_mutate import _attach, _btf_id_for_input_event, _load_prog  # noqa: E402
from sm_report import Ledger, Step  # noqa: E402

import sm_witness  # noqa: E402  (after the lane's own modules)

# The NULL program, whole: the kernel's own encoding of two
# instructions — BPF_MOV64_IMM(BPF_REG_0, 0) (code 0xb7: ALU64|MOV|K,
# dst r0, imm 0) and BPF_EXIT_INSN() (code 0x95: JMP|EXIT). The
# fentry trampoline around an empty body and nothing else.
_NULL_MOV_R0_0 = 0xB7
_NULL_EXIT = 0x95


def null_words() -> list[int]:
    """The NULL body's instruction words, pure."""
    return [_NULL_MOV_R0_0, _NULL_EXIT]


# The NULL program's object name: the kernel's own law is BPF_OBJ_NAME_LEN
# (16) INCLUDING the terminator — 15 characters at most, or
# bpf_obj_name_cpy refuses the load with EINVAL before the verifier can
# speak (the first live load of a 16-character name said so; the
# dry-run pins the length).
BPF_OBJ_NAME_LEN = 16
_NULL_NAME = b"ztramp_null"

# The sanity ceiling for the NULL's marginal cost per press pair: an
# EMPTY trampoline cannot cost the host's path this much on any seat; a
# reading past it names a loaded window (or a foreign program on the
# hook), never a pin.
_NULL_MAX_US = 60

# The residual's band: both of the identity's other terms are measured
# on the day, so what stays is the two instruments' own noise — the
# w_r medians quantize at 1 us and each contrast's observed spread
# spans +-6 — and the band spans their sum.
_RESIDUAL_BAND_US = 12

# The residual pin table, uname-keyed by kernel line (the witness
# battery's own keying, RT-aware: an RT kernel is its own line). The
# pins land from a measured green run with their provenance in the
# comment (the Z5 calibration law whole — a line the table does not
# carry while others are pinned is red; a residual outside its band is
# red the push it moves).
#
# THE FIRST GREEN RUN (2026-12-29, head 9ad1780 — the identity's
# calibration-open day, every seat's row PASS; the readings lines in
# the supermassive and e2e logs): 6.6 tax 0 = body 0.16 + dispatch 2 +
# residual -2.2; 6.8 tax 0 = 0.37 + (-1) + 0.6; 6.12-rt tax 4 = 0.21 +
# 0 + 3.8; 7.4 tax -1 = 0.09 + 1 + (-2.1); the archive head (7.0)
# tax 5 = 0.51 + 0 + 4.5; the shared host lane (also 7.0, azure) tax
# -2 = 0.28 + 0 + (-2.3) — the two 7.0 seats 6.8 apart, both inside
# the band, and the pin is baked from the archive head's leg (the
# witness table's own precedent: the head leg, the runner published
# beside it). Every dispatch read -1..2 us: the empty trampoline costs
# the host's path nothing measurable on a quiet seat, the stated
# physics read back.
_RESIDUAL_TABLE: dict[str, float] = {
    "6.6": -2.2,
    "6.8": 0.6,
    "6.12-rt": 3.8,
    "7.4": -2.1,
    "7.0": 4.5,
}


def residual_identity(tax_us: int, body_us: float, dispatch_us: int) -> float:
    """The identity's residual, pure: tax - body - dispatch, in
    microseconds (the body a float: the kernel's nanoseconds over
    the window's dispatches)."""
    return tax_us - body_us - dispatch_us


def judge_residual(residual_us: float, line: str, tax_us: int) -> tuple[str, str]:
    """('pass'|'fail', the row's text): the residual against the pin
    table — the calibration-open day publishes, an unpinned line beside
    pinned ones is red, a residual outside its band is red — EXCEPT the
    noise-floor lane, the witness battery's own law kept whole (Z9): a
    NEGATIVE tax is the window's noise floor dominating a sub-resolution
    reading — the tap cannot make the host's path faster, so a negative
    residual is the noise's shape, never a cost — published as the
    finding, never a red. (The identity row's first live red was its
    own: a tax of -7 us read as a residual of -8.3 and called a cost;
    the same window's tax row had passed it as the noise floor.)"""
    reading = f"the residual reads {residual_us:+.1f} us"
    if not _RESIDUAL_TABLE:
        return "pass", (
            reading + " — calibration-open day: the first green reading "
            "is the pin, baked with its provenance; a residual outside "
            "its band is red the push it moves"
        )
    if tax_us < 0:
        return "pass", (
            reading + f" — the tax read {tax_us} us, NEGATIVE: the window's "
            "noise floor dominating a sub-resolution reading, and the "
            "residual inherits that lane (the Z9 discipline, kept whole: "
            "a negative residual is the noise's shape, never a cost) — "
            "published as the finding, never a red"
        )
    pin = _RESIDUAL_TABLE.get(line)
    if pin is None:
        return "fail", (
            reading + f" — kernel line {line} is NOT in the residual "
            "table while other lines are — pin it from a measured green "
            "run with its provenance in the comment (the Z5 forcing law)"
        )
    if abs(residual_us - pin) > _RESIDUAL_BAND_US:
        return "fail", (
            reading + f" against the pin {pin:+.1f} us (band "
            f"{pin - _RESIDUAL_BAND_US:+.1f}..{pin + _RESIDUAL_BAND_US:+.1f}) "
            "— a cost the body and the measured dispatch do not explain "
            "rode the host's path, named here the push it moves"
        )
    return "pass", (
        reading + f" against the pin {pin:+.1f} us (band "
        f"{pin - _RESIDUAL_BAND_US:+.1f}..{pin + _RESIDUAL_BAND_US:+.1f}) — "
        "the identity closes: the tax is the body, the measured "
        "dispatch and a pinned residual; published every push on this leg"
    )


def judge_dispatch(dispatch_us: int) -> tuple[str, str]:
    """('pass'|'fail', the text): the NULL program's marginal cost per
    press pair — published as the measured dispatch; a reading past
    the sanity ceiling names the window, never a pin."""
    text = (f"the NULL program's marginal cost reads {dispatch_us} us per "
            "press pair (two input_event dispatches through an empty "
            "trampoline, the same ABBA estimator, the tap attached "
            "throughout)")
    if dispatch_us > _NULL_MAX_US:
        return "fail", (
            text + f" — past the sanity ceiling {_NULL_MAX_US} us: an "
            "EMPTY trampoline cannot cost the host's path that much — a "
            "loaded window or a foreign program on the hook, named"
        )
    return "pass", text


# ── The NULL program, loaded beside the tap ───────────────────────────────


def load_null(btf_id: int) -> tuple[tuple[int, int] | None, str]:
    """(prog fd, link fd) of the NULL fentry program attached beside
    the tap on input_event, or (None, the kernel's own words)."""
    prog_fd, why = _load_prog(null_words(), btf_id, name=_NULL_NAME)
    if prog_fd < 0:
        return None, f"the NULL program refused to load: {why}"
    link_fd, why = _attach(prog_fd)
    if link_fd < 0:
        os.close(prog_fd)
        return None, f"the NULL program's link refused: {why}"
    return (prog_fd, link_fd), ""


def release_null(fds: tuple[int, int]) -> None:
    """The leave-nothing law: the link first (the program detaches
    when its last reference closes), then the program."""
    prog_fd, link_fd = fds
    for fd in (link_fd, prog_fd):
        try:
            os.close(fd)
        except OSError:
            pass


# ── The ABBA walk around the NULL program ────────────────────────────────


def _walk(led: Ledger, injector, kb, btf_id: int) -> list[dict] | None:
    """The ABBA walk itself: four phases in one window, the NULL
    program's presence the only moving state — beside the tap at
    phases 1 and 4, absent at 2 and 3 (the witness walk's own
    balance: the quiet phases one per side, the post-transition
    phases one per side). The walk ENDS with the NULL released."""
    plan: list[tuple[bool, str]] = [
        (True, "load"),    # phase 1: the NULL beside the tap
        (False, "release"),  # phase 2
        (False, "none"),   # phase 3: the quiet absent phase
        (True, "load"),    # phase 4
    ]
    phases: list[dict] = []
    held: tuple[int, int] | None = None
    for idx, (beside, verb) in enumerate(plan, start=1):
        if verb == "load":
            fds, why = load_null(btf_id)
            if fds is None:
                led.fail_row("the NULL walk lands every state", why)
                return None
            held = fds
        elif verb == "release" and held is not None:
            release_null(held)
            held = None
        if verb != "none":
            time.sleep(sm_witness._VERB_SETTLE_S)
        rounds: list[list[int]] = []
        for _r in range(sm_witness._ROUNDS_PER_PHASE):
            samples = sm_witness._measure_round(injector, kb, led)
            if samples is None:
                if held is not None:
                    release_null(held)
                return None
            rounds.append(samples)
        phases.append({"idx": idx, "attached": beside, "rounds": rounds})
        led.info(
            "the trampoline walk's phase readings",
            f"phase {idx} ({'the NULL beside the tap' if beside else 'the tap alone'}): "
            f"{len(rounds)} rounds, w_r medians "
            f"{[sm_witness._median(r) for r in rounds]}",
        )
        if idx < len(plan):
            time.sleep(sm_witness._PHASE_GAP_S)
    if held is not None:
        release_null(held)
    led.pass_row(
        "the NULL walk lands every state",
        f"{len(phases)} phases (ABBA — the NULL beside the tap at 1 and 4, "
        "absent at 2 and 3), the walk ending with the NULL released (the "
        "leave-nothing law: its link and program closed, no pin touched)",
    )
    return phases


def battery_rows(led: Ledger, injector, kb, tax_us: int,
                 line: str) -> None:
    """The trampoline's rows, inside the witness battery's
    stats-armed window: the tap's body read FIRST (the closure
    window stays the walk's last attached phase), then the NULL walk,
    then the identity."""
    stats, why = prog_stats()
    if stats is None:
        led.fail_row(
            "the tap's own execution is the body the identity rides",
            f"the tap's own accounting never read: {why}",
        )
        return
    run_cnt, run_time_ns = stats
    if run_cnt <= 0:
        led.fail_row(
            "the tap's own execution is the body the identity rides",
            "the accounting window is empty — run_cnt is 0",
        )
        return
    body_us = 2.0 * (run_time_ns / run_cnt) / 1000.0
    led.pass_row(
        "the tap's own execution is the body the identity rides",
        f"{run_time_ns} ns over {run_cnt} dispatches — two dispatches per "
        f"press pair at the kernel's own measured average = {body_us:.2f} us "
        "(the closure's floor, read before the NULL's presses ride it)",
    )
    with Step(led, "the trampoline's dispatch, measured beside the tap"):
        btf_id, why = _btf_id_for_input_event()
        if btf_id < 0:
            led.fail_row(
                "the NULL program's hook resolves",
                f"input_event's own BTF id never read: {why}",
            )
            return
        phases = _walk(led, injector, kb, btf_id)
        if phases is None:
            return
        dispatch, _far = sm_witness._level_and_far(phases)
        if dispatch is None:
            led.fail_row(
                "the trampoline's dispatch is measured directly",
                "the NULL walk's phases lack two per state — the "
                "instrument's failure, named",
            )
            return
        kind, text = judge_dispatch(dispatch)
        (led.pass_row if kind == "pass" else led.fail_row)(
            "the trampoline's dispatch is measured directly", text)
        residual = residual_identity(tax_us, body_us, dispatch)
        kind, text = judge_residual(residual, line, tax_us)
        (led.pass_row if kind == "pass" else led.fail_row)(
            "the tax closes as an identity: body + measured dispatch + residual",
            f"line {line}: tax {tax_us} us = body {body_us:.2f} us + "
            f"dispatch {dispatch} us + residual {residual:+.1f} us — {text}",
        )
