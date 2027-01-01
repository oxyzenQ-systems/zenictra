<!--
  SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-cafe-7 audit (2026-12-29)

The owner's asks, as the night received them, on the set-master
floating window: (1) the backdrop — the long-horizon stars read
"ugly, a weird collision with the grey border line"; something else
besides the long-horizon stars and the orion, "simple but peak,
masterclass, a rare world", and "give me two options, I pick one of
them"; (2) the rim — "still too slow, it needs 2x the speed, and a
long body, because it reads short and very slow now"; (3) the grey
gap lines — "the new upgrade for the grey gap line must be a
dynamic ambient color, not a hardcoded grey: it follows the theme
like the border and the other set-master controls". Every claim
below names what it was checked against.

## 1. The verification — rendered before a line moved

The same scratch harness as the night before (the REAL
`render_scene` on the owner's 1920x1200 canvas over the testkit's
shipped estate, dumped to PPM and looked at with the eye, never
committed) rendered the night-cafe-6 head `7582c47` first. Three
facts settled before anything was touched:

1. **The collision is real.** The horizon's core and halo cross the
   content's separators at the viewport's middle rows: a lit band
   over grey bars, exactly the owner's "weird collision with the
   grey border line". The grey itself is night-cybergym-3's law in
   source — one hardcoded `#808080` constant painted every rule
   bar, the two boundary bars, the scroll thumb and the resize
   handle whatever the theme.
2. **The rim reads short and slow by arithmetic.** 27 s a turn at
   80 ms a tick is 338 ticks; a compact crest of one twenty-fourth
   of the ~2184 px perimeter each way is a ~182 px body walking
   ~6.5 px a tick — a short light at half the pace.
3. **A lit stage boxes the cells (the live finding).** Rendering the
   AuroraVault candidate on the real frame — nothing else changed —
   shows every cell's exclusion rect as a black box around its plate
   (the chamfer's corners and band stand out as black on the lit
   stage). The exclusion law is right (the crystal plates' pins were
   cut over a black scrim and the ink must not move under them), so
   the constraint falls on the candidate: a backdrop that is black
   where the machinery stands has nothing to box and nothing to
   collide with. A field of POINTS on a black stage is that shape.

## 2. The rim — twice the pace and a long body

`RIM_PERIOD_MS` 27 s -> 13.5 s and `RIM_CREST_HALF` a twenty-fourth
-> a twelfth of the perimeter, on the owner's word. The crest now
spans a QUARTER of the rim (a ~546 px banner on the set-master's
frame — one whole edge lit at a time), its peak sliding ~13 px per
80 ms tick, the readable walk the compact crest bought at half the
pace; the half-turn wash stays retired by the same arithmetic (a
quarter turn still rests in the pure ink). The 360 pin is
constant-driven and green at the new constants; the crest-shape pin
holds (the half-light at the span's midpoint, nothing at its edge).
Four frames across the turn, rendered: the long crest on the top,
the right, the bottom and the left edge (`660634a`). README, RULES,
CREDIBILITY (rows 45 and 56) and INNOVATIONS follow the constants.

## 3. The furniture — ambient, the grey retired

One resolution in the window painter: `ambient_ink(style.gradient_
start)` — the SAME ink the rim rests in — for every rule bar, the
two boundary bars, the scroll thumb and the resize handle; the
hardcoded grey constant is gone from the product whole. The pins
that proved the old grey absent read a test-only `RETIRED_GREY`
negative control now; a NEW furniture pin proves the law
byte-exact under the brand purple, the steel start and a white (a
grey breath at 0x4C, never the retired 0x80), the thumb and the
handle read, and the retired grey counted to zero over the whole
panel under both non-grey colors; the floor-bar, thumb, ceiling-band
and rim pins read the ambient ink. RULES and CREDIBILITY (rows 59
and 60) carry it (`3502a51`).

## 4. The backdrop — two candidates, the owner's pick: the still sky

Two candidates were built as one family: a pure hash of each
stage-local pixel's place (a splitmix64 finalizer over the packed
coordinates — no lattice, deterministic for the process's life and
across runs, still under a resize: the field extends, it never
reshuffles), the void exactly zero by the law, no dither (a star
field carries no gradient to de-band), the labels riding the light
and the cells' rects alone yielding, the stage never leaving the
viewport's band, staged once per key like every variant.

- **Option A, the still sky**: the even field, one star per
  `SKY_DEN` pixels.
- **Option B, the settling dust**: the same stars, their density
  rising from the sky's at the ceiling to `DUST_FLOOR`-fold at the
  floor, by the square of the depth — a gradient made of points.

The owner picked A from the two rendered sheets (the real frame at
1x, each candidate, plus the stage alone); B stays implemented and
pinned, one word away (`693be48`).

The law, pure and pinned:

- **Presence and magnitude are independent draws.** The presence
  test reads the hash's low bits against the denominator (under
  4096); the magnitude reads the TOP twenty bits.
- **The luminosity law.** A star's magnitude is the SQUARE of its
  draw in `SKY_MAG_FLOOR`..=1.0 of the ink — a few bright pinpricks,
  many faint specks; the pin counts under a sixth above 0.9 of the
  ink and more than a third under half the draw.
- **The ink is the live color's mid twin** (50%, the horizon core's
  own twin; the helper is `mid_ink` since this night): a full star
  reads as a clear pinprick above the ambient, a faint one sinks to
  it. Every theme follows its own color (rendered under the brand
  purple and the steel start).
- **The density.** One star per 1250 px — ~110 on the shipped
  554x281 stage. The densities 2500, 1700 and 1250 were rendered at
  1x on the real frame and compared with the eye: 2500 read empty
  (59 stars, the faint ones under sight), 1250 reads as a sky and
  never as noise.

Live findings the pins and the eye caught before CI did:

1. **Every star at the floor.** The first cut read the magnitude
   through a second shift that left twelve bits of a value already
   shifted past its top: every star landed on the floor's own value,
   and the spread pin caught it. The read is the top twenty bits,
   once.
2. **The void is the painter's opaque black, and an exclusion is
   never written.** The stage is copied WHOLE over the frame (the
   span copy of night-cafe-2), so the void is `premultiplied(BLACK,
   1.0)`, never a zero word; a machinery rect keeps the frame's
   own bytes. The stage pin proves the first and the second with a
   sentinel-backed buffer: the exclusion survives whole.
3. **A seven-F mask.** The window pin's lit filter masked
   `0xFF_FFFF_F` (seven digits — the alpha byte's low nibble rode
   the mask) and counted the opaque void as lit: 143,576 of 155,674
   pixels. Six digits, and the count read 57.
4. **The first cut read faint.** The ambient ink (30%) at an even
   magnitude draw over 2500 px: half the field sank under the eye at
   1x. The mid twin, the square law and the 1250 density are the
   retune, judged on the rendered frame, not on the numbers.
5. **The label pin would have passed vacuous.** night-cafe-6's label
   law compared every band label's ink-free bottom row with a
   backdrop-only render at two scrolls and proved the light IS
   there by a label scrolled onto the line. Under a field of one
   star per 2500 px the two scrolls carried no star under any
   label: the equality held between two blacks. The pin sweeps a
   fixed twelve-scroll ladder now and asserts the lit probes (the
   strength claim fitted to both pick families); the horizon's own
   ridge claim rides with it whenever that pick returns.
6. **The pins went variant-explicit.** The horizon's window pin
   assumed the active pick was the horizon; its law is proven on
   its own solo stage at the window's seat now (the very stage the
   frame copies its spans from), a new generic pin proves the frame
   wears the ACTIVE pick byte for byte in the viewport's pads and
   never leaves the band, and the star fields' pin counts the lit
   stars at the real seat against the cells' rects (counted from the
   rects, never searched). A one-word flip back to the horizon — or
   forward to the dust — is proven too.

The files: the pure fields (the horizon's block and the two star
laws) live in `window_fields.rs` (the 600-line cap split the
painter), the backdrop pins split into part four (the cap again;
the frame pin moved to part three when part two crossed it).

## 5. The A/B, measured

The same scratch bench on both trees (release build, 10 s of window
frames each, the only variable the tree): the baseline `3502a51`
(the horizon active, the rim and the furniture already in) against
the head `693be48` (the still sky). The frame's stats read the
panel with a 24 px margin.

| metric | before (horizon) | after (still sky) |
| --- | --- | --- |
| lit density (lum > 0.02) | 0.175 | 0.127 |
| mean luminance | 0.0584 | 0.0550 |
| luminance entropy | 1.52 bits | 1.04 bits |
| Gini of luminance | 0.903 | 0.916 |
| ms per window frame | 1.567 (6381 fps) | 1.600 (6249 fps) |
| rim: dirty pixels per tick / per turn | 686 / 115,248 (168 ticks) | the same |
| backdrop stage rebuild (once per key) | 3.88 ms | 0.80 ms |

Read honestly: the picture carries LESS wash (the mean falls 6%)
and is MORE concentrated (the entropy falls with the line's halo
gone; the Gini rises — the light sits in the text, the plates and
a few stars). The per-frame cost is within the seat's noise band
(1.57 against 1.60 ms; the frame lane is the same span copy either
way). The rim's numbers are the same in both trees because the rim
commit precedes the baseline — and they answer the owner's "slow
and short" by arithmetic: the quarter crest doubles the dirty pixels
per tick (cafe-6's 350 -> 686) and halves the ticks per turn (338
-> 168), so a turn costs the same and the light walks twice as
fast. The one real change is the stage rebuild: 4.9x cheaper (no
`exp()` per pixel, no dither) — paid on a resize, a color click or
a variant flip, never a frame.

## 6. The gates, as the night closed them

`cargo fmt --check` clean at every commit; `cargo clippy
--all-targets` zero warnings (the cap caught five honest findings on
the star pins: a hex literal's digit grouping, a manual
`is_multiple_of`, two manual range checks, a complex tuple type named
`StarLaw`); `cargo test` 504 passed, 0 failed, 9 ignored (498 at
the rim commit, 499 at the furniture: the five new pins — four for
the star fields, the frame's active-pick pin — the horizon's window
pin renamed into its solo-stage pin). `check-all -q` green inside
the 2-minute cap; `gate-keepers.sh` all sixteen green — the 600-line
cap caught the painter (the fields split) and part two of the pins
(the frame pin's move). Three commits, each pushed and verified
against `ls-remote` before the next began: `660634a` (the rim),
`3502a51` (the furniture), `693be48` (the still sky).

## 7. CI, watched

On the code head `693be48`: **12 of 13 lanes green** — CI, Gate-keepers,
Fuzz, Kani, Miri, CodeQL, Security Audit, Resource Contract, Release
Chain, Cross-Arch arm64, Supermassive and Proof. Proof lost its
`uaccess` step twice (the runner's own udev not tagging the uinput
node — the step night-cafe-5 named, byte-identical to its green
runs, the battery's probes never reached) and healed on attempt 3.
The one red is Supermassive E2E, and one probe on one seat: the 6.8
LTS seat's frame-write-cost microsecond median — 44, 38 and 64 us on
three attempts against the 23 us pin (band 13..33) — while every
other probe on that seat and every other seat went green on EACH
attempt (the 7.4 mainline, the 6.12 RT and the archive-head
batteries, the 6.6 floor seat, the 6.1 and 5.15 below-the-floor
witnesses, the 5.4 refusal). The same seat read 51 us on
the furniture head's run hours earlier: today the noise sits on one
seat instead of reshuffling. The injection path carries zero diff
(the night's twenty changed files are the overlay paint lane, pins
and docs; `ebpf/`, the E2E scripts and the workflows untouched) —
night-cafe-4's documented noise class, a straced write(2) median on
a shared cloud VM. The record head's own CI is watched after this
commit; the pin's recalibration stays the owner's word (the engine
names the drift, it never widens its own band).

## 8. What this night deliberately did NOT do

No version bump (the owner's lane). No new verb, flag or surface.
The TOML schema untouched. The horizon, the settling dust and the
two washes stay implemented and pinned, unreachable by any pick
except the one word that names them. No twinkle and no drift: a
star field that moved would rebuild the stage every frame — the
whole staged lane exists so the frame pays the copy alone. No
diffraction cross on the brightest stars (considered at the eye: a
one-pixel point is the whole star; a five-pixel plus reads as a
smudge at 1x). The E2E write-cost noise and the beyond-7.4
recalibration stay night-cafe-4's follow-ups; the Proof lane's udev
half (the runner's own udev tagging the uinput node) is the lane
night-cafe-5 named — a runner's race, re-run when it loses.
