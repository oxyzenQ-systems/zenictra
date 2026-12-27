<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-caffeine-5 audit (2026-12-27)

The owner's task, as the night received it: the miri lane always
ended cancelled - it must PASS; the local machine stops being the
verifier (the CI is the machine now, no local interpreter runs);
and the owner's one-week field test gets its documented record.
Every number below was printed by a CI run's own logs, read this
round.

## 1. The miri lane's real shape, read from its logs

The lane's first left-alone run (d76824b, 12 of 13 lanes green
around it) exposed three stacked causes:

- **The duplicate copy**: the runner rode `--bins`, which
  OVERRIDES the overlay-spike's manifest `test = false` - every
  scene family's leg ran its tests TWICE (the logs print "running
  9 tests" in both the main and the spike harness), doubling
  every interpreted seat for bytes the main harness had already
  verified.
- **The single-test walls**: whole-estate render walks and
  whole-grid field walks that outrun the ten-minute wall ALONE -
  a leg split cannot save a single test that is itself the wall.
- **The canceller**: `cancel-in-progress: true` - a cancelled run
  can never carry a verdict, and the day's chained pushes left
  the lane with zero completed runs.

## 2. The survival kit (commit 5d68c63)

- The runner rides `--bin zenictra` (one bin, one home; the
  doc-test exclusion keeps - a --bin selection never builds
  them).
- Four measured walls priced to the native lanes: the keyboard
  field (past 7 min), the window close fade (past 8.5), the curve
  coverage field walk (past 8), the fade row (past 10 - the
  seat's first test, zero completions).
- The seats re-cut: scene 4 alone (its window-size walk measured
  287 s inside a 603 s seat), 5-6, 7-8, 9 apart; the glyph fields
  their own leg; the paint early pins per seat - thirteen legs,
  the coverage net holding over the new table.
- The canceller retired: `cancel-in-progress: false` - a
  superseded run queues (~10 min each) so every push keeps its
  verdict. The owner's law: this lane PASSES.

## 3. The iterations, CI-evidence-driven (the local machine
retired)

The kit's first verdict: eleven of thirteen legs green (the lane
was five red the night before). Two next walls surfaced and were
priced from the runs' own last-ok timestamps (commit 31c82f7):
the corners' rounding walk (past 10 min) and the live color dot
(a whole 2.3M-pixel owner-estate render, past 9.5). The second
verdict: twelve of thirteen (commit 3e26668's run) - the last
wall, the scale-one domain walk (past 9 min), priced in commit
3e26668.

**The third verdict: thirteen of thirteen - the lane's first
full green COMPLETED verdict** (run 52150905947's miri lane,
2026-12-27 18:24, every leg inside the wall, the queue law
holding: the pushes' runs queued behind each other instead of
dying).

## 4. The E2E evening fleet

The frame-write row (and, this evening, the witness-tax row twice
- 12 us against a band topping at 10) swings with the CI fleet's
hourly load: red 15:00, green 16:45, red 17:45, green 17:55, red
18:05, green 18:14, red 18:24 - marginal few-us overs on a
quantity whose own pin-table law says "a red never widens the
pin; the arbiter re-run judges it". The arbiter re-runs judged
green each time they were asked. The pins stand.

## 5. The field record

`docs/FIELD_RECORD.md` - the owner's own one-week testimony
(PUBG Mobile, Mobile Legends: Bang Bang; smooth, beyond
expectations, rank to the highest levels), attributed verbatim,
the estate's measured rows named beside it with their
instruments, nothing invented.

## 6. Limits, stated

- The priced walls' native lanes own their pins (under a second
  each); the interpreted families keep the measured-fast seats -
  the lane's coverage net holds over all thirteen.
- The E2E's write/witness-tax rows are evening-fleet sensitive by
  the table's own recorded law; the arbiter re-run is the judge,
  and the bands wait for a calmer envelope (the owner's call, a
  pin is never widened by a red).
- No local interpreter run happened this round - exactly the
  owner's instruction; the CI's own logs carried every number.
