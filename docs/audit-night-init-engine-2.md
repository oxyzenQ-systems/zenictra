<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-init-engine-2 — foundation re-audit and the M0 terminal spike

Task: re-verify the pipeline against the zylaxion reference, then
build the M0 terminal-only vertical (the tap, the lifecycle verbs,
the player) — the layer-shell spike deliberately separate, after.

## Foundation re-audit (the "gimmick" verdict)

The inherited night-init-engine-1 state was re-verified from a fresh
clone before any work started:

- CI on `main` (commit 716275d): both check runs green ("build.sh
  check-all -q", "eBPF tap build").
- Stable lane reproduced locally: `cargo build` and the full
  `build.sh check-all -q` gate green.
- eBPF lane reproduced locally from source: bootstrap (nightly
  2026-09-18 + bpf-linker 0.11.1, sha256-pinned download verified:
  e058a6aecc9e65fa4c977b298a8e4b738424d7629769fd352eed409fb57e16e8),
  then `cd ebpf && cargo build --release` — a real 1424-byte eBPF ELF
  (the pipeline-validation placeholder).
- Verdict: the pipeline work is REAL and reproducible, not a
  gimmick. The scaffold comments were honest about being a
  placeholder; that placeholder body is now replaced by the product.

## What landed (the M0 terminal half)

Kernel side (`ebpf/src/main.rs` — the contracted tap):

- fentry on `input_event` (the ONE lane; the contract forbids a
  fallback chain), zero-warning law, GPL license section.
- Filter order: EV_KEY, then keydown (value 1 — autorepeat dies in
  the kernel), then the gate, then the observation domain (the
  letters A-Z as the three evdev rows, plus KEY_F8). No stats map, no
  keymap map — the M0 contract names the control map and the ring
  buffer as the only kernel state.
- Two single-source files owned by the userspace crate and
  `#[path]`-included by the ebpf crate (the zylaxion discipline):
  `src/ebpf/args.rs` (the input_event ABI shim) and
  `src/ebpf/filter.rs` (the observation domain) — both pure core
  Rust, both pinned by userspace tests.

Userspace side (the loader + the verbs):

- `src/ebpf/loader.rs`: the attach orchestration — idempotence
  early-return, privilege gate, the classified kernel pre-flight
  (5.15 floor, lockdown, bpffs statfs, vmlinux BTF), self-heal of
  partial pin sets, stale-directory removal, alignment preflight,
  `Ebpf::load`, `FEntry::load` against the kernel's BTF, the raw
  `BPF_RAW_TRACEPOINT_OPEN` + `BPF_OBJ_PIN` link lane
  (`src/ebpf/bpf_syscall.rs`), control-plane init (gate 0, pid 0),
  map pins, and the sudo-user hand-over (chown + the bpffs o+x front
  door) from the zylaxion lineage.
- `src/ebpf/pin.rs`: the four-pin inventory (link first), presence
  helpers, access(2) permission facts, classified teardown.
- `src/ebpf/embedded.rs`: the 8-aligned AlignedElf embedding (the
  zylaxion misalignment lesson, zenictra's own guard stamp).
- `src/commands/`: attach / on / off / detach / status, plus the
  terminal player — a FOREVER poll(2) over [ring fd, signal wake
  pipe] (self-pipe: SIGINT/SIGTERM/SIGUSR1), zero idle CPU, `off`
  wakes the player through the pid slot, every exit path closes the
  gate and clears the pid (fail-before-start ordering: both maps open
  before the gate flips).
- `src/main.rs`: clap with the five verbs. `src/keys.rs`: the evdev
  letter table.
- `build.rs`: the staging lane — a nested `rustup run <nightly> cargo`
  build inside ebpf/ (env-cleaned, --locked, explicit target flags),
  ELF structural validation, staging into `OUT_DIR/zenictra-tap.o`,
  loud panics naming the bootstrap for every missing prerequisite.

Pipeline/CI/docs sync:

- Root `Cargo.toml`: aya 0.16, clap 4, nix 0.31 (the four used
  feature gates), libc — the first real dependency estate.
- CI: the check lane bootstraps the eBPF prerequisites (the root
  build stages the object now); the eBPF lane's structural
  validation grew the `.maps` section check.
- README (build/usage/roadmap), build.sh header, ebpf/Cargo.toml
  stage note — every stale placeholder reference updated.

## Verification matrix (honest)

Verified for real, in this session, on this machine:

- eBPF object: the M0 tap builds from source (2056-byte release
  object at first build, growing to 2152 with the final filter
  module); readelf shows `fentry/input_event` (0x1c8 PROGBITS — the
  real body, versus the placeholder's 0x10), `.relfentry/input_event`,
  `license`, and the `maps` section carrying both map definitions.
- Root lane: `cargo build` green (the binary embeds the object —
  `fentry_input_event`, `input_event`, `control`, `events` all
  present in the compiled binary's strings); `build.sh check-all -q`
  green (fmt, clippy -D warnings, 27/27 tests; cargo-audit
  soft-skipped — not installed here, the gate is designed to warn).
- Functional CLI smoke (the refusal paths — real behavior, not
  mocks): `status` reports "not attached" (exit 1); `attach` as a
  non-root user refuses with the classified reason (exit 1); `on`/
  `off` refuse with "cannot open the pinned control map ... `BPF_OBJ_GET`
  failed" — aya's real kernel refusal riding through (exit 1);
  `detach` with no pins is an idempotent success (exit 0);
  `--version`/`--help` render.
- gate-keepers.sh: all seven sections green on the staged tree
  (permissions, SPDX, version mirror, manifest hygiene, name casing,
  language discipline).

NOT verifiable here (the verifying sandbox is uid 1001 with no root,
and its kernel 5.10.134 sits below the 5.15 floor the tap itself
enforces):

- The runtime attach/lifecycle on a live desktop kernel: loading the
  tap, riding the real BTF trampoline, `on` printing live letters,
  `off` SIGUSR1 wakes, reboot persistence. Those verdicts belong to
  the owner's host (kernel >= 5.15, KDE Wayland); the M0 acceptance
  script below is the checklist.
- The Wayland layer-shell bubble (task 3) — separate by design; the
  next milestone.

Skipped, with reason:

- A/B benchmark: no benchmark suite exists in this repository; the
  change is the M0 vertical itself.

## The owner's M0 acceptance checklist (run on the target host)

    sudo zenictra attach          # expect: the attach summary, fentry lane
    zenictra status               # expect: attached, gate off, player none
    zenictra on                   # terminal 1: prints observed letters
    # type: hello   -> "hello" prints inline (only A-Z and F8 pass)
    zenictra off                  # terminal 2: gate off, player wakes+exits
    zenictra on                   # lifecycle cycles: works again
    zenictra status               # expect: gate off, player none
    sudo zenictra detach          # expect: 4 pins removed, dir gone

Kernel-state checks along the way: `bpftool prog show` (the fentry
program), `sudo bpftool map dump pinned /sys/fs/bpf/zenictra/control`
(gate/pid slots), and `/sys/fs/bpf/zenictra/` listing the four pins.

## Known deferred work (deliberate, not forgotten)

- The layer-shell bubble spike (task 3) landed in this same task run
  (see the section below); the combined M0 (task 4) follows after the
  owner validates both halves on the target host.
- The audit-1 doc deferred "the kprobe fallback program" to the M0
  loader chain; that item is superseded by the project contract
  (fentry is the only lane — a fallback chain would violate the
  "no fallback lane" law). It is excluded, not forgotten.
- uinput injection (M1), the bubble position file (M2), the signed
  commits ruleset: after M0 proves stable on the target host.

## The layer-shell spike (task 3, landed)

The compositor problem, isolated from the kernel problem exactly as
the task ordered:

- third_party/wlr-layer-shell-unstable-v1.xml — the vendored
  wlr-protocols master copy (zwlr_layer_shell_v1/zwlr_layer_surface_v1
  v4, the protocol KDE KWin implements). The bindings are generated
  at compile time by the wayland-scanner macros (the same inline
  generation shape the wayland-client crate uses for its core
  protocol), with the stable xdg-shell's xdg_popup imported from the
  wayland-protocols crate for the layer surface's get_popup request.
- src/overlay/ — font.rs (the embedded 5x7 A-Z glyphs, pinned by
  tests), bubble.rs (the renderer — pure render_bubble, unit-tested
  geometry — plus the Wayland state machine: bind, empty input
  region, Top layer, anchor+margin, exclusive_zone(-1), keyboard
  interactivity None, the configure/ack ordering, the classified
  BubbleError vocabulary), and the `Bubble` handle the spike and the
  player share (socket fd + read lane exposed for poll integration).
- src/bin/overlay-spike.rs (the zenictra-overlay-spike binary): the
  timed sequence — "A" 3 s, hidden 2 s, "A" 3 s, clean exit — with a
  classified refusal when no Wayland session exists.

Verified here: the whole tree compiles, clippy/fmt/test green (36
tests including the renderer geometry and the font table), and the
spike binary's no-compositor refusal is real behavior. The visual
sequence itself needs the owner's KDE desktop — run
`zenictra-overlay-spike` and watch the appear/hide/appear cycle; that
verdict cannot come from this sandbox and is not claimed.

## The combined M0 (task 4, landed)

The player now renders into the bubble: the loop polls [the ring fd,
the signal wake pipe, the compositor socket] in one forever block;
keydown records drive `bubble.show(letter)` (the terminal print stays
as the diagnostic lane), F8 hides the bubble (the provisional M0
toggle — the M2 edit mode replaces it), and any bubble failure or
compositor close exits through the classified
`ExitReason::DisplayGone`. The start order in `on` is the task's own
acceptance criterion: the control map, the foreign-player check, the
bubble, and the ring all open BEFORE the gate flips, so a player that
fails to start never leaves the gate open — and the cleanup lane
(gate=0, pid=0) runs on every exit path.

Verified here: the whole tree compiles green (fmt, clippy -D
warnings, 36/36 tests), and the `on` refusal paths are real behavior
(not attached / no Wayland session). The full lifecycle
`attach -> on -> press A/F8 -> off -> detach` needs the owner's
KDE desktop (kernel >= 5.15) — the acceptance checklist above plus
the bubble's appear/hide behavior is exactly that run; no claim of a
live-kernel or live-compositor verdict is made from this sandbox.

## CI postscript (the push, the break, the fix — recorded for the estate's memory)

The first push of this task broke BOTH lanes, and both breaks were
real findings, not flakes:

1. The check lane failed at action resolution: the inherited
   `actions/cache` SHA pin carried a ONE-CHARACTER TYPO — `...e66a`
   where the real v6.1.0 commit reads `...c66a`. The pin never
   resolved upstream (verified: the API answers "no commit found"
   for the typo'd SHA); earlier green runs on the ebpf lane were
   runner-cache luck. Fixed by re-resolving the v6.1.0 tag through
   the API and pinning the verified commit.
2. The ebpf lane's new maps-section check grepped for `.maps`
   (dotted), but aya/bpf-linker emit the section named `maps`
   (dotless, the same shape as `license`) — the check failed against
   a healthy object. Fixed by grepping the dotless name; this time
   every CI grep pattern was re-run locally against the real built
   object before pushing (the lesson: test the gate's own commands,
   not only the code the gate compiles).

Both lanes are green on the fix commit (28ffad4): `build.sh
check-all -q` and `eBPF tap build` both report success.

## Postscript (night-independent-1, 2026-12-13)

The floor this audit records as 5.15 was raised to 6.1 by
night-independent-1 (the owner's law: no 5.x, no legacy systems).
The 5.15 references above are this document's contemporaneous
record; the living law is docs/KERNEL_COMPATIBILITY.md. Two of this
document's deferred items also resolved there: deny.toml /
cargo-deny landed (the serde family law), and the owner's
M0 acceptance gains a CI sibling — the proof battery
(scripts/proof/, the Dragon Guard - Proof lane) runs the same
lifecycle against a real kernel, a real uinput keyboard, and a
headless sway seat on every push.
