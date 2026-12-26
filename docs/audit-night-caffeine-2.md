<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-caffeine-2 audit (2026-12-27)

The owner's task, as the night received it: verify night-cybercryo-22
complete or name it a gimmick (skip if at peak, no over-engineering),
then the rated-7/10 follow-through — the font rendering still not
peak masterclass ("reference dari monaspace krypton"), the set-master
buttons redesigned away from the rounded pill, the header band and
the copyright retired, the version footer dynamic with the commit id,
and the border lines given breathing margins. Every number below was
printed by a script, a test, or a pixel measurement on a render that
was actually looked at.

## 1. The verification: real, not a gimmick — but not peak

`./scripts/build.sh check-all -q` ran green at the round's start
(423 passed / 0 failed / 7 ignored) and at every commit after;
`bash scripts/gate-keepers.sh` passed all sixteen sections. The
twin's pixels RENDERED (the preview lane), its pins held, its
derivation was pure — the rendering was real. But the audit found a
defect under the craft and a ceiling over it, and the owner's 7/10
was the correct number:

- **The hole-punch defect (real, fixed).** The twin's blit
  OVERWROTE the fill it rode: a boundary pixel stored its own
  half-alpha and threw the destination away, so every soft edge was
  also a soft HOLE — the compositor showed the desktop through the
  letter's rim. The "kotak kotak" the owner read as blocks was
  partly ink and partly the world behind it.
- **The quantization ceiling (real, replaced).** The coverage law
  paid five rungs on a doubled grid; at the body scale the rungs
  read as lumpy gray, and the odd scales shrank the glyph a half
  step.

## 2. What landed, in six pushes

### The krypton coverage law (c2f8007, the mask law landed with the
CI watch inside the round — the sixth push and the re-run lanes
carry it)

The glyph is drawn as STROKES, the way the face was cut: a disk of
radius 0.5 at every ink cell's center, a capsule of radius 0.5
between every 4-adjacent pair (the stems: their sides land exactly
on the source grid, sharp at every scale), a 0.35 capsule between
every diagonal pair (the bridges: the o's shoulder, the slash's
slope — one continuous hairline). Every device pixel pays
`clamp(0.5 - d*scale, 0, 1)` over the exact signed distance to that
union, sampled once per glyph on a quarter-cell grid and cached,
blitted SRC-OVER (the compositor's own arithmetic — a soft edge
never punches a hole again).

One law for every scale: the aligned strokes render pixel-exact at
every scale (an edge on the source grid always lands on a device
boundary), the arcs and bridges pay continuous fractions, the ink
never leaves the classic cell, and a scale-1 pixel answers the
classic bit's saturation. The scale-1 floor, the parity law, the
half-step shrink and the five rungs all died. A smoothstep contrast
curve was A/B'd against the linear band on the rendered sheets and
retired: it steepened the fringe at 32-48 px but read as closing
the small o's counter at 20 px — the linear band is the honest law,
and the render's own vision read said so.

The audit's own honest detours, stated: a center-distance band was
built first and found to render the classic bitmap byte-for-byte at
every integer scale (grid-aligned edges never land a center inside
the band); an exact area-coverage law was built next and found to
do the same (an integer-scaled pixel square never straddles a
grid-aligned edge). Both were replaced by the capsule model — the
strokes ARE the smoothing.

### The crystal-cut cell (33f4c3d)

The rounded pill retired. Every set-master cell wears the face's
own cut vocabulary: a chamfered octagon (a 45-degree corner cut
sized to read — a third of the row's height; the first draft's
7 px cut invisibly and the rendered sheet said so), the theme
gradient for the plate, and a one-pixel machined bevel — the top
edge lifts 0.58 toward white (tuned against the sheet until it read
as a lip, not gloss), the bottom seats 0.45 toward black. The blink
and dim laws paint their own flat fills inside the same silhouette.
The window's furniture (rim, scrim, rules, floor) keeps the owner's
rounding law; the cells alone wear the cut. Pinned byte-exact on
the close cell, three tuning iterations looked at.

### The header band and the copyright retired (269dd2a)

The grey grip band is deleted whole — the drag strip paints
nothing, the panel's pure black scrim IS the header's face (the
owner: "ganti ke background black biar konsisten sama parentnya").
The handle lives on in the hit-test. The copyright row is retired;
the banner narrows to the grip, the title, the rule;
SHEET_HEADER_ROWS walks 4 -> 3 and every content row rises 31 px.

### The dynamic version footer (4f000bc)

The footer's pinned labels grow to two: `v{package} ({commit})` —
the package's version and the build's own commit hash (build.rs's
GIT_HASH, the same constant the sig lanes read) — and the author's
line, `by rezky_nightky (oxyzenQ)`. Nothing hand-stale: a version
bump moves the pair with the package, every commit moves the hash.
The version itself was NOT bumped (the owner's call alone).

### The rule-margin law (36b0b4a)

`SHEET_RULE_MARGIN = 3` — the owner asked for 2.5, the device grid
is integer, a breathing law rounds UP. Every content rule carries
it above and below; the header's rule carries it into the
viewport's top; the floor bar rides it into the footer gap
(widened 10 -> 14). Measured on the final render by direct pixel
walk: a row scrolled to the floor is cut 3 px above the bar (0 px
before), the close row sits 7 px below the bar's bottom edge, the
in-content rules breathe GAP + 3 on each side.

### The docs (this commit)

README, INNOVATIONS, GLOSSARY, the docs index, the changelog, and
this audit — the smooth twin's claims replaced by the krypton law's,
the header/copyright/footer/margin laws recorded.

## 3. What was verified

- `./scripts/build.sh check-all -q` — exit 0 at every commit: fmt
  clean, clippy `--all-targets -- -D warnings` clean, `cargo test
  --locked --bin zenictra` 428 passed / 0 failed / 7 ignored at the
  round's end.
- `bash scripts/gate-keepers.sh` — all sixteen sections passed.
- The miri pure-core leg's filter learned the field tests' new seat
  (`overlay::font::field_tests`) — the workflow's own lockstep law.
- The A/B benchmark (the render bench, 10 s of whole-scene repaints
  at 1920x1200): **before 1.54 ms/frame (~648 fps ceiling, 113
  distinct colors); after 1.53 ms/frame (~653 fps ceiling, 346
  distinct colors)** — the visual law lands at the twin's own cost.
  The road there is the audit's own honesty: the first draft walked
  the field per pixel per frame (2.83 ms), the ink-bounds skip
  bought it to 2.43 ms — and the supermassive lanes' write-cost
  pins caught the moved floor on their guest seats (41-58 us against
  the 23-28 us pins, two arbiter re-runs read the same move while
  the calm-day bare-metal seats held green). The answer is the MASK
  law: the ink law pre-rendered once per (glyph, scale) into a byte
  mask, the blit a lookup and a blend — the field walk paid at the
  first paint and never again, the render cost back at the twin's
  baseline, the write-cost pins holding without a single re-bake.
  The distinct-color count is the AA's continuous grays — the visual
  metric the bench carries.
- The contact sheets rendered and LOOKED at, each iteration: the
  whole-estate preview (the window, the bubbles, the console) and
  the 9/g/q/o/e/s// sheet at 20/32/48 px. The vision reads, quoted
  honestly: the AA is real ("soft gray gradient pixels along
  edges, not hard stair-stepped 8-bit blocks", "no dark fringing —
  the src-over blending appears clean"), the small text fully
  legible, 48 px sharp, 20 px the honest limit (the counters
  tighten — a 5x7 face's own resolution, stated, not hidden). The
  buttons read chamfered and machined after three tunings. The
  header band verified gone, the footer verified reading
  `v1.1.0-alpha.1 (hash) by rezky_nightky (oxyzenQ)`. The margins
  verified by direct pixel measurement where the vision read was
  unsure (the floor bar at y=450-453, 3 px above, 7 px below).
- The proof battery's fixed pixels (pr_edit) moved with the rows —
  twice (the header retirement, the margin law) — the unit pin and
  the script updated together, the b2eaa1a lesson's own discipline.

## 4. What was NOT verified here, stated

- **The compositor lanes** (Proof, E2E, Resource-Contract): no
  display server or uinput in this sandbox — CI's verdict, watched
  to green on the final push (Proof, Resource-Contract, Cross-Arch,
  Reproducible: success).
- **The Kani lane locally**: Kani is not installed; its CI lane ran
  green on the final push.
- **The Miri lane's full verdict**: the fleet wall. The pure core
  leg — the seat carrying the round's own new field tests —
  finished GREEN on the final push (111 tests running, one family
  102 passed / 0 failed / 9 ignored at 1241 s); the other three
  legs died at the workflow's 24-minute wall on the loaded fleet,
  every family that completed passing with zero failures (the
  early-pins leg's first family: 16 passed / 0 failed at 1869 s).
  The same all-walled shape stands on the two commits before this
  round's — the wall is the fleet's loaded day, not the payload;
  the workflow's own comment names the remedy's owner: "If 24 still
  kills a leg, the next measured bump is the owner's call." The
  bump is left to the owner, stated here.
- **The 20 px small end**: the counters tighten there — the 5x7
  source's own resolution under any honest AA. A tighter face (more
  cells per glyph) is a SOURCE-table change, the owner's call, not
  a rendering one.

## 5. Residuals, reported and not cut

- The brand word at large scales keeps the staircase's pitch (a
  45-degree slope renders as smooth scallops, not a straight line):
  the capsule model smooths the corners, the slope between them is
  the 5x7 grid's own. Stated, not hidden.
- The mask cache is keyed by (glyph rows, scale) and lives for the
  process; a future lane that paints thousands of DISTINCT
  (glyph, scale) pairs per frame (none exists) would want a budget
  line of its own — the first frame of a new pair pays one field
  walk of its own ink extent.

## 6. Limits, stated

The round moved one face's rendering law, one button silhouette,
two header/footer laws, one margin law, and their docs — no
version, no tag, no key, no config field, no source-table byte.
The CI watch's final state on the closing push: twelve of thirteen
lanes green, the Miri wall's residue named above with its owner.
The write-cost pins were never widened — the mask law moved the
code back inside their bands instead.
