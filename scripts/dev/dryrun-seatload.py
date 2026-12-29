#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The seat-load witness and its arbiter's local dry-run (night-frontier-Z16,
move 1).

The discipline every supermassive battery rides: before the push, the
pure half proves itself against synthetic fixtures, and every negative
control FAILS as designed. The controls here are the arbiter's own
honesty — a law that decides between a code drift and a seat's load
must itself be caught red when it would decide wrong:

  - the parsers over synthetic proc files: the calm and the loaded
    PSI text, the summed steal column, the two-field schedstat, the
    PPid — and the malformed shapes each refused by name;
  - the load arithmetic to the digit: a jiffy of steal on a two-cpu
    seat over ten seconds, the wait share, the PSI share;
  - the witness: calm, each source alone elevated (the source named),
    all absent, some absent (the rest judge);
  - the arbiter's whole decision table over synthetic trails: a
    first-reading pass, a calm red that never re-samples, an absent
    witness that never opens the gate, a calm in-band re-sample that
    passes WITH the finding, a gated re-sample named in the row, a
    calm out-of-band re-sample that fails, a seat that never calms;
  - the non-widening law itself: the band decides to the microsecond
    (pin + band passes, one past it fails) and no verdict the arbiter
    emits ever reads a band but the pin's own;
  - the battery's OWN loop (sm_latency._windows) over a scripted seat:
    stubs hand it windows of canned samples and witness readings, and
    the REAL ledger rows are checked — the calm seat runs one window,
    a calm red never re-samples, an elevated red re-samples until a
    calm window judges, a seat that never calms leaves the red standing
    with its trail after exactly the bounded windows.
"""

from __future__ import annotations

import os
import sys
import tempfile

sys.dont_write_bytecode = True
_HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(_HERE, "..", "supermassive"))
sys.path.insert(0, os.path.join(_HERE, "..", "..", "scripts", "proof"))

import sm_latency  # noqa: E402
import sm_seatload  # noqa: E402
from sm_report import Ledger  # noqa: E402

FAILURES = 0


CHECKS = 0


def check(name: str, ok: bool, detail: str = "") -> None:
    global FAILURES, CHECKS
    CHECKS += 1
    mark = "PASS" if ok else "FAIL"
    print(f"[{mark}] {name}" + (f" — {detail}" if detail else ""))
    if not ok:
        FAILURES += 1


# ── The parsers ─────────────────────────────────────────────────────────

PSI_CALM = "some avg10=0.00 avg60=0.12 avg300=0.05 total=123456789\n" \
           "full avg10=0.00 avg60=0.00 avg300=0.00 total=456789\n"
PSI_LOADED = "some avg10=4.25 avg60=3.10 avg300=1.05 total=987654321\n" \
             "full avg10=0.80 avg60=0.20 avg300=0.02 total=12345678\n"
STAT_TWO_CPU = (
    "cpu  1000 0 500 9000 20 0 10 25 0 0\n"
    "cpu0 500 0 250 4500 10 0 5 10 0 0\n"
    "cpu1 500 0 250 4500 10 0 5 15 0 0\n"
    "intr 0\n"
)


def parser_controls() -> None:
    parsed, why = sm_seatload.parse_pressure(PSI_CALM)
    check("PSI calm parses",
          parsed == {"some_avg10": 0.0, "some_total_us": 123456789,
                     "full_total_us": 456789}, f"{parsed} {why}")
    parsed, why = sm_seatload.parse_pressure(PSI_LOADED)
    check("PSI loaded parses avg10 and totals",
          parsed is not None and parsed["some_avg10"] == 4.25
          and parsed["some_total_us"] == 987654321
          and parsed["full_total_us"] == 12345678, f"{parsed}")
    parsed, why = sm_seatload.parse_pressure("full avg10=0.00 total=1\n")
    check("PSI without a some line is refused by name",
          parsed is None and "some" in why, why)
    parsed, why = sm_seatload.parse_pressure("some avg10=abc total=1\n")
    check("PSI malformed is refused by name", parsed is None, why)

    steal, why = sm_seatload.parse_steal(STAT_TWO_CPU)
    check("steal reads the aggregate line once (never the per-cpu rows twice)",
          steal == 25 and "aggregate" in why, f"{steal} — {why}")
    steal, why = sm_seatload.parse_steal("intr 0\n")
    check("steal without a cpu line is refused by name",
          steal is None and "cpu line" in why, why)
    steal, why = sm_seatload.parse_steal("cpu 1 2 3 4 5 6 7 8\n")
    check("steal over one aggregate line reads its own column", steal == 8, f"{steal}")
    steal, why = sm_seatload.parse_steal("cpu0 1 2 3 4 5 6 7 10\ncpu1 1 2 3 4 5 6 7 15\n")
    check("steal without an aggregate sums the rows once",
          steal == 25 and "2 cpu row(s)" in why, f"{steal} — {why}")
    steal, why = sm_seatload.parse_steal(
        "cpu  1 2 3 4 5 6 7 25 0\ncpu0 1 2 3 4 5 6 7 10\ncpu1 1 2 3 4 5 6 7 15\n")
    check("the dry-run's own catch: aggregate AND rows — the aggregate alone, 25 never 50",
          steal == 25, f"{steal}")

    stat, why = sm_seatload.parse_schedstat("123456789 45678 100\n")
    check("schedstat reads run then wait",
          stat == (123456789, 45678), f"{stat} {why}")
    stat, why = sm_seatload.parse_schedstat("run-time wait-time\n")
    check("schedstat non-numeric is refused by name", stat is None, why)
    stat, why = sm_seatload.parse_schedstat("1000\n")
    check("schedstat one field is refused by name", stat is None, why)

    ppid, why = sm_seatload.parse_ppid("Name:\tstrace\nPPid:\t4242\nUid:\t0\t0\n")
    check("PPid parses", ppid == 4242, f"{ppid} {why}")
    ppid, why = sm_seatload.parse_ppid("Name:\tstrace\n")
    check("PPid missing is refused by name", ppid is None, why)


# ── The load arithmetic ─────────────────────────────────────────────────


def _sample(wall_ns: int, psi_total_us: int, psi_avg10: float,
            steal_j: int, run_ns: int, wait_ns: int) -> sm_seatload.SeatSample:
    return sm_seatload.SeatSample(
        wall_ns=wall_ns,
        psi={"some_avg10": psi_avg10, "some_total_us": psi_total_us,
             "full_total_us": 0},
        steal_j=steal_j, cpus=2, run_ns=run_ns, wait_ns=wait_ns,
    )


def arithmetic_controls() -> None:
    before = _sample(0, 1_000_000, 0.0, 1000, 40_000_000, 60_000_000)
    after = _sample(10_000_000_000, 1_200_000, 0.3, 1001, 50_000_000, 120_000_000)
    window = sm_seatload.load(before, after, hz=100)
    # one jiffy = 10 ms of steal over a 10 s window on a 2-cpu budget
    check("steal share: a jiffy on a two-cpu seat over ten seconds",
          abs(window["steal_share"] - 0.0005) < 1e-12 and window["steal_ms"] == 10.0,
          f"{window['steal_share']} {window['steal_ms']}")
    # 60 ms waited against 10 ms run
    check("wait share: waited more than ran",
          abs(window["wait_share"] - 60 / 70) < 1e-12, f"{window['wait_share']}")
    # 200 ms of PSI over a 10 s window
    check("PSI share over the window",
          abs(window["psi_share"] - 0.02) < 1e-12, f"{window['psi_share']}")
    check("PSI avg10 reads the window's worst sample",
          window["psi_avg10"] == 0.3, f"{window['psi_avg10']}")
    check("the window names its length", abs(window["wall_s"] - 10.0) < 1e-9)
    check("no source absent on this seat", window["absent"] == [], str(window["absent"]))
    check("the kernel books carry no instrument reading until the window joins it",
          window["perturbation_us"] is None
          and "tracer's own perturbation absent" in sm_seatload.describe(window),
          str(window.get("perturbation_us")))

    # the absent sources ride as None, never as a zero
    bare_b = sm_seatload.SeatSample(wall_ns=0)
    bare_a = sm_seatload.SeatSample(wall_ns=1_000_000_000)
    window = sm_seatload.load(bare_b, bare_a, hz=100)
    check("an unread seat reads absent, not zero",
          window["steal_share"] is None and window["wait_share"] is None
          and window["psi_share"] is None, str(window))
    state, text = sm_seatload.witness(window)
    check("a seat with no readable source is ABSENT, never calm",
          state == sm_seatload.ABSENT and "no source read" in text, text)

    # a wrapped counter (a reader's glitch) never reads as negative load
    b = _sample(0, 1_000_000, 0.0, 1000, 40_000_000, 60_000_000)
    a = _sample(10_000_000_000, 900_000, 0.0, 999, 39_000_000, 59_000_000)
    window = sm_seatload.load(b, a, hz=100)
    check("a counter stepping backwards reads a negative share, named by the text",
          window["steal_share"] < 0, f"{sm_seatload.describe(window)}")


# ── The witness ──────────────────────────────────────────────────────────


def witness_controls() -> None:
    base = dict(wall_s=10.0, cpus=2, steal_share=0.001, steal_ms=20.0,
                wait_share=0.3, wait_ns=30_000_000, run_ns=70_000_000,
                psi_avg10=0.2, psi_share=0.001, absent=[])
    state, text = sm_seatload.witness(dict(base))
    check("the calm seat reads CALM with every reading named",
          state == sm_seatload.CALM and "steal 0.10%" in text
          and "runqueue wait share 0.30" in text and "PSI cpu some avg10 0.20%" in text,
          text)

    loaded = dict(base, steal_share=0.05)
    state, text = sm_seatload.witness(loaded)
    check("steal alone names the load",
          state == sm_seatload.ELEVATED and "steal 5.00% over 2%" in text, text)
    loaded = dict(base, wait_share=0.6)
    state, text = sm_seatload.witness(loaded)
    check("the runqueue wait alone names the load",
          state == sm_seatload.ELEVATED and "wait share 0.60 over 0.50" in text, text)
    loaded = dict(base, psi_avg10=1.0)
    state, text = sm_seatload.witness(loaded)
    check("PSI's avg10 at its threshold names the load",
          state == sm_seatload.ELEVATED and "avg10 1.00%" in text, text)
    loaded = dict(base, psi_share=0.02)
    state, text = sm_seatload.witness(loaded)
    check("PSI's window share alone names the load",
          state == sm_seatload.ELEVATED and "PSI some 2.00% of the window" in text, text)

    partial = dict(base, psi_avg10=None, psi_share=None,
                   absent=["PSI: /proc/pressure/cpu does not read"])
    state, text = sm_seatload.witness(partial)
    check("an absent source never reads as calm by itself; the rest judge",
          state == sm_seatload.CALM and "PSI cpu some avg10 absent" in text
          and "absent: PSI:" in text, text)
    partial = dict(base, psi_avg10=None, psi_share=None, steal_share=None,
                   wait_share=0.9, absent=["PSI: absent", "steal: absent"])
    state, text = sm_seatload.witness(partial)
    check("one readable source over its line is still a load",
          state == sm_seatload.ELEVATED, text)

    # The instrument's own reading: the medians in, the perturbation
    # out; a missing median is absent, never zero.
    check("the instrument reads the straced press against the untraced one",
          sm_seatload.instrument(948, 198) == {"perturbation_us": 750}
          and sm_seatload.instrument(419, 200) == {"perturbation_us": 219},
          str(sm_seatload.instrument(948, 198)))
    check("a missing median reads absent, never a zero",
          sm_seatload.instrument(None, 200) == {"perturbation_us": None}
          and sm_seatload.instrument(700, None) == {"perturbation_us": None},
          "the instrument invented a reading")

    # the first live reading's shape: every kernel book calm (inside the
    # green seats' own range), the instrument alone elevated.
    red_seat = dict(base, steal_share=0.0003, wait_share=0.003, psi_avg10=0.0038,
                    perturbation_us=750)
    state, text = sm_seatload.witness(red_seat)
    check("the 6.6 seat's shape: calm books, the instrument alone names the load",
          state == sm_seatload.ELEVATED
          and "the tracer's own perturbation 750 us over 600 us" in text
          and "steal 0.03%" in text, text)
    green_seat = dict(base, perturbation_us=488)
    state, text = sm_seatload.witness(green_seat)
    check("the green seats' own range (219..488 us) reads calm",
          state == sm_seatload.CALM and "the tracer's own perturbation 488 us" in text,
          text)
    edge = dict(base, perturbation_us=600)
    state, _ = sm_seatload.witness(edge)
    check("the threshold itself is not over the line",
          state == sm_seatload.CALM, "600 us read as a load")
    bare = dict(base, steal_share=None, steal_ms=None, wait_share=None,
                psi_avg10=None, psi_share=None, perturbation_us=400,
                absent=["PSI: absent", "steal: absent", "schedstat: absent"])
    state, text = sm_seatload.witness(bare)
    check("the instrument alone is a readable source (never ABSENT while it reads)",
          state == sm_seatload.CALM and "perturbation 400 us" in text, text)


# ── The sample over synthetic files ─────────────────────────────────────


def sample_controls() -> None:
    with tempfile.TemporaryDirectory() as tmp:
        psi = os.path.join(tmp, "pressure")
        stat = os.path.join(tmp, "stat")
        with open(psi, "w", encoding="utf-8") as fh:
            fh.write(PSI_LOADED)
        with open(stat, "w", encoding="utf-8") as fh:
            fh.write(STAT_TWO_CPU)
        sched_fmt = os.path.join(tmp, "sched-{pid}.txt")
        status_fmt = os.path.join(tmp, "status-{pid}.txt")
        with open(sched_fmt.format(pid=10), "w", encoding="utf-8") as fh:
            fh.write("1000000 250000 9\n")        # the tracee
        with open(sched_fmt.format(pid=20), "w", encoding="utf-8") as fh:
            fh.write("3000000 750000 21\n")       # the tracer
        with open(status_fmt.format(pid=10), "w", encoding="utf-8") as fh:
            fh.write("Name:\tzenictra\nPPid:\t20\n")
        old_sched, old_status = sm_seatload._SCHEDSTAT_FMT, sm_seatload._STATUS_FMT
        sm_seatload._SCHEDSTAT_FMT, sm_seatload._STATUS_FMT = sched_fmt, status_fmt
        try:
            got = sm_seatload.sample(10, psi_path=psi, stat_path=stat)
            check("the sample reads PSI, steal, the cpus and the pair's schedstat",
                  got.psi is not None and got.psi["some_avg10"] == 4.25
                  and got.steal_j == 25 and got.cpus == 2
                  and got.run_ns == 4_000_000 and got.wait_ns == 1_000_000
                  and got.absent == [],
                  f"psi={got.psi} steal={got.steal_j} run={got.run_ns} "
                  f"wait={got.wait_ns} absent={got.absent}")
            with open(status_fmt.format(pid=10), "w", encoding="utf-8") as fh:
                fh.write("Name:\tzenictra\n")     # no PPid: the tracer is lost
            got = sm_seatload.sample(10, psi_path=psi, stat_path=stat)
            check("a lost tracer pid is named; the tracee alone reads",
                  got.run_ns == 1_000_000 and got.wait_ns == 250_000
                  and any("tracer pid" in a for a in got.absent), str(got.absent))
            got = sm_seatload.sample(99, psi_path=psi, stat_path=stat)
            check("a pid without schedstat is named absent, never zero",
                  got.run_ns is None and got.wait_ns is None
                  and any("schedstat" in a for a in got.absent), str(got.absent))
            got = sm_seatload.sample(10, psi_path=os.path.join(tmp, "no-psi"),
                                     stat_path=os.path.join(tmp, "no-stat"))
            check("missing PSI and stat files are named absent (the pair's pid too)",
                  got.psi is None and got.steal_j is None
                  and len(got.absent) == 3, str(got.absent))
        finally:
            sm_seatload._SCHEDSTAT_FMT, sm_seatload._STATUS_FMT = old_sched, old_status


# ── The arbiter's decision table ─────────────────────────────────────────

PIN, BAND = 25, 12


def reading(median: int, state: str, text: str = "w") -> sm_seatload.Reading:
    return sm_seatload.Reading(median, median + 40, 9,
                               PIN - BAND <= median <= PIN + BAND, state, text)


def arbiter_controls() -> None:
    calm = sm_seatload.CALM
    elev = sm_seatload.ELEVATED
    absent = sm_seatload.ABSENT

    verdict, text = sm_seatload.arbitrate([reading(25, calm)], "frame write cost", PIN, BAND)
    check("a first reading in band is the ordinary pass",
          verdict == "pass" and "reads 25 us" in text and "band 13..37" in text, text)

    verdict, text = sm_seatload.arbitrate([reading(44, calm)], "frame write cost", PIN, BAND)
    check("a calm red is the regression shape and never re-samples",
          verdict == "fail" and "regression shape, never re-sampled" in text, text)

    verdict, text = sm_seatload.arbitrate([reading(44, elev, "steal 5%")], "frame write cost", PIN, BAND)
    check("an elevated first reading is PENDING — the finding, the gate waiting",
          verdict == "pending" and "a seat-load finding: the first window read 44 us"
          and "steal 5%" in text, text)

    verdict, text = sm_seatload.arbitrate([reading(44, absent)], "frame write cost", PIN, BAND)
    check("an absent witness never opens the gate",
          verdict == "fail" and "no witness, no re-sample" in text, text)

    verdict, text = sm_seatload.arbitrate(
        [reading(44, elev, "the load named: steal 5%"), reading(29, calm, "calm text")],
        "frame write cost", PIN, BAND)
    check("a calm in-band re-sample passes WITH the finding",
          verdict == "pass" and "SEAT-LOAD FINDING" in text and "first window read 44 us"
          and "steal 5%" in text and "a calm re-sample read 29 us" in text
          and "never a silent green" in text, text)

    verdict, text = sm_seatload.arbitrate(
        [reading(44, elev), reading(51, elev), reading(30, calm)],
        "frame write cost", PIN, BAND)
    check("a gated re-sample is named in the passing row",
          verdict == "pass" and "gated before it: 51 us under elevated witness" in text, text)

    verdict, text = sm_seatload.arbitrate(
        [reading(44, elev), reading(39, calm)],
        "frame write cost", PIN, BAND)
    check("a calm OUT-of-band re-sample fails as the regression shape",
          verdict == "fail" and "OUT of band" in text and "regression shape stands" in text,
          text)

    verdict, text = sm_seatload.arbitrate(
        [reading(44, elev), reading(52, elev), reading(61, elev)],
        "frame write cost", PIN, BAND)
    check("a seat that never calms leaves the red standing with its trail",
          verdict == "fail" and "never calmed inside the bound" in text
          and "52 us under elevated witness" in text and "61 us under elevated witness" in text
          and "human re-run remains the arbiter" in text, text)

    verdict, text = sm_seatload.arbitrate(
        [reading(44, elev), reading(30, absent)],
        "frame write cost", PIN, BAND)
    check("an absent witness on the re-sample keeps the gate shut (no calm, no judge)",
          verdict == "fail" and "never calmed" in text and "30 us under absent witness" in text,
          text)

    # The non-widening law: the band decides to the microsecond.
    verdict, _ = sm_seatload.arbitrate([reading(PIN + BAND, calm)], "frame write cost", PIN, BAND)
    check("the band's top edge passes", verdict == "pass")
    verdict, text = sm_seatload.arbitrate(
        [reading(PIN + BAND + 1, calm)], "frame write cost", PIN, BAND)
    check("one microsecond past the band is red — the band never widens",
          verdict == "fail" and "regression shape" in text, text)
    verdict, _ = sm_seatload.arbitrate([reading(PIN - BAND, calm)], "frame write cost", PIN, BAND)
    check("the band's floor edge passes", verdict == "pass")
    verdict, text = sm_seatload.arbitrate(
        [reading(44, elev), reading(PIN + BAND + 1, calm)], "frame write cost", PIN, BAND)
    check("a calm re-sample past the band is refused too — the gate never widens",
          verdict == "fail" and "OUT of band" in text, text)


# ── The battery's own loop over a scripted seat ──────────────────────────


class _Rec:
    def __init__(self, i: int) -> None:
        self.letter = "qwert"[i % 5]
        self.t_key = 1_000_000 + i * 1_000
        self.t_frame = self.t_key + 200
        self.t_keyup = self.t_key + 500
        self.t_lift = self.t_keyup + 200
        self.off_press = 0
        self.off_collect = 0

    @property
    def local_drift(self) -> int:
        return 1


def _run_loop(script: list[tuple[dict | None, dict]]) -> tuple[Ledger, int]:
    """sm_latency._windows over a scripted seat: each entry hands one
    straced window its witness window (or None) and its samples. The
    untraced window, the spawn, the ladder and the trace are stubbed;
    the loop, the judges, the arbiter and the ledger are the real ones."""
    calls: dict = {"windows": 0, "samples": {}}
    script_iter = iter(script)

    def fake_straced_window(led, binary, user, seat_env, strace, kb_node, injector):
        calls["windows"] += 1
        try:
            window, calls["samples"] = next(script_iter)
        except StopIteration:
            window, calls["samples"] = script[-1]
        return [_Rec(i) for i in range(9)], window

    def fake_decompose(led, srecords, facts):
        canned = calls["samples"]
        return {
            "wake slice": [150] * 9, "decision slice": [400] * 9,
            "frame write cost": [canned["write"]] * 9,
            "deliver slice": [canned["deliver"]] * 9,
            "closure": [1] * 9,
            # the untraced press median of this loop reads 200 (the
            # Window A stub): the canned straced press IS the instrument
            "straced press": [canned.get("straced", 700)] * 9,
        }

    saved = {
        name: getattr(sm_latency, name)
        for name in ("_straced_window", "_decompose", "_spawn_player",
                     "_find_node", "_UsReader", "_run_ladder", "_domain_rows",
                     "_seat_rows", "_drain_player", "_read_dropped",
                     "_parse_trace", "_fd_device_name", "_major_minor")
    }

    class _Reader:
        def __init__(self, _node: str) -> None:
            self.fd = 0

        def close(self) -> None:
            return None

    # the same kernel line on every seat the controls judge through
    sm_latency._major_minor = lambda release: "6.8"
    sm_latency._straced_window = fake_straced_window
    sm_latency._decompose = fake_decompose
    sm_latency._spawn_player = lambda *a, **k: (object(), None)
    sm_latency._find_node = lambda *a, **k: "/dev/input/event9"
    sm_latency._UsReader = _Reader
    sm_latency._run_ladder = lambda *a, **k: [_Rec(i) for i in range(12)]
    sm_latency._domain_rows = lambda *a, **k: None
    sm_latency._seat_rows = lambda *a, **k: None
    sm_latency._drain_player = lambda *a, **k: None
    sm_latency._read_dropped = lambda *a, **k: (0, "")
    sm_latency._fd_device_name = lambda *a, **k: "zenictra-proof-injector"
    sm_latency._parse_trace = lambda *a, **k: (
        {"polls": [(1, 1)] * 12, "down_writes": [
            {"ts": 10 + i * 1_000, "dur": 20} for i in range(12)]}, "")
    try:
        led = Ledger("dryrun: the seat-load arbiter's loop")
        sm_latency._windows(led, "zenictra", "root", [], object(), "strace",
                            "/dev/input/event9", (0, ""))
        return led, calls["windows"]
    finally:
        for name, value in saved.items():
            setattr(sm_latency, name, value)


_OLDS = {}


def _kinds(led: Ledger, name: str) -> list[str]:
    return [kind for kind, row, _ in led.rows if row == name]


CALM_WINDOW = dict(wall_s=15.0, cpus=2, steal_share=0.001, steal_ms=30.0,
                   wait_share=0.3, wait_ns=30_000_000, run_ns=70_000_000,
                   psi_avg10=0.2, psi_share=0.001, absent=[])
LOAD_WINDOW = dict(CALM_WINDOW, steal_share=0.05, steal_ms=1_500.0)
WRITE_ROW = "the frame write cost holds its band on this kernel line"
DELIVER_ROW = "the deliver slice holds its band on this kernel line"


def window_controls() -> None:
    """The REAL _straced_window over stubbed seat calls: the witness is
    sampled around the ladder (the tracee's pid from the control slot),
    the load computed by the real arithmetic, the readings published."""
    saved = {name: getattr(sm_latency, name)
             for name in ("_spawn_player", "_find_node", "_UsReader",
                          "_run_ladder", "_drain_player")}
    saved_slot = sm_latency._read_control_slot
    saved_sample = sm_seatload.sample
    saved_sub = sm_latency.subprocess
    marks: list[str] = []

    class _NoChown:
        """The chown of the trace dir is root's call; the dry-run owns
        its temp dir already."""

        @staticmethod
        def run(*a, **k):
            return None

    def fake_sample(pid, *a, **k):
        marks.append(f"sample:{pid}")
        return CALM_SAMPLES[len(marks) - 1] if len(marks) <= 2 else CALM_SAMPLES[1]

    class _Reader:
        def __init__(self, _node: str) -> None:
            self.fd = 0

        def close(self) -> None:
            marks.append("closed")

    def fake_ladder(led, injector, kb, touch, fast_phase):
        marks.append("ladder")
        return [_Rec(i) for i in range(9)]

    sm_latency._spawn_player = lambda *a, **k: (object(), None)
    sm_latency._find_node = lambda *a, **k: "/dev/input/event7"
    sm_latency._UsReader = _Reader
    sm_latency._run_ladder = fake_ladder
    sm_latency._drain_player = lambda *a, **k: marks.append("drained")
    sm_latency._read_control_slot = lambda slot: (4242, "")
    sm_seatload.sample = fake_sample
    sm_latency._TRACE_DIR = tempfile.mkdtemp()
    sm_latency._TRACE_PATH = os.path.join(sm_latency._TRACE_DIR, "latency.trace")
    sm_latency.subprocess = _NoChown
    try:
        led = Ledger("dryrun: the straced window")
        with sm_report_step(led):
            records, window = sm_latency._straced_window(
                led, "zenictra", "root", [], "strace", "/dev/input/event7", object())
    finally:
        for name, value in saved.items():
            setattr(sm_latency, name, value)
        sm_latency._read_control_slot = saved_slot
        sm_seatload.sample = saved_sample
        sm_latency.subprocess = saved_sub
    check("the window samples the witness BEFORE and AFTER the ladder, around the tracee",
          records is not None and marks[0] == "sample:4242" and marks[1] == "ladder"
          and marks[-1] == "drained" and marks[2] == "sample:4242", str(marks))
    check("the load is the real arithmetic over the two samples",
          window is not None and abs(window["steal_share"] - 0.0005) < 1e-12
          and abs(window["wait_share"] - 60 / 70) < 1e-12, str(window))
    note = [d for k, r, d in led.rows if r == "the seat-load witness, observed (night-frontier-Z16)"]
    check("the readings publish in the loop, beside the instrument's own — never here",
          not note and window.get("perturbation_us") is None
          and "steal 0.05% of the seat's budget (10 ms)" in sm_seatload.describe(window),
          f"note={note}")


def sm_report_step(led: Ledger):
    import sm_report
    return sm_report.Step(led, "dryrun: the straced window")


def loop_controls() -> None:
    # The loop judges through the REAL pin table; pick a line's own pins.
    line = "6.8"
    pin, band = sm_latency._band_for("frame write cost", line)
    deliver_pin, deliver_band = sm_latency._band_for("deliver slice", line)
    in_band = {"write": pin, "deliver": deliver_pin}
    red = {"write": pin + band + 20, "deliver": deliver_pin}

    led, windows = _run_loop([(CALM_WINDOW, in_band)])
    check("the calm seat runs ONE window and every slice passes",
          windows == 1 and _kinds(led, WRITE_ROW) == ["PASS"]
          and _kinds(led, DELIVER_ROW) == ["PASS"] and led.failures == 0
          and not any("re-sample" in r or "seat-load finding" in r
                      or "gate stays shut" in r for _, r, _ in led.rows),
          f"windows={windows} failures={led.failures} rows={len(led.rows)}")

    led, windows = _run_loop([(CALM_WINDOW, red)])
    check("a calm red is red at once — ONE window, never re-sampled",
          windows == 1 and _kinds(led, WRITE_ROW) == ["FAIL"]
          and "never re-sampled" in [d for k, r, d in led.rows if r == WRITE_ROW][0],
          f"windows={windows}")
    check("a calm red leaves the other in-band slice green",
          _kinds(led, DELIVER_ROW) == ["PASS"], str(led.rows))

    led, windows = _run_loop([(LOAD_WINDOW, red), (CALM_WINDOW, in_band)])
    note = [d for k, r, d in led.rows if "seat-load finding (night-frontier-Z16)" in r]
    check("an elevated red publishes the finding and re-samples; the calm re-sample passes WITH it",
          windows == 2 and _kinds(led, WRITE_ROW) == ["PASS"] and led.failures == 0
          and len(note) == 1 and "re-sampled inside the battery" in note[0],
          f"windows={windows} failures={led.failures} note={note}")
    passing = [d for k, r, d in led.rows if r == WRITE_ROW][0]
    check("the passing row names the first reading, the load and the calm re-sample",
          "SEAT-LOAD FINDING" in passing and f"first window read {red['write']} us" in passing
          and "steal 5.00% over 2%" in passing
          and f"a calm re-sample read {in_band['write']} us" in passing, passing)
    check("the re-sample's readings line is published too",
          any(r == "the day's readings, the re-sample window (night-frontier-Z16)"
              for _, r, _ in led.rows))

    led, windows = _run_loop([(LOAD_WINDOW, red), (LOAD_WINDOW, red),
                              (LOAD_WINDOW, red), (CALM_WINDOW, in_band)])
    check("the bound: at most two re-samples — the fourth window never runs",
          windows == 3 and _kinds(led, WRITE_ROW) == ["FAIL"]
          and "never calmed inside the bound" in [d for k, r, d in led.rows if r == WRITE_ROW][0],
          f"windows={windows}")
    gate = [d for k, r, d in led.rows if r == "the re-sample gate stays shut (night-frontier-Z16)"]
    check("every gated re-sample is published as gated (never silently dropped)",
          len(gate) == 2 and all("do not judge" in g for g in gate), str(gate))

    led, windows = _run_loop([(LOAD_WINDOW, red), (CALM_WINDOW, red)])
    check("a calm re-sample that reads red again stands red as the regression shape",
          windows == 2 and _kinds(led, WRITE_ROW) == ["FAIL"] and led.failures == 1,
          f"windows={windows} failures={led.failures}")

    led, windows = _run_loop([(None, red)])
    check("a window without a witness never re-samples: the red stands, no witness no gate",
          windows == 1 and _kinds(led, WRITE_ROW) == ["FAIL"]
          and "could not read" in [d for k, r, d in led.rows if r == WRITE_ROW][0],
          f"windows={windows}")

    # The instrument source (the first live reading's teacher): the
    # kernel books calm, the straced press 900 us above the untraced one.
    note = [d for k, r, d in led.rows if r == "the seat-load witness, observed (night-frontier-Z16)"]
    led, windows = _run_loop([(CALM_WINDOW, in_band)])
    note = [d for k, r, d in led.rows if r == "the seat-load witness, observed (night-frontier-Z16)"]
    check("the readings NOTE carries the instrument's own reading (500 us: 700 straced against 200)",
          len(note) == 1 and "the tracer's own perturbation 500 us" in note[0]
          and "steal 0.10%" in note[0], str(note))

    # The instrument rides the samples (the loop derives it from the
    # window's own slices, never from a scripted key): the straced
    # press 1100 against the untraced 200 reads 900 us.
    loud = dict(red, straced=1100)
    led, windows = _run_loop([(CALM_WINDOW, loud), (CALM_WINDOW, in_band)])
    finding = [d for k, r, d in led.rows if r == WRITE_ROW][0]
    check("a red under calm books and an elevated instrument re-samples — the 6.6 shape, judged",
          windows == 2 and _kinds(led, WRITE_ROW) == ["PASS"]
          and "SEAT-LOAD FINDING" in finding
          and "the tracer's own perturbation 900 us over 600 us" in finding
          and f"a calm re-sample read {in_band['write']} us" in finding, finding)
    led, windows = _run_loop([(CALM_WINDOW, loud), (CALM_WINDOW, loud),
                              (CALM_WINDOW, loud), (CALM_WINDOW, in_band)])
    exhausted = [d for k, r, d in led.rows if r == WRITE_ROW][0]
    check("a seat whose instrument never calms leaves the red standing, the trail named",
          windows == 3 and _kinds(led, WRITE_ROW) == ["FAIL"]
          and "never calmed inside the bound" in exhausted, exhausted)
    led, windows = _run_loop([(CALM_WINDOW, dict(red, straced=800))])
    check("the instrument at its line is calm — the red is the regression shape",
          windows == 1 and _kinds(led, WRITE_ROW) == ["FAIL"]
          and "never re-sampled" in [d for k, r, d in led.rows if r == WRITE_ROW][0],
          f"windows={windows}")

    # The unpinned slices ride _judge untouched: the wake on every line
    # publishes, never a band.
    led, windows = _run_loop([(LOAD_WINDOW, red), (CALM_WINDOW, in_band)])
    wake = [d for k, r, d in led.rows
            if r == "the wake slice holds its band on this kernel line"]
    check("the published-only slices keep their _judge row (never a band, never an arbiter)",
          len(wake) == 1 and "not pinned on this line" in wake[0], str(wake))


CALM_SAMPLES = (
    _sample(0, 1_000_000, 0.0, 1000, 40_000_000, 60_000_000),
    _sample(10_000_000_000, 1_200_000, 0.3, 1001, 50_000_000, 120_000_000),
)


# ── The population replay (night-cybermaster-2) ──────────────────────────

# Every calm-witness `frame write cost` median the latency ledger
# logged - its three dated tables (the first witness head, the loaded
# morning, the evening table), the individually logged prose
# readings (the 6.8 swing and its three attempts, the 7.4 re-bake,
# the guest-seat swing) and the 92da057 window - keyed by kernel
# line. This is the population the write pin's calibration weighed
# (docs/LATENCY_PHYSICS_LEDGER.md, "The population calibration").
_WRITE_POPULATION: list[tuple[int, str]] = [
    (18, "7.0"), (22, "6.8"), (23, "6.12-rt"), (23, "7.4"), (23, "7.4"),
    (26, "7.4"), (26, "7.4"), (29, "7.0"), (30, "7.0"), (35, "6.8"),
    (36, "7.4"), (37, "7.4"), (38, "6.8"), (38, "7.0"), (38, "7.0"),
    (38, "7.4"), (39, "6.12-rt"), (39, "6.8"), (39, "6.8"), (39, "7.0"),
    (40, "6.8"), (40, "7.0"), (40, "7.4"), (40, "7.4"), (41, "6.12-rt"),
    (42, "6.6"), (42, "6.6"), (42, "6.8"), (42, "6.8"), (43, "7.4"),
    (44, "6.8"), (46, "6.12-rt"), (46, "7.0"), (47, "7.4"), (47, "7.4"),
    (49, "7.0"), (50, "6.12-rt"), (50, "6.6"), (50, "6.8"), (50, "7.0"),
    (50, "7.4"), (51, "6.8"), (51, "6.8"), (51, "7.0"), (52, "6.6"),
    (52, "6.8"), (52, "6.8"), (52, "7.4"), (52, "7.4"), (53, "7.0"),
    (53, "7.0"), (55, "6.8"), (56, "6.12-rt"), (59, "7.0"), (61, "7.4"),
    (63, "6.6"), (63, "6.6"), (64, "6.8"), (66, "6.12-rt"), (66, "6.12-rt"),
]

# The day-one write bands the calibration replaced, so the replay
# pins the CAUSE of the fleet's red day, not only its cure.
_OLD_WRITE_BANDS = {
    "7.0": (25, 12), "6.8": (23, 10), "6.6": (28, 12),
    "6.12-rt": (26, 12), "7.4": (23, 12),
}


def population_replay() -> None:
    """The logged population through the REAL table and the REAL
    arbiter: every logged calm reading inside the calibrated band on
    its own line (and on every line - the pin is pooled); the gross
    regressions red under a calm witness, never re-sampled; the band
    deciding to the microsecond on both edges; and the old bands'
    refusal of the population read back as the flake's cause."""
    calm = sm_seatload.CALM
    calm_text = "steal 0.00% of the seat's budget, PSI cpu some avg10 0.30%"
    lines = sorted(sm_latency._LATENCY_TABLES)
    check("the replay population is the ledger's sixty logged calm readings",
          len(_WRITE_POPULATION) == 60, str(len(_WRITE_POPULATION)))

    bands = {line: sm_latency._band_for("frame write cost", line) for line in lines}
    for line in lines:
        pin, band = bands[line]
        outside = [v for v, read_on in _WRITE_POPULATION
                   if read_on == line and not (pin - band <= v <= pin + band)]
        check(f"every logged calm write reading of line {line} sits inside the "
              f"calibrated band {pin - band}..{pin + band}",
          not outside, f"outside: {outside}")
    pooled = {line: [v for v, _ in _WRITE_POPULATION
                     if not (bands[line][0] - bands[line][1] <= v
                             <= bands[line][0] + bands[line][1])]
              for line in lines}
    check("the pin is pooled - every line's band holds the whole logged population",
          not any(pooled.values()), str({k: v for k, v in pooled.items() if v}))

    # The gross regressions, judged by the real arbiter on the real
    # band: one past the top edge, a doubling of the pin, and the
    # bare-metal host lane's loaded 176 us.
    for line in lines:
        pin, band = bands[line]
        planted = (pin + band + 1, 2 * pin, 176)
        verdicts = [sm_seatload.arbitrate(
            [sm_seatload.Reading(v, v + 60, 9, pin - band <= v <= pin + band,
                                 calm, calm_text)],
            "frame write cost", pin, band) for v in planted]
        check(f"line {line}: a write past {pin + band} us is the regression shape - "
              "red under a calm witness, never re-sampled",
              all(v == "fail" and "regression shape, never re-sampled" in t
                  for v, t in verdicts),
              "; ".join(t for v, t in verdicts if v != "fail"))
        under = pin - band - 1
        verdict, text = sm_seatload.arbitrate(
            [sm_seatload.Reading(under, under, 9, False, calm, calm_text)],
            "frame write cost", pin, band)
        check(f"line {line}: a write under {pin - band} us is the instrument shape - red",
              verdict == "fail", text)
        edges = [sm_seatload.arbitrate(
            [sm_seatload.Reading(v, v, 9, pin - band <= v <= pin + band, calm, calm_text)],
            "frame write cost", pin, band)[0]
            for v in (pin - band, pin + band, pin - band - 1, pin + band + 1)]
        check(f"line {line}: the calibrated band decides to the microsecond on both edges",
              edges == ["pass", "pass", "fail", "fail"], str(edges))

    # The cause, read back: the day-one bands refused most of the
    # population on the lines it was read on.
    refused = [v for v, line in _WRITE_POPULATION
               if not (_OLD_WRITE_BANDS[line][0] - _OLD_WRITE_BANDS[line][1] <= v
                       <= _OLD_WRITE_BANDS[line][0] + _OLD_WRITE_BANDS[line][1])]
    share = len(refused) * 100 // len(_WRITE_POPULATION)
    check("the day-one bands refused the logged population - the red day's cause, pinned",
          share >= 80, f"{len(refused)} of {len(_WRITE_POPULATION)} ({share} percent)")


def main() -> int:
    parser_controls()
    arithmetic_controls()
    witness_controls()
    sample_controls()
    arbiter_controls()
    window_controls()
    loop_controls()
    population_replay()
    print()
    if FAILURES:
        print(f"FAIL: {FAILURES} control(s) red — the arbiter is not honest")
        return 1
    print(f"PASS: all {CHECKS} seat-load controls green")
    return 0


if __name__ == "__main__":
    sys.exit(main())
