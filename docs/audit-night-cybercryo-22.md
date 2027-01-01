<!--
  SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-cybercryo-22 audit (2026-12-26)

The owner's ask, as the night received it: verify the precision law
complete or name it a gimmick (skip if at peak), then the face —
"oQs font dimprove untuk rendering/style fontnya soalnya masih
susah dibaca kalo fontnya sizenya kecil... 8bit hard... kalo ada
word yang melengkung oh itu susah banget dibaca contoh huruf 9 dan
g susah dibedakan, jadi apakah bisa dibuat smooth tanpa ada kotak
kotak renderingnya? apakah itu kena limitasi?" — and if not a
limitation, make it peak masterclass rare. Every number below was
printed by a script, a test, or an image that was actually looked
at; what this sandbox could not carry is named with its owner.

## 1. The precision law — verified, not re-cut

`scripts/gates/check-loc.sh` re-ran at the round's start and again
at its end (after the round's own work had pushed font_tests past
the cap and the law caught it — the smooth pins moved whole into
their own seat): 150 tracked `.rs` files, zero over. Nothing in the
law needed a change; it was left at peak.

## 2. The honest answer: not a limitation

The scene's buffer is premultiplied ARGB8888 — per-pixel alpha is
already written all over the estate (the birth's fades, the motion
halos, the refused field's blip). The compositor blends it. The
blockiness was never a rendering ceiling; it was the 5x7 grid's own
generation law. So the owner's question — "apakah itu kena
limitasi?" — is answered no, and the smooth rendering is real: a
derived 2x twin, not a filter.

The design, and why it is the masterclass shape:

- **The source tables stand byte-identical.** The 5x7 face is the
  law's anchor: `scripts/proof/audit_keys.py` (the key-domain
  agreement), the fuzz include law and the whole font pin family
  keep reading the same bytes. The twin is DERIVED — a pure
  transformation, pinned, never hand-tuned: a new glyph in the
  source table breeds its own twin with no second craft.
- **No removal, bridges only.** Every source set bit upsamples to a
  full 2x2 block the twin keeps (the line law holds whole); a
  source diagonal pair — two set pixels sharing only a corner —
  gains the two derived pixels that bridge its notch, so the
  curves that read as dotted staircases (the o's shoulders, the
  parens, the slash, the z's diagonal) read as one continuous
  stroke. Nothing else is added; the pin walks the whole glyph
  domain proving both directions.
- **The coverage ink law.** A set derived pixel paints at `(set
  orthogonal neighbors + 1) / 5`: interior 1.0, a straight edge
  0.8, a rounded corner 0.6, a stroke end 0.4 (the rungs defined;
  the upsample's 2x2 blocks never land a pixel alone, so no real
  glyph reaches the bottom two). The boundary pixels blend with
  whatever they paint over — the bubble's fill, the panel's black
  scrim, the box's gradient — the premultiplied src-over law doing
  the anti-aliasing honestly.
- **Box-compatible.** The twin renders at half the classic scale,
  centered in the same cell the caller already measured: no cell
  metric, no row height, no word pitch, no key domain, no input
  region moves. Even scales render the twin at the exact classic
  footprint; odd scales center it half a step smaller.
- **The hierarchy never collapses.** Words ride the twin at every
  EVEN scale (the body rows at scale 2 — the sizes the owner
  named); the odd title tier (3) keeps the source face, because the
  twin's half-step at 3 equals the body's and a word's pitch has no
  room for a round-up. Lone glyphs — the bubble letter, the brand
  word, the console strip — carry margins for the odd scales and
  ride the twin from scale 2 up. The scale-1 floor (a 12 px
  bubble's inscribed cell) keeps the classic face where the twin
  cannot fit.

## 3. What landed

- `font::smooth_rows` / `font::smooth_glyph` / `font::smooth_coverage`
  / `SMOOTH_MIN_SCALE` (the derivation and the ink law, pure), and
  `paint_glyph_smooth` / `paint_word_smooth` (the box-compatible
  blit).
- The four render seats ride the twin: the window's words and
  labels (paint_word, paint_word_box_clipped — every label, input
  field, debug row, session pill, canvas pill), the bubble letter
  (the arrows' chevrons included), the brand word, the console's
  oQs strip.
- The pins: the derivation laws over the whole glyph domain (no
  removal, no invention, the domain agreement), the o's bridges and
  the wall's air, the 9-vs-g pair re-measured on the twin (the 9's
  straight rim lands whole; the g's sweep reaches left), the
  coverage values, and the whole-letter / lift / console-face laws
  restated per seat against the twin's own arithmetic
  (`smooth_full_ink`, `smooth_top_row` in the testkit).

## 4. What was verified

- `./scripts/build.sh check-all -q` — exit 0 warm: fmt clean,
  clippy `--all-targets -- -D warnings` clean, `cargo test --locked
  --bin zenictra` 421 passed / 0 failed / 7 ignored.
- `bash scripts/gate-keepers.sh` — all sixteen sections passed.
- `scripts/gates/check-loc.sh` — 150 files, zero over (after the
  law caught the round's own font_tests growth and the smooth pins
  moved into their own seat beside the source face's).
- `python3 scripts/proof/audit_keys.py` — exit 0: the written
  domain, the kernel filter, the kernel header and the face agree
  (the source tables byte-identical).
- The fuzz include precheck — the three path-included sources
  carry no crate-path tokens (font.rs's additions are pure).
- Two previews RENDERED and LOOKED at: the twin's text grids (9, g,
  q, o, e, c, s, a, z, #, /, \, the parens, the arrows) and the
  bubble sheet — 9 g q o e s / at 20, 32 and 48 px side by side —
  where the 9's straight rim separates it from the g's under-sweep
  even at 20 px and the curves read as strokes, not blocks.

## 5. What was NOT verified here, stated

- **The compositor lanes** (Proof, E2E, Resource-Contract): no
  display server or uinput in this sandbox — CI's verdict, watched.
- **The Kani and Miri lanes locally**: Kani is not installed; the
  font smooth seat rides the CI miri lane's `overlay::font::tests`
  filter only as far as its path covers (the new seat is a sibling
  module — its interpreted verdict is CI's).
- **The A/B benchmark**: the perf instruments need the compositor
  lanes; the 10-second A/B the discipline asks for ran as the
  before/after contact sheets (the visual metric the owner named)
  plus the re-measured 9-vs-g pair distances on the twin. The FPS
  band is CI's.

## 6. Residuals, reported and not cut

- The smooth twin's steps halve (scale/2), they do not vanish: at
  the brand word's 112 px the curves carry 8 px steps with softened
  edges — a logo's chunk, not body text. A 4x twin would quarter
  them but only fits cells of scale 8 up; the uniform 2x law was
  kept for one box-compatible answer at every size. An owner who
  wants the brand word finer gets a deliberate second law, not a
  silent one.
- The odd-scale lone glyphs (a 32 px bubble's letter) render half a
  step smaller inside their cell (10x14 in a 15x21 box, centered) —
  the box-compatibility price, stated.

## 7. Limits, stated

The round moved one face's rendering (a derived twin, four render
seats, one ink law) and nothing else: no version, no tag, no key,
no layout, no source-table byte. Every CI lane this sandbox cannot
carry is named above with its owner.
