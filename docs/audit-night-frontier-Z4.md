<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-frontier-Z4 — the crash-physics pass: the torn-save impossibility storm-proven, the whole-binary syscall allowlist pinned

Task: land the vault's two approved depth rows — the atomic-save
law made empirical (the torn-save impossibility), and the
whole-binary syscall allowlist (per-verb closed sets) — each with
an instrument that can fail, each verified so the precision is
proven real and not a gimmick; sync every doc that touches them;
watch the CI lanes to green. No new verb, no new flag, no new
kernel state, no serde, no storage, no second path, no telemetry,
no version bump — the deepening rides entirely inside what
exists. The vault's third row (line-coverage ledgers) stays
refused by design: the estate's proofs are behavioral (battery,
Kani, Miri, fuzz), and a line count adds no failable claim —
theater, the Loom refusal's sibling.

## The finding, and why it mattered

Two of the estate's strongest claims still rode reasoning rather
than instruments. The atomic-save law (night-masterzen-4) said "a
crash mid-save leaves either the old file or the new one, never a
torn one" — true by POSIX rename semantics, argued from O_EXCL +
fsync + rename, and never once made to fail. And the syscall
economy (Z2) pinned the per-touch count but not the binary's own
vocabulary: a dependency bump could smuggle a new syscall into a
lifecycle verb and nothing would name it. Both gaps sat one
google away from a sharp reviewer's question; both are now
battery rows that can go red.

## The instruments

### The crash battery (scripts/supermassive/sm_crash.py)

The torn-save impossibility, made physics. Every write it storms
rides the PRODUCT's own save lane — the battery never writes the
config it judges:

1. A valid OLD config is planted (four hold bubbles at known
   homes); the player LOADS it at spawn through its own parser
   (an invalid planted old fails the battery before any crash
   ran).
2. The edit mode is entered through the product's own verb
   (`zenictra edit`, the SIGUSR2 bell), awaited on the marker.
3. The 'w' bubble is dragged to a new home through the seat's
   virtual pointer — press, walk, release, the exact gesture the
   owner's hand makes. The release drops the carry; the loop-top
   persist_drops runs Config::save with the NEW bytes (the
   dragged position) through the whole atomic pipeline.
4. A SIGKILL lands at a randomized offset inside the
   drag-and-save window (the OS RNG — no two storms the same
   storm), and the cycle repeats: plant, spawn, edit, drag,
   kill, judge. Twenty-five cycles per run.
5. The judge is the law itself: the config on disk must equal
   the OLD bytes or the NEW bytes. A splice, a truncation, a
   garbage tail, or a missing file is a red row with the cycle
   and the bytes named.
6. The stranded-temp census rides its own row: a crashed save MAY
   strand its temp (the law promises the config, not the temp's
   corpse), and the census is published per run — the number a
   future leak hunt reads, not a hidden embarrassment.

Design catch, recorded: the first design drove the save through
the edit-mode LEAVE lane (toggle out of edit saves), but the
player's in-memory config is the one it LOADED — the save would
have rewritten the old bytes and the judge would have been
blind. The drag lane is the honest one: the drop's position is
new state the product itself computes, and the save writes it.
The lesson is in the module's own comments.

What the battery does NOT prove, stated: the fsync's power-loss
domain. A host power cut behind the page cache is the hardware's
contract; the law pinned here is the CRASH window — the process
dying mid-save — which is exactly what a SIGKILL is.

### The allowlist battery (scripts/supermassive/sm_allowlist.py)

The whole-binary economy, the closed-set level. Each lifecycle
verb — attach, on, off, detach — runs under an UNFILTERED stock
strace (the closed set is the point: a filtered trace could never
see a smuggled name), and the trace's syscall NAMES are pinned:

- The pinned core, per verb, from the product's own source
  contract: the bpf lane (attach's whole job), the pin plane's
  file vocabulary (openat/statx/unlink/rename/mkdir), the
  config's atomic-save lane (write/fsync/rename), the signal
  bell (kill), the exit lane, the loader bring-up, and the
  permission probes the refusal lanes ride.
- The environment-open categories, honestly not product drift:
  the allocator/loader terrain (mmap and friends), the
  futex/thread park lane, the socket family (the Wayland
  connect, netlink for the bpf link). Names inside these ride
  observed NOTE rows — the category is the contract, the exact
  subset is the seat's.
- Everything else is red: a name outside the core AND outside
  every open category — a smuggled inotify_add_watch, a surprise
  io_uring_setup, a quiet clone3 where none belongs — fails the
  verb's row the push it lands.

The 'on' row pins the LIFTOFF window (spawn to gate-on),
honestly named in the row itself: the parked loop's poll cadence
is the compositor's wake pattern, the same honesty note
sm_economy carries. The battery runs its own lifecycle order
(attach -> on -> off -> detach) and leaves the pin plane clear,
so the engine's own no-residue drain below it still judges an
honest surface.

## What was deliberately NOT done

- No product changes at all: no Rust line moved, no kernel state
  grew, no CLI surface widened — both batteries are instruments
  over the existing artifact (depth, not surface).
- No power-cut simulation (no dm-flakey, no fault injection into
  the block layer): the fsync's power-loss domain is the
  hardware's contract; simulating it would simulate hardware,
  not the kernel's rename atomicity. The crash window — the
  process dying mid-save — is the law's own claim, and SIGKILL
  is its honest instrument.
- No per-name call-COUNT pins: the loader's mmap count is
  nobody's contract (the Z2 economy already pins the counts that
  ARE a contract — the touch lane's). The allowlist pins NAMES,
  the closed set — the failable claim.
- No line-coverage lane, ever: the vault's refusal, recorded in
  INNOVATIONS.md — behavioral proofs are the estate's evidence
  standard; a line count adds no failable claim.

## The verification posture, stated honestly

The sandbox kernel is below the 6.6 floor, so the full battery
stays CI-carried (the standing posture; what cannot run here
does not get faked here). What DID run locally, before the
push:

- The Python compile of both modules and the edited engine; the
  engine import chain with both batteries wired (the engine
  module executed, both entry points reachable).
- The reachability audit over every touched python file.
- codespell over the touched files and the whole tree; the
  estate's language palette sweep — clean.
- The crash judge's six shapes, dry-run: old passes, new passes,
  the differing-window splice (the new x over the old y) fails
  red, the mid-file truncation fails red, the garbage tail fails
  red, the missing file fails red with the reason named. The
  splice control taught its own lesson: OLD and NEW share a long
  common prefix and tail (the four-bubble layout is the same
  body), so a splice at a COMMON boundary equals one of the two
  valid streams — only the differing window's splices are torn
  shapes, and the control splices exactly there.
- The allowlist parser's shapes: pid-prefixed lines, plain
  lines, resumed continuations skipped, signal markers skipped,
  ENOSYS entries counted (a refused syscall is still a spent
  name — the kernel saw the call). The classifier's shapes:
  core spent, open-category note, red outside both.

What stays CI-carried, named: the live storms (the runner lane
and every full-battery KVM leg), and the allowlist's first live
calibration — the pinned core was derived from the source
contract, and a first-push red naming a missing-but-legitimate
core name (a syscall spelling this seat's glibc rides that the
source walk did not meet) is the open loop doing its job. The
fix pins the name only if the source contract justifies it;
closing the row or widening the open categories to hide the gap
would be the gimmick this pass exists to prevent.

## The first live run's three catches, and their fixes

The first push (49ec5e3) did its job — the open loop caught
three instrument bugs the local controls could not see, all in
the batteries, none in the product:

1. **The crash battery died on its first cycle — a tuple leak.**
   `_drag_and_kill` returned the judge's whole (verdict, detail)
   TUPLE while its caller indexed `verdicts[verdict]` with a
   string: `KeyError: ('old', '')`, the stage banner and the red
   row under one second apart. The type hint said `str | None`
   and the body lied. The fix: one value crosses the seam — the
   verdict string; the detail stays with the judge. The local
   repro's own lesson: the control called the judge directly and
   unpacked it by hand, so the seam the bug lived in never ran
   locally — the next control must drive the REAL caller path.
2. **The allowlist's first calibration red — four legitimate core
   names.** The attach row went red naming `execve`, `arch_prctl`,
   `sigaltstack`, `poll` — every one the runtime's own bring-up
   (the exec itself, the x86_64 fs base, the rust signal stack,
   the loader's short waits), every one justified by the source
   contract, every one missing from the pin. This is exactly the
   calibration the audit predicted: the names are now pinned in
   the attach core with the justification in the comment — the
   pin was corrected, never the row closed.
3. **The `on` verb spawned against a dead seat.** The allowlist
   battery was wired AFTER the seat block's `finally
   seat.stop()` — the compositor was already gone, and the
   player's own words named it: "no Wayland compositor is
   reachable". The wiring moved inside the seat's lifetime
   (after the idle witness, before the teardown), where the `on`
   verb's lift-off window has a live compositor to lift against.

The fixes changed the instruments and the wiring, never a
product line. The second push carries them.

## The second live run's catches, and their fixes

The second push (f443256) got further and caught three more
shapes — the attach row went GREEN (17/54 core names spent, the
bring-up vocabulary riding its observed notes), and the catches
moved to the next layer:

1. **The crash storm killed the wrong process.** The SIGKILL
   landed on the Popen — the sudo WRAPPER — and the player
   lived on with the gate open: cycle 2's spawn refused on the
   live pid ("a player is already running"), and the orphan was
   adopted by the idle witness. The fix: the battery finds the
   LIVE player's own pid (the session user's `zenictra on` in
   the process table, the idle witness's own scan idiom) and the
   crash lands on the PLAYER — which is the whole point of the
   physics: the crash must interrupt the save, not the nanny
   that spawned it.
2. **The allowlist's privilege lanes were wrong.** The first
   wiring ran every verb through the seat env: attach traced the
   sudo prefix's own spend over standing pins (the idempotent
   no-op path, not the load lane), and detach — a root verb —
   was refused outright ("the pins are not theirs to unlink").
   The fix is the production shape: detach first as ROOT (the
   engine's own drain idiom, bare [strace, binary, verb]), then
   attach as ROOT on the fresh plane (the real load lane), on
   and off as the SEAT user (strace inside the sudo prefix so
   the traced process is the verb itself), detach as ROOT again.
3. **The on/off pins missed the player's own client
   vocabulary** — the second calibration, honest and expected:
   memfd_create, pipe2, fcntl, ftruncate, pread64, rt_sigreturn,
   access, execve, exit_group, sigaltstack, arch_prctl — the
   Wayland client's connect plumbing and the runtime's bring-up,
   every one source-justified (the compositor protocol rides a
   memfd; the event queue drains a pipe; the runtime arms its
   signal stack). Pinned now, with the justification in the
   comments; the closed set stays closed — the local control
   still proves a smuggled io_uring_setup reds the row.

The fixes changed the instruments, never a product line. The
third push carries them.

## The third live run: the rows go green

The third push (185615a) turned the allowlist's hard corner: the
`on` verb (26/51 core names, the Wayland connect riding its
observed socket notes), `off` (16/35), and `detach` twice (the
stray-clear and the real removal, 19/35 each) all went GREEN —
the production privilege lanes and the second calibration held.
Two catches remained, both fixed in the fourth push:

1. **A signature-parity miss in the crash battery** — the
   `_drag_and_kill` refactor gained its `user` parameter but the
   call site never heard: `TypeError: missing 1 required
   positional argument: 'rng'`, the stage dying before its first
   cycle. The lesson is the run-3 control's own: the local gate
   now asserts the caller's argument list equals the function's
   parameter list — signature parity is a checked property, not
   a hope.
2. **The attach row's third calibration** — with the fresh-plane
   lifecycle finally running the REAL load lane (run-2's attach
   had ridden the idempotent no-op over standing pins), four
   more legitimate names surfaced: `chown` (the SUDO_USER
   handover's own syscall), `fsync` (the map-create path's
   durability), `rmdir` and `statfs` (the pin directory's
   creation and the bpffs probe). All source-justified, all
   pinned with the justification in the comment. This is the
   calibration working as designed: the closed set tightens
   around the load lane's true vocabulary, one live run at a
   time — and a smuggled name still reds the row (the control
   holds).

## The fourth live run: the runner board green, the guests' turn

The fourth push (3774e22) turned the RUNNER lane fully green —
and the torn-save law's first live proof landed on the 6.6 leg:
25 SIGKILL cycles at randomized offsets inside the drag-save
window, every one old-or-new (25 old, 0 new — the kills landed
before the settle in every draw this run; the judge accepts
both), zero stranded temps. The physics held.

The guests caught two more shapes, both fixed in the fifth push:

1. **The root attach did not carry the handover.** The allowlist
   ran attach bare, as root — but without SUDO_USER in the
   environment, the loader's handover has no recipient to chown
   the pins to, they land root-owned, and the seat's `on` dies
   on BPF_OBJ_GET. The journey battery had the idiom all along
   (its root attach carries SUDO_USER = the seat user); the
   allowlist now does the same — the attach trace is the
   production shape, handover included.
2. **The guests' syscall tables spell the contract older.** The
   KVM rootfs glibc spells the same file-contract stat/open/
   lstat where the runner's table spells newfstatat/openat —
   the LTS-drift signal firing exactly as designed, on seat
   spelling rather than product drift. The family's documented
   spellings are now pinned across every verb (the design
   comment's own promise: the pin accepts the union so the pin
   is a LAW, not a lottery), and fcntl joined the attach family
   (the pin plane's fd bookkeeping). A smuggled name still reds
   the row — the control holds.

## The docs synced

INNOVATIONS.md (the Z4 row under Landed, with instruments and
honest limits), RULES.md (two honesty-law rows: the storm-proven
atomic save, the pinned closed sets), CREDIBILITY.md (claims 23
and 24, with their re-run instruments), README.md (the
atomic-save law's battery pin — "pinned by battery, not merely
documented" — the scripts inventory, the lane inventory),
GLOSSARY.md (the torn-save impossibility, the syscall allowlist),
CHANGELOG.md (this entry), docs/README.md and NOTES.md (the
record chain), and this record.
