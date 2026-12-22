<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

  A LIVING DOC: the pin table moves with every measured push; the
  discipline for each entry is in RULES.md. Nothing below is a
  guess — every number is a measured live reading named with its
  seat, or it is not here.
-->
# The clocksource ledger (night-frontier-Z10 row C)

The estate publishes, on every full-lane seat, the one fact
every nanosecond pin below rides and no earlier instrument
named: WHICH clocksource carries the seat, and what that
ruler's own floor is. The Z6 propagation chain, the Z6 slice
decomposition, the Z7 drain floor, and the Z9 witness tax all
measure in the input core's own clock — ktime_get's counter,
the seat's current clocksource — and a seat that silently
falls back from tsc to hpet or to refined-jiffies keeps every
one of those rows green while every reading changes meaning.
This ledger carries the pins, their provenance, and the honest
shapes the battery refuses to pin.

## The instrument

Two reads of the kernel's own naming
(`/sys/devices/system/clocksource/clocksource0/current_clocksource`
and `available_clocksource`) and one bounded userspace sample
loop: the minimal nonzero successive `CLOCK_MONOTONIC` delta
over 200k reads or 0.5 s, whichever lands first. The zero
deltas are skipped by design — two reads inside one tick do
not name the tick; the first read that advances does.

The proxy is honest and named: `clock_gettime(CLOCK_MONOTONIC)`
is the userspace face of the same timekeeping clocksource the
kernel's ktime_get stamps ride. What the row does NOT claim:
it does not measure the kernel's own ktime_get call path (the
userspace face is the honest proxy, not the kernel's path); it
does not pin cross-CPU counter skew (a single-threaded sample
loop names one CPU's view); and it does not judge a clocksource
by speed — hpet is an honest ruler, the name row owns its
membership and the ceiling owns only the coarse-clocksource
disaster.

## The pin table

Kernel-line-keyed, each entry the ALLOWED SET of that line's
honest rulers. Day one: the table is empty (the
calibration-open law, the RRC discipline) — the first green
run's readings are the pins, and every future entry must name
its own provenance in its comment (a measured reading from a
green run, never a guess, never a widened set that a red
taught). An unpinned line while others are pinned is the
forcing row's red; a reading outside the set is the
ruler-change red — named the push it lands.

| Line | Allowed set | Provenance |
| --- | --- | --- |
| (calibration-open day — the first green full-lane readings are the pins) | | |

## The floor row

Published every push, red above the labeled engineering
ceiling of 100 us (the refined-jiffies disaster, where every
nanosecond claim on the seat is a lie). Healthy readings the
estate expects to publish: a tsc-shaped floor in the tens of
nanoseconds, an hpet-shaped floor under 10 us — both pass
under the ceiling; the ceiling is the disaster line, not the
ruler police.

## The standing prediction

A healthy leg never changes its clocksource between pushes; a
runner generation change lands as a red that grows the set
with a dated provenance comment, and a guest config change
(UDEV-willed or hypervisor-willed) lands the same way. The
refusal shape: a seat whose floor reads past the ceiling never
bakes a pin — the seat is repaired or the leg is refused, the
reading is never widened into honesty.

## The rebuild

The battery rides the supermassive full lane (the runner job
and every full-battery KVM leg): run
`sudo scripts/supermassive/supermassive-test.sh --full
--binary target/release/zenictra` and read the clocksource
rows. The judges' controls run rootless anywhere:
`python3 scripts/dev/dryrun-clocksource.py`.
