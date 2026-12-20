<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-frontier-Z2 — the countable-precision pass: the syscall economy of one touch pinned exact, the verifier's admission cost pinned per kernel leg

Task: land the vault's two remaining deferred depth moves (D and E
— the owner approved both this session; the vault is empty now),
each with an instrument that can fail, each verified so the
precision is proven real and not a gimmick; sync every doc that
touches them; watch the CI lanes to green. No new verb, no new
flag, no new kernel state (the M2 contract stays the control map
and the ring), no serde, no storage, no second path, no telemetry,
no version bump — the deepening rides entirely inside what exists.

## D — the syscall economy contract

"Presisi" that can be counted with a finger: the exact syscall
count K per complete touch lifecycle (press to ABS_MT frames to
lift), pinned by the stock strace. The battery
(`scripts/supermassive/sm_economy.py`, its own player spawn under
the tracer):

- The counting window is anchored on the trace itself: from the
  touchscreen fd's UI_DEV_CREATE (the device going live — the
  1116-byte setup write and the UI_SET_* ioctls stay outside) to
  the last lift-frame write (the teardown's UI_DEV_DESTROY stays
  outside). The touchscreen fd is identified by its own setup
  vocabulary — BTN_TOUCH (0x14a) and the ABS_MT axes — the only
  uinput fd that speaks it; both strace spellings (symbolic
  BTN_TOUCH and raw 0x14a) parse.
- The pins: 5 typed keys must produce EXACTLY 10 writes on the
  touchscreen fd (5 down frames of 144 bytes — six 24-byte events:
  the slot, the fresh tracking id, both positions, BTN_TOUCH, and
  the closing SYN — and 5 lift frames of 96 bytes — four events)
  and EXACTLY 5 clock_nanosleep (the 40 ms hold each), with ZERO
  ioctls, ZERO reads, and no third write on the device fd inside
  the window. K = 3 syscalls per touch lifecycle, and the count is
  not an average or a band.
- The rows that can fail: a per-event write lane (the naive shape —
  dozens of 24-byte writes) refuses the parse with the reason named
  (no whole frame ever landed); a split-frame drift FAILS the
  economy row and the frames row with the sizes listed; a stray
  mid-lifecycle ioctl FAILS the third row. All three negative
  controls were driven through the REAL parser locally before the
  push (below).
- What the battery refuses to pin, stated in the row itself: the
  loop's own bookkeeping — the poll wakes that carry the key TO
  the tap and the bpf lookups the books read — rides an observed
  NOTE row only. The compositor's wake pattern (frame callbacks,
  socket traffic) is not this estate's contract; the touch lane's
  economy is. And the ring's own consume stays mmap: zero syscalls
  per record is the point, not a number to count.

Staging: `strace` joins the runner lane's apt set
(supermassive.yml) and the KVM guest's rootfs build
(supermassive-e2e.yml — the rootfs cache key hashes the workflow
itself, so the guest rebuilds with the tracer in it).

## E — the verifier-contract row on the KVM legs

The LTS-drift instrument riding the existing legs: the kernel's
own admission cost for the loaded program. The row
(`_verifier_rows` in sm_tap.py, called inside the tap battery's
typing window beside the Z1 budget rows):

- The data source is the PINNED program's own fdinfo:
  `verified_insns`, the count of instructions the verifier
  PROCESSED (env->insn_processed, commit aba64c7da983 "bpf: Add
  verified_insns to bpf_prog_info and fdinfo" — landed v5.16, so
  every floor-leg kernel carries it; the field's kernel-side
  spelling was read from the v6.6 source itself before the parser
  was written). bpftool does not print the field yet (the
  bpftool-side patch was still under review upstream), and a
  pinned program cannot be open(2)ed at all (the pin's fops answer
  -EIO — kernel/bpf/inode.c's bpffs_obj_fops, read from the
  source too), so the battery holds the pin's fd ITSELF through
  one documented bpf(BPF_OBJ_GET) syscall — the kernel's own ABI,
  the same surface bpftool rides internally, never a wrapper
  around anything — reads /proc/self/fdinfo/<fd>, and closes the
  fd the moment the read is done (the leave-no-residue law).
- The pins, each named: the prog_type is the tracing family (26 —
  the fentry lane); the fdinfo's prog_id is the bpftool row's own
  program id (one program measured, not two); verified_insns is
  nonzero (the kernel filled it); it covers the whole final image
  (the verifier never admits an image it never walked —
  verified_insns >= the xlated count the Z1 row pins); and it rides
  inside a LABELED engineering band of 1000 processed instructions
  (16x the straight line's 62-insn image — a band, stated as one,
  never a law).
- The published number is the drift signal: the row prints the
  kernel release and the processed count on every push, on the
  runner lane and every full-battery KVM leg (6.6, 6.8, latest) —
  an LTS bump that silently changes the admission cost is named
  before a user meets it, and the band is the fail line that
  catches a fundamental change.

### The open loop's first catch — the row's own fd-holder flaw

The first push measured the economy battery GREEN on the real
runner (K = 3 pinned against real strace: "5 touches typed cost
exactly 10 writes and 5 clock_nanosleep") while the verifier row
failed with a named, genuine design flaw: the row's first shape
scanned the LIVE PLAYER's fdinfo for a program fd and found
zero — correct measurement, wrong premise. The player holds only
the pinned MAP fds (the control, the ring, the dropped ledger);
the PROGRAM fd lives and dies inside the `attach` process (once
per boot), and by battery time nobody holds it. The fix is the
pin's own fd: BPF_OBJ_GET on /sys/fs/bpf/zenictra/tap hands the
battery the fd, the fdinfo read is the kernel's own answer, and
the closure keeps the residue law. The local dry-run grew the
honest verification for it: the syscall mechanics are proven
live on this host (the kernel answers the unprivileged
BPF_OBJ_GET with a named refusal — the marshaling reaches the
kernel and back), the fdinfo verdicts ride a REAL fd (/dev/null)
so the finally's closure is asserted, not assumed, and the
breach shapes (wrong type, short walk, zero fill, past the
band, id mismatch, a pin not holding a program) each fail with
the breach named.

## What was deliberately NOT done

- No loom, no new Kani harnesses, no Rust changes at all: D and E
  are instruments over the existing artifact — the tree's behavior
  is untouched, which is the point (depth, not surface).
- The verifier log itself is not captured (the loader does not
  ask for one, and inventing a print lane for it would be a
  telemetry-shaped hole); verified_insns is the kernel's own
  persisted record of the same fact.
- No arm64 changes: the economy and verifier rows ride the x86
  supermassive lanes (the runner and the KVM legs); the arm64
  lane runs the proof battery, unchanged — named here so the
  seat coverage is stated, not implied.

## The verification posture, stated honestly

The sandbox kernel is 5.10.134 — below the estate's 6.6 floor — so
the full battery stays CI-carried (the standing posture for both
supermassive lanes; what cannot run here does not get faked here).
What DID run locally, before the push:

- The Python compile of all three edited battery modules, and the
  engine's import with the economy battery wired.
- The live dry-run of the economy parser against synthetic
  strace fixtures — the REAL parse code, driven byte-shaped like
  strace's own output: both spellings (symbolic BTN_TOUCH and raw
  0x14a) pin exactly (K = 3, 144/96 frames, 0 ioctls, 0 reads);
  all three negative controls FAIL as designed (the per-event lane
  refuses the parse with the reason named; the split-frame drift
  and the stray ioctl each fail their rows with the counts
  listed). The loop-bookkeeping NOTE row reads observed-only, as
  written.
- The live dry-run of the verifier rows against a synthetic
  fdinfo (the REAL verdict logic; the pin's fd monkeypatched onto
  a real /dev/null fd so the row's finally REALLY closes it, the
  closure asserted): the healthy case pins with the published
  number; six breach shapes — a wrong type, a short walk, a zero
  fill, past the band, an id mismatch, a pin not holding a
  program — each FAIL with its breach named. The BPF_OBJ_GET
  syscall mechanics are proven live on this host: the kernel
  answers the unprivileged call with a named refusal (the
  marshaling reaches the kernel and back).
- The YAML parse of both edited workflows.
- The wholesale gate-keepers run green end to end on the changed
  tree.

The first measured admission costs per leg (the numbers this
record deliberately does not invent) land in the CI logs on the
pushed commit; the board is watched to green before this record
closes, and any red is fixed in the open.

## The board's verdict, and the first measured numbers

The board is GREEN: 13 runs, none red, on the fix's head (the
first push's runner lane caught the verifier row's fd-holder flaw
— the open loop above — and the second push closed it). The
instruments' first measured readings, straight off the green runs'
logs (the numbers the row will drift against):

- **The syscall economy, K = 3 pinned on every seat**: the runner
  (7.0.0-1018-aws), the 6.6.162 floor leg, the 6.8.0-155 noble
  leg, and the 7.0.0-44 head leg all read identically — "5 touches
  typed cost exactly 10 writes and 5 clock_nanosleep" — the count
  is the count, every kernel, every seat the lanes carry.
- **The admission cost, the LTS-drift signal's first readings**
  (verified_insns over the 62-insn xlated image):
  7.0.0-1018-aws (the runner) — **65**;
  6.6.162-0606162-generic (the floor leg) — **70**;
  6.8.0-155-generic (the noble GA leg) — **70**;
  7.0.0-44-generic (the archive's head leg) — **65**.
  The drift signal is real on day one: the 7.0 kernels walk the
  same 62-insn image in 65 processed instructions while the 6.6
  and 6.8 LTS kernels walk it in 70 — the per-kernel verifier
  difference this row exists to publish, already visible between
  the legs, and any future LTS bump that moves these numbers moves
  them on the board, in the open.

## The docs synced

- [INNOVATIONS.md](INNOVATIONS.md) — D and E moved from deferred
  to landed with their instruments; the vault is empty now (every
  shaped move has landed or is refused for good).
- [RULES.md](RULES.md) — two honesty-law rows (the syscall
  economy, the admission cost).
- [CREDIBILITY.md](CREDIBILITY.md) — claims 19 and 20 with their
  instruments.
- [README.md](../../README.md) — the scripts inventory and the
  lane inventory name both rows.
- [GLOSSARY.md](GLOSSARY.md) — the syscall economy and the
  admission cost.
- The CHANGELOG's [Unreleased] section carries the session entry;
  the docs index and NOTES.md carry this record.
