<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# audit — night-cybergym-7 (2026-12-24)

## The zyntralium theme port and the set-master window's total redesign

The owner's ask, two lanes in one night: bring zyntralium's theme
family into zenictra ("taruh ke zenictra bro wkwkw"), and land the
set-master floating window's total redesign — the titled sections,
the key list, the edit form with the confirm button, the scroll
indicator, the deep-grey header, the dynamic version row. The
standing rules carried: verify complete precision or call it a
gimmick, honest at every boundary, every doc synced, CI green
before the night closes.

### The zyntralium port — measured before it landed

zyntralium (the sibling project) carries twelve terminal palettes
under its eagle-eyes monitor. zenictra's themes are gradient
PAIRS under the dark-end law (night-cybergym-6), so a port walks
each brand RGB into a hue-preserving true-dark end. The seat
analysis first — every zyntralium brand measured against the
estate's six (hue, saturation, lightness):

- **Ported (5):** forest `#7CB342` (53 hue points from laser's
  neon green — the muted leaf seat), carbon `#D6D6D6` (the mono
  seat the estate never had), atomic `#FF6D00` (fire orange — the
  red lean plus 16.5 lightness points from terminal-amber's soft
  glow), cafe `#C68B59` (muted caramel — half the amber's
  saturation), depth-sea `#1FBFAD` (the deep teal seat; its
  closest neighbor z-cyber-blade sits 20 hue points and a whole
  saturation class away). Ends: `#1F2C11`, `#0A0A0A`, `#321C0B`,
  `#2B2017`, `#112C29` — every port measured against the dark-end
  law BEFORE landing (ends 4-13% lightness, white-ink 14.7-19.8:1,
  mid-gradient 4.95:1 and up; the settings tests pin all eleven
  pairs).
- **Skipped (7, the twins — each with its measured gap):**
  netrunner (byte-equal to neon-purple's own brand #A855F7 — the
  default theme IS netrunner's brand), night_cyber (z-cyber-blade's
  cyan: 7 hue points, the same lightness), spaceflight (the
  cyan/sky band over the blade: 15 hue, 3.5 lightness under
  spaceship's steel), server (spaceship's steel: 4 hue, 7.3
  lightness), moonlight (spaceship's steel: 2 hue, 14.1 lightness),
  hacker (laser's green: 22 hue, 1.0 lightness), curiosity
  (neon-purple's violet: 6 hue, 11.8 lightness). The
  confusion-pair law (the 25-point bar the spaceship steel just
  earned in cybergym-6) breaks on every one; the owner's eye may
  overrule any skip — the table above is the honest price list.
- The spelling rides zenictra's dash law (`depth_sea` ->
  `depth-sea`); the row order is zyntralium's catalog order.

### The redesign — the owner's sketch, verbatim

- **The titled sections.** `[main]` / `[advanced]` / `[program]`
  become `MAIN` / `ADVANCED` / `PROGRAM`, each group parted by the
  single-dash rule the sketch draws. The copyright line rides the
  sketch's own lowercase spelling ("copyright (c) 2026
  rezky_nightky (oxyzenQ)" — the one casing the sketch changed
  deliberately; a one-line flip if the eye reads otherwise).
- **The key list.** One indicator row per live bubble (`key-1: a`
  ... `key-N: =`, the arrows by their words) under the renamed
  counter (`list-bubble-keys: N/50`). Indicators, never buttons —
  the edit form owns the edits.
- **The edit form (the 3-second settle lane retired whole).** The
  section title `edit-bubble-bellow`; the number field
  `bubble-to-edit-no` (click to focus, digits landing live); the
  readonly indicator `current-key-use` (following the typed number
  realtime); the key field `change-key-to` (the word law carried:
  letters append, an unambiguous stroke replaces); the `confirm`
  button — the judge on the CLICK, realtime, no delay. The
  verdicts wear the owner's two colors: RED the invalid input,
  YELLOW the taken key (the collision), the target's own key the
  clean no-op, the blip standing until a correct confirm resolves
  it, the verbose lane printing the same words beside. The pure
  judge (`edit_confirm_judge`) is pinned whole.
- **The scroll indicator (the owner's ask, verbatim).** A dashed
  line at the right border — "bentuknya sama kayak garis di bawah
  center" — the dashes language the rule under the banner speaks,
  stood upright. The thumb: the viewport's own share of the
  content at the scroll's own place; nothing paints while the
  content fits (and the redesigned estate never fits — the
  titled sections alone outgrow the tallest panel, the scroll
  law owning it, the owner's own law).
- **The header band's deep grey (the owner's ask).** The grip
  strip dims from the rim's #80 to the new WINDOW_HEADER_GREY #4C
  (40% toward black), the solid law holding.
- **The dynamic version row (the owner's ask: "jangan sampai
  stale/hardcoded").** `v` + the package's own version, cut from
  the manifest at compile time — env!("CARGO_PKG_VERSION"), the
  same constant -V prints. Pinned in the footer beside the dash
  rule (SHEET_FOOTER_ROWS 4, SHEET_FOOTER_LABELS 2; the panel's
  MIN height recomputed for the wider chrome, 240 -> 326).
- **The proof battery's fixed pixels moved with the rows**
  (save-setup 304, the float door 366 on the 1280x720 seat) and
  the unit pin that guards them moved together.

### Verification (the audit's own method)

- **Unit lane:** 313 tests green — the judge's every verdict
  (binds, invalids, collisions, same-keys, bad numbers, the empty
  layout), the key list's rows, the form's live buffers and the
  two-color blips, the version row following the package, the
  eleven-theme row, the scroll indicator's paint (the thumb is a
  share, never the whole track, and rides lower at the ceiling),
  the refused field's solid colors, the footer labels pinning
  under the scroll, the deep rows shifting by exactly the scroll.
  The pressed-sink pin now scrolls its row into the viewport and
  asserts against REAL ink — the vacuous-green trap (the test
  passing with no ink scanned, the exact blind-pin disease the
  cybergym-6 audit hunted) caught and killed in this night's own
  first draft.
- **Local gates:** fmt, clippy -D warnings, `build.sh check-all`
  (313 tests, audit, deny, the graph shape), `gate-keepers.sh` —
  all green.
- **The render audit (the harness temporary by design, never
  committed):** the real paint paths dumped to pixels, measured
  and read by the vision model with its claims re-checked. The
  model's read: the header band reads DARKER than the rim (the
  deep-grey law); the banner reads whole — and at the proper zoom
  the `(oxyzenQ)` Q reads as Q with "a small tail breaking out at
  the bottom-right" (the tail-break law of cybergym-6 holding);
  `MAIN` and the dash rules read; the form's four rows read
  exactly (`bubble-to-edit-no: 1`, `current-key-use: a`,
  `change-key-to: v`, `confirm`); `list-bubble-keys: 4/50` and
  the `key-1: a`, `key-2: b` rows read at scroll zero (key-2
  clipped at the viewport's floor — the scroll law working); ALL
  ELEVEN theme pills read by name; `v1.1.0-alpha.1` reads; the
  scroll indicator reads as a scroll indicator and rides
  middle-to-lower at the deep scroll; the refused field reads
  red-ish on the invalid and yellow-ish on the collision; the
  pinned footer (close, turn-off, the version) reads over the
  scrolled content.
- **The honest boundaries.** The live compositor run remains the
  owner's final eye (`zenictra on`, open the window, scroll it,
  focus the fields, type, confirm); the harness renders the paint
  paths pixel-true but the owner's real seat is the last word on
  a feel. The blink cadence, the wheel, and the drag-scroll lanes
  ride the same laws they always did (the tick owns the blip, the
  ceiling clamps the scroll). One boundary named plainly: the
  form's number field types into a two-digit cap and out-of-range
  numbers refuse at the confirm with the red blip on the number
  field (the honest completion of the owner's law for the numbers
  he did not spell).
