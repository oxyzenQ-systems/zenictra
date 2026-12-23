<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# audit — night-masterzen-3 (2026-12-23)

## The [Q] face, the one complete window, and the console that walks

### The gap

The owner's engrave, verbatim: the set-master button should say
`[Q]`, and a single click should open ONE complete floating window
at the center of zenictra — the whole set-master estate in one
panel, rounded like the menu windows, sections `[main]`,
`[advanced]`, `[program]`, every lane named in the owner's own
words. What stood instead:

1. The console's face said `set`, its click opening a four-pill
   menu (`set`/`save`/`del`/`menu`), the `menu` pill opening the
   compact tree sheet, the color lane and the sessions browser
   each their own further surface — the estate's lanes scattered
   across four navigation hops.
2. The style vocabulary was five; the owner's list named seven
   (`orion` and `box` did not exist).
3. No canvas presets existed anywhere: the settings store carried
   no canvas field, and the default layout hardcoded its
   1920x1200 spacing.
4. The night's own earlier half (the movable console, the
   click-or-drag settle, the empty-pills catch) lived in the tree
   with its `night-masterzen-3` tags but no ledger row — a session
   cut before its record.

### The design

- **One window, every lane.** A new `MenuState::Window` with its
  own surface builder (`window_surface`): the title and copyright,
  the three sections, label rows (plain text — the live values)
  and cell rows (the clicks), cells wrapping within the panel. The
  four-pill `Main`, the `Sheet`, the `Color`, and the `Sessions`
  states retire; their actions move into window rows wholesale
  (`SetStyle`/`SizeStep`/`FadeStep`/`SetColor`/`SetEngine`/
  `OpenHex`/`DropColor` ride unchanged; the count steppers, the
  session pills, the canvas rows, `close` and `turn-off-zenictra`
  are new variants). The entry strips stay — `HexEntry` and
  `NameEntry` open FROM the window and return to it on commit (a
  refusal stays in the strip with the verdict word, the owner's
  own indicator law).
- **The centering is the center.** The panel rides an EVEN width
  so an even canvas centers it exactly; the pin asserts the
  midpoint, the standing margin, and every cell inside the panel.
- **The shapes grew honestly.** `orion` is the L^0.6 ball (a
  diamond whose sides pull concave — the four-point star, tips on
  the axes at the circumradius) and `box` the plain square
  (half-size `r/sqrt(2)` so the corners ride the circumradius like
  every other shape's extremes — the inscribed law). The owner's
  display words parse as aliases; the file spelling stays
  canonical (a hand-edited `rounded-square` and the file's own
  `rounded` both parse).
- **The canvas presets carry one real job.** The store gains
  `[[canvases]]` and the active `canvas`; the window's row names
  the LIVE output (the compositor's own truth — `add-custom`
  adopts it, typed by nobody), and the active preset is the
  coordinate space `Config::default_config_for` scales the default
  layout for — the first-run hook in `on.rs` (a config file that
  exists is the owner's own truth and never re-scales). The
  1920x1200 default is the floor law: `del-custom` dims while it
  is the active one.
- **The persist lanes stay the player's.** The window mutates the
  live scene (realtime, the next frame) and queues: the settings
  ride the `zxq_dirty` flag as before; the whole-layout writes
  (add-bubble, del-bubble, save-setup) ride a new
  `take_layout_edit` lane beside the session load, its own honest
  message ("the setup saved — N bubbles, the config follows").
  `add-bubble+` reuses the spawn cascade and the next free letter
  (the key domain is the real ceiling while the count law allows
  50 — the refusal is silent, the indicator row names the count);
  `del-bubble-` removes the LAST bubble, deterministic.
- **The turn-off is the scene's own exit.** `turn-off-zenictra`
  sets the closed flag — the same clean teardown the
  compositor-gone path walks (the player's loop reads it, the
  process exits through the surface's own destroy); the tap's
  on/off stays the CLI verb's lane, said in the row's own doc.

### The verdict

Rootless, before the push, on the pinned 1.98.1 toolchain with the
bootstrap's eBPF pair:

- `cargo build --bins` green — both binaries (the spike's include
  shape untouched by the surgery);
- `cargo fmt --check` clean; `cargo clippy --all-targets
  -- -D warnings` zero-warning;
- `cargo test --locked` green — 243 tests, the retired surfaces'
  pins replaced by the window's own: the centering law, the
  every-lane battery (each engraved row asserted with its exact
  action), the panel/label/cell paint (the scrim, the title ink,
  the close cell, the green swatch — the miri-sized twin pinning
  the clamped-canvas truth), the `[Q]` ink, the seven-style cycle,
  the parse aliases, the canvas floor law, the session marks, the
  next-free-letter walk, the menu-state law;
- the include-law grep green (`src/keys/mod.rs`,
  `src/ebpf/filter.rs`, `src/overlay/font.rs` carry no `crate::`
  paths);
- the living-doc sweep: the README's set-master section, the edit
  lane, the ZXQ-77 file section, and the roadmap's mode-entry line
  all name the window; the settings bands doc names the seven
  shapes and the canvas presets; the innovation ledger's newest
  row is this night's.

What the night deliberately did not do: no version bump, no verb,
no flag, no kernel state grown, no band widened — the window is a
re-homing of lanes that already worked, plus the two shapes, the
canvas presets, and the turn-off row the owner engraved.
