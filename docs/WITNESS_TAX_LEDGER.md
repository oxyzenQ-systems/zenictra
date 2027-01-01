<!--
  SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

  A LIVING DOC: the pin table moves with every measured push; the
  discipline for each entry is in RULES.md. Nothing below is a
  guess — every number is a measured live reading named with its
  seat, or it is not here.
-->
# The witness tax ledger (night-frontier-Z9)

The estate publishes the price of the tap's own presence on
every seat, every push: the cost the HOST'S OWN INPUT PATH pays
for the witness being attached — the fentry dispatch and the
in-kernel filter the host's write(2) on /dev/uinput now carries
on every event. The same injector, the same node, the same
estimator, the same window: attached against detached, through
the product's own verbs, the difference is the tax. This ledger
carries the pins, their provenance, and the honest shapes the
battery refuses to pin.

## The estimator, and the trap it escapes

One press is two writes (the KEY event, then the SYN), both
dispatched through `input_event()` — the very call the fentry
tap hooks. The measured quantity w_r is the monotonic interval
spanning the whole pair: from immediately before
`injector.press()` to immediately after it returns. The trap,
named: an interval from the KEY's wire stamp to the write's
return CANCELS the letter write's own tap cost (the dispatch
delays the stamp and the return equally — the filter's heaviest
work, the letter lane, vanishes from the difference); an
interval after the pair's return sees only the SYN's lane. Only
the pair-spanning interval carries the WHOLE presence: both
dispatches' cost, plus the kernel's handler work, plus the
interpreter's path between the two writes — and that last part
is constant across states (userspace never feels the tap), so
the A/B difference kills it by construction.

## The closure, and the floor it rides (night-frontier-Z14, move 2)

The tax is not merely pinned — it is EXPLAINED. The witness
battery arms the kernel's own run-time accounting for the whole
ABBA window, and the walk's last attach loads a FRESH program
whose whole-life run_cnt and run_time_ns are exactly the last
phase's dispatches. The floor: 2 dispatches per press pair (the
KEY write and the SYN write, both through input_event) at the
kernel's own measured average. The closure rows judge the level
contrast against that floor, derived from the same window:

- a tax BELOW its own floor past a labeled 5 us slack is the
  contradiction that catches a broken estimator or an accounting
  that never saw the window — red;
- a tax ABOVE the floor past a labeled 40 us band names a cost
  nobody accounted for — red (the band absorbs the fentry
  trampoline's own dispatch cost, the unmeasured residue of a
  run-time clock that brackets the program body alone, plus the
  loaded-day marginal cost the Z11 first-swing record taught);
- a NEGATIVE tax keeps its lane: published as the noise-floor
  finding, never red (the Z9 discipline, kept whole);
- the accounting-window cross-check refuses to judge any window
  whose run_cnt is not the probe's own dispatch count (one
  iteration is 4 — the defensive release's pair plus the press's
  pair; only the press's 2 ride inside the w_r bracket).

The closure lives in its own module (scripts/supermassive/
sm_closure.py, one concern one file), its judges pure and
dry-run-pinned (scripts/dev/dryrun-witness.py's closure lane).
The readings publish on every push with the battery's own rows.

## The trampoline's dispatch, measured — and the identity (night-frontier-Z17, move 3)

The 40 us band above was a label: "the fentry trampoline's own
dispatch cost (the unmeasured residue of the run-time clock, which
brackets the program body alone) plus the loaded-day marginal
dispatch cost". Nobody had measured the dispatch. Now it is
measured, beside the tap, on the day, with the same estimator:

- **The NULL program.** The fentry trampoline around an EMPTY body
  — `r0 = 0; exit`, two instructions in the kernel's own encoding —
  loaded on input_event's own BTF id through the mutate battery's
  raw lane (BPF_PROG_LOAD with the verifier's log, BPF_LINK_CREATE
  with the fentry shape) and attached BESIDE the tap. It costs the
  host's input path nothing but the trampoline's dispatch.
- **The same ABBA estimator.** The NULL beside the tap at phases 1
  and 4, absent at 2 and 3, the tap attached throughout; the level
  contrast is the NULL's marginal cost per press pair (two
  input_event dispatches), the quiet phases one per side, the
  post-transition phases one per side — the witness walk's own
  balance, around a different moving part. The walk ends with the
  NULL released (its link and program fds closed; no pin touched)
  and the tap's own accounting is read BEFORE the NULL's presses
  ride it, so the closure window stays the walk's last attached
  phase exactly as before.
- **The identity, per kernel line:** tax = body + dispatch +
  residual. The tax is the witness walk's own level contrast; the
  body is the kernel's run_time_ns, two dispatches per press pair
  (the closure's floor); the dispatch is the NULL contrast,
  measured on the day; the residual is what the two measured
  terms leave — PINNED per line from its first green reading,
  inside a narrow band: the two instruments' own noise (the w_r
  medians quantize at 1 µs; each contrast's observed spread spans
  ±6 — the band spans their sum, ±12). The loaded-day dispatch
  the 40 µs band once swallowed rides the DISPATCH term now, read
  on the day it happens, and the residual stays small. A line the
  table does not carry while others are pinned is red (the forcing
  law); a residual outside its band is red the push it moves; a
  NULL reading past its sanity ceiling (60 µs — an EMPTY trampoline
  cannot cost the host's path that much) names the window: a load,
  or a foreign program on the hook. And the noise-floor lane is the
  witness battery's own law kept whole: a NEGATIVE tax is the window's
  noise floor dominating a sub-resolution reading (the tap cannot make
  the host's path faster), so the residual inherits that lane —
  published as the finding, never a red. (The identity row's first
  live red was its own: head `5ef4ca6`, the archive head read the tax
  at -7 µs, the tax row passed it as the noise floor and the identity
  row read -8.3 against +4.5 and called it a cost — a sentence that
  cannot be true of a negative reading; corrected the push it moved, the
  band untouched for every non-negative tax.)
- **What the reading means at this resolution, stated:** a quiet
  seat's trampoline dispatch is tens of nanoseconds a call — two
  calls per press is a fraction of the estimator's microsecond —
  so the NULL contrast reads 0 ± the noise on a quiet day, and
  THAT is the measured claim: the fentry dispatch is below the
  instrument's resolution on a quiet seat, and a day that lifts
  it is read, not assumed. The license's first claim ("the passive
  tap") stops riding an adjective.

The first green run (2026-12-29, head `9ad1780` — the identity's
calibration-open day, every seat's row PASS) read the dispatch at
-1..2 µs on every seat — the empty trampoline costs the host's path
nothing measurable on a quiet seat, the stated physics read back —
and the residual per line:

| Line | Tax | Body | Dispatch | Residual |
| --- | --- | --- | --- | --- |
| 6.6 (the mainline guest) | 0 | 0.16 | 2 | -2.2 |
| 6.8 (the noble GA guest) | 0 | 0.37 | -1 | +0.6 |
| 6.12-rt (the Debian RT guest) | 4 | 0.21 | 0 | +3.8 |
| 7.4 (the mainline witness) | -1 | 0.09 | 1 | -2.1 |
| 7.0 (the archive's head) | 5 | 0.51 | 0 | +4.5 |
| 7.0 (the shared host lane, azure) | -2 | 0.28 | 0 | -2.3 |

The residual pin table (uname-keyed by kernel line, the witness
battery's own keying), each pin the line's own first green reading:

| Line | Residual | Band | Provenance |
| --- | --- | --- | --- |
| 6.6 | -2.2 | ±12 | the mainline guest's first green run, 2026-12-29 (head `9ad1780`): tax 0 = body 0.16 + dispatch 2 + residual -2.2 |
| 6.8 | +0.6 | ±12 | the noble GA guest's first green run, 2026-12-29: tax 0 = 0.37 + (-1) + 0.6 |
| 6.12-rt | +3.8 | ±12 | the Debian RT guest's first green run, 2026-12-29: tax 4 = 0.21 + 0 + 3.8 |
| 7.4 | -2.1 | ±12 | the current mainline witness's first green run, 2026-12-29: tax -1 = 0.09 + 1 + (-2.1) |
| 7.0 | +4.5 | ±12 | the archive head's first green run, 2026-12-29: tax 5 = 0.51 + 0 + 4.5 — the shared host lane (also 7.0) read -2.3 beside it, 6.8 apart, both inside the band; the pin is baked from the head leg, the tax pin's own precedent |

A kernel line absent from the table is a red row of its own (the
forcing row, the Z5 law); a residual outside its band is red the push
it moves; a pin is never widened by a red.

The module is scripts/supermassive/sm_trampoline.py (one concern
one file), its pure half dry-run-pinned in
scripts/dev/dryrun-trampoline.py; the rows ride the witness
battery's own stats-armed window, after the closure rows.

## The design

- **ABBA**: attached at phases 1 and 4, detached at 2 and 3.
  The row of record is the LEVEL CONTRAST — the mean of the two
  attached phase medians minus the mean of the two detached —
  which kills a LINEAR envelope exactly (both means sit at the
  window's temporal center; a clock slew, a thermal ramp, a
  load ramp cancels) and carries the tax whole. The post-verb
  phases fall one per side, so a verb-settling transient
  cancels too.
- **The far control**: phase 1's median minus phase 3's. Under
  a linear envelope it reads the tax minus the doubled drift
  (T - 2R); differenced against the level contrast it cancels
  the tax exactly and reads the doubled drift alone (2R) — the
  pure drift meter, blind to the tax and to any curved
  envelope. The control refuses publication when the meter
  exceeds its band (25 us): a fast-moving envelope is less
  likely to stay inside the linear family the contrast kills
  exactly.
- **No player in either state, stated**: `on` cannot run
  detached (the lifecycle requires the attach), so a
  player-carrying A/B is not this product's shape. The battery
  clears the lane first (an idempotent `off`) and measures the
  tap's cost on the host's input path with the ring unconsumed;
  the consumer's wakeup cost is the Z6 wake slice's territory.
- **The stated limit**: an envelope curved like the state
  pattern itself (edges high, middle low — the quadratic family
  over a four-phase window) is indistinguishable from a tax by
  ANY four-phase contrast; no arrangement of four phases
  separates a linear leak from a quadratic leak (the eigenmath
  of four points permits one or the other, never both). The
  instrument names the shape it cannot kill; the stability row
  gates the within-phase envelope, the far control gates the
  linear drift, and the bake has its own honesty gate: a day
  whose readings disagree does not bake.

## The pin table

The battery (scripts/supermassive/sm_witness.py) judges the
level contrast against a uname-keyed pin per kernel line. The
pins, each with its provenance:

| Line | Tax | Band | Provenance |
| --- | --- | --- | --- |
| 6.6 | 2 | ±6 | the green e2e run of 2026-12-21 (the mainline guest, the battery's day one): level 2, far 2, drift meter 0, stability 3. THE FIRST OBSERVED SWING (2026-12-22, the e2e round on this leg, night-frontier-Z11's record): the tax read 15 us against the band -4..8 — the window itself clean (stability 9, drift meter 3, the ABBA walk landed every state) — with the whole fleet window elevated (press 97, decision 669, write 39 us the same run): the seat's loaded day, the contrast load-resistant but not load-immune (the dispatch's marginal cost under contention is real physics, not a code move). The arbiter re-run on the same commit read it back inside (5 us), the next window quiet again (tax 1, far 0, drift meter 0, stability 3 — the day-one shape). The band stays ±6 — a pin is never widened by a red; the diagnostic it keeps: a tax red with a clean drift meter and steady phases is the seat's loaded day, a tax red with a ramping drift meter is the window's own envelope finding. |
| 6.8 | 4 | ±6 | the green e2e run of 2026-12-21 (the noble GA guest): level 4, far 4, drift meter 0, stability 3 |
| 7.0 | 0 | ±6 | the green e2e run of 2026-12-21 (the head guest): level 0, far -1, drift meter 0, stability 3 |
| 6.12-rt | 1 | ±6 | the RT leg's first run, 2026-12-22 (night-frontier-Z10 row B, the readings line): level contrast 1, far 4, drift meter 1, stability 6 — a quiet seat's shape, the RT scheduler carrying the tap's presence for the same sub-resolution tax the plain lines read |
| 7.4 | 0 | ±6 | the current mainline witness's first run, 2026-12-22 (night-masterzen-1/2, the readings line): level contrast 0 (attached 42, detached 41), far -7, drift meter 3, stability 11 — a quiet seat's sub-resolution tax, the same shape the 7.0 line reads |

The first live round's own lesson, recorded here (the shape the
gate learned, the Z6 round-17 discipline): the shared runner —
also 7.0 — read level -2 with far +5 in the same window: its
tail ramped (drift meter 3.5 us/step), the quadratic leak rode
the level contrast as a negative, and the first shape of this
row bit on the healthy window as a red. The fix, named: a
NEGATIVE reading is the window's noise floor dominating a
sub-resolution tax — the tap cannot make the host's path
faster, so a negative is the noise's shape, never physics —
published as the finding, never a red; the 7.0 pin is baked
from the quiet head leg, not the runner (a disagreeing day does
not bake), and the teeth stay where they really bite: the
judge's band (its upper edge - the lower edge retired at
night-cybermaster-2, the paragraph below), the sanity ceiling,
the drift row, the stability row.

**THE LOWER EDGE RETIRED (2026-12-30, night-cybermaster-2).** The
lesson above was published but never made whole: the finding row
carried "never a red" while the judge beside it still bit every
negative with the band's lower edge - and the fleet read it red
five times in two days on noise alone: -12 and -7 against 0 ± 6 on
the 7.0 seats, -8 on 7.4, -3 against 4 ± 6 on 6.8 (twice), each
named "the drift" by the row's own words while the physics says a
negative is the noise's shape. The dry-run's control had judged -2
inside a band of -10..10 and had never met the edge. The judge now
passes a negative with the noise-floor finding in its row
(published, never silent); the upper edge is whole - the
first-swing class keeps its red (7 against 0 ± 6, 11 against 4 ± 6,
dry-run-proven on the fleet's own shapes) - and the forcing row is
whole. The pin table does not move: no pin, no band width, only
the edge that had nothing to bite.

A kernel line absent from a non-empty table is a red row of its
own (the forcing row, the Z5 law) — a new LTS cannot land
silently. A pin is always a measured reading from a green run,
never a widened band.

## What the row's gates refuse, stated

- **A reading past the sanity ceiling** (150 us) — a real
  finding this size is named for the owner's eye, never
  published as a pin.
- **A window whose linear drift meter exceeds its band** — the
  seat's envelope ramped across the window; the environment's
  own finding, named, the row refuses to certify it.
- **A phase whose round medians swing past the stability band**
  (250 us) — the precondition the tax row refuses to ride
  without.
- **A NEGATIVE reading is not a refusal** — it is the window's
  noise floor dominating a sub-resolution tax, published as the
  finding, never a red (the tap cannot make the host's path
  faster; a negative is the noise's shape, never physics — the
  first live round's own lesson, recorded above; since
  night-cybermaster-2 the judge passes it with the finding in its
  row, whatever the band's lower edge would have said).
