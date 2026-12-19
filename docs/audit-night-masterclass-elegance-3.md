<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-masterclass-elegance-1, the third session — the status report proven live, and the zylaxion verbose example answered

Task: verify the status report's precision honestly (prove it real,
or name the gimmick), then weigh the owner's zylaxion
`status --verbose` example — the staged reference — against
zenictra's contract, under the owner's constraint: masterclass LTS,
simple, no over-engineering, low maintenance cost. The first two
sessions stand unchanged (the nanosecond verdict; the family-shape
adoption); this record is the third.

## The live verification (the report run where it must refuse)

The report ran live on a host the floor refuses (kernel
5.10.134, unprivileged user, no pins planted). The exact output:

```
kernel: 5.10.134-013.15.kangaroo.al8.x86_64 (below the 6.6 floor — attach refuses)
tap: not attached (no pins — `sudo zenictra attach`)
```

Exit code 1. That is the honesty test a gimmick fails: a fake
report prints `verified supported` regardless; this one names the
release it saw, names the floor, refuses, and exits nonzero. The
supported direction cannot run on that host — it is proven instead
where it runs for real: the proof battery lane drives the lifecycle
on the runner's 6.8-class kernel every push, and the KVM matrix
runs the same battery on the 6.6/6.8/head legs (all green on this
session's push). The row texts themselves are pinned byte-for-byte
by six unit rows (`test/commands/status_tests.rs`) — including the
anti-drift law: the tap row's `5 pins` reads `pin::ALL_PINS`, and a
new map joining the inventory must move the row deliberately, never
silently. The player row is a direct control-map read plus a
signal-0 liveness probe (existence only, permission-safe), with the
`stale slot` wording for a dead pid — a row a fake report has no
words for.

## The zylaxion example, row by row

| zylaxion row | zenictra's answer | verdict |
| --- | --- | --- |
| `kernel: <release> (verified supported)` | identical row: the same four surfaces the attach pre-flight probes, re-probed read-only; `verified supported` only when all four hold, first failing probe named otherwise | already adopted (the second session) |
| `tap: attached via fentry:input_event (8 pins ...)` | identical construction, count read from the pin inventory (5 for this estate) | already adopted |
| `sound` / `preset` / `volume` | no audio lane exists here — the analog facts (gate, player) ride their own rows | not applicable (domain) |
| `player: running (pid N)` | `player: pid N (running / stale slot)` — the same map read, plus a liveness probe zylaxion's row does not show | already adopted, stronger |
| the telemetry block (total presses, top keys) | refused by the M2 contract — see below | stays refused |
| `introspection: bpftool map dump pinned .../control` | identical row, aimed at this loader's pin | already adopted |

The family shape the owner staged is fully carried. The verdict on
what is NOT carried, each with its reason:

- **The telemetry block stays refused.** The M2 contract
  (`ebpf/src/main.rs`) names the control map and the ring buffer as
  the only kernel state — "no stats map". The owner's own analysis
  of the zylaxion output names the reason precisely: an accumulated
  keystroke distribution behind a readable pin is a profiling
  side-channel (not text, but a behavioral fingerprint), and its
  window has no "since when" anchor. zenictra never grew that map,
  so there is no distribution to defend, no window to pin, no
  telemetry permission to audit. The refusal is the security
  posture; importing the block would break the documented kernel
  contract to decorate a report. This is the over-engineering law,
  not laziness.
- **No `--verbose` flag, no per-pin listing row.** The count row is
  the contract (pinned, anti-drift); the five names live in the
  README and GLOSSARY inventories, and `ls /sys/fs/bpf/zenictra/`
  answers the rest with stock tools — the same discipline the
  introspection row hands over. A second print mode doubles the
  report's tested surface for a fact a reader can already check.
- **No player-uptime / telemetry-window row.** The window question
  exists because zylaxion's numbers accumulate; zenictra's report
  carries no accumulated numbers, so there is nothing a window
  would anchor. The player is a foreground verb — its pid and
  liveness are the facts a report owes.
- **No `--dump-control` wrapper.** The introspection row names the
  stock `bpftool` command instead of wrapping it: the instrument
  stays the kernel's own tool, auditable by anyone, and the report
  stays a report, not a second bpftool.

## The verdict

Nothing to fix, nothing to adopt, nothing over-engineered: the
status report is at peak for its contract. Every row is a probe's
answer, every text pinned, the refusal path proven live on a
below-floor host, the supported path proven in CI on real kernels.
The zylaxion reference confirmed the shape rather than moved it —
and its telemetry block is the one row zenictra is right to refuse.
Docs only; the source of this record is the session's own runs and
the tree as it stands at `night-depth-cleanup-Z-3`.
