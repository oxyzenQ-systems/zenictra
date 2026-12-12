<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR Commercial
-->
# zenictra

Kernel-level floating interface for Wayland. Pure eBPF input tap,
zero daemon. Personal weapon, not a product. Linux, KDE, Wayland
only — no X11.

## Project contract

The locked decisions every milestone builds against:

- Lifecycle: `attach` (root, once per boot), `on` / `off` (regular
  user), `detach`. The kernel tap stays resident while pinned; the
  player lives only while `on`.
- One input path: `fentry:input_event` into a ring buffer. If the
  attach fails, print the reason and exit — there is no fallback
  lane.
- Overlay: Wayland layer-shell (KDE). No X11.
- No daemon, no socket, no PID file, no `input` group membership, no
  stats, no keystroke storage. The tap observes key events; it never
  records text.
- The bubble position file arrives with M2 and is the only
  persistent runtime state.
- Tap filter (M0): `EV_KEY` keydown, A-Z and F8.

## Repository layout

- `/` — the userspace package. Single package on the pinned stable
  toolchain (`rust-toolchain.toml`, 1.98.1). No workspace table: the
  root build graph never enters the eBPF path.
- `ebpf/` — the kernel-side tap. A DETACHED workspace (its own
  empty `[workspace]` table) on its own dated nightly pin
  (`ebpf/rust-toolchain.toml`), building the `zenictra-tap` BPF ELF
  object with aya-ebpf, `-Z build-std=core`, and the pinned
  bpf-linker. The version mirrors the root package (the provenance
  law).
- `scripts/` — the gates: `build.sh` (the stable lane's local CI),
  `gate-keepers.sh` (prerequisites, permissions, SPDX, version
  mirror, manifest hygiene, name casing, language), and
  `dev/bootstrap-ebpf.sh` (the one-command host bootstrap).

## Build

One-time host bootstrap (installs the dated nightly pin and
bpf-linker 0.11.1, idempotent):

    ./scripts/dev/bootstrap-ebpf.sh

Userspace (the stable lane):

    cargo build

eBPF object (the nightly lane — run from inside ebpf/):

    cd ebpf && cargo build --release

The object lands at `ebpf/target/bpfel-unknown-none/release/zenictra-tap`.
The current source is the pipeline-validation placeholder (a
minimal `fentry/input_event` probe); the M0 task replaces it with
the contracted tap.

## Gates

    ./scripts/build.sh check-all -q
    ./scripts/gate-keepers.sh

CI (Dragon Guard) runs both lanes on every push: the stable gate via
`build.sh check-all -q`, and the eBPF lane standalone (bootstrap,
gate-keepers, formatting, the release build with the committed lock,
and the ELF structure validation).

## Roadmap

- M0 — the vertical spike: the attach/on/off/detach lifecycle, the
  `EV_KEY` A-Z + F8 gate, the pinned control map and ring buffer,
  letters echoed to the terminal.
- Later — the Wayland layer-shell overlay.
- M2 — the bubble position file (the only persistent runtime state).

## License

AGPL-3.0-only OR Commercial — see [LICENSE](LICENSE) and
[COMMERCIAL_LICENSE.md](COMMERCIAL_LICENSE.md).
