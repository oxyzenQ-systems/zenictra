# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The seat-load witness and the non-widening arbiter (night-frontier-Z16,
move 1).

The pin table's own history (sm_latency's comments: the round-17 lesson,
the Z11 first-swing amendment, the guest-seat swing of 2026-12-24) names
the one judge the fleet never had. A red microsecond median is either the
code's drift or the seat's load, and the arbiter that told them apart was
a HUMAN clicking re-run — a click, not a law. This module is the law, in
two halves:

  - The witness reads the SEAT, never the code under test: the kernel's
    own PSI (pressure stall information, /proc/pressure/cpu — v4.20+, on
    by default since 5.7), the guest's own steal accounting (/proc/stat's
    steal column — the cloud seat's host-contention witness, a KVM
    guest's own fact), and the scheduler's own accounting for the
    MEASURED PAIR (the tracee's and its tracer's /proc/<pid>/schedstat —
    the runqueue wait against the run time). Independent of zenictra's
    bytes by construction: the kernel writes them, the battery reads.
  - The fourth source is the INSTRUMENT's own cost, and the first live
    run named it: the 6.6 seat's three kernel books read INSIDE the green
    seats' own range (steal 0.03% of the budget, runqueue wait share
    0.00, PSI some avg10 0.38%) while its straced write median read 63 us
    against the pin 28 — on a head whose product bytes were every green
    seat's own. The guest's books cannot see the host's sub-millisecond
    scheduling latency between the tracee's syscall stop and the
    tracer's wake, and that latency IS a strace-mediated duration's
    floor. The instrument reads it directly: the straced window's press
    median against the same run's untraced press median (the tracer's
    own perturbation, the quantity the latency battery already
    published as provenance) — 750 us on that red seat, 219..488 us on
    every green seat of two runs. Independent of the code under test to
    first order: the product's own propagation cancels at the medians
    (the same run, traced against untraced); a code that adds syscalls
    per press moves it, and the syscall count is the allowlist's pin.
  - The arbiter, non-widening: a red median with a CALM witness is the
    regression shape and stays red — never re-sampled, because a
    re-sample could wash a real drift out by luck. A red with an
    ELEVATED witness is a SEAT-LOAD FINDING, published as such and never
    silently green: the battery re-samples inside its own window,
    bounded (at most two re-samples), each gated by the witness — a
    re-sample that runs under a load again does NOT judge, and only a
    calm re-sample's median decides: in band, the row passes WITH the
    finding (the first reading and the witness numbers named in the
    row); out of band, the red stands as the regression shape. A seat
    that never calms inside the bound leaves the row red with the trail
    named — the human re-run stays the arbiter for THAT seat, honestly.
    A witness that cannot read (a kernel without PSI, a seat without
    schedstats) is named absent, and a red stays red: no witness, no
    re-sample.

The bands never move: a pin is never widened by a red (the Z11 law, now
enforced by the arbiter's own shape rather than by a reviewer's memory).

The thresholds are a FIRST CUT from the physics, not from a fleet
calibration: steal above 2% of the seat's CPU budget over the window,
the measured pair waiting on runqueues more than it ran (a wait share
above a half), PSI's own "some" avg10 at or above 1%, or its total over
the window above 1% of the wall), and the tracer's own perturbation of
the press above 600 us (the green seats' first ten readings span 219..488
us; the first red seat read 750). The witness publishes its readings every
run (the provenance lane the pin table itself rides — the readings lines
in the supermassive and e2e logs); the thresholds retune from logged
readings with their provenance, never widen by a red.

The pure half — the parsers, the load arithmetic, the verdict, the
arbiter — proves itself against synthetic fixtures in
scripts/dev/dryrun-seatload.py: the calm seat, the loaded seat (each
source alone), the absent sources, the malformed files, and the
arbiter's whole decision table — a calm red stays red, an elevated red
re-samples, a calm in-band re-sample passes WITH the finding, a calm
out-of-band re-sample fails, a seat that never calms fails with its
trail, an absent witness never opens the gate.
"""

from __future__ import annotations

import os
import re
import sys
import time
from dataclasses import dataclass, field

sys.dont_write_bytecode = True  # the engine's own pycache wall

_PSI_PATH = "/proc/pressure/cpu"
_STAT_PATH = "/proc/stat"
_SCHEDSTAT_FMT = "/proc/{pid}/schedstat"
_STATUS_FMT = "/proc/{pid}/status"

# The first-cut thresholds, each the physics it names (the module doc).
_STEAL_SHARE_ELEVATED = 0.02      # of the seat's CPU budget over the window
_WAIT_SHARE_ELEVATED = 0.50       # the pair waited more than it ran
_PSI_AVG10_ELEVATED = 1.0         # percent, the kernel's own 10 s average
_PSI_SHARE_ELEVATED = 0.01        # of the wall, the window's own total
_PERTURBATION_ELEVATED_US = 600   # the tracer's own perturbation of the press

CALM = "calm"
ELEVATED = "elevated"
ABSENT = "absent"

# ── The parsers (pure: text in, facts out) ──────────────────────────────

_RE_PSI_SOME = re.compile(
    r"^some avg10=([\d.]+) avg60=([\d.]+) avg300=([\d.]+) total=(\d+)",
    re.M,
)
_RE_PSI_FULL = re.compile(
    r"^full avg10=([\d.]+) avg60=([\d.]+) avg300=([\d.]+) total=(\d+)",
    re.M,
)


def parse_pressure(text: str) -> tuple[dict | None, str]:
    """PSI's cpu file: the `some` avg10 (percent) and the `some` and
    `full` totals (microseconds) — {..} or (None, the named reason)."""
    some = _RE_PSI_SOME.search(text)
    if some is None:
        return None, "no `some avg10=... total=...` line parses"
    full = _RE_PSI_FULL.search(text)
    return {
        "some_avg10": float(some.group(1)),
        "some_total_us": int(some.group(4)),
        "full_total_us": int(full.group(4)) if full else None,
    }, ""


def parse_steal(text: str) -> tuple[int | None, str]:
    """/proc/stat's steal column summed over every cpu line (jiffies:
    the kernel's own accounting of time the hypervisor gave away)."""
    # The AGGREGATE line ("cpu ", no digit) is the seat's own total; the
    # per-cpu rows (cpu0, cpu1 ...) sum to the same number — the two
    # together would count every stolen jiffy twice (the dry-run's own
    # catch). The aggregate line when it stands; else the rows summed.
    aggregate: int | None = None
    rows = 0
    rows_total = 0
    for line in text.splitlines():
        if not line.startswith("cpu"):
            continue
        parts = line.split()
        if len(parts) < 9 or not parts[1].isdigit():
            continue
        steal = int(parts[8])  # user nice system idle iowait irq softirq steal
        if len(parts[0]) == 3:  # "cpu": the aggregate
            aggregate = steal
        else:
            rows += 1
            rows_total += steal
    if aggregate is not None:
        return aggregate, f"the aggregate cpu line, {rows} cpu row(s) beside it"
    if not rows:
        return None, "no cpu line with a steal column parses"
    return rows_total, f"{rows} cpu row(s) summed"


def parse_schedstat(text: str) -> tuple[tuple[int, int] | None, str]:
    """/proc/<pid>/schedstat: `sum_exec_runtime wait_time timeslices`
    (nanoseconds) — (run time, runqueue wait) or (None, the reason)."""
    parts = text.split()
    if len(parts) < 2:
        return None, "no two-field schedstat line parses"
    try:
        return (int(parts[0]), int(parts[1])), ""
    except ValueError:
        return None, f"the schedstat fields do not parse: {text!r}"


def parse_ppid(text: str) -> tuple[int | None, str]:
    for line in text.splitlines():
        if line.startswith("PPid:"):
            try:
                return int(line.split()[1]), ""
            except (IndexError, ValueError):
                break
    return None, "no `PPid:` line parses"


def _cpu_count_from_stat(text: str) -> int | None:
    lines = [l for l in text.splitlines() if l.startswith("cpu") and l[3:4].isdigit()]
    return len(lines) or None


# ── The sample and the load arithmetic ───────────────────────────────────


@dataclass
class SeatSample:
    """One read of the seat at one instant: the wall clock (monotonic
    nanoseconds) and every source that answered. A source that did not
    read is None, its reason in `absent`."""

    wall_ns: int
    psi: dict | None = None
    steal_j: int | None = None
    cpus: int | None = None
    run_ns: int | None = None
    wait_ns: int | None = None
    absent: list[str] = field(default_factory=list)


def _read_text(path: str) -> str | None:
    try:
        with open(path, encoding="utf-8", errors="replace") as fh:
            return fh.read()
    except OSError:
        return None


def sample(pid: int, psi_path: str = _PSI_PATH, stat_path: str = _STAT_PATH,
           tracer_pid: int | None = None) -> SeatSample:
    """The seat at this instant around the MEASURED PAIR: the tracee
    (`pid`, the daemon under the tracer) and its tracer (the tracee's
    parent — strace attaches as the parent), their schedstat summed.
    The tracer may be handed directly; else it is read as the PPid."""
    out = SeatSample(wall_ns=time.monotonic_ns())
    text = _read_text(psi_path)
    if text is None:
        out.absent.append(f"PSI: {psi_path} does not read")
    else:
        parsed, why = parse_pressure(text)
        if parsed is None:
            out.absent.append(f"PSI: {why}")
        else:
            out.psi = parsed
    text = _read_text(stat_path)
    if text is None:
        out.absent.append(f"steal: {stat_path} does not read")
    else:
        steal, why = parse_steal(text)
        if steal is None:
            out.absent.append(f"steal: {why}")
        else:
            out.steal_j = steal
            out.cpus = _cpu_count_from_stat(text)
    pair_run = 0
    pair_wait = 0
    got = 0
    pids = [pid]
    if tracer_pid is None:
        text = _read_text(_STATUS_FMT.format(pid=pid))
        if text is None:
            out.absent.append(f"schedstat: /proc/{pid}/status does not read (no tracer pid)")
        else:
            tracer_pid, why = parse_ppid(text)
            if tracer_pid is None or tracer_pid <= 0:
                out.absent.append(f"schedstat: the tracer pid: {why}")
            else:
                pids.append(tracer_pid)
    elif tracer_pid > 0:
        pids.append(tracer_pid)
    for who in pids:
        text = _read_text(_SCHEDSTAT_FMT.format(pid=who))
        if text is None:
            out.absent.append(f"schedstat: /proc/{who}/schedstat does not read")
            continue
        parsed, why = parse_schedstat(text)
        if parsed is None:
            out.absent.append(f"schedstat: pid {who}: {why}")
            continue
        pair_run += parsed[0]
        pair_wait += parsed[1]
        got += 1
    if got:
        out.run_ns = pair_run
        out.wait_ns = pair_wait
    return out


def clk_tck() -> int:
    return os.sysconf("SC_CLK_TCK") if hasattr(os, "sysconf") else 100


def load(before: SeatSample, after: SeatSample, hz: int | None = None) -> dict:
    """The window's load from two samples, every quantity a SHARE so the
    reading is comparable across seat sizes (None where a source was
    absent — never a zero pretending to be a reading)."""
    hz = hz or clk_tck()
    wall_ns = max(1, after.wall_ns - before.wall_ns)
    out: dict = {
        "wall_s": wall_ns / 1e9,
        "cpus": after.cpus or before.cpus,
        "steal_share": None,
        "steal_ms": None,
        "wait_share": None,
        "wait_ns": None,
        "run_ns": None,
        "psi_avg10": None,
        "psi_share": None,
        "perturbation_us": None,  # the instrument's reading joins later
        "absent": sorted(set(before.absent) | set(after.absent)),
    }
    if before.steal_j is not None and after.steal_j is not None:
        steal_ns = (after.steal_j - before.steal_j) * (1e9 / hz)
        out["steal_ms"] = steal_ns / 1e6
        if out["cpus"]:
            out["steal_share"] = steal_ns / (wall_ns * out["cpus"])
    if (before.wait_ns is not None and after.wait_ns is not None
            and before.run_ns is not None and after.run_ns is not None):
        wait = after.wait_ns - before.wait_ns
        run = after.run_ns - before.run_ns
        out["wait_ns"] = wait
        out["run_ns"] = run
        if wait + run > 0:
            out["wait_share"] = wait / (wait + run)
    if before.psi is not None and after.psi is not None:
        out["psi_avg10"] = max(before.psi["some_avg10"], after.psi["some_avg10"])
        out["psi_share"] = ((after.psi["some_total_us"] - before.psi["some_total_us"]) * 1e3
                            / wall_ns)
    return out


def instrument(straced_med: int | None, untraced_med: int | None) -> dict:
    """The instrument's own reading for one window: the straced press
    median against the same run's untraced press median — the tracer's
    own perturbation of the product's path (microseconds). None where
    either median is missing: never a zero pretending to be a reading."""
    if straced_med is None or untraced_med is None:
        return {"perturbation_us": None}
    return {"perturbation_us": straced_med - untraced_med}


def _pct(share: float | None) -> str:
    return "absent" if share is None else f"{share * 100:.2f}%"


def describe(window: dict) -> str:
    """The window's readings, one greppable phrase."""
    parts = [f"steal {_pct(window['steal_share'])} of the seat's budget"
             + (f" ({window['steal_ms']:.0f} ms)" if window["steal_ms"] is not None else "")]
    if window["wait_share"] is None:
        parts.append("runqueue wait share absent")
    else:
        parts.append(
            f"runqueue wait share {window['wait_share']:.2f} "
            f"({window['wait_ns'] / 1e3:.0f} us waited against "
            f"{window['run_ns'] / 1e3:.0f} us run, tracee and tracer)"
        )
    parts.append(
        "PSI cpu some avg10 "
        + ("absent" if window["psi_avg10"] is None else f"{window['psi_avg10']:.2f}%")
        + f", {_pct(window['psi_share'])} of the {window['wall_s']:.1f} s window"
    )
    if window.get("perturbation_us") is None:
        parts.append("the tracer's own perturbation absent (no press median "
                     "to contrast this run)")
    else:
        parts.append(f"the tracer's own perturbation {window['perturbation_us']} us "
                     "(the straced press against the untraced, at the medians)")
    if window["absent"]:
        parts.append("absent: " + "; ".join(window["absent"]))
    return ", ".join(parts)


def sources_above(window: dict) -> list[str]:
    """The sources reading above their threshold (empty = calm)."""
    high: list[str] = []
    if window["steal_share"] is not None and window["steal_share"] > _STEAL_SHARE_ELEVATED:
        high.append(f"steal {_pct(window['steal_share'])} over "
                    f"{_STEAL_SHARE_ELEVATED * 100:.0f}%")
    if window["wait_share"] is not None and window["wait_share"] > _WAIT_SHARE_ELEVATED:
        high.append(f"runqueue wait share {window['wait_share']:.2f} over "
                    f"{_WAIT_SHARE_ELEVATED:.2f}")
    if window["psi_avg10"] is not None and window["psi_avg10"] >= _PSI_AVG10_ELEVATED:
        high.append(f"PSI some avg10 {window['psi_avg10']:.2f}% at or over "
                    f"{_PSI_AVG10_ELEVATED:.0f}%")
    if window["psi_share"] is not None and window["psi_share"] > _PSI_SHARE_ELEVATED:
        high.append(f"PSI some {_pct(window['psi_share'])} of the window over "
                    f"{_PSI_SHARE_ELEVATED * 100:.0f}%")
    perturbation = window.get("perturbation_us")
    if perturbation is not None and perturbation > _PERTURBATION_ELEVATED_US:
        high.append(f"the tracer's own perturbation {perturbation} us over "
                    f"{_PERTURBATION_ELEVATED_US} us (the seat's scheduling "
                    "as the tracer itself felt it)")
    return high


def witness(window: dict) -> tuple[str, str]:
    """(state, text) for one window: ELEVATED when any source reads above
    its threshold (the text names the source), ABSENT when no source
    read at all, CALM otherwise — the text carries every reading either
    way (the provenance lane)."""
    high = sources_above(window)
    text = describe(window)
    if high:
        return ELEVATED, "the load named: " + "; ".join(high) + " — " + text
    readable = [s for s in ("steal_share", "wait_share", "psi_share")
                if window[s] is not None]
    if window.get("perturbation_us") is not None:
        readable.append("perturbation_us")
    if not readable:
        return ABSENT, "no source read — " + text
    return CALM, text


# ── The arbiter (pure: the trail in, the verdict out) ────────────────────


@dataclass
class Reading:
    """One banded quantity's median in one window, with the window's
    witness state and text."""

    median: int
    top: int
    count: int
    in_band: bool
    state: str
    witness: str


def arbitrate(trail: list[Reading], what: str, pin: int, band: int) -> tuple[str, str]:
    """The non-widening arbiter over one quantity's window trail.

    Returns ("pass"|"fail"|"pending", the row's text). The first reading
    decides the lane: in band is the ordinary pass (the caller judges it
    before any trail forms); out of band with a calm or absent witness
    is the regression shape, red, never re-sampled; out of band with an
    elevated witness is a seat-load finding — the trail continues under
    the gate. A later window judges ONLY when its witness is calm: in
    band passes WITH the finding, out of band fails as the regression
    shape. A gated or exhausted trail leaves the red standing with the
    trail named.
    """
    first = trail[0]
    lo, hi = pin - band, pin + band
    head = (f"the {what} median reads {first.median} us (max {first.top} us "
            f"over {first.count} records) against the pin {pin} us "
            f"(band {lo}..{hi})")
    if first.in_band:
        return "pass", head + " — published every push on this leg"
    if first.state == CALM:
        return "fail", (
            head + f" — the seat-load witness CALM ({first.witness}): the "
            "regression shape, never re-sampled"
        )
    if first.state == ABSENT:
        return "fail", (
            head + f" — the seat-load witness could not read ({first.witness}): "
            "no witness, no re-sample; the red stands"
        )
    # The seat-load finding: the first window rode a load. The trail
    # stands pending until a calm later window judges; only a calm
    # later window judges.
    if len(trail) == 1:
        return "pending", (
            head + f" — a seat-load finding: the first window read "
            f"{first.median} us under an elevated witness ({first.witness})"
        )
    gated = []
    for reading in trail[1:]:
        if reading.state != CALM:
            gated.append(f"{reading.median} us under {reading.state} witness")
            continue
        later = (f"a calm re-sample read {reading.median} us (max "
                 f"{reading.top} us over {reading.count} records)")
        if reading.in_band:
            return "pass", (
                head + f" — a SEAT-LOAD FINDING, published: the first window "
                f"read {first.median} us under an elevated witness "
                f"({first.witness}); {later} in band ({reading.witness}); "
                "the finding rides in the row, never a silent green"
                + (f"; gated before it: {'; '.join(gated)}" if gated else "")
            )
        return "fail", (
            head + f" — the first window read {first.median} us under an "
            f"elevated witness ({first.witness}); {later}, OUT of band "
            f"({reading.witness}): the regression shape stands"
            + (f"; gated before it: {'; '.join(gated)}" if gated else "")
        )
    return "fail", (
        head + f" — a seat-load finding: the first window read "
        f"{first.median} us under an elevated witness ({first.witness}); "
        f"the seat never calmed inside the bound — the trail reads "
        + (", ".join(gated) if gated else "no further window")
        + " — the row is red under load, the finding published; the human "
        "re-run remains the arbiter for a seat that never calms"
    )
