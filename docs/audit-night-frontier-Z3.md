<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-frontier-Z3 — the environment-survival pass: "hotplug-safe and suspend-safe" instrumented

Task: close the out-hunt's single finding — the README's
licensing claim "hotplug-safe and suspend-safe" was the tree's one
claim riding architectural reasoning with no instrument behind it,
sitting in the section a license buyer reads first — by landing
both words as instruments that can fail, riding the existing
supermassive lanes; verify so the survival is proven real and not
a gimmick; sync every doc that touches them; watch the CI lanes to
green. No new verb, no new flag, no new kernel state, no serde, no
storage, no second path, no telemetry, no version bump — the
deepening rides entirely inside what exists.

## The finding, and why it mattered

The estate's own honesty law ("no claims without proof") had one
unpaid debt in the tree, and the out-hunt found it by grepping the
claims against the instruments: every other README claim maps to a
CI row, but "hotplug-safe and suspend-safe" mapped to nothing —
the pins-survive-by-kernel-design argument, true as it is, had
never been made to fail anywhere. In a due-diligence read, that is
the row a buyer discounts first; closing it converts the last
architectural assertion in the licensing section into a measured
fact, per seat, per push.

## The instrument: the survival battery

One new module (scripts/supermassive/sm_survival.py), two
batteries, both riding the existing full lane inside the shared
`UinputKeyboard` injector block — no new lane, no new workflow, no
new tool staged anywhere.

### The input churn rows (every seat)

`hotplug_battery` drives the desk's worst afternoon around the
live tap:

1. Ten plug/unplug rounds: a SECOND keyboard
   (the proof estate's own UinputKeyboard) plugs in, presses a
   letter, and unplugs; after every round the SURVIVING keyboard
   (the battery's shared injector) presses its letter and the
   row awaits its arrival. The churn letter is 'a' (code 30) —
   deliberately NOT the awaited 'q' — because the player prints
   every domain letter whether a bubble owns it or not, and the
   row needs the churn's arrival to be provable without being
   mistakable for the awaited letter: the ring is FIFO, so the
   later 'q' arriving implies the earlier 'a' arrived, and the
   final count pins both directions at once (ten awaited, ten
   counted).
2. The mid-press destroy: a second keyboard dies keydown-first —
   its 'a' press delivered, its release never existing (the
   yanked-dongle shape). The tap is passive by law (no grab, no
   device state), so the destroy can leave nothing behind: the
   row asserts the destroyed keyboard's press arrived exactly
   once, the next letter on the surviving keyboard arrived, and
   the reader's total is exactly +2 — no stray, no echo, no
   loss.
3. The dropped ledger brackets the whole churn: read through
   bpf(BPF_MAP_LOOKUP_ELEM) on the dropped pin's own fd (the
   sm_tap BPF_OBJ_GET discipline — a bpffs pin cannot be
   read(2)ed), zero before, zero after, or the row is red with
   both numbers named.

### The suspend row (the KVM legs, the ZENMASS_SUSPEND gate)

`suspend_battery` performs a REAL ACPI S3 suspend-to-memory with
an RTC alarm wake, driven entirely from inside the guest — the
q35 machine the e2e lane boots carries the alarm-capable RTC, so
no host-side channel, no new workflow, and no QEMU monitor magic
is needed:

- The gate: the guest's init (scripts/ci/zenictra-init.sh,
  arm_suspend_row) exports ZENMASS_SUSPEND=1 only after the
  kernel's own power surface proves out — the mem state listed
  in /sys/power/state AND /sys/class/rtc/rtc0/wakealarm present
  and writable. The init's probe runs before the battery, which
  is what makes the battery's own post-gate probe a verdict: an
  armed leg whose surface then vanishes mid-run is a red
  contradiction, never a quiet skip.
- The runner lane never suspends a hypervisor it does not own:
  there the row rides a named NOTE (printed, never counted —
  a SKIP would be wrong twice over: the full lane is strict, and
  the runner's posture is a standing fact, not a missing
  instrument).
- The classifier (_classify_s3, path-parameterized for the
  dry-run): absent when the guest carries no mem state; refused
  when the RTC cannot arm, the state write fails, or the write
  returns without freezing — the monotonic clock's jump across
  the blocked write is the sleep's own proof, and a no-op write
  (instant return, clock standing) is named as exactly that.
  Thawed names the jump.
- The hold row: the battery plants its OWN config (one hold
  bubble 'w', one tap bubble 'e' — the pr_click discipline,
  restored to the engine's MASS_CONFIG on the way out, the
  replant imported from the engine, never mirrored), presses the
  hold, and proves the touch is on the wire (BTN_TOUCH 1) BEFORE
  the freeze. Then the freeze. Then four thaw claims, each its
  own row:
  1. the pin plane's object ids are the SAME objects —
     map_id/prog_id read from the pins' own fdinfo through
     bpf(BPF_OBJ_GET), the sm_tap verifier row's own lane; a
     re-created object would carry a new id and the row names
     the pair;
  2. the delivery survives — a post-thaw letter arrives, the
     ring buffer's wakeup and the player's poll loop both
     carried the freeze;
  3. the held touch lifts — the post-thaw keyup's BTN_TOUCH 0
     edge on the touchscreen's evdev node, read raw (the wire is
     the witness, pr_click's own law): no stuck finger survives
     the resume;
  4. the dropped ledger never grew across the whole cycle.

## What was deliberately NOT done

- No product changes at all: no Rust line moved, no kernel state
  grew, no CLI surface widened — the survival rows are
  instruments over the existing artifact (depth, not surface),
  and the tree's behavior is untouched, which is the point.
- No host-side suspend channel (no QEMU monitor socket, no
  workflow step, no new tool): the guest owns its own power
  plane, the RTC alarm wakes it, and the e2e workflow's YAML is
  byte-identical — the row needed zero CI surface to exist.
- No physical-hardware claim: the row proves the GUEST's S3 path
  (the kernel's own suspend/resume under the tap), not the
  firmware path of a specific laptop; the distinction is stated
  in the row's own docs, not footnoted away.
- No compositor-resume claim: sway re-arms its frame clocks on
  resume; the battery proves the tap and the player survive, not
  the display server's internal state machine.
- No arm64 changes: the survival rows ride the x86 supermassive
  lanes (the runner and the KVM legs); the arm64 lane runs the
  proof battery, unchanged — named here so the seat coverage is
  stated, not implied.

## The verification posture, stated honestly

The sandbox kernel is 5.10.134 — below the estate's 6.6 floor —
so the full battery stays CI-carried (the standing posture; what
cannot run here does not get faked here). What DID run locally,
before the push:

- The Python compile of the new module, the edited engine, and
  the dry-run script; the full engine import chain with both
  batteries wired (the engine module executed, both entry points
  reachable).
- The reachability audit (scripts/proof/audit_reachability.py)
  over every touched python file: no statement Python can never
  reach — the masterclass-2 lesson applied before CI sees it.
- The bash syntax check of the edited init.
- The local dry-run (scripts/dev/dryrun-survival.py), twelve
  controls, all behaving:
  - the S3 classifier over a fake sysfs tree: an absent guest
    named (disk-only list), a missing state file named absent, a
    missing wakealarm named refused, the no-op mem write CAUGHT
    (instant return, clock standing), a refused write named with
    its errno, and a real six-second freeze named thawed;
  - the dropped row's three arithmetic checks: clean ledger passes,
    grown ledger fails red with both numbers, lost read fails
    red with the reason;
  - the id-drift comparison: identical ids name no drift, a
    re-created program is named by its id pair.
- The engine's replant lane: the suspend battery's restore
  reads MASS_CONFIG from the engine file itself through the
  importlib loader (the engine's filename carries a dash — it is
  a script, not an importable package name; the first live run's
  ModuleNotFoundError taught that), so no mirror exists to drift.

## The first live run's three catches, and their fixes

The first push (1f9ba13) did its job: the open loop caught three
instrument bugs the local dry-run could not see, all in the
battery, none in the product — the storm row directly before the
new rows passed 500-injected/819-observed on the same seat, so
the delivery under test was never in doubt:

1. **The churn count was blind** — `await_letter` is CONSUMPTIVE
   (it pops the reader's deque as it scans), so the churn
   keyboards' own letters had already been eaten by the survivor's
   awaits by the time the count looked: 10/10 survivor letters
   awaited, 0/10 churn letters counted — on a delivery that
   carried every letter. The fix: await the churn letter directly,
   with its own before-press timestamp, inside its own round; both
   arrivals are now counted as they happen, not reconstructed
   after the fact.
2. **The replant import was impossible** — `from
   supermassive_test import MASS_CONFIG` can never work: the
   engine's filename carries a dash (a script, not an importable
   package name). The traceback red-flagged the whole battery's
   exit on the KVM legs. The fix: the importlib file loader (the
   dry-run's own proven lane).
3. **The freeze's clock was the wrong clock** — the deepest catch.
   The 6.6 leg's own kernel log carried the freeze for real
   ("PM: suspend entry (deep)", "ACPI: PM: Waking up from system
   sleep state S3", the dmesg stamps five seconds apart, "hpet:
   Lost 765 RTC interrupts"), yet the classifier read 0.12 s and
   called a REAL freeze a no-op: CLOCK_MONOTONIC stops during
   suspend by design (it excludes suspend time); the clock that
   includes it is CLOCK_BOOTTIME. The fix: the jump is read on
   boottime, monotonic is reported alongside for the log and named
   as the clock that stops — and the dry-run gained the exact
   split shape (boottime +5.0 s, monotonic +0.12 s) as a standing
   control, so the wrong-clock regression can never return green.
   The second live run (7d7ea14) proved the fix on the real
   machine: the 6.6 leg froze 5.1 s by the boottime clock
   (monotonic honestly reading 0.11 s beside it) and ALL FOUR
   thaw claims passed — the pins the same objects (prog 4, map 3,
   map 4), the post-thaw letter arrived, the held touch lifted on
   the wire, the ledger at zero.

The second live run left exactly one red row standing, and its
fix is the consumptive-reader lesson completed: the destroy row's
before/after count of the reader's deque could never work — both
awaited letters are CONSUMED by their awaits, so the deque holds
neither of them and a count of it measures nothing (0 new letters
on a delivery that carried both). The row's evidence is now
three-sided and await-native: the churn 'a' ARRIVES (its own
await), the survivor's 'w' ARRIVES (its own await), and the deque
left over after both awaits carries NO letter stamped after the
churn press — a duplicate or stray echo would sit there
unconsumed (the no-echo half). The instrument changed again; no
product line did.

All fixes are verified locally (the dry-run's controls, the
reachability audit, codespell, and the destroy-row logic
simulation) and ride the third push.

## The docs synced

INNOVATIONS.md (the Z3 row under Landed, with its instruments and
honest limits), RULES.md (one honesty-law row: the
environment-survival claims instrumented), CREDIBILITY.md (claims
21 and 22, with their re-run instruments), README.md (the
licensing claim's instrument pin, the scripts inventory, the lane
inventory), CHANGELOG.md (this entry), and this record — the
record now carrying the first live run's three catches and their
fixes, because a depth row that never tells you what its first
failure taught is marketing, not a record.
