# SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The witness tax battery (night-frontier-Z9).

The tap's passivity, the one licensing claim still riding
architecture instead of physics: the estate measures everything
the tap spends INSIDE itself (the Z1 body budget, the Z5
admission cost) and everything the chain costs AFTER the tap
(the Z6 propagation), but never the price the HOST'S OWN INPUT
PATH pays for the witness's presence — the fentry dispatch and
the in-kernel filter the host's own write(2) on /dev/uinput now
carries on every event. This battery is that physics, on every
full seat, every push: the same injector, the same node, the
same estimator, the same window — attached against detached,
the difference is the tax.

The estimator, named before the rows are — and the trap it is
shaped to escape, stated: an interval from the KEY's wire stamp
to the write's return CANCELS the letter write's own tap cost
(the dispatch delays the stamp and the return equally, so the
letter lane — the filter's heaviest work — vanishes from the
difference); an interval after the pair's return sees only the
SYN's lane. The only interval that carries the WHOLE presence
is the one that SPANS the pair: w_r = the monotonic clock
immediately before injector.press() to the monotonic clock
immediately after it returns — one press is TWO writes (the
KEY event, then the SYN), both dispatched through
input_event(), the very call the fentry tap hooks, so w_r
carries both dispatches' full cost (the letter lane's filter
and ring submit, the SYN's early-reject lane) plus the
kernel's own handler work, plus the interpreter's path between
the two writes — and that last part is CONSTANT across states
(userspace never feels the tap), so the A/B difference kills
it by construction. The clock reads and the syscall entry
jitter are state-independent noise; the median and the A/B
difference are their lane.

The per-press witness, off the measured path: the defensive
release before every press (the Z6 lesson — the kernel's key
state is DEVICE state, and a stuck key swallows the next press
silently), and after every press the reader's ORDER-based check
(the pr_click idiom — the floor is the reader's own event count)
that the KEY landed on the injector's own node: by the time the
pair's second write returns, the input core has already passed
the KEY to the handlers (the evdev record is written inside the
first write), so the check is normally satisfied by the first
drain; a press that never landed is a red row and the round
refuses its median — a swallowed press returns FASTER (no
handler work), so a battery that did not witness its presses
would publish a fake discount, and this one refuses to.

The states, and what they hold constant — the A/B law: the
same seat, the same injector, the same reader, the same pacing;
the only thing that moves is the tap's attachment, through the
product's own verbs. The honest scoping, stated: NO PLAYER
lives in either state — `on` cannot run detached (the lifecycle
requires the attach), so a player-carrying A/B is not this
product's shape, and the battery clears the lane first (an
idempotent `off`, the engine's own idiom). The consumer's
wakeup cost is the Z6 wake slice's territory; this row's claim
is the tap's cost on the host's input path with the ring
unconsumed — the letters ride the capacity by construction
(180 per attached phase against the 2730 arithmetic, the Z1
law), and the dropped-ledger bracket at the battery's edges
proves it.

The interleave is ABBA, and the axes it balances are the
design: attached at phases 1 and 4, detached at 2 and 3, so
the row of record — the LEVEL CONTRAST, the mean of the two
attached phase medians minus the mean of the two detached —
kills a LINEAR envelope exactly (both means sit at the window's
temporal center: a clock slew, a thermal ramp, a load ramp
across the window cancels in the contrast); the post-verb
phases (2 and 4) fall one on each side, so a verb-settling
transient cancels too; the quiet phases (1 and 3) one per
side. The control is the far pairing — phase 1's median minus
phase 3's — which under a linear envelope reads the tax minus
the doubled drift (T - 2R); the control row differences it
against the level contrast, and level minus far cancels the
tax exactly and reads the doubled drift alone (2R) — the pure
drift meter, blind to the tax and to any curved envelope —
and the control refuses to publish when the meter exceeds its
band: a fast-moving envelope is less likely to stay inside the
linear family the contrast kills exactly, and the row refuses
to ride it.

The stated limit, named (the honesty law, before any red
teaches it): an envelope curved like the state pattern itself
— edges high, middle low, the quadratic family over a
four-phase window — is indistinguishable from a tax by ANY
four-phase contrast; no arrangement of four phases separates
them (the ABAB arrangement kills the quadratic but leaks the
linear, ABBA kills the linear but leaks the quadratic — the
eigenmath of four points permits one or the other, never
both). The instrument names the shape it cannot kill, the
stability row gates the within-phase envelope, the far
control gates the linear drift, and the bake has its own
honesty gate: a day whose readings disagree does not bake.

Since night-frontier-Z17 (move 3) the battery's window carries a
second walk: a NULL fentry program (an empty body on the same hook)
is loaded beside the tap, the same ABBA estimator is walked around
it, and the tap's tax closes as an identity — tax = body + the
measured dispatch + a residual pinned per line (sm_trampoline.py,
riding this battery's stats-armed window right after the closure
rows; the tap's accounting is read before the NULL's presses ride
it, the NULL is released at the walk's end, no pin touched).

The instrument's own controls, the Z3/Z4 discipline: the pure
helpers prove themselves against synthetic fixtures in
scripts/dev/dryrun-witness.py — the healthy model pins, the
kernel-model control (a synthetic window carrying a planted
+40 us per-press tax) must be caught RED by the real judge
against the baked pin while the flat model passes green, a
negative reading (the noise floor, the first live round's own
lesson) must be published as the finding and admitted by the
judge — never a red — a ramping window must trip the far
control, an unstable phase must trip the stability row, and
the ABBA algebra (the level contrast's exact linear-killing,
the far pairing's pure-drift reading) must hold to the
microsecond over the models — a battery that cannot catch a
planted tax is a gimmick, refused before it ever ships.

The calibration law (the RRC discipline, the Z5/Z6/Z7 shape):
the pins are baked from the first green runs' logged readings
(the day's readings lines in the supermassive and e2e logs),
each with its provenance in the table's own comment; from that
push an unpinned kernel line is red as its own forcing row and
a drift past the band red the push it moves. A pin is always a
measured reading from a green run, never a widened band.
"""

from __future__ import annotations

import os
import statistics
import subprocess
import sys
import time

sys.dont_write_bytecode = True

_REPO_ROOT = os.path.dirname(
    os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
)
_PROOF_DIR = os.path.join(_REPO_ROOT, "scripts", "proof")
if _PROOF_DIR not in sys.path:
    sys.path.insert(0, _PROOF_DIR)

from pr_inject import UinputKeyboard  # noqa: E402
import sm_trampoline  # noqa: E402
from sm_closure import closure_rows  # noqa: E402
from sm_drift import _major_minor  # noqa: E402
from sm_latency import _find_node, _UsReader  # noqa: E402
from sm_report import Ledger, Step  # noqa: E402
from sm_survival import _read_dropped  # noqa: E402
from sm_tap import _BPF_STATS  # noqa: E402

# The pressed row (the engine's own MASS row, q..t — the shared
# contract every seat battery rides; this battery plants nothing
# of its own). The tax measures the PRESS pair's path: the
# release rides outside every measured bracket.
_CODES = [16, 17, 18, 19, 20]  # q w e r t - the planted row

# The rounds' pacing and sizes: 30 presses per round (a median of
# thirty, the round's own quantity), 3 rounds per phase, 4 phases
# in one ABBA window.
_PRESSES_PER_ROUND = 30
_ROUNDS_PER_PHASE = 3
_PRESS_GAP_S = 0.06           # ~1.8 s of presses per round
_GAP_JITTER_S = 0.012         # a +-20% gap jitter, de-synced from
# any period the seat might carry (a metronomic injector can lock
# to a compositor's frame cadence — the Z6 lesson: the loop's own
# wake pattern is bimodal, and a paced stimulus riding a modal
# boundary samples the boundary, not the path).
_ROUND_SETTLE_S = 0.35        # the post-round drain
_PHASE_GAP_S = 1.0            # the inter-phase gap
_VERB_SETTLE_S = 0.5          # the verb's exit to the phase's
# first press — the load lane's work is done when the verb exits;
# this is the scheduler's own tail
_VERB_TIMEOUT_S = 60

# The gates' bands, each a LABELED ENGINEERING BAND (stated as
# one, never a law):
_TAX_MAX_US = 150      # the sanity ceiling — the fentry dispatch
# + filter family cannot cost this; a reading past it is a real
# finding named for the owner's eye, never a pin.
_DRIFT_BAND_US = 25    # the far control's band — the linear drift
# meter doubled; a window that rode a faster envelope than this
# refuses certification (a fast envelope is less likely to stay
# inside the linear family the contrast kills exactly).
_STABILITY_BAND_US = 250  # a phase's round medians' spread — the
# precondition the tax row refuses to ride without; the median
# is the pinned quantity, the max rides the detail (the Z6
# judge discipline).

# The pin table, uname-keyed by kernel line, one entry per line
# carrying the TAX pin (median us, band us) under the "tax" key.
# The pins, each with its provenance (a measured level contrast
# from a green run, never a guess, never a widened band — the
# band spans the readings' own observed spread across the legs):
_WITNESS_TABLES: dict[str, dict[str, tuple[int, int]]] = {
    # The green e2e runs of 2026-12-21 (the first green runs of
    # the battery's day one, the day's readings lines in their
    # logs): the 6.6 mainline guest read level 2, far 2, drift
    # meter 0, stability 3; the 6.8 noble guest level 4, far 4,
    # drift 0, stability 3; the 7.0 head guest level 0, far -1,
    # drift 0, stability 3. The shared runner (also 7.0) read
    # level -2 with far +5 — its tail ramped (drift meter 3.5
    # us/step) and the quadratic leak rode the level contrast as
    # a negative: the first live round's own lesson, recorded in
    # the audit doc — a NEGATIVE reading is the window's noise
    # floor, published as the finding, never a red (the tap
    # cannot make the host's path faster; a negative is the
    # noise's shape, not physics). The band spans the legs'
    # observed spread (0..4 on the quiet seats, +-2..5 under the
    # runner's floor).
    # THE FIRST-SWING RECORD (2026-12-22, night-frontier-Z11's
    # mastering pass): the 6.6 leg's e2e round read the tax at
    # 15 us against this band — the window itself clean (stability
    # 9, drift meter 3, the ABBA walk landed every state) — and
    # the arbiter re-run on the same commit read it back inside
    # (5 us), the next window quiet again (1 us). The shape: the
    # contrast is load-resistant, not load-immune — a loaded seat
    # pays the dispatch on every write, and the marginal cost
    # under contention is real physics, not a code move. A tax red
    # with a clean drift meter and steady phases is the seat's
    # loaded day; a tax red with a ramping drift meter is the
    # window's own envelope finding (the negative-tail lesson's
    # mirror).
    "6.6": {"tax": (2, 6)},
    "6.8": {"tax": (4, 6)},
    "7.0": {"tax": (0, 6)},
    # The RT leg's first run (2026-12-22, night-frontier-Z10 row
    # B, the readings line in its log): level contrast 1 us, far
    # pairing 4, drift meter 1, stability 6 — a quiet seat's
    # shape, the RT scheduler carrying the tap's presence for the
    # same sub-resolution tax the plain lines read.
    "6.12-rt": {"tax": (1, 6)},
    # The current mainline witness's first run (2026-12-22,
    # night-masterzen-1/2, the readings line in its log): the
    # level contrast 0 us (attached 42, detached 41), far pairing
    # -7 us, drift meter 3 us, stability 11 us — a quiet seat's
    # sub-resolution tax, the same shape the 7.0 line reads.
    "7.4": {"tax": (0, 6)},
}


def _root_env(user: str) -> dict[str, str]:
    """The handover environment (the allowlist battery's idiom):
    attach carries SUDO_USER so the pins land the seat's own —
    the journey lesson; without it the pins land root-owned and
    the seat's `on` dies on BPF_OBJ_GET."""
    env = dict(os.environ)
    env["SUDO_USER"] = user
    return env


def _pin_plane_standing() -> bool:
    """The pin plane's own state: standing when the directory
    carries pins (the engine's residue-check shape — a detached
    plane may leave the empty directory, which is not pins)."""
    try:
        return bool(os.listdir("/sys/fs/bpf/zenictra"))
    except OSError:
        return False


def _run_verb(binary: str, verb: str, user: str,
              expect_standing: bool) -> tuple[bool, str]:
    """One root verb, its exit and its landed state checked. The
    verb runs bare (the engine's own drain shape — root lane,
    never sudo, the allowlist lesson), the handover riding the
    environment. Returns (ok, the failure's own words)."""
    try:
        proc = subprocess.run(
            [binary, verb], capture_output=True, timeout=_VERB_TIMEOUT_S,
            env=_root_env(user),
        )
    except subprocess.TimeoutExpired:
        return False, f"the {verb} verb never exited within {_VERB_TIMEOUT_S} s"
    standing = _pin_plane_standing()
    if proc.returncode != 0:
        return False, (
            f"the {verb} verb refused (rc={proc.returncode}): "
            f"{(proc.stdout + proc.stderr)[-200:]!r}"
        )
    if standing != expect_standing:
        return False, (
            f"the {verb} verb left the plane "
            f"{'standing' if standing else 'clear'} "
            f"(expected {'standing' if expect_standing else 'clear'})"
        )
    return True, ""


def _median(samples: list[int]) -> int:
    return int(statistics.median(samples))


def _measure_round(injector: UinputKeyboard, kb: _UsReader,
                   led: Ledger) -> list[int] | None:
    """One round: 30 presses, each its w_r sample — the monotonic
    microseconds from immediately before injector.press() to
    immediately after it returns (the pair-spanning interval; the
    module docstring names the trap the narrower intervals fall
    into). The KEY's landing is witnessed AFTER the bracket
    (the input core has passed it to the handlers inside the
    first write, so the check is normally satisfied by the first
    drain); a press that never landed is a red row and the round
    refuses its median. Returns None only on a named red."""
    samples: list[int] = []
    kb.collect(0.05)
    for i in range(_PRESSES_PER_ROUND):
        code = _CODES[i % len(_CODES)]
        injector.release(code)  # the Z6 lesson: the kernel's key
        # state is DEVICE state — a stuck key swallows the next
        # press silently (INPUT_IGNORE_EVENT); the defensive
        # release clears it, and a release of an up key is the
        # kernel's own no-op.
        n0 = len(kb.events)
        t_pre = time.monotonic_ns()
        injector.press(code)
        t_post = time.monotonic_ns()
        samples.append((t_post - t_pre) // 1000)
        if not kb.collect_until(
            lambda ev: kb.key_at(n0, code, 1) is not None, 2.0
        ):
            led.fail_row(
                "the round's presses land on the keyboard wire",
                f"the KEY ({code}, 1) event never landed past index "
                f"{n0} within 2 s — a swallowed press returns FASTER "
                "(no handler work), so the round refuses its median: "
                "an unwitnessed press would publish a fake discount",
            )
            return None
        time.sleep(_PRESS_GAP_S + _GAP_JITTER_S * (i % 3 - 1))
    time.sleep(_ROUND_SETTLE_S)
    kb.collect(0.05)
    return samples


def _phase_medians(phase: dict) -> list[int]:
    """The phase's own round medians (one per round)."""
    return [_median(r) for r in phase["rounds"]]


def _level_and_far(phases: list[dict]) -> tuple[int | None, int | None]:
    """The two quantities over the walk's phases:

    - the LEVEL CONTRAST (the row of record): the mean of the
      attached phases' medians minus the mean of the detached
      phases' medians — under ABBA (attached at 1 and 4, detached
      at 2 and 3) this kills a linear envelope exactly (both
      means sit at the window's temporal center) and carries the
      tax whole.
    - the FAR pairing (the control's quantity): the FIRST
      attached phase's median minus the LAST detached phase's
      median — under a linear envelope this reads the tax minus
      the doubled drift (T - 2R); the control row differences
      it against the level contrast, and level minus far
      cancels the tax exactly and reads the doubled drift alone
      (2R) — the pure drift meter, blind to the tax and to any
      curved envelope.

    Both are None when the phases lack two-per-state (an
    instrument failure, named by the caller)."""
    attached = [p for p in phases if p["attached"]]
    detached = [p for p in phases if not p["attached"]]
    if len(attached) < 2 or len(detached) < 2:
        return None, None
    level = (
        _median(_phase_medians(attached[0]))
        + _median(_phase_medians(attached[-1]))
    ) // 2 - (
        _median(_phase_medians(detached[0]))
        + _median(_phase_medians(detached[-1]))
    ) // 2
    far = _median(_phase_medians(attached[0])) - _median(
        _phase_medians(detached[-1])
    )
    return level, far


def _judge_tax(led: Ledger, row: str, tax: int, line: str) -> int:
    """The crown quantity against its pin table (the Z6 judge
    discipline): the calibration law whole — an empty table
    publishes; an unpinned line (a table that carries others) is
    the forcing row's own red; drift past the band is red the
    push it moves."""
    table = _WITNESS_TABLES.get(line)
    if table is None:
        if _WITNESS_TABLES:
            led.fail_row(
                row,
                f"kernel line {line} is NOT in the pin table while other "
                f"lines are — pin it from a measured green run with its "
                "provenance in the comment (the Z5 forcing law)",
            )
            return tax
        led.pass_row(
            row,
            f"calibration-open day: the witness tax reads {tax} us — the "
            "first green reading is the pin, baked with its provenance; "
            "a drift past the band is red the push it moves",
        )
        return tax
    entry = table.get("tax")
    if entry is None:
        led.pass_row(
            row,
            f"the witness tax reads {tax} us — published every push; not "
            "pinned on this line (the quantity's CI-seat variance spans "
            "the fleet's hourly swing, the band waits for a calmer "
            "envelope)",
        )
        return tax
    pin, band = entry
    if tax < 0:
        # The noise-floor lane, made whole (night-cybermaster-2). A
        # NEGATIVE tax is the window's noise floor dominating a
        # sub-resolution reading - the tap cannot make the host's
        # path faster, so a negative is the noise's shape, never
        # physics (the first live round's own lesson, RULES.md's
        # witness-tax row). Until this night the judge published
        # that finding beside a band that still bit the reading:
        # the lower edge read -7 and -12 against 0 +- 6 and -3
        # against 4 +- 6 red, four fleet reds in one day, each a
        # noise reading named "the drift" by the row's own words.
        # The lower edge has nothing to bite; the row passes with
        # the finding published in it, never silently. The upper
        # edge is whole - the first-swing class keeps its red - and
        # the forcing row above still decides an unpinned line.
        led.pass_row(
            row,
            f"the witness tax reads {tax} us against the pin {pin} us "
            f"(band {pin - band}..{pin + band}) — " + _noise_floor_finding(tax),
        )
        return tax
    if not (pin - band <= tax <= pin + band):
        led.fail_row(
            row,
            f"the witness tax reads {tax} us against the pin {pin} us "
            f"(band {pin - band}..{pin + band}) — the drift is named here "
            "the push it moves",
        )
        return tax
    led.pass_row(
        row,
        f"the witness tax reads {tax} us against the pin {pin} us "
        f"(band {pin - band}..{pin + band}) — published every push on "
        "this leg",
    )
    return tax


def _crown_gate(tax: int) -> str | None:
    """The crown row's honesty gate, pure: None when the reading
    may be judged; otherwise the refusal's own reason (a reading
    past the sanity ceiling is a real finding named for the
    owner's eye, never a pin). A NEGATIVE reading is not a
    refusal — it is the window's noise floor, published as the
    finding by the caller, never a red: the tap cannot make the
    host's path faster, so a negative is the noise's shape, not
    physics (the first live round's own lesson — the gate bit on
    a healthy window and the bite was a sign error, not teeth)."""
    if tax > _TAX_MAX_US:
        return (
            f"the tax reads {tax} us — past the sanity ceiling "
            f"{_TAX_MAX_US} us (the fentry dispatch + filter family); "
            "a real finding this size is named for the owner's eye, "
            "never published as a pin"
        )
    return None


def _noise_floor_finding(tax: int) -> str:
    """The negative reading's own publication, pure: the window's
    noise floor dominating a sub-resolution tax — the finding a
    healthy shared runner produces, published as the observation
    it is (the pin stands; the certified claim is the ceiling
    shape, and the leg's reading rides under the pin's band by
    the table's own arithmetic)."""
    return (
        f"the tax reads {tax} us — NEGATIVE: the window's noise "
        "floor dominating a sub-resolution tax, the shared seat's "
        "own shape (the tap cannot make the host's path faster; "
        "a negative is the noise's floor, never physics). Published "
        "as the finding; the judge's own band decides the verdict, "
        "this row is the physics reading, published never red"
    )


def _kernel_line(led: Ledger) -> str | None:
    """The kernel line the pins ride (the single sm_drift
    keying, RT-aware since night-frontier-Z10 row B: an RT
    kernel is its own line, so a plain line's witness pins
    never judge an RT seat), or None with the red row already
    named."""
    try:
        with open("/proc/sys/kernel/osrelease", encoding="utf-8") as fh:
            osrelease = fh.read().strip()
    except OSError as exc:
        led.fail_row(
            "the witness tax rows read the kernel's own uname",
            f"/proc/sys/kernel/osrelease does not read: {exc}",
        )
        return None
    line = _major_minor(osrelease)
    if line is None:
        led.fail_row(
            "the witness tax rows read the kernel's own uname",
            f"the osrelease {osrelease!r} does not parse as a kernel "
            "version",
        )
        return None
    # The pin-table forcing row (the Z5 law, over this battery's
    # own table).
    if not _WITNESS_TABLES:
        led.info(
            "the pin table names this kernel line",
            f"calibration-open day one: the table is empty, this leg "
            f"({osrelease}, line {line}) publishes its readings as the "
            "pins' provenance lane; from the first baked pin forward "
            "an unpinned line is red as its own forcing row",
        )
    elif line not in _WITNESS_TABLES:
        led.fail_row(
            "the pin table names this kernel line",
            f"kernel {osrelease} (line {line}) is NOT in the witness "
            "tax pin table — pin it from a measured green run with its "
            "provenance in the comment, so the LTS bump is named in "
            "the ledger before a user meets it",
        )
    else:
        led.pass_row(
            "the pin table names this kernel line",
            f"kernel {osrelease} (line {line}) carries its pins — the "
            "drift signal, published every push on this leg",
        )
    return line


def _walk(led: Ledger, binary: str, user: str,
          injector: UinputKeyboard, kb: _UsReader) -> list[dict] | None:
    """The ABBA walk itself: four phases in one window, the states
    landed by the product's own verbs. The engine hands this
    battery a STANDING plane (the journey plants it, the
    orchestration law), so the walk is:

        phase 1 (attached, standing)   — no verb, the plane as
                                         the journey left it
        detach -> phase 2 (detached)
        phase 3 (detached)             — no verb: the ABBA
                                         balance's own quiet
                                         phase, the same gap
                                         every inter-phase
                                         boundary carries
        attach  -> phase 4 (attached)

    Two verbs total, and the walk ENDS attached — the
    leave-standing law: the batteries after this one ride the
    pins this walk re-planted, exactly the way the journey left
    them for this one. Every attach is a real load (the plane
    before it is clear — an attach over standing pins would
    ride the idempotent no-op path instead of the load lane)."""
    plan: list[tuple[bool, str | None]] = [
        (True, None),       # phase 1: attached, the standing plane
        (False, "detach"),  # phase 2
        (False, None),      # phase 3: the quiet detached phase
        (True, "attach"),   # phase 4
    ]
    phases: list[dict] = []
    for idx, (attached, verb) in enumerate(plan, start=1):
        if verb is not None:
            ok, why = _run_verb(binary, verb, user, attached)
            if not ok:
                led.fail_row("the state walk lands every state", why)
                return None
            time.sleep(_VERB_SETTLE_S)
        rounds: list[list[int]] = []
        for _r in range(_ROUNDS_PER_PHASE):
            samples = _measure_round(injector, kb, led)
            if samples is None:
                return None
            rounds.append(samples)
        phases.append({"idx": idx, "attached": attached, "rounds": rounds})
        led.info(
            "the witness tax phase readings",
            f"phase {idx} ({'attached' if attached else 'detached'}): "
            f"{len(rounds)} rounds, w_r medians "
            f"{[_median(r) for r in rounds]}",
        )
        if idx < len(plan):
            time.sleep(_PHASE_GAP_S)
    led.pass_row(
        "the state walk lands every state",
        f"{len(phases)} phases (ABBA — attached at 1 and 4, detached at "
        "2 and 3) through two verbs (detach, attach), the walk ending "
        "attached (the leave-standing law, the orchestration law's own "
        "shape)",
    )
    return phases


def _rows(led: Ledger, phases: list[dict]) -> None:
    """The verdict rows over the walk's phases."""
    level, far = _level_and_far(phases)
    if level is None or far is None:
        led.fail_row(
            "the witness tax row has its phases",
            "the walk produced too few phases per state — the pairing "
            "needs two of each (the ABBA interleave)",
        )
        return
    line = _kernel_line(led)
    if line is None:
        return

    # The within-state stability row: every phase's spread, the
    # precondition the tax row refuses to ride without.
    stable = True
    worst = 0
    for p in phases:
        meds = _phase_medians(p)
        swing = max(meds) - min(meds)
        worst = max(worst, swing)
        if swing > _STABILITY_BAND_US:
            stable = False
            led.fail_row(
                "the within-state stability holds through the window",
                f"phase {p['idx']} "
                f"({'attached' if p['attached'] else 'detached'}) swung "
                f"{swing} us across its round medians ({meds}) — the "
                f"band {_STABILITY_BAND_US} us names a seat that swung "
                "under the window; the tax row refuses to ride a "
                "swinging seat",
            )
    if stable:
        led.pass_row(
            "the within-state stability holds through the window",
            f"every phase's round medians stayed within {worst} us — "
            "the seat held a steady envelope for the whole window, "
            "the tax row's own precondition",
        )

    # The far control: the linear drift meter. Under a linear
    # envelope the far pairing reads the tax minus the doubled
    # drift (T - 2R); differencing it against the level contrast
    # cancels the tax exactly and leaves the doubled drift alone
    # (level minus far = 2R, the pure drift term); the control
    # refuses publication when the meter exceeds its band — a
    # fast-moving envelope is less likely to stay inside the
    # linear family the level contrast kills exactly.
    if abs(level - far) <= _DRIFT_BAND_US:
        led.pass_row(
            "the linear drift rode the window inside its band",
            f"the level contrast {level} us and the far pairing {far} us "
            f"disagree by {abs(level - far)} us (the band "
            f"{_DRIFT_BAND_US} us) — the disagreement is the drift "
            "meter (level minus far = 2R under a linear envelope, the "
            "pure drift term); the window's linear drift cancels in "
            "the level contrast and the meter names what was left",
        )
    else:
        led.fail_row(
            "the linear drift rode the window inside its band",
            f"the level contrast {level} us and the far pairing {far} us "
            f"disagree by {abs(level - far)} us (the band "
            f"{_DRIFT_BAND_US} us) — the drift meter reads "
            f"{abs(level - far) // 2} us per phase-step: the window rode "
            "a fast-moving envelope, and a fast envelope is less likely "
            "to stay inside the linear family the contrast kills "
            "exactly; the tax row refuses to ride it",
        )

    # The crown row: the witness tax, judged. The honesty gate
    # first (the pure helper, dry-run-proven): past the ceiling
    # is refused. A NEGATIVE reading is NOT a refusal — it is the
    # window's noise floor dominating a sub-resolution tax, the
    # first live round's own lesson (the gate bit on a healthy
    # window and the bite was a sign error, not teeth): published
    # as the finding, and since night-cybermaster-2 the judge's
    # own noise-floor lane passes it with the finding in the row
    # (the lower edge of the band has nothing to bite; the upper
    # edge and the forcing row are whole).
    refusal = _crown_gate(level)
    if refusal is not None:
        led.fail_row(
            "the witness tax of the tap's presence is pinned on this "
            "kernel line",
            refusal,
        )
        return
    if level < 0:
        led.info(
            "the witness tax of the tap's presence (the noise floor "
            "finding, published never red)",
            _noise_floor_finding(level),
        )
    _judge_tax(
        led,
        "the witness tax of the tap's presence is pinned on this "
        "kernel line",
        level, line,
    )

    # The states' own medians and the day's readings — the
    # provenance lane the first green run's pin is baked from
    # (one line, greppable).
    attached = [p for p in phases if p["attached"]]
    detached = [p for p in phases if not p["attached"]]
    att = _median([m for p in attached for m in _phase_medians(p)])
    det = _median([m for p in detached for m in _phase_medians(p)])
    led.info(
        "the day's readings (the pin table's provenance lane)",
        f"line {line}: attached {att} us, detached {det} us, tax "
        f"(the level contrast) {level} us, far pairing {far} us, "
        f"drift meter {abs(level - far) // 2} us, stability {worst} us",
    )

    # The A/B honesty row: the tax against the path's own cost.
    if det > 0:
        led.info(
            "the tax against the path's own cost, observed",
            f"the tax {level} us rides a detached median of {det} us — "
            f"{100 * level / det:.1f}% of the host's own input path "
            "cost at the press",
        )


def battery(led: Ledger, binary: str, user: str, seat_env: list[str],
            injector: UinputKeyboard) -> None:
    """The witness tax ledger: the gates, the walk, the rows, the
    dropped bracket (the bracket rides the battery's own edges —
    the plane stands at both, the orchestration law's shape)."""
    dropped_before = _read_dropped()
    kb_node = _find_node("zenictra-proof-injector", timeout=10)
    if kb_node is None:
        led.fail_row(
            "the witness tax instrument resolves",
            "no zenictra-proof-injector device appeared within 10 s — "
            "the witness half of the estimator is missing",
        )
        return
    led.pass_row(
        "the witness tax instrument resolves",
        f"{kb_node} — the battery's own injected keyboard, the "
        "presses' own wire witness",
    )
    # The A/B law's own lane-clearing: NO PLAYER lives in either
    # state (the module docstring's scoping — `on` cannot run
    # detached, so a player-carrying A/B is not this product's
    # shape); an idempotent off clears whatever an earlier battery
    # left, the engine's own idiom.
    subprocess.run(
        seat_env + [binary, "off"], capture_output=True, timeout=30
    )
    if not _pin_plane_standing():
        led.fail_row(
            "the pin plane stands on entry",
            "the orchestration law hands this battery a standing plane "
            "(the journey plants it); the plane is clear — the rows "
            "refuse to run on a plane nobody planted",
        )
        return
    led.pass_row(
        "the pin plane stands on entry",
        "the orchestration law's own handover, the journey's planted "
        "plane, untouched until this battery's own walk",
    )
    kb = _UsReader(kb_node)
    # The kernel's own accounting, armed for the whole closure
    # window (night-frontier-Z14, move 2): the walk's last attach
    # loads a FRESH program whose whole-life run_cnt and run_time_ns
    # are exactly the last phase's dispatches, and the closure rows
    # read them before the battery leaves — the tax and the tap's
    # own execution, one window, two instruments, compared. The
    # restore rides FIRST in the finally (the leave-no-residue law,
    # the sm_tap discipline).
    stats_prior: str | None = None
    try:
        with open(_BPF_STATS, encoding="utf-8") as fh:
            stats_prior = fh.read().strip()
        with open(_BPF_STATS, "w", encoding="utf-8") as fh:
            fh.write("1")
    except OSError as exc:
        stats_prior = None
        led.fail_row(
            "the tap's budget clock arms for the closure window",
            f"{_BPF_STATS}: {exc} — the kernel's own accounting, "
            "not the tap, is missing",
        )
    if stats_prior is not None:
        led.pass_row(
            "the tap's budget clock arms for the closure window",
            "the kernel's own run-time accounting, armed for the "
            "whole ABBA window and restored after it — the closure "
            "rows read the same physics the tax rows measured",
        )
    try:
        with Step(led, "the witness tax of the tap's presence"):
            phases = _walk(led, binary, user, injector, kb)
            if phases is None:
                return
            _rows(led, phases)
            # The cross-battery closure (night-frontier-Z14, move 2):
            # the tax judged against the tap's own measured execution
            # on the same window — the level contrast the crown row
            # judged, handed to the closure with the walk's own
            # last-phase facts (the fresh program's whole life).
            if stats_prior is not None:
                level, _far = _level_and_far(phases)
                last_attached = [p for p in phases if p["attached"]][-1]
                if level is not None:
                    closure_rows(
                        led, level,
                        len(last_attached["rounds"]),
                        _PRESSES_PER_ROUND,
                    )
                    # night-frontier-Z17 (move 3): the residue the
                    # closure band once labeled, measured — a NULL
                    # fentry program loaded beside the tap, the same ABBA
                    # estimator, the identity closed with a pinned
                    # residual (inside the same stats-armed window, the
                    # tap's accounting read before the NULL's presses).
                    line = _kernel_line(led)
                    if line is not None:
                        sm_trampoline.battery_rows(led, injector, kb, level, line)
    finally:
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
        kb.close()
        after, why = _read_dropped()
        if after is None:
            led.fail_row(
                "the dropped ledger reads clean through the witness "
                "tax window",
                f"the dropped pin could not be read after the window: "
                f"{why}",
            )
        elif dropped_before[0] is None:
            led.fail_row(
                "the dropped ledger reads clean through the witness "
                "tax window",
                f"the dropped pin could not be read before the window: "
                f"{dropped_before[1]}",
            )
        elif after == dropped_before[0]:
            led.pass_row(
                "the dropped ledger reads clean through the witness "
                "tax window",
                f"{after} dropped before, {after} after — the whole "
                "window's demand (180 letters per attached phase "
                "against the 2730 arithmetic) rode the delivery whole",
            )
        else:
            led.fail_row(
                "the dropped ledger reads clean through the witness "
                "tax window",
                f"{dropped_before[0]} dropped before, {after} after — "
                "the ledger GREW through the window; the kernel's own "
                "backpressure names it red",
            )
