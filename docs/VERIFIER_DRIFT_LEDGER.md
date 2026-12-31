<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

  A LIVING DOC: the drift table and the kernel-side ledger move
  with every measured push; the discipline for each entry is in
  RULES.md. Nothing below is a guess — every number is either a
  measured live reading (named with its seat) or a quoted API
  result (named with its command).
-->
# The verifier drift ledger (night-frontier-Z5)

The estate publishes the kernel's own admission cost for the tap
image on every seat, every push. This ledger carries the two
halves of that signal: the measured table (what the live kernels
answered), and the upstream history (what changed in the three
files whose behavior the signal rides — `kernel/bpf/verifier.c`,
where every admission cost is born; `drivers/input/input.c`,
where the fentry target `input_event()` itself is defined and
exported, the one file whose drift can break the attach; and
`drivers/input/evdev.c`, where every filtered input event is
born).

## The measured table (the drift battery's pins)

The battery (scripts/supermassive/sm_drift.py) reads
`verified_insns` through the Z2 instrument's own lane —
bpf(BPF_OBJ_GET) on the estate's pin, the fd's own fdinfo, the fd
closed after — and judges it against a uname-keyed pin with a
tight band of +-4. The pins, each with its provenance:

| Line | Pin | Band | Provenance |
| --- | --- | --- | --- |
| 7.0 | 65 | 61..69 | the Z2 day-one readings: 7.0.0-1018-aws (the runner) and 7.0.0-44 (the archive head leg), the green runs' logs |
| 7.4 | 65 | 61..69 | the current mainline witness leg's first run, 2026-12-22 (night-masterzen-1): the forcing row's own measured reading — the same walk the 7.0 line carries; the verifier held across the 7.x point releases |
| 6.6 | 70 | 66..74 | the Z2 day-one reading: 6.6.162 (the floor's own seat, mainline) |
| 6.8 | 70 | 66..74 | the Z2 day-one reading: 6.8.0-155 (the noble LTS span leg) |
| 6.12-rt | 70 | 66..74 | the RT leg's first run, 2026-12-22 (night-frontier-Z10 row B): the forcing row's own published reading — the Debian RT verifier walks the same image for exactly the LTS lines' 70; the RT scheduler changes the latency physics, never the walk |

The band's width, stated as a judgment: a single reading is
exact, but the same LINE may breathe a couple of instructions
across its point releases; a drift worth naming moves past the
band. A kernel line absent from the table is a red row of its
own (the forcing row) — a new LTS cannot land silently, and the
fix is always a measured pin with its provenance in this table,
never a widened band.

The published drift so far, for the record: 65 on the 7.0 seats
against 70 on the 6.6/6.8 LTS legs, stable across every measured
push since Z2's day one. The verifier between those lines
processes five more instructions for the same straight-line
image — the per-line verifier difference the table exists to
name.

## The admission-image seal (night-frontier-Z13)

The same battery seals the admission IMAGE, not just its cost:
the kernel's own program tag over the admitted instruction stream
(`bpf_prog_info`'s tag, read live off the pin's fdinfo as
`prog_tag`), sealed into the attach record (the transparency
log's v2 grammar — src/ebpf/attest/log.rs) and pinned here per
kernel line. A tag admits no band — any difference IS the drift:
the verifier's rewrite of the same object moving on the same
line. The table is CALIBRATION-OPEN by law: it starts empty,
every line lands the forcing row's red on its first run (the Z5
law — a new line cannot land silently), and each pin is baked
from that line's own measured reading with its provenance below.

| Line | Tag | Provenance |
| --- | --- | --- |
| 6.6 | 67deda2234a6afd1 | the supermassive-e2e full leg (the 6.6.162 guest), 2026-12-28 — the forcing row's published reading, baked verbatim |
| 6.8 | 67deda2234a6afd1 | the supermassive-e2e full leg (the 6.8.0-155 noble guest), 2026-12-28 |
| 6.12-rt | 67deda2234a6afd1 | the supermassive-e2e full leg (the 6.12.117+deb13-rt guest), 2026-12-28 — the RT line keyed as its own line, the same digest the 6.x LTS family carries |
| 7.0 | 2ac4fab20a3f9c9d | the supermassive-e2e full leg (the 7.0.0-56-generic head guest), 2026-12-28, AND the chaos lane's own run the same day (the 7.0.0-1020-azure runner) — two builds, one line, the SAME tag |
| 7.4 | 2ac4fab20a3f9c9d | the supermassive-e2e full leg (the 7.4.0-070400 mainline witness), 2026-12-28 |

The first harvest taught the table its own law: the tag follows the
VERIFIER FAMILY, not the build — the 6.x LTS lines all answer one
digest, the 7.x lines another (the 7.0 line's two seats, different
builds, answer the same tag). The verifier's own rewrite of the same
object is the family property the table publishes. The record-vs-pin
agreement row and the chain's live replay (the product's own `sig`
verifier) ride the same step; a record that disagrees with the live
pin names itself — the kernel is the truth, the log is the evidence.
The observation became a predictive invariant in night-frontier-Z15:
the family law, the next section.

## The family law (night-frontier-Z15)

Z13's harvest taught the seal table its observation (the tag follows
the verifier family). An observation records; a law predicts. This
section is that observation made into a predictive invariant the
battery judges on every full leg, every push — and a kernel line the
table has never met can REFUTE before its pin exists.

**The families are the table's own compression.** The battery derives
them from the seal table at load (`scripts/supermassive/sm_drift.py`
`_derive_families`): the lines grouped by the digest they answered,
each family's span the lowest-to-highest line it was measured on.
There is no second table to keep in step and no boundary typed by
hand:

| Family | Digest | Measured on | Span |
| --- | --- | --- | --- |
| the 6.x verifier family | 67deda2234a6afd1 | 6.6, 6.8, 6.12-rt | 6.6 .. 6.12 |
| the 7.x verifier family | 2ac4fab20a3f9c9d | 7.0, 7.4 | 7.0 .. 7.4 |

**The prediction, for any kernel line, from the families alone:**

| Where the line sits | The law predicts | Scope |
| --- | --- | --- |
| inside a family's span | that family's digest, alone | CONFIRMED — the lines the table measured |
| after one family's last line and before the next family's first (today 6.13 .. 6.99) | either family's digest | the BOUNDARY WINDOW — honestly two-valued: the switch happened somewhere in it and the table cannot say where |
| after the last family's last line (today 7.5 and later, on any later major) | the last family's digest | PREDICTED — the law's forward reach, the shape the next LTS tests on its first run |
| before the first family's first line (today 6.5 and older), or on a range no family was measured on | nothing | UNOBSERVED — the law refuses to guess backwards; the reading is the table's first evidence there |

**What refutes it.** A line answering a digest outside its predicted
set is RED, the digest and the set both named (`REFUTED`): a 7.x
line answering the 6.x family's digest, a third digest inside the
boundary window, a malformed tag. The pin must NOT be baked until
the families are re-derived from that reading — the refutation is
the finding, never noise. The unobserved range is red too (the
family forcing row, the Z5 law's sibling): a line the law cannot
predict cannot land silently.

**What narrows it.** The boundary window recomputes from the table
the moment a pin lands inside it. A 6.13 pin answering the 6.x family
moves the window's start to 6.14; a 6.13 pin answering the 7.x
family closes the window whole (the 7.x family's span becomes
6.13 .. 7.4 — the switch pinned at 6.13); a third digest anywhere
becomes a family of its own and the window in front of it
recomputes. The dry-run plants all three bakes and pins each
resulting window — nobody retypes a boundary.

**Scope, stated.** The law is CONFIRMED on the five measured lines
(two families: three 6.x LTS lines, two 7.x lines, two builds on the
7.0 line), PREDICTED beyond them, and silent before 6.6. It claims
the tag is a property of the verifier's rewrite family and of
nothing else on a line — the build, the distro, and the RT scheduler
do not move it (the RT build answered the plain line's digest; the
Azure and the generic 7.0 builds answered one digest). The cost table
above carries the same family shape (114 against 107) and stays its
own instrument — a counted reading with a band, never a law.

Instruments: the family row in the seal battery (`sm_drift.py`
`_family_row` — the live tag judged against the derived families,
riding every full leg and the runner) + the local dry-run's controls
(`scripts/dev/dryrun-admission.py` — the derivation pinned against
the live table, the four scopes planted, the window's three bakes
narrowing exactly as the law says, an interleaved table refused, and
every refutation shape caught red).

## The derived-walk law (night-frontier-Z18)

The counted reading became arithmetic. The admission cost's CENTER
is no longer a typed number: it is the tracked object's
instruction CENSUS plus the family's WALK EXPANSION —

- the census (pure, re-derived from the tracked ELF every run, the
  same decoder sm_minimal's certificate rides): 83 logical
  instructions (the 5 ldimm64 pairs walked as one), 88 raw slots,
  12 conditional jumps, 2 unconditional gotos — the branch
  structure the verifier's state exploration re-walks;
- the expansion, keyed by the family digest the family law itself
  derives: 24 for the 7.x family, 31 for the 6.x — the verifier's
  own re-walk over the image's branch structure, baked from the
  measured readings (the 2026-12-23 re-bake: 107 on both 7.x
  lines, 114 on all three 6.x lines) with the provenance in the
  table, never typed from a model.

Expected cost = census + expansion, judged EXACT (the family
evidence is exact — every line of a family answered its family's
count). A red ATTRIBUTES the move: the IMAGE moved (the census
differs from the census-at-bake — a program change moved the
walk; the expected cost is the new census plus a re-derived
expansion from a measured reading, never the old pair) or the
KERNEL moved (the census stands, the family's expansion no longer
explains the count — a verifier rewrite the table does not know,
red as the drift it is). A new line of a KNOWN family answers its
expected cost PREDICTED before its pin exists — the digest law's
forward reach, now for the count. The pin row keeps its own
discipline (the ±4 band the gross sentinel for point-release
breathing, the forcing row the new-line bake); the derived row
publishes before it, and a band never widens around the tighter
law.

**Scope, stated.** The arithmetic is CONFIRMED on the five
measured lines (all five pins equal their family's derived
center). The expansion is a FAMILY property stable for the census
it was baked against; when the image changes, the census moves
and the expansion must re-derive from a measured reading — the
law's own attribution row, never a silent center. The microphysics
(the verifier's per-instruction rewrite rules that sum to the
expansion) stays unmodeled by design: the expansion is measured
per family, and the count's law is the arithmetic, not a
simulation.

Instruments: the derived row in the drift battery
(`sm_drift.py` `_image_census` + `_judge_derived_walk`, riding
every full leg and the runner) + the local dry-run's controls
(`scripts/dev/dryrun-admission.py` — the census against the real
ELF, the expansion arithmetic against every pin, the baked-at
census check, and the judge's every shape: the exact green both
scopes, the image-moved red, the kernel-moved red, the new-family
forcing row).

## The upstream history (the quoted API results)

Built by the dev tool (scripts/dev/build_drift_ledger.py), which
enumerates the commits that touched each file between two line
tags through GitHub's commits-with-path listing. Every line
below is a commit the API actually returned; the tool's honest
refusals are recorded where they happened. The instrument was
chosen the honest way: the compare API was tried first and
answered 404 Not Found on the whole-cycle range (its documented
too-large-range behavior), so the listing became the instrument
— named here so nobody re-derives it from a guess.

### v6.6 (2023-10-30) ... v6.8 (2024-03-10)

- `kernel/bpf/verifier.c`: **119 commits touched it in the
  window.** The families that move an admission cost are all
  present in the returned list: exact infinite-loop detection in
  `is_state_visited()` (d5b892fd607a), scalar ID assignment on
  spill and narrowing fill (8ecfc371d829, c1e6148cb4f8, 9a4c57f52b5e),
  callback-depth-aware state pruning (e9a8e5a587ca), `may_goto`
  (011832b97b31), register-range equality as a pruning safe
  condition (4f81c16f50ba), and the kfunc argument-tag family
  (8d94f1357c00, 88d1d4a7eebe, 2ab256e93249, 55bad79e33ae).
  The measured table above says the 6.6-to-6.8 move kept this
  image's cost at 70 through all of it — the pruning wins and
  the added walk work cancelled to a wash for this shape.
- `drivers/input/evdev.c`: **0 commits in the window.** The
  input path did not move at all between these lines.
- `drivers/input/input.c`: **2 commits in the window** (added to
  the watch set by row B, 2026-12-22; the API's exact list): the
  deprecated `ida_simple_xx()` removal (2a992413a112,
  2024-01-20) and the `sysfs_emit()` conversion (d4db8762dc4c,
  2023-12-14). Core upkeep only; neither touches the fentry
  path.

### v6.8 (2024-03-10) ... v7.0 (2026-04-12)

- `kernel/bpf/verifier.c`: **476 commits touched it in the
  window** (the tool's page cap raised to ten pages of 100 after
  the first run's four-page cap truncated at 400 — named here;
  the full count returned with the cap raised, no truncation
  note in the final run's output).
- `drivers/input/evdev.c`: **8 commits in the window**, the API's
  exact list: the `->event()` removal and the
  events-processed-count rework (b3d65108ac8a, 14498e993fb7,
  2024-07-08), the write-size limit (6994d8b84bfd, 2024-08-24),
  the `no_llseek` treewide sweep (cb787f4ac0c2, 2024-09-27), the
  EV_SYN match switch (84060ea3e0b6, 2025-07-02), and the
  allocation-conversion family (69050f8d6d07 the kmalloc_obj
  sweep, bf4afc53b77a the alloc_obj family, 323bbfcf1ef8 the
  alloc_flex family, 2026-02-21..22). None of these touch
  the fentry path the tap rides; the measured table agrees —
  the input side's contribution to the signal is stability.
  (The row-B rebuild of 2026-12-22 re-quoted this row from the
  API and caught a transcription typo in it: the third sha read
  623bbfcf1ef8; the API answers 422 for that object and 200 for
  323bbfcf1ef8 — corrected here, named here.)
- `drivers/input/input.c`: **26 commits in the window** (added
  to the watch set by row B, 2026-12-22; the API's exact count,
  the families named from the returned list): the 2024-07-08
  event-dispatch rework beneath `input_event()` (d469647bafd9,
  0cd587735205, 3544cf574a57, 735877fde063, a184cf98b1d4 — 5),
  the handler-and-upkeep family (57a063632df8 the passive
  observers, 071b24b54d2d the re-registration regression fix,
  3d35d41169d0, 7a7ce8b3ba66, bf4e6e3331ef, 2ec25d341695 — 6),
  the treewide sweeps the evdev row already carries
  (69050f8d6d07, bf4afc53b77a, 41cb08555c41, 8fa7292fee5c — 4),
  the file's own upkeep (21d8dd0daf4c, 55bef83509f0,
  0774d19038c4, df595059d543, a4735d40a5da — 5), and six merge
  commits the listing carries (0421ccdfad0d, a7bee4e7f780,
  3e51108c72e8, 0201710ba630, 295ba6501d2e, 9ae2940cbcb3) —
  the families sum to the 26 exactly. None touch the fentry
  target's own signature — `void input_event(struct input_dev
  *dev, unsigned int type, unsigned int code, int value)` is
  defined and exported in this file at both v6.8 (line 427) and
  v7.0 (line 391), read from the trees through the contents
  API — and the measured table agrees: the tap attaches green
  on every measured line.

## What the two halves say together

The drift signal's home is the verifier, not the input path:
across two release cycles, `verifier.c` absorbed 119 and 476
commits while `evdev.c` absorbed 0 and 8 and `input.c` 2 and 26,
and the measured cost moved 70 to 65 between the 6.x lines and
the 7.0 line for this image. Row B's own prediction, stated
when the file joined the watch set and already tested: the
attach point's file would sit near zero like `evdev.c` — the
first window held it (2), the second refused it (26), and the
refusal is recorded; what the 26 do not do is touch the fentry
target's own signature. The standing prediction, testable on
the next LTS bump: a new line's admission cost for THIS image
moves only with verifier-side state-walk changes, the input
handler side stays at its stable floor, and the attach's own
file is watched BEFORE the bump — a signature change or an
inline of `input_event()` refuses the attach at load time (the
refusal vocabulary names it at runtime; the ledger names the
file's traffic first) — the forcing row will name the new line,
the pin will come from its measured reading, and this ledger
will carry the next line's provenance here. The family law (the
section above) is the same standing prediction in its testable
form: it names the digest the next line will answer BEFORE the
line runs, and the family row goes red the first run if it is
wrong.

## Rebuilding

The tool is networked and dev-only (CI measures live kernels;
this reads upstream history). To refresh both halves after a
line bump:

    GH_TOKEN=... python3 scripts/dev/build_drift_ledger.py \
        v6.8 v7.0
    GH_TOKEN=... python3 scripts/dev/build_drift_ledger.py \
        v7.0 v7.2   # the next pair when the line lands

Quote what it returns, nothing more; the tool's refusals are
part of the record.
