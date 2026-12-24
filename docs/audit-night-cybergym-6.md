<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# audit — night-cybergym-6 (2026-12-24)

## The pre-LTS visual estate audit — and the two designs the owner picks from

The owner's ask: a total super-deep audit of the UX/UI estate —
bubble styles, buttons, fonts, themes — aimed at peak masterclass
precision before the LTS close, and two masterclass design options
for the owner to decide between. This record is the audit, the two
finds it forced into the tree, and the two designs, each priced
honestly. Nothing visual was recolored or reshaped on the owner's
behalf: the shipped look is the owner's call, and the record's job
is to make that call easy.

### The method — verify, not believe

A temporary render harness (a local-only test module wired into
the scene's test tree, run, then removed — never committed)
rendered the REAL paint paths — `paint_bubble`, `render_scene`,
`paint_window` — to raw pixel dumps: the seven styles at 96 px, the
six theme pairs on the owner's live style (cut), the whole
set-master window at scroll zero and mid-scroll, the armed
edit-key row, and the refused red-blink phase. Every dump was
audited twice: ground-truth pixel measurement (bounding boxes,
centroids, ink counts, run structures — numbers, not impressions)
and an external vision model read for the perceptual layer, with
every model claim re-checked against the pixels. The model was
wrong exactly where the ground truth said so: it read the scroll
law's viewport fold as a clipping defect (it is the design — the
pinned footer never moves, the content scrolls under it), called
the pointy-top hexagon pointy-left (the bbox proves the tips ride
the vertical axis), and misread the 5x7 `g` as `9` and `Q` as `0`
at label scale — a misread that is itself data (the legibility
observation below).

### The estate, verified

- **The font.** One hand-rolled 5x7 dependency: the lowercase
  table (the UX law — a bubble bound to `b` shows `b`), the
  digits, the marks the window's own words carry (`# [ ] + - : .
  = \ ; ' , / ( ) _`), the arrow glyphs, and the KRYPTON title
  face reshaping the lowercase letters alone. Every character the
  UI vocabulary paints has a glyph — the window renders read
  whole, from the banner to the pills to the entry strip.
- **The seven shapes.** One SDF engine, seven silhouettes. Measured
  at 96 px: every style's silhouette centroid sits at exactly
  (47.5, 47.5) — centered to the half-pixel; the fills are
  pairwise distinct (6032 px hexagon to 8600 px rounded square,
  the inscribed laws holding: the box's half-extent 34 = r/sqrt(2),
  the octagon's inradius 0.924r, the cut's two 45-degree planes at
  their documented depths); the ring rides every shape.
- **The six themes.** Each pair distinct, the default
  byte-identical to the shipped constants (a fresh install paints
  what it always painted).
- **The window chrome.** Pure black scrim, the constant grey rim
  (no theme touches it), the grey grip with its two Q glyphs, the
  fixed frame, the scroll fold, the pinned close/turn-off footer —
  all verified in the live renders, armed and refused states
  included.

### The two finds (the night's real work)

- **The ink pin was blind.** The silhouette test asserted the
  letter's ink identical across shapes, but it counted ink at
  opacity 1.0 while the fixture painted at 0.8 — every ink count
  was zero, and the equality compared 0 == 0. A pin that can never
  fail is a pin that proves nothing; the orion defect below
  survived precisely because this sentinel was dead.
- **The orion clipped its letter.** The star's concave waist
  cannot carry a centered square cell: measured ink loss for the
  letter `a` was 21% at 12 px, 29% at 32, **36% at the default 48
  px**, 40% at 64, 39% at 96 — the letter's outer ink simply never
  painted (the SDF loop skips pixels outside the silhouette), and
  the surviving ink sat lopsided. The fix is a new glyph-fit law:
  `glyph_scale_for` — six shapes keep the box-band law, the orion
  alone rides the star's own inscribed 5x7 cell, sized from the
  same `ORION_P` constant the silhouette itself paints from, so
  the letter and the waist can never drift apart. Verified: the
  whole letter lands at 20/32/48/64/96 px (350 ink px at 96 —
  identical to every other style; the letter smaller, and whole).
  The 12 px floor is named honestly: a 5x7 cell cannot ride any
  12 px star body — no law can buy that; the floor clamps at
  scale 1 and clips, documented. Two new pins hold the law: the
  repaired silhouette test (now naming the alpha repair in its
  own comment) and the whole-letter test across the 20/32/48 band.

### The observations handed to the design decision

None of these were changed unilaterally — each is the owner's
call, priced in the two options below:

- **neon-purple's end reads silver.** The default pair
  (#a855f7 to #808080) walks into a light grey — the white letter
  ink over it is the lowest contrast of the six themes. It is also
  the shipped brand pair, byte-identical by law; recoloring it is
  a brand decision, not a bug fix.
- **laser-nanoseconds' end could land darker** — the green holds
  too bright at the bottom for the "dark housing" the theme
  names.
- **spaceship vs mariana** is the one at-a-glance confusion pair
  (both dark-blue-to-black; the tops differ, the bottoms do not).
- **Single-letter bubbles sit optically low** — x-height letters
  carry two empty rows in the 7-row cell, so the ink mass rides
  below the bubble's center (words keep their shared baseline; a
  lone letter reads low).
- **5x7 legibility at small scale** — `g` reads as `9` and `Q`
  as `0` at label sizes (the vision model misread exactly those).
- **The box-band law's margin** — above 48 px the box and hexagon
  can clip up to ~3% of the letter's ink at 64/96 px (sub-visible;
  the shape-aware inscribed-cell law for ALL shapes retires it).

### The two masterclass designs — the owner picks one

Both options keep every law that cannot move: the pure black
window, the constant grey rim, the lowercase UX law, zero
dependencies (hand-rolled tables only), the 50-key domain, the
whole interaction estate (the 3-second confirm, the red blink,
the only-button law, the height-only resize, the scroll law).

**Option A — KRYPTON DEEP (refine the estate in place).**
The same soul, every edge raised to masterclass precision. What it
is: (1) the dark-end theme law — every gradient pair ends at
true dark (never lighter than ~25% luminance), so the letter ink
always rides contrast; neon-purple keeps its #a855f7 start but
ends in a deep slate that holds the brand hue, and
laser-nanoseconds' end goes to the dark housing its name promises;
(2) the confusion pair resolved — spaceship's start brightens to
a steel that cannot read as mariana's trench; (3) the
shape-aware inscribed-cell glyph law for ALL seven shapes (the
audit's orion law, generalized — no ink ever clipped at any size
in the 20..96 band); (4) optical centering for single-letter
bubbles — x-height letters nudge up half a row so the ink mass
sits centered (words keep the shared baseline); (5) two glyph
repairs in the classic tables: a descender tail for `g`, a tail
break for the KRYPTON `Q` (disambiguated from `0`). The risk:
lowest — no protocol, no config, no interaction change; muscle
memory untouched; the default theme still reads as the estate
always has, only deeper. The price: one focused night, pure
paint + table changes, the pin battery extended to the new laws.

**Option B — OBSIDIAN BLADE (the one-look jump).**
One designed voice instead of a 7x6 combination matrix. What it
is: (1) THE bubble — the cut-corner squareCyber45deg (the owner's
own pick today) becomes the estate's single silhouette; the style
list retires into the legacy lane (still parsed, never offered);
(2) a new 6x9 "blade" glyph table — wider cells, true descenders,
a `Q` and `g` that cannot misread — rendered at label scale 3 in
the window (a full 33% taller labels than today's effective 14
px), the bubble keys at the inscribed law; (3) the palette
discipline — one accent per theme, the dark-end law, and
chromatic state signals ONLY (green = selected, white = carry,
red = refusal); (4) the press feedback tuned down to a 2 px sink +
8% luminance lift (today's 25% white lerp flattens the gradient
under press; the subtler lift keeps the pair readable while
pressed); (5) the window chrome gains a 1 px accent hairline
inside the grey rim — the blade line — theme-colored, the one
place the theme touches the window. The risk: real — every
pinned pixel in the proof battery moves, the label metrics
change, and the estate's look changes with it. The price: two to
three nights (the font tables, the paint laws, the proof
battery's pixel re-pins), plus the owner's eye on the first
render before the battery freezes again.

**The recommendation, honestly given:** Option A. It buys the
audit's whole findings list at a tenth of the risk, and nothing
it changes can break a habit. Option B is the masterclass jump —
take it if the estate's look should become ONE voice before the
LTS freezes; the audit's measurements say the engine (SDF,
tables, paint paths) is ready to carry it whenever the owner
says the word.

### Verification (what is proven, and by what)

- **Unit lane:** 305 tests green — the repaired silhouette pin
  (its alpha law fixed, its old name retired with the truth in
  the comment) and the new whole-letter band pin included.
- **Local gates:** `build.sh check-all -q`, `gate-keepers.sh`,
  fmt, clippy -D warnings — all green; the language gate caught
  one non-ASCII slip in this record's own comment (fixed; the
  gate works).
- **The render audit:** the harness was temporary by design —
  its findings are the tables above, re-producible any night the
  same way (wire a test module, dump pixels, measure). The live
  compositor run remains the owner's final eye (`zenictra on`,
  cycle the styles and themes through the window).
- **The two options:** text only, this record — no code, no
  config, nothing to verify beyond their prices being honest.

### The pick lands — KRYPTON DEEP (the same night)

The owner read the two designs and chose Option A ("gas opsi A").
All five moves landed as micro-commits, one lane each, pure paint
and table changes exactly as priced:

- **The theme-pair law.** The dark-end law is pinned law now:
  every gradient pair ends at true dark — never lighter than 25%
  HSL lightness, and the white letter ink rides at least the
  WCAG AA body-text bar over that end (both floors carried by
  the settings tests). neon-purple keeps its #a855f7 start and
  walks into the KRYPTON DEEP slate #281838 (hue 270 against
  the start's 270.7 — the brand held at true dark; 16.4:1 where
  the retired silver rode 3.95:1). laser-nanoseconds walks into
  #04120a, the dark housing its name always promised.
  spaceship's start brightens to the steel #8fa9c9 — 46
  lightness points over mariana's trench, the confusion pair
  resolved (pinned at a 25-point floor). The identity law held:
  DEFAULT_GRADIENT_END, the example config, the store's mirror,
  the testkit's look, and the README all carry the one pair (and
  the README's stale zen.toml spelling rode the same paragraph —
  the one-file law's own name).
- **The inscribed cell is every shape's law.** The box-band law
  retired. Each of the seven branches sizes from the same named
  constants its own SDF paints from (HEX_SIN_60,
  ROUNDED_HALF/CORNER, OCT_INRADIUS, CUT_HALF/TL/BR — the
  ORION_P precedent, now the estate's discipline). The band pin
  runs to the ceiling (20/32/48/64/96, every shape, the whole
  letter exact), and the new corner-inker pin rides b, d, p, q —
  the four corners of the cell — whole on every shape at 48 and
  96 (the retired law clipped b and k's stem tips on the cut's
  deep plane at the default size, and 'a' itself on the box and
  hexagon above 48).
- **The optical centering.** A lone x-height letter's glyph box
  lifts half a row — the glyph's own table decides (rows 0-1
  blank, the x-height signature). Words keep the shared baseline
  (the lift lives in paint_bubble alone), and the marks keep
  their seats (the minus at the center row, the underscore at
  the baseline). The pin reads the ink's own top row against
  the table's first inked row: 'a' at the lifted seat, 'b' and
  '-' dead on the geometric one.
- **The two glyph repairs.** The g rides the wide left
  under-swing the y's own bottom wears (the descender family's
  language; 9's tail stays the thin diagonal — pinned: the hook
  3+ px against 9's 2, the bottoms differing). The Q's tail
  BREAKS the ring — a 2-px stroke through a 2-px notch at the
  bottom-right corner (pinned: a both-ways 2+ px delta from the
  O, the right rim open below the tail, the 0 and O keeping
  their rims whole). The KRYPTON g follows the subset law, the
  four-wide hook chamfered at its far end.
- **The verification, the audit's own method.** The render
  harness re-wired (temporary, never committed): the real paint
  paths dumped to pixels, measured as ground truth, and read by
  the vision model with its claims re-checked against the
  pixels. Ground truth: the g paints its 17 cells x scale^2
  whole on the circle at 48 and the cut at 96; the Q its 18
  cells whole on the cut at 96; the x-height 'a' lifted exactly
  the half row (the ink top 4 px high at the 96-px cut, k=8);
  every theme's bottom fill walks to its dark end (18-60
  eight-bit luminance against 94-156 tops). The model's read:
  the grip's two Qs read as Q — not 0 (the audit's own misread,
  dead); "Copyright (c) 2026 rezky_nightky (oxyzenQ)" reads
  exactly, and the model itself names the difference ("the
  lowercase g has a rounded bowl with a descender hook, while a
  9 would be a full closed loop"); all six bottoms read dark;
  neon-purple reads "deep purple" (the brand hue held); the
  steel spaceship no longer reads as mariana — the read's
  closest pair is now the cyan/navy blue family (z-cyber-blade
  against mariana: 50% against 21% lightness, saturated cyan
  against muted navy — distinguishable at a glance, not the
  retired same-walk confusion).
- **The honest boundaries.** The live compositor run remains the
  owner's final eye (`zenictra on`, cycle the themes through
  the window): the harness renders the paint paths pixel-true,
  but the owner's real seat is the last word on a look. 311
  tests green (305 at the audit, plus the dark-end law, the
  steel gap, the corner-inkers, the half-row lift, and the two
  glyph pins); check-all green (audit, deny, the graph shape);
  gate-keepers green; the Kani lane carries the same domain
  laws it always did (no glyph bit is pinned there).
