<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-cybercryo-1 audit (2026-12-26)

The owner's ask, as the night received it: verify complete that the
estate works or name it a gimmick, with real proof; skip what is
already at its peak, no over-engineering; bring every doc that
quotes a change so nothing reads stale; keep the CI watched until
green; and keep the commit message and every owner quote that
enters the project in pure English. The rebrand: one name, oQs
(oxyzenQ-systems), for the bubble style, the opening, the bubble
animation and the theme — each the product's default — and the
font renamed oQs and made legible at small sizes. The keys: a
superdepth audit, in Python, of the domain a..z 1..9 0
`-=[];',./` and space. The docs must say the key limitation is
deliberate and that zenictra promises no 99%-smooth run. And the
verbose output: simple, compact, solid. The discipline: the source
is the truth; every number below was printed by a script or a
test, and what was not verified is named as not verified.

## 1. What landed

- **The oQs rebrand, one name on four lanes.** `AdcStyle::OQs`
  (now `#[default]` — the hexagon was), `AdcOpening::OQs`,
  `AdcMotion::OQs` (`#[default]`), `AdcTheme::OQs` (`#[default]`).
  The old spellings still load and are named as aliases, never
  still load: `cut`, `cut-corner-square`, `cyber-45-degre` -> `oQs`;
  `o-flash`, `brand-flash` -> `oQs`; `halo-shimmer` -> `oQs`;
  `neon-purple` -> `oQs`. `to_toml()` spells `oQs` on all four
  lines; the refusal lines name the current spellings only; the
  landing line reads "the oQs landed — the world stands", and the
  "the world stands" marker the batteries wait on is byte-identical.
  A file written under an old spelling needs no migration — every
  old name is an alias.
- **The oQs face, legible small.** `src/overlay/font.rs` was
  rebuilt under the legibility law: the first cut removed ascender
  crowns, baseline feet and stem pixels, and at 12-14 px the round
  letters read "8-bit hard" — `9` and `g` as one glyph. The face
  keeps the classic line of every letter now and chamfers only
  where no stroke loses a pixel; the figure `1` stands on its base;
  g rides a descender hook the nine cannot wear; q's tail breaks the
  ring. The test family `test/overlay/font_tests.rs` was rewritten
  around the new table (16 tests, every one pins a named property:
  the crystal-cut-of-the-classic law letter by letter, letters on
  their line, whole stems, g apart from 9, the 1 on its base, the
  pairwise-distinct and non-empty glyphs).
- **The compact output.** Before: 59 print sites in `player.rs`,
  each flushing by hand, with the letter-line close living on the
  `Session` — a banner written from a path with no session in hand
  (the drop lanes, the remove lane) glued onto the typed letters or
  started mid-column, the zig-zag the owner reported. Now the
  module owns ONE writer: `say!` (a notice, stdout), `fail!` (an
  error, stderr), `mark!` (a battery marker, verbatim), each
  closing the open letter line FIRST over a process-wide static, so
  no path can forget the close. All 59 sites ride the three
  macros, every hand flush is gone (stdout is a line writer), the
  `letter_line` session field is gone (19 hand flushes before,
  one left — after the letter echo's `print!`), and the edit-mode
  help is two compact lines.
- **The keys audit.** `scripts/proof/audit_keys.py` reads the key
  domain straight from the source — the userspace table
  (`src/keys/mod.rs`), the kernel predicate (`src/ebpf/filter.rs`,
  evaluated), the kernel's own header
  (`/usr/include/linux/input-event-codes.h`) and the overlay's face
  (`src/overlay/font.rs`) — and prints the 50-row table: key,
  keycode, the kernel name, the filter's verdict and the glyph.
  It names the refusal list (space, esc, tab, enter, backspace, the
  modifiers, caps, F1-F12, the keypad, `!`, `A`), the no-chord fact
  (the ring record is `ts_us, keycode, value` — no modifier state),
  and the space statement. `--config FILE` audits a config's own
  `key = "…"` binds: domain, double binds, glyph, and the keys
  common apps own as shortcuts. Exit 1 names the findings.
  Gate-keepers section 2 runs the table on every seat; the step is
  static — no root, no compositor.
- **The stale word, chased.** The living docs said "letters only /
  A-Z" in the README, the FAQ, the GLOSSARY, SECURITY.md, RULES.md,
  PHILOSOPHY.md, EBPF_ONLY_VS_DAEMON.md, CREDIBILITY.md and
  COMMERCIAL_LICENSE.md — true until night-cybergym-3 widened the
  domain to the 50 keys and left the prose behind. Every one of
  those seats now says the 50-key domain, and says why: the
  owner's simplicity law, no chords, space refused. The
  "Does zenictra see my passwords?" answer is now exact: a
  lower-case password's key codes pass the filter (they are inside
  the domain) and nothing is kept — no buffer, no stats map, no
  log. The README's owner quotes in Indonesian are translated; the
  comments in source and scripts carry none (a word sweep over
  `src`, `test`, `ebpf` and `scripts` reads 0 sites).
- **The honest limitations, written where a user looks.** The
  README's "Limitations (honest)" now carries the deliberate key
  domain, the no-99%-smooth statement (Waydroid and Steam are set
  up from their OWN settings; zenictra owns the wire alone), and
  the shortcut-collision case (the owner's YouTube bubble on `f`
  for next video, colliding with the browser's own `f`; the rebind
  to `v` worked). The FAQ carries the same three as answers, plus
  the zig-zag answer; CREDIBILITY.md lists chords, smoothness and
  collisions under "deliberately out of scope", each with what
  instruments it and what does not.

## 2. What was verified

- `cargo fmt --check` clean; `cargo clippy --all-targets -- -D
  warnings` clean; `cargo test --locked --bin zenictra` — 409
  passed, 0 failed, 3 ignored (404 before this round: the font
  family grew 12 -> 16 and the rebrand pin is new).
- `python3 scripts/proof/audit_keys.py` — exit 0: "all key checks
  pass — the written domain, the kernel filter, the kernel header
  and the face agree." The refusals were exercised by a planted
  config: `bind ' ': outside the domain` and `bind 'a': bound
  twice`, exit 1. A missing `--config` file names the error and
  exits 1 (no traceback).
- The product's own parse on real files: `config-setup-new` into a
  scratch HOME plants a sealed file whose `[zxq]` spells `oQs` on
  the style, opening, motion and theme lines; a second run refuses
  to overwrite it (the healthy-file refusal, exit 1). The click and
  window batteries' fixtures (`plant_settings(..., style="hexagon")`)
  were planted into scratch and read back the same way — healthy,
  refused for overwrite. The output lines all start with `zenictra:`
  at column 0.
- The face, measured (the session script `font_confusables.py`,
  reading the tables straight out of `font.rs`): the before table had 7 letter pairs two
  pixels or less apart and 13 letters off their line; the oQs table
  has 2 (`i`/`l` at one pixel, `c`/`o` at two) and 0 letters off
  their line. g against 9, shift-aligned: 2 pixels before, 4 now. The 52 painted glyphs are
  pairwise distinct (pinned by test).
- `py_compile` on the changed scripts; codespell clean on the
  changed files; `./scripts/gate-keepers.sh` — "all gates passed".

## 3. What was NOT verified here, stated

- **The look of the face.** No eye or image check of the rendered
  face was possible in this sandbox — the verdict above is the
  numeric audit and the test pins, not a visual one. A PNG preview
  was rendered (`/home/z/my-project/scripts/font_preview.py`) but
  not looked at. The owner's eye is the final verdict.
- **The proof battery and the supermassive E2E.** They need a
  compositor and uinput; this sandbox has neither. CI's Proof lane
  is the verdict for the compact output on the wire — the battery
  marker bytes (`[set]`, `[play]`, `[{keycode}]`, "the world
  stands", "gate: on", "player stopped", "saved at (", "is now
  bound to", "tap attached") are unchanged by construction, and
  read back from the source, but not run here.
- **The smooth-run statement** is the owner's own experience
  (Waydroid, Steam, the YouTube collision), recorded as a dated
  owner's record, not as a re-runnable instrument.

## 4. Residuals, reported and not cut

- `i`/`l` and `c`/`o` stay two pixels apart at a 5x7 grid: the
  smallest canvas has no more room, and a serif to split them is
  the crown the legibility law removed on purpose.
- The dated records (the audit docs, INNOVATIONS.md, the
  CHANGELOG history and the generated dated-records index) keep
  the old spellings where they quote their own night — they are
  history, named as superseded by the living docs, not rewritten.
- Among the 52 painted glyphs 20 pairs sit under the audit's
  distance floor of 4 (the round estate's digits and punctuation
  neighbours, such as `,`/`.` and `:`/`;`); the letters are clear
  of it, and the pairwise-distinct pin holds.

## 5. Limits, stated

The round changes names, the face, the terminal writer and the
docs; it adds no key, no chord and no modifier state — the domain
stays the 50 keys by the owner's law. The default style moved from
hexagon to oQs; the proof batteries whose pixel rows were
calibrated on the hexagon now pin it in their own fixture
(`style="hexagon"`), the way they pin bubble coordinates. No pin
move, no version move.
