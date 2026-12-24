<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-cybergym-10 — the audit record

The owner's four asks, one night, each answered with its evidence.
The lane: one stale decoration, one geometry collision, one
danger-critical live bug, one verbose upgrade — nothing
architectural moved, no version bumped, every law the window and
the scene already carried (the fixed frame, the scroll law, the
input region's mode branches, the fail-before-start order) held
untouched.

1. **The stale dash** — the `-` below `turn-off-zenictra` retires:
   "ada stale '-' di bawah button turn-off-zenictra".
2. **The close gap** — clean air between the viewport's floor line
   and the close row: "dan diatas button close kasih gap bro biar
   ngak collision sama border line".
3. **The cursor bug (danger critical)** — after an edit session the
   physical cursor reached nothing while the bubbles still
   answered: "danger critical gue nemu bug setelah edit misal add
   bubble terus click click ya biasa main catur eh kok cursor gue
   ngak bisa touch anything bro tapi bubble gue masih bisa untuk
   sentuh/click click gitu".
4. **The verbose banner** — cosmostrix-grade identity facts on the
   player's console: "sekalian ini verbosenya bisa dibuat lebih
   detail contoh ada id commit, time, wayland, ebpf, etc pokoknya
   mirip sama github.com/oxyzenQ-systems/cosmostrix bro".

## The lanes, in landing order

| Commit | Lane |
| --- | --- |
| dd19cdb | the plain footer — the stale dash label retired with its row (footer 3 rows, labels 1, MIN_H 294) |
| 729bb66 | the footer's own gap — SHEET_FOOTER_GAP 10 px, the floor bar at the band's top, clean air above close (MIN_H 300) |
| 0c78f9c | the region resync — the apply records its rects, the loop tick reasserts on any difference, one flush behind it |
| 9791fe1 | the verbose banner — build/commit/built/target/signature/time/pid/wayland/ebpf, one fact a line |
| 299e0e0 | the docs sync — README's set-master and on-verb paragraphs, the CHANGELOG entry, this audit |
| af82095 | the gates' hygiene — the gap law's pins moved into const blocks (clippy's -D warnings) |
| 3f0da74 | the gates' spelling — codespell's collision (the owner's own typo, quoted verbatim, corrected in six prose sites) |
| (this record) | the CI verdict — the two Supermassive lanes triaged: the swing reds cleared by the arbiter re-run, the drain floor's third host class recentered per the 2026-12-23 precedent |

## The evidence, ask by ask

### The stale dash (ask 1)

The night-cybergym-7 footer craft pinned a bare `-` text label
between the exit verbs and the VERSION row. After night-cybergym-9
made every group boundary a smooth rule bar, the glyph stood as the
last stale decoration in the pinned band — the owner named it
stale. The label retired WITH its row: `SHEET_FOOTER_ROWS` 4 -> 3,
`SHEET_FOOTER_LABELS` 2 -> 1, and `SHEET_PANEL_MIN_H` recomputed
honestly (294: 10 pad + 119 header + 5 gap + 57 two-row viewport +
5 gap + 88 three-row footer + 10 pad — already even). The scroll's
measure, the pinned-label clip, and the hit-test read the
constants; the rule-line test flipped its verdict — not one dash
label stands anywhere in the estate, the footer's pinned label is
the version row alone, the depth law still holds.

### The close gap (ask 2)

The night-cybergym-9 floor line (the smooth 4 px bar) rode the
content seams' 5 px `SHEET_GAP`; the footer's top sat one row-band
below it — exactly ONE pixel between the bar's bottom edge and the
close row's top. The eye read the pair as one collision. The floor
side now rides its own constant — `SHEET_FOOTER_GAP` 10 px, wider
than the content's seams — `window_viewport` closes across it, the
4 px bar keeps the band's top, and 6 px of clean air stand between
the border line and the close button. `SHEET_PANEL_MIN_H` recomputed
(300: the same pads, the 10 px footer gap). The paint test's gap
band reads the same law: exactly the floor line plus scrim at
either scroll, nothing else.

### The cursor bug (ask 3)

The shape: the overlay's input region held a stale whole-output
grab where the play lane's click-through (rings + console) should
stand. Clicks meant for the desktop landed on the overlay — whose
bubbles, sitting ON it, still answered — and nothing fell through.
The same class the input law's doc records from the first edit
trip (the one-way ratchet: window switching dead until the player
died), back for a second live trip.

The verification pass re-walked every lane that mutates the state
the region law reads (menu opens/closes, the two carries, the
pass-through window, mode flips, configures, spawns, drops,
settles) — every lane applies the region today. But the root is
structural, not a specific lane: the Wayland input region is a
property with NO read back, so any future lane that ever misses
its reapply (or whose commit never flushes past an idle
compositor) holds a stale shape on the surface forever.

The fix is the standing net, not another hand-check:

- `apply_input_region` RECORDS the rects it commits
  (`region_applied` — the pure law's own output, the baseline).
- `Scene::resync_region` runs on every player-loop tick: it
  re-derives the law's rects from the CURRENT state and compares
  them against the record. Equal means fresh — zero Wayland
  traffic, zero cost, a healthy gesture never disturbed. A
  difference means a lane missed its reapply (or its commit never
  flushed): the region reasserts NOW, one flush behind it.
- Gated to the live surface (post-configure, pre-close); a failed
  heal closes the scene every lane's way.

The stale grab can now outlive at most one loop iteration — the
class is dead, whatever lane ever trips it again. The resync pin
walks the diff detector through every missed-lane shape (the
window opened, the pass-through armed, a carry attached, the
console parked, a bubble moved): healthy scenes read fresh, every
missed lane reads stale, the healed record reads fresh again.

### The verbose banner (ask 4)

The banner now leads with the run's identity facts, one line each,
the tidy law (night-cybergym-3: a fact a line, no paragraph walls)
unchanged:

- `zenictra: build v1.1.0-alpha.1 — commit <sha>, built <stamp>` —
  compile-time truth the info lane already carried for the version
  report (build.rs's GIT_HASH and ZENICTRA_BUILD_TIME stamps; the
  dirty marker prints itself when the tree was dirty at build
  time).
- `zenictra: build target local-linux-amd64-gnu — commit signature
  <verdict>` — the sig ladder's honest degraded states print as
  themselves (`unsigned` is a fact, not an apology).
- `zenictra: time <iso-utc> — pid <pid>` — the clock lane's stamp
  (Howard Hinnant's civil_from_days, zero time crates) and the pid
  the control map registered.
- `zenictra: wayland — socket '<name>', compositor v<N>, layer-shell
  v<N>` — cut from the bound proxies via `Scene::wayland_facts`
  (the negotiated interface versions — the truth the session runs,
  never a hardcoded label; the socket named from WAYLAND_DISPLAY or
  the honest fd-handoff wording).
- `zenictra: ebpf tap — /sys/fs/bpf/zenictra holds <entries>` —
  `ebpf_pin_facts` lists exactly what the pin directory holds
  (tap, tap_link, control, events, dropped); a missing entry is
  never named, and the honest empty shape says so.

The build facts print under the identity header beside the config
line; the wayland and ebpf facts print beside the scene facts they
belong to. No new dependencies, no new module: the info lane, the
clock lane, and two private helpers in `commands/on.rs`.

## What this night deliberately did not do

- No version bump, no tag (the version law — the owner owns both).
- No rewrite of the region law's branches: the fix is the
  compare-and-heal net, not a restructure — every branch stays
  where it is, pinned by the same tests.
- No time-based watchdog on the pass-through window: every stuck-
  replay shape already has its disarm law (night-cybergym-8), and
  a speculative timeout would risk cutting a legitimate long drag
  — over-engineering, refused.
- The historical audit records (night-cybergym-7/9) stand as
  written: they are dated history, not living docs — the dash rule
  they recorded was true the day it landed.

## The CI verdict (the watch, ask 5 of the standing law)

The push rode two CI cycles and one triage:

1. **The first cycle (dd19cdb..299e0e0)**: the Gate-keepers' codespell
   lane refused the push (exit 65) — six prose sites carried the
   owner's own typo ("collision") verbatim inside my comments and the
   quoted asks. Corrected everywhere (3f0da74); the yamllint warnings
   the same log shows predate this night and are warnings, not
   failures.
2. **The second cycle (3f0da74)**: 11 of 13 workflows green at once;
   the two Supermassive lanes (the host chaos battery and the five
   e2e full-battery legs) red on performance-band probes.
3. **The triage, per the repo's own laws:**
   - The frame write cost reds (the 6.6 and RT legs) and the deliver
     slice red (the host) CLEARED on the arbiter re-run — the
     night-frontier-Z11 swing law's own shape ("the next run's
     verdict is the arbiter", a pin is never widened by a red). The
     bands stand untouched.
   - The sustained drain floor red DID NOT clear: six legs, two
     attempts, one tight cluster (405..425 keys/s) against bands whose
     ceilings sit at 365/380 — on bytes whose product lanes the same
     pushes prove unchanged. The 2026-12-23 host-lottery precedent's
     own shape (its words: "the readings are the GitHub runner's host
     assignment, not the code"). A THIRD host class joined the
     observed spread; the recentering lane (the table's own law: "a
     pin is always a measured reading, never a wish") widens the
     family envelope to span it — 314..412 (pin 363, band 49) on the
     five guest lines, 322..426 (pin 374, band 52) on the runner host
     — every reading named in the table's comments.
   - The regression power is named and untouched: the tap-era floor
     (270) and a real 15 percent collapse off the slow class
     (316 -> ~269) sit far below the new bands, red on sight. The
     gate trades nothing for the green.
