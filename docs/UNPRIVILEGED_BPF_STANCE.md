<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# The unprivileged-BPF stance — what the kernel closed, what zenictra rides

The owner's question, stated honestly: the world is closing
`kernel.unprivileged_bpf_disabled` shut — mainline builds the gate
closed by default, the enterprise distros have had it closed for
years, and the 2025 oss-security advisory tells every distro to keep
it closed. Is zenictra's IP invested in a surface the kernel is
burying?

The answer is structural, and it does not depend on that sysctl at
all: **zenictra never rides unprivileged BPF.** The tap plants
through `sudo zenictra attach` — a privileged load once per boot,
with the pins handed to the invoking user afterwards. The user's
verbs (`on`, `off`, `status`) touch pinned maps and pinned links,
which ride the pin filesystem's ownership, not BPF program loading.
The unprivileged-BPF surface zenictra exercises is exactly zero:

| Surface | Who uses it | Where it appears |
| --- | --- | --- |
| `bpf(2)` program load | root only, at `attach` | the privileged verb |
| map creation + pinning | root only, at `attach` | the privileged verb |
| map read/write via pinned fds | the handover user | `on`/`off`/`status` |
| link pin/unpin | root at attach, root at detach | the privileged verbs |

The distinction that matters: an unprivileged user holding a pinned
map fd is not "unprivileged BPF" — the objects were created by root,
and the kernel's capability checks happened at creation time. The
estate's stance (and zylaxion's, whose UNPRIVILEGED_BPF_STANCE.md
this record adapts) is the same posture every serious BPF
deployment took years ago: privileged loads, least-privilege
consumers, nothing riding the closing door.

## The design consequence

Because the tap never needed the unprivileged surface, the
distro-level closure of `kernel.unprivileged_bpf_disabled` changes
nothing about zenictra's compatibility — the attach pre-flight
checks root privileges, lockdown posture, bpffs, and BTF, and none
of those four checks reads the sysctl. A distro hardening the sysctl
to `2` (locked forever) leaves zenictra's contract untouched.

## The honest remainder

What the stance does NOT claim: that zenictra is unaffected by BPF
security work in general. The fentry attachment target, the ring
buffer's memory accounting, and the pin filesystem's permissions are
all live kernel surfaces the estate keeps witnesses over — the KVM
matrix runs the real attach on real LTS kernels every push, and the
compatibility record (KERNEL_COMPATIBILITY.md) carries the floor's
dated history so a kernel-side change lands as a named fact, never a
surprise.

Measured against the tree's own code (the attach chain in
`src/ebpf/loader.rs`, the pin lane in `src/ebpf/pin.rs`), this
record is the standing answer to the sysctl question. It is dated to
the night-independent-3 era; a kernel-side change that moves the
answer gets a new dated entry, not a silent rewrite.
