<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# The eBPF-Only Bet — an Honest Ledger

zenictra crossed the same architecture line the zylaxion estate
crossed on purpose: there is no userspace daemon era in its history
at all. The input path is a pure-Rust eBPF tap with pinned kernel
maps as the only state; the player is a foreground verb, not a
resident service. This document is the honest cost accounting of
that decision — what the eBPF-only shape wins, what it genuinely
costs, and which user the trade serves. It is written to be quotable
against the project: every "win" row names the mechanism that
verifies it, and every "cost" row keeps its irreducible remainder
instead of hiding behind a mitigation.

## 1. The Two Architectures, Stated Plainly

**The daemon shape** (what most tools of this class ship): a resident
userspace process opens an input device (or an evdev grab), holds a
socket or a D-Bus endpoint, keeps configuration in memory, and
answers a control protocol forever.

**The eBPF-only shape** (what zenictra ships): the kernel program
observes the input stream at `fentry:input_event` and pushes into a
ring buffer; pinned maps hold the gate and the player pid; the
player is a foreground process that exists only while the gate is
open.

## 2. The Wins (each verified by an instrument)

| Win | The mechanism that verifies it |
| --- | --- |
| No resident process to crash between keystrokes | the pid slot contract — the player does not exist while `off` holds; `status` reports the truth either way |
| No device grab, no `/dev/input` access, no udev rules | the tap reads the kernel's own `input_event` call site — the filter law, proven over all 2^32 keycodes by the Kani lane |
| No socket to secure, no D-Bus policy to write | the pin plane is the only control surface; `ls /sys/fs/bpf/zenictra/` IS the API inventory |
| Unprivileged control without a daemon | the SUDO_USER handover — `on`/`off`/`status` run as the user against pins root planted |
| Kernel-side filtering (nothing leaves the kernel) | the in-kernel 50-key domain filter; the ring buffer is never woken for refused keys |
| One boot-time verb | `attach` once, then user verbs forever — the lifecycle journey battery walks every shape live |

## 3. The Costs (each kept, none hidden)

| Cost | The irreducible remainder |
| --- | --- |
| The kernel floor is real | eBPF with BTF and fentry needs a modern kernel — the 6.6 LTS law exists because the shape demands it, not because the docs wanted a number. Below-floor kernels refuse, and the KVM witnesses prove the refusal live. |
| No compatibility shim lane | an old kernel cannot be talked into working by a userspace fallback — the single-path law refuses honestly instead of degrading silently |
| Root is needed once per boot | `attach` is a privileged verb; on hosts where the user cannot sudo, the tool cannot run — there is no setuid bridge and none will be added |
| The control surface is files, not sockets | tooling that expects a D-Bus/HTTP API finds pin files instead; bpftool is the inspection instrument, and `zenictra status` is the humane front |
| The player dies with the session | a display-server disconnect ends the player by design — there is no daemon to respawn it; `on` is the respawn |

## 4. Who the Trade Serves

The trade serves the user who wants a kernel-level input witness
with a minimal trusted-computing base: no resident third-party
process, no device access, no persistent state, and every claim
verifiable with stock tools (bpftool, the pin directory, the proof
battery). It does not serve the user who needs a network-controllable
service or a pre-6.6 kernel — and the project says so, at attach,
with the reason named.

## 5. The Comparison, Measured (night-frontier-Z10 row A)

The doc's comparative half was architecture-class prose with no
numbers — the Z3 pattern (a claim that rode architecture) applied
to it: the comparison is now a census, measured live on the same
seat, the same kernel line, the same push. The witness is
ydotool v1.0.4's `ydotoold` — the daemon shape the distros ship
today — source sha256-pinned in the lane that stages it, spawned
as the session user, its residency censused over a 10 s idle
window while the estate is censused in the same window:

- the daemon holds: 1 process, 1 live socket (counted in the
  kernel's own /proc/net/unix table, not by a file), a held-fd
  surface (each fd categorized — socket, the uinput device, anon
  inodes; an fd outside the pinned categories is the artifact's
  surface GROWING, red), RSS pinned per kernel line with a band,
  and its CPU ticks and context switches published as observed
  notes (the seat's scheduler, not the artifact's contract);
- the estate between sessions holds: 0 processes, 0 sockets —
  measured from the process table and the kernel's own unix
  table, not argued from the architecture. While attached, the
  estate's residency is the pinned kernel objects (the witness
  tax's own domain) — zero userspace, always;
- the contrast row restates both sides as one quotable fact on
  every full-battery leg's ledger.

The honesty shapes, stated: this measures ONE pinned daemon
shape at idle (the last upstream release, the revision the
distros package — not a claim about all daemons); the source is
the pin and the binary is derived per lane, its sha256 riding
every row; the fair-workload question is named (the daemon's
whole reason to exist is to sit between keystrokes — the
estate's whole claim is nonexistence between keystrokes — so
idle IS the comparison); and the runner lane carries a named
note instead of a verdict (the comparison's seats are the
pinned kernel legs, where the rootfs stages the witness).

The readings and pins live in
[DAEMON_SHAPE_LEDGER.md](DAEMON_SHAPE_LEDGER.md); the
instrument is the daemon comparison battery in the supermassive
full lane (sm_daemoncompare.py), its judges controlled
rootless by the dry-run (scripts/dev/dryrun-daemoncompare.py).
