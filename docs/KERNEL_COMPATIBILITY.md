<!--
  SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# zenictra Kernel & Distro Compatibility

The kernel floor the tap requires, and where the floor's verdicts
come from. A resolved entry is RESOLVED — not worked around: the
fix lives in the code and the entry records why, so nobody
re-litigates it as a zenictra bug later.

## The tested ceiling (night-cafe-5)

The floor has a mirror: the newest line the E2E fleet has PROVEN
green is **7.4 mainline** — a kernel NEWER than it is not refused.
`on`, `doctor` and `status` carry the honest warning ("too latest,
no smooth-run promise; running with care, as tuned") and the verbs
run; the doctor's exit verdict counts the shape as healthy with a
caution. The ceiling is a constant (`TESTED_CEILING` in
[src/ebpf/floor.rs](../src/ebpf/floor.rs)) that moves when the
owner's next tested line lands; the Kani corpus stays on the
refusing floor (the ceiling admits everything it reads — an
always-admit caution buys nothing from the bounded-model
ceremony).

## The kernel floor

zenictra requires **Linux 6.6 or newer** (the night-independent-3
law, the owner's call: no 6.5-and-older, no legacy kernels — the 6.6
LTS line is the floor). The attach chain probes the kernel's own surfaces at
attach time and refuses honestly when anything is missing:

- the kernel floor (6.6 — `attach` names the exact release it saw),
- kernel lockdown (integrity or confidentiality both refuse),
- the bpffs mount at `/sys/fs/bpf`,
- readable vmlinux BTF (`/sys/kernel/btf/vmlinux`) — the fentry
  lane resolves its attach target from it.

The floor is not a paper number: the CI proof lane
(.github/workflows/proof.yml) runs the WHOLE battery live on the
runner kernel (a 6.8-class kernel — above the floor) on every push:
the tap lifecycle, the injected-keyboard letter path with latency
measurements, the bubble's pixel facts, the ring burst. The
below-floor direction (an older kernel refusing every verb with the
floor named) is enforced by the loader's own pre-flight, pinned by
the unit tests over `kernel_floor_verdict`, and witnessed LIVE by
night-independent-3's supermassive-e2e lane: the KVM micro-VM legs
boot real below-floor kernels (5.4 focal GA, 5.15 jammy GA, 6.1
bookworm — the superseded floor) and assert the named refusal on
each, beside the live legs on 6.6 mainline, 6.8 noble GA, the
archive head, the pinned Debian trixie PREEMPT_RT kernel (6.12, the
nanosecond-determinism line, keyed as its OWN kernel line so no
plain line's pins ever judge an RT seat), and — since
night-masterzen-1 — the pinned mainline 7.4.0 witness: the newest
kernel the Ubuntu mainline archive serves, released 2026-12-20,
running the FULL battery live. The owner's ask named "kernel 7.5.0"
for this row; 7.5.0 does not exist (kernel.org's mainline release
IS 7.4), so the witness pins the newest kernel that exists and the
row moves to 7.5.x the day it is tagged — a battle-tested row is a
row a real kernel booted, never a number written ahead of its
release.

## The status report's support row

`zenictra status` carries the same verdict at report time (the
night-masterclass-elegance-1 second session): the `kernel:` row
re-runs the four probes read-only — the 6.6 floor over the release
string, lockdown, the bpffs mount, readable vmlinux BTF — and prints
`verified supported` only when all four hold, naming the first failing
probe in the attach order otherwise. The floor verdict comes from the
same pure parse lane the attach chain and the proofs run
(`src/ebpf/floor.rs`) — the status row invents no new check; it
re-words the existing one. The BTF probe is the cheap form: the
loader parses the BTF in full at attach, the status row answers its
readability from the kernel's own access check. No stats surface
rides this row: the M2 contract keeps the control map and the ring
buffer as the only kernel state.

## History of the floor

- The M0-era floor was 5.15 (night-init-engine-2's loader
  pre-flight, the aya-supported minimum at the time).
- night-independent-1 (2026-12-13) raised it to 6.1 per the owner's
  law. The loader's comparison, its messages, the tests, and the
  docs moved in the same change; the audit records for the M0 era
  still describe 5.15 as their contemporaneous fact, superseded by
  this entry.
- night-independent-3 (2026-12-13) raised it to 6.6 LTS per the
  owner's mandate ("the minimum supported kernel is version >6.6 lts+").
  The comparison cell, its messages, the tests (6.1 now refuses —
  the pinned supersession case), and the docs moved in the same
  change; the 6.1 references in the night-independent-1 records and
  the CHANGELOG are contemporaneous facts, superseded by this
  entry. The below-floor KVM witness legs the supermassive-e2e lane
  boots (5.4 focal GA, 5.15 jammy GA, 6.1 bookworm) now witness the
  6.6 refusal live in CI.

## Wayland seats

The bubble rides the layer-shell protocol (zwlr_layer_shell_v1 v4 —
the vendored third_party/wlr-layer-shell-unstable-v1.xml). The
owner's seat is KDE (KWin). The proof battery's CI seat is headless
sway — the protocol is the shared contract, and the compositor
differences are the reason the overlay spike and the proof lane
exist as separate seats from the owner's desktop acceptance.
There is no X11 lane, by contract and by law.
