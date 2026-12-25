<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-cybergym-12 — the audit record

The owner's asks, one night. The lane: the four ambient openings
that painted nothing made real (a dead wake clock and a missing
touch lane), the floating window's close given the same elegant
fade turn-off rides, the verbose lane split into a clean and a
depth mode with the honest setting ledger, the Wayland levers
audited and documented to the limit, and the five-finger ceiling
diagnosed and left alone as asked — nothing versioned, nothing
tagged, every standing law held (the anti-tornado law, the
input-region truth, the one-file seal, the flush law).

1. **The four animations** — "the four opening animations from the
   cybergym-11 task are nothing — no effect at all; even when I
   pick one it is like there is no animation; except blackhole
   birth, that one is real" (the owner's words, translated).
2. **The close/turn-off inconsistency** — "an inconsistency in the
   floating window's effect when the close button and
   turn-off-zenictra are clicked: the close button's effect is
   instant fast, while turn-off-zenictra is an elegant fade —
   inconsistent, this needs a fix" (translated).
3. **The honest ledger and the two on modes** — "the verbose lane is
   lying, not honest: I changed the scheduler engine and several
   other key settings and none of it appears in the verbose ledger
   — dangerous for debugging depth. So now I want to split the
   'zenictra on' function into a non-debug clean mode vs 'zenictra
   on -v/--verbose' fully depth debug, down to the peak kernel &
   Wayland limit" (translated).
4. **The Wayland levers** — "make the most of Wayland's limits so
   zenictra is maximal and very sharp — for example, have zenictra
   exploit Wayland to its limit. Besides multitouch, what else is
   sharp and rare?" (translated).
5. **The five-finger ceiling** — "I tested multitouch and it tops
   out at max 5 — is that a kernel/device/DE limit of mine? If it
   is, leave it, because five is already satisfying for me; just
   document it too" (translated).

## The lanes, in landing order

| Commit | Lane |
| --- | --- |
| 484a511 | the zenith breath's dead wake clock — the poll slept through the hold-off, the breath never began |
| 694ca44 | the window's close fade — the same elegant 180 ms ramp turn-off rides |
| 10c2c28 | the two on modes (clean vs `-v`) and the honest setting ledger, the loaded session named |
| bfbd0c4 | the touch lane — `wl_touch` drives the same press/release/motion law the pointer does |
| 8dc835d | the docs sync — the Wayland levers doc, the FAQ's five-finger answer, README, INNOVATIONS, the CHANGELOG entry, this audit |
| 6da32e3 | the lint quad's catch — the quoted typo corrected, codespell clean |
| c2bf4d7 | the storm knee's own window — the instrument stops counting the banner |
| e7e1844 | the knee table re-centered from the fixed instrument's measured family (pin 195, band 25) |
| 9e3006d | the CI round recorded — the audit, the changelog, the innovation ledger |
| 9095462 | the owner's quotes translated — the pure-English law held across the records |

## The evidence, ask by ask

### The four animations (ask 1)

The owner's verdict was exact: only the black-hole birth was real.
The audit found TWO root causes, both in code, both fixed and pinned:

**The dead wake clock.** `wake_ms` answered `None` while the
zenith-breath opening waited for its 1.2 s of post-input quiet —
the player's poll then blocked FOREVER on the wake pipe, the tick
that would start the breathing never ran, and `breath_live` could
never flip true. The breath was dead on arrival in every session
that chose it (the banner still printed "the zenith-breath
opening landed — the world stands", because the landing flag fires
with the first configure — the owner's "no effect at all" was the
honest reading of a scene that never animated). The wake now
answers the hold-off's own remaining milliseconds, floor 1 ms
(never a spin), and the breath starts the moment the quiet
returns. Pinned by `the_breath_hold_off_clock_arms_the_poll_until
_the_quiet_returns` — the full quiet, the half, the 1 ms floor at
the deadline, the re-arm on a fresh input, the long-past floor.

**The missing touch lane.** The overlay bound only `wl_pointer`
— on the owner's touchscreen the pointer-driven modes (the hover's
lensing, the accretion trail) had no pointer to see, and on a
touch-only seat the overlay was inert. The seat's touch capability
now binds `wl_touch` under the same once-only law the pointer
rides, and the FIRST finger on the overlay is adopted: its Down
is the press (the pointer's own entry sample, then the button
lane), its Motion the follow (the ambient trails, the carries,
the replay walk), its Up the release, the compositor's Cancel a
clean lift; secondary fingers never steal the lane. The button,
motion, and frame lanes moved into three shared methods —
`pointer_button`, `pointer_motion`, `pointer_frame` — so the mouse
and the finger drive ONE verdict, never two drifting copies. The
pure `touch_adopt` law is pinned (the first finger adopted, a
second never stealing the lane, the lift freeing it).

**What stays the Wayland truth, documented not papered over:** the
pointer-driven modes see the pointer exactly where Wayland delivers
it — the rings, the console, and the whole output while the
set-master window stands open (the input-region law). There is no
passive pointer sight in the protocol; the honest next sharp move
is the tap's own sight (the eBPF probe sees every input event) —
deferred for the owner's word because it widens the tap's
observation domain. The constellation reveal was already
pixel-pinned by the existing threads test (the mid-draw ink on the
console-to-corner lane, the bound leaving it empty) — it paints on
the window's own open; with the touch lane live, a finger opens
the window and the reveal runs.

### The close/turn-off inconsistency (ask 2)

`SheetAction::CloseWindow` set `menu = Closed` — an instant fold —
while `TurnOff` tears the layer down and the compositor fades the
surface out. The close now arms a 180 ms ease-out ramp: the whole
panel (the rim, the pure-black scrim, every row's ink) eases out
together through the style's opacity, the menu folds at the bound,
and the frame clears the window's press and form state the action
tail never saw (the menu stayed Window through the ramp). A
closing panel is deaf mid-ramp — a second press neither re-arms
the fade nor fires a stale action. Paint-only: the hit-test and
the input region never move. Pinned by
`the_window_close_fades_its_ink_and_folds_at_the_bound` — the
alpha law (1.0 at the press, 0.0 at the bound, monotonic,
ease-out front-loaded) and the paint ramp (the scrim's alpha byte:
full, partial, nothing).

### The honest ledger and the two on modes (ask 3)

The owner's proof: he changed the scheduler engine from the
set-master and the terminal said nothing — `persist_adc` saved the
settings and printed no word. Two fixes:

- **The two modes.** `zenictra on` is the CLEAN lane: the brand
  header, one scene line (canvas, bubbles, opening), the gate line
  — nothing else. `zenictra on -v` (or `--verbose`) is the DEPTH
  lane: the build's version/commit/built stamp, the target shape
  and the commit-signature verdict, the run's UTC clock and pid,
  the bubbles and their path, the scene facts (the multitouch law,
  the play-mode law, the console law, the arrow-pad law), the
  Wayland socket and the negotiated compositor/layer-shell
  versions, the pinned tap's live entries, the sealed-config
  verdict, and the virtual touchscreen's declared slot band and
  axes. The flag rides the `on` verb alone.
- **The ledger.** Every settings change the sheet takes now lands
  in the terminal old to new under `-v` — the engine above all,
  with both spin tails ("engine adaptive -> low-latency (spin tail
  200 us -> 600 us)"), then the style, theme, opening, size, fade,
  color, color slots, canvas, canvas presets; no change, no line.
  The loaded-session banner names the session it loaded (the old
  line said only "the session loaded" — four loads in a row read
  as one lying line).

Pinned by the CLI parse tests (bare `on` clean, `-v` and
`--verbose` depth, `off -v` refused — the flag is not global) and
`the_setting_ledger_names_every_change_old_to_new` (five changed
fields, five named lines; an unchanged snapshot prints nothing).
The `-v` flag is the owner's explicit ask — a sanctioned exception
to the estate's no-new-flags law, recorded in the innovation ledger
and the changelog.

### The Wayland levers (ask 4)

The new [WAYLAND_LEVERS.md](WAYLAND_LEVERS.md) is the answer: the
input region's law (the click-through's foundation and the
passive pointer sight's impossibility), the levers zenictra rides
today (the region, the layer shell with keyboard interactivity
None, wl_touch, the capability negotiation, the software surface,
the release-synced double buffer, the compositor's batch boundary,
the scene's own clock), the levers it deliberately does not pull
(`wp_presentation`, dmabuf, cursor-shape, fractional-scale,
idle-notify, xdg-activation — each with the reason), and the next
sharp move (the tap's pointer sight, deferred). The touch lane
(ask 1's second root cause) is itself the sharp, rare lever the
owner asked for: compositors advertise wl_touch everywhere and most
overlay clients ignore it.

### The five-finger ceiling (ask 5)

The owner's measurement: five held keys, a sixth press dead,
release one and the next press works (the total never passes
five). The diagnosis, by elimination — NOT zenictra's wire (the
virtual touchscreen declares the law's ceiling, 50 slots, the band
`on -v` names), NOT the kernel's MT core (it carries what the
device declares), NOT Wayland (`wl_touch` has no slot ceiling of
its own). The cap is upstream: the PANEL (a 5-point digitizer is
the commonest touch hardware), the CONSUMER under the overlay, or —
when the sixth press is a keyboard key — the keyboard's own
rollover. The one-command diagnosis is in the FAQ and the levers
doc (`sudo evtest /dev/input/eventX`, `sudo libinput debug-events`).
As asked, the ceiling is left alone and documented.

## The CI round (the push's own red, answered)

The clean `on` banner red-flagged the Supermassive lanes, and the
triage found an instrument bug the banner had been hiding:

- **The storm knee's own window.** The drain-knee row measured the
  whole letter stream's rate — banner letters included — and the
  clean banner carries hundreds fewer a-z characters than the old
  depth banner. Every leg read 734 letters over ~3.0 s against pins
  baked from the old banner's counts (372..383): the whole family
  fell off the table's bands the push the banner changed. The
  instrument now counts the STORM's own letters — the arrivals at or
  after the injection began — and the fixed readings named the
  family: the runner host and every E2E guest read 193..196 keys/s
  (500 storm letters over 2.5..2.6 s, no tail — the drain keeping
  pace with the injector's own ~200/s pacing). The drain never
  moved; the instrument was measuring the banner as much as the
  storm.
- **The table re-centered from the measured family** (pin 195, band
  25 — an engineering margin, labeled, wide enough for the host
  lottery and tight enough that a real 15 percent collapse reads
  red). The Supermassive host lane read green on the re-centered
  push; the E2E guests' drain rows passed the same band.
- **The frame-write row's lone red** (the archive's head leg: 39 us
  median against the pin 25 us, band 13..37 — its four siblings read
  in-band on the same bytes) rides the round-17 law it already
  carried: the pin stays, the later window arbitrates — the job was
  re-run and the re-run read green.
- The lint quad caught one quoted typo ("debugging" in the audit
  record's owner quote) — corrected, the tree's spelling law held.

## What was deliberately not done

- **The tap's pointer sight was NOT built.** It is the one lever
  that beats Wayland's hardest limit, but it widens the tap's
  observation domain (a privacy-posture decision the owner alone
  makes) for cosmetic modes. Deferred in the innovation ledger,
  awaiting the owner's word.
- **The pointer modes do NOT widen the input region.** A
  whole-output region in play mode would steal the app's clicks —
  the product's core. The pointer modes see the pointer where
  Wayland delivers it, documented as the truth.
- **No version bump, no tag** — the owner's law; the changelog
  entry sits under [Unreleased].
