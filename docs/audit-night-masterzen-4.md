<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# audit — night-masterzen-4 (2026-12-23)

## The theme lane: six whole looks, one netral window

### The gap

The owner's ask, verbatim: "total ultimate focus for theme style
floating window control center for zenictra, the 6 theme options to
let decide pick as a default theme" — four named by the owner
(spaceship, z-cyber-blade, neon-purple, laser-nanoseconds), two
left to the agent, and a hard law for the window itself: "keep
netral blur/solid gradient pure black, to avoid conflict colors".
What stood instead:

1. No theme lane existed anywhere: the look was the single active
   color (the gradient start) over the config's legacy `[global]`
   end — one pair, no presets, no way to switch the whole look in
   one click.
2. The window's scrim DERIVED from the active color (lerped 72%
   toward black), so any warm color warmed the control center
   behind its own rows — exactly the conflict the owner's law
   names.
3. The window's rows at 30 px had no headroom: the theme lane's
   rows would have pushed the panel past the 1200-tall canvas.

### The design

- **A theme is a PAIR, not a color.** `ZxqTheme` in the settings
  store: six variants, each `pair() -> (Rgb, Rgb)` pure. The
  owner's four and the agent's two, every pair distinct (pinned),
  and the DEFAULT (`neon-purple`) byte-identical to the shipped
  constants (`#a855f7` into `#808080`) — a fresh install paints
  exactly what it painted before themes existed, and the pin says
  so forever.
- **The agent's two, and why.** `mariana` — deep-ocean steel
  `#0e3a5f` into trench black `#030a10`: the ledger's own depth
  rule, a look that reads as depth rather than decoration; and
  `terminal-amber` — the CRT phosphor `#ffb454` over dark housing
  `#231708`: the color every console before this one glowed, warm
  on black, the heritage the estate's terminal lanes descend
  from. Both documented in the README so the owner can pick
  informed.
- **The apply is realtime and coherent.** The window's row (six
  cells, `[active]` on the picked one, the label carrying the live
  theme) fires `SetTheme`: the pair lands on the style's both
  stops for the next frame, the ACTIVE COLOR follows the theme's
  own start (the swatch lane's mark rides it — a theme is not a
  fight with the color lane), and the settings dirty flag hands
  the persist to the player's loop.
- **The boot law.** The picked theme's END wins at scene seed over
  the config's legacy `[global]` gradient; the color lane's start
  refinement (the store's own `color`) layers on top. A theme
  rides every boot, not just the session that picked it. The
  default theme's pair being the shipped constants means a fresh
  install's boot is byte-identical to the pre-theme era — no
  behavioral drift for the default estate.
- **The window is netral.** The panel's scrim is PURE BLACK
  (solid — the owner's "blur/solid" offered a blur a shm renderer
  cannot buy honestly, and the audit says so in the code comment).
  The cells keep their own fills (the swatches stay their colors,
  the word cells the theme's bubbles), the labels their ink — the
  CONTROL never tints.
- **The pitch compacted.** `SHEET_ROW_H` 30 to 26, `SHEET_GAP` 6
  to 5: the theme rows joined and the panel must fit the owner's
  1200-tall canvas — every lane on screen, one line still one
  line. The panel's HEIGHT now rides the same even law its width
  does (the centering pin found the half-pixel). The proof
  battery's pinned row centers re-derived from the pure builder
  (printed from the code, never hand-computed).

### The verdict

Rootless, before the push, on the pinned 1.98.1 toolchain with the
bootstrap's eBPF pair (the nightly re-seeded and bpf-linker
re-extracted this session — the sandbox recycled both):

- `cargo build --bins` green — both binaries;
- `cargo fmt --check` clean; `cargo clippy --all-targets
  -- -D warnings` zero-warning;
- `cargo test --locked` green — 245 tests: the six pairs distinct
  and the default byte-identical to the shipped constants (the
  settings pin), the theme row's six cells with the `[active]`
  mark and the live label (the scene pin), the pure-black scrim
  (the paint pin, the miri-sized twin beside it), the round-trip
  carrying the theme through the hash;
- `build.sh check-all -q` green inside the 2-minute budget;
  `gate-keepers.sh` green all 14 sections;
- the battery's window rows re-pinned from the pure builder at
  the compact pitch — the console flow (open, setup, save, park,
  the centered window) rides the same lanes as round 2.

What the night deliberately did not do: no version bump, no verb,
no flag, no kernel state grown, no new band — the theme lane is
one row in the window and one field in the store, the look's whole
switch in one click. The A/B benchmark is skipped per the standing
verdict: this project carries no benchmark suite (the latency
lanes are proof batteries, not benches).
