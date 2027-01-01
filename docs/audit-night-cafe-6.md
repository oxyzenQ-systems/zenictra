<!--
  SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-cafe-6 audit (2026-12-29)

The owner's ask, as the night received it: verify the night-cafe-5
precision work real — "proof, not a gimmick" — then improve and fix
the set-master floating window: the backdrop reshaped to ONE big
glowing horizontal line at the exact center (the owner's "long-horizon
stars" restated: a simple line curving downward like the planet lit by
the sun and seen from the side, its far left and right ends bowing
down), the border animation rim doubled in pace, and the header's gap
line brought to the scrollable sub-box's boundary the way the footer's
already sat — then the docs synced and CI watched. Every claim below
names what it was checked against.

## 1. The verification — rendered before a line moved

The seat built a scratch render harness (never committed): the REAL
`render_scene` on the owner's own 1920x1200 canvas over the testkit's
shipped estate, dumped to PPM, looked at with the eye and probed
pixel by pixel. Two facts settled before anything was touched:

1. **The night-cafe-5 look is real in source.** A family of thin
   ridges every 46 rows over the 0.42 sky floor renders exactly as
   its pins say. The owner's "the default looks like a circle" is the
   pre-night-cafe-5 binary's nebula (the radial candidate, the pick
   before night-cafe-5): a seat that still sees a circle runs a
   binary older than night-cafe-5. Since this night the pushed source
   paints ONE line; the circle is no longer reachable by any pick.
2. **The header's black band is real.** The header's rule sat 16 px
   above the lit stage — the rule row's own centering leaves a row
   slot's slack (11 px) plus the frame's 5 px seam under the 4 px
   bar — while the footer's floor bar hugs the stage at the 3 px rule
   margin. The before render shows the band under the line; the
   after render shows the mirror.

## 2. ONE line, big, glowing, at the exact center

The night-cafe-5 family retired whole. The owner's review, as the
code carries it: already implemented in night-cafe-5, but still
short — ONE horizontal line, big size, exactly at the center
position, and not just a plain line: a glowing, shining effect;
never too loud or high-contrast, because it could disturb the
setup/tuning. The law, pure and pinned:

- **The exact center.** The line's center is the stage's vertical
  center, `sh / 2`: a whole pixel row on an odd stage (the shipped
  281-row viewport lands the ridge on row 140), the two middle rows
  on an even one — never further than half a pixel.
- **The bow.** 18 px of sag at the far wings (12 at night-cafe-5,
  deepened for one hero line), the parabola flat at the center by
  construction; the wing's ridge lands on a whole pixel row.
- **Big size.** The core is a flat-topped band: 1.0 to
  `HORIZON_CORE_HALF` (3.5) less its 1.25 px anti-alias reach, then
  a raised cosine to nothing — a ~7 px band at the full extent, a
  ~5 px flat top, the furniture bars' 4 px left behind.
- **The glow.** A Gaussian halo, sigma 28 at a 0.45 peak, blended
  under the core (`glow + (1 - glow) * core`) so the weight is
  exactly 1.0 on the line, the halo alone beyond the core, and the
  join carries zero slope both ways — never above its peak, the
  owner's "never too loud". The oklab LUT walks the weight to bytes
  by a near-cubic, so the skirt READS to about thirty rows each side
  (measured on this stage: row 30 reads (1,0,2), row 38 the first
  black) and the stage far from the line is the panel's own black —
  no sky floor.
- **The ink.** The core is the live color's NEW mid twin, 50%
  luminance (the candidates keep the 30% ambient twin):
  `backdrop_ink(variant, color)` resolves the variant's ink from the
  live color alone — the brand purple reads #542A7B; brighter than
  the ambient twin so the glow reads as light beside it, under the
  live color the rim's crest and the cells' plates wear.

Two live findings the pins caught before CI did:

1. **The dither's whisper at the saturated top.** The ordered dither
   (-1/64 on its dark pixels) walks the flat top's full weight one
   LUT entry down — a 4x4 checker of ONE byte in 123. Pinned as what
   it is: the ink itself on the bright-dither pixels, within one
   level everywhere; invisible by the dither's own pinned law.
2. **The label law, narrowed to the law itself.** night-caffeine-4's
   pin ("the label nearest the center reads non-black") was a
   claim about the sky floor, and a ONE-line look has no floor. The
   pin now proves the law: a label's rect is NEVER an exclusion —
   every content label's ink-free band reads the SAME pixel a
   backdrop-only render paints at that spot (two scrolls), and a
   label scrolled onto the line reads the ridge under its own band.

The pins: the center/bow (pure, exact `sh / 2` over odd and even
stages, the symmetric monotone parabola), the core/halo shape
(pure: exactly 1.0 on the flat top, the halo alone and byte-close to
its Gaussian beyond the core, monotone, symmetric, within its peak,
the reach law), the ink (byte-exact twins, every theme between the
ambient twin and the live color), the ridge ALONE on a blank 554x281
stage (the flat top is the ink within the whisper at EVERY column
following the bow, the brightest rows on the ridge, the halo falling
both sides to a breath, the outside untouched) and WORN by the real
frame (the pad column's ridge at the law's row, the header tier and
the footer band byte-black). The backdrop pins split into part three
at the 600-line cap.

## 3. The rim, twice the pace

`RIM_PERIOD_MS` 54 s -> 27 s on the owner's word. The compact crest
(one twelfth of the rim, full live color at its peak) is what makes
the faster walk readable: ~6.5 px per 80 ms tick on the set-master's
frame against the earlier ~3.2, never a strobe. The 360 pin is
constant-driven — it reads `RIM_PERIOD_MS` — and passes on rendered
bytes at the new period (26 frames across the turn, the peak
monotone between samples, one seam crossing, closing where it
began). README, RULES, CREDIBILITY (rows 45 and 56) and INNOVATIONS
follow the constant; the dated audits keep their history.

## 4. The ceiling bar — the footer's law mirrored

The root cause, read from the geometry: the header's rule was a
content-style row-slot label — a 26 px slot with the 4 px bar at its
vertical center — so 16 px of panel black stood between the bar's
bottom and the stage, while the footer's floor bar is a free-painted
rect riding `SHEET_RULE_MARGIN` off the stage. The fix is one law,
two boundary bars: `window_rule_bars` (pure, `RuleBars = [rect; 2]`)
names the CEILING (the header's rule, its rect now the bar itself —
a boundary bar, never a row-slot separator) and the FLOOR (the
footer's line, the paint reading the same rect), each a `RULE_BAR_H`
bar one `SHEET_RULE_MARGIN` OUTSIDE the viewport's own side at the
frame's full content span (the panel less its pads — the width the
floor bar always wore; the content rules keep the content's 533 and
their row slots). The two bars share x, width and height; 3 px of
black stand between a bar and the stage at BOTH ends — the footer's
own law, now the header's. The title keeps its place under the grip
row (the drag handle's law untouched): the air above the line grew
from the title to the bar, a trade the owner may tune later; the ask
— the line exactly at the boundary, no black band under it — holds.

The pins: the rule pins in scene_tests_6 (the content rules keep
their slots and width; the ceiling IS the bar; the mirror's
x/width/height and the margin-to-margin arithmetic), the label-width
pin skips geometry (a rule is never a word to fit), and a NEW
rendered pin proves the header band under the title carries exactly
the ceiling line and pure scrim at scroll zero AND at the ceiling
scroll, both bars inking the same grey at the same columns. The stale
min-height arithmetic comment (a three-row footer that is four) was
corrected to the current constants. RULES and CREDIBILITY (row 59)
carry the law.

## 5. The A/B, measured

The project carries no formal paint benchmark suite and this seat
has no `/dev/kvm` for the proof battery's sway session; so the seat
ran the same scratch bench (release build, 10 s, both trees — the
baseline `f49cbb6` extracted fresh, the head `136c425` — the only
variable the tree):

| metric | before | after |
| --- | --- | --- |
| lit density (lum > 0.02) | 0.184 | 0.188 |
| mean luminance | 0.0768 | 0.0706 |
| luminance entropy | 2.28 bits | 1.63 bits |
| Gini of luminance | 0.830 | 0.888 |
| ms per window frame | 2.258 (443 fps) | 2.157 (464 fps) |
| rim: dirty pixels per tick / per turn | 338.5 / 228,462 (675 ticks) | 350.0 / 118,287 (338 ticks) |
| backdrop stage rebuild (once per key) | 3.5 ms | 4.4 ms |

Read honestly: the picture carries LESS wash (the mean falls 8%) and
is MORE structured (the entropy falls — no dithered sky floor; the
Gini rises — the light concentrates in one line). The per-frame cost
is within the seat's noise band (two head runs read 2.09 and 2.16 ms
against one baseline 2.26 ms — the drag path pays the staged copy
either way). The rim's per-tick dirty count is flat (a crest's
gradient changes its pixels whatever its step), at half the ticks
per turn — the doubled pace costs half per turn and the same per
tick. The one real cost: the stage rebuild gained one `exp()` per
pixel (+25%, 4.4 ms), paid on a resize, a color click or a variant
flip — a handful of times a session, never a frame. Not optimized:
LTS law — the frame path is untouched.

## 6. The gates, as the night closed them

`cargo fmt --check` clean at every commit; `cargo clippy --all-targets`
zero warnings (the cap caught one honest finding: the boundary bars'
return type named `RuleBars`); `cargo test` 498 passed, 0 failed, 9
ignored (495 at night-cafe-5: three new pins — the ink, the
ridge-alone render and the header band — minus the family's two that
retired into the one-line pins). `check-all -q` green inside the
2-minute cap (the audit/deny halves stay CI's on a fresh seat);
`gate-keepers.sh` all sixteen green — the 600-line cap caught the
backdrop pins once (part three is its product). Three commits, each
pushed and verified against `ls-remote` before the next began:
`62c0d72` (the horizon), `36f2298` (the rim pace), `136c425` (the
ceiling bar).

CI, watched on the final head `136c425`: **Final: 13 of 13 lanes green** — CI, Gate-keepers, Fuzz, Kani, Miri,
CodeQL, Security Audit, Resource Contract, Release Chain, and the four live
batteries: Supermassive, Cross-Arch arm64, **Proof (green on the x86 pool at
the first attempt — the lane night-cafe-5 left red on its udev setup step,
healed on this pool)** and Supermassive E2E. The E2E lane rode night-cafe-4's
documented noise class exactly once: on attempt 1 the 6.6 seat's
frame-write-cost band read red — the straced write(2) duration of the
injection lane's touch frame, median 55 us against the 28 us pin (band
16..40), max 114 over 9 records — while every other seat (7.4 mainline, 6.8
LTS, 6.12 RT, the archive head and all three below-the-floor witnesses)
went green on the same attempt; the readings line's other medians sat calm
(press 62 us, release 21 us, wake 91 us, decision 419 us, deliver 4 us). The
lane re-ran on the byte-identical binary and all nine seats went green — the
same shape night-cafe-4 recorded (a single-syscall microsecond median under
strace on a shared cloud VM, the failing seat reshuffling, every seat green
on some attempt). The injection path carries zero diff this night: `ebpf/`
untouched, the prebuilt parity gate green; the diff is the overlay's paint
lane, docs and pins. The two earlier pushes (`62c0d72`, `36f2298`) were
superseded in flight by the next commit — the concurrency cancel; Proof on
the rim commit read red once and green on the final head.

## 7. What this night deliberately did NOT do

No version bump (the owner's lane). No new verb, flag or surface.
The TOML schema untouched. The aurora and nebula candidates stay
implemented and pinned (unreachable by any pick; the circle is
retired as the default, not deleted). The title's place under the
grip row is unchanged (the drag handle's law). No "stars" were added
to the sky — the owner named the style, the ask was "a simple line";
a scattered-star field is a new design the owner has not asked for.
The stage rebuild's `exp()` was not LUT-ed (4.4 ms off the frame
path; over-engineering against the LTS law). The E2E noise and the
beyond-7.4 recalibration stay night-cafe-4's follow-ups.
