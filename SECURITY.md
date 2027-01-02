<!--
  SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# zenictra Security Policy

zenictra attaches into the kernel and observes input events. That
sentence carries the whole security posture: this document states the
contract, what the tool refuses to do by design, and how to report.

## The security contract

These are the project's locked laws (README, "Project contract") —
they are security decisions, not conveniences:

- **Passive tap, zero device access.** The eBPF program hooks
  `fentry:input_event` and observes key events in a ring buffer. It
  never opens `/dev/input/event*`, never grabs a device, never
  writes into the input stream. The one output lane is the
  injector's own virtual pointer (`/dev/uinput`, named
  `zenictra-virtual-pointer`): a device the project creates, never
  a captured one.
- **The 50-key domain only, no text storage.** The in-kernel filter
  admits `EV_KEY` presses and releases of exactly the 50-key domain
  — a..z, 0..9, the ten no-shift symbols and the four arrows
  (widened at night-cybergym-3; F1 left it with the terminal edit
  lane, night-masterclass-5).
  There is
  no keystroke buffer, no stats map, no persistence of anything
  observed. The bubble config file (M2, under
  `~/.config/zenictra/zenictra.toml`) is the only runtime state the
  project will ever carry.
- **No daemon, no socket, no PID file.** Nothing for an attacker to
  talk to. The lifecycle is verbs (`attach`/`on`/`off`/`detach`),
  the state lives in pinned BPF maps owned by the kernel.
- **One input path, no fallback chain.** If `fentry:input_event`
  cannot attach (kernel below the 6.6 floor, lockdown active, BTF
  missing, bpffs unmounted), attach names the exact reason and
  exits. There is no silent downgrade lane that would quietly
  weaken the tap's posture.
- **Unprivileged verbs are read-mostly.** `on`/`off`/`status` open
  the pinned maps; `attach` hands the pins to the invoking sudo
  user. The player needs no privileges and no group membership:
  the `/dev/uinput` grant is one ACL entry `sudo zenictra attach`
  writes for that user on the node itself (read back, then proven
  by a real open AS that user in a short-lived child; never
  `/dev/input`), revoked by `sudo zenictra detach` and cleared by
  the next boot. Writing or removing a POSIX ACL takes the inode's
  owner or CAP_FOWNER (`set_posix_acl`, fs/posix_acl.c), and the
  node is root's: the granted user holds rw on `/dev/uinput` but
  can never alter, widen, or forge the grant — only root's attach
  and detach touch it (night-latenight-1; the proof battery runs
  the refusal as the granted user on every push).
- **No telemetry, no network.** The binary contacts nobody. CI
  fetches toolchains; the product does not.

## Kernel prerequisites (the honest refusals)

- Linux **6.6 LTS or newer** (the night-independent-3 law; 6.5 and
  older are refused — no legacy systems).
- `CONFIG_DEBUG_INFO_BTF=y` (the fentry lane resolves its target
  from `/sys/kernel/btf/vmlinux`).
- bpffs mounted at `/sys/fs/bpf`.
- Lockdown not active in a mode that blocks BPF program load
  (integrity/confidentiality both refuse, named honestly).

## Reporting a vulnerability

Email **[oxyzenQ@proton.me](mailto:oxyzenQ@proton.me)** with
"zenictra security" in the subject. Include the commit SHA you
audited and a reproduction. Reports are answered in the order they
arrive; a fix lands with the normal gates (the full battery runs on
every push — the proof lane included) and credit in the change log
unless you ask to stay anonymous.

**Do not open public issues for unconfirmed vulnerabilities.**
