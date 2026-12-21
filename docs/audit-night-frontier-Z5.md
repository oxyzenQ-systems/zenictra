<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-frontier-Z5 — the verifier-drift pass: the admission-cost signal made fail-able, the kernel-side history quoted for real

Task: take the sharp skill's first row (eBPF verifier internals
+ kernel LTS drift reading), deepen it into a FAIL-able
instrument and a living ledger, verify it live so the precision
is proven and not a gimmick, sync every doc that touches it, and
watch the CI to green. No new verb, no new flag, no kernel
state, no version bump — the depth rides entirely inside what
exists.

## The finding, and why it mattered

The Z2 tap battery published a real per-kernel signal — the
verifier's admission cost reads 65 on the 7.0 seats against 70
on the 6.6/6.8 LTS legs — but its only fail line was a labeled
engineering band of 1000, a ceiling so wide the drift it
published could never trip it. A bump that moved the same
kernel's cost between pushes, or a new LTS landing entirely
unpinned, rode green. The signal was a publication, not an
instrument.

## The instruments

### The drift battery (scripts/supermassive/sm_drift.py)

The Z5 table, uname-keyed per kernel LINE:

- The pins: 7.0 at 65, 6.6 at 70, 6.8 at 70 — the Z2 day-one
  readings from the green runs' logs, each with its provenance
  in the table's comment and in the living doc.
- The band: +-4 around each pin, its width stated as a judgment
  in the table's own comment (a single reading is exact; the same
  line may breathe across point releases; a drift worth naming
  moves past the band).
- Drift between pushes on the same line: red the push it moves.
- An UNPINNED kernel line: red as its own forcing row — the
  table refuses the run until the line is pinned, and the pin
  always comes from a measured green run, never a widened band.
- The reading rides the Z2 instrument's own lane: bpf
  (BPF_OBJ_GET) on the estate's pin, `verified_insns` from the
  fd's fdinfo, the fd closed the moment the read is done. The
  tap battery keeps its contract row; this battery adds the
  per-kernel table over the same pin — no second program is
  ever loaded.

Local controls, dry-run before the push: the uname parser
(6.8.0-155-generic, 7.0.0-1018-aws, 6.6.162-0606162-generic all
parse; garbage rejects), and the band's teeth — the exact Z2
signal shape (a move from 65 to 70 on a 7.0 seat) falls outside
61..69 and is red: the published drift became a failable row.

### The kernel-side ledger (the dev tool + the living doc)

The upstream history of the two files whose behavior the signal
rides — kernel/bpf/verifier.c and drivers/input/evdev.c —
enumerated between line tags and quoted exactly as the API
returned. The instrument was chosen the honest way, and the
story is in the doc: the compare API was tried first and
answered 404 Not Found on the whole-cycle range (its documented
too-large-range behavior for ~14k commits), so the
commits-with-path listing became the instrument.

The day-one findings, all real, all quoted:

- verifier.c across v6.6 (2023-10-30) ... v6.8 (2024-03-10):
  119 commits — the returned list carrying the whole
  state-pruning and scalar-spill family the admission cost
  rides: exact infinite-loop detection in is_state_visited()
  (d5b892fd607a), scalar IDs on spill (8ecfc371d829), narrowing
  fill (c1e6148cb4f8), callback-depth-aware pruning
  (e9a8e5a587ca), may_goto (011832b97b31), register-range
  equality as a pruning safe condition (4f81c16f50ba).
- verifier.c across v6.8 ... v7.0 (2026-04-12): 476 commits (the
  first run's four-page cap truncated at 400; the cap was raised
  to ten pages and the full count returned — named in the doc).
- evdev.c across v6.6...v6.8: ZERO commits. The input path did
  not move at all between these lines.
- evdev.c across v6.8...v7.0: 8 commits, the API's exact list
  quoted in the doc (the ->event() removal, the write-size
  limit, the EV_SYN switch, the kmalloc_obj conversions) — none
  touching the fentry path the tap rides.

The two halves together: the drift signal's home is the
verifier, not the input path. The living doc carries the
standing testable prediction: a new line's admission cost for
THIS image moves only with verifier-side state-walk changes,
and the input side stays at its stable floor — the forcing row
will name the new line when it lands.

## What was deliberately NOT done

- No product change: no Rust line moved, no kernel state grew,
  no CLI surface widened. Instruments and a living doc only.
- No fabricated history: the tool prints nothing when the API
  does not answer (both refusal shapes happened live — the
  unauthenticated rate limit and the compare API's 404 — and
  both are recorded). Every quoted sha, date, and title is a
  commit the API actually returned.
- No CI network dependency: the ledger builder is a dev tool;
  CI measures live kernels. The living doc carries the rebuild
  commands.
- No over-engineering past the signal: the per-NAME syscall
  counts (Z4's allowlist) and the per-IMAGE admission cost
  (this battery) are the two failable surfaces the signal
  offers; kernel-side path instrumentation (ftrace timestamps
  from input_event to ringbuf wakeup) stays saved for a future
  pass, per the owner's own scoping.

## The verification posture, stated honestly

The sandbox kernel is below the 6.6 floor, so the battery's
live runs are CI-carried (the standing posture). What DID run
locally, before the push: the Python compile of all three
files; the engine import chain with the drift battery wired
(the engine module executed, the entry point reachable); the
reachability audit; codespell over the touched files; the
language palette sweep; the parser and band controls; and the
ledger tool's live runs against the real API (both ranges, the
refusals and the results, quoted into the living doc from the
actual output files).

What the CI run will prove live, per full leg: the drift row
green on 7.0.0-1018-aws (runner), 6.6.162 (the floor's own
seat), 6.8.0-155 (noble), and 7.0.0-44 (the archive head) —
each seat's reading inside its line's band. If a seat's line
ever reads outside, the row goes red with the reading and the
pin named — that is the instrument's whole point.

## The docs synced

INNOVATIONS.md (the Z5 row under Landed), RULES.md (the
drift-table honesty law), CREDIBILITY.md (claim 25), GLOSSARY.md
(the drift table, the kernel-side ledger), README.md (both
inventories), CHANGELOG.md (this entry), docs/README.md and
NOTES.md (the record chain), the new living doc
VERIFIER_DRIFT_LEDGER.md, and this record.
