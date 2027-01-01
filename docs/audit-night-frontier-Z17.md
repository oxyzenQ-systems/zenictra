<!--
  SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# audit — night-frontier-Z17 (2026-12-29)

The owner's two rows for this pass, as the task received them, each
one commit and each proven by its own instrument before it rode a
seat:

3. **The fentry trampoline's residual, measured directly** — tax IS
   body (`run_time_ns`) + dispatch (the marginal cost of a NULL program
   loaded beside the tap, the same ABBA estimator) + a pinned residual;
   a residual outside a narrow band is red. The value: license claim
   #1 ("the passive tap") becomes a measured identity per LTS line.
4. **The confluence law's completeness** — the Kani diamond extended to
   the play mode's replay arms and the modal window; Z15 named them
   "outside the model"; "the whole dispatch is proven" is
   completeness, not a new depth.

The task's standing ask: master it, update the critical docs
(INNOVATIONS.md and every reference), put the proof on the battery
"to verify it works completely or is a gimmick — be honest, verify
completely, prove it works 100 % for real", skip if at peak, never
over-engineer, watch the CI until green, pure English in commit
messages and the owner's quote.

The owner's approval, in English: "I approve these so the project
deepens its quality and closes the gaps and residuals" (and, on the
arm64 runner: if GitHub's arm64/aarch64 runner does not support it,
skip it — do not go there). Every claim below names what it was
checked against.

## 1. The verification first

- **What Z15 claimed, read from its own words** (kani_wire.rs's
  docstring, the INNOVATIONS section): the three wires' books commute
  and the pair that meets on the lane serializes; "the play mode's
  replay arms, the modal windows, and the echo filter are outside this
  model — they are Wayland-bound imperative code the verifier cannot
  compile, and nothing here claims them." The gap was named and
  never closed — until this pass.
- **What the closure battery labeled**, read from sm_closure.py: the
  residue above the floor is "the fentry trampoline's dispatch cost
  (the unmeasured residue of the run-time clock, which brackets the
  program body alone) plus the loaded-day marginal dispatch cost —
  bounded by a labeled engineering band (40 µs), never a law". The
  dispatch had never been measured.
- **The dispatch's own physics**: the loader opens the link through
  BPF_RAW_TRACEPOINT_OPEN (bpf_syscall.rs, the floor certificate's
  first live reading), the mutate battery loads raw fentry programs
  with the verifier's log (sm_mutate's `_load_prog`, `_attach`,
  `_btf_id_for_input_event`) — a NULL program needs nothing new.
- **Kani locally**: the bundle (kani 0.68.0, the nightly
  2026-08-21) proved a scratch harness before any dispatch harness
  was written; the ten harnesses were proved locally before the
  workflow leg was trusted.

## 2. Move 4 — the confluence law completed (`a525106`, `178b2dd`)

- **The laws made pure in the product**: the two echo nets ride one
  verdict, `echo_drop(pass_through, echo_window, is_left, is_down,
  stamp_ms)` (a LEFT Button(down) is dropped exactly when its stamp
  lies inside the echo window OR the flag stands; the RIGHT button and
  every release are never the echo's), and the modal's consume law is
  `modal_consumes(menu_open, inside)`. The dispatch rides both, the
  behavior identical (the unit pins cover the corners).
- **The model** (`kani_dispatch_model.rs`, 437 lines — one concern
  one file under the 600-line cap): the Z15 books plus the pass-through
  flag, the echo window, the modal's door, the mode, the pending toggle
  and the replay's armed flag, against ten event kinds on five wires,
  each with a named read set and write set, stepped through the
  product's own pure laws in the dispatch's own order (the touch lane,
  the echo nets, the modal's block — only a PRESS fires a cell, its
  writes over-approximated to any value, a release inside swallowed
  with no book moved — then the arms by the mode).
- **The ten harnesses** (`kani_dispatch.rs`, their own leg
  `whole-dispatch-law` in kani.yml): the whole-space laws of the new
  arms (the echo nets; the echo window bracketing its press with a
  release that follows it under the u32 wrap; the hand-off handing a
  recorded gesture whole and in order only on its release; the open
  window consuming exactly the inside press), the faithfulness of the
  sets (the reach reads only its named books, the step writes only its
  named books), the diamond completed (cross-wire events with disjoint
  writes and no cross reads leave every book identical and each reach
  verdict equal in both orders), and the boundary as a law — the exact
  complement, pinned by three concrete cells (the echo, the modal, the
  mode boundary: a divergence in reach AND in the books, never denied).
- **The verifier refused its own model, twice** — the instrument
  proving it is not a gimmick:
  1. the first cut let a RELEASE inside the open window fire the
     cell's writes; two harnesses failed at once (the write-set law and
     the diamond — a RIGHT press and a swallowed finger-up both wrote
     the pending toggle in one order only); the product's own guard
     named the fix ("only PRESSES resolve the menu").
  2. an arbitrary release stamp met the drain's own order as the
     premise of the echo-window harness: a release before the press is
     no release of this gesture — stated now, with the held time under
     the wrap and the slop to spare.
  3. the hand-off harness rode a symbolic Vec length for six minutes
     (the heap model splits on a symbolic capacity); restated per
     concrete length with symbolic contents it proves in four seconds.
- **The line law**: the gate-keepers lane's lint quad refused two
  `--harness` lines over 120 characters (yamllint); the two harnesses
  were renamed to carry the same law in fewer words and the leg's lines
  all measure under the limit (`178b2dd`).
- **A/B** (the overlay tests, 198 single-threaded, best of three):
  4106 ms before against 4063 ms after; the test binary byte-identical
  in size — a pure inline, no code growth.

Local proof: ten of ten VERIFICATION SUCCESSFUL, 10.7 s of
verification summed, 16 s wall, against the leg's 12-minute cap.

## 3. Move 3 — the trampoline's dispatch measured (`a6fcbdf`)

- **The NULL program**: the fentry trampoline around an EMPTY body —
  `r0 = 0; exit`, two instructions in the kernel's own encoding
  (0xb7, 0x95, the dry-run computing them from the uapi's bit
  layout) — loaded on input_event's own BTF id through the mutate
  battery's raw lane and attached BESIDE the tap.
- **The same ABBA estimator, around a different moving part**: the
  NULL beside the tap at phases 1 and 4, absent at 2 and 3, the tap
  attached throughout; the level contrast is the NULL's marginal cost
  per press pair (two input_event dispatches), on the day. The walk
  ends with the NULL released (its link and program fds closed, no
  pin touched — the leave-nothing law; a red round releases the held
  program too). The tap's own accounting is read BEFORE the NULL's
  presses ride it, so the closure window stays the walk's last
  attached phase exactly as before.
- **The identity, per kernel line**: tax = body + dispatch + residual.
  The residual is pinned per line from its first green reading inside
  a narrow band (±12 µs — the two instruments' own noise: the w_r
  medians quantize at 1 µs, each contrast's observed spread spans ±6).
  The loaded-day dispatch the 40 µs band once swallowed rides the
  DISPATCH term now, read on the day it happens. A line the table
  does not carry while others are pinned is red (the forcing law); a
  residual outside its band red the push it moves; a NULL reading past
  its sanity ceiling (60 µs) names the window.
- **What the reading means at this resolution, stated**: a quiet
  seat's trampoline dispatch is tens of nanoseconds a call — two
  calls per press is a fraction of the estimator's microsecond — so
  the NULL contrast reads 0 ± the noise on a quiet day, and THAT is
  the measured claim. The license's first claim ("the passive tap")
  stops riding an adjective: the tap's cost is its body's own kernel
  clock, a dispatch the estate measures beside it, and a residual it
  pins.
- The residual table opened EMPTY on its calibration-open day (the
  first green readings land as the pins with their provenance — the
  pin-table law whole; the next bullet is that landing).
- **The first green run landed the pins** (2026-12-29, head
  `9ad1780`, every seat's row PASS): the dispatch read -1..2 µs on
  every seat — the empty trampoline costs the host's path nothing
  measurable on a quiet seat, the stated physics read back — and the
  residual per line: 6.6 -2.2 (tax 0 = body 0.16 + dispatch 2), 6.8
  +0.6 (0 = 0.37 + (-1)), 6.12-rt +3.8 (4 = 0.21 + 0), 7.4 -2.1
  (-1 = 0.09 + 1), the archive head +4.5 (5 = 0.51 + 0), the shared
  host lane -2.3 (-2 = 0.28 + 0). The table is pinned from these
  readings (7.0 from the archive head's leg, the tax pin's precedent;
  the host lane's reading beside it inside the band).
- **The identity row's first live red was its own** (head
  `5ef4ca6`, the archive head): the witness tax read -7 µs — a
  NEGATIVE reading, the window's noise floor, which the tap's own tax
  row passed as the finding (the Z9 law) — and the identity row read
  it as a residual of -8.3 against the pin +4.5 and called it a cost
  the body and the dispatch do not explain: a sentence that cannot be
  true of a negative reading (a cost cannot make the host's path
  faster). The row now keeps the witness battery's law whole — a
  negative tax is the noise-floor lane, the residual inherits it,
  published as the finding, never a red — with the band untouched for
  every non-negative tax; two dry-run controls pin it (34).
- **The first live load refused the NULL program's name** (the host
  lane, head `d37c7ca`): errno 22 with an empty verifier log — the
  kernel's own name law, BPF_OBJ_NAME_LEN (16) counting the
  terminator, refused the 16-character `ztrampoline_null`. The name is
  `ztramp_null` (11) now and the dry-run pins the law. The same lane
  read the corrected floor certificate green on every row.

The dry-run (`scripts/dev/dryrun-trampoline.py`, 34 controls): the
landed table's every line judged, the noise-floor lane,
words against the kernel's encoding and the name against the kernel's
own length law, the walk's state sequence over a
scripted seat with the held program released on a red round, the level
and far contrasts from scripted medians, the identity's arithmetic,
the residual judge's whole table (calibration-open, in band, the drift
red, the band's edges, the forcing law), the ceiling, and the rows
through the real battery_rows with the accounting absent and the
window empty.

## 4. What every claim was checked against

| Claim | Checked against |
|---|---|
| the product's dispatch order | pointer_button.rs (the echo nets first, the RIGHT wire, the modal's block with its press-only guard, the arms by the mode) |
| the echo and modal laws | cinema.rs (`echo_verdict`, the new `echo_drop` and `modal_consumes`), pass_through.rs (`echo_window_opens/_closes`, `echo_identity`) |
| the write sets are honest | the Kani harness `every_event_writes_only_its_named_books` — which FAILED on the first cut and named the release bug |
| the read sets are honest | `the_reach_of_every_event_reads_only_its_named_books` |
| the diamond commutes where claimed | `cross_wire_events_commute_unless_one_reads_the_other`, 3.5 s locally |
| the boundary is real | the three cells (echo, modal, mode) pin a divergence in reach AND in the books |
| the NULL body is the kernel's | the uapi bit layout computed in the dry-run; the raw lane's verifier log refuses anything else at load time |
| the identity's arithmetic | dryrun-trampoline.py (tax - body - dispatch, a sub-resolution tax, the judge's table) |

## 5. The fleet

The Kani lane carried the whole-dispatch leg green (the ten harnesses
on their own runner, seconds against its cap). The witness battery's
stats-armed window carries the trampoline walk on every full seat —
the host lane and the E2E seats: the first full run (`9ad1780`) read
the Supermassive and the Supermassive E2E lanes both SUCCESS with every
identity row PASS and the residual pins landed from it, and the next
head (`278ae1b`) judged every identity row against its landed pin and
passed on every seat that ran (the host lane: tax 0 = body 0.20 +
dispatch 1 + residual -1.2 against the pin +4.5, inside the band).
The gate-keepers' palette gate refused two symbols in this record's
first cut (the identical-to sign and the Unicode minus) — both spelled
in ASCII (`a077fd4`), and the lesson recorded: the gate scans tracked
files, so the tree is staged before it is judged. The E2E reds of this
day (the loaded morning on the VM hosts — four straced-write readings
with every witness source calm) are the Z16 record's and the latency
ledger's, never this move's: the identity rows passed beside them.
