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

## Row D — the straight-line body, machine-checked

### The gap

The Z1 budget row claims the tap's fentry body is "a
straight-line body the verifier admits (no loops to walk), so
the per-event work is bounded by a body that cannot walk" —
and proves it by COUNTING: the xlated instruction count (62)
beside the kernel's own measured average. But a count is not
a shape, and the verifier admits bounded loops since v5.3
(the bounded-loop era): a source regression that grew a loop
would still load, still count its instructions, and the
ceiling arithmetic would silently stop being a bound. The
claim "cannot walk" is a property of THIS body, not of eBPF —
and until this row nothing machine-checked it.

### The design

One row, riding the dump text the budget row already holds
(no second program loaded, no tool spawned, no kernel state):

- every explicit control edge (goto/call pc+N) must land
  in-bounds and point FORWARD — a back-edge is a cycle the
  verifier must walk, red;
- the dump's numbering must be dense from 0 and parse to
  exactly the counted length — a desync refuses judgment,
  red;
- at least one exit (95) present, red otherwise;
- nothing orphaned: reachability walks the explicit edges
  plus the REAL fall-throughs — adjacency breaks at exit and
  at the unconditional ja (eBPF's own semantics, not an
  approximation) — so a region no path enters is dead code,
  red.

The healthy note publishes the shape (count, forward edges,
exits) so the ledger between pushes is a one-line diff.

### The controls (dry-run, rootless, run before the push)

`python3 scripts/dev/dryrun-cfg.py` — every healthy case
pinned, every negative control red:

- the healthy conditional-skip shape (the filter's
  letters-only lane: `if r2 != 0x1 goto pc+4` around a helper
  call, final exit) passes and publishes 8 instructions, 1
  forward edge, 1 exit;
- the planted `goto pc-2` back-edge caught RED;
- the planted `goto pc+9` out-of-bounds jump caught RED;
- the exit-first body orphaning its tail caught RED (3
  instructions no path enters);
- the no-exit body caught RED;
- the parse desync (8 parsed against a counted 9) refuses
  judgment RED; the numbering gap (0,1,3) caught RED;
- the parse arithmetic pinned: the header line ignored, the
  index/opcode/text triple exact, the edge regex reading the
  relative offset, and the CFG parse agreeing with the budget
  row's own count regex.

The dry-run's verdict line: `DRY-RUN: PASS (every healthy
case pinned, every control red)`.

### The honest limits

- The row proves the SHAPE of the loaded image this push
  carries; it does not prove the Rust source carries no loop
  (the image is the contract the verifier admits and the
  kernel executes — the right subject).
- The reachability model is exact over eBPF semantics (edges
  plus fall-through, broken at exit and ja); it is not a
  general data-flow proof — it is the no-dead-code,
  no-back-edge, in-bounds, exit-bearing shape the claim
  needs.
- The dump's text form is the stock bpftool's own ("goto
  pc+N" relative); the row refuses judgment (red, named) on
  any dump it cannot parse whole rather than guessing.

### The doc sync (this commit)

docs/INNOVATIONS.md (row D), docs/RULES.md (the honesty-law
row), docs/CREDIBILITY.md (claim 31), CHANGELOG.md (the
[Unreleased] entry), this record's row-D section,
scripts/supermassive/sm_tap.py (the CFG rows and the module
docstring), scripts/dev/dryrun-cfg.py (the controls).
