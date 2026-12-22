<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

  A LIVING DOC: the pin table moves with every measured push; the
  discipline for each entry is in RULES.md. Nothing below is a
  guess — every number is a measured live reading named with its
  seat, or it is not here.
-->
# The daemon shape ledger (night-frontier-Z10 row A)

The estate publishes, on every full-battery KVM leg, the
measured difference between the two architectures
[EBPF_ONLY_VS_DAEMON.md](EBPF_ONLY_VS_DAEMON.md) describes: the
daemon shape's cost of EXISTING between keystrokes (the
residency it must hold to answer a control protocol forever)
against the estate's cost of the same interval (nothing, at
every layer the census can read). Both sides measured on the
same seat, the same kernel line, the same push — the same
window.

## The witness, and the pin discipline

The measured subject is `ydotoold` from ydotool v1.0.4 — the
last upstream release, the revision Debian and Ubuntu package
(the daemon shape users install from their distro today). The
SOURCE is the pin:

- tarball:
  https://github.com/ReimuNotMoe/ydotool/archive/refs/tags/v1.0.4.tar.gz
- sha256:
  ba075a43aa6ead51940e892ecffa4d0b8b40c241e4e2bc4bd9bd26b61fde23bd
  (verified in the staging lane before the build)

The binary is derived per lane inside the pinned ubuntu:24.04
container (C99 + libc only, the `ydotoold` target alone), and
its own sha256 rides every battery row — the cross-run
provenance signal: the source is frozen, so a moving binary
digest names the toolchain or the container, never the
subject. The estate's own code never imports, links, or vendors
the witness; the battery spawns it as its measured subject and
reaps it in its own teardown.

## The census, and what it pins

Over a 10 s idle window (after a 1 s settle), spawned as the
session user with its socket on a private path:

- the daemon's held-fd surface: every fd categorized by its
  /proc link target (socket, the uinput device, anon inodes,
  the null/urandom devices) — an fd OUTSIDE the pinned
  categories is the artifact's held surface growing, red the
  push it lands (the drift signal for the pinned artifact);
- the residency quantities, pinned per kernel line with bands:
  VmRSS (kB) and the fd count — the table below, day one
  calibration-open (the first green run's readings are the
  pins);
- the control socket's LIVENESS, counted in the kernel's own
  /proc/net/unix table (a bound socket is in the kernel's
  table; a stale file is not);
- the CPU ticks and context-switch deltas, published as
  observed notes only (the seat's scheduler carries an idle
  blocked daemon's wakeups — the 'on' row's poll-cadence
  discipline, honestly not the artifact's contract);
- the estate's census, the same window: the process table and
  the kernel's unix table scanned — 0 zenictra processes, 0
  zenictra sockets, every push (while attached, the estate's
  residency is the pinned kernel objects, the witness tax's
  own domain — zero userspace, always).

## The pin table

| Line | rss_kb (pin, band) | fds (pin, band) | Provenance |
| --- | --- | --- | --- |
| (calibration-open day — the first green full-lane readings are the pins) | | | |

## The honesty shapes, stated

- ONE pinned daemon shape at idle, not a claim about all
  daemons — the class is named by the architecture, the number
  is the pinned artifact's.
- The fair-workload question is named: the daemon's whole
  whole reason to exist is to sit between keystrokes; the estate's
  whole claim is nonexistence between keystrokes; idle IS the
  comparison.
- The runner lane carries the named note, never a verdict (a
  shared CI hypervisor is nobody's measurement seat for a
  foreign artifact; the comparison's seats are the pinned
  kernel legs where the rootfs stages the witness).
- What the census does NOT claim: no security verdict on the
  witness (the held-surface row is drift detection, not an
  audit); no performance verdict (the CPU notes are observed,
  never pinned); and no claim about the daemon's active
  workload (the estate's active costs are the RRC session's
  and the witness tax's own territories).

## The rebuild

The battery rides the supermassive full lane on every
full-battery KVM leg: run the e2e lane, or locally
`sudo scripts/supermassive/supermassive-test.sh --full
--binary target/release/zenictra` on a seat that stages the
witness. The judges' controls run rootless anywhere:
`python3 scripts/dev/dryrun-daemoncompare.py`.
