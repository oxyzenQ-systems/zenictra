# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The clocksource witness battery (night-frontier-Z10 row C).

The metrology row, the instrument that guards the instruments:
every nanosecond pin the estate publishes — the Z6 propagation
chain and its slice decomposition, the Z7 drain floor, the Z9
witness tax — rides the seat's clocksource, and until this row no
instrument named WHICH ruler the seat carried (tsc, hpet,
kvm-clock, ...) or measured that ruler's own floor. A seat that
silently falls back from tsc to hpet or to refined-jiffies keeps
every existing row green while every nanosecond reading changes
meaning — the metrology gap, closed here with three rows:

  - The NAME row: the seat's current clocksource, read from the
    kernel's own sysfs naming, pinned per kernel line as an
    ALLOWED SET — the fleet's honest rulers for that line (a
    runner generation or a guest config may legitimately carry
    more than one). A reading outside the set is RED: the ruler
    changed, and every pin this push published rode it. An empty
    table is the calibration-open day (the Z6 law): the reading
    publishes itself and passes; an unpinned line while the table
    carries others is the forcing row's own red (the Z5 law).
  - The FLOOR row: the ruler's empirical granularity — the
    minimal nonzero successive CLOCK_MONOTONIC delta over a
    bounded sample loop (clock_gettime's CLOCK_MONOTONIC, the
    userspace face of the same timekeeping clocksource the
    kernel's ktime_get stamps ride — the honest proxy, named).
    Published every push; RED above a labeled engineering ceiling
    of 100 us, the coarse-clocksource disaster (refined-jiffies
    territory, where every nanosecond claim on the seat is a
    lie).
  - The OFFERING row (a note, never counted): the environment's
    own available_clocksource menu, observed.

No product line moves, no verb, no flag, no kernel state, no
version bump: two /sys reads and a bounded userspace sample
loop, riding the full lane on every seat — named BEFORE any
measurement it guards (the ruler is named first, then the pins
that ride it).
"""

from __future__ import annotations

import os
import statistics
import sys
import time

sys.dont_write_bytecode = True

from sm_report import Ledger, Step  # noqa: E402
from sm_drift import _major_minor  # noqa: E402

# The kernel's own naming surface: the clocksource subsystem's
# sysfs root (every seat the full lane rides carries it; a seat
# without it is an assembly failure, red by name, never a skip).
_CLOCKSOURCE_SYSFS = "/sys/devices/system/clocksource/clocksource0"

# The pin table, kernel-line-keyed, each entry the ALLOWED SET of
# that line's honest rulers (a set, not one name: the CI fleet's
# runner generations and the guests' configs may legitimately
# carry more than one clocksource for the same kernel line, and
# the row's contract is WHICH rulers may carry the pins, not
# which one name). Day one: the table is EMPTY (the
# calibration-open law) — the first green run's readings are the
# pins, and every future entry must name its own provenance in
# the comment (a measured reading from a green run, never a
# guess). A line whose reading falls outside its set is red the
# push it lands: the ruler changed.
_CLOCKSOURCE_TABLE: dict[str, tuple[str, ...]] = {}

# The floor row's labeled engineering ceiling: the minimal
# nonzero monotonic delta above 100 us names a coarse
# clocksource (refined-jiffies ticks at 1-4 ms; a tsc floor
# reads tens of ns, hpet under 10 us). Stated as an engineering
# ceiling, never a law — the fail line it is.
_GRANULARITY_CEILING_NS = 100_000

# The sample loop's own budget: 200k reads or 0.5 s, whichever
# lands first — bounded on every seat, the leave-no-residue law
# in measurement shape (the loop costs one busy half-second and
# owns nothing after it).
_SAMPLES_CAP = 200_000
_TIME_BUDGET_S = 0.5


def _sample_granularity() -> list[int]:
    """The empirical read-granularity sample: successive nonzero
    CLOCK_MONOTONIC deltas over a bounded tight loop. The zero
    deltas are SKIPPED by design (two reads inside one tick do
    not name the tick; the first read that advances does)."""
    diffs: list[int] = []
    deadline = time.monotonic() + _TIME_BUDGET_S
    last = time.monotonic_ns()
    while len(diffs) < _SAMPLES_CAP and time.monotonic() < deadline:
        now = time.monotonic_ns()
        delta = now - last
        if delta > 0:
            diffs.append(delta)
        last = now
    return diffs


def _granularity_stats(
    diffs: list[int],
) -> tuple[int, int, int] | None:
    """(minimal nonzero delta, median delta, sample count) or
    None when the loop produced nothing — the pure half of the
    floor row, judged separately so the dry-run can pin it."""
    if not diffs:
        return None
    return min(diffs), int(statistics.median(diffs)), len(diffs)


def _judge_name(led: Ledger, name: str, line: str,
                table: dict[str, tuple[str, ...]]) -> None:
    """The name row's judge: the seat's clocksource against the
    line's allowed set. The empty table is the calibration-open
    day (the reading publishes itself and passes); a non-empty
    table without this line is the forcing row's red (the Z5
    law); a reading outside the set is the ruler-change red —
    the row's whole subject."""
    allowed = table.get(line)
    if allowed is None:
        if table:
            led.fail_row(
                "the clocksource table names this kernel line",
                f"kernel line {line} is NOT in the clocksource pin "
                "table while other lines are — pin the line's honest "
                "ruler set from a measured green run with its "
                "provenance in the comment, so a new line cannot "
                "land silently",
            )
            return
        led.pass_row(
            "the seat's clocksource is named and pinned per kernel line",
            f"calibration-open day: the seat carries '{name}' on line "
            f"{line} — the first green reading is the pin, baked with "
            "its provenance; a ruler outside the set is red the push "
            "it lands",
        )
        return
    if name not in allowed:
        led.fail_row(
            "the seat's clocksource is named and pinned per kernel line",
            f"the seat's clocksource is '{name}' and line {line}'s "
            f"allowed set is {allowed} — the RULER CHANGED: every "
            "nanosecond pin this push published rode it, named here "
            "the push it moved",
        )
        return
    led.pass_row(
        "the seat's clocksource is named and pinned per kernel line",
        f"'{name}' inside line {line}'s allowed set {allowed} — the "
        "ruler is named; a clock outside the set is red the push it "
        "lands",
    )


def _judge_granularity(led: Ledger, min_ns: int, med_ns: int,
                       count: int) -> None:
    """The floor row's judge: the minimal nonzero monotonic
    delta published every push, red above the labeled
    engineering ceiling — the coarse-clocksource disaster the
    nanosecond pins must never ride silently."""
    if count <= 0:
        led.fail_row(
            "the clocksource's floor is measured, not assumed",
            "the sample loop produced no nonzero deltas — the "
            "instrument, not the clock, is missing",
        )
        return
    if min_ns > _GRANULARITY_CEILING_NS:
        led.fail_row(
            "the clocksource's floor is measured, not assumed",
            f"the minimal nonzero monotonic delta is {min_ns} ns "
            f"over {count} samples (median {med_ns} ns) — past the "
            f"labeled ceiling of {_GRANULARITY_CEILING_NS} ns: a "
            "coarse clocksource is carrying the seat, and every "
            "nanosecond claim on it is a lie, named here",
        )
        return
    led.pass_row(
        "the clocksource's floor is measured, not assumed",
        f"the minimal nonzero monotonic delta is {min_ns} ns "
        f"(median {med_ns} ns over {count} samples) — the ruler's "
        f"floor, published every push; the fail line is the "
        f"labeled ceiling of {_GRANULARITY_CEILING_NS} ns",
    )


def battery(led: Ledger) -> None:
    """The clocksource witness, one step: the ruler named, its
    floor measured, its menu observed — before any pin that
    rides it."""
    with Step(led, "the clocksource witness (the ruler, named before its pins)"):
        try:
            with open("/proc/sys/kernel/osrelease", encoding="utf-8") as fh:
                release = fh.read().strip()
        except OSError as exc:
            led.fail_row(
                "the clocksource witness reads the kernel's own uname",
                f"/proc/sys/kernel/osrelease does not read: {exc}",
            )
            return
        line = _major_minor(release)
        if line is None:
            led.fail_row(
                "the clocksource witness reads the kernel's own uname",
                f"the osrelease {release!r} does not parse as a "
                "kernel version",
            )
            return

        current = os.path.join(_CLOCKSOURCE_SYSFS, "current_clocksource")
        try:
            with open(current, encoding="utf-8") as fh:
                name = fh.read().strip()
        except OSError as exc:
            led.fail_row(
                "the clocksource sysfs surface reads",
                f"{current}: {exc} — the kernel names its own ruler "
                "there; the instrument, not the clock, is missing",
            )
            return
        if not name:
            led.fail_row(
                "the clocksource sysfs surface reads",
                "current_clocksource is empty — the kernel did not "
                "name its ruler",
            )
            return

        _judge_name(led, name, line, _CLOCKSOURCE_TABLE)

        stats = _granularity_stats(_sample_granularity())
        if stats is None:
            led.fail_row(
                "the clocksource's floor is measured, not assumed",
                "the sample loop produced no nonzero deltas — the "
                "instrument, not the clock, is missing",
            )
        else:
            _judge_granularity(led, *stats)

        available = os.path.join(_CLOCKSOURCE_SYSFS, "available_clocksource")
        try:
            with open(available, encoding="utf-8") as fh:
                offering = fh.read().strip()
            led.info(
                "the seat's clocksource menu (observed, never counted)",
                f"available: {offering}",
            )
        except OSError:
            led.info(
                "the seat's clocksource menu (observed, never counted)",
                "available_clocksource does not read — named, not "
                "red (the menu is provenance, not contract)",
            )
