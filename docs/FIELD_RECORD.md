<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# The owner's field record - week one (2026-12-27)

The first field record: the owner's own hands, the owner's own
words, one week of zenictra as the primary input layer on the
owner's desktop. This file is a testimony, not a benchmark - the
estate's measured rows live in their own ledgers with their own
instruments, named below. What the owner did not state, this
record does not invent: no rank names, no scores, no field FPS
readings.

## The week

Seven days of daily use, ending 2026-12-27: the bubbles carried
the input, the tap carried the keys, the player carried the
estate - the same build the CI lanes verdict.

## The games

- **PUBG Mobile** - the aim lane: the host mouse stays the camera,
  the bubbles press their own multitouch fingers (no pointer walk,
  no aim jump - the architecture's founding law).
- **Mobile Legends: Bang Bang** - the hold lane: held bubbles are
  held fingers, N bubbles are N independent touches, the way the
  phone's own hand works.

## The verdict, the owner's words

> "gue udah coba dan test zenictra 1 minggu itu hasilnya luar
> biasa diluar expectations gue. test pubg, mobile legends bang
> bang and documented its works smooth until owner can push rank
> to highest levels."

The owner's report, rendered: one week of testing; the results
extraordinary, beyond expectations; the play smooth in both
titles; the owner pushed rank to the highest levels - the
competitive outcome the multitouch lane was built to carry.

## Why the estate expects this result (the measured rows)

Each row below is the engineering-side corroboration, with its
instrument named - none of it is this record's claim:

- **Every bubble its own finger** - the oxyzenQ-77ADC split: one
  kernel multitouch slot per bubble, protocol B, a fresh tracking
  id per keydown, no motion ever riding a press
  (`src/mtouch`, `EBPF_ONLY_VS_DAEMON.md`).
- **No daemon in the path** - `attach` is one-shot, the state
  lives in pinned BPF maps, `on` is the runtime; nothing for a
  scheduler to jitter (`DAEMON_SHAPE_LEDGER.md`).
- **The press chain, kernel-stamped** - the fentry tap at
  `input_event`, the ring buffer, the per-kernel latency pin
  tables (`LATENCY_PHYSICS_LEDGER.md`).
- **Stable over extreme** - the resource contract: player peak
  RSS < 32 MB, RSS stability < 1 MB, idle ceiling, self-exit
  budget (the resource-contract battery, every push).
- **The display's own pace** - the adaptive frame law: the
  animation paces ride the bound output's current mode (60 to
  300 Hz), never a hardcoded grid (`src/overlay/scene/state.rs`).

## What this record does not claim

No benchmark numbers from the field week - the owner's verdict is
the owner's own; the estate's numbers live in their ledgers, each
with its re-runnable instrument. The rank outcome is the owner's
report of their own play.
