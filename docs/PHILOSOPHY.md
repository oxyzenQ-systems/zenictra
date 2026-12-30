<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# zenictra Design Philosophy

> zenictra is "the quiet kernel witness" — a pure kernel-level eBPF
> input tap with a floating Wayland overlay, zero daemon, zero X11.
> The tap is the product; everything else is silent.

This document consolidates the design philosophy governing
zenictra's decisions. It is the canonical reference for why certain
designs were chosen, why entire classes of features are rejected,
and what a contributor should feel in their gut before proposing a
change to the core. Where a rule here overlaps a hard gate in
RULES.md, the gate wins; this file explains the reasoning that
produced the gate.

## 1. Boring: One Path, Done Perfectly

The tap has exactly one input path: `fentry:input_event` into a ring
buffer. If the attach fails, zenictra prints the reason and exits —
there is no fallback lane, no kprobe shadow path, no compatibility
shim waiting in a feature flag. A second path is not resilience; it
is two things to prove, two things to secure, and one thing to drift.
The refusal vocabulary (not root, kernel too old, lockdown active,
bpffs missing, BTF unreadable) is the alternative output, and every
refusal names its cause and its fix.

## 2. The kernel does the filtering

The 50-key domain (letters, digits, no-shift symbols, arrows —
nothing else) is enforced in the kernel, before the ring
buffer is woken. The tap is never woken for anything the player
cannot display. This is not an optimization first and a privacy
property second — it is both, and the order matters: the cheapest
data to protect is the data that never leaves the kernel.

## 3. No daemon, no socket, no state

zylaxion's daemonless bet is zenictra's birthright: the pinned BPF
maps ARE the state store, `attach` plants them once per boot and
hands them to the invoking user, and the player lives only while
`on` holds the gate. No PID files, no sockets, no watchdog, no
persistent runtime state (M2's bubble config file is the single
documented exception). A process that does not exist cannot crash,
leak, or be exploited while idle — see
[EBPF_ONLY_VS_DAEMON.md](EBPF_ONLY_VS_DAEMON.md) for the honest cost
accounting.

## 4. Wayland-only, layer-shell-only

The overlay rides `zwlr_layer_shell_v1` v4 and nothing else. No X11,
no legacy display lanes, no GTK/QWT toolkit, no font files (the
5x7 glyphs are embedded source constants). The bubble is software-
rendered on a memfd: click-through by construction (an empty input
region), portable across the layer-shell compositors, and auditable
as pixels — which is exactly how the proof battery audits it.

## 5. No claims without proof

Every behavior change rides the proof battery; every resource claim
rides the contract session; every kernel claim rides the KVM matrix.
A row states the fact it proved, not a smiley. What a lane cannot
prove, it says in its own docstring. This is the honesty law, and it
is the reason the CI fleet exists: the logs are the evidence, the
ledgers are the inventory, and a claim without an instrument is
marketing.

## 6. Minimal dependencies, easy to audit

The root crate carries aya, clap, nix, blake3 (the masked
provenance seal's hash lane), libc, and the wayland client
stack. The serde family is banned by name (the estate serializes
nothing); the eBPF lane's four aya-build passengers are documented,
version-exact, and shape-guarded. A dependency is a security
surface, an LTS surface, and an audit surface — every addition is a
policy decision, not an import.

## 7. LTS or nothing

The kernel floor is 6.6 LTS. The toolchains are pinned (stable
1.101.0 root, dated nightly eBPF). The MSRV is the pin. Upgrade
trains matter more than feature trains: zenictra is built to run
unchanged for years on the machines its owner controls, and the
pinned-pair law means the declared floor and the tested floor cannot
drift apart.
