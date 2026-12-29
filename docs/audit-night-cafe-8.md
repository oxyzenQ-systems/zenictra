<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-cafe-8 audit (2026-12-29)

The owner's asks, as the night received them, on the set-master
floating window after night-cafe-7 (rated 5/10): (1) the backdrop —
replace the still sky with a blackhole: the center a black hole
matching the default black background, the ring around it and the
event horizon dynamic, following the theme ("this one is rare");
(2) the rim — still too slow, 2.5x the speed, a long body, TWO rim
animations (today one, short and very slow), and the crest looks cut
when it passes a rounded corner ("like a train entering an
underground rail — there should be no underground rail"): audit
whether that is a Wayland limitation or a zenictra bug; (3) the
blink — "the floating window blinks for a few seconds, not often, at
certain moments: is it by design (the cache/diff engine update) or
a small bug?"; (4) the themes — add `aurora-borealis` (colors from
the real aurora borealis, 99% identical and measured) and
`codename-storm` (golden x storm violet purple), revise
`laser-nanoseconds` to a real laser's red (from the source, 99%
identical, measured), delete `terminal-amber`, `atomic`, `cafe`,
`depth-sea`, and audit every existing theme against its source the
same way. Every claim below names what it was checked against.

## 1. The rim's corner — a zenictra walk, never a Wayland limit

Read before a line moved (`window_rim.rs` at 68b41e6): the night-cafe-1
walk visited the rim's FRAME BAND alone — the outer two rows of the
rim box walked whole, every other row only its two 2 px ends. The
rounded corner's arc does not live in the band: of the ~24 ring
pixels in a corner square, those with rel_y in {0, 1} or rel_x in
{0, 1} were visited; the arc's body — the diagonal pixels at rows 2..
and columns 2.. — was never visited, so they kept the resting shade
while the crest passed over them. The old pins could not see it:
the test's own band collector looked at the same frame band (the
corner-phase assertion read "the band's brightest", never the arc).
A Wayland limit was ruled out by construction: nothing between the
painter and the buffer can cut a pixel the painter never wrote — the
"underground rail" was the walk's own blind spot.

The law now (`on_rim`, `rim_pos`, `rim_perimeter`): a pixel is on the
rim exactly when the painter drew it as the rim — its center inside
the rim box's 16 px corner circle and outside the panel's 14 px (the
same corner centers) — or in the 2 px band on a straight run. Its
position is the ROUNDED box's own perimeter: the straight runs by
their length, the four corner arcs by their angle at the corner's
center, so a crest crosses a corner at the perimeter's own speed and
the arc's every pixel carries its place. The walk visits the band
and the four corner squares (~5.5k reads, 220 us on the audit seat).

Pinned: `the_rim_is_the_ring_the_painter_drew` (every corner-square
pixel against the two circles; the old blind pixels named on the
rim), `the_crests_pass_the_rounded_corners_whole` (72 phases — every
five degrees — the paint compared pixel for pixel against the law on
every rim pixel, every rim pixel lit by a passing crest, the blind
diagonal pixel wearing the live color under the peak),
`the_crest_plays_the_full_360_on_rendered_bytes` on the plain grid
(37 frames, the corners no longer dodged), the pure perimeter pins.
Rendered before/after with the scratch harness (8 phases around the
seam, the corner at 4x and the diagonal at 12x): the BEFORE's
staircase dark on its diagonal under a lit top row and left column,
the AFTER's lit whole.

## 2. Two long crests at 2.5x the pace

The owner's words: "increase 2.5x speed, a long body, and there must
be 2 rim animations; today there is only one, short and very slow."

- The pace: one turn in 5.4 s (13.5 s / 2.5). The tick rides down
  with the period, 80 -> 32 ms, so the per-step slide holds at ~13 px
  (the slide the owner read at night-cafe-7); an 80 ms tick would have
  jumped the peak ~32 px a step.
- The body: `RIM_CREST_HALF` 1/12 -> 1/8 each way — a quarter of
  the rim. The record had said "a quarter" since night-cafe-7 while
  the constant carried a twelfth each way (a sixth); the owner's
  "short" was right. The constant lands the record.
- Two crests: `rim_wave` is the max of two hills, the second half a
  turn ahead of the first — two long lights on opposite edges; a
  quarter turn of pure ink stands between a crest's edge and the
  other's.

The A/B bench (release, the audit seat, the same instrument on both
trees):

| | BEFORE (68b41e6) | AFTER | |
|---|---|---|---|
| window frame | 1.59 ms | 1.76 ms | the rim's own walk alone: 220 us after (the cafe-2 record's figure for the band-only walk was 6 us; the corner squares and the atan2 positions are the difference) |
| dirty cells per tick | 686 (80 ms) | 2110 (32 ms) | two crests, the corners, 2.5x the ticks |
| render per second, window open | ~20 ms (2% of one core) | ~55 ms (5.5%) | the price of the pace the owner asked for, stated |
| stage rebuild | 0.79 ms | 0.79 ms | untouched |

## 3. The blink — read lane by lane

The owner's question: by design (the cache/diff update) or a small
bug? What the tree says:

- **The "diff engine" is not in this tree.** The records (README,
  RULES, DEPENDENCIES, the cafe-1..7 audits) named "the player's diff
  engine" uploading "the rim's moved cells alone"; `repaint` renders
  the whole frame and damages the WHOLE surface (`damage_buffer(0, 0,
  width, height)` on every commit); whatever cell-granular diff
  exists is the compositor's. The DEPENDENCIES row is corrected.
- **The stage cache is stable.** `backdrop_stage` holds one key —
  (size, variant, ink, alpha) — rebuilt only when one of them moves;
  the rim tick never moves one. The LUT cache is keyed per ink.
- **The region resync commits nothing** while the window's rects
  stand (the compare alone on every tick).
- **The clocks walk the wall** (night-cafe-4): a stall advances the
  crest by the real elapsed time, never a teleport.
- **The one lane that can show a torn frame: the slot policy's
  degraded reuse.** With every slot busy at the cap (four releases
  held by a slow or busy compositor — a loaded morning, a game's
  exclusive frame, an output the compositor stops repainting), the
  interactive `acquire_slot` reuses the cursor's BUSY slot, so the
  renderer writes into a buffer the compositor may still be reading:
  the frame under the reader changes — the window tears, which the
  eye reads as a blink; the "few seconds at certain moments" is how
  long the compositor lags. The audit at night-cafe-4 had ruled this
  lane out for the DRAG (frame-paced); the rim tick, 12.5..31 frames a
  second for as long as the window stands open, is the lane that
  rides it.

The fix: the rim's tick repaints through `repaint_ambient`, which
reads `ambient_slot` first — any free slot, else the growth slot
below the cap, and NONE when every slot is held at the cap: the beat
is skipped (the crest's clock walks the wall and resumes where it
should), never torn. The interactive repaint keeps its last resort
(a drag must land). Pinned: `the_ambient_lane_skips_a_beat_rather_
than_tearing_a_frame` beside the acquire policy.

What stays the owner's: whether a blink still shows on the seat. A
compositor-side diff or release policy is outside this tree; the
next report tells, and the lane is named for it.

## 4. The blackhole

The owner's word: "ganti ke blackhole aja - the center circle, the
hole, black matching the default black background; the circle/ring
around it is dynamic following the theme, and the event horizon
likewise - this one is rare."

The law (`window_fields.rs` `blackhole_weight`, a pure function of
the stage-local pixel's place):

- the hole: a disk at the stage's center, 20% of the stage's short
  side (56.2 px on the shipped 554x281 stage) - pure black, nothing
  painted inside it (the panel's own black);
- the ring: a raised cosine rising over 1 px from the hole's edge
  and falling over 4.5 px outward, at full weight the live color's
  RING twin - 75% of the live color (#A855F7 -> (126, 63, 185)); the
  one backdrop field above the mid twin: a thin ring has no area to
  compete with the plates, and the owner's hero wants its light;
- the event horizon's glow: from the ring's outer edge outward, a
  third of the ring's light, an e-fold every 30 px, exactly nothing
  five reaches out (the void black by law), leaning 35% toward the
  stage's right - the beaming the first M87 image made famous (the
  side a disk's matter approaches from glows brighter).

Tuned on the renders: the first cut (a quarter of the mid twin's
light for the glow, a 22 px reach, the mid twin for the ring) read
as a faint circle - the owner's "rare" wanted a hero; the glow rose
to a third of the ring over 30 px and the ring took its own 75% twin
and 4.5 px. The glow was also first evaluated inside the hole's
one-pixel ramp, where it outweighed the ramp and softened the
horizon's edge; it begins outside the hole now, the edge the ring's
ramp alone (the pure-law pin caught it: the ramp's first pixel read
0.41 where the ramp says 0.21).

Pinned (the backdrop's part five): the pure law (the hole black at
five probes, the last pixel inside the ramp black, the ring's peak
at the horizon's radius on the center row, the monotone glow, the
lean's ratio and the e-fold, the y symmetry, the void exactly zero at
the corners, every pixel bounded); the rendered stage exactly the law
through the LUT (the hole and the void the painter's black, a
sentinel exclusion surviving whole, the ring a thin closed loop -
422 pixels at 0.9+ on the shipped stage, measured and pinned); the
ink twin byte-exact; the pick; the window's own seat (exactly the
LUT-lit pixels outside the cells' rects, counted from the rects).
The still sky and the settling dust keep their own pins (part four's
seat pin iterates both). Rendered before/after under three colors
(the scratch harness): the still sky against the blackhole under the
default pair, the blackhole under the spaceship steel and a red.

## 5. The fleet

Added as the night's commits ride; see the CHANGELOG's night-cafe-8
entry.
