<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-frontier-Z7 — the drain knee: the sustained half of the zero-drop law gets its number

Task: take the reliability lane's one empty promise — the
sustained half of the zero-drop law was an honest sentence with
no number ("a rate past the consumer's drain is honest
backpressure") — and pin the consumer's own drain rate per kernel
line, measured live, the RRC discipline (calibration-open,
tightened from the measured ledger, never by wish). No product
line moved, no version bump — a battery row set, a dry-run, and
a living ledger.

## The finding, and why it mattered

The zero-drop law's burst half was proven twice over: the
construction row's arithmetic (the storm's whole demand under the
ring's 2730-record capacity) and the Kani whole-space proof. The
sustained half, though, only had the 6.8 leg's 214-drop finding
(a genuinely unpaced injector overrunning a guest's drain — the
kernel's honest backpressure, correctly not a bug) and a NOTE
that refused to pretend at a number. The consumer's own drain
rate — how many keys per second the player actually sustains
with the ledger flat — was never published. A regression that
halved the drain would have ridden green under the storm's
pacing.

## The mechanism, read from the player's own loop

The drain rate is a design constant wearing an environment's
clothes: every tap-mode keydown the player processes runs a
whole touch lifecycle INLINE — the 144-byte down frame, the
40 ms `clock_nanosleep` hold (the absolute-deadline wait, the
gaming-precision lane), the 96-byte lift frame — so the
consumer's per-record floor sits near 1/(40 ms + overhead):
~25 keys/s on the runner, ~16 on the guest VMs (the measured
letter pace the storm's own 60-second window was sized around).
The knee a leg can sustain is therefore a real, per-line
quantity, dominated by the scheduled hold and moved by the
seat's rendering overhead.

## The instruments (scripts/supermassive/sm_storm.py)

- **The drain floor row** — the consumer's own rate, measured
  LIVE from the letter stream the storm's zero-drop row already
  waits for: the whole-window rate (letters over the span
  first-to-last) is the sustained drain, because the storm's
  ~200 keys/s pacing keeps the ring saturated through the window
  and the arrivals pace at the player's own per-record cost. On
  a seat fast enough to keep pace, the floor honestly reads the
  injector's own pacing (a lower bound on the consumer, named
  as one); the post-injection tail — the backlog-only phase —
  is published where one exists, and honestly refused where the
  drain kept pace (no tail to name).
- **The pin table** — uname-keyed per kernel line (the Z5/Z6
  keying), the drain floor with a band. Calibration-open by
  law: the first green run's logged reading ("the day's
  readings", one greppable line per leg) is the pin; a table
  that carries any pin but not this line is the forcing red;
  a drift below the band is red the push it moves — the knee's
  own teeth (a slowed consumer is named before a user meets
  it).
- **The paced ladder** — three sustained rounds after the storm
  (40/80/160 keys/s, 3 s each), rates that bracket the known
  seat drains, through the SAME player window: the dropped
  ledger bracketed flat across the whole ladder (the ladder's
  whole demand — 700 keys plus the storm's remainder — sits far
  under the ring's capacity by construction, so a growth in the
  ledger is the drain collapsing mid-ladder, named red), and
  every ladder letter observed inside a window sized to the
  slowest honest seat (700 letters at ~16 keys/s is 44 s; 75 s
  bounds it). The ladder's ACTUAL paced rates are measured and
  published per round (the nominal against the measured).

## Local controls, dry-run before the push

(scripts/dev/dryrun-storm.py, the Z3/Z6 discipline — every
arithmetic-shaped helper against synthetic fixtures, every
negative control red as designed): the drain floor's
whole-window arithmetic (the slow leg's saturated drain 16
keys/s over 31 s; the fast leg's pacing-bound floor 200 keys/s;
the degenerate single-letter and empty streams refusing to
guess), the tail's honest refusal (a kept-pace seat has no tail;
a sub-half-second tail is not a phase), the knee judge's every
verdict shape (calibration-open pass, the in-band pass, the
drift red, the forcing red, the missing-floor red, the
missing-line red), and the ladder's own ring arithmetic (storm
1000 + ladder 840 records vs the 2730 capacity — a dropped
record on a healthy leg impossible by construction, which is
exactly why a growth in the ledger means the drain collapsed).

## Honest limits, stated

- The drain floor is a FLOOR, not a ceiling: on a seat whose
  drain keeps pace with the injector, the reading is bounded by
  the injector's own pacing and named as a bound. The pin
  protects the sustained shape the seats actually deliver (the
  game-facing quantity), not the theoretical maximum.
- The knee row measures the CONSUMER through the product's real
  path (the 40 ms inline hold included). It is not a claim about
  the ring (whose capacity the construction row already pins)
  or about the kernel's backpressure (which the 6.8 finding
  already proved honest).
- The ladder's zero-drop verdict is capacity arithmetic, not a
  stress cliff: by construction its demand cannot overflow a
  healthy ring, so the row's red is reserved for a collapsed
  drain (the ledger growing or the letters stalling), which is
  the regression the knee exists to catch.

## The landing

The rows ride the storm battery inside its existing player
window (the storm's own letters carry the measurement — no
extra spawn), between the construction row and the lifecycle
churn. The old "sustained half" NOTE — the sentence with no
number — is retired by the rows that give it one. Full session
record in the CHANGELOG; the living ledger:
[DRAIN_KNEE_LEDGER.md](DRAIN_KNEE_LEDGER.md).
