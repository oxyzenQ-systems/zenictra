<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# The oQs-ZADC engine profiles — measured, not claimed

oQs-ZADC — **Z**enlysium **A**daptive **D**ynamic **C**uriosity —
is the ONE name the architecture and the eBPF-supercharger engine
answer, re-branded night-cybermaster-1 from oxyzenQ-77ADC (the
night-cybergym-8 name; what the estate used to split across the
ZXQ-77 settings system and the ZXQ-O2 engine profiles is one
architecture, one engine, one name; the `[zxq]` file grammar is
frozen by the seal's own byte-compatibility law). The dated
records keep the oxyzenQ-77ADC spelling: history is not renamed.

This is the FAQ for the three oQs-ZADC profiles the
oQs-control window offers (`[advanced]` — the engine row:
`adaptive / low-latency / balance`). Everything below is either a
measured number (the table), a code law you can read in one jump
(`src/inject/mod.rs`, `src/settings/mod.rs`), or a pinned test that
fails loudly if the claim stops being true. No marketing rows. If
a question is not answered here, the code is the answer's home.

## What the engine actually is (the 60-second version)

A timed step is not a `sleep` — it is a *precise wait*. The engine
governs every one the product still rides (the pointer lane's aim
settle, and any future schedule): the multitouch lane itself is
realtime — a held key holds its finger, no pacing — while the
pointer's aim settle and every other timed gap rides
[`pause_ns`](../src/inject/mod.rs):

1. `clock_nanosleep(TIMER_ABSTIME)` sleeps the thread until
   `deadline minus tail`, and
2. a busy spin (with `spin_loop` hints) holds the core through the
   last `tail` nanoseconds to the deadline.

The *engine profile* is that `tail`: **adaptive — the seat's
own measured law since Z14 (nominal 200 µs)**, low-latency
600 µs, balance 120 µs (the fixed pair from
`AdcEngine::spin_us`, the adaptive law from
`src/inject/calibrate.rs`). A sleeping thread
wakes with scheduler jitter — on this sandbox's kernel, a median
**55 µs late** and a worst observed **113 µs late** (the floor row
of the table). The spin's whole job is to be *awake already* when
the deadline arrives, so the jitter lands inside the spin and never
in your click.

## The measured table (the anti-gimmick row)

From
`the_engine_profiles_buy_their_precision_measured`
(`test/inject_tests.rs`; run it yourself with
`cargo test --locked the_engine_profiles -- --nocapture`).
150 waits of 2 ms per row, this machine (Linux 5.10, CFS, shared
sandbox — a quiet machine; see "on a loaded box" below):

| tail | median overshoot | p99 | worst | CPU per wait |
| --- | --- | --- | --- | --- |
| (floor: 1 µs — raw `nanosleep` wake) | 55,335 ns | 69,148 ns | 113,337 ns | 6 µs |
| **balance** 120 µs | 152 ns | 388 ns | 393 ns | 68 µs |
| **adaptive** 200 µs (the nominal, default) | 152 ns | 446 ns | 501 ns | 147 µs |
| **low-latency** 600 µs | 146 ns | 644 ns | 1,463 ns | 549 µs |

How to read it, honestly:

- **The table was re-measured live at night-cybergym-13** (this
  sandbox: Linux 5.10, CFS, a shared two-core runner): the floor
  landed a median **55,592 ns** late (p99 75,404, worst 82,832) and
  the three profiles 139 / 142 / 138 ns — the same law, re-proven on
  a different machine. The precision is the clock's own reading, not
  a claim.
- **The spin works.** The raw scheduler wake lands a median 55 µs
  late; every profile lands ~150 ns late — the clock-read
  granularity itself. That is the ~365× tightening the engine buys,
  measured on the same clock the engine uses.
- **All three profiles land the same median.** The typical wake
  jitter (55 µs) is smaller than the smallest tail (120 µs), so on
  a quiet machine every profile absorbs every wake. If a sales
  pitch told you low-latency lands clicks "tighter" than balance in
  the typical case — the table says no, and this file does not
  sell.
- **What the bigger tails actually buy is the WORST click.** The
  tail is a jitter budget: a wake 400 µs late (a loaded box, a
  game running, a browser compiling) sails *through* a 120 µs tail
  (280 µs late click) and is absorbed whole by a 600 µs tail
  (on-time click). The rarer your tolerance for one late click,
  the bigger the tail you want.
- **What they cost is CPU, measured.** The busy spin burns on-CPU
  time by construction: ~68 µs per wait (balance) to ~549 µs
  (low-latency). A click is two timed waits, and a heavy gaming
  session is ~20 clicks/s — so even low-latency costs ~1.1 ms x
  20 = **~2.2% of one core**, and balance ~0.3%. This is noise on
  any machine that runs a game; it is real on a battery-thin
  laptop doing burst work.

## FAQ

**Is the switch real or cosmetic?** Real, and since
night-cybergym-2 it is *instant*: the window's row handler calls
`set_spin_tail_ns` on the very click, so the very next click's
wait loop rides the new tail — no reload, no restart (the seam:
`window_cell_action`'s `SetEngine` arm, pinned by
`the_engine_profiles_retune_the_live_tail_deterministically`).
Before that night the retune happened at boot and session save
only — that half-law is why this file exists.

**What does "adaptive" actually adapt to? (night-frontier-Z14,
move 4)** Since Z14 the answer is: *your seat*. The adaptive
profile's live tail is no longer the fixed 200 µs — at boot the
player measures the seat's own raw wake jitter once (24 absolute
`clock_nanosleep` waits of 2 ms, no spin, ~48 ms one-time) and
adopts the measured worst plus a labeled 50 µs margin, clamped
into the family's own span **[50 µs, 600 µs]**. The nominal
200 µs stays the law before any calibration, the law a
mid-session switch rides when the boot ran another profile, and
the law every fixed-tail pin names. The measured proof (this
project's own test lane, a shared two-core seat): the seat's
worst raw wake read 62,463 ns, the adopted tail 112,463 ns, and
the median overshoot under it landed **141 ns against the raw
wake's 54,928 ns** — the same clock-granularity class as the
fixed tails, with 44% less spin than the nominal 200 µs. The
guarantee travels: a seat whose jitter rides past 200 µs gets a
tail that still covers it, and a clock-tight seat pays less CPU.
The scopes, stated: the margin absorbs the tail risk a
24-sample window cannot see (an empirical worst is a sample of
the distribution's worst, not its bound); the low-latency and
balance profiles keep their fixed tails — their contract is a
number.

**Which one should I run?** Default to **adaptive** (it is the
default for a reason): since Z14 it is the only profile that
covers YOUR seat by measurement — the boot's own worst-sample
plus margin, never a guess about the machine you actually run
(the nominal 200 µs covered 3.6× the typical wake jitter; the
calibrated tail covers the measured worst at a CPU cost no
modern core feels). Move to **low-latency** when
you can *measure* a late-click problem under real load (a
competitive session, a busy desktop) — 600 µs absorbs wakes 10× the
median. Move to **balance** on a thermally-throttled or
battery-first box where the 120 µs tail still beats every raw wake
by ~370×.

**Why is low-latency's *worst* row (1,463 ns) not the smallest?**
Because that row is preemption noise *during the spin* on the
shared test machine — the runner stole the core mid-spin. It is
still 146 ns on median and 77× under the raw worst. On a
dedicated core (or an RT kernel) the ordering is strictly
monotone. The pinned laws (median beat + CPU price) are the
 CI-stable claims; the worst column is data, not a verdict.

**Does this need an RT kernel?** No — the whole point of the spin
tail is to buy microsecond landings on CFS, any kernel, unprivileged.
On an RT kernel the raw wake jitter shrinks and *balance* is
usually enough; the engine is policy, not a requirement.

**Is the profile persisted?** Yes — the `[zxq]` block's `engine`
key in `~/.config/zenictra/zenictra.toml`
(the window writes it, the boot reads it:
`src/commands/on.rs` sets the live tail from the store at startup,
every session load retunes it again).

**Where is the law written down in code?**
`SPIN_TAIL_NS` / `LIVE_SPIN_TAIL_NS` / `set_spin_tail_ns` /
`pause_ns` in `src/inject/mod.rs`; `AdcEngine` and `spin_us` in
`src/settings/mod.rs`; the row in `window_surface`; the handler in
`window_cell_action`. Four files, one behavior.

**What pins this so it cannot regress silently?**
`the_precise_wait_never_lands_early` (the one-sided law),
`the_precise_wait_lands_microsecond_tight` (the landing class),
`the_engine_profiles_retune_the_live_tail_deterministically` (the
instant-switch seam),
`the_engine_profiles_buy_their_precision_measured` (the table's
two laws: the 600 µs tail must beat the raw wake's median, and
must pay its CPU price on the process clock). Plus the end-to-end
click battery on real evdev timestamps in CI (`scripts/proof/`),
which pins the whole wire — engine included. Since
night-cybergym-3 the touch lane is realtime (the touch's duration
is the key's duration, pinned within 20 ms), and the tap schedule
the old battery paced is retired with the tap mode.
