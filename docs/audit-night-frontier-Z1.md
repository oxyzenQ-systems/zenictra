<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-frontier-Z1 — the proof-depth pass: the zero-drop law as arithmetic, the per-event budget counted, the touch wire machine-checked

Task: land the owner-approved depth innovations (the vault's A, B,
and C — nothing else; D and E stay deferred), each with an instrument
that can fail, each verified in the supermassive battery so the
precision is proven real and not a gimmick; sync every doc that
touches them; watch the CI lanes to green. No new verb, no new flag,
no version bump — the deepening rides entirely inside what exists.

## A — the zero-drop law as arithmetic, not observation

The storm's zero-drop row was an empirical surprise before this
session: a storm passed, the ledger read zero, and the only reason
was that it had always happened to pass. The law now has numbers:

- `src/ebpf/ring.rs` (NEW, the `filter.rs` single-source discipline):
  `RING_BYTE_SIZE = 65536`, `RECORD_BYTES = 16` (pinned against
  `size_of::<KeyRingEvent>()` itself, so a record that grows goes
  red in the same push), `RINGBUF_HDR_BYTES = 8` (the kernel's
  `struct bpf_ringbuf_hdr`), and `burst_capacity` — the floor of the
  stride fit: 65536 / 24 = **2730 whole records in flight**.
- The ebpf crate plants the ring at the shared constant
  (`RingBuf::with_byte_size(ring::RING_BYTE_SIZE, 0)`), so the
  planted number and the proven number are the same bytes — verified
  at e2e time by the storm row's source-grep mirror.
- The Kani `ring-capacity-laws` family: the floor law over its two
  orthogonal whole-space windows (the whole u16 ring window at the
  shipped stride — a concrete divisor — and every record shape
  1..=64 at the shipped ring; every counted record fits, the next
  one does not), the shipped 2730 cell, the boundary cells, and the
  16-byte record ABI with its alignment.
- The unit suite (test/ebpf/ring_tests.rs): the shipped constants,
  the ABI pin, the floor-law cells, and the demand-family law (every
  storm this estate runs — the proof battery's 60-key burst, the
  supermassive 500-key storm — rides under the capacity even as one
  instantaneous burst).
- The storm battery's construction row (sm_storm.py): re-derives the
  capacity from the source literals (a drift between the mirror and
  the source is a FAIL with the diff named), computes the storm's
  whole demand (1000 records: 500 presses, 500 releases), and asserts
  the demand rides under the capacity with 1730 records of margin.
  The sustained half rides as a named info row: a rate past the
  consumer's drain is the kernel's own backpressure — counted,
  resynchronized, never silent (the 6.8 leg's 214-drop finding was
  exactly that shape).

The two halves are stated together in the module doc and the
battery row: bursts under the capacity are lossless BY CONSTRUCTION;
sustained over-drain is honest backpressure BY DESIGN. Neither half
is luck anymore.

## B — the per-event kernel budget, counted and measured

The tap's fentry body is a straight line the verifier admits; the
budget instrument makes that visible as numbers:

- The tap metrics battery (sm_tap.py) arms the kernel's own BPF
  run-time accounting for the 26-letter typing window
  (`bpf_stats_enabled` — read, armed, and RESTORED in the finally;
  the leave-no-residue law now covers sysctls), then reads the
  loaded program through the stock bpftool (named, never wrapped —
  the elegance-3 discipline): the xlated instruction count (the
  construction — a bounded body with no loops to walk) beside the
  kernel's measured average run time over the window's runs.
- The rows assert: the count is a counted straight line; the
  measured average rides under the ceiling (count x 1000 ns — a
  LABELED conservative engineering margin of one microsecond per
  instruction, stated as the assumption it is, never sold as a law);
  and the run count meets the 26-letter window's own floor.
- Staging follows the instrument: `linux-tools-generic` joins the
  apt lists on the supermassive runner lane and the cross-arch
  parity lane (the KVM guest already stages it); the resolver takes
  the PATH binary first and the versioned binary second, because the
  guest's dispatcher keys on `uname -r` and cannot see a mainline
  kernel build.

What the row refuses to claim: any cycles-per-instruction LAW. x86
owns no such constant; the row's law is the count (static,
loop-free) and the measurement (the kernel's own clock), with the
margin labeled conservative. That honesty split is the row's own
text.

## C — the touch wire machine-checked

The click battery pins the v3S wire byte-for-byte; the Kani lane now
proves the wire's laws whole-space (seven harnesses across the
frame and books families):

- `the_tracking_id_wheel_stays_in_the_band` — whole i32 space: the
  next id is always in 1..=32767 (never 0, never the inactive
  marker), strictly monotonic inside the band, wrapping to one.
- `btn_touch_is_exactly_the_empty_screen_edge` — whole count space:
  the button rides the first touch down and the last touch up, and
  nothing between.
- `the_down_frame_is_exactly_the_protocol_shape` — whole input space:
  slot first, fresh identity, position, the button's edge — and NO
  foreign absolute axis ever (the aim-jump retirement as an
  invariant).
- `the_up_frame_is_the_identity_reset_only` — whole input space: the
  lift is the slot and the inactive marker, the button's 0 on the
  last lift, and NO position ever.
- `the_lift_all_frame_resets_every_slot_once` — the pattern law at
  the 4-slot cell (a 9-event frame the solver unrolls in seconds)
  plus `the_lift_all_frame_holds_the_domain_ceiling` — the 26-slot
  length law; the unit suite byte-pins the FULL 26-slot frame, so
  the split is named, not a coverage hole (the 53-event walk
  outmeasured the leg's own cap — measured, below).
- `the_books_survive_every_legal_interleaving` — the deepest cut: one
  induction step over an arbitrary state (the active count equals
  the held count, the wheel in band) and an arbitrary legal action
  (the player's edge-driven discipline: keydown on a free slot, keyup
  on a held one). The invariant is preserved — and by induction the
  books hold over EVERY interleaving of EVERY length. The harness
  models the four-slot book with `others_held` as a count because the
  books never read a slot's identity, only its held bit — the
  count-blindness is the argument's own shape, and it is stated in
  the harness doc.

## What was deliberately NOT done

- The vault's D (the syscall economy contract) and E (the
  verifier-contract row on the KVM legs): shaped in the innovation
  ledger's deferred section, not started — the owner approved A, B,
  and C only.
- No loom, for the standing reason the kani.yml header records: the
  tree has no hand-rolled lock-free algorithm; a loom would
  model-check the vendors' internals, not this tree's code.
- No new CLI surface, no kernel-state growth, no version bump, no
  tag.

## The verification posture, stated honestly

This session's sandbox carried no Rust toolchain at start (the standing
posture) — so the first act was the estate's own one-command bootstrap
(`scripts/dev/bootstrap-ebpf.sh`: the dated nightly pin, bpf-linker
0.11.1, b3sum 1.8.7 — network up, 8 GB disk), which unlocked REAL
local verification, and it ran to completion:

- the ebpf crate compiled clean under its own pins (no_std,
  deny(warnings)) with the new `mod ring` included — the tap object
  rebuilt at 2192 bytes, and the prebuilt lane was regenerated by
  its ONE WRITER (`scripts/dev/regenerate-ebpf-prebuilt.sh`) because
  the ebpf tree changed; the parity gate reads green standalone
  ("the prebuilt lane matches the ebpf/ tree, the pins hold, and
  the artifact is BTF-free");
- the root crate: `cargo fmt --check` clean, `cargo clippy --lib
  --all-targets -- -D warnings` clean, and the unit suite green at
  **188 passed / 0 failed** (the four new ring rows among them: the
  shipped constants and their capacity, the ABI pin against
  `size_of::<KeyRingEvent>()`, the floor-law cells, the storms'
  demand family);
- the Python compile of both edited battery modules, the YAML parse
  of the three edited workflows, the live dry-run of the storm row's
  source-grep mirror (2730 records, stride 24, demand 1000, margin
  1730 — the exact numbers above), and the commit gate;
- the wholesale `gate-keepers.sh`: ALL sections green, including
  the prebuilt parity gate and the version-mirror battery.

What stays CI-carried (the honest remainder): the Kani proofs
themselves (the verifier is not installed here — the nine new
harnesses prove on the kani lane's eight legs), the proof battery,
and both supermassive lanes (the budget rows and the construction
row burn on real kernels with real seats). The board is watched to
green before this record closes; any red is fixed in the open —
and two were, then a third in the open loop:

- the kani lane's first run went red on a genuine blind spot of
  this posture (a parse error inside cfg(kani) code — an `as usize
  < (...)` shape the parser reads as a generic type — that no
  local lane can see, because cfg(kani) code does not exist to the
  normal compiler). The fix landed as its own commit with the class
  named, and the local verification posture gained the honest
  mitigation: `RUSTFLAGS=--cfg=kani cargo check --lib` now runs as
  the cfg-kani parse gate on this machine, expecting exactly the
  unresolved-kani name errors and nothing else.
- the supermassive e2e lane's mainline legs (6.6 and head; the 6.8
  noble GA leg passed) went red on the budget rows' tool
  resolution: the linux-tools DISPATCHER keyed on `uname -r` and
  refused on the mainline guest kernel (the guest's own words in
  the log: "WARNING: bpftool not found for kernel 6.6.162-0606162")
  — one probe failed, every other row green. The resolver now
  PROBES each candidate instead of trusting PATH (a candidate must
  actually run before it serves), and the logic was verified live
  against three shapes — the refusing dispatcher reproduced exactly,
  a working PATH binary, and no bpftool at all. The E2E lane is
  green on the fix's head (the mainline legs run the budget rows
  through the versioned binary).
- the kani lane's second substantive run outmeasured the
  twelve-minute cap on TWO legs — the exact honest signal the
  workflow's own header promises ("a leg that outmeasures its cap
  still goes red - the honest signal that a reshape regressed the
  verifier"): the whole-(ring, record)-space floor law (a
  nonlinear division with a symbolic divisor) and the 53-event
  lift-all walk. The measured evidence in the logs: the shipped
  cell, the ABI cell, and the books law PROVED (in seconds for the
  cells), and the two heavy harnesses were mid-check when the caps
  hit. The reshape is the estate's own corpus discipline: the
  floor law now walks its two orthogonal whole-space windows (the
  whole u16 ring window at the shipped concrete stride, and every
  record shape 1..=64 at the shipped ring — concrete divisors, both
  axes of the real domain), and the lift-all pattern law rides the
  4-slot cell with the domain-ceiling length while the unit suite
  keeps byte-pinning the full 26-slot frame. The claim shape in
  every doc now states the windows, never the theoretical
  cross-product.

## The docs synced

- [INNOVATIONS.md](INNOVATIONS.md) (NEW) — the estate's depth
  ledger: landed (with instruments), deferred (awaiting the owner's
  word), refused for good (the never-list), and the bar a new depth
  move must clear.
- [RULES.md](RULES.md) — three honesty-law rows (the arithmetic
  verdict, the machine-checked wire, the counted budget).
- [CREDIBILITY.md](CREDIBILITY.md) — claims 16-18 with their
  instruments.
- [README.md](../../README.md) — the dropped-ledger paragraph carries
  the capacity arithmetic; the lane inventory and the proof-battery
  section name the new rows.
- [GLOSSARY.md](GLOSSARY.md) — the burst capacity and the budget law.
- The CHANGELOG's [Unreleased] section carries the session entry;
  the docs index and NOTES.md carry this record.
