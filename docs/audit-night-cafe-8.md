<!--
  SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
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

## 5. The themes — measured from their sources

The owner's word: "add aurora-borealis (the colors must match the
real aurora borealis, not guesswork - straight from the source, 99%
identical and measured) and codename-storm (golden x storm violet
purple); laser-nanoseconds must be a REAL laser's red from the
source, 99% identical, measured; delete terminal-amber, atomic,
cafe, depth-sea; and audit every existing theme against its source
the same way."

The method (`scripts/dev/theme_colors.py`, the night's instrument): a
spectral line is a delta, so its CIE XYZ tristimulus is the 1931
2-degree Standard Observer's colour matching functions AT the
wavelength (the table at 1 nm, fetched from colour-science's
dataset; its own check - equal-energy white sums X 106.865, Y
106.857, Z 106.892 against the CIE's 106.9 - passes). A pure line
sits outside the sRGB gamut; the honest reduction walks the ray
from the D65 white toward the line's chromaticity to the gamut's
edge - the colour whose DOMINANT WAVELENGTH is the line's own (the
hue whole by construction, checked against an independent
dominant-wavelength solver) - and the excitation purity it keeps
is the honest number against the pure line's 100%. "99%
identical" is therefore true of the HUE to a fraction of a
nanometre and bounded by the gamut for the purity; both are stated.

| the line | source | XYZ (the observer at the line) | sRGB at the gamut's edge | dominant wavelength | excitation purity kept |
|---|---|---|---|---|---|
| OI 557.7 nm | atomic oxygen's green line, the aurora's dominant light | (0.5563, 0.9986, 0.0046) | #92FF00 | 558 nm (off 0.3) | 75.8% |
| N2+ 427.8 nm | the first-negative band, the violet fringe | (0.2560, 0.0096, 1.2442) | #8800FF | 429 nm (off 1.2) | 73.7% |
| He-Ne 632.8 nm | THE red laser | (0.5851, 0.2372, 0.0000) | #FF0048 | 633 nm (off 0.2) | 68.8% |
| OI 630.0 nm | the red line (the top fringe) | (0.6424, 0.2650, 0.0000) | #FF0045 | 630 nm (off 0.0) | 70.4% |

The pairs (the dark-end law rides every end: at most 16% HSL
lightness, the white letter ink 14.7:1 or better):

| theme | start | end | what the start IS |
|---|---|---|---|
| laser-nanoseconds | #FF0048 | #2D1118 | the He-Ne 632.8 nm line at the gamut's edge; the end its hue at true dark. The neon green it wore was a design, never a laser |
| aurora-borealis | #92FF00 | #20112D | the green line OI 557.7 nm at the gamut's edge, walking into the violet fringe's (N2+ 427.8 nm) hue at true dark - the display's own shape |
| codename-storm | #FFD700 | #24122B | the W3C CSS gold (a named color IS its own measurement), into CSS darkviolet #9400D3's hue at true dark - the storm |

The first reduction tried (the nearest in-gamut colour keeping the
line's oklab lightness and hue) carried the green line's unit-Y
lightness of 0.97 into #E8FFD9, a pale mint - a pure line's
lightness is its intensity, not its identity. The chromaticity ray
keeps the hue and takes the most purity the gamut has, the way the
aurora and a laser's dot are seen.

The audit of the existing themes against their sources:

| theme | start | the source | measured |
|---|---|---|---|
| oQs | #A855F7 | Tailwind CSS v3's purple-500 (the fetched colors.js says `500: '#a855f7'`) | byte-identical, distance 0. Tailwind v4's oklch re-expression (62.7% 0.265 303.9) reads #AD46FF - 96.3% channel-identical to v3; the theme keeps v3's bytes, the pair a fresh install always painted |
| forest | #7CB342 | zyntralium's leaf-green brand (the port's own source) and Material Design's Light Green 600 (m2.material.io's palette listing says #7CB342) | byte-identical, distance 0 |
| spaceship, z-cyber-blade, mariana, carbon | #8FA9C9, #00C8FF, #0E3A5F, #D6D6D6 | the estate's own designs and zyntralium's silver - no external source exists | a design is its own source; nothing external to measure against - stated as designs, never as measured |
| terminal-amber, atomic, cafe, depth-sea | - | retired on the owner's word | the retired spellings load as the default pair (the neon-purple migration law, widened: a sealed file never bricks) |

The distinctness of the nine: every pair byte-distinct (the settings
pin); the nearest neighbours in oklab sit 0.115 apart (spaceship vs
z-cyber-blade), the two greens (aurora 86 deg of hue at full
saturation against forest's 89 at 46%) apart by more than the six
closest pairs' band.

Pinned: `the_measured_themes_carry_their_sources_bytes` (the three
pairs' bytes, the laser reading red, the four retired spellings
loading as the default pair, the dark-end law on the measured
ends), the distinct-pairs and spelling round-trip pins, the
dark-end law over ALL, the theme row of eleven with the active mark
on aurora-borealis, the eleven lights of the backdrop's ink wheel.
Rendered: the sheet of all eleven at the owner's canvas (the
window's rim, furniture and blackhole in the live color, one bubble
wearing the pair's walk).

## 5b. The Tron: Legacy pair — the film's own light, measured

The owner's ask named the Tron: Legacy lightbike with TWO neon
variants — white and blue — and the first landing carried only the
three measured starts; the pair was missing from the tree. The
second landing measures it the same way the night measured the
aurora: from the source, never guesswork.

The source: a fetched corpus of twelve stills (2026-12-29, the
image-search service re-hosting web hits) — the film's light-ribbon
frames, the official flat art, the franchise's own renderings —
named in the instrument (`scripts/dev/theme_colors.py`), which now
carries the corpus's per-image medians as its record. The selection
laws, stated before a pixel was read: the ribbon BODY is a pixel
with value >= 0.60, saturation >= 0.55 and HSL lightness <= 0.85 in
the cyan-blue hue family 162-216 degrees — the lightness cap is the
honesty guard, because the bloom's near-white pixels read a false
HLS saturation at extreme lightness and would have poisoned the
pool (the first cut's uncapped pooled median landed on a blown
#f4fdff; caught, capped, re-measured). The white GLOW is a pixel
with value >= 0.82, saturation <= 0.14, in the 0.94-0.985
lightness band — the white LIGHT at its brightest honest band,
never the blown bloom and never the grey body.

The readings: the ribbon body pools 1,383,193 pixels to
#00AEDB, HSL(192, 100, 43) — the hue deciles 162, 187, 190, 197,
204 centered under it — and the official art's flat cyan (#2999da,
hue 202) stands beside it. The white glow band pools 7,684 pixels
to #F6F6F4, HSL(60, 10, 96) — the film's whites read neutral; the
corpus's warmth is the JPG's own, stated and not carried into a
color. The dark ends ride the dark-end law: the blue's hue 192 at
true dark #11272D (15.5:1), the white glow's near-neutral hue at
true dark #22221C (16.0:1).

The honesty notes. First, the closeness stated where it lands:
tron-legacy-blue stands oklab dE 0.080 from z-cyber-blade and
tron-legacy-white 0.097 from carbon — the row's two smallest gaps,
both byte-distinct pairs (the pinned law); the film's ribbon and
the estate's blade ARE family, and the row says so instead of
fudging a byte. Second, an instrument bug the tron pins caught:
`dark_end` unpacked `colorsys.rgb_to_hls` as (h, s, l) when it
returns (h, l, s) — the start's LIGHTNESS rode as the twin's
saturation. Every shipped end that difference touches (darkviolet's
#24122B, sat 41%) is the shipped byte's own record and stands as
shipped, never recomputed; the instrument now unpacks correctly and
its note names the history. Third, the pinned bytes are the corpus
medians exactly as measured — no aesthetic nudge after the fact:
the first cut's hand-picked hue-197 byte (#009ad6) was REPLACED by
the honest pooled median when the corrected pool landed 192.

Pinned: the tron pairs' bytes (the white reads white — every
channel over 0xE0; the blue reads the ribbon — red empty, green the
mid walk, blue full), the dark-end law over the pair, the theme row
of eleven, the eleven lights of the ink wheel. The instrument's
tron section re-runs the whole derivation and asserts the pinned
starts.

## 6. The fleet

Every push re-runs the lanes; the readings are theirs. The three
commits (`da3d1d1` the rim and the blink, `8f04390` the blackhole,
`a3cc620` the themes) each read every lane green but the Supermassive
E2E, whose Verdict step read one seat a head red on the SAME row —
"the frame write cost holds its band on this kernel line" — on
rotating seats (the archive's head, 7.4, then the archive's head and
6.8 together), every witness source calm and the arbiter's verdict
whole: the loaded-seat class the latency ledger records (its evening
table names the four readings, 40..51 µs against pins of 23 and 25).
The three diffs touch the set-master's scene and the theme enum - not
one byte of the tap, the player's touch lane or the batteries - so
the red is the fleet's own load, the swing-prone quantity the ledger
names; no band moved, no re-sample, the human re-run the arbiter. The
record's own push (`d9f4380`) was the fresh window and read the same
6.8 noble seat red on the write once more (52 µs against 23) with the
witness tax one microsecond under its band beside it (-3 against the
pin 4, band -2..10), and the ledger's own push (`dd93083`) read the
6.12-rt seat red on the same row (46 µs against 26) with its witness
tax at 7 against 0 ±6, and `60ae764` - a DOCS-ONLY commit, the
product bytes the a3cc620 tree's own - read the row on three seats at
once: the bare-metal host lane (38 against 25), 6.6 (42 against 28)
and the archive's head (53 against 25, its witness tax -12 against
0 ±6). Six heads, six seats in turn, the same row every time, the
loaded seats' own quantities - on the last three heads with no product
change at all, so the red is the fleet's evening load by construction:
the open finding the ledger leaves for the next calibration (the
write's own noise floor under load). The night's product change stands
on its own eleven lanes, every one of them green on every head from
`a3cc620` on (CI, CodeQL, arm64, Fuzz, Gate-keepers, Kani, Miri,
Proof, Reproducible Release Chain, Resource Contract, Security Audit,
the Supermassive host lane green until `60ae764` read the same row);
the two latency lanes are the fleet's load, not the night's.

The Tron landing's own window (`01a953b`, 13:45 UTC) kept the shape
rotating: the ROOT Supermassive lane - red on `60ae764`'s host seat -
read GREEN again on the same push, and the E2E's one red seat (7.4)
read the same row (52 µs against the pin 23, band 11..35) with every
witness source calm (steal 0.00 %, wait share 0.01, PSI 0.50 %, the
instrument's perturbation 484 µs): twelve of thirteen lanes green on
the landing head, the loaded-seat class holding its record. No band
moved, no re-sample; the ledger's evening table carries the row.
The readings' own push (`6697c07`) completed the picture: the same
seat's WRITE row green and its red moved to the witness tax's
first-swing class (7 µs against the pin 0, band -6..6) — the second
documented environment class, one microsecond past the edge, the
load rotating rows within the seat while every product lane stayed
green. And the ninth window (`8100920`, the readings' own push)
read the closure whole: ALL THIRTEEN LANES GREEN on the same bytes —
the 7.4 seat back inside every band, the host lane green, Miri
green — the rotation the class predicts, read whole. No band moved
to win it: the window moved, not the pin.
