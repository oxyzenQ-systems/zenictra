<!--
  SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-cafe-3 audit (2026-12-29)

The owner's ask, as the night received it: verify the precision
work is real and not gimmick ("proof/buktikan 100% works real"),
then five moves — the window header renamed to "zenictra
set-master control", the 360-degree border animation slowed 3x,
every set-master button following the style choice realtime with
the oQs default, the oQs opening cinematic playing at turn-off
(GUI and CLI alike, twice from start to turn-off), and the
set-master's content verified left-to-right — then the docs
synced and the CI watched to green. Every claim below names what
it was checked against, and the one thing this seat cannot prove
is said so.

## 1. The verification stance: what "100% works real" can mean here

Checked, and stated honestly: this session's seat is a headless
sandbox — no Wayland seat, no compositor, no eBPF attach. What
CAN be proven here is the pure half of every claim: the geometry
laws, the SDF arithmetic, the paint bytes, the region laws, the
verdict deferral — the `cargo test` suite, all 483 tests, zero
failures, plus fmt and clippy at zero warnings (the manifests
deny warnings outright). What CANNOT be proven on this seat is
the wall-clock half — that the farewell's frames actually advance
on a live compositor, that the crest's 36-second turn reads well
to the owner's eye. Those ride the same tick lane the STARTUP
openings ride (birth and brand), whose live behavior the proof
battery pins on a real seat; the farewell's tick block is the
same shape, line for line, as the brand block beside it. The
honest verdict: the laws are proven, the live reading is the
owner's next `on` and `off`. Nothing was shipped on faith: every
pure half has a pin that can fail.

## 2. The header rename: one line, three pins

Checked: `sheet_lines.rs` pushes `Line::Title("zenictra
set-master control")`; the banner pin asserts the surface's first
two labels are exactly `["zenictra set-master control", ""]` (the
title and its rule); the second banner pin asserts the title
stands and the copyright stays retired; the krypton title-face
pin re-ran on the new word; the font lane's coverage pin walks
every non-space character of the new word and each owns a glyph.
The CLI banner (`on.rs`) keeps "zenictra, A realtime setup." by
the owner's own scope (the ask named the floating window's
header). All re-run green.

## 3. The rim slowdown: a constant, the laws untouched

Checked: `RIM_PERIOD_MS` 12_000 -> 36_000; `RIM_TICK_MS` stays
80 (the repaint cadence is unchanged — the crest advances a third
as far per tick, which is what "3x slower" means for a
phase-clock); `rim_pos`/`rim_wave`/`rim_color` byte-identical;
the rim pins re-ran green. The four living docs that name the
turn (README, RULES, CREDIBILITY row 45, INNOVATIONS) now say
thirty-six seconds. The repaint cost is unchanged (the tick
already repainted every 80 ms — only the phase step shrank).

## 4. The dynamic cell silhouette: the arithmetic, checked twice

Checked against the code, then against the rendered bytes:

- Every cut lives inside the word's 8 px side margins (the
  `cell_w` law), so no glyph is ever clipped by any silhouette —
  the tightest margins measured by hand: the hexagon shoulder's
  boundary stands 3.4 px above the ink at the word's first
  column; the oQs deep plane's legs (7 px) end left of the first
  column; the orion scoop's visible cut ends 0.4 px left of the
  first inked column at the tightest row.
- The SDFs are true-pixel (the bevel band stays one pixel), the
  octagon branch byte-identical to the night-caffeine-2 cut, and
  the oQs legs are integers (7 and 4) so the half-plane pixel is
  pin-exact.
- The new pin renders the SAME cell under all seven styles and
  holds: seven DISTINCT plate counts; the rect's corner bare for
  six shapes and filled for the box alone; the top edge at the
  word's margin bare for exactly the deep-reach family (octagon
  10 px chamfer, hexagon 10 px shoulder, orion scoop) and painted
  for the rest; the oQs deep plane's own pixel paying the plate
  at exactly half; and the realtime re-cut — hexagon painted,
  oQs painted, the bytes differ.
- The fixture's stale hexagon (a leftover from before the
  night-cybercryo-1 default) is retired to the shipped oQs — the
  settings' planted-estate pin already asserts the default is
  oQs, and now the window pins ride the same truth.

The one design decision named for the owner: the ORION cell is a
concave-scooped plate (the star's waist curves at the corners),
not a stretched four-point star — the full star's waist at the
word's first column is under a pixel tall, so the honest
wide-button orion is its CURVE, not its pinch. If the owner wants
the true stretched star despite the word cost, that is a one-arm
change in `cell_shape_d`.

## 5. The farewell: the law, and the CI catch that cut it back

Checked: the turn-off row calls `begin_farewell` (no direct
`closed = true` anymore); `begin_farewell` clears any live
opening (a turn-off racing the startup welcome also clears the
landing banner — "the world stands" would be a lie at teardown),
folds the window, disarms the replay, empties the input region,
and arms the word; the render paints the brand word alone while
the farewell lives (the estate's boxes stay empty — pinned); the
tick closes the scene at `brand_total_ms(false)` — the plain
2.2 s word, never the laser variant (a named decision: the
goodbye is the default oQs opening by the owner's own words).
The region law's farewell branch is pure and pinned over every
mode shape — empty region with the estate armed, the window
open, a carry mid-flight.

The first cut ALSO deferred the CLI `off` verdict through the
word — and the supermassive lanes caught it: the chaos battery's
takeover player did not exit within its 10 s wait of `off` on
the runner host (7.0) and the 6.6 and latest E2E seats, while
the 6.8 E2E seat ran the same goodbye green at a 2.28 s
takeover-to-continue gap — the goodbye itself proven live on one
seat, the exit contract broken on three. Every path in the
deferred loop traces non-blocking from a headless reading, and
the root cause is invisible without a live seat (no strace, no
repro here); the honest verdict under this night's own mandate
is that an unexplained exit hang is a defect, not a feature
waiting for a defense. The CLI deferral is REVERTED whole the
same hour: `zenictra off` keeps its synchronous exit (the
scripted contract the batteries have pinned since before this
night), and the goodbye is the GUI turn-off button's own lane —
the ask's own words. The root-cause hunt on the owner's live
desktop (a strace of the deferred player mid-goodbye) is the
named follow-up; the CLI goodbye re-lands only with the cause
named.

What is NOT claimed: the goodbye does not close the kernel gate
(the tap's on/off stays the CLI verb's lane — the owner's own
law, unchanged), so the macro engine is live during the word;
the overlay is inert, the engine is not, and that is the
system's honest state until teardown.

## 6. The left-to-right law: true by construction, pinned anyway

Checked: the placement pass anchors every `Line::Label`,
`Line::Title`, `Line::Debug` and `Line::Rule` at
`x + SHEET_PAD`; every `Line::Row` starts its first cell at the
same left pad, flows ascending x, and wraps BACK to the left pad;
the paint reads `rect.0` (the left edge) for every label and the
centering lives only INSIDE a cell (a button's own word — the
correct centering). The panel's canvas-center placement is the
owner's phone-screen law and untouched. The new pin holds all of
it, with the style row's cells picked by ACTION (the words
collide across lanes — the first draft's word filter caught nine
cells and the action filter is the identity).

## 7. The gates, as the night closed them

`cargo fmt --check` clean; `cargo clippy --all-targets` zero
warnings; `cargo test` 483 passed, 0 failed, 9 ignored (the Miri
legs, interpreter-only by their own named ignores);
`check-loc.sh` OK over all 169 .rs files; the eBPF nightly pin
and bpf-linker present (the bootstrap script's --check lane); the
.gitignore law verified present (the nine secret patterns). The
local `check-all` full lane (audit, deny) needs the audit/deny
binaries this seat does not carry — the soft-skip contract the
script itself documents for fresh dev environments — and CI owns
those lanes on every push; watched to green, below.

The cap caught this night's own author, as it is designed to:
the two new pins and the cell SDFs pushed
`scene_paint_tests_5.rs` to 699 and `paint_box.rs` to 656, and
the two mod wires pushed `scene.rs` itself to 602. Three
same-hour splits, each a pure move with the gates green in
between: the cell craft to `paint_cell.rs` (its own seam — the
SDFs, the bevel, the plate painter), the night's two pins to
`scene_paint_tests_6.rs` (part six of the paint lane), and the
scene fixtures to `scene/testkit.rs`. Every test byte-identical;
the 483 count is the same before and after each split.

## 8. What this night deliberately did NOT do

No version bump (the owner's lane). No new verb, flag or surface
(the mariana rule). The CLI banner keeps its tagline. The
farewell is not a settings row (the owner's words made it the
default shape, not a choice; a row would widen the surface). The
orion cell is the curve, not the pinch (named above). The UX/UI
next-level asks the owner wrote were answered as TWO OPTIONS in
the session's reply, not implemented — the owner decides which
deserves approval, per their own ask.
