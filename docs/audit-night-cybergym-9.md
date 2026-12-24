<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-cybergym-9 — the audit record

The owner's four asks, one night, each answered with its evidence.
The lane: the set-master window's craft — nothing architectural
moved, no version bumped, every law the window already carried
(the fixed frame, the scroll law, the solid law, the furniture
grey) held untouched.

1. **The plain header** — the two `Q` glyphs off the grip strip,
   the drag intact: "header yang ada two Q hilangkan kita ganti
   biarkan polos tapi masih bisa di move click move touchpad/cursor
   cuma kosmeticnya aja remove".
2. **The session gap** — the ADVANCED section no longer stands
   glued to the session group: "ini gue nemu bagian ADVANCED
   section tertimpa session live", with the owner's own sketch
   naming the shape (del-session, gap, rule, gap, ADVANCED).
3. **The dots retired** — the scroll indicator and the banner rule
   ride the bottom border's smooth style: "dots indicator scroll di
   border right itu jangan pakai dots bro pakai yang stylenya sama
   seperti di border bottom yang untuk resize height bro, begitu
   juga dengan header dibawah copyright dia masih pakai dots ganti
   juga bro".
4. **The sub-box gaps** — the scrollable estate reads its own
   scroll: "gue mau isinya itu ada gap/border subbox gitu soalnya
   sekarang ngak ada jadi bingung ini bisa discroll ngak ...
   gapnya itu mulai dari dibawah copyright header pakai line smooth
   kayak style di indicator bottom border tadi bro, dan bawahnya
   juga diatas button close itu karena disana batas gap
   terakhirnya".

## The lanes, in landing order

| Commit | Lane |
| --- | --- |
| 4ef33e8 | the plain header — the two Q glyphs retired, the drag-by-header law untouched (paint-only) |
| e5b8d8c | the smooth thumb — the scroll indicator's dashed segments retired, one continuous bar, the contiguity pin |
| f913be7 | the rule lines — the RULE row, the named rule flag, the banner's 42 dashes to a smooth bar, twelve content seams, the viewport's floor line |
| 269411e | the session gap — the missing rule between the session group and ADVANCED |
| 0777f2a | the gates' hygiene — rustfmt canonical, the unnamed closure (clippy's -D warnings) |
| (this record) | the docs sync — README's set-master paragraphs, the CHANGELOG entry, this audit |

## The evidence, ask by ask

### The plain header (ask 1)

The paint dropped the two `paint_word("Q")` calls and their
`q_scale`/`qw` locals; the grip comment now names the whole chain
(dashes -> two Q -> plain, one ask per revision, none of them
touching the law). The grip RECT is built by the same placement
pass as before — `window_surface` returns the identical
`(panel, grip, cells, labels)` shape, so the drag lane's hit zone
(the strip's full rect, night-cybergym-3's drag-by-header law) is
byte-identical: the window still moves by a press anywhere on the
strip. The battery's grip pins (`the grip never moves under the
scroll`, `the grip fits the minimum height`, the solid-greY paint
pin) rode green untouched.

Proof rendered: the before/after frames in the A/B below — the
grip band stands plain at (x 22..561, y 22..48), zero letter ink.

### The smooth thumb (ask 3, right border)

The dashed loop (6 px segments parted by 4 px gaps — 4 px wide at
radius 2, the eye's dots) is one `paint_word_box` call: 4 px wide,
the thumb's whole length, radius 2 — the height-resize handle's
own craft stood upright. The thumb's laws never moved: the length
is the viewport's share (floored at 24 px), the place the scroll's
fraction of the travel, the no-fit no-paint guard stands. The
column (`sx = bx + bw - SHEET_PAD + 2`, 4 px wide) is the same
column the dashed segments rode — the thumb test's own sample
window — so the paint test needed no geometry update, only a
STRONGER pin: the thumb's inked rows must run CONTIGUOUS
(`pair[1] - pair[0] == 1`), a single gap between rows fails the
suite, the dots can never return quietly.

### The rule lines (asks 3 and 4)

The craft: a new `Line::Rule` row and a named `rule: bool` field
on `WindowLabel` (the flag, never a stringly dash dispatch). The
placement pass gives a rule exactly the slot the dash label
occupied: one full `SHEET_ROW_H` row, the bar 4 px tall riding the
slot's vertical center, spanning `SHEET_CONTENT_FLOOR_W` — the
slack above and below the bar is the gap the eye reads. The paint
rides the furniture law: `WINDOW_BORDER_GREY`, radius 2, the
scene's own opacity, never the label dim, never a letter; the
scrollable rules clip to the viewport by the label loop's own
index-based clip law, the banner's rule rides the header unclipped.

- **The first boundary** stands below the copyright header: the
  banner trio's third row is the rule — the 42 dash glyphs
  retired, one row, one slot, the header's geometry unchanged.
  The terminal's banner keeps its dashes (a text lane speaks in
  text; a pixel lane speaks in bars).
- **Twelve content seams** ride the rule: after the MAIN/ADVANCED/
  PROGRAM titles and between every group (save, float door,
  session, color, style, size, fade, engine, theme).
- **The last boundary** is the viewport's FLOOR LINE: a pinned 4 px
  bar in the band between the viewport's floor and the footer's
  top — above the close button, frame chrome that never moves with
  the scroll, painted after the content, outside the clip.
- **The footer's own dash rule stays a text label** — the owner's
  night-cybergym-7 footer craft (beside the VERSION row), outside
  this ask; the suite pins it as the ONE dash label left.

Slot discipline, pinned: `the_rule_lines_carry_the_sub_box_gaps`
asserts every rule rides an empty word, the content's width, its
full row slot; the banner rule leads (labels[2]); the battery's
cell-position pins (save-setup at 304, the float door at 366)
hold their exact rows; `window_scroll_max`'s measure honesty is
the rows' own — a rule weighs exactly what a dash label weighed
(the session-gap rule adds its one row, the measure rides it).

### The session gap (ask 2)

One rule row between the session group's del row and the ADVANCED
title — the seam the titled sections' rule never carried. The
owner's sketch is the shape the estate now draws: del-session, gap
(the slot's slack plus the standing SHEET_GAP), rule, gap,
ADVANCED. The row adds one line of depth; every pin above the seam
(save-setup, the float door) holds its exact place, the battery
re-ran green.

## The proof (the anti-gimmick battery)

- **The unit battery:** the full bin suite — 343 passed, 0 failed
  (3 ignored: the miri-guarded, the preview lane, the bench) —
  before the change (100 overlay tests on the pristine clone) and
  after (101: the rule law joined). No pin was deleted to get
  green; two pins moved WITH their laws (the banner trio's third
  row, the gap band's floor line) and both carry the owner's own
  words in their comments.
- **The local gates:** `build.sh check-all -q` — EXIT 0 inside the
  2-minute cap (fmt, build, clippy -D warnings, the test battery;
  cargo-audit/deny are install-advisory locally, CI runs them);
  `gate-keepers.sh` — 11 passed, 0 failed, the 644/755 staged-mode
  contract named green.
- **The rendered truth:** the set-master window rendered from the
  real paint path at scroll zero, mid, and ceiling (the repo's own
  PPM lane): the grip plain, the banner rule smooth below the
  copyright, the sub-box gaps through MAIN/ADVANCED/PROGRAM, the
  session gap at its seam, the thumb one smooth bar riding lower
  at the ceiling, the floor line above close. The baseline tree
  rendered the same frame: two Qs, the 42-dash line, the dot-like
  separators, the dotted thumb.
- **The A/B, pixel-honest:** one frame, old tree vs new, same
  view, same scroll: **11,056 pixels changed, bounding box
  x 22..561, y 24..411** — the window frame's own bounds on the
  1920x1200 canvas, from the grip's Qs down to the floor line —
  and ZERO pixels outside it. The visible grey grew +10,192 px
  (43,536 -> 53,728 non-background in RGB space); the render
  bench's density (0.13472) and palette (69 colors) stood still —
  the grey was already the scene's, the bars repaint interior
  pixels the count already carried; the fps delta (13 -> 18 on a
  busy sandbox) rode the machine's noise, not a claim.
- **What the change deliberately did not:** no geometry constant
  moved (SHEET_* all stand), no drag/scroll/hit-test lane touched,
  no version bumped, the terminal banner untouched, the footer's
  dash rule untouched.
