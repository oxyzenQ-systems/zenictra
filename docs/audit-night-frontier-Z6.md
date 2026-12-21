<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-frontier-Z6 — the latency physics pass: the propagation chain kernel-stamped at both ends, decomposed hop by hop, pinned per kernel line

Task: take the estate's deepest open lane (the latency chain
between the two endpoints its rows already measured), decompose
it into fail-able per-kernel-line instruments, verify it live so
the precision is proven and not a gimmick, sync every doc that
touches it, and watch the CI to green. No new verb, no new flag,
no kernel state, no product line moved, no version bump — the
depth rides entirely inside what exists.

## The finding, and why it mattered

The tap's latency rows measured ONE number end to end (inject
to letter, inject to frame) and the hold schedule's 2 ms band
pinned the touch-down -> touch-lift gap — but nothing in the
tree named the CHAIN between those endpoints: how much of a
press's life is the kernel's half (fentry, ring submit, wakeup,
scheduler), how much is the player's decision, how much is the
frame write itself. The numbers existed only as one lump, and a
regression in any hop would have ridden green inside it.

## The instruments

### The latency battery (scripts/supermassive/sm_latency.py)

Two windows, one ladder:

- **Window A (untraced — the product's own numbers)**: six clean
  presses (the engine's own MASS row q..t plus one hold bubble)
  and three hold press/release rounds, every press bracketed by
  two clock-domain samples. The pinned quantities, both ends
  stamped by the input core itself (the injected keyboard's KEY
  event to the virtual touchscreen's down frame — one clock, no
  battery clock, no tracer, no bridge): the PRESS propagation
  and, on the hold bubble, the RELEASE propagation (keyup stamp
  to lift-frame stamp).
- **Window B (straced twin — the decomposition)**: the same
  ladder under the stock strace with `-tt` (microsecond stamps)
  and `-T` (the kernel's own measured duration per syscall)
  added to the economy lane's own trace set. The pinned slices:
  the WAKE (keyboard stamp to poll return), the DECISION (poll
  return to write entry, a same-log difference), the WRITE cost
  (the `-T` duration), and the DELIVER (write return to the
  frame's kernel stamp). A 100 ms fast phase follows, the
  coalescing shape, observed only.

The pin table is uname-keyed per kernel line, the Z5 shape:
the median of the clean records judged against a pin with a
band, drift between pushes red the push it moves, an unpinned
line under a non-empty table red as its own forcing row. The
table ships CALIBRATION-OPEN by law (the RRC discipline): the
first green run's logged readings — "the day's readings", one
greppable line per leg — are the pins, baked with their
provenance in the living ledger.

### The two witnesses that license the arithmetic

- **The domain witness**: every press's keyboard stamp must land
  inside the battery's own monotonic bracket around the
  injecting write (the stamp is taken by the kernel inside that
  very syscall, so a monotonic-domain stamp is inside by
  construction). Red the day a kernel line changes its stamping
  clock, the finding named — the claim every kernel-domain row
  stands on, proven empirically instead of asserted.
- **The closure row**: the chain's endpoints are kernel-stamped
  and its middle tracer-stamped; the two domains meet at ONE
  measured offset, sampled independently at the press and again
  at the frame's landing. Their agreement rides a labeled
  engineering band of 250 us; a clock step or a hard slew
  between the two samples breaks it red with both offsets named.

### The refusal the battery is proudest of

The naive "sum identity" row — wake + decision + write + deliver
reconstructed against the endpoints — is ALGEBRAICALLY
TAUTOLOGICAL: the middle segments telescope, and ANY pairing
closes the sum to zero by construction. An instrument that
cannot fail is theater, and it is refused here the way the loom
lane was refused: named, with the reason, in the battery's own
module docstring. The catching power lives where it is real — a
mispaired poll or a lost record blows a slice wide past its
band, and the closure row's two independent offsets catch a
mid-window clock anomaly.

## Local controls, dry-run before the push

(scripts/dev/dryrun-latency.py, the Z3/Z4 discipline — every
parse-shaped helper against synthetic fixtures, every negative
control red as designed; 33 controls green before the push):

- the strace line splitter over every spelling: the plain
  `-tt`/`-T` line, the interleaved unfinished/resumed pair (the
  entry half never counted as a return, the resumed half counted
  at its own stamp), the tracer's own bookkeeping markers, the
  midnight-crossing stamp's day lift;
- the trace parser over a synthetic strace log: the touch fd's
  discovery (one ABS_MT speaker among two uinput fds), the
  legacy 1116-byte setup write never a frame, the partial write,
  the split write, the missing poll, the missing frame — each
  refusal named;
- the frame discriminators over a synthetic wire: the tracking
  id's sign is the down/lift law, the since floor, the slot law;
- the domain witness's inclusion law, both verdict shapes;
- the band judge's every shape: calibration-open pass, the
  in-band pass, the drift red, the forcing red, the incomplete
  table red, the empty-samples red;
- the segment arithmetic over one synthetic record: the press
  offset, the local drift, the wake, the decision, the deliver,
  and the closure's 400 us distance — every quantity checked
  against a hand-computed expectation.

## Honest limits, stated

- The straced window measures the player UNDER the tracer
  (ptrace stops ride the path): the pinned propagation rows ride
  the untraced window, and the tracer's own cost is the A/B
  observation, published never pinned.
- The wake and deliver slices cross exactly one measured
  clock-domain bridge each (realtime stamps against monotonic
  stamps); the bridge offsets are sampled at the moments they
  license and the closure row carries their agreement. An NTP
  step mid-record is the environment's finding, named red.
- The compositor's wake pattern stays the observed note it
  always was (the Z2 law); the poll return the chain pairs
  against is the wake that carried the record, named by the
  write that follows it.
- The calibration-open day is day one: the readings publish
  themselves and pass; the pins land with the first green run's
  log, and from that push the table has teeth.

## The landing

The battery rides the supermassive full lane (the runner and
every full-battery KVM leg — the guest stages the whole tree
through the git archive, strace already rides the rootfs since
Z2). The engine spawns it between the syscall economy and the
render metrics; the battery plants its own layout (the hold
bubble's release half needs one) and restores the engine's
contract row on every exit path. Full session record in the
CHANGELOG and the ledger: [LATENCY_PHYSICS_LEDGER.md](LATENCY_PHYSICS_LEDGER.md).

## The first green run's own finding (the backlog pairing)

The chain's first fully green run (supermassive and the whole
KVM matrix) published its day's readings — and the readings
themselves named the last instrument bug: wake read
**-499843 us** and decision **+500056 us** on every leg, the
idle-gap signature of a one-round-early pairing. The cause: the
straced player drains the ring's BACKLOG (the earlier
batteries' records) before the ladder's first press, so the
trace's first down-writes belong to the backlog — and the
index-based pairing (`down_writes[:9]`) mapped record 0 to a
write that predated its own press. The fix is the honest
anchor: each record's write is the FIRST down-write whose entry
follows the record's own keydown on the wire (a write cannot
precede the record that caused it), each write consumed once —
the backlog is skipped by time itself. The same pass corrected
the deliver slice to ride the write's RETURN (the write's own
cost is its own pinned slice, never counted twice), and the
dry-run pins the pairing's own laws (the backlog skip, the
once-only consumption, the refusal to guess a press past every
write). The pins bake from the first green run that carries
this fix — the polluted wake/decision readings were never
pinned; press, release, write, and closure were pairing-clean
all along.

And the readings of the pairing-fix run themselves named the
layer beneath: the -tt stamps are the syscalls' ENTRY moments,
not their returns (the poll ENTERS at the previous round's loop
end and blocks through the clean gap — a return-stamp
assumption reads the wake as -500 ms). The poll's own wake is
its entry plus its block duration (-T, already traced), the
write's entry is its bare stamp, its return the stamp plus the
duration — and every segment formula now carries the tracer's
own semantics. The dry-run pins both laws (the (entry,
duration) poll tuples, the entry-half never counted, and the
segment arithmetic under the entry-stamp truth).

## The root cause, and the wire's own second lesson

The kernel's key-state law above fixed the keydown (the fifth
round's evidence: the press finally flowed — the failure moved
one hop down the chain, to the touchscreen's down-frame match).
And the new evidence named a SECOND kernel law the matcher had
ignored: the input core drops no-op ABS values on the wire
(input_handle_abs_event — a repeated slot or position is
INPUT_IGNORE_EVENT), so a frame may carry NO slot event of its
own: the FIRST press on slot 0 of a fresh device writes
ABS_MT_SLOT 0, which repeats the kernel's current slot, is
dropped as a no-op, and the frame rides [TID, X, Y, BTN, SYN]
with no slot event at all. The click battery had already named
this in its own code ("the kernel's no-op axis drop erases the
slot and position events — the gap anchors ride the
tracking-id pair"); this battery's matcher now carries the
kernel's own MT state machine: the current slot crosses frames
exactly the way the kernel carries it, and the tracking id
(the axis that always changes) is the frame's identity anchor.
The dry-run pins the exact runner tail — the slotless down
frame matching by the carried slot — as a regression control.

## The first CI round's finding (the red that named a real law)

The first push's battery went red on every full leg with one
row — the ladder's first keydown never matched its wait — and
the fix's root cause is a kernel fact the estate had never had
to know: **an evdev client that never states its clock receives
CLOCK_REALTIME stamps** (drivers/input/evdev.c — the kzalloc'd
client carries clk_type 0, and input.h's first enum IS
INPUT_CLK_REAL). Every estate reader before this battery only
compared stamps to stamps inside one node, so the default never
bit. The kernel source was pulled and read for the fix (v6.166
off cdn.kernel.org): uinput forwards a non-zero writer timeval
and, for the zeroed timevals every writer here uses, the input
core re-stamps per flush (input.c resets dev->timestamp on
every SYN_REPORT and evdev's input_get_timestamp falls back to
ktime_get()) — so the stamps ARE fresh per packet, in whichever
clock the CLIENT asked for. The fix, three laws in one:

- **The reader states its clock**: EVIOCSCLOCKID
  (CLOCK_MONOTONIC) at open — the kernel's own per-client clock
  switch — with a named refusal rather than a silent domain
  guess if the ioctl will not hold. (The second CI round taught
  the same lesson pr_inject's header carries — "the ABI is read
  from the header, not from memory": the ioctl's nr is 0xa0
  (`_IOW('E', 0xa0, int)`), and a from-memory guess of 0x01 —
  EVIOCGVERSION's nr — earned a kernel EINVAL on every leg; the
  number is now quoted from the header in the code.)
- **The waits are order-based**, the pr_click idiom (the click
  battery's own `start = len(reader.events)` before every
  stimulus): the floor is the reader's own event count, never
  the stamp's domain — no clock assumption rides the matching.
- **Every red names its evidence**: the failure details carry
  the observed event count and the wire's tail, so a red row is
  a diagnosis, never a bare "missing".

The dry-run grew the shape the red taught (the old-round
same-key event an index floor must skip, the mid-frame floor's
partial-frame refusal, the frame-index discriminators) and
stands at 46 controls, all green before the fix's push.

## The third round's finding (the kernel's key-state law, named)

The diagnostic rows (the fd's own device answering
"zenictra-proof-injector", the injector's uinput echo) caught
the real mechanism: the uinput echo was SILENT — the press never
produced an input event at all. The kernel's own disposition
law (input.c, input_get_disposition's EV_KEY case): a press is
passed to handlers ONLY when the kernel's device key state reads
UP (`!!test_bit(code, dev->key) != !!value`); a second press of
a stuck-down key is INPUT_IGNORE_EVENT — silent at every
instrument, no handler, no echo, no record. And the syscall
economy battery typed its five keys PRESS-ONLY — leaving q..t
stuck DOWN on the injector's device state — so this battery's
first ladder keydown (q, the economy's first key) was ignored by
the kernel itself. The fix, both ends: the economy battery now
releases every key it presses (the root hygiene — no battery
leaves the kernel's key state stuck for the next one), and the
ladder takes a defensive release before every press (a release
of an up key is the same law's own no-op). The stuck-state
class is worth naming for every future battery: the kernel's
key state is DEVICE state, and it survives across processes,
players, and batteries for as long as the injector lives.
