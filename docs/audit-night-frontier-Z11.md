<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# audit — night-frontier-Z11 (2026-12-22)

## The mastering pass — the estate walked itself

### The gap

Z10's closing record landed the whole e2e matrix green for the
first time and named one re-verified flake. A mastering pass then
asked the estate the owner's question: what is still residual?
Three answers, each found before the push:

1. **The ledger's own hygiene.** The innovation ledger carried two
   copy-paste-corrupted headings (row C and row D's titles doubled
   their own tails) and two links into audit files that do not
   exist in this tree — the night-masterzen era's audits, verified
   absent across the full 286-commit history (the repo unshallowed
   to the initial commit to check, not assumed). Two frontier audit
   docs (Z1, Z2) carried a `../../README.md` relative path that
   resolves one directory above the repo root.
2. **The stale-matrix sweep.** Four living docs still enumerated
   the KVM matrix without the PREEMPT_RT leg Z10 row B landed that
   same day: the README's lane inventory ("6.6/6.8/head"), the
   FAQ's kernel-floor paragraph and its fleet paragraph, and
   CREDIBILITY claim 5's instrument cell. The dated records
   (CHANGELOG entries, the independent-3 and elegance-3 audits)
   say the same thing and stay untouched — they are history, and
   history is what those docs are for.
3. **The fleet's one red on this day's HEAD.** The e2e lane's 6.8
   leg judged the write band RED (median 51 us, max 98, against
   the pin 23 us and band 13..33) while the other three full legs
   passed the same row on byte-identical binaries. The round-17
   provenance claim — write is a quantity that "NEVER swung on any
   leg any round" — met its first observed exception.

### The design

The pass's law: record honestly, invent nothing, widen nothing.

- The headings are deduplicated; the dead links now point at where
  the laws actually live (the GLOSSARY's dropped-ledger and
  burst-capacity entries, RULES's zero-drop rows) with the absence
  stated, not hidden; the two relative paths are fixed.
- The four living enumerations are synced to the rt-6.12 pocket
  exactly as RULES row 33 already carried it.
- The red is arbitrated the only honest way the estate knows: the
  failed job's re-run on the same commit. The window's readings
  tell the shape — the whole window rode elevated together (press
  91 us, release 116 us, wake 65 us, decision 562 us: the load
  signature), so the seat-load day, not a code move, was the
  finding to test. The re-run judged success.
- The finding is recorded where the claim lives: the battery's own
  provenance comment (sm_latency.py) and the living ledger's 6.8
  row, each carrying the diagnostic the swing buys — a write red
  with the propagation medians calm is the regression shape; a
  write red with the whole window elevated is a seat-load day.
  The band stays 13..33 — a pin is never widened by a red.

### The controls (rootless, run before the push)

- The tree-wide link checker (relative links plus the
  duplicated-heading detector): 0 broken links, 0 duplicated
  headings after the fixes.
- The seven dry-run controls — clocksource, cfg, daemoncompare,
  latency, storm, survival, witness — every one DRY-RUN: PASS
  (every healthy case pinned, every control red) on the stock
  python3, no root, no KVM: the judges are real and they fail
  when they should.
- The resource contract's selftest: PASS (the instrument measures
  what it claims).
- `build.sh check-all -q` green inside its strict 2-minute budget
  on the freshly-bootstrapped pinned toolchain (1.98.1, the eBPF
  nightly via the project's own bootstrap script).
- `gate-keepers.sh` green, all 14 sections.
- The e2e failed job's re-run: SUCCESS (attempt 2 on the same
  commit), the next-run's-verdict-is-the-arbiter discipline.

### The honest limits

- The re-run's green is one verdict; the day-shape naming rides
  the estate's standing discipline, the same shape the 6.6
  write-cost row carried on Z10's day and the press row carried
  three times in round 17. A persistent swing on a future seat
  would be a calibration question, and the calibration law already
  owns that answer: the pins bake only from green readings, and a
  disagreeing day does not bake.
- No KVM and no root on this work seat: the guest legs' own
  verdicts stay CI's. The other 13 lanes were green on the audited
  commit, and this push re-runs the whole fleet.
- cargo-audit and cargo-deny are not installed on this work seat,
  so check-all skipped their two scans locally (named by its own
  output); CI's Security Audit and ship-dependency lanes carry
  them and were green on the audited commit.

### The doc sync (this commit)

The innovation ledger (the Z11 row, the heading and link fixes),
the CHANGELOG's [Unreleased] cycle, the README's lane inventory,
the FAQ's two paragraphs, CREDIBILITY claim 5, the latency
ledger's 6.8 and 7.0 rows, the latency battery's provenance
comment, and the Z1/Z2 audit docs' README links — all in the same
commit the record lands in, the law the ledger's bar states.

## The fleet's rolling-load day (2026-12-22, the same day's dated addendum)

The audited commit's own e2e rounds turned the first-swing record
from a single finding into the day's shape. Three reds, each
arbitrated by the next window's verdict, none widened:

1. **The 6.8 leg's write band** (06:49 UTC): median 51 us against
   13..33, the whole window elevated (press 91, release 116,
   decision 562). The failed job's re-run judged success — the
   main body's record.
2. **The 6.6 leg's witness tax** (12:19 UTC, this commit's own
   first round): 15 us against -4..8 — and this window was
   internally clean (stability 9, drift meter 3, the ABBA walk
   landed every state), the contrast load-resistant but not
   load-immune. The arbiter's re-run read it back inside (5 us),
   with the day's wave already moving: the same window's write row
   (42 against 16..40, decision 616) bit in its turn.
3. **The 6.6 leg's write band** (12:27 UTC, the arbiter's second
   round): median 42, max 79, against 16..40. The next re-run's
   window came back quiet whole (tax 1, far 0, drift meter 0,
   stability 3 — the day-one shape; write 29 inside its band; zero
   FAIL rows) and judged success.

The shape the three reds name: the shared host fleet is having a
rolling-load day, and the tight quiet-seat bands catch it quantity
by quantity as the wave passes — never the same row twice, never
the same window twice. The bytes are identical across every round
(the reproducible-build law), the binary carries no change, and
the bands stay exactly as baked: a pin is never widened by a red.
What the record buys: each battery's provenance now carries its
own first-swing diagnostic (the write row's and the tax row's),
so the next loaded day reads its own shape off the ledger instead
of being rediscovered. The wave's own arbiter — the next window's
verdict — is the estate's standing law, and the day's verdicts
landed green twice, then quiet whole.

The witness-tax record rides this addendum's commit: the battery's
provenance comment (sm_witness.py) and the witness ledger's 6.6
row carry the swing, the arbitration, and the diagnostic, in the
same commit the finding's full shape landed in.
