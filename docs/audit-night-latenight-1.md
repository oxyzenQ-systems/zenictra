<!--
  SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-latenight-1 — sudo attach + zenictra on: the grant is the attach's own work

Task (the owner's word, 2027-01-02): the udev rule, the systemd
units, the login hand-over, the reboots — "ribet" (too complicated),
and the proof CI claimed never reached the owner's desktop. The ask
is the two-command contract and nothing else: `sudo zenictra
attach`, then `zenictra on`. No udev rule, no systemd unit, no
re-login, no reboot dance.

## The owner's report, read to its root

The desktop transcript (a fresh boot, the rule and both units
installed) showed two failures, and both are real:

1. **The hand-over unit never ran once.** The journal repeated, every
   twenty seconds, `zenictra-handover.service: Invalid environment
   variable name evaluates to an empty string: d##*/`. The unit's
   `ExecStart` carried a bashism, `${d##*/}`, inside `/bin/sh -c
   '...'` — but systemd parses `ExecStart` itself before any shell
   sees it, and `${...}` is its own environment-substitution grammar.
   The unit was refused at spawn time; the shell never started; the
   path unit re-fired it forever. On the owner's machine the "fix"
   was a loop that could not run.
2. **The uaccess grant hinged on a seat.** Even with the rule
   installed and re-triggered, `/dev/uinput` stayed `Permission
   denied` for the desktop user: the node is born at boot before any
   seat session exists, and on the owner's system logind's later
   re-apply never landed the ACL. The design's whole promise rested
   on a logind behavior no headless runner has.

Why CI stayed green through both: the proof lane never ran the
hand-over unit. It `sed`-replaced the attach line and ran
`systemd-analyze verify` on the result — a stub, not the unit — and
its own header said the logind half "needs a seat no headless runner
has, and nothing here claims it: the owner's next reboot is that
proof." The batteries opened the node with `chmod 666` ("the CI
shape"). The owner was the test, and the owner's machine said no.
That is the gimmick the owner named, and the record keeps it.

## The research: how an unprivileged `on` reaches /dev/uinput

The player creates kernel devices through `/dev/uinput` — the
pointer (absolute axes, the arrow keys, BTN_LEFT) and the
multitouch touchscreen (one slot per bubble). Three lanes were
weighed against the owner's contract and the estate's own laws:

| Lane | Pointer | Arrow keys | Multitouch | New resident | Config files | Verdict |
|------|---------|-----------|------------|--------------|--------------|---------|
| W. Wayland-native injection (`zwp_virtual_pointer_v1` + `zwp_virtual_keyboard_v1`) | yes | yes | **no** — no protocol lets a client synthesize `wl_touch`; only the RemoteDesktop portal/libei path can, with a portal and a permission dialog | none | none | Refused: the product's core (every bubble is a multitouch finger) would be lost, and a second compositor dependency would be added for the rest. |
| D. A root fd-handover daemon (the attach spawns a helper holding the device fds; `on` receives them over a unix socket) | yes | yes | yes | **a root daemon** | none | Refused: the estate's documented shape is "no daemon, no socket, no PID file"; a privileged long-lived process is the largest attack surface of the three and the most moving parts. |
| A. The attach arms the grant itself (one POSIX ACL entry for the invoking user on `/dev/uinput`, verified before the verb returns; `detach` revokes) | yes | yes | yes | none (one short-lived child) | **none** | **Chosen.** The smallest change that makes the contract true: the grant is the same entry logind's uaccess would have written, landed synchronously by the command the owner already types, with no third party in the loop. |

The kernel has no other door: eBPF cannot inject input, `/dev/input`
cannot be written to inject, and `uhid` would need the same node
access for far more code. `uinput` stays the engine; what left is
the plumbing that stood between it and the owner.

## What landed

- `src/inject/grant.rs` — the codec, pure: `system.posix_acl_access`
  decoded and encoded in the kernel's own record shape
  (include/uapi/linux/posix_acl_xattr.h), validated by a mirror of
  `posix_acl_valid` (fs/posix_acl.c: the tag order, rwx-only
  permissions, the id law, the mask a named entry demands). The
  exactness law: arming changes exactly one capability — the named
  uid gains rw — and every other entry keeps its effective rights bit
  for bit (an entry's dead bits, permission the old mask already
  withheld, are dropped rather than revived by the wider mask).
  Revoking drops the entry; when nothing named remains the stored ACL
  is removed and the mode's group bits are restored.
- `src/inject/grant_node.rs` — the node lane: the root-only arm and
  revoke over `/dev/uinput` (getxattr/setxattr/removexattr, no
  libacl — the tree stays pure Rust + libc), the read-back
  (byte-exact against the decision), and the real-open verification:
  a forked child takes the user's uid, primary gid and supplementary
  groups, then opens the node the way `on` does. A `setfsuid(2)` from
  0 to a nonzero id clears CAP_DAC_OVERRIDE and its kin from the
  effective set (capabilities(7)), so the open is decided by the
  node's own arithmetic for exactly that identity. The unprivileged
  refusal sentence and the retired-plumbing detector live here too.
- `attach`: the early-return lane (tap already attached) and the
  fresh plant both run the hand-over as one job — pins to the
  desktop user, then the grant for the same user — and the verb
  exits 1 when the tap stands but the grant did not land (named,
  never masked; `sudo zenictra on` still works).
- `detach`: root's detach revokes the grant in the same run, even
  when no pin stands; an unprivileged pin owner can detach but
  cannot revoke, and the line says so.
- `doctor`: the uinput row and bullet name the one command; a
  machine still carrying the retired rule or units gets one warning
  with the copy-paste removal recipe (the hand-over unit loops in
  the journal on such a machine — the owner's did).
- Retired, whole: `scripts/package/60-zenictra-uinput.rules`,
  `assets/zenictra-attach.service`, `assets/zenictra-handover.path`,
  `assets/zenictra-handover.service`, `src/mtouch/uaccess.rs`, the
  `setup` verb (`src/commands/setup.rs`, `setup_ledger.rs`) with
  its `--check/--emit/--json` surfaces, and the setup-only
  edit-distance matcher in the suggestion engine. The installer
  installs the binary and runs `sudo zenictra attach`; the
  uninstaller sweeps the retired files; both are 644/755-law clean.
- The CI lanes no longer open the node with `chmod 666`: the proof
  battery's grant step walks the real node (attach arms, `test -r
  -w` as the user passes, `getfacl` shows the entry, the idempotent
  re-attach re-verifies, `detach` revokes, the user is refused
  again, `attach` re-arms both), and the click, edit and supermassive
  batteries prove the grant by the same probe before any player
  spawns, and the granted user's own attempt to alter the node's
  ACL is answered EPERM — the owner law, run on every push. The syscall allowlist's closed sets for `attach` and
  `detach` carry the grant's own names (getxattr, setxattr,
  removexattr, chmod, clone/clone3, setgroups, setfsgid, setfsuid,
  wait4).

## What was proven, where

- **In the sandbox (this record's own run):** `cargo clippy
  --all-targets --all-features -- -D warnings` clean; `cargo fmt
  --check` clean; the full bin suite 559 passed (one pin reads the
  build lane as source-built and answers prebuilt-staged here — the
  sandbox has no disk for the pinned nightly, so the run rode the
  registry lane's prebuilt object; the source-built CI lane owns
  that pin). The grant codec: 18 pins, among them the kernel's own
  round trip on a tmpfs file — the record `setxattr(2)` stored came
  back byte-exact, a malformed record was refused EINVAL (the judge
  is the kernel, not the codec's own validator), the revoke
  collapsed the file to its mode. (A first draft of this record
  read an EINVAL on a cross-uid grant here as a kernel law; the CI
  runner disproved it in one run — the sandbox's user namespace
  maps one uid, the runner maps all. The law is `set_posix_acl`,
  fs/posix_acl.c: writing or removing an ACL takes the inode's owner
  or CAP_FOWNER, and `/dev/uinput` is root's — so the granted user
  can open the node and can never alter the grant.)
- **In CI (every push):** the grant lane on the GitHub runner's real
  `/dev/uinput`, as the bullet above states; the micro-VM leg runs
  the same product command as PID 1 with the session user `zed`.
- **Not claimed here:** the KDE seat itself. `zenictra on` on the
  owner's desktop is the owner's acceptance, and the next section
  is the one path it takes.

## What the first CI run caught (the lanes doing their job)

The first push came back with four red lanes, and every finding was
real:

- The proof harness spelled its probe `test -r -w FILE` — a syntax
  error (exit 2), not a verdict. The probe now joins its flags
  through `-a`.
- The grant step inherited an attached tap and read the early-return
  lane's "already armed" where it expected the fresh arm's "holds
  rw". The step now starts from a clean plane and walks both lanes
  by name; it ends clear, the lane's orchestration law.
- This record's first draft read an EINVAL on a cross-uid grant as a
  kernel law. The runner disproved it in one run: the sandbox's user
  namespace maps one uid, the runner maps all, and a file owner may
  arm an entry for any uid. The law is `set_posix_acl` (fs/
  posix_acl.c): writing or removing an ACL takes the inode's owner
  or CAP_FOWNER, and `/dev/uinput` is root's. The proof battery now
  runs that law as the granted user on every push — a `setxattr` and
  a `removexattr` of the node's ACL are both answered EPERM.
- The verification child's group list came from `getgrouplist(3)`,
  and on the glibc runner that reaches libnss_systemd's userdb
  socket — `epoll_create1`, `timerfd_create` and friends inside the
  root verb, outside attach's pinned syscall set. The shipped musl
  binary never had that path (musl reads `/etc/group`); the lane now
  reads `/etc/group` itself on every build — a pure parser, pinned,
  no NSS, no socket.
- Under miri the filesystem round trip is compiled out and left its
  imports behind; they ride the same `cfg(not(miri))` now.

## The owner's machine, in three commands

1. Pull this commit's build (or `./scripts/package/install-on-my-machine.sh`,
   which sweeps the retired files itself).
2. `sudo zenictra attach` — the summary ends with `uinput grant:
   <user> (uid N) holds rw on /dev/uinput — verified by a real open
   as that user`.
3. `zenictra on`.

`zenictra doctor` names any retired file still installed with its
removal recipe; after a reboot, step 2 again — and nothing else.

## Deferred, named

- The `/run/user` scan in the hand-over's recipient resolution stays
  for the root shell `sudo` never touched (`su -`); it is a fallback
  by the old boot lane's design and the owner may retire it.
- No version bump and no tag: the owner's call.
