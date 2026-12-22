<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

  A LIVING DOC: the knee table moves with every measured push;
  the discipline for each entry is in RULES.md. Nothing below is
  a guess — every number is a measured live reading named with
  its seat, or it is not here.
-->
# The drain knee ledger (night-frontier-Z7)

The estate publishes the consumer's own drain rate on every seat,
every push: the sustained keys-per-second the player delivers
with the dropped ledger flat, measured live from the letter
stream the storm already waits for (the storm's pacing saturates
the ring through the window, so the arrivals pace at the
consumer's own per-record cost — the 40 ms inline hold plus the
seat's rendering overhead). This ledger carries the pins, their
provenance, and the honest shapes the row refuses to claim.

## The pin table

The storm battery (scripts/supermassive/sm_storm.py) judges the
drain floor against a uname-keyed pin per kernel line. The pins,
each with its provenance:

| Line | Drain floor (keys/s) | Band | Provenance |
| --- | --- | --- | --- |
| 7.0 | 269 | ±15 | the green e2e runs of 2026-12-21 (rounds 10-14, main lane): the head guest read 266..270, the no-tail shape; the green e2e re-run of 2026-12-22 (17:28) read 273 (828 letters over 3.0 s, no tail) |
| 7.0@runner-host | 288 | ±15 | the seat split's own run, 2026-12-22 (the compactness round): the bare-metal azure runner (7.0.0-1018-aws) read 289 keys/s at 17:11 and 288 at 17:30 (the arbiter re-run, 877 letters over 3.0 s, no tail — the drift repeated, so it is the seat's shape, not noise) while the head guest still read 273; the host's pin rides the arbiter-confirmed reading, the drift named the push it moved |
| 6.8 | 268 | ±15 | the green e2e runs of 2026-12-21: the noble GA guest read 266..269 |
| 6.6 | 269 | ±15 | the green e2e runs of 2026-12-21: the mainline guest read 269 every round |
| 6.12-rt | 265 | ±15 | the RT leg's first run, 2026-12-22 (night-frontier-Z10 row B, the readings line): drain floor 265 keys/s, 818 letters over 3.1 s, no tail — the consumer's drain rides the userspace loop's own cost, the RT scheduler carrying it to the plain lines' floor |
| 7.4 | 273 | ±15 | the current mainline witness's first run, 2026-12-22 (night-masterzen-1/2, the readings line): drain floor 273 keys/s, 830 letters over 3.0 s, no tail — the same userspace-loop floor the plain lines read |

The 7.0 seat split (2026-12-22, the compactness round): the
kernel line "7.0" carries two seats whose floors are different
physics — the chaos lane's bare-metal runner host and the e2e
head guest (a KVM seat rendering through its own compositor at
a measured fraction of the host's pace). They read the same
floor for one day (266..270 both, 2026-12-21) and then the
runner's seat moved ahead while the guest held its own: one pin
cannot hold both without a widened band, and a widened band is
the one move this table forbids. The chaos lane declares its
seat (`ZENICTRA_KNEE_SEAT=runner-host` in supermassive.yml; the
guests ride the plain kernel line), and the knee table keys the
two seats apart. The same law the RT split already carries
(night-frontier-Z10 row B), stated once: a different seat is a
different line.

A kernel line absent from a non-empty table is a red row (the
forcing law, the Z5 shape) — a new LTS cannot land silently. A
pin is always a measured reading from a green run, never a
wish, never a widened band.

## What the floor is, and what it is not

- **A floor, not a ceiling**: on a seat whose drain keeps pace
  with the injector, the reading is bounded by the injector's
  own pacing and published as a bound. The pin protects the
  sustained shape the seats deliver, not a theoretical maximum.
- **The consumer's real path**: the 40 ms inline touch hold is
  part of the measurement (the game-facing quantity — how fast
  the letters actually become touches on the wire).
- **The tail, where one exists**: the post-injection backlog
  phase is published per leg (the steady-state drain without
  the injector's pacing), and honestly refused where the drain
  kept pace.

## The paced ladder

Three sustained rounds per run (40/80/160 keys/s, 3 s each),
through the same player window, the dropped ledger bracketed
flat: the ladder's whole demand (700 keys plus the storm's
remainder) sits under the ring's 2730-record capacity by
construction, so a growth in the ledger is the drain collapsing
mid-ladder — the red the knee row is for. The ladder's actual
paced rates are measured and published per round (the nominal
against the measured — the injector's own overhead named).

## Rebuild

The pins move only through a commit that names the green run
they came from in this table. The battery's own rows carry the
readings every push:

    sudo scripts/supermassive/supermassive-test.sh --full \
        --binary target/release/zenictra

The day's readings line (the provenance lane) prints once per
leg, greppable from the run log.
