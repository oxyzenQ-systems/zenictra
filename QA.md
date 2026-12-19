<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# zenictra QA Record

Owner QA rounds and ask-mode sessions: the owner asks, the answer is
researched against the source tree before it is written. Every claim
below was verified against the code at the time of writing (the
night-independent-2 session), and each answer names the file it came
from — this record is evidence, not opinion. Questions arrive in the
owner's own words (translated; the repo is English-only) and are kept
focused: one question, one honest answer, no padding.

---

## Q1 — How big is the dependency tree, and what is the no-bloat policy?

The root resolve carries **65 lockfile crates** (`Cargo.lock` name
count, re-measured at the night-depth-cleanup-Z-3 pass), and the
standing contract is that every one of them earns its place:

- **No serde anywhere first-party.** The family is banned by name in
  the root resolve (`deny.toml`) and reachability-guarded in every
  tracked lock (`scripts/gates/check-dep-bans.sh`, gate-keepers
  section 8). The root lock holds zero family crates; the ebpf lock's
  four passengers ride upstream's `aya-ebpf -> aya-build ->
  cargo_metadata` chain, version-exact, shape-guarded — removing them
  means forking aya, and that carve-out is documented, not hidden.
- **No serialization, no socket, no daemon, no PID file.** The control
  plane is the pinned BPF maps (`src/ebpf/pin.rs`); there is no
  protocol and nothing to serialize, which is exactly why the serde
  ban costs nothing.
- **The Wayland stack is the only subsystem-sized dependency** (the
  layer-shell bubble, `src/overlay/`), and it is feature-trimmed:
  `wayland-protocols` rides `default-features = false` with exactly
  the `client` + `staging` gates the bubble uses.
- **The rendering has zero dependencies** — the font is 26 embedded
  5x7 glyphs (`src/overlay/font.rs`), the bubble is software-rendered
  over a memfd (`src/overlay/scene.rs`). No toolkit, no font files,
  no GPU.

When a dependency cannot avoid being pulled, the honest move is to
shrink the feature set that activates it, not to add a second crate
doing the same job.

## Q2 — What exactly is the kernel floor, and where is it enforced?

**6.6 LTS, exact.** 6.5 and older are refused at attach — named and
classified, never silently degraded. Four seats enforce one law:

1. The attach pre-flight: `kernel_floor_verdict`
   (`src/ebpf/loader.rs`) reads the release, parses each component by
   its leading digits (an rc suffix like `6.13-rc5` gets its line's
   verdict, the night-frontier-3 fix), and returns a classified
   refusal below `(6, 6)`.
2. The unit suite: the floor tests pin 6.6 admit, 6.8/6.12/7.0 admit,
   6.5, 6.0, and every 5.x refuse — including 6.1, the superseded
   night-independent-1 floor — digit-free components refuse (the safe
   direction), and the rc shapes parse (`test/ebpf/loader_tests.rs`).
3. The proof battery: the live CI lane runs on the runner's
   6.8-class kernel, above the floor by construction
   (`.github/workflows/proof.yml`).
4. The KVM witnesses: the supermassive-e2e lane boots real below-floor
   kernels (5.4 focal GA, 5.15 jammy GA, 6.1 bookworm) and asserts the
   live refusal, beside the live legs on 6.6 mainline, 6.8 noble GA,
   and the archive head (`.github/workflows/supermassive-e2e.yml`).

The floor's history is a dated record, not a silent rewrite:
`docs/KERNEL_COMPATIBILITY.md` carries the 5.15-era facts and the
night-independent-1 supersession. No X11 lane exists anywhere in the
tree — the overlay is layer-shell only (the same law row in
`docs/RULES.md`).

## Q3 — What does CI actually prove about the running product?

Every push burns the whole fleet (unfiltered — no path or branch
filter, the estate law in `docs/RULES.md`):

- **CI** (`.github/workflows/ci.yml`) — `build.sh check-all -q` (fmt,
  clippy zero-warning, tests) plus the standalone eBPF lane (nightly
  cross-build to `bpfel-unknown-none`, then the ELF structure
  validation: license section, the `fentry/input_event` program, the
  maps).
- **Security Audit** (`.github/workflows/audit.yml`) — cargo-audit
  over every tracked lock, cargo-deny's graph gate (advisories,
  bans, sources).
- **Gate-keepers** (`.github/workflows/gate-keepers.yml`) — the
  pinned lint quad plus the wholesale non-code gates.
- **Proof** (`.github/workflows/proof.yml`) — the REAL binary on the
  REAL runner kernel: `sudo zenictra attach` plants the fentry tap, a
  real `/dev/uinput` keyboard injects keydowns, headless sway renders
  the bubble, screenshots are decoded and compared pixel-by-pixel in
  pure python (`scripts/proof/`), and the log carries the PROOF-RESULT
  rows with measured numbers (per-key latency, the ring-buffer burst,
  the pixel facts, the touchscreen's multitouch bytes and the
  aim-jump retirement).

What the battery cannot prove, it says in its own docstrings:
click-through needs a pointer, and the KDE seat stays the owner's
desktop acceptance.

## Q4 — Why no daemon, no socket, no background process?

The product contract (README, the project contract; the law row in
`docs/RULES.md`): the tap stays resident in the kernel while pinned —
the kernel is the daemon. The verbs are lifecycle, not services:
`attach` (root, once per boot) plants the program and pins the control
plane, `on`/`off` (unprivileged, via the sudo-user handover) open and
close the gate, `detach` removes every pin. The player lives only
while `on`, in the foreground, and every exit path closes the gate and
clears the pid slot (`src/commands/player.rs`). A daemon would add a
second state store and a socket to defend — the pinned maps
(`/sys/fs/bpf/zenictra/`, inspectable with stock bpftool) are the
whole control surface, and there is no second one to drift.

## Q5 — How do I verify the proof battery on my own machine?

Root lane, a 6.6+ kernel (the floor law), and a Wayland session:

    ./scripts/dev/bootstrap-ebpf.sh
    cargo build --release --locked
    sudo python3 scripts/proof/nightproof.py \
        --binary target/release/zenictra --user "$(id -un)"

The battery refuses honestly when a seat is missing (non-root,
missing binary, no uinput) — every refusal names its cause, and what
a lane cannot prove is stated in the module docstrings, never
invented. The CI Proof lane is the standing verdict; your machine's
run is the owner acceptance.
