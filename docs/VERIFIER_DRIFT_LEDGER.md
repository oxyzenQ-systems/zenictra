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
answered), and the upstream history (what changed in the two
files whose behavior the signal rides — `kernel/bpf/verifier.c`,
where every admission cost is born, and `drivers/input/evdev.c`,
where every filtered input event is born).

## The measured table (the drift battery's pins)

The battery (scripts/supermassive/sm_drift.py) reads
`verified_insns` through the Z2 instrument's own lane —
bpf(BPF_OBJ_GET) on the estate's pin, the fd's own fdinfo, the fd
closed after — and judges it against a uname-keyed pin with a
tight band of +-4. The pins, each with its provenance:

| Line | Pin | Band | Provenance |
| --- | --- | --- | --- |
| 7.0 | 65 | 61..69 | the Z2 day-one readings: 7.0.0-1018-aws (the runner) and 7.0.0-44 (the archive head leg), the green runs' logs |
| 6.6 | 70 | 66..74 | the Z2 day-one reading: 6.6.162 (the floor's own seat, mainline) |
| 6.8 | 70 | 66..74 | the Z2 day-one reading: 6.8.0-155 (the noble LTS span leg) |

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
  kmalloc_obj/alloc_obj family conversions (69050f8d6d07,
  623bbfcf1ef8, bf4afc53b77a, 2026-02-22). None of these touch
  the fentry path the tap rides; the measured table agrees —
  the input side's contribution to the signal is stability.

## What the two halves say together

The drift signal's home is the verifier, not the input path:
across two release cycles, `verifier.c` absorbed 119 and 476
commits while `evdev.c` absorbed 0 and 8, and the measured cost
moved 70 to 65 between the 6.x lines and the 7.0 line for this
image. The ledger's standing prediction, testable on the next
LTS bump: a new line's admission cost for THIS image moves only
with verifier-side state-walk changes, and the input side stays
at its stable floor — the forcing row will name the new line,
the pin will come from its measured reading, and this ledger
will carry the next line's provenance here.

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
