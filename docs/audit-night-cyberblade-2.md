<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# Audit — night-cyberblade-2 (2026-12-20)

zenictra-oxyzenQ-77ADC, the independent-channel architecture: the virtual
touchscreen. The owner's Free Fire report (recorded in
[audit-night-cyberblade-1.md](audit-night-cyberblade-1.md)) named
the single-pointer lane's design limit from live play, and asked
for the phone's shape: left hand moving the body, right hand
aiming and firing, everything simultaneous, nothing colliding.
This is the dated record of the root cause, the architecture, the
four commits, and the honest split of what is proven where.

## The owner's report, named precisely

- The single pointer teleported to each bubble before pressing it
  (the aim lane = the host mouse; the bubble lane = the one virtual
  pointer). Waydroid/Free Fire read the teleport's motion as a
  SWIPE: mid-aim, pressing the fire bubble `s` snapped the
  character's facing toward the bubble — "badan user/player nya
  balik ke arah salah".
- Two bubbles held together (run `a` + jump `w`) worked only
  because one gesture at a time was the lane's law — the second
  keydown was a pure aim, not a second press, and the owner had to
  alternate rather than hold together.

Root cause: not a bug — the ONE-device design's ceiling. A fix
inside the pointer lane cannot exist (a second press needs a
second position, and one absolute pointer is one position). The
architecture itself had to change.

## The architecture (oxyzenQ-77ADC — the independent channels)

Play mode carries TWO virtual devices beside the host's own mouse:

| Channel | Device | Protocol | Role |
| --- | --- | --- | --- |
| Aim | host mouse (untouched) | REL | the camera |
| Bubbles | `zenictra-virtual-touchscreen` (new) | Linux MT protocol B | one touch slot per bubble |
| Replays + arrows + edit | `zenictra-virtual-pointer` (existing) | ABS + BTN_LEFT + keys | the pointer lane, unchanged |

Slot i is bubble i (the config's order — stable across rebinds and
carries). A keydown plants a fresh tracking id at the bubble's
CENTER; a keyup resets it to the inactive marker; BTN_TOUCH rides
the first down and the last lift; NO MOTION EVER RIDES THE WIRE —
a touch lands where it lives. The aim jump cannot be expressed in
the protocol: the frame that would carry a swipe does not exist.
N bubbles are N simultaneous touches — the phone shape.

The retired laws (play mode): the one-button law ("one virtual
mouse, one gesture at a time"), the drag walk, the tap-mid-hold
widening, and the bubble half of the grab-jitter law. All four are
pointer-lane artifacts; all four stay documented where their
pointer-lane halves still apply (the replay press, the edit carry).

## The four commits

1. `src/mtouch.rs` + `test/mtouch_tests.rs` — the device and its
   pure contract (protocol-B frames, the BTN_TOUCH edge law, the
   tracking-id band and clean wrap, the lift-all frame at the
   letter ceiling, the name builder, the error texts). inject.rs
   refactored to shared uinput primitives — the raw syscall wire
   (open, set-bit, create, destroy, setup write, frame write)
   exists once; the pointer's public API and tests unchanged.
   One live catch during the refactor, fixed before it ever built:
   the shared open first used a `&str` pointer where the original
   used a C-string literal — a `&str` is not NUL-terminated and
   open(2) would overread; the C literal is back with its law
   documented.
2. The player wiring — every play-mode pointer bubble rides its
   own slot (Config::slot_for_key is the stable slot map); hold
   lifts its own slot on its own keyup; the edit-entry, overflow,
   and exit resyncs all ride the atomic lift-all frame; `on`
   creates the touchscreen before the gate flips (fail-before-
   start, same grant).
3. The proof battery re-aimed — pr_click.py's rows read the
   touchscreen's evdev node (the new multitouch row, the aim-jump
   retirement row with the pointer's node pinned at zero events,
   the precise wait re-proven on the touch gap), nightproof's
   docstring follows.
4. The docs sync — README (tagline, architecture bullet, play-mode
   contract, battery description, roadmap note), FAQ (the
   touches' origin; the chess answers under the multitouch law —
   click-click is the native phone method, the two-bubble drag
   retired with the one-pointer lane), CREDIBILITY row 7 and the
   consumption note, GLOSSARY (oxyzenQ-77ADC, the multitouch law, the
   aim-jump retirement, the grab-jitter law's new home), QA's
   proof lane, CHANGELOG (this section).

## What was verified on this machine (the honest list)

- `cargo fmt --all` clean; `cargo clippy --all-targets
  --all-features -- -D warnings` clean; `cargo test` — 184 rows
  green, nine of them new (the protocol pin). The full build ran
  on the bootstrapped source lane (nightly-2026-09-18 pin +
  bpf-linker 0.11.1 installed through the project's own
  ./scripts/dev/bootstrap-ebpf.sh — the bootstrap's zstd extractor
  needed the python3 `zstandard` module installed by hand, after
  which the script completed its checksum-verified install).
- `build.sh check-all -q` was NOT run inside the two-minute rule:
  the cold lane exceeds it (audit, deny, the full test tree) and
  the rule says CI carries the heavy lifting — the same posture
  the previous session recorded.
- The proof battery did NOT run here: this sandbox has no
  /dev/uinput node and no sway seat, so the root lane refuses by
  design. The battery's rows own the wire verdict on CI's runner
  (the proof workflow re-runs on the pushed commits).
- No A/B benchmark applies: the change is an input-lane
  architecture swap, not a throughput change; the battery's latency
  rows own the timing verdict.

## What CI owns, and what the owner's run owns

- CI (the proof workflow): the multitouch row on a real kernel —
  two simultaneous touches, each lift its own, exactly one
  BTN_TOUCH 1 and one 0 in the stroke — and the aim-jump
  retirement row: the pointer's evdev node at ZERO events while
  'a', 'w', 'q' press.
- The owner's run: the Waydroid/Android consumption of the
  touchscreen's touches (does Free Fire read the MT slots the way
  it reads a real phone's fingers — run + jump held together, the
  aim untouched while firing). That is the same acceptance split
  the pointer lane has always carried: CI proves the wire, the
  owner proves the consumption. The expected unknowns, named: an
  ARM-translated game's own pointer ceiling (typically 10-16
  simultaneous touches — beyond it, the extra touches are the
  game's to answer, not the wire's), and the in-game chat letter
  passthrough (unchanged law: the tap is passive). Both unknowns
  were answered by the owner's beta run recorded below — the first
  with a measured ceiling that sits AHEAD of the game's, not at
  it.

## The landing — the CI board on the pushed tree (2026-12-20)

The four commits plus two battery-repair commits landed on
origin/main as `2e45a30`, and the full board answered: thirteen
workflows, zero pending, zero red — the CI lane (check-all), the
gate-keepers, fuzz, Kani, Miri, CodeQL, the audit/deny lanes, the
reproducible release chain, the supermassive static battery, the
supermassive-e2e KVM matrix, the resource contract, the cross-arch
parity battery (the whole proof battery on the arm64 runner), and
the proof battery itself. The battery's own words, on the real
kernel, from the landed run:

- The virtual touchscreen registers (`/dev/input/event3`) beside
  the virtual pointer (`event2`), both named as the code declares.
- The tap row: `'q' keydown -> slot 2, tracking id 1, the touch at
  (724, 324) — the bubble's CENTER — + BTN_TOUCH 1 -> 0, read back
  from the virtual touchscreen's evdev node`.
- The precise wait, the touch twin: `8 gaps in [40.0, 40.0] ms
  around 40 ms — worst error 0.00 ms` — the nanosecond wait holds
  the touch rhythm exactly.
- The multitouch row: `'a' down + 'w' down = slots 0 and 1 both
  live (tracking ids rode apart, one BTN_TOUCH 1); 'a' up lifts
  slot 0 alone (BTN_TOUCH stays 1); 'w' up lifts the last —
  independent fingers, the phone shape`.
- The aim-jump retirement: `'a', 'w', 'q' keydowns -> three
  touches on the touchscreen's slots; the pointer's evdev node
  stayed at zero events — no motion, no swipe, no aim jump` — the
  owner's Free Fire bug is dead on the wire itself.

The landing needed two battery repairs, both diagnostic-first and
both recorded in their commit messages: the device scan's
handlers-line tokenizer never matched a device whose evdev node is
its FIRST (only) handler — the pointer always carried kbd/mouse
handlers ahead of it, the touchscreen does not, and the glued
`Handlers=event5` position went unseen until the pushed diagnostic
dumped the runner's own /proc and closed the case in one cycle;
and the touch scans had to learn the kernel's protocol-B dedup —
the input core drops a no-op ABS_MT_SLOT or position write, so a
lift frame on a current slot carries only the tracking-id reset
and BTN_TOUCH, and repeated taps at one coordinate carry only the
fresh tracking ids — the scans now walk the wire statefully,
anchoring the timing gaps on the one axis that always changes.

One transient, named honestly: the resource contract run failed
once on the landed tree (`no player process within 20 s` — the
player died at 67 ms with its stderr discarded by the fixture's
DEVNULL), then passed on the immediate re-run on the same commit
with the same binary. The identical Rust tree was green on the two
earlier pushes of this session, and the green run's own
root-lane injector row shows the same surface refusing setup
(`/dev/uinput refused setup` in a PASSING run) — the RC's uinput
surface is flaky on the runners independent of this change. The
fixture's cold-start row still discards the player's stderr; a
capture lane there is future battery work, not this night's.

## The owner's beta run — the consumption answered (2026-12-20)

The owner ran the oxyzenQ-77ADC device on the real target the same night,
outside every CI lane. Three data points, named precisely:

1. The wire, verified independently of the proof battery: a host
   browser multitouch test against the virtual touchscreen
   registered EVERY touch point — all slots land on the wire. The
   battery's wire verdict gained an outside witness; no zenictra
   bug exists on the touch wire.
2. The consumer's ceiling, measured: the same wire fed into
   Waydroid delivers at most ~2 simultaneous touches. The host
   browser reads the compositor directly and sees all the points;
   Waydroid reads through its input translation layer (the host
   compositor's touches into the container's Android input) and
   the extras drop there. The ceiling sits in Waydroid's input
   path — not in the wire, not in zenictra, and not yet in the
   game.
3. The expected unknown, answered in order: the game's own pointer
   ceiling (the 10-16 guess above) sits BEHIND the measured
   consumer ceiling and stays untested — this consumer path will
   not deliver more than ~2 to ask the game. The letter passthrough
   keeps its unchanged law (the tap is passive; the pointer-lane
   run of 2026-12-19 already answered it).

The consumer law, now with a measured datum: the wire supports N
slots; the consumer (Waydroid is one) may cap simultaneous touch
points — on this target, ~2 — so test the target's input path
before relying on more than 2 simultaneous bubbles. Hill Climb
Racing needs exactly 2 (gas and brake on two held slots) and sits
inside the measured ceiling — the fit the owner named the same
night.

## What deliberately did not change

- The pointer lane's replay/arrow/edit behavior (inject.rs's public
  API, the grab-jitter law for replays, the edit carry) — untouched
  except for the shared-primitive refactor behind the same public
  shape.
- The version: no bump, no tag (the owner's law — version-to.sh is
  the one command).
- The privacy story: the kernel-side tap still observes letters
  only; the touchscreen is pure output.
- The config format: no new keys (the slot map rides the bubble
  order; a bubble with no `inject` line is a touch bubble now —
  the README's play-mode contract names the semantics).
