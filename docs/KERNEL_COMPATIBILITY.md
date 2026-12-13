<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR Commercial
-->
# zenictra Kernel & Distro Compatibility

The kernel floor the tap requires, and where the floor's verdicts
come from. A resolved entry is RESOLVED — not worked around: the
fix lives in the code and the entry records why, so nobody
re-litigates it as a zenictra bug later.

## The kernel floor

zenictra requires **Linux 6.1 or newer** (the night-independent-1
law, the owner's call: no 5.x, no legacy kernels — the 6.1 LTS line
is the floor). The attach chain probes the kernel's own surfaces at
attach time and refuses honestly when anything is missing:

- the kernel floor (6.1 — `attach` names the exact release it saw),
- kernel lockdown (integrity or confidentiality both refuse),
- the bpffs mount at `/sys/fs/bpf`,
- readable vmlinux BTF (`/sys/kernel/btf/vmlinux`) — the fentry
  lane resolves its attach target from it.

The floor is not a paper number: the CI proof lane
(.github/workflows/proof.yml) runs the WHOLE battery live on the
runner kernel (a 6.8-class kernel — above the floor) on every push:
the tap lifecycle, the injected-keyboard letter path with latency
measurements, the bubble's pixel facts, the ring burst. The
below-floor direction (a 5.x kernel refusing every verb with the
floor named) is enforced by the loader's own pre-flight and pinned
by the unit tests over `kernel_floor_verdict`; a live below-floor
CI leg (booting a real 5.x kernel, the way the zylaxion estate does
it) is deliberately deferred until the estate's KVM matrix era —
the refusal code path is the same classified lane the tests cover.

## History of the floor

- The M0-era floor was 5.15 (night-init-engine-2's loader
  pre-flight, the aya-supported minimum at the time).
- night-independent-1 (2026-12-13) raised it to 6.1 per the owner's
  law. The loader's comparison, its messages, the tests, and the
  docs moved in the same change; the audit records for the M0 era
  still describe 5.15 as their contemporaneous fact, superseded by
  this entry.

## Wayland seats

The bubble rides the layer-shell protocol (zwlr_layer_shell_v1 v4 —
the vendored third_party/wlr-layer-shell-unstable-v1.xml). The
owner's seat is KDE (KWin). The proof battery's CI seat is headless
sway — the protocol is the shared contract, and the compositor
differences are the reason the overlay spike and the proof lane
exist as separate seats from the owner's desktop acceptance.
There is no X11 lane, by contract and by law.
