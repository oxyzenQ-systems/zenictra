<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# audit — night-cybergym-2 (2026-12-23)

## The engine, measured; the graph, policed on four axes

### The gap

The owner's ask, verbatim: "proof/buktikan bahwa 3 mode scheduler
engine zenictra yang switchable di button engine: adaptive vs
low-latency vs balance apakah gimmick atau memang benar benar
bekerja kita harus measurablenya" — plus the supply-chain
hardening ("total hardening tightening depth masterclass soal deps
agar risk supplychain nya sangat minim hampir near zero") and the
skeptic's receipts ("buktikan juga bahwa ini zero daemon, x11/
legacy, total hardening deps bro biar manusia lain ngak skeptis").

What stood instead:

1. The precise wait had landing pins (never-early, tight-median)
   but the THREE PROFILES were never measured against each other —
   the profile table the FAQ needed did not exist.
2. The engine row's handler (`SetEngine`) wrote the settings store
   only. The live spin tail re-tuned at boot (`on.rs`) and session
   save (`player.rs`) — so a profile click bought its budget only
   after the next reload, while the README sold "retooled live".
   Half-true is the worst state: not a lie, but not the product.
3. The graph gate ran three axes (advisories, bans, sources); the
   LICENSES axis was absent — `cargo deny check licenses` without
   an allow-list rejects everything, so the axis was simply never
   wired. The tree being permissive-only was a property nobody
   policed. `multiple-versions` was a warning, not a law.

### The design

- **Measure the wait, not the words.** The new test runs
  `pause_ns` itself under four tails: the 1 µs floor (raw
  `clock_nanosleep` wake jitter — the control group) and the three
  shipped profiles (120/200/600 µs), 150 waits of 2 ms each, on
  the engine's own `CLOCK_MONOTONIC`. Two CI-stable laws pinned:
  the low-latency tail's median overshoot must beat the raw wake's
  (the ~365× gap cannot close on any runner), and its CPU cost
  must beat the floor's by 200 µs+ on the process-CPU clock (the
  spin burns its budget on-core by construction). The table
  prints on `--nocapture` and is cited verbatim in
  docs/ENGINE.md.
- **Make the click the retune.** `SetEngine` now calls
  `set_spin_tail_ns(engine.spin_us() * 1_000)` in the handler. The
  seam is pinned deterministically (all three budgets land
  nanosecond-perfect in the live atomic; the 1 µs floor law
  holds; the test restores the shipped tail so parallel wait tests
  only ever see a legal value).
- **The FAQ as an asset.** docs/ENGINE.md: what the engine IS
  (nanosleep ABS + busy tail), the measured table, how to read it
  honestly (all profiles land the same median; bigger tails buy
  the WORST click, not the typical one; the CPU column is priced,
  not hidden), which to pick and why (adaptive the default;
  low-latency when a measured late-click problem exists under
  load; balance on battery-first boxes), why low-latency's worst
  row isn't monotone on a shared runner, and the full code
  reference path.
- **The licenses law.** deny.toml gains `[licenses]`: a closed
  allow-list of permissive, AGPL-compatible expressions, plus the
  root crate's own `LicenseRef-Commercial` door as the one named
  exception. An unknown or copyleft expression now fails the
  build. The axis is wired into audit.yml (CI hard gate) and
  build.sh's [5/5] (local).
- **The monomorphic law.** `multiple-versions` warn to deny. The
  only duplicate-version pairs in the tree are windows-link /
  windows-sys — target-gated passengers that never compile on
  this Linux-only tree; they are skipped with reasons, so the
  deny governs everything the binary actually links.
- **The receipts for skeptics.** README: the release binary's full
  dynamic link table (C runtime only — no libX11, no xcb, not
  even libwayland: the Wayland protocol is a raw socket + shm
  spoken in-tree), the no-fork/no-daemonize/no-dbus grep law, and
  the systemd boundary (the setup verb plants unit files the OWNER
  enables; it never starts anything).

### The vendoring verdict (weighed, refused — recorded)

`cargo vendor --locked` was measured at 94 MB of source. The
vectors it closes: (a) a registry-side replacement of a pinned
version — already closed by the lockfile's per-crate SHA-256
checksums (a mismatched source fails the build) and crates.io's
immutable published versions; (b) build-time network dependence —
a real but small availability cost, not a trust cost, once
checksums verify content; (c) un-yanking — a yanked pin already
fails the advisories gate. What 94 MB buys on top is diff-review
of any dep change — at the cost of repo weight, CI checkout
noise, and review fatigue. Verdict: refused; the trust posture is
carried by --locked + checksums + four deny axes + the serde-family
tripwire. The ebpf/ nightly tree keeps its own detached law
(gate-keepers section 8, reachability-guarded), unchanged.

### The verdict

Rootless, before the push, on the pinned 1.98.1 toolchain (the
sandbox recycled the whole toolchain again — rustup, the nightly,
bpf-linker and the registry all re-seeded this session before any
verdict):

- `cargo build --release --locked` green — the ldd receipts came
  off this binary;
- `cargo fmt --check` clean; `cargo clippy --all-targets
  -- -D warnings` zero-warning;
- `cargo test --locked` green — 247 tests, the two new engine
  instruments among them (data table printed and recorded);
- `cargo deny --locked check advisories bans licenses sources` —
  all four axes green, locally, with cargo-deny 0.22.3 installed;
- `build.sh check-all -q` green inside the 2-minute budget (the
  graph gate now runs instead of skipping);
- gate-keepers green.

The A/B benchmark: the engine measurement IS the night's benchmark
(10 s class, the four-tail battery); the change is not paint, so
no visual battery was due.

What the night deliberately did not do: no new profile, no RT
knob, no vendored tree, no version bump, no verb. The three
profiles the owner named are the three that ship; what changed is
that they are now measured, instantly switchable, and the graph
they ride is policed on four axes.
