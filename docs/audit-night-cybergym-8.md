<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-cybergym-8 — the audit record

The owner's five asks, one night, each answered with its evidence:

1. **The znQ font** — every text surface upgrades to
   "oxyzenQ-systems znQ", the local Monaspace-Krypton-inspired
   face, with sizes adjusted per surface ("jangan disama ratakan
   semua — bahaya bisa sulit dibaca").
2. **The missing `--check-update`** — the zyntralium reference
   contract ported.
3. **The one-name law** — the architecture and the eBPF
   supercharger engine answer one name: oxyzenQ-77ADC (Adaptive
   Dynamic Curiosity).
4. **The black-hole birth** — `zenictra on` opens with the dot, the
   growth, the blink, the collapse-fade, and the bubbles' elegant
   slow emergence.
5. **The magnetic/tornado bug** — the chess-session report: the
   cursor caught near bubbles, vibrating, clicks 3-6 s late, the
   double `off` to escape.

## The lanes, in landing order

| Commit | Lane |
| --- | --- |
| 922d94c | the one-name law — oxyzenQ-77ADC everywhere a human reads; `[zxq]` grammar frozen by the seal's byte-compatibility law |
| (T2) | `--check-update` — the zyntralium contract: root refusal, hourly cooldown, sanitized tag, family report |
| d21b271 | the znQ face — the crystal cut extended to the figures, one face for the whole overlay, the two-tier size hierarchy |
| f6a0045 | the black-hole birth — the five-phase pure timeline, the paint-only warp, the input-skips-welcome law |
| b301b3d | the anti-tornado law — no lane change ever inherits a held finger or a held button |

## The tornado forensics (the ask #5 record)

The report, reconstructed: a realtime edit (bubble moves, an add,
save-setup) then gate jumps w->b->a; the cursor near a bubble goes
magnetic — vibrating, jumping, staying; the harder the physical
pull, the bigger the fight; clicks land 3-6 s late; the app below
shows a held-drag state (the red "click correctly" indicator); the
only exit is a fresh terminal and `zenictra off` twice.

The code-level root causes, four defects of ONE class — a lane
transition that swallows a release leaves the device it was
releasing held forever:

- **The held-key swallow (the ghost contact)**: `lane_for`'s
  typed-input lane owns the up half of every domain key while a
  set-master form row stands armed. A gate key held when the form
  armed had its release eaten as `Silent`: the touch stayed down
  forever at its bubble's center — the compositor cursor pinned
  there, fighting the physical mouse — and the `held` book kept
  the key.
- **The replay swallow (the stuck button and region)**: the
  pass-through replay arm (`replaying`) only disarms on the
  play-mode release. The release swallowed by the edit-mode arm
  (a mid-hold 3-right-click flip) or the modal arm (any menu
  open) left it armed forever: every motion over the region
  queued a stale `aim`, the virtual pointer dragging the cursor
  back through old positions, and `pass_through` kept the input
  region empty past every modal.
- **The count book's drift (BTN_TOUCH lying)**: MultiTouch's
  single active COUNT double-booked on a re-press and decremented
  on a ghost lift, until BTN_TOUCH rode a 1 with zero contacts —
  and `lift_all`'s early return on a zero count skipped the sweep
  that would have healed exactly that.
- **The settle-per-motion (the 3-6 s class)**: every replayed
  motion slept 15 ms (`AIM_SETTLE_MS`); a multi-second drag
  replayed seconds behind the hand while the drain starved the
  player's ring — the delayed gate clicks.

The fixes (b301b3d): the held-release law (an up half of a held
key always rides the injection lane, whatever owns the keyboard);
the replay disarm (a synthetic Release closes the gesture at every
lane change — set_edit, the modal arm, the edit fallthrough, and a
never-twice-armed guard on the play press); the per-slot u64 mask
book (idempotent by construction, the lift-all sweep always
runs); and the pacing split (`Injector::motion` — the pure move;
the 15 ms settle belongs to the press schedule alone).

## The znQ face (the ask #1 record)

The night-cybergym-4 KRYPTON title face (lowercase, the banner's
brand line) grew into the full znQ face:

- **Letters**: the same crystal cut (every ascender crown and
  stem foot cut at 45 degrees, every five-wide bar chamfered at
  both ends, the round letters keeping their curves).
- **Figures** (new): the chamfered digits 1, 2, 3, 4, 5, 7 (every
  five-wide bar chamfered, the 1's tapered base) and the marks
  `# + - = _`; the round estate (0, 6, 8, 9, the parens, the
  diagonals, the dots) keeps the classic shapes. The generation
  law holds for the figures: every znQ glyph is the classic ink
  MINUS cut pixels, never plus (pinned).
- **One face**: `paint_word`, the pill craft, the console's [Q],
  and the bubbles' letters all read `znq_glyph` — no second table.
- **The size hierarchy** (the owner's core ask): `WindowLabel`
  carries a named scale — the brand line and the section titles
  (MAIN, ADVANCED, PROGRAM) ride the lead tier (5x7 at scale 3,
  21 px), the body labels and cells ride the pill tier (scale 2,
  14 px); the strip keeps its own established sizes. Pinned by
  `the_znq_size_hierarchy_leads_with_the_titles`.

The vision verification (the local VLM lane): the window's
hierarchy reads (the brand and MAIN larger, the body smaller),
the bubble letters carry the cut terminals (a b g m z 1 7 0 all
readable, centered, unclipped), and the cut digits' chamfers
render at pill scale.

## The black-hole birth (the ask #4 record)

The owner's words: "muncul titik dot di center screen terus tiba
tiba membesar sampai blinking terus meledak meledaknya itu bukan
hancur tapi collapse fade gitu bro terus munculah bubble bubble
zenictra dengan elegant smooth slow move".

The timeline (pure, pinned by nine tests): the seed (120 ms, the
point eases in to a fifth), the growth (300 ms, eased to full),
the blink (390 ms, exactly three 130 ms cosine breaths), the
collapse (250 ms: the dot implodes quadratically and fades while
ONLY the shock ring grows — the explosion that is a fade), and
the emergence (750 ms per bubble + a 25 ms cascade: eased
cubic-out drift from the center to each home, the fade-in
completing at 40% of the travel so the slow settle reads). The
budget is the CI resource contract's own idle window (it opens
~2.6 s after the spawn): the default estate's welcome (1910 ms)
ends before the measuring begins — the first CI run measured the
un-tightened welcome billing 1.10% into the 1.0% idle budget, and
the tick's un-flushed frames never reaching the compositor at
all (the flush law).

The laws that keep it honest:

- **The landing line**: the welcome ends with one banner line —
  "zenictra: the birth landed — the world stands" — the event the
  measuring batteries wait for (the idle, latency, and resource
  lanes' windows open on the landed, quiet player; the birthing
  one is a bounded one-shot startup). The first CI runs measured
  what waiting past it costs: the idle lane read the animation's
  frames at 1.30% against the 1% contract, and the latency lane's
  write slices read the render bursts' noise (a 48 us median
  against the 28 us pin).
- **Paint-only**: the input region, the gate's touch centers, and
  every hit-test ride the HOME positions from the first frame.
- **Input skips the welcome**: any pointer press, gate key, or
  edit gesture ends the sequence at once (`skip_birth`).
- **The clock never depends on the compositor speaking**: the
  tick repaints at 30 fps and the player's poll wake carries the
  frame deadline (`wake_ms` — unified with the edit blink lane).
- **A resize never rebirths**: only the first configure starts
  the sequence.

The vision verification: the contact sheet reads back — the
point, the growth, the pulse, the ring's collapse-fade, the
drifting hexagons, and the standing world with the [Q] console.

## The local A/B numbers (the render lane)

The CI batteries (supermassive, the latency lane) are
hardware-gated; the honest local lane is the pure render path —
10 s of whole-scene repaints at the owner's canvas (1920x1200,
six bubbles, the open window), the same bench on the pre-change
commit via a git worktree:

| | frames / 10 s | ms/frame | ink density | distinct colors |
| --- | --- | --- | --- | --- |
| pre (the classic face) | 175 | 57.25 | 0.13472 | 69 |
| post (znQ + birth) | 173 | 58.10 | 0.13472 | 69 |

Debug profile; the steady-state cost of the face and the birth
code is inside the noise (±1.5%), and the ink density at five
decimals is unchanged (the window's panel dominates the ink; the
cut glyphs' difference is pinned exactly by the ink-count tests —
the znQ 'a' carries 2 fewer cells than the classic at 48 px, the
letter-rides-whole law holding for both).

## The push's CI triage (three reds, two stories)

The daba4f7 push landed three red Dragon Guard lanes; the triage
found one real defect and two seats' own physics.

**The Miri paint red — a real defect, healed.** The lane failed on
every push that let it finish (6ea5ea9 through daba4f7), three
birth tests failing their exact endpoint asserts under the
interpreter — the ease at its start read -4.44e-16, the collapse
radius at t=0 read 1.0000000000000004. The eased polynomial rode
`powi`, and `powi`'s evaluation is not a contract across engines:
a one-off probe under the interpreter reads `powi(1.0, 3)` =
1.0000000000000004 (the exponent path rides `pow`), while the
host's LLVM lowering multiplies the small exponent out and
happens to read exact — the eased ends were exact only by the
codegen's luck. The heal kills the class, not the symptom: the
cubic now rides explicit IEEE products (`t * (3.0 - t * (3.0 -
t))`, the radius `(1.0 - t) * (1.0 - t)`) — exact 0.0 and 1.0 at
its ends by construction on every engine, and the
collapse-to-emergence handoff inherits the guarantee (the ring's
radius at the boundary is bit-exact continuous now). The tests'
exact asserts stay exact — they were the law all along. All
three interpreted lanes verified green locally through the CI
contract's own commands (54 + 202 tests, 0 fail), check-all, fmt,
clippy and the gate-keepers green, and the A/B bench unchanged
inside its own noise (166/174 frames per 10 s, ink density
0.13472 and the 69-color palette identical — the ease rides only
the bounded welcome one-shot, never the steady path the bench
measures).

**The seat reds — the pin table's own physics, recorded.** The
chaos root lane (the bare-metal 7.0 azure seat) read write 48 us
with every propagation row calm (press 27) — the straced window's
tracer-overhead signature — and its arbiter re-run judged green
on the same commit, the first-swing amendment's own shape. The
e2e archive's-head lane (the 7.0 KVM guest seat, the strace
window inside the VM) read write 49 us red, then 39 us red again
on the arbiter — twenty-three minutes apart, one noisy window
counted twice — while the byte-identical binary had read 29 us
green on the same leg at 09:52 (86d3c77), the same resolved image
7.0.0-56-generic all three times, and the deliver slice in band
on every run (0, 7 against -8..52). Same artifact, same kernel, a
20 us median swing inside three hours: the guest seat's tracer
tail (max 87..98) is fat in every run — green or red — and its
median flips with the hourly envelope the fleet law already
names. No pin moved (a red never widens one); the GUEST-SEAT
SWING note landed in sm_latency's pin table beside the
first-swing amendment so the next red reader holds the control
readings, and the runs a later window carries arbitrate — a
durable move gets the 7.4 doctrine (the pin follows the repeated
measured reading, provenance named).

## The standing rules, kept

- Muscle memory: no protocol, config, or interaction change — the
  `[zxq]` TOML grammar frozen (the owner's sealed file loads
  byte-compatible), the click floors, the 3-second lanes, the
  only-button law, the scroll and resize laws all untouched.
- The version stays the owner's: no bumps, no tags.
- All commits English, DCO-signed; check-all and gate-keepers
  green at every landing; the full battery 342 passing (plus the
  two ignored local lanes: the previews and the bench).
