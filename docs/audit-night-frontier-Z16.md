<!--
  SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# audit — night-frontier-Z16 (2026-12-29)

The owner's two rows, as the task received them, each one commit and
each proven by its own instrument before it rode a seat:

1. **The seat-load witness and the non-widening arbiter** — the
   latency battery's reds were judged by a human re-run click; the
   kernel's own CPU pressure (PSI, `/proc/pressure/cpu`, v4.20+) and
   schedstat, independent of the tested code, become the witness:
   red + a calm witness = a regression (red); red + a lifted witness =
   a seat-load finding (published, never silently green); the
   re-sample bounded inside the battery, gated by a calm witness.
   "Today's arbiter is a human re-run click, not a law."
2. **The per-verb syscall floor certificate for the whole binary** —
   a floor derived per verb (attach/on/off/detach) from the estate's
   own device/map/program shape; "a system that does not name a
   floor is red (the shape of sm_economy)"; Z14 move 1 certifies only
   the touch lifecycle (K = 2), the other verbs had only name
   allowlists; `attach` runs as root — a security claim for
   due-diligence.

The owner's approval, in English: "I approve these so the project
deepens its quality and closes the gaps and residuals" (and, on the
arm64 runner: if GitHub's arm64/aarch64 runner does not support it,
skip it — do not go there). Every claim below names what it was
checked against.

## 1. The verification first

Before any code moved, the fleet's own logs were read, not assumed:

- **The day the click ran out** (the night-cafe-7 pushes, 2026-12-29):
  the 6.8 e2e seat read the write median red on three attempts of one
  head (44, 38, 64 µs against the 23 µs pin) while the Supermassive
  host lane read 176 µs once — four re-run clicks bought a green. The
  Z11 ledger had already recorded a swing one re-run could not clear.
- **The verbs' real lanes, read from the source**: `attach` (loader.rs)
  loads the object (the ELF's maps created, the program loaded), opens
  the link, pins the link, the program and every map, initializes the
  control plane, makes the pin directory, hands the directory and every
  pin to the desktop user and appends the attestation record; `on`
  opens the dropped, events and control pins, creates the one uinput
  device, writes the gate; `off` opens the control pin, closes the
  gate, rings the bell; `detach` unlinks every pin and removes the
  directory. The tap object's own shape was read from its ELF (the
  maps section's three OBJECT symbols by name, one program section).
- **What the allowlist battery did not pin**, stated in its own
  docstring: the COUNT of calls per name. A verb could skip a step of
  its own shape and every name would stay legal.

## 2. Move 1 — the witness and the arbiter (`7fe57a4`)

The design, two halves (`scripts/supermassive/sm_seatload.py`, the
straced window of `sm_latency.py` riding it):

- **The witness reads the SEAT, never the code under test.** Around
  the straced ladder the battery samples the kernel's PSI, the
  guest's steal accounting (`/proc/stat`'s aggregate line — the
  dry-run's first run caught the aggregate and the per-cpu rows summed
  together, a double count) and the scheduler's accounting for the
  measured pair (the tracee and its tracer, schedstat wait against
  run). A source that does not read is named absent, never a zero.
- **The arbiter, non-widening.** Red + calm = the regression shape,
  never re-sampled (a re-sample could wash a real drift out by luck).
  Red + elevated = a seat-load finding, published and re-sampled inside
  the battery (at most two re-samples, each gated by a calm witness —
  only a calm re-sample judges: in band the row passes WITH the
  finding, out of band the red stands). A seat that never calms inside
  the bound leaves the row red with its trail named. An absent witness
  never opens the gate.
- The thresholds a first cut from the physics (steal above 2 % of the
  budget, the pair's wait share above a half, PSI some avg10 at or
  above 1 % or its window share above 1 %).

The dry-run (`scripts/dev/dryrun-seatload.py`) drove the real parsers
over synthetic proc files, the load arithmetic to the digit, every
witness state, the arbiter's whole decision table, the band's edges to
the microsecond, and the battery's OWN loop over a scripted seat (61
`check()` controls at the first commit — the earlier "127" counted the
scripted loop's own PASS rows; the count is corrected honestly in the
ledger and the CHANGELOG).

### The first live reading named the fourth source (`d305fdc`)

The first head to carry the witness read on six seats in one run:

| seat | steal | wait share | PSI some avg10 | write median (µs) | pin (band) | the tracer's own perturbation (µs) | verdict |
|---|---|---|---|---|---|---|---|
| host lane, 7.0 azure | 0.00 % | 0.01 | 0.59 % | 18 | 25 (13..37) | 219 | pass |
| 6.8 guest | 0.00 % | 0.01 | 0.23 % | 22 | 23 (13..33) | 302 | pass |
| 6.12-rt guest | 0.00 % | 0.01 | 1.01 % | 23 | 26 (14..38) | 235 | pass |
| 7.4 guest | 0.00 % | 0.01 | 0.28 % | 26 | 23 (11..35) | 265 | pass |
| the archive's head | 0.00 % | 0.01 | 0.58 % | 30 | 25 (13..37) | 398 | pass |
| 6.6 guest | 0.03 % | 0.00 | 0.38 % | 63 (max 281) | 28 (16..40) | 750 | red, the books calm |

The 6.6 red: the three kernel books read INSIDE the green seats' own
range, the straced write median read twice the pin, and the product
bytes were every green seat's own (the head's diff was the battery and
its docs). The arbiter judged as its law said — calm witness, the
regression shape, never re-sampled — and was honest and wrong about
the cause: a strace-mediated duration is the tracee's syscall plus two
scheduler handoffs, and the host's sub-millisecond scheduling latency
between them sits below the guest's steal accounting, below PSI and
below the measured pair's own schedstat (the guest's runqueue saw the
pair run: 484 µs waited against 177,839 µs run — while the host kept
scheduling it slowly). The reading that DID see it was already in the
log as provenance and never judged: the tracer's own perturbation of
the press — the straced press median against the same run's untraced
one — 750 µs on the red seat against 219..488 µs on every green seat
of two runs.

So the witness carries a fourth source, the INSTRUMENT's own
(`sm_seatload.instrument`, joined to the kernel books in the window
loop before the witness speaks), threshold a first cut of 600 µs with
the readings on either side, the same law riding it. The band did not
move — the 6.6 write pin stays 28 (16..40): a finding is not a re-pin.
The dry-run grew to 72 controls.

## 3. Move 2 — the per-verb floor certificate (`fdde4e3`, `d37c7ca`)

The design (`scripts/supermassive/sm_floor.py`, its rows in the
allowlist battery's verb walk — the SAME unfiltered trace, no new
instrument):

- **The shape is DERIVED, never typed**: the maps and the program read
  from the tap's own ELF (the tracked prebuilt object the loader
  embeds, the parity gate's artifact; a SECTION symbol is not
  counted), the one uinput device the player creates (a named
  constant with its source named), the pin plane those imply (5).
- **The floors**: attach owes every map created, the program loaded,
  the link opened, every pin planted, the gate initialized, the
  directory made, the hand-over for the directory and every pin, the
  record's open and write; on owes every map pin opened, the gate-on
  write, the device born; off owes the control pin, the gate closed,
  the bell; detach owes every pin unlinked and the directory removed
  while the plane stands — an absent plane the honest no-op, named. A
  verb the table does not name, or an object that does not read, is
  red by law. One more row witnesses the plane after attach: the pin
  directory holds exactly the ELF's maps (by name), the program's pin
  and the link's.
- **The root verb's counted due-diligence picture**: every name in the
  closed set, every count at or above its shape's floor, the plane
  holding what the ELF declares.

The dry-run (`scripts/dev/dryrun-floor.py`) pinned the real ELF to
the symbol, a synthetic object whose SECTION symbol must not count,
every floor's arithmetic, the judge's red shapes, the parser's
spellings, and the REAL allowlist walk over a scripted seat (31
controls at the first commit).

### The first live reading judged the instrument, twice (`d37c7ca`)

The host lane on head `178b2dd` (the walk ran on the host, the rows
landed):

- **attach's link member read 0/1 while its five pins stood
  planted.** The loader never calls BPF_LINK_CREATE:
  `bpf_syscall.rs` opens the tracing link through
  BPF_RAW_TRACEPOINT_OPEN with a NULL name (aya's FEntry idiom — a
  program with attach_btf_id routes to the trampoline link). The
  floor had named the wrong spelling; the link is a FAMILY now (both
  spellings summed, like the unlink/chown/mkdir/open families): the
  pin names the STEP, the kernel's spellings ride under it.
- **off's bell read 0/1.** The walk stopped the parked player with an
  UNTRACED `off` (that one rang the bell) and then traced a SECOND
  `off` against an empty pid slot: every name legal, the bell never
  inside the window. The stop now rides under its own strace, so the
  traced `off` IS the bell.
- Every other member met its floor on the first reading: MAP_CREATE
  3/3, PROG_LOAD 1/1, OBJ_PIN 5/5, MAP_UPDATE_ELEM 3/1, mkdir 2/1,
  chown 6/6, open 13/1, write 4/1; on's OBJ_GET 3/3, the device born
  2/1; detach's unlink 5/5 and rmdir 1/1; the plane exactly 5
  entries — the ELF's own declaration.

The dry-run grew to 33 controls (the link's two spellings summing into
one step, an attach that never opened the link BELOW the floor with
the member named, the fake stop writing the off trace the real strace
would).

## 4. What every claim was checked against

| Claim | Checked against |
|---|---|
| the witness reads the seat, not the code | the parsers over synthetic proc files (dry-run-seatload.py), the six-seat table above (the CI logs of `7fe57a4`) |
| the arbiter never widens | the decision table to the microsecond on both band edges (dry-run-seatload.py); the 6.6 pin unmoved after its red |
| the instrument's source discriminates | 750 µs on the red seat against 219..488 µs on ten green seats of two runs (the "tracer's own cost" NOTE in the e2e logs) |
| the shape is the ELF's | `elf_shape()` on the real object: 3 map symbols (control, dropped, events), 1 program section (fentry/input_event) |
| the floors are the product's lanes | loader.rs, commands/on.rs, commands/off.rs, commands/detach.rs, pin.rs, loader_handover.rs, bpf_syscall.rs (the raw tracepoint open) |
| the live counts | the host lane's rows on `178b2dd` and the lanes after `d37c7ca` |

## 5. The fleet

Every push re-ran the lanes; the readings above are theirs. The
loaded morning of 2026-12-29 (07:30–08:30 UTC) read the straced write
red on four E2E seats across two heads (6.12-rt 66 against 26 on
`278ae1b`; 6.6 52, 7.4 38, 6.8 39 on `b297e4c`) with every witness
source calm and the arbiter's verdict whole — the blind spot the
latency ledger names; the product bytes were the previous green run's
own throughout, and no band moved. By 08:06 UTC the bare-metal host lane read the same shape (write 40
against 25, the untraced press at 12, every source calm), and the 6.8
noble seat read 39, 42 and 52 against 23 on three consecutive heads —
the fleet's most swing-prone quantity on its most swing-prone seat, the
class the latency ledger has recorded since the first observed swing.
The Proof lane's udev uaccess race is closed at its cause:
`udevadm trigger` queues change events for both of the node's sysfs
entries and two workers re-process the same devpath, so the tag stands
on one probe and is gone on the next while the queue drains (a first
bounded poll, `b43ae5e`, broke on that flip 0.4 s after the trigger and
read it gone); the step now waits for udev's queue to settle and
demands a STABLE tag — two probes apart, bounded ten seconds — a node
that never carries it stays red; the lane read green on the first head
that carried it (`5927573`), after six red heads. The lane re-run endpoint answered 404 for
forty minutes on this day's runs; the pushes were the fresh windows.

The witness's own readings, the floor certificate's rows and the
identity's row publish on every push in the supermassive and e2e logs.
