<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-masterclass-elegance-1 — the nanosecond verdict proven twice, and the deps bot's address leak closed

Task: verify the complete nanosecond precision honestly — prove it
really works or name it a gimmick; skip if the design is already at
peak (no over-engineering); sync every doc the session touches; watch
the CI lanes to green. The owner also flagged one violation: the
dependency bot's weekly commits publish the private address in their
trailer, and that leak had to close.

## The claim surface (what the estate actually claims)

The estate claims the WAIT, never the measurement. The measurement
lane (per-key latency, the eBPF telemetry's `ts_us`) runs on a
nanosecond-resolution clock read at millisecond honesty and on the
kernel's own microsecond evdev stamps — `docs/FAQ.md` answers the
question directly and refuses the wider claim. The one nanosecond
precision claim in the tree is the injector's `pause_ns`
(`src/inject.rs`, night-masterzen-4): a `CLOCK_MONOTONIC` absolute
deadline, `clock_nanosleep(TIMER_ABSTIME)`, and a 200 us busy-spin
tail. Since night-master-infra-1 that claim is executable: three unit
rows in `test/inject_tests.rs` pin it on every CI push.

## The chain audit (every arithmetic step, followed by hand)

- `now_ns()`: `clock_gettime(CLOCK_MONOTONIC)` -> u64 nanoseconds,
  VDSO-backed. No division, no float, no truncation.
- `pause_ns(ns)`: `deadline = start.saturating_add(ns)`; the
  `TIMER_ABSTIME` timespec split (`tv_sec = x / 1e9`,
  `tv_nsec = x % 1e9`) is exact — integer division and remainder are
  the definition of the split, not an approximation.
- Callers: the click schedule's `pause(ms)` multiplies by
  `1_000_000` — an exact u64 multiply, milliseconds to nanoseconds
  without loss. No `as_millis`, no `f64`, no rounding anywhere on the
  wait path (the `overlay` render clock and the spike script read
  milliseconds for display; neither carries the precision claim).
- Failure direction: a sleeping wakeup, an EINTR race, or a
  preempted spin can only LENGTHEN the wait — the terminal spin loop
  guarantees the never-early property by construction, so shared-
  runner contention cannot break the guarantee.
- The eBPF side: `ts_us = bpf_ktime_get_ns() / 1000` is honestly
  labeled microseconds at the source; no nanosecond claim crosses
  that boundary, so there is nothing to falsify there.

## The executable proof (the repo's own rows, run live)

`cargo test` on this session's tree (the stable 1.98.1 pin; the
nested eBPF source build paid once): **169 passed, 0 failed** — the
inject lane's 11 rows among them, including all three
night-master-infra-1 rows: `the_monotonic_clock_reads_true_nanoseconds`,
`the_precise_wait_never_lands_early`, and
`the_precise_wait_lands_microsecond_tight`, each green in the live run.

## The independent cross-check (a second implementation, same claims)

The repo's own tests are necessary but not sufficient evidence: a
claim re-proved only by its own harness can share a bug with the
harness. So the same two claims were re-proven by an independent C
program (plain `clock_gettime` + `clock_nanosleep` + a spin loop,
compiled `gcc -O2 -Wall -Wextra`, no Rust, no shared code), run on
the session host — a quiet 2-core x86_64 VM, kernel 5.10.134, the
same CLOCK_MONOTONIC source:

- Row 1, resolution: 4000 consecutive reads, zero backward steps,
  minimum strictly-positive step 21 ns — a microsecond-quantized
  source cannot produce that shape; the read is genuinely
  sub-microsecond.
- Row 2a, never early: waits of 250 us / 2 ms / 5 ms landed at
  +112 ns / +146 ns / +95 ns respectively; the zero fast path
  returned in 60 ns.
- Row 2b, landing tightness (200 runs of 2 ms): median overshoot
  113 ns, p95 239 ns — two orders of magnitude inside the 1 ms /
  2 ms bounds the CI rows pin, confirming the 200 us spin tail
  holds the wake on this host.

The CI lane re-proves the Rust rows on shared runners where the
bounds (median < 1 ms, p95 < 2 ms) are the contract; this host's
tighter numbers are evidence the margin is real, not that runners
will be this quiet.

## The verdict

Not a gimmick. The claim is exactly as wide as its executable proof,
the arithmetic chain carries nanoseconds end-to-end with zero
truncation, and two independent implementations agree on this host.
The code is at peak for its claim: no code change was made for this
verdict — the no-over-engineering law applies, and the LTS move is
to leave a proven engine alone.

## The fix this session made: the deps bot stopped publishing the private address

`.github/workflows/maintenance.yml`'s ship job authored its weekly
lane commits as `zenictra-deps-bot <oxyzenQ@proton.me>` — both in
the git identity and in the DCO trailer — so every automated
"chore(deps)" commit on the public front page published the private
address (first seen on commit 52f8455). Both seats now carry the
owner's public GitHub noreply identity
(`130107241+oxyzenQ@users.noreply.github.com`): attribution is
preserved, the DCO gate's sign-off regex is satisfied, and the
automation no longer leaks the private contact. Scope note, so no
future session over-corrects: the licensing contact in README /
SECURITY / CLA / COMMERCIAL_LICENSE / TRADEMARK / AI_AGENTS_READ_THIS
and the identity inside the signature estate
(`src/info/signature.rs`, its AUTHORS_ORACLE rows,
`generate-provenance-words.py`) are deliberate, fingerprint-bound
public surfaces — audited for consistency, timestamped by the brand
origin record, and deliberately untouched.
