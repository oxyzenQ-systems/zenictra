<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# audit — night-frontier-Z10 (2026-12-22)

The owner approved the Z10 shortlist from the depth
consultation (chat session, 2026-12-22): four rows, each
deepening what exists, no new CLI surface, no version bump.
This record carries each row as it lands. Row C first (the
cheapest, the most metrological); rows D, A, and B follow in
their own commits, each with its own doc sync.

## Row C — the clocksource witness

### The gap

Every nanosecond pin the estate publishes — the Z6 propagation
chain, the Z6 slice decomposition, the Z7 drain floor, the Z9
witness tax — rides the seat's clocksource. The Z6 domain
witness proves the input core's stamps ride the monotonic
clock; no instrument names WHICH clocksource carries the seat
(tsc, hpet, kvm-clock, ...) or measures that ruler's own
floor. A seat that silently falls back to hpet or to
refined-jiffies keeps every row green while every nanosecond
reading changes meaning: the metrology gap, the one class of
drift no battery watched.

### The design

Three rows, two /sys reads and a bounded userspace sample
loop, no product line moved:

- the NAME row: current_clocksource pinned per kernel line as
  an allowed set (a set, not one name — the fleet's runner
  generations may legitimately carry more than one ruler for
  the same line); a reading outside the set is red the push it
  lands; the table ships calibration-open; an unpinned line
  while others are pinned is the forcing row's red (the Z5
  law, so a new kernel line cannot land silently);
- the FLOOR row: the minimal nonzero successive
  CLOCK_MONOTONIC delta over 200k reads or 0.5 s (the zero
  deltas skipped by design), red above a labeled 100 us
  ceiling — the refined-jiffies disaster;
- the OFFERING row: available_clocksource as an observed note,
  never counted.

The battery is called in the full lane BEFORE any measurement
it guards — the ruler is named first, then the pins that ride
it. The keying is the drift battery's own `_major_minor`
(borrowed whole, one source of truth; the RT-line keying
question belongs to row B, where the RT leg lands).

### The controls (dry-run, rootless, run before the push)

`python3 scripts/dev/dryrun-clocksource.py` — every healthy
case pinned, every negative control red:

- the name judge: the empty table publishes and passes
  (calibration-open day); a pinned set admits its member; a
  fleet set of two admits both honest members; a changed ruler
  (tsc-pinned, hpet reads) is caught RED; an unpinned line is
  the forcing row's red; a coarse ruler (refined-jiffies) is
  refused through the module's own table (the swap-and-restore
  control);
- the floor judge: a tsc-shaped floor (41 ns) passes and
  publishes; an hpet-shaped floor (2.5 us) passes under the
  ceiling — the ceiling owns the disaster, the name row owns
  hpet's honesty; a refined-jiffies floor (3.9 ms) is caught
  RED; an empty sample is the instrument's own red;
- the stats arithmetic (min, median, count) exact over a
  planted series; the line parse pinned to the fleet's real
  shapes (6.6.162, 6.8.0-155-generic, 7.0.0-1018-aws,
  6.1.0-50-amd64, and the garbage refusal);
- the sampler run live on the authoring host: 200k samples,
  minimal nonzero delta 238 ns, median 271 ns — a healthy
  clock, the instrument proven nonempty where it runs.

The dry-run's verdict line: `DRY-RUN: PASS (every healthy case
pinned, every control red)`.

### The honest limits

- The floor row measures the userspace face
  (clock_gettime) of the timekeeping clocksource, not the
  kernel's own ktime_get call path — the honest proxy, named
  in the battery and the ledger.
- No cross-CPU counter skew is pinned: a single-threaded
  sample loop names one CPU's view.
- The clocksource's speed is not judged (hpet is an honest
  ruler); only the name row's membership and the ceiling's
  disaster line bite.
- The pin table is calibration-open on landing: the first
  green full-lane run's readings are the pins, baked with
  their provenance in the same shape every Z-table before it
  used (Z5/Z6/Z7's own day-one discipline).

### The doc sync (this commit)

docs/INNOVATIONS.md (row C under Landed), docs/RULES.md (the
honesty-law row), docs/CREDIBILITY.md (claim row 30),
CHANGELOG.md (the [Unreleased] entry),
docs/CLOCKSOURCE_LEDGER.md (the living ledger), this record,
scripts/supermassive/sm_clocksource.py (the battery),
scripts/supermassive/supermassive-test.py (the full-lane call,
before any measurement it guards),
scripts/dev/dryrun-clocksource.py (the controls).

## Row D — the straight-line body, machine-checked

### The gap

The Z1 budget row claims the tap's fentry body is "a
straight-line body the verifier admits (no loops to walk), so
the per-event work is bounded by a body that cannot walk" —
and proves it by COUNTING: the xlated instruction count (62)
beside the kernel's own measured average. But a count is not
a shape, and the verifier admits bounded loops since v5.3
(the bounded-loop era): a source regression that grew a loop
would still load, still count its instructions, and the
ceiling arithmetic would silently stop being a bound. The
claim "cannot walk" is a property of THIS body, not of eBPF —
and until this row nothing machine-checked it.

### The design

One row, riding the dump text the budget row already holds
(no second program loaded, no tool spawned, no kernel state):

- every explicit control edge (goto/call pc+N) must land
  in-bounds and point FORWARD — a back-edge is a cycle the
  verifier must walk, red;
- the dump's numbering must be dense from 0 and parse to
  exactly the counted length — a desync refuses judgment,
  red;
- at least one exit (95) present, red otherwise;
- nothing orphaned: reachability walks the explicit edges
  plus the REAL fall-throughs — adjacency breaks at exit and
  at the unconditional ja (eBPF's own semantics, not an
  approximation) — so a region no path enters is dead code,
  red.

The healthy note publishes the shape (count, forward edges,
exits) so the ledger between pushes is a one-line diff.

### The controls (dry-run, rootless, run before the push)

`python3 scripts/dev/dryrun-cfg.py` — every healthy case
pinned, every negative control red:

- the healthy conditional-skip shape (the filter's
  letters-only lane: `if r2 != 0x1 goto pc+4` around a helper
  call, final exit) passes and publishes 8 instructions, 1
  forward edge, 1 exit;
- the planted `goto pc-2` back-edge caught RED;
- the planted `goto pc+9` out-of-bounds jump caught RED;
- the exit-first body orphaning its tail caught RED (3
  instructions no path enters);
- the no-exit body caught RED;
- the parse desync (8 parsed against a counted 9) refuses
  judgment RED; the numbering gap (0,1,3) caught RED;
- the parse arithmetic pinned: the header line ignored, the
  index/opcode/text triple exact, the edge regex reading the
  relative offset, and the CFG parse agreeing with the budget
  row's own count regex.

The dry-run's verdict line: `DRY-RUN: PASS (every healthy
case pinned, every control red)`.

### The honest limits

- The row proves the SHAPE of the loaded image this push
  carries; it does not prove the Rust source carries no loop
  (the image is the contract the verifier admits and the
  kernel executes — the right subject).
- The reachability model is exact over eBPF semantics (edges
  plus fall-through, broken at exit and ja); it is not a
  general data-flow proof — it is the no-dead-code,
  no-back-edge, in-bounds, exit-bearing shape the claim
  needs.
- The dump's text form is the stock bpftool's own ("goto
  pc+N" relative); the row refuses judgment (red, named) on
  any dump it cannot parse whole rather than guessing.

### The doc sync (this commit)

docs/INNOVATIONS.md (row D), docs/RULES.md (the honesty-law
row), docs/CREDIBILITY.md (claim 31), CHANGELOG.md (the
[Unreleased] entry), this record's row-D section,
scripts/supermassive/sm_tap.py (the CFG rows and the module
docstring), scripts/dev/dryrun-cfg.py (the controls).

## Row A — the daemon comparison, measured

### The gap

EBPF_ONLY_VS_DAEMON.md is the doc a license buyer reads beside
the pricing table, and its comparative half was prose: the
daemon side ("a resident userspace process ... holds a socket
... answers a control protocol forever") carried no numbers,
while every estate-side win row named an internal instrument.
The Z3 pattern — a claim that rode architecture — applied to
the doc's most quotable half.

### The design

A census, measured on both sides in the same window (1 s
settle, 10 s measured) on every full-battery KVM leg:

- the witness: ydotoold from ydotool v1.0.4 (the last upstream
  release, the revision Debian and Ubuntu package — the shape
  users install today). Source tarball sha256-pinned
  (ba075a43aa6ead51940e892ecffa4d0b8b40c241e4e2bc4bd9bd26b61fde23bd),
  built per lane inside the pinned ubuntu:24.04 container
  (C99 + libc, the ydotoold target alone), staged into the
  guests' rootfs beside the payload. The estate's code never
  imports, links, or vendors it.
- the daemon's idle residency: process liveness, the control
  socket counted in the kernel's own /proc/net/unix table, the
  held-fd surface pinned by category (socket, uinput, anon
  inodes, null/urandom — anything else red), VmRSS and fd
  count pinned per kernel line with bands (calibration-open
  day one), CPU ticks and context switches observed as notes.
- the estate's census in the same window: the process table
  and the kernel's unix table — zero of each, measured, while
  the attached state's residency is named as the pinned kernel
  objects (the Z9 domain), never a userspace process.
- the contrast row: one quotable fact restating both censuses.
- the runner lane: the named note, never a verdict (a shared
  hypervisor is nobody's measurement seat for a foreign
  artifact).

### The controls (dry-run, rootless, run before the push)

`python3 scripts/dev/dryrun-daemoncompare.py` — every healthy
case pinned, every negative control red, and one author's
catch recorded: the stat parse first read fields 12/13 after
the state (stime/cutime) instead of 11/12 (utime/stime) — the
control caught the bug before any seat ever ran the battery,
exactly what a control is for, kept in the parser's own
comment.

- the fd categories: the healthy shapes name their categories;
  the planted backdoor fds (/etc/passwd, /etc/shadow, an ssh
  key) fall outside — the held-surface red's own material;
- the census judge: the empty table publishes (calibration
  open); a pinned line admits its readings; the RSS drift, the
  fd drift, and the unpinned line are all caught RED;
- the /proc parsers: the stat line (robust to a comm with
  parens), the status fields, and the unix-table census
  counting both the daemon's live socket and a planted
  zenictra socket (the estate-side row's own material);
- the hygiene rows: the battery's socket home carries no
  zenictra-shaped name (no false positive in the estate-side
  census), the window is bounded, and the pin table ships
  calibration-open.

The dry-run's verdict line: `DRY-RUN: PASS (every healthy case
pinned, every control red)`.

### The honest limits

- One pinned daemon shape at idle — the class is named by the
  architecture; the number is the pinned artifact's, and the
  doc says so.
- The held-fd row is drift detection, not a security audit;
  the CPU notes are observed, never pinned; the active
  workload is out of the comparison's scope (RRC and the
  witness tax own the estate's active costs).
- The pin table is calibration-open on landing: the first
  green guest-leg readings are the pins, baked with their
  provenance.

### The doc sync (this commit)

docs/EBPF_ONLY_VS_DAEMON.md (the measured section),
docs/DAEMON_SHAPE_LEDGER.md (the living ledger),
docs/INNOVATIONS.md (row A), docs/RULES.md (the honesty-law
row), docs/CREDIBILITY.md (claim 32), CHANGELOG.md (the
[Unreleased] entry), .github/workflows/supermassive-e2e.yml
(the header's supply-chain paragraph, the payload job's
witness build and artifact upload, the vm job's artifact
download, the rootfs staging), this record's row-A section,
scripts/supermassive/sm_daemoncompare.py (the battery),
scripts/supermassive/supermassive-test.py (the full-lane
call), scripts/dev/dryrun-daemoncompare.py (the controls).

## Row B — the PREEMPT_RT leg

### The gap

The matrix law says every kernel claim rides the KVM matrix;
the matrix had no PREEMPT_RT line. The nanosecond-determinism
audience (industrial control, pro-audio, robotics) runs RT
kernels, and no input-automation competitor can claim a
pinned RT line — the estate's own latencies on an RT scheduler
were also unmeasured, and (the hygiene find) the uname-keyed
tables carried FOUR separate copies of the same keying parse,
each docstring claiming "the sm_drift keying" while each
re-implementing it — the drift the estate's own single-source
law (the ring.rs discipline) refuses.

### The design

Three moves, no product line touched:

- the leg: rt-6.12, the pinned Debian trixie RT kernel
  (linux-image-6.12.117+deb13-rt-amd64-unsigned
  6.12.117-1, sha256
  fc1c85a80b093f59fb5349b1f89df456c7aa19d94d4d64d85a30b8cfa48d9ada),
  pool-pinned the permanent-URL way the bookworm 6.1 witness
  rides. The go/no-go checks were done at PIN TIME by
  downloading the deb and reading its own /boot/config:
  PREEMPT_RT=y, BPF_SYSCALL=y, BPF_JIT=y, DEBUG_INFO_BTF=y,
  FUNCTION_TRACER=y, DYNAMIC_FTRACE=y, SERIAL_8250=y,
  INPUT_UINPUT=m — the attach, BTF, and console lanes all
  live. The one Debian-specific shape — xz-compressed
  modules (uinput.ko.xz) — is decompressed in the STAGING
  lane (the runner owns the decompression, the guest stays
  minimal; the init's insmod walk unchanged).
- the keying: sm_drift's `_major_minor` is now the single
  source (storm, witness, and latency import it instead of
  re-implementing it) and RT-aware — an rt-marked release
  keys its OWN line ('6.12-rt'), so a plain line's pins
  never judge an RT seat and no RT pin ever judges a plain
  one. The existing legs' keys are byte-identical to before
  (6.6, 6.8, 7.0): the batteries' own green rows are the
  proof.
- the calibration shape, stated BEFORE the first run: the RT
  leg's first run lands RED on every uname-keyed forcing row
  (the Z5 law working as designed — a new kernel line cannot
  land silently, witnessed live on this leg); the red rows
  publish the readings; the pins are baked from them with
  their provenance. A disagreeing day does not bake.

### The controls (run before the push)

- the keying controls (scripts/dev/dryrun-clocksource.py's
  line-parse section, extended): '6.12.117+deb13-rt-amd64'
  keys '6.12-rt'; '6.8.1-1015-realtime' keys '6.8-rt'; the
  four plain shapes key unchanged; a plain line never
  carries the suffix; garbage refused. The dry-run's verdict
  line: `DRY-RUN: PASS (every healthy case pinned, every
  control red)`.
- the go/no-go checks at pin time (the deb's own config,
  listed above) and the sha256 verified against the archive's
  own Packages index (fc1c85a8... — the pin and the archive
  agree).
- the workflow's YAML validated (7 legs parse; the rt-6.12
  pocket rides the same pin-table branch shape the 6.6 and
  6.1 legs ride).

### The honest limits

- The first RT run is RED by design (the forcing rows); the
  green state arrives when the RT line's pins are baked from
  that run's published readings — the calibration law's own
  sequence, recorded here before it happens.
- The RT leg is one Debian RT build (6.12.117-1), not a
  claim about every RT kernel; the line keying makes the
  next RT line land as its own forcing row, never silently.
- The battery measures the estate on RT; it does not claim
  RT-suitability guidance for anyone else's workload.

### The doc sync (this commit)

docs/INNOVATIONS.md (row B), docs/RULES.md (the matrix law
row updated, the new keying law row), docs/CREDIBILITY.md
(claim 33), docs/KERNEL_COMPATIBILITY.md (the matrix
paragraph), CHANGELOG.md (the [Unreleased] entry),
.github/workflows/supermassive-e2e.yml (the header's leg
list, the rt-6.12 matrix entry, the pin branch, the xz
decompress), scripts/supermassive/sm_drift.py (the single
RT-aware keying), scripts/supermassive/sm_storm.py,
sm_witness.py, sm_latency.py (the three former copies now
importing the one source), scripts/dev/dryrun-clocksource.py
(the keying controls), this record's row-B section.

## Row A's dated addendum (2026-12-22) — the out-hunt's two catches, fixed before the push

The owner's QCC law (out-hunt the owner) applied to row A's
own design before it ever rode a seat, both catches found by
reading the witness's own source and the engine's own process
shape:

1. **The stdio triple**: the battery's spawner hands the
   daemon pipes for refusal diagnosis — and an fd census that
   judged "pipe:[N]" would have reddened the artifact's held
   surface for the LAUNCHER's own plumbing. The census now
   excludes fds 0-2 by number, named in the walk's docstring
   (a daemon's stdio in production is its supervisor's
   business, never the artifact's held surface); the judge
   sees only the daemon's OWN fds — and the witness's idle
   set, read from its own source (one uinput fd, one bound
   control socket, a blocking recv(2) loop, and nothing
   else), is exactly what the categories admit.
2. **The estate census's false positive**: the comparison's
   witness runs under /opt/zenictra/ (the staging lane's
   home) and the engine's own argv references the tree's
   paths — a "zenictra in row" filter would have counted
   BOTH as the estate's residency and reddened a healthy
   off-state. The census now judges the estate's own VERB
   shape (the binary followed by a lifecycle verb — the only
   userspace residency the estate's law ever permits), so
   the engine's rows and the witness's row are excluded BY
   SHAPE, never by guess, and a planted player row still
   counts.

The dry-run's controls grew with the fixes: the
estate-census filter pinned over the engine's real row
shapes (planted player and transient verb rows both count),
and the stdio-exclusion contract pinned (the source-read
idle set fully categorized; the launcher's plumbing shapes
never the artifact's surface). The dry-run's verdict line
after the fixes: `DRY-RUN: PASS (every healthy case pinned,
every control red)`.

## Row D's dated addendum (2026-12-22) — the first live run taught the slot model

The row refused to judge the runner's real dump and named why
— exactly an instrument that can fail doing its job — and the
named refusal taught the dump's true shape, confirmed against
the kernel's own dumper source (tools/bpf/bpftool/
xlated_dumper.c and kernel/bpf/disasm.c):

- bpftool's plain dumper prints each instruction at its SLOT
  index and SKIPS the second slot of every ldimm64 pair
  (opcode 18) — the ring buffer map pointer the real program
  carries contributes one pair, so the 62 printed lines ride a
  63-slot space, and the first shape's dense-over-lines check
  was the wrong model;
- the kernel's disassembler prints the RAW jump offset
  ("goto pc%+d"), counted from the jumping instruction's own
  slot — the live dump's every conditional resolves to slot
  62, the final exit: the filter's early-exit lanes, exactly
  the straight-line shape the row exists to check.

The parse now reconstructs the slot space (the printed
numbering must advance one slot per instruction and two
across a pair; a gap anywhere else refuses judgment), the
fall-through spans the pair, and every explicit edge must
land in-bounds, ON an instruction boundary (never inside a
pair), and forward. The dry-run's fixtures grew the real
shape: the healthy body now carries the ldimm64 pair (the
skipped slot 4), and two new negative controls — a jump
landing inside a pair, and a numbering gap with no pair to
explain it. The runner's live clocksource rows (the same
run): 'tsc' named on line 7.0, calibration-open day one; the
floor measured at 129 ns minimal nonzero delta over 200,000
samples; the menu observed (tsc, kvm-clock, hpet, acpi_pm) —
row C's instrument proven live on its first seat.

## Row D's second dated addendum (2026-12-22) — the +1 the ISA owns

The second live run refused the slot model's first arithmetic
and settled it: the eBPF ISA counts a jump offset from the
FOLLOWING instruction — a taken branch lands at
slot + 1 + off, the verifier's own arithmetic. The first fix
had counted from the jumping instruction's own slot, which
put the filter's every early exit one slot short — inside the
map pair's never-printed half. With the +1, the live dump's
seven conditionals all resolve to the body's single tail exit
(the straight-line filter's own shape), and the row's checks
(in-bounds, on-boundary, forward, nothing orphaned) hold over
the reconstructed slot space. The dry-run's fixtures grew the
arithmetic's own control (the ISA's +1 pinned against the
healthy body's exit) and the mid-pair landing recalibrated to
the same semantics. The lesson, kept in the parser's comment:
the two live refusals named the dump's whole truth — the
dumper's slot numbering with its ldimm64 gaps, and the ISA's
from-the-next-instruction offsets — and neither was guessable
from a seatless host. The instrument did exactly what an
instrument is for.

## Row A's second dated addendum (2026-12-22) — the census's subject is the daemon, not the wrapper

The first live guest round taught the spawn's own lesson: a
sudo WRAPPER as the spawner makes the wrapper's pid — and the
wrapper's fd table (its self-pipe, its policy files) — the
census's subject, and the held-surface row reds on plumbing
that is nobody's subject (the runner lane, which only prints
the note, stayed green — the guest legs, which run the daemon
live, red). The fix: the engine's own fork drops to the
session user's uid/gid (Popen's user=/group=, a new session
for clean signal semantics) and execs the witness DIRECTLY —
proc.pid IS ydotoold, the census's subject is the daemon
itself, its stdio the battery's own null and pipe. The same
lesson, kept for the lane: the Verdict step now broadcasts
every FAIL row as a job annotation — the serial log's reds
name themselves on the public job page, and the blindness
that cost this round its diagnosis cannot recur.

## Row B's dated addendum (2026-12-22) — the calibration sequence, witnessed whole

The RT leg's first full rounds ran the calibration law's own
sequence exactly as row B's design stated before the first
run: the forcing rows red on the unpinned 6.12-rt line (a new
kernel line cannot land silently), the readings lines
publishing the provenance on the job page (the verdict lane's
broadcast), and the pins baked from the published record, the
same day:

- the drift table: 70 processed instructions — the Debian RT
  verifier walks the same image for exactly the LTS lines'
  cost; the RT scheduler changes the latency physics, never
  the verifier's walk;
- the witness tax: level contrast 1 us (far 4, drift meter 1,
  stability 6) — a quiet seat's shape, the same
  sub-resolution tax the plain lines read, +-6 like them;
- the latency slices: write 26 us, deliver -2 us, closure 1
  us pinned (the never-swung quantities), press 35, release
  46, wake 142, decision 418 us published unpinned (the
  fleet-swing discipline; the RT wake shape stays the
  observation it is);
- the drain knee: 265 keys/s, no tail — the consumer's drain
  rides the userspace loop's own cost, the RT scheduler
  carrying it to the plain lines' floor.

The round that taught the readings also named the input
chain's Debian shape (evdev modular beside uinput — the
staging lane stages both now) and the lane's own diagnostic
gap (the verdict broadcast, the readings speaking first). The
same round's plain-leg findings, recorded honestly and left
for the owner: the 6.6 leg's frame write cost read 41..47 us
against the pin 28 +- 12 on two consecutive pushes (the same
row green on the pushes before and the 6.8/head legs green
beside it — the fleet's day-shape; the Z6 law refuses a
widened band, and a disagreeing day does not bake), and the
head leg's witness tax read 7 us against 0 +- 6 once (a
single swing, green the next round).

## The session's closing record (2026-12-22) — the round's own honesty

The calibration-bake round landed the whole e2e matrix green
for the first time: the three plain full legs, the three
refusal witnesses, and the PREEMPT_RT leg carrying its baked
pins (the four tables' 6.12-rt rows judging the RT kernel's
own readings, every row green) — beside a green runner lane
(the clocksource witness live on its second seat family, the
daemon comparison's note row riding, the CFG row machine
checking the real dump).

The same round's one red: the arm64 parity lane's proof
battery step, on a binary byte-identical to the eight prior
green rounds of the day (the commits since touched only the
python estate and the docs — the reproducible-build law
itself the proof of identity), and on a lane whose code path
this session never touched. Recorded as the fleet's day-shape
— the same swing family the 6.6 write-cost row carried — and
verified by the next round: the lane re-runs on this record's
own push, and a green re-run names the flake exactly what a
flake is, the discipline every round of this session ran
under: a finding is recorded, never assumed, and the next
run's verdict is the arbiter.
