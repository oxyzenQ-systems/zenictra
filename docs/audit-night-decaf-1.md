<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-decaf-1 audit (2026-12-27)

The owner's law, as the night received it: the miri tests make the
project slow, so micro-split them - locally AND in CI - and let no
run cost more than eight minutes ("owner laws"), because a test
wall that burns owner time for little evidence is a tax, not a
budget; and the same law reaches anything else measured slower than
eight minutes. Every number below was either printed by a check in
this round or carried from the estate's own recorded measurements,
and the difference is named, not hidden.

## 1. The round's start: the tree was verified, not assumed

The previous round's work (night-caffeine-2) was spot-checked in the
tree before anything moved: `SHEET_HEADER_ROWS = 3` and
`SHEET_RULE_MARGIN` riding the floor bar, the capsule/ink-mask law
in `src/overlay/font.rs` (the disks, the 4-adjacent capsules, the
thin diagonal bridges), the dynamic footer wiring. The round's own
audit (`docs/audit-night-caffeine-2.md`) already names the
verification the owner asked for ("complete precision works or
gimmick"): the precision is real, and the honest residue - the
20 px small end, the fleet's Miri wall - is stated there. This
round inherits that verdict; its own subject is the wall.

## 2. The defect the law was built for

The workflow's compactness-law block recorded its own erosion: the
runaway cap grew 10 -> 16 -> 24 minutes while the fleet's loaded
days kept killing legs at the wall - twenty consecutive red kills
on 2026-12-26 - and the "instant" pure core finished green at
1241 s. A cap that only decides HOW LONG healthy work dies is not a
budget. The scene leg's own measured shape (7m16s calm / 10m15s
loaded) predates seats seven through nine, so the real leg was
heavier than any number on record. The eight-minute owner law ends
the erosion: the legs are re-cut to fit the law instead of growing
the wall to forgive the legs.

## 3. What landed, in three pushes

### The leg table (scripts/lib/miri.sh)

Eight legs, each <= four seats, cut at the weight seams: the verb
core and the tables split (the pure families are instant, but the
fleet's contention floor is per-job - two small legs read a loaded
day better than one fat one), the scene family's ten seats ride
three legs (1-3 / 4-6 / 7-9), the paint family rides early / mid /
deep with the deep estate ALONE (the birth walk, the previews, the
bench - the shape the walls kept killing). The table is the single
source of truth for both surfaces.

### The generated matrix (.github/workflows/miri.yml)

A `legs` setup job runs `./scripts/build.sh miri --legs-json` and
the miri job feeds `fromJSON` into `strategy.matrix` - the matrix
is no longer hand-written, so a contributor's `--leg <slug>` and
CI's parallel jobs cannot drift, and adding a family means editing
one file. The setup job needs no toolchain (the emitter is table
arithmetic), carries a five-minute ceiling, and prints the table
into its log. The runaway cap moved 24 -> 12: the law's own eight
plus the design's original four-minute margin, measured against the
law, not the fleet's weather.

### The surfaces (scripts/build.sh)

`--legs` prints the table, `--legs-json` emits the matrix (JSON
only on stdout - the setup job captures it verbatim), `--leg <slug>`
runs one leg locally through the filtered partial-run path (no
stamp update, the zero-match drift law armed), and `--leg` +
`--filter` together is a usage error. The default no-flag run
walks the union and owns the stamp, unchanged.

### The coverage net, by construction

The emitter turns the setup job red before any toolchain download
when: a leg row carries no families (a leg that audits nothing), a
leg's token reaches no audited family under the estate's grammar
(fam, fam_N, exact-seat tokens with the load-bearing trailing ::),
or an audited family is reached by no leg. Its first catch was REAL
and predates this round's fixes: `overlay::font::field_tests` rode
CI's pure-core leg while `MIRI_AUDIT_MODULES` had never heard of it
- audited in the workflow, absent from the local default run and
the stamp. The list now carries it. The two layers are named in the
source so nobody expects the wrong one: the static net owns grammar
and list lockstep and REFUSES to duplicate the Rust seat inventory;
a seat renamed inside the family grammar (tests_9 -> tests_99)
passes the net by design and dies loudly at the harness's own
zero-match law.

## 4. What was verified here (18 checks, all green)

This round's sandbox carries NO Rust toolchain - stated, not
hidden - so the checks are the ones a bare shell can honestly make:

- `bash -n` on both edited scripts; the unknown-slug usage error
  exits 2 with the table printed; `--legs` lists all eight.
- The JSON round-trip: one line (it must survive a GITHUB_OUTPUT
  capture), eight legs, unique slugs, exactly the
  `{leg:[{title,families,slug}]}` shape `fromJSON` feeds to
  `strategy.matrix`, titles free of quotes and backslashes.
- The grammar truth table, seven cases, including the load-bearing
  guard: the exact-seat token `overlay::scene::paint_tests::` does
  NOT leak into `overlay::scene::paint_tests_2` (the
  night-cybercryo-18 lesson, now enforced in code), while an
  exact-seat token of a numbered seat DOES reach its umbrella
  family.
- Three red drift scenarios on patched copies of the runner: a
  token renamed outside every family's grammar, a leg that loses
  its families field, a family that lost every leg - each turns
  red with a named reason.
- The workflow parses (PyYAML) and its wiring reads correctly:
  legs setup -> `fromJSON(needs.legs.outputs.matrix)` -> the
  12-minute cap -> `--filter "${{ matrix.leg.families }}"` -> the
  per-slug failure artifact.

The honest detours, recorded the estate's way: the first cut of
`miri_filter_covers` treated exact-seat tokens as equality-only,
and the net itself went red on the GOLDEN table (the
`commands::` family entry carries its own trailing colons; a
numbered-seat token like `overlay::scene::tests_2::` reaches its
umbrella family). The law was rewritten to mirror the harness's
real substring semantics - the net's own red caught its author's
first cut, which is what nets are for. The emitter's first cut
also produced a bare array where `strategy.matrix` needs the
`{leg:[...]}` object shape; the round-trip check caught it before
any commit.

## 5. What was NOT verified here, stated

- A real interpreted run and fresh per-leg timings: no toolchain.
  The leg weights carry the estate's own recorded measurements
  (the scene lane 7m16s/10m15s, the paint family 6m54s after the
  canvas law, the wall kills, the 1241 s pure core) - the seams
  are cut against those, and the harness's zero-match law plus the
  12-minute cap are the two instruments that catch a mis-cut leg
  loudly on the fleet's first real day.
- The compositor and kernel lanes, Kani, and the CI verdict
  itself: unchanged by this round, and the owner's push lights
  the lane. The watch order for that push: the `legs` setup job
  (the net's verdict), then the eight `Miri UB verification` legs
  (each under the law's eight minutes), then the rest of the
  estate.
- `check-all` and `gate-keepers.sh`: no toolchain here - the
  scripts' bash syntax is checked, the compile gates ride CI
  (the owner's own QCC law: let CI handle the heavy lifting).

## 6. Residuals and limits, stated

- Four legs became eight: more parallel legs contend for hosted
  runners on a busy push. The tradeoff is the law's own: a queued
  leg still RUNS inside eight minutes, the concurrency group
  cancels superseded runs, and the wall's old cost (24 minutes of
  dead evidence per killed leg) dwarfed the queue's.
- The static net deliberately does not know the seat inventory
  (one source of truth); the harness's zero-match law is the seat
  truth. A leg mis-cut so badly that it matches zero tests dies
  red at the harness, not silently green at the setup job.
- The local default run (the stamp walk) still runs the union in
  one cargo invocation - the calm-day shape is minutes, not the
  wall's cost; a contributor who wants the law's letter locally
  walks the legs one `--leg <slug>` at a time.
- One cosmetic residual observed and left standing (not this
  round's subject, reported for the owner's call): `build.sh`'s
  step banners say [1/4] and [4/5] for the same five-step run.
- No version bump, no tag, no source-table byte, no Rust file
  touched: this round is runner, workflow, and docs only.

## 7. The first push's verdict: the wire fix (a same-day follow-up)

The first CI run on the series (10bab90) told the truth, and the
truth had one root cause with two symptoms:

- **The runtime symptom.** The run failed with exactly ONE job -
  the `legs` setup job, green - and ZERO matrix jobs. The emitter
  step wrote `matrix=` to `GITHUB_OUTPUT`, but a job-level output
  must also be DECLARED on the job (`outputs:`) for a consumer to
  read it; undeclared, `needs.legs.outputs.matrix` evaluates
  empty, `fromJSON('')` yields no matrix, and no leg is ever
  created.
- **The static symptom.** The Gate-keepers lint quad died on
  actionlint 1.7.7's `miri.yml:168:28: property "matrix" is not
  defined in object type {}` - the same missing declaration, seen
  statically: with no `outputs:` block, `needs.legs.outputs` is
  typed `{}`.

The handoff's 18 shell-level checks could not catch this (they
verified the JSON shape and the YAML parse, not the cross-job
output wiring - stated, not excused). The fix is the declaration:

```yaml
outputs:
  matrix: ${{ steps.legs.outputs.matrix }}
```

Reproduced locally with the CI's own actionlint 1.7.7 (error seen
before the fix, clean after), then the whole lint quad: yamllint
1.38.0 clean (five pre-existing comment warnings in untouched
files, exit 0 as on every earlier green push), codespell 2.4.3
clean. The fix landed as 6e08be5; a real interpreted leg run and
the estate's full verdict still ride the watch. The two stale
comments the round's map carried (the window doc-comment still
naming the retired copyright row, and the "grip + banner trio"
wording the narrowed header outgrew) were read against the paint
code and corrected in the same docs sweep.
