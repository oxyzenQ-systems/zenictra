<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# Audit — night-cyberblade-2 (2026-12-20)

zenictra-v3S, the independent-channel architecture: the virtual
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

## The architecture (v3S — the independent channels)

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
   consumption note, GLOSSARY (v3S, the multitouch law, the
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
  passthrough (unchanged law: the tap is passive).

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
