<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# zenictra Glossary

The vocabulary the docs, the CLI, and the commit history share. Every
term is defined once and used the same way everywhere — a term that
drifts between docs is a bug.

## The project

- **zenictra** — the binary and the project: a pure kernel-level
  eBPF input tap with a floating Wayland overlay. Zero daemon, zero
  X11.
- **zylaxion** — the owner's reference estate (the mechanical
  keyboard acoustic engine). zenictra's infra estate — the gates,
  the release pipeline, the proof instruments, the kernel matrix —
  ports zylaxion's mature shapes, adapted and documented with honest
  deltas (the audit records name each delta).
- **oxyzenQ / rezky_nightky** — the maintainer identity the whole
  estate shares (the commits, the GPG key, the support lanes).

## The kernel side

- **the tap** — the eBPF program: `fentry:input_event` into a ring
  buffer, planted by `attach`, resident while pinned.
- **attach** — the root verb: load the tap, pin the control plane,
  hand the pins to the invoking sudo user. Once per boot.
- **the floor** — the 6.6 LTS kernel law: releases below `(6, 6)`
  refuse at attach with the release named (`kernel_floor_verdict`).
- **the pin plane** — `/sys/fs/bpf/zenictra/`: `tap` (program),
  `tap_link` (link), `control` (gate + player pid), `events` (ring
  buffer). Inspectable with stock bpftool.
- **the handover** — the SUDO_USER contract: attach runs as root and
  leaves the pins readable by the invoking user, so `on`/`off`/
  `status` run unprivileged.
- **lockdown** — the kernel integrity/confidentiality modes; both
  refuse the tap with the fix named.

## The user side

- **the player** — the `on` verb's foreground process: the gate is
  open, the bubble renders observed letters, Ctrl+C or `off` ends it.
- **the bubble** — the layer-shell overlay: a software-rendered
  memfd circle with the embedded 5x7 letter glyphs, empty input
  region (click-through by construction); in the edit mode
  (`zenictra edit`, the terminal lane) the
  region swaps to the bubbles' own boxes and the rings brighten.
- **the gate** — the control map's enabled bit; `on` opens it,
  `off` closes it (idempotent).
- **the observation domain** — the A-Z keydowns, and nothing
  else: three evdev letter rows (16..=25, 30..=38, 44..=50),
  enforced in the kernel (letters only since
  night-masterclass-5 — F1 left the domain when the edit mode
  moved to `zenictra edit`).

## The estate

- **Dragon Guard** — the CI fleet's name: every lane on every push.
- **the proof battery** — `scripts/proof/` (the python harness: tap
  lifecycle, latency, pixel facts, burst).
- **the resource contract** — `scripts/resource-contract/` (the RRC
  session: cold start, idle/sustained/burst CPU, RSS, self-exit, tap
  memory; the RRC-VERDICT sentinel).
- **supermassive** — `scripts/supermassive/` (the whole-chaos E2E:
  journey, metrics, storm, idle, static, repro, BTF; the
  MASS-VERDICT sentinel).
- **the kernel matrix** — `supermassive-e2e.yml`: KVM micro-VMs on
  real guest kernels; full batteries above the floor, refusal
  witnesses below it.
- **the gates** — `scripts/gate-keepers.sh` + `scripts/gates/` (the
  wholesale non-code checks) and the pre-commit hook that runs them
  at commit time.
- **MASS-RESULT / RRC-RESULT / PROOF-VERDICT** — the sentinel lines
  each instrument emits; the CI relay greps them (a VM cannot pass
  exit codes through qemu — the sentinels ARE the relay).
- **the ledger discipline** — a row states the fact it proved, not
  a smiley; a SKIP names its reason; superseded laws get named, not
  silently rewritten.
