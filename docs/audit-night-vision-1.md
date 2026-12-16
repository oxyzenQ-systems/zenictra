<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# Audit — night-vision-1 (2026-12-14)

The owner-vision build-out: the discussion-and-research record the
owner pinned ("pastikan zenictra gue itu seperti yang gue inginkan")
translated into shipped code, gate by gate. This is the dated
record of what landed, what was verified for real on this machine,
and what is deliberately left to CI and to the owner's desktop.

## What the owner asked for, and where it landed

| The vision's line | The shipped answer |
| --- | --- |
| Terminal starts zenictra, configured bubbles pop up | `zenictra on` loads `~/.config/zenictra/zenictra.toml` (a missing file plants the default movement square), raises the scene before the gate flips |
| Drag bubbles onto game/browser buttons | The edit mode (F8): the input region flips on, press-drag-release moves the bubble, the drop persists into the config |
| Press the key, the button at the bubble gets clicked (hold = held) | The injection lane: one uinput virtual pointer, absolute axes + BTN_LEFT; tap/hold modes ride the M2 value law (press AND release through the tap) |
| Up to 100 bubbles, keys a–z | `config::MAX_BUBBLES = 100`, one bubble per lowercase key, duplicates refused |
| Purple `#a855f7` + grey gradient, opacity adjustable, 12–64 px | The scene renderer: vertical gradient through premultiplied ARGB at the config's opacity; the size band enforced at validation |
| `sudo zenictra attach`, then `zenictra on` | Unchanged M0 lifecycle; `on` now carries the config + scene + injector start sequence |
| No serde (the owner's ban) | The TOML parser and writer are hand-written (`src/config.rs`); check-dep-bans stays green on every lock |

## What was verified on this machine (the honest list)

- 81 unit tests green, clippy `-D warnings` clean across
  all targets, `cargo build --release` green (the nested nightly
  lane re-built and re-embedded the M2 tap object).
- The eBPF lane: `cargo build --release --locked` and
  `cargo fmt --check` green inside `ebpf/` with the pinned
  nightly + bpf-linker 0.11.1.
- The commit gate green on every commit in the lane (version
  mirror, staged-mode law, pin sweep).
- NOT verifiable in this container (named, not hidden): no
  `/dev/uinput` node, no compositor, no CAP_BPF — the runtime
  verdicts belong to the proof battery on the CI runners (root,
  real kernel, headless sway) and to the owner's KDE desktop.

## The commits (the micro-commit ledger)

1. the config file lands: the bubbles, the bands, the serde-free
   TOML (`src/config.rs`, `test/config_tests.rs`,
   `assets/zenictra.toml.example`)
2. the tap carries both halves of the key event (filter.rs, the
   ebpf main, the loader contract, the tests)
3. the virtual pointer: uinput in, clicks out (`src/inject.rs`,
   `test/inject_tests.rs`)
4. the scene: every bubble on one surface
   (`src/overlay/scene.rs`, `test/overlay/scene_tests.rs`)
5. the spike rides the scene (the hidden lane, the default layout)
6. the player rides the scene: keys become clicks (player.rs,
   on.rs; bubble.rs retired)
7. the proof battery reads the clicks back (pr_click.py,
   pr_window.py's M2 shape, nightproof.py)
8. the docs catch up (this file, the README's contract, the
   CHANGELOG, the law files)

## The deliberately-unchanged laws

- One input path, no fallback chain; the kernel floor 6.6 LTS; no
  X11; no daemon; no serde; versions owner-owned (no bump, no tag).
- The pricing mirror and the support policy: untouched (the sync
  rule did not trigger — no price moved).
- The dependency graph: zero new crates (the whole M1+M2 build-out
  rides aya, clap, nix, libc, wayland-client/scanner/protocols,
  bitflags — the locks' fingerprint is unchanged, and
  check-dep-bans proved it again on this lane's head).
