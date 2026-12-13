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
  root build graph never enters the eBPF path. `build.rs` stages the
  eBPF object (a nested `rustup run <nightly> cargo` build inside
  ebpf/) into `OUT_DIR` for the loader to embed.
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
bpf-linker 0.11.1, idempotent — the ROOT build needs it too: the
build script stages the eBPF object into the binary):

    ./scripts/dev/bootstrap-ebpf.sh

Userspace (the stable lane; embeds the eBPF object via a nested
nightly build — see build.rs):

    cargo build

eBPF object standalone (the nightly lane — run from inside ebpf/):

    cd ebpf && cargo build --release

Either lane produces the same object at
`ebpf/target/bpfel-unknown-none/release/zenictra-tap`; the root build
stages it into `OUT_DIR/zenictra-tap.o` for the loader's
`include_bytes`.

## The M0 CLI (terminal player)

The lifecycle, once per boot then per session:

    sudo zenictra attach    # load the tap, pin the control plane
    zenictra status         # read-only report
    zenictra on             # open the gate, print observed letters
    zenictra off            # close the gate (idempotent)
    sudo zenictra detach    # remove every pin

`on` runs the terminal player in the foreground: observed letters
print inline (typing-like), F8 prints `[F8]`; Ctrl+C or `off` (from
another terminal) stops it — every exit path closes the gate and
clears the player pid slot. `attach` hands the pins to the invoking
sudo user, so `on`/`off`/`status` run unprivileged. A second `on`
while a player lives refuses; a stale pid slot is taken over.

Kernel state is inspectable with stock bpftool: the pin directory
`/sys/fs/bpf/zenictra/` carries `tap` (program), `tap_link` (link),
`control` (gate + player pid), `events` (ring buffer).

## The overlay spike (task 3, the compositor problem alone)

The layer-shell bubble, standalone, on the desktop:

    zenictra-overlay-spike

It connects to the session's Wayland compositor, raises a Top-layer
surface (anchored top-left, margin, `exclusive_zone(-1)`, no keyboard
interactivity, an EMPTY input region so clicks pass through), and
walks a timed sequence: bubble "A" visible 3 s, hidden 2 s, visible
again 3 s, then a clean exit. The bubble itself is software-rendered
(memfd + wl_shm, a filled circle, a ring border, and the embedded
5x7 letter glyphs — no toolkit, no font dependency). The protocol
bindings are generated at compile time from the vendored
wlr-protocols XML (third_party/).

## Gates

    ./scripts/build.sh check-all -q
    ./scripts/gate-keepers.sh

CI (Dragon Guard) runs both lanes on every push: the stable gate via
`build.sh check-all -q`, and the eBPF lane standalone (bootstrap,
gate-keepers, formatting, the release build with the committed lock,
and the ELF structure validation).

## Roadmap

- M0 — DONE (terminal half): the attach/on/off/detach lifecycle, the
  `EV_KEY` A-Z + F8 gate, the pinned control map and ring buffer,
  letters echoed to the terminal.
- M0 overlay — the Wayland layer-shell bubble spike (a separate
  binary first, then the player drives it).
- Later — uinput injection (M1), the bubble position file (M2, the
  only persistent runtime state).

## License

AGPL-3.0-only OR Commercial — see [LICENSE](LICENSE) and
[COMMERCIAL_LICENSE.md](COMMERCIAL_LICENSE.md).
