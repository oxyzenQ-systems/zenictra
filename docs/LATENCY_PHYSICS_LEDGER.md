<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

  A LIVING DOC: the pin table moves with every measured push; the
  discipline for each entry is in RULES.md. Nothing below is a
  guess — every number is a measured live reading named with its
  seat, or it is not here.
-->
# The latency physics ledger (night-frontier-Z6)

The estate publishes the propagation physics of one press on
every seat, every push: the chain from the kernel's own stamp on
the injected keydown (the moment `input_event()` ran — the very
call the fentry tap hooks) to the kernel's own stamp on the
virtual touchscreen's down frame, decomposed hop by hop and
pinned per kernel line. This ledger carries the pins, their
provenance, and the honest shapes the battery refuses to pin.

## The six quantities, and what each one measures

All six ride microseconds. The first two are kernel-stamped at
BOTH ends (the input core's own clock, the same domain, no
tracer in the window — the product's own numbers):

- **press** — the keyboard's KEY-event stamp to the touchscreen's
  down-frame stamp: the fentry body, the ring submit, the
  wakeup, the scheduler, the player's decision, the uinput
  write, and the frame's admission, one number, one clock.
- **release** — the hold bubble's keyup stamp to its lift-frame
  stamp: the release half, the same arithmetic.

The next four are the decomposition under the straced twin
window (the tracer's own log, `-tt` microsecond stamps, `-T` the
kernel's own measured duration per syscall):

- **wake** — the keyboard stamp to the player's poll return (the
  bridge offset sampled at the press, the only cross-domain hop).
- **decision** — the poll return to the touchscreen write entry
  (a same-log difference: the tracer's stamps share one domain,
  and the slew between them is below the stamp's own floor).
- **write** — the frame write's own measured duration (the
  kernel's answer, not the tracer's guess).
- **deliver** — the write's return to the frame's kernel stamp
  (the bridge offset sampled at the frame's landing).

## The pin table

The battery (scripts/supermassive/sm_latency.py) judges the
MEDIAN of the clean records (the max rides the detail — the
outlier's honesty is the observed lane) against a uname-keyed
pin per kernel line. The pins, each with its provenance:

| Line | press | release | wake | decision | write | deliver | Provenance |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 7.0 | 105±100 | 107±100 | 90±95 | 664±400 | 23±10 | 22±30 | the green supermassive + e2e runs of 2026-12-21 (rounds 10-15): TWO seats share this line (the azure runner and the head guest) and their medians differ by the seats' own hardware — the runner's press spanned 19..194 us across runs — so the bands span the line's observed cross-run, cross-seat spread; the teeth are gross-regression teeth (a 2x move trips every row), the fine drift signal rides the tight quantities (write, closure, deliver). THE WAKE IS BIMODAL BY THE LOOP'S OWN SHAPE (the pins' first live bite, round 15): a blocked poll wakes at ~150-180 us, a ring already readable when the poll re-enters answers at ~3 us — the median names which mode the run caught, and the band spans both. The deliver slice crosses zero by design: the kernel stamps the frame's admission INSIDE the write, before the write returns. |
| 6.8 | 57±20 | 67±25 | 71±70 | 323±150 | 23±10 | 14±25 | the green e2e runs of 2026-12-21 (the noble GA guest): press 50..60, release 50..83, write 19..28, closure 1; the wake band spans the bimodal law the 7.0 line named |
| 6.6 | 53±33 | 58±30 | 66±66 | 413±150 | 30±12 | 22±30 | the green e2e runs of 2026-12-21 (the mainline guest): press 37..69, release 38..79, write 25..38, closure 1 — the round-15 bite widened the press/release bands to the leg's own cross-run span |

A kernel line absent from a non-empty table is a red row of its
own (the forcing row, the Z5 law) — a new LTS cannot land
silently. A pin is always a measured reading from a green run,
never a widened band.

## The closure row's band

The chain's endpoints are kernel-stamped and its middle is
tracer-stamped; the two domains meet at ONE measured offset,
sampled independently at the press and again at the frame. Their
agreement — the closure row — rides a labeled engineering band of
250 us (stated as one, never a law): a clock step or a hard slew
between the two samples breaks it red with both offsets named,
and that red is the environment's own finding, published.

## What this battery refuses to pin, stated

- **The naive sum identity** — wake + decision + write + deliver
  reconstructed against the propagation's endpoints — is
  ALGEBRAICALLY TAUTOLOGICAL: the middle segments telescope, and
  any pairing closes the sum to zero by construction. An
  instrument that cannot fail is theater; it is refused the way
  the loom lane was refused — named, with the reason. The
  catching power lives in the segment bands (a mispaired poll or
  a lost record blows a slice wide past its band) and in the
  closure row's two independent offset samples.
- **The tracer's own cost** is published (the A/B observation:
  the straced median against the untraced median) and never
  pinned — an environment-dependent perturbation, the honest
  price of the decomposition window, named per push.
- **The compositor's wake pattern** stays the observed note it
  always was (the Z2 law). The poll return the chain pairs
  against is the wake that carried the record, named by the
  write that follows it — never a claim about the loop's
  cadence.
- **The coalescing shape** (the 100 ms fast phase's
  records-per-wake) is an observation, never a pin.

## The domain witness

Every press's keyboard stamp must land inside the battery's own
monotonic bracket around the injecting write — the empirical
proof that the input core's stamps ride the monotonic clock, the
claim every kernel-domain row stands on. It fails red the day
any kernel line changes its stamping clock, naming the finding
with the offset named.

## Rebuild

The pins move only through a commit that names the green run
they came from in this table. The battery's own rows carry the
readings every push:

    sudo scripts/supermassive/supermassive-test.sh --full \
        --binary target/release/zenictra

The day's readings line (the provenance lane) prints once per
leg, greppable from the run log.
