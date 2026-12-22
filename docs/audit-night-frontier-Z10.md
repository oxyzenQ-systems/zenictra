<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# audit — night-frontier-Z10 (2026-12-22)

The owner approved the Z10 shortlist from the depth
consultation (chat session, 2026-12-22): four rows, each
deepening what exists, no new CLI surface, no version bump.
This record carries each row as it lands. Row C first (the
cheapest, the most metrological); rows D, A, and B follow in
their own commits, each with its own doc sync.

## Row C — the clocksource witness

### The gap

Every nanosecond pin the estate publishes — the Z6 propagation
chain, the Z6 slice decomposition, the Z7 drain floor, the Z9
witness tax — rides the seat's clocksource. The Z6 domain
witness proves the input core's stamps ride the monotonic
clock; no instrument names WHICH clocksource carries the seat
(tsc, hpet, kvm-clock, ...) or measures that ruler's own
floor. A seat that silently falls back to hpet or to
refined-jiffies keeps every row green while every nanosecond
reading changes meaning: the metrology gap, the one class of
drift no battery watched.

### The design

Three rows, two /sys reads and a bounded userspace sample
loop, no product line moved:

- the NAME row: current_clocksource pinned per kernel line as
  an allowed set (a set, not one name — the fleet's runner
  generations may legitimately carry more than one ruler for
  the same line); a reading outside the set is red the push it
  lands; the table ships calibration-open; an unpinned line
  while others are pinned is the forcing row's red (the Z5
  law, so a new kernel line cannot land silently);
- the FLOOR row: the minimal nonzero successive
  CLOCK_MONOTONIC delta over 200k reads or 0.5 s (the zero
  deltas skipped by design), red above a labeled 100 us
  ceiling — the refined-jiffies disaster;
- the OFFERING row: available_clocksource as an observed note,
  never counted.

The battery is called in the full lane BEFORE any measurement
it guards — the ruler is named first, then the pins that ride
it. The keying is the drift battery's own `_major_minor`
(borrowed whole, one source of truth; the RT-line keying
question belongs to row B, where the RT leg lands).

### The controls (dry-run, rootless, run before the push)

`python3 scripts/dev/dryrun-clocksource.py` — every healthy
case pinned, every negative control red:

- the name judge: the empty table publishes and passes
  (calibration-open day); a pinned set admits its member; a
  fleet set of two admits both honest members; a changed ruler
  (tsc-pinned, hpet reads) is caught RED; an unpinned line is
  the forcing row's red; a coarse ruler (refined-jiffies) is
  refused through the module's own table (the swap-and-restore
  control);
- the floor judge: a tsc-shaped floor (41 ns) passes and
  publishes; an hpet-shaped floor (2.5 us) passes under the
  ceiling — the ceiling owns the disaster, the name row owns
  hpet's honesty; a refined-jiffies floor (3.9 ms) is caught
  RED; an empty sample is the instrument's own red;
- the stats arithmetic (min, median, count) exact over a
  planted series; the line parse pinned to the fleet's real
  shapes (6.6.162, 6.8.0-155-generic, 7.0.0-1018-aws,
  6.1.0-50-amd64, and the garbage refusal);
- the sampler run live on the authoring host: 200k samples,
  minimal nonzero delta 238 ns, median 271 ns — a healthy
  clock, the instrument proven nonempty where it runs.

The dry-run's verdict line: `DRY-RUN: PASS (every healthy case
pinned, every control red)`.

### The honest limits

- The floor row measures the userspace face
  (clock_gettime) of the timekeeping clocksource, not the
  kernel's own ktime_get call path — the honest proxy, named
  in the battery and the ledger.
- No cross-CPU counter skew is pinned: a single-threaded
  sample loop names one CPU's view.
- The clocksource's speed is not judged (hpet is an honest
  ruler); only the name row's membership and the ceiling's
  disaster line bite.
- The pin table is calibration-open on landing: the first
  green full-lane run's readings are the pins, baked with
  their provenance in the same shape every Z-table before it
  used (Z5/Z6/Z7's own day-one discipline).

### The doc sync (this commit)

docs/INNOVATIONS.md (row C under Landed), docs/RULES.md (the
honesty-law row), docs/CREDIBILITY.md (claim row 30),
CHANGELOG.md (the [Unreleased] entry),
docs/CLOCKSOURCE_LEDGER.md (the living ledger), this record,
scripts/supermassive/sm_clocksource.py (the battery),
scripts/supermassive/supermassive-test.py (the full-lane call,
before any measurement it guards),
scripts/dev/dryrun-clocksource.py (the controls).
