<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

  A LIVING DOC: the pin table moves with every measured push; the
  discipline for each entry is in RULES.md. Nothing below is a
  guess — every number is a measured live reading named with its
  seat, or it is not here.
-->
# The latency physics ledger (night-frontier-Z6)

The estate publishes the propagation physics of one press on
every seat, every push: the chain from the kernel's own stamp on
the injected keydown (the moment `input_event()` ran — the very
call the fentry tap hooks) to the kernel's own stamp on the
virtual touchscreen's down frame, decomposed hop by hop and
pinned per kernel line. This ledger carries the pins, their
provenance, and the honest shapes the battery refuses to pin.

## The six quantities, and what each one measures

All six ride microseconds. The first two are kernel-stamped at
BOTH ends (the input core's own clock, the same domain, no
tracer in the window — the product's own numbers):

- **press** — the keyboard's KEY-event stamp to the touchscreen's
  down-frame stamp: the fentry body, the ring submit, the
  wakeup, the scheduler, the player's decision, the uinput
  write, and the frame's admission, one number, one clock.
- **release** — the hold bubble's keyup stamp to its lift-frame
  stamp: the release half, the same arithmetic.

The next four are the decomposition under the straced twin
window (the tracer's own log, `-tt` microsecond stamps, `-T` the
kernel's own measured duration per syscall):

- **wake** — the keyboard stamp to the player's poll return (the
  bridge offset sampled at the press, the only cross-domain hop).
- **decision** — the poll return to the touchscreen write entry
  (a same-log difference: the tracer's stamps share one domain,
  and the slew between them is below the stamp's own floor).
- **write** — the frame write's own measured duration (the
  kernel's answer, not the tracer's guess).
- **deliver** — the write's return to the frame's kernel stamp
  (the bridge offset sampled at the frame's landing).

## The pin table

The battery (scripts/supermassive/sm_latency.py) judges the
MEDIAN of the clean records (the max rides the detail — the
outlier's honesty is the observed lane) against a uname-keyed
pin per kernel line. The pins, each with its provenance:

| Line | write | deliver | Provenance |
| --- | --- | --- | --- |
| 7.0 | 44±35 | 22±30 | RE-CALIBRATED (night-cybermaster-2, 2026-12-30): the write pin and band are the population calibration's — the section below carries the population, the decision and what it costs; the day-one provenance follows. The green runs of 2026-12-21 (rounds 10-17). THE PIN TABLE'S HONEST SHAPE: the CI fleet's hourly load swings the absolute propagation medians 19..217 us across one day's green runs (the press row bit three times — each bite a fleet swing, not a regression), so only the quantities that NEVER swung on any leg any round are pinned (write 19..31 us, deliver -4..48 us, and the closure row keeps its own inline 250 us agreement band), and press/release/wake/decision publish their readings every push, unpinned until a calmer envelope. The wake is bimodal by the loop's own shape (a blocked poll ~150-190 us, an already-readable ring ~3 us). The deliver slice crosses zero by design: the kernel stamps the frame's admission INSIDE the write, before the write returns. AMENDED 2026-12-22 (night-frontier-Z11): the never-swung claim met its first exception — write itself, on the 6.8 seat, a whole-window load day; the record and the reading live in the 6.8 row. |
| 6.8 | 44±35 | 14±25 | RE-CALIBRATED (night-cybermaster-2, 2026-12-30): the write pin and band are the population calibration's — the section below; the day-one provenance follows. The green e2e runs of 2026-12-21 (the noble GA guest): write 19..28, closure 1. THE FIRST OBSERVED SWING OF A PINNED QUANTITY (2026-12-22, the e2e round on this leg, night-frontier-Z11's record): write median 51 us (max 98) against the band 13..33 — red named the push it moved — with the whole window elevated together (press 91, release 116, wake 65, decision 562): the seat-load signature, not a code move. The failed job's re-run on the same commit judged green (the next run's verdict was the arbiter that day — a human click, now a law: the seat-load witness and the arbiter below, night-frontier-Z16). The band stays 13..33 — a pin is never widened by a red; the row remains the gross-regression sentinel, and the diagnostic it keeps: a write red with the propagation medians calm is the regression shape, a write red with the whole window elevated is a seat-load day. THE DAY THE CLICK RAN OUT (2026-12-29, the night-cafe-7 pushes, before the witness landed): the 6.8 e2e seat read write 44, 38 and 64 us on three attempts of one head, every other probe and seat green each time, and the Supermassive host lane read 176 us once against its 25 pin — the arbiter was the re-run click, four times. |
| 6.6 | 44±35 | 20±30 | RE-CALIBRATED (night-cybermaster-2, 2026-12-30): the write pin and band are the population calibration's — the section below; the day-one provenance follows. The green e2e runs of 2026-12-21 (the mainline guest): write 25..38, closure 1 |
| 6.12-rt | 44±35 | -2±30 | RE-CALIBRATED (night-cybermaster-2, 2026-12-30): the write pin and band are the population calibration's — the section below; the day-one provenance follows. The RT leg's first run, 2026-12-22 (night-frontier-Z10 row B, the readings line): write 26 us, deliver -2 us, closure 1 us; press 35, release 46, wake 142, decision 418 us published unpinned (the fleet-swing discipline; the RT wake shape stays the observation it is). Bands mirror the 7.0 entry's. |
| 7.4 | 44±35 | 0±30 | RE-CALIBRATED (night-cybermaster-2, 2026-12-30): the write pin and band are the population calibration's — the section below; the re-bake's provenance follows. RE-BAKED (night-cybergym-1, 2026-12-22): the line's calm-day write cost settled from the first run's 36 us to the plain lines' own floor — 23 us on the push and 23 again on the arbiter re-run (a repeated reading, the seat's shape; 26 in between, the fleet's swing). The pin follows the repeated measured reading; the day-one 36 stays the named history, and a loaded day above the band rides the arbiter. Deliver unchanged from the first run's 0 us. |

A kernel line absent from a non-empty table is a red row of its
own (the forcing row, the Z5 law) — a new LTS cannot land
silently. A pin is always a measured reading from a green run,
never a widened band — and a calibration rides the LOGGED
population with its provenance (the retune lane the arbiter's own
section names), never a red: the write row's band is the
population calibration's since night-cybermaster-2 (the section
below).

## The seat-load witness and the arbiter (night-frontier-Z16, move 1)

The arbiter that told a code drift from a seat's load was a human
clicking re-run. It is a law now (`scripts/supermassive/sm_seatload.py`,
the straced window of `sm_latency.py` riding it), in two halves:

- **The witness reads the seat, never the code.** Around the
  straced ladder the battery samples the kernel's own PSI
  (`/proc/pressure/cpu`, v4.20+), the guest's own steal accounting
  (`/proc/stat`'s steal column — the cloud seat's host-contention
  witness), and the scheduler's accounting for the measured pair —
  the tracee (the daemon under the tracer) and its tracer, their
  `/proc/<pid>/schedstat` runqueue wait against their run time. A
  source that does not read is named absent, never a zero.
- **The arbiter, non-widening.** A red median with a CALM witness is
  the regression shape and stays red — never re-sampled (a re-sample
  could wash a real drift out by luck). A red with an ELEVATED
  witness is a SEAT-LOAD FINDING, published as such and never
  silently green: the battery re-samples inside its own window,
  bounded (two re-samples at most), each gated by the witness — a
  re-sample under a load again does NOT judge; only a calm
  re-sample's median decides, in band (the row passes WITH the
  finding: the first reading and the witness numbers named in the
  row) or out of band (the red stands as the regression shape). A
  seat that never calms inside the bound leaves the row red with
  the trail named — the human re-run remains the arbiter for THAT
  seat. An absent witness never opens the gate: no witness, no
  re-sample.

The thresholds are a FIRST CUT from the physics, not a fleet
calibration, published with every window (the readings lines the
pins themselves ride): steal above 2% of the seat's CPU budget over
the window; the pair's runqueue wait share above a half; PSI's
"some" avg10 at or above 1%; PSI's "some" total above 1% of the
window's wall. Any one source above its line is a load, and the
source is named. The readings the fleet logs after this push are
the calibration's provenance; a threshold retunes from them the
way a pin does, and a red never widens a band.

The instrument can fail: the dry-run (`scripts/dev/dryrun-seatload.py`)
drives the real parsers over synthetic proc files (the calm and the
loaded seat, each source alone, the absent and the malformed shapes
— the dry-run's own first run caught the steal column counted
twice, the aggregate and the per-cpu rows summed together), the
arbitration table over synthetic trails (a calm red never
re-samples, a calm in-band re-sample passes WITH the finding, a calm
out-of-band re-sample fails, a seat that never calms fails with its
trail, the band deciding to the microsecond on both edges), and the
battery's own loop over a scripted seat — one window on a calm
seat, exactly three on a seat that never calms, the gate shut on
every loaded re-sample.

## The first live reading named the fourth source (night-frontier-Z16, move 1 — the instrument half)

The first head to carry the witness (`7fe57a4`, 2026-12-29 — one run,
one binary, six seats) read as follows:

| seat | steal | wait share | PSI some avg10 | write median (us) | pin (band) | the tracer's own perturbation (us) | verdict |
|---|---|---|---|---|---|---|---|
| host lane, 7.0 azure | 0.00% | 0.01 | 0.59% | 18 | 25 (13..37) | 219 | pass |
| 6.8 guest | 0.00% | 0.01 | 0.23% | 22 | 23 (13..33) | 302 | pass |
| 6.12-rt guest | 0.00% | 0.01 | 1.01% | 23 | 26 (14..38) | 235 | pass |
| 7.4 guest | 0.00% | 0.01 | 0.28% | 26 | 23 (11..35) | 265 | pass |
| the archive's head | 0.00% | 0.01 | 0.58% | 30 | 25 (13..37) | 398 | pass |
| 6.6 guest | 0.03% | 0.00 | 0.38% | 63 (max 281) | 28 (16..40) | 750 | red, the books calm |

The 6.6 red: the three kernel books read INSIDE the green seats' own
range, the straced write median read twice the pin, and the product
bytes were every green seat's own (the head's diff was the battery and
its docs — the e2e seats built the same code). The arbiter judged as
its law said — calm witness, the regression shape, never re-sampled —
and the verdict was honest and wrong about the cause: the seat was
loaded in a way the guest's books cannot see. A strace-mediated
duration is the tracee's syscall plus two scheduler handoffs (the
syscall-entry stop to the tracer's wake, the exit stop to its wake
again), and the host's sub-millisecond scheduling latency between
them sits below the guest's steal accounting (the paravirt steal
clock's own granularity), below PSI, and below the measured pair's own
schedstat — the guest's runqueue saw them run (484 µs waited against
177,839 µs run) while the host kept scheduling them slowly. The
reading that DID see it was already in the log as provenance, never
judged: the tracer's own perturbation of the press — the straced press
median against the same run's untraced one — 750 µs on the red seat
against 219..488 µs on every green seat of two runs.

So the witness carries a fourth source, the INSTRUMENT's own: each
window's straced press median against the run's untraced press median,
joined to the kernel books before the witness speaks (the readings NOTE
carries all four). It is the quantity a straced row actually rides —
the tracer's ping-pong is the floor of every `-T` duration — and it is
independent of the code under test to first order: the same run, the
same code, traced against untraced, the product's own propagation
cancels at the medians; a code that adds syscalls per press moves the
allowlist's pin, not this one's. The threshold is a first cut with the
two runs' readings on either side of it: 600 µs (219..488 green, 750
red), and the same law rides it — a red under calm books and an
elevated instrument is a seat-load finding, re-sampled under the calm
gate, published, never silent; a seat whose instrument never calms
leaves the red standing with its trail; the instrument at its line is
not over it. The dry-run grew the shape: the 6.6 reading itself (calm
books, the instrument alone names the load), the green range reading
calm, the threshold edge, an instrument-only readable window (never
ABSENT while it reads), and the loop's own 6.6 shape — a red under calm
books re-samples and passes WITH the finding, a never-calming
instrument leaves the red standing, the readings NOTE carrying the
instrument's number beside the books.

What the day's reading does not change: the band. The 6.6 write pin
stays 28 (16..40) — the seat's red is a finding, not a re-pin, and the
arbiter never widened. The three kernel books stay too: a guest-side
load (the seat's own tenants, its own runqueue) is theirs to name; the
instrument names the host's.

## The witness's own blind spot, named (night-frontier-Z16, the day after the instrument half)

The first head to carry the landed residual pins (`278ae1b`) read the
6.12-rt e2e seat red on the write cost through its whole trail: 66 µs
against the pin 26 (band 14..38) in the first window — elevated,
re-sampled twice under a calm witness, the calm re-samples still red —
"the regression shape stands", the law whole, the human re-run the
arbiter for that seat. What makes the reading worth recording: the
untraced window was calm (press 31 µs, decision 314 µs) and all four
sources read calm on the re-samples (steal 0.03 % of the budget, wait
share 0.01, PSI some avg10 0.85 %, the instrument's perturbation 452 µs
— inside the green range's upper end) while the STRACED WRITE ALONE
read two and a half times its pin. The same seat read 23 µs green on
the previous full run with byte-identical product code (the head's
diff was the residual table and its docs). So a fifth shape exists:
the straced write inflating on its own while the untraced path, the
kernel books and the instrument's ping-pong all stay calm — a
tracer-mediated write cost has a noise floor of its own on an RT guest
(the write's kernel work under an RT scheduler on a throttled vCPU is
a candidate, not a finding). The thresholds do not move on a red: the
reading is published here with its provenance, the band stays 14..38,
and the next run judges the seat — never a re-pin, never a wider band.

The same run's archive-head seat (7.0) read the witness tax at 7 µs
against 0 ±6 — the first-swing class the witness tax ledger records
(a loaded seat pays the dispatch on every write), red by one
microsecond; the same law.

**THE LOADED MORNING (2026-12-29, 07:10–08:30 UTC).** Across five
heads with byte-identical product and latency code (the diff since the
all-green `9ad1780`: the residual table and its docs), the straced
write median read red on one or two seats per head while every witness
source read calm and the untraced window rode its usual medians — "the
regression shape, never re-sampled", the arbiter's verdict whole every
time:

| head (UTC) | seat | write (µs) | pin (band) | press (µs) | the instrument (µs) | the other sources |
|---|---|---|---|---|---|---|
| `278ae1b` (07:12) | 6.12-rt | 66 | 26 (14..38) | 31 | 452 | steal 0.03 %, wait 0.01, PSI 0.85 % |
| `b297e4c` (07:38) | 6.6 | 52 | 28 (16..40) | 38 | 494 | steal 0.00 %, wait 0.01, PSI 0.77 % |
| `b297e4c` (07:38) | 7.4 | 38 | 23 (11..35) | 51 | 409 | steal 0.00 %, wait 0.01, PSI 0.42 % |
| `b297e4c` (07:38) | 6.8 | 39 | 23 (13..33) | 52 | 336 | steal 0.00 %, wait 0.01, PSI 0.42 % |
| `b43ae5e` (07:50) | 6.8 | 42 | 23 (13..33) | 95 | — | the closure read 32 µs beside it |
| `5927573` (08:06) | 6.8 | 52 | 23 (13..33) | 43 | 461 | steal 0.00 %, wait 0.01, PSI 0.33 % |
| `5927573` (08:06) | the host lane, 7.0 azure | 40 | 25 (13..37) | 12 | 426 | steal 0.00 %, wait 0.00, PSI 0.16 % |
| `cf22a87` (08:26) | 7.4 | 43 | 23 (11..35) | 44 | 334 | steal 0.00 %, wait 0.01, PSI 0.26 % |

The class moved from seat to seat (the 6.8 noble seat three heads
running, then the bare-metal host lane itself, then 7.4) while the other
seats read inside their bands on the same heads; every one of them read
its write row green at 06:49 on `9ad1780`, the same code. So the
morning's VM and runner
hosts were the load, and the straced write cost — the tracer-mediated
duration — is the quantity that carries it first: 1.5..2.5× its pin
with the untraced press barely lifted and the instrument's
perturbation inside the green range's own span (219..488 µs). This is
the day the witness's first cut does not see: four sources, all inside
their thresholds, a write at twice its pin. The thresholds stay (a red
never retunes them; a retune rides logged readings with provenance,
and the eight reds of this morning are the provenance the next
calibration weighs), the bands stay, and the arbiter for that morning
is the law's own last word — the human re-run, today a fresh push (the
lane re-run endpoint answered 404 on every run it was asked of through
the morning, past the lag the helper documents; the credential file is
this morning's own — the helper re-saves it on each successful push —
so the 404 was never a permission change on this side).

Two findings this morning leaves for the next calibration, as rows
with their own readings, never a retune on a red:

- the tracer-mediated write cost has a noise floor of its own on a
  loaded host — the RT guest and the bare-metal runner alike;
- a source that reads the tracer's cost of a CHEAP syscall in the same
  window (the daemon's own bpf lookups, whose kernel work is constant)
  would tell the tracer's ping-pong from the write's own kernel work.

The same morning read the arm64 runner's hold-gap timing probe red
(`cf22a87`: the touch 29 ms past the key's 120 ms hold, gaps 143..149
ms) — the arm64 fleet's load the same way, the lane the owner's rule
names ("if GitHub's arm64 runner does not support it, skip it").

**THE SAME EVENING (2026-12-29, 09:45–10:20 UTC), the night-cafe-8
heads.** Three heads whose diff is the set-master's own scene and the
theme enum — not one byte of the tap, the player's touch lane or the
batteries — read the same class, one seat a head and then two, every
witness source calm and the arbiter's verdict whole each time ("the
regression shape, never re-sampled"):

| head (UTC) | seat | write (µs) | pin (band) | press (µs) | the other sources |
|---|---|---|---|---|---|
| `da3d1d1` | the archive's head, 7.0 | 46 | 25 (13..37) | — | wait 0.02, PSI 0.38 % |
| `8f04390` | 7.4 | 40 | 23 (11..35) | — | wait 0.01, PSI 0.34 % |
| `a3cc620` (10:20) | the archive's head, 7.0 | 51 | 25 (13..37) | 58 | PSI 0.73 % |
| `a3cc620` (10:20) | 6.8 | 51 | 23 (13..33) | 58 | steal 0.00 %, wait 0.01, PSI 0.49 %, the instrument 452 µs |
| `d9f4380` (10:40) | 6.8 | 52 | 23 (13..33) | — | the witness tax -3 µs against the pin 4 (band -2..10) red on the same seat - the first-swing class above |
| `dd93083` (10:52) | 6.12-rt | 46 | 26 (14..38) | 61 | the witness tax 7 µs against 0 ±6 on the same seat, inside the first-swing class |
| `60ae764` (11:00) | the host lane, 7.0 azure | 38 | 25 (13..37) | 21 | wait 0.00, PSI 0.38 %, the instrument 294 µs; the witness tax 1 inside |
| `60ae764` (11:00) | 6.6 | 42 | 28 (16..40) | 50 | the witness tax 2 inside |
| `60ae764` (11:00) | the archive's head, 7.0 | 53 | 25 (13..37) | 82 | the witness tax -12 µs against 0 ±6 - the loaded seat's second quantity |
| `01a953b` (13:45) | 7.4 | 52 | 23 (11..35) | — | steal 0.00 %, wait 0.01, PSI 0.50 %, the instrument 484 µs - and the SAME push read the bare-metal host lane GREEN (the root Supermassive's row back inside its band), the rotation's other side |
| `6697c07` (14:05) | 7.4 | — | — | — | the WRITE row green on the same seat that was red at `01a953b`; the seat's red moved to the WITNESS TAX row (7 µs against the pin 0, band -6..6) - the first-swing class the witness tax ledger records, one microsecond past the band edge, the load rotating rows within the seat |
| `8100920` (14:16) | the whole fleet | — | — | — | ALL THIRTEEN LANES GREEN on the same bytes - the E2E's 7.4 seat back inside every band (the write and the tax both), the Supermassive host lane green, Miri green: the rotation the class predicts, read whole. The evening's reds stand recorded as the fleet's load; no band moved to win this row - the window moved, not the pin |
| `1f1a969` (14:3x) | 6.8, 7.4 | 50, 40 | 23 (13..33), 23 (11..35) | — | the evening's load widened with the hour: two seats at once again, the write row on both and the witness tax's first-swing on 6.8 beside it (11 against 4, band -2..10; the residual identity +13.5 against its +12.6 edge) - every witness source calm, the bytes the 13/13-green window's own, an hour later on the clock. The class's whole evening shape, read again |
| `baf3c13` (15:39) | 6.12-rt | 66 | 26 (14..38) | — | the night-cafe-9 landing head - three product changes to the scene's theme data, the drag's state machine and a systemd unit, not one byte of the tap or the touch lane - and this window's witness NAMED the load itself: PSI some avg10 1.20 percent, at or over the 1 percent line, the pressure visible for the first time in the class's record - twelve of thirteen lanes green, the red the ledger's own diagnosis read aloud by the witness |
| `56ca25d` (15:59) | 6.8, 7.4 | 35, 52 | 23 (13..33), 23 (11..35) | — | the landing recording's own docs-only window - the tenth window's double-seat shape back (the write row on both), every witness source calm this time (steal 0.00 %, wait share 0.01, PSI 0.37 % and 0.49 % - under the 1 % line the landing window crossed), and the 6.12-rt seat that carried the landing's red back inside its bands: the rotation the loaded-seat class predicts, read on bytes the landing head's own |
| `b21eb6e` (16:37) | 7.4 | 50 | 23 (11..35) | — | the recording's own docs-only window - the double seat unwound to one: the 6.8 seat back inside its bands (two us past the edge the window before), 7.4 alone holds the write row (50 us against 23, max 111), every witness source calm (steal 0.00 %, wait share 0.01, PSI 0.49 %, the tracer's perturbation 446 us) - the loaded-seat class rotating out seat by seat on the landing head's own bytes |
| `807844e` (16:48) | the archive's head | 38 | 25 (13..37) | — | the follow-on recording's own docs-only window - the rotation moved seats again: 7.4 back inside its bands (50 the window before), the archive's head alone holds the write row at ONE us past the edge (38 against 25, band 13..37, max 65), every witness source calm (steal 0.00 %, wait share 0.03, PSI 0.52 %, the tracer's perturbation 477 us) - the readings converging on the bands window by window (66, 52/35, 50, 38), the loaded-seat class draining with the hour |
| `06710c9` (17:00) | 6.8, 6.12-rt | 40, 41 | 23 (13..33), 26 (14..38) | — | the wave came back two seats wide: the archive's head that read ONE us past the edge went green, 6.8 and 6.12-rt hold the write row instead (40 against 23 band 13..33 max 44; 41 against 26 band 14..38 max 78), every witness source calm (steal 0.00/0.03 %, wait share 0.01, PSI 0.26/0.95 %) - the evening's load waves, it does not drain linearly: the night-cafe-8 shape read again on the landing head's own docs-only bytes |
| `52606b4` (17:12) | 6.8 | 39 | 23 (13..33) | — | the wave narrowed to one seat again: 6.12-rt back inside its bands, 6.8 alone holds the write row (39 against 23, band 13..33, max 107), every witness source calm (steal 0.00 %, wait share 0.01, PSI 0.28 %, the tracer's perturbation 383 us) - the seat-load class holding the same row it always holds, on the landing head's own docs-only bytes |
| `c59d8eb` (17:22) | 6.6, 7.4 | 42, — | 28 (16..40), — | — | the rotation's seats moved again: 6.8 green, 6.6 holds the write row at two us past the edge (42 against 28, band 16..40, max 51), and 7.4's red moved to the WITNESS TAX row (-8 against the pin 0, band -6..6 - the first-swing class beside a green write), every witness source calm on both (steal 0.00 %, wait share 0.00, PSI 0.24 %) - two documented classes sharing one window, the wave still rotating on the landing head's own docs-only bytes |
| `af667c7` (17:35) | 7.4 | 37 | 23 (11..35) | — | the window the estate's gates caught the recording's own hand: 7.4's write row read 37 against 23 (band 11..35, two us past the edge, max 73, witnesses calm at PSI 0.29 %), 6.6 and the witness-tax row back inside their bands - and two GATE lanes red on one cause, the U+2212 the audit's witness-tax paragraph carried (the [7] language gate names it; the tap build lane's embedded gate read the same two lines, the tap itself 24 passed 0 failed) - the character fixed to the ASCII hyphen the record already uses, the fix riding this very recording |
| `0e7d0a2` (17:50) | the archive's head, 6.8 | 50, 55 | 25 (13..37), 23 (13..33) | — | the charset fix verified by the fleet itself: the Gate-keepers wholesale and the tap build lanes back green with the ASCII hyphen's first push - and the E2E wave rose again (7.4 green, the archive's head 50 against 25 band 13..37 max 102 and 6.8 55 against 23 band 13..33 max 140, every witness source calm: steal 0.00 %, wait share 0.01/0.02, PSI 0.69/0.41 %) - the evening's load still waving across the seats on the landing head's own docs-only bytes |
| `9b1ee80` (18:04) | 6.12-rt, 6.8 | 50, — | 26 (14..38), — | — | the night's last watched window: 6.12-rt holds the write row at 50 against 26 (band 14..38, max 91) with the witness ELEVATED again (PSI some avg10 1.10 percent, at or over the 1 percent line - the load named a second time tonight), and 6.8's red sits on the witness-tax row (-3 against the pin 4, band -2..10, the first-swing class, its write green) - two documented classes, one wave, the fleet's evening load holding the rotation on the landing head's own docs-only bytes |
| `b873ea7` (18:16) | the archive's head | 53 | 25 (13..37) | — | the window after the standing state was written, recorded a day later from the owner's own screen - and the session's closing report had misread it (only the first FAIL annotation was read, the write called green): the window's own verdict read TWO rows red on one seat, the write 53 against 25 (band 13..37, max 115) and the witness tax 7 against 0 (band -6..6, one us past the edge), every witness source calm (steal 0.00 %, wait share 0.01, PSI 0.59 %, the tracer's perturbation 550 us) - the eleventh window, the class unchanged, the correction recorded, not edited away |
| `fe3d9c4` (18:56) | the whole fleet | — | — | — | ALL THIRTEEN LANES GREEN on the rebrand's own bytes - the night-cybermaster-1 final push (the correction, the oQs-ZADC rebrand, the oQs-BW1 bot, and the night's record: four commits) read FIFTY check-runs, every one SUCCESS, zero cancelled - the conclusion distribution read itself, never assumed - the compile-and-test proof a sandbox without a Rust toolchain could not run, carried whole by the fleet, and the first all-green window since the previous day's 14:16 UTC row |
| `8b57a7c` (19:10) | 7.4, 6.6 | 61, 50 | 23 (11..35), 28 (16..40) | — | the all-green window's own recording, read twenty minutes later on IDENTICAL product bytes (docs-only above fe3d9c4): the wave back two seats wide (7.4's write 61 against 23 max 148; 6.6's write 50 against 28 max 131), every witness source calm (steal 0.00 %, wait share 0.00/0.01, PSI 0.40/0.47 %) - the class the ledger has read all evening, on bytes the all-green window itself proved: the environment's wave, not a change's; no band moved, no re-sample, and this row closes the night's watch |
| `151e384` (20:17) | 6.8, 6.6, 7.4 | 42, 63, 47 | 23 (13..33), 28 (16..40), 23 (11..35) | — | the version-to fix's final window, read to every seat's last annotation row: the gates GREEN (the codespell fix proven by the fleet a third time this night), the chaos root lane green, the whole product battery green - and the wave three seats wide (the night's widest, all write-row, every witness calm: steal 0.00 %, wait share 0.01/0.02), the product bytes the all-green window's own, a tooling-and-docs-only diff - the environment's wave on a calm evening's own shape; no band moved, no re-sample |
| `92da057` (20:20) | the archive's head, 6.12-rt, 7.4 | 59, 56 to 39, 47 | 25 (13..37), 26 (14..38), 23 (11..35) | — | the final recording's own docs-only window, the last the day-one bands judged: the archive's head red at 59 against 25 (calm witness); the 6.12-rt seat red through its whole trail (56 under an elevated witness - PSI some avg10 1.21 %, the load named - then the calm re-sample at 39 still OUT of the old band); 7.4 red at 47; 6.8 and 6.6 green AT the bands' edges (33 against 13..33, 39 against 16..40); every other lane of the fleet green - the population the calibration below weighs, closed by its own last row |
| `b96c3ae` (21:01) | the archive's head | 44 | 44 (9..79) | — | the first window the calibrated band judged (the night-cybermaster-2 pushes: the trailer gate, the rename, the calibration, the storm dry-run): the write row GREEN on all five battery seats (6.8 at 33, 7.4 at 25, the archive's head at 44, 6.6 at 32, 6.12-rt at 32) and the host lane at 20 - and one seat red on ANOTHER row, the witness tax at -7 against the band's lower edge -6 (noise read red; the witness tax ledger's own paragraph, the lower edge retired the same night); twelve of thirteen lanes green |
| `875fb38` (21:33) | the whole fleet | — | — | — | ALL THIRTEEN LANES GREEN on the night's recording push (docs above the lower edge's retirement), every seat's annotations read to the last row: the write row green on all five battery seats (6.12-rt at 56 under an elevated witness - PSI some avg10 1.13 %, the load named - in band on the first window, the ordinary pass, no re-sample; 6.6 at 72, max 89, every witness source calm; 6.8 at 33; the archive's head at 25; 7.4 at 25) and the host lane at 20; the witness tax at 1, -4, 3, 1, -1; 174..175 probes a seat, 0 skipped, 0 failed. The 6.6 reading is the highest ever logged - six past the calibration population's own maximum of 66, inside the band by 7 us, red under the day-one band (16..40) - the envelope the population named, read one window wider |
| `304dae7` (12:5x) | the whole fleet | — | — | — | the first window on the Rust 1.101.0 bytes (night-cybermaster-3: the oQs Guard rename, the release page left to GitHub, the stable pin at 1.101.0 with every lane reading it from one file and Kani at 0.69.0) - ALL THIRTEEN LANES GREEN under the fleet's new name, the write row green on all five battery seats (6.12-rt at 27, 7.4 at 47, 6.8 at 35, the archive's head at 26, 6.6 at 20) against the calibrated band, the witness tax at 0, -1, 2, 0, 1 |

Seven heads, seven seats in turn (7.0, 7.4, 6.8 twice, 6.12-rt, then the
bare-metal host lane, 6.6 and the archive's head together on the
last), the same row every time; the last three heads are DOCS-ONLY
commits whose product bytes are the a3cc620 tree's own, so the red
cannot be a change's - the evening's load is the fleet's, and the
straced write is the quantity that carries it first - the morning's
sentence, read again, now on the host lane too. The seventh head
(`01a953b`, the Tron landing) carried one product change to the
theme enum's data rows only - not one byte of the tap, the player's
touch lane, the batteries or the latency lane's own code - and read
the root Supermassive lane GREEN on the same push: the seat that was
red at `60ae764` held its band two windows later on the same bytes,
the rotation the class predicts. The eighth window (`6697c07`, the
readings' own docs-only push) completed the rotation's picture: the
same seat's write row GREEN and its red moved to the witness tax's
first-swing class (7 against 0 ±6), the second documented
environment class the ledgers already carry - every product lane
green on every head, twelve of thirteen lanes in both windows, the
red a single seat's single row each time.

The same shape as the morning's, four reds on: the write alone, at
twice its pin, the untraced press at its usual median, the sources
inside their thresholds; the other seats green on the same heads
(the 6.6, 6.12-rt and 7.4 seats on `a3cc620` among them). This
table is the provenance the population calibration below rode, and
the two findings above still ride it.

## The population calibration (night-cybermaster-2)

The owner's word, the day after: a band too tight keeps the CI red
on every push, and a red lane on a release push is a failed release
- fix the band rules so the range is not over-tightened, dynamic
but still strict, inside the laws that stand. The laws that stand:
a band never widens at arbitration (the arbiter above, untouched),
a pin is never widened by a red, and a calibration rides LOGGED
readings with their provenance. The provenance is this ledger's
own tables.

**The population.** Sixty calm-witness `frame write cost` medians,
every one on bytes the all-green windows (`8100920`, `fe3d9c4`)
proved: the first witness head's six seats, the loaded morning's
eight rows, the evening table's rows, the individually logged prose
readings (the 6.8 first swing and its three attempts, the 7.4
re-bake's readings, the guest-seat swing of 2026-12-24) and the
`92da057` window. They read 18..66 us, median 43.5, sigma 11.4:

| line | readings | min | median | max | the day-one band | outside it |
|---|---|---|---|---|---|---|
| 7.0 | 14 | 18 | 43 | 59 | 13..37 | 11 of 14 |
| 6.8 | 16 | 22 | 43 | 64 | 13..33 | 15 of 16 |
| 6.6 | 6 | 42 | 51 | 63 | 16..40 | 6 of 6 |
| 6.12-rt | 8 | 23 | 48 | 66 | 14..38 | 7 of 8 |
| 7.4 | 16 | 23 | 40 | 61 | 11..35 | 12 of 16 |

Fifty-one of the sixty readings (85 percent) sat OUTSIDE the band of
the line they were read on. The day-one pins (23..28 us) were the
calmest day's floor, baked as a fine drift signal under a claim -
write never swings - that a day of readings falsified: the
tracer-mediated duration carries the host's scheduling first, the
blind-spot finding above, on every seat in turn. With five E2E
battery seats a push (seven, with the two host lanes), a band that
refuses six readings in six cannot be green; the lane was red on
one to three seats of every push from 07:12 to 20:20 on 2026-12-29,
on byte-identical product code, and the two "green" seats of the
last window sat ON the bands' edges (33 against 13..33, 39 against
16..40).

**The calibration.** Pin 44 us (the population's median, rounded -
itself a logged reading), band 35 us (three sigma, rounded up):
9..79 on every pinned line, pooled. The per-line medians (40..51
over 6..16 readings each) differ by less than the population's own
sampling spread, so one pin serves every line - the shape the
day-one table already had (23..28).

What it KEEPS: the row stays the GROSS-regression sentinel - a
tracer-mediated write at or past 80 us (near twice the fleet's
median) is red the push it lands; a reading under 9 us is an
instrument no longer seeing the write, red the same way.

What it COSTS, stated: a drift inside the envelope - tens of
microseconds of kernel work on the write path - is not this row's
to catch. The fine signal waits on an instrument that reads the
tracer's cost of a cheap syscall in the same window (the second
finding above) - and none rides the trace today: the ring is an
mmap'd ring buffer polled by fd, so no per-iteration syscall exists
to baseline the tracer against.

**Evaluated and refused: the dynamic center.** The second finding
suggests the instrument's own reading - the straced-against-untraced
press contrast, measured every window - as the tracer's cost. The
twenty-three individually logged pairs read Pearson r = 0.81
(r-squared 0.66): the physics is real, the same host handoffs
inflate both quantities, and the fitted line (write is about 4.5
plus 0.092 times the perturbation) leaves residuals of -11..+20 us.
A band that holds those residuals is a tenth to a third tighter
than the pooled band over the same population - at the price of a
one-day, twenty-three-pair model whose slope the naive handoff
count does not predict. Marginal gain, real model risk: refused,
and recorded here so the next calibration does not walk it blind.

**The proof.** `scripts/dev/dryrun-seatload.py` replays the whole
logged population through the real table and the real arbiter (the
population replay): every logged reading inside the calibrated band
on its own line and on every line; a write one past the top edge, a
doubling of the pin and the bare-metal host lane's loaded 176 us all
red under a calm witness, never re-sampled; a write under the floor
red as the instrument shape; the band deciding to the microsecond
on both edges; and the day-one bands' refusal of 51 of 60 read back
as the red day's cause. Ninety-five controls green. The fleet's own
verdict is the next window - the E2E seats on the calibrated band,
read to every seat's last annotation row.

**Not moved, stated.** The deliver pins (ten logged readings, 2..7
us, inside every line's band). The witness tax pins (the witness
tax ledger's own: its ten unbiased log readings top out at 6
against edges of 6..10 - thin, never a population; a first-swing
class that ledger already records; its judge's LOWER edge, which
read noise red five times, was retired the same night - that
ledger's own paragraph). The seat-load witness's
thresholds (a first cut with its own retune lane). The arbiter,
whole.

## The closure row's band

The chain's endpoints are kernel-stamped and its middle is
tracer-stamped; the two domains meet at ONE measured offset,
sampled independently at the press and again at the frame. Their
agreement — the closure row — rides a labeled engineering band of
250 us (stated as one, never a law): a clock step or a hard slew
between the two samples breaks it red with both offsets named,
and that red is the environment's own finding, published.

## What this battery refuses to pin, stated

- **The naive sum identity** — wake + decision + write + deliver
  reconstructed against the propagation's endpoints — is
  ALGEBRAICALLY TAUTOLOGICAL: the middle segments telescope, and
  any pairing closes the sum to zero by construction. An
  instrument that cannot fail is theater; it is refused the way
  the loom lane was refused — named, with the reason. The
  catching power lives in the segment bands (a mispaired poll or
  a lost record blows a slice wide past its band) and in the
  closure row's two independent offset samples.
- **The tracer's own cost** is published (the A/B observation:
  the straced median against the untraced median) and never
  pinned — an environment-dependent perturbation, the honest
  price of the decomposition window, named per push.
- **The compositor's wake pattern** stays the observed note it
  always was (the Z2 law). The poll return the chain pairs
  against is the wake that carried the record, named by the
  write that follows it — never a claim about the loop's
  cadence.
- **The coalescing shape** (the 100 ms fast phase's
  records-per-wake) is an observation, never a pin.

## The domain witness

Every press's keyboard stamp must land inside the battery's own
monotonic bracket around the injecting write — the empirical
proof that the input core's stamps ride the monotonic clock, the
claim every kernel-domain row stands on. It fails red the day
any kernel line changes its stamping clock, naming the finding
with the offset named.

## Rebuild

The pins move only through a commit that names the green run
they came from in this table. The battery's own rows carry the
readings every push:

    sudo scripts/supermassive/supermassive-test.sh --full \
        --binary target/release/zenictra

The day's readings line (the provenance lane) prints once per
leg, greppable from the run log.
