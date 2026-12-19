<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-masterclass-elegance-1, the second session — status carries the family shape, not a gimmick

Task: verify the status report's precision honestly — every fact it
prints must be a real probe's answer, not a gimmick — then adopt the
zylaxion status family shape the owner staged as the standard, without
over-engineering, sync every doc the session touches, and watch the
CI lanes to green. The first session under this lane (the nanosecond
verdict, `audit-night-masterclass-elegance-1.md`) stands unchanged;
this record is the second session.

## The verdict on the report as it stood

Honest, but thin — and nothing to falsify. The report's facts were
real: the pin presence check is the kernel's own bpffs answer, the
gate and player rows are direct control-map reads, the player's
liveness is a real signal probe. No claim outran its probe, so there
was no gimmick to expose. What the report lacked against the zylaxion
standard: the kernel's support verdict, the pin inventory's size, and
the introspection hint that lets a reader cross-check the report
against the kernel itself.

## What was deliberately NOT taken

The zylaxion telemetry block (total presses, top keys) — the flashiest
row of the staged example — is refused here, and the refusal is the
law, not laziness: the M2 contract (`ebpf/src/main.rs`) names the
control map and the ring buffer as the only kernel state, "no stats
map". Importing zylaxion's telemetry would add a kernel map for a
report's sake, break the documented contract, and put a keystroke
distribution behind a pinned path for every future audit to defend.
The over-engineering law: the report borrows existing facts, it does
not grow new kernel state.

## The change: three rows, every one an existing probe's answer

- The kernel row first (`kernel: <release> (verified supported)`): the
  SAME four surfaces the attach pre-flight probes — the 6.6 floor over
  the release string, lockdown, the bpffs mount, readable vmlinux BTF
  — re-probed read-only. The floor verdict comes from
  `src/ebpf/floor.rs`, the pure parse lane the unit suite and the Kani
  harnesses already quantify; status re-words it, it does not
  reimplement it (a second floor parser would be a drift risk, the
  zylaxion law-extraction lesson). `verified supported` prints only
  when all four hold; every refusal names the first failing probe in
  the attach order, so the words are exactly as wide as the probes.
  The BTF probe is the cheap form — the loader parses the BTF in full
  at attach, the status row answers its readability from the kernel's
  own access check.
- The tap row grew the inventory's size:
  `tap: attached via fentry:input_event (5 pins under
  /sys/fs/bpf/zenictra)`. The count reads `pin::ALL_PINS` — the
  inventory is the single source of truth, so the printed number
  cannot drift from the pin set the loader plants.
- The introspection closer: `introspection: bpftool map dump pinned
  /sys/fs/bpf/zenictra/control` — the independent cross-check printed
  instead of assumed, the owner's own bpftool discipline from the
  staged example.
- One latent bug closed on the way: status printed through `println!`,
  which panics on a broken pipe; the report now rides
  `output::print_stdout_line`, the same broken-pipe-safe lane the sig
  and version reports use, so `zenictra status | head` cannot die by
  panic.

## The executable proof

`cargo test` on this session's tree: **175 passed, 0 failed** — the
169 rows the first session ran, plus the six new status rows, each
pinning one verdict text byte-for-byte: verified supported (with the
owner's staged shape `6.18.68-1-cachyos-lts` as the pinned example and
the `6.13-rc5` rc shape), the below-floor refusal naming the release
(5.15 and the superseded 6.1), the unreadable-release safe direction,
the first-failing-probe attach order (lockdown, then bpffs, then BTF),
the tap row's inventory shape, the introspection row's exact command.
`cargo clippy --all-targets --all-features -- -D warnings`: clean.
Live on this session's host (a 5.10.134 kernel, no pins) the report
answers below-floor by name and exits 1:

    kernel: 5.10.134-013.15.kangaroo.al8.x86_64 (below the 6.6 floor — attach refuses)
    tap: not attached (no pins — `sudo zenictra attach`)

The proof battery's own probe (`scripts/proof/pr_tap.py`) greps
`tap: attached` and `gate:` from the report — the new row keeps both
substrings, so the live lane's assertions hold unchanged. The A/B
benchmark lanes (Supermassive, Supermassive E2E) measure the render
and tap surfaces — FPS, dirty cells, the bubble's pixel facts — none
of which this change touches; their verdict rides the CI lanes on the
push, which this session watches to green.

## The doc sync

`docs/KERNEL_COMPATIBILITY.md` gained "The status report's support
row": the four probes, the label's exact meaning, the reuse of the
floor lane, the no-stats contract. `src/commands/status.rs`'s module
doc states the family shape and the same no-stats refusal, so the next
session cannot mistake the thinness for an accident. No README or FAQ
output examples existed to go stale; the "read-only report" comments
there stay true.
