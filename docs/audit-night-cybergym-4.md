<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# audit — night-cybergym-4 (2026-12-24)

## The phone screen, the two doors, the manager, and the brand face

### The gap

The owner's asks, as the night received them: the window's estate
had grown taller than any canvas worth owning (the 566 x 1070
panel clamped at the top margin of a 720-tall output — half the
estate below the fold, forever unreachable); the edit mode
conflated two powers the owner never asked to share (positioning
a bubble and rebinding its key behind one door — a game key
pressed mid-drag silently rewrote a bubble); the 50-key domain
had no surface (add-bubble+ walked a hidden free-key walk, the
owner never SAW the estate); the fade floor sat below sight; the
seal still hashed sha512 under a generic key name; the window
dragged like it was electrocuted; the chrome wore translucent
washes the owner read as missing buttons; and the brand line
painted in the body face — no signature at all.

### The design (each law landed as its own commit)

- **The fade floor (929fcfe).** `OPACITY_FLOOR` rose to 0.3 —
  below it the scene is hard to see, and a stepper that walks a
  value the eye cannot read is a bug, not a knob. The clamp lives
  in the store's own band, pinned by the settings tests.
- **The solid window cells (5613fbe).** The tone engrave (`close`
  dimmed yellow, `turn-off` dimmed red — SOLID, dark ink, immune
  to every theme), the grip's full-opacity grey, and the dim law
  (a dead button paints a solid dark box, the dim rides the ink)
  — the owner's words: translucent backgrounds read as missing
  buttons.
- **The sha256 seal (0ccb526).** The whole-file seal hashes
  sha256 under its explicit `hash-sha256` key; a legacy sha512
  store loads once and re-seals as sha256; a tampered store
  refuses by name. Pinned by the migration tests.
- **The OS-adaptive canvas lane (c40758c).** The add-custom/
  del-custom adoption cells retired: the LIVE output size is the
  label's own truth (read from the compositor every frame), the
  kernel owns the coordinate limit, and a hand-curated preset
  list in the file is the honest lane for a rare change.
- **The kesetrum fix (0525c9d).** The window drag repainted the
  whole scene on every Motion event; a high-rate pointer outran
  the compositor's frame pacing and the window hopped after the
  cursor in bursts. The origin now updates per motion (the
  hit-test and the park read the truth) while the repaint rides
  the 16 ms pace law and the wl_pointer Frame flush — the
  compositor's own event-batch boundary.
- **The frame law (e953da0).** The panel is a FIXED iPhone-like
  frame — 554 x 530 (553 of content, the even law's rounding),
  both axes, whatever the estate grows to. The grip and the
  banner trio pin at the top, close and turn-off pin at the
  bottom (the phone-screen bottom bar — always reachable), and
  the sections SCROLL between them: the wheel steps ~60 px a
  notch, a press-drag on the panel's body rides the touch-scroll
  law (an unmoved release resolves the modal, a moved one
  scrolled), the paint clips to the viewport band (cut rows at
  the edge — the phone-screen look), the hit-test honors it
  (nothing hidden ever fires), and the ceiling — the deepest
  content row's bottom edge minus the viewport's floor —
  re-clamps on every content change (a del-bubble never leaves
  the window scrolled past its own end). The first draft's
  ceiling measured only the rows above the floor (a 539-px estate
  read as 12 px, the deep rows unreachable); the landed law
  counts EVERY content row wherever the zero-scroll placement
  left it — only the pinned footer pair stands outside the
  measure.
- **The separation law and the manager (this commit).** The edit
  mode's two powers stand behind their own doors in the window:
  `setup-float-position` enters the FLOAT scope — drag only, the
  keyboard SILENT (a game key pressed mid-positioning can never
  rebind); `edit-bubble-keys` enters the KEYS scope — the rebind
  lane armed, presses select, nothing drags; the DESKTOP cadence
  (the three-right-press gesture) keeps the classic FULL mode —
  both powers, the owner's engraved flow the proof battery pins.
  The player's pure
  `lane_for` carries the scope as a fact; the scene's attach
  degrade carries it at the consumer. The window carries the
  BUBBLE-KEY MANAGER: the whole 50-key domain as pills in slot
  order — taken slots lit (a click selects the rebind target,
  `[active]` riding it), free slots the realtime edit's aim
  points (a click rebinds the target there on the spot — the
  key, the inject, the icon, the pill itself all following on
  the very repaint; the config write rides the layout queue),
  dimmed while no target stands (the dim law names the refusal).
  The steppers ride the manager's tail with their own dim law
  (a full domain dims the plus, an empty layout dims the minus).
- **The KRYPTON title face (this commit).** The banner's brand
  line — "zenictra, A realtime setup." — paints in the
  oxyzenQ-systems face: the classic 5x7 letterforms with the
  crystal cut (every ascender crown and baseline stem foot cut
  at 45 degrees, every five-wide bar chamfered, every clean
  corner chamfered where a horizontal meets a vertical), one
  scale above the body. The generation law is a SUBSET law —
  every KRYPTON glyph is the classic glyph minus cut pixels,
  never plus — pinned by the font tests so the two tables can
  never drift apart in shape, only in their corners.

### The verdict

Rootless, before the push, on the pinned 1.98.1 toolchain (the
sandbox umask rides 022 for the test lanes — the strict
permissions gate is the store's own law):

- `cargo test --locked` green — 298 tests (262 before the
  night; the new rows: the scroll-law suite — the frame pinned
  on both axes, the rows shifting by exactly the scroll, the
  chrome pins, the ceiling landing the deepest row on the
  viewport's floor, the fat estate, the paint half — plus the
  manager, the doors, the scope lanes, and the three KRYPTON
  font rows);
- `cargo fmt --check` clean; `cargo clippy --all-targets --
  -D warnings` zero-warning;
- `./scripts/build.sh check-all -q` green (cargo-audit and
  cargo-deny skipped locally — the sandbox carries no network
  lanes for them; CI runs both);
- `./scripts/gate-keepers.sh` green.

The proof battery's window pixels ride the new frame (the
setup-float-position center (500, 273) and the save-setup center
(440, 304) — the doors and the save at the estate's head, the
battery never scrolls), pinned to the REAL cells by the unit
suite's own row.

What the night deliberately did not do: no new verb, no config
format change (the manager writes the layout the add/del lanes
already wrote), no keyboard lane removed (the night-masterclass
rebind law lives behind its own door now, not deleted), and no
version bump.
