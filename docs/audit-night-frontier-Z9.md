<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# audit-night-frontier-Z9 — the witness tax pass

**Date:** 2026-12-21
**Scope:** one depth row, landed with its instrument; no
product line moved — a battery, a dry-run, and a living ledger
only. No new verb, no new flag, no new surface; the minor-bump
law untouched (the owner alone bumps versions).

## The row

The tap's passivity, the one licensing claim still riding
architecture instead of physics: the estate measures everything
the tap spends INSIDE itself (the Z1 body budget, the Z5
admission cost) and everything the chain costs AFTER the tap
(the Z6 propagation), but never the price the HOST'S OWN INPUT
PATH pays for the witness being attached — the fentry dispatch
and the in-kernel filter the host's write(2) on /dev/uinput now
carries on every event. This pass turns that claim into
physics, on every full seat, every push:

**The witness tax** — the same injector, the same node, the
same estimator, the same window: attached against detached,
through the product's own verbs; the difference is the tax.

## The instrument (scripts/supermassive/sm_witness.py)

- **The estimator, and the trap it escapes** (named before any
  red taught it): one press is two writes (the KEY event, then
  the SYN), both dispatched through `input_event()` — the very
  call the fentry tap hooks. w_r is the monotonic interval
  spanning the whole pair, from immediately before
  `injector.press()` to immediately after it returns. An
  interval from the KEY's wire stamp to the write's return
  CANCELS the letter write's own tap cost (the dispatch delays
  the stamp and the return equally — the filter's heaviest work
  vanishes from the difference); an interval after the pair's
  return sees only the SYN's lane. Only the pair-spanning
  interval carries the WHOLE presence. The interpreter's path
  between the two writes is constant across states (userspace
  never feels the tap), so the A/B difference kills it by
  construction.
- **The per-press witness**: the defensive release before every
  press (the Z6 lesson — a stuck key swallows the next press
  silently), and after every press the reader's ORDER-based
  check that the KEY landed on the injector's own node. A
  swallowed press returns FASTER (no handler work): a battery
  that did not witness its presses would publish a fake
  discount, and this one refuses to — a lost press is a red
  row and the round loses its median.
- **ABBA** (the Z6 lesson made structural): attached at phases
  1 and 4, detached at 2 and 3. The row of record is the LEVEL
  CONTRAST — the mean of the two attached phase medians minus
  the mean of the two detached — which kills a LINEAR envelope
  exactly (both means sit at the window's temporal center) and
  carries the tax whole. The post-verb phases fall one per
  side, so a verb-settling transient cancels too. The control
  is the far pairing (phase 1 minus phase 3): under a linear
  envelope it reads T - 2R, so differencing it against the
  level contrast cancels the tax exactly and reads the doubled
  drift alone (2R) — the pure drift meter.
- **The honest scoping, stated**: NO PLAYER lives in either
  state — `on` cannot run detached (the lifecycle requires the
  attach), so a player-carrying A/B is not this product's
  shape. The battery clears the lane first (an idempotent
  `off`), and the consumer's wakeup cost stays the Z6 wake
  slice's territory. The letters ride the ring's capacity by
  construction (180 per attached phase against the 2730
  arithmetic), and the dropped-ledger bracket at the battery's
  edges proves the delivery whole.
- **The state walk**: two verbs (detach, attach), four phases,
  ending attached — the leave-standing law: the batteries after
  this one ride the pins this walk re-planted, exactly the way
  the journey left them for this one. Every attach is a real
  load (the plane before it is clear — an attach over standing
  pins would ride the idempotent no-op path instead of the load
  lane).
- **The gates, each refusing to publish**: a negative tax (an
  instrument artifact, never physics); a reading past the
  sanity ceiling (150 us — a real finding this size is named
  for the owner's eye, never a pin); a window whose linear
  drift meter exceeds its band (25 us — the seat's envelope
  ramped; the environment's own finding); a phase whose round
  medians swing past the stability band (250 us — the
  precondition the tax row refuses to ride without).
- **The calibration law** (the Z5/Z6/Z7 shape): the pin table
  ships calibration-open; the row measures, publishes its
  median as the day's readings, and passes honestly while the
  table is empty. The first green run's logged readings are the
  pins, baked with their provenance; from that push an
  unpinned kernel line is red as its own forcing row and a
  drift past the band red the push it moves.

## The stated limit (the honesty law, before any red teaches it)

An envelope curved like the state pattern itself — edges high,
middle low, the quadratic family over a four-phase window — is
indistinguishable from a tax by ANY four-phase contrast; no
arrangement of four phases separates a linear leak from a
quadratic leak (ABAB kills the quadratic but leaks the linear;
ABBA kills the linear but leaks the quadratic — the eigenmath
of four points permits one or the other, never both). The
instrument names the shape it cannot kill; the stability row
gates the within-phase envelope, the far control gates the
linear drift, and the bake has its own honesty gate: a day
whose readings disagree does not bake.

## The controls (scripts/dev/dryrun-witness.py), all green before the push

- **The ABBA algebra, exact to the microsecond over synthetic
  windows**: the level contrast reads a planted tax whole
  (40/40); kills a planted linear ramp exactly (0, to the us);
  separates a tax from a ramp when both ride (40, tax only).
  The far pairing reads T-2R in every model (-12 and 28, the
  ramp's doubled drift subtracted); the drift meter identity
  (level minus far = 2R) holds at 12 exactly.
- **The kernel-model control, the battery's own proof of
  honesty**: a synthetic four-phase window carrying a planted
  +40 us per-press tax on the attached phases, run through the
  REAL judge against a pin of 0 +- 10 — caught RED; the same
  window flat passes green through the same judge; a leg on an
  unpinned line is the forcing row's own red. A battery that
  cannot catch a planted tax is a gimmick; this one caught it
  on the first dry-run run, before it ever touched a seat.
- **The crown gate**: a negative reading refused (NEGATIVE,
  named), a past-ceiling reading refused (the sanity ceiling,
  named), a healthy one admitted.
- **The bands' own arithmetic**: the drift band tighter than
  the stability band; the sanity ceiling sitting far above the
  drift band.

The dry-run caught its own author once, honestly recorded here:
the first run's expectations for the far pairing were written
as T + 2R from the same mental algebra the docstring then
named; the CODE was right (T - 2R, verified by the planted
models), the EXPECTATION was wrong, and the fix landed in the
dry-run's expectations and both docstrings (the module's and
the helper's) — the control did exactly what a control is for.

## What the battery does NOT measure, stated

- The fentry dispatch's and the filter's ABSOLUTE in-tap costs:
  those are the Z1 body budget and the Z5 admission cost, both
  already published per kernel line. This row publishes the
  END-TO-END difference the host's input path pays — whatever
  its internal decomposition.
- The consumer's wakeup cost (the Z6 wake slice's territory —
  no player lives in either state by the product's own law).
- The compositor's wake pattern (the Z2 law, unchanged).
- An envelope curved like the state pattern itself (the stated
  limit above — named, never hidden).

## The living docs, synced in the same commit

- `docs/WITNESS_TAX_LEDGER.md` — the pin table
  (calibration-open day one), the design, the stated limits.
- `docs/INNOVATIONS.md` — the Z9 row, landed.
- `docs/RULES.md` — the honesty law's new row.
- `docs/GLOSSARY.md` — the witness tax, defined.
- `docs/CREDIBILITY.md` — the claim, with its instrument.
- `CHANGELOG.md` — the Unreleased entry.
- `README.md` and `docs/README.md` — the CI lane's inventory
  lines.
- `docs/NOTES.md` — the record chain's pointer.

## The CI expectation

The battery rides the supermassive full lane (the runner) and
every full-battery KVM leg (the e2e lane) — the same lanes Z6
and Z7 ride, staged by the lanes that already stage the whole
engine.

## The first live round (2026-12-21), and the lesson it taught

The first push's board: eleven lanes green on the spot (Kani,
Miri, Proof, CodeQL, Fuzz, both audits, the contract, the
cross-arch arm64, the reproducible lane, and — carrying the
battery itself — the whole Supermassive E2E, all three KVM legs
green with the battery's every row passing: the 6.6 mainline
guest read level 2, far 2, drift meter 0, stability 3; the 6.8
noble guest level 4, far 4, drift 0, stability 3; the 7.0 head
guest level 0, far -1, drift 0, stability 3. The pins are baked
from these readings with their provenance in the living ledger
and the table's own comment.

The runner lane bit — and the bite was the finding, the Z6
round-17 discipline (name the cause, reshape honestly, never
widen): the shared runner (also 7.0) read level -2 with far +5
in the same window. The far pairing's reading names the shape:
the window's tail ramped (the drift meter read 3.5 us/step),
and the quadratic leak rode the ABBA level contrast as a
negative — the first shape of the crown gate treated a negative
reading as an instrument artifact and went red on a healthy
window: a sign error, not teeth. The honest physics, stated
plainly: on the shared runner the real tax is sub-resolution
under the window's noise floor (the true tax rides 0..4 us on
the quiet KVM seats — at or under 0.2% of the path's own
20 us cost); a negative level contrast is the noise's shape,
never physics (the tap cannot make the host's path faster).

The fix, landed in the same session: a NEGATIVE reading is
published as the noise-floor finding (a NOTE carrying the
physics, the first live round's own lesson named in it),
never a red; the crown gate refuses only the sanity ceiling
and the judge's band — the teeth stay where they really bite
(the judge's band per kernel line, the ceiling, the drift
row, the stability row), and a disagreeing day still does not
bake (the 7.0 pin is the head leg's reading, not the
runner's). The dry-run's controls grew the new shape: the
negative model is admitted and published, the planted +40 tax
is still caught RED by the real judge against the baked pins.

Also inherited and fixed in the same push, honestly recorded
(a rebase casualty, not this row's work): the upstream
round-17 commit's latency ledger carried one U+2212 minus sign
— the English-palette gate caught it on two lanes (Gate-keepers,
CI); replaced with the ASCII hyphen.

## The ledger's third file (2026-12-22) — the out-hunt's row B

The witness tax pass's own out-hunt left one hygiene row
unlanded, named by the owner and verified before anything was
touched: the Z5 drift ledger watched the admission cost's
birthplace (`kernel/bpf/verifier.c`) and the stamp's birthplace
(`drivers/input/evdev.c`) but not the fentry target's own
house. The audit, done first: `input_event()` — the very call
this pass's estimator brackets and the tap hooks — is defined
and exported in `drivers/input/input.c`, read from the v6.8
tree (line 427) and the v7.0 tree (line 391) through the
contents API; that file's drift is the one that can break the
attach itself, and it was the one file the watch set did not
name.

The fix, one row: the ledger builder's default watch set grows
`drivers/input/input.c` (no product line moved, no verb, no
flag, no version bump), and the living ledger was rebuilt with
the API's own answers, quoted exactly:

- v6.6...v6.8: **2 commits** (the deprecated `ida_simple_xx()`
  removal, the `sysfs_emit()` conversion) — the row-B
  prediction "near zero like evdev.c" held.
- v6.8...v7.0: **26 commits** — the prediction FAILED the
  second window, and the refusal is recorded: the input core
  is an active file. The families, all from the returned list
  and summing to the 26 exactly: the 2024-07-08 event-dispatch
  rework beneath `input_event()` (5), the handler-and-upkeep
  family (6), the treewide mechanical sweeps the evdev row
  already carries (4), the file's own upkeep (5), and six
  merges. What none of the 26 do: touch the target's own
  signature — the definition and its `EXPORT_SYMBOL` stand in
  both trees, and the tap attaches green on every measured
  line.

The rebuild also re-validated the evdev row against the API
(0 and 8, exact) and caught a transcription typo in it: the
living ledger quoted 623bbfcf1ef8 for the alloc_flex family;
the API answers 422 for that object and 200 for 323bbfcf1ef8,
whose own title names the commit ("Convert 'alloc_flex' family
to use the new default GFP_KERNEL argument"). Corrected in the
ledger doc, named here — a ledger that quotes the API's
answers is exactly the kind of doc where a transposed digit is
a bug, and the rebuild exists to catch them.

Docs synced in the same commit: the ledger doc (the three-file
rows, the refined standing prediction), INNOVATIONS.md (the Z5
row's ledger paragraph and this pass's row-B block),
GLOSSARY.md, CREDIBILITY.md (claim 25), docs/README.md, and
CHANGELOG.md. The frozen records stay frozen: the Z5 session
record and the released CHANGELOG section keep their day-one
wording; the row-B correction lives in the living doc and this
addendum.
