<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-kafein-1 audit (2026-12-27)

The owner's ask, as the night received it: verify the precision
work is real or name it a gimmick (skip if at peak), retire the
`space` key from the set-master virtual keyboard ("total remove
support key space"), harden the set-master's save loop so a user
clicking save over and over while nothing changed writes nothing
("pakai diff rules kalo ngak ada perubahan byte to byte ya
skip/block brute force"), and kill the stale `[active]` mark the
theme row wore after a custom color was saved. Every number below
was printed by a script or a test that actually ran.

## 1. The audit: what was real and what was stale

- **The theme mark was genuinely stale.** `sheet_lines.rs` painted
  `[active]` by comparing each pill against `view.theme` — the
  SAVED theme word. `SaveColors` (the color lane's commit) sets
  `settings.color` and never touches `settings.theme`, so after
  saving a custom grey the row still answered `oQs [active]` while
  every bubble painted the grey. Not a cosmetic: the row lied
  about the live estate.
- **The save loop was genuinely wasteful.** `SaveSetup` queued
  `layout_edit` and `adc_dirty` unconditionally; every repeated
  click paid `atomic_write` in full — temp file create, write,
  fsync, rename, then the read-back parse and seal verify. The
  settings lane was already diff-gated at the model level
  (`settings != before`), but the layout lane and the edit-mode
  settle lane were not, and no lane compared BYTES.
- **The space cell was genuinely stale.** The keys domain
  (`src/keys/mod.rs`) refuses space; the kernel filter refuses it;
  the virtual keyboard grid still pushed a `' '` cell on the keys
  and session lanes and painted it as the word `space` — a button
  for a key the product cannot bind.

## 2. What landed

- **The diff law** (`src/settings/settings_seal.rs`):
  `save_unified_at` reads the standing file through the
  path-security read and compares its bytes against the text the
  writer would land. Equal bytes answer `SaveOutcome::Unchanged`
  and return before the write lane — no temp file, no fsync, no
  rename, no read-back. A missing file (the first-run plant), a
  refused read (the path law's own verdict), or differing bytes
  rides the unchanged atomic lane. Every persist call site in the
  player now matches the verdict; the brute-force surfaces
  (`save-setup`, the edit-mode settle) print "the setup unchanged
  — nothing to write" / "the set-master session unchanged —
  nothing to write", the drop lanes stay silent on a no-op.
- **The theme mark follows the live color**
  (`AdcTheme::for_color` in `settings_enums.rs`, the row in
  `sheet_lines.rs`): a theme is active exactly while the live
  gradient start IS its pair's start. A custom color lights no
  theme pill and the label reads `theme: custom`; a theme click —
  whose law sets the color to the pair's start — lights its own
  pill at once.
- **The space cell retired** (`kbd_block.rs`, `entry.rs`): the
  keys and session lanes carry 26 letters + 10 digits + 10
  symbols (46 cells; the keys lane adds the four arrow words), no
  space button anywhere, and the word mapping that painted it is
  gone with the cell.

## 3. What was verified

- `cargo test` — 424 passed / 0 failed / 7 ignored (up from 421;
  the three new pins: the diff law's verdicts, the theme mark's
  live-color law, and the updated keyboard-grammar pins).
- `cargo fmt --check` — clean. `cargo clippy --all-targets --
  -D warnings` — clean.
- `the_diff_law_skips_the_write_when_no_byte_moved` — the second
  save of the same estate answers `Unchanged`, the file's bytes
  stand identical (compared with `std::fs::read`), a moved value
  answers `Written` and the new bytes land.
- `the_theme_mark_follows_the_live_color_not_the_saved_word` —
  the exact stale shape (theme word oQs, live color #808080)
  lights no theme pill and the label reads `theme: custom`; the
  spaceship pair lights `spaceship [active]`; all eleven themes
  answer their own start, a foreign color answers None.
- The keyboard-grammar pins — 46 cells on the keys lane, the
  space cell's absence asserted, the grid surface carries no
  `space` word.

## 4. What was NOT verified here, stated

- **The compositor lanes** (Proof, E2E, Resource-Contract): no
  display server or uinput in this sandbox — CI's verdict, watched.
- **The A/B benchmark**: the change is a disk-write elimination on
  a no-op path and a pure label verdict; the perf instruments need
  the compositor lanes. The measured evidence is the byte
  comparison the test pins, not an FPS band.

## 5. Residuals, reported and not cut

- `WindowView.theme` still carries the SAVED theme word — it is
  the gradient END's source at boot and the file's own value. The
  row's mark no longer reads it; a future round may rename the
  field to make the split louder, but the current shape is honest
  and documented at the field.
- The session NAME parser still tolerates an inner space in a
  hand-edited file (loading an old estate must not break); the
  grid can no longer TYPE one, so the lane's own law is held at
  the input surface.
