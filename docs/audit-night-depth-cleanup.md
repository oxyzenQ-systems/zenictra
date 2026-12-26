<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-depth-cleanup audit (2026-12-26)

The owner's ask, as the night received it: verify that what stands
works or name it a gimmick; clean to the peak without
over-engineering; after every change bring every doc that quotes it,
so nothing reads stale; keep the commit message pure English; and
document the set-master floating window complete but simple. The
discipline: the source is the truth, every doc says a thing once,
and whatever is wrong but out of this round's reach is reported,
never cut silently.

## 1. What landed

- **The set-master window, documented whole.** The root README's
  passage was one 212-line bullet carrying the round-by-round story
  of the window and four facts the code had left behind: the fade
  band "0.0..=1.0" (the floor is 0.3), `canvas-screen:` (the cell
  reads `canvas-screen-autodetect:`), "every change lands in
  `zen.toml`" (the file is `zenictra.toml`), and "the window is
  modal (any off-cell click closes it)" — false since
  night-cybergym-5's only-button law: a stray click is swallowed,
  never a close. The passage is now a 118-line walk of the window
  as `window_surface` builds it: the console, the frame, the
  header / body / footer, every row of MAIN, ADVANCED and PROGRAM in
  builder order with its cells and its law, the two entry strips
  with their caps and verdict words, and the carries that persist
  `console_x` / `console_y` and `window_x` / `window_y`. The
  settings-file block beside it lost its history and gained the
  truth: SHA-256, halo-shimmer the default, the 50-key bubble
  domain (the old line said `a`..`z` only). The example config
  names the two openings (o-flash the default), the motion lane, and
  the window park keys.
- **The stale word, chased.** `docs/FAQ.md` and
  `docs/GLOSSARY.md` described the two-pill option menu that
  retired at night-cybergym-3; both now describe the window.
  `docs/WAYLAND_LEVERS.md` presented the four deleted ambient
  openings as the pointer-driven mode. `docs/ENGINE.md` pointed at
  `zen.toml` for the engine key. In the sources, 27 stale comments
  across six source and test files were
  corrected from the code: five styles -> seven shapes, six themes
  -> eleven, the SHA-512 `hash` seal -> `hash-sha256`, two orphan
  doc comments deleted, `MenuState` and `EditScope` stated as they
  are, and every "opens the option menu" now says the settings
  window.
- **One dead action in the proof battery.** `pr_window.py`'s window
  row ended with an off-cell click whose comment said it resolved
  the modal; since the only-button law it is swallowed, so the click
  did nothing. The click is gone, the settle stays.
- **The index, complete.** `docs/README.md` named 22 of the 43
  audit records by hand and never gave `ENGINE.md` and seven
  ledgers entries of their own, while the root README promised every
  doc is cataloged there. The dated-records entry now lists every
  record (generated from each record's CHANGELOG heading), the
  instruments section names the ledgers, and the reader's maps name
  `ENGINE.md`; a link walk proves every doc named once, no broken
  link.

## 2. What was verified

- Every row, constant and verdict word in the rewritten passage was
  read back from `scene.rs`, `settings/mod.rs` and `config/mod.rs`
  (panel 554 wide; 530 default height, 300..=900 band; 180 ms fade;
  caps 10 / 10 / 10 / 7 / 24; the 4 px click floor). One finding
  corrected the first draft: the style, engine, theme, canvas,
  animation and opening rows are PILLS, not cycle cells.
- `cargo fmt --all --check` clean; `cargo clippy --locked
  --all-targets` clean; `cargo test --locked` 404 passed, 0 failed,
  3 ignored; `py_compile` on both proof scripts; codespell clean on
  every changed file; the commit gate green on each of the commits.
- The shipped-example test (`the_shipped_example_parses_with_its_arrow_pad`)
  passes on the edited example file.

## 3. Residuals, reported and not cut

Each of these is a code change beyond "docs and commented code";
they stand as found, named here for the owner's word:

- `EditScope::Keys` (`src/overlay/scene.rs`) is never assigned: the
  bubble-key manager that entered it retired with the edit form, and
  the three match arms that read it are dead with it.
- `next_from_list` (`src/overlay/scene.rs`) has no caller anywhere
  in the tree; the crate-level `#[allow(dead_code)]` in `main.rs`
  hides it.
- `AdcStyle::next` and `AdcEngine::next` (`src/settings/mod.rs`)
  have no production caller; only the scene tests ride the cycle.
- `scripts/proof/pr_tap.py`'s `plant_settings` plants the LEGACY
  fixture (`zen.toml` under a bare SHA-512 `hash`), so the proof
  battery proves the legacy read lane, not the current
  `hash-sha256` seal. Only the docstring was corrected.
- `docs/INNOVATIONS.md`'s night-cybergym-3 ledger entry still says
  `zen.toml`, five shapes, opacity 0.0 and SHA-512; it is a dated
  ledger row (the state the night landed), left as history the way
  the audit records are.
- Four audit records have no CHANGELOG heading of their own
  (cybergym-4, cybergym-5, masterclass-elegance-2 and -3); the
  index carries their subjects from their own opening lines.

## 4. Limits, stated

- The proof battery did not run in this sandbox (no compositor, no
  uinput). The `pr_window.py` change is one removed swallowed
  click; CI's Proof lane is its verdict.
- The A/B benchmark was skipped: nothing in this round touches a
  timed path (docs, comments, one proof-script click).
- The markdown verdicts are readings of `.markdownlint.json`; no
  markdown lint lane runs on this tree.

Docs and comments; no statement of the product changed; no pins, no
version move.

## 5. The second pass (2026-12-26) — the cuts, the owner's word

The owner approved the residuals: every dead item is eliminated,
whatever its story. The four reported are cut whole, and a fresh
sweep rode with them — the module-level `#[allow(dead_code)]`
declarations in `main.rs` were stripped locally (never in the
commit: they are the documented law for the tree's cross-crate
consumers) so the compiler could enumerate everything they hid.

- **The `EditScope::Keys` scope, gone whole.** The variant, the
  scene's attach-degrade branch (the separation law's leak gate for
  a scope no door ever assigned), the player's KEYS hint arm, the
  rebind matcher's `Keys | Full` (now `== Full`), the `edit_scope()`
  getter, the `edit_scope` mirror field and `set_edit_scope` — the
  branch was the field's only reader, so the mirror went with it;
  the session's own field carries the live scope. The
  separation-law comments state where each half lives now: the pure
  verdict here, the rebind gate in the player.
- **`next_from_list`, gone** — no caller anywhere in the tree.
- **The cycle helpers, gone.** `AdcStyle::next` and
  `AdcEngine::next` (the sweep proved even the test callers were
  gone). The style test now pins `AdcStyle::ALL`'s order and each
  spelling's round-trip (`the_style_store_pins_the_seven_in_order`),
  the engine test pins the spin budgets alone, and the rebind-lane
  test renamed (`the_full_scope_letters_ride_the_rebind_lane` — it
  rode the FULL facts all along).
- **The fixture rides the current seal.** `plant_settings` now
  takes the caller's bubble half (`pr_edit.py`'s `PROOF_CONFIG`,
  its retired `mode = "tap"` line dropped — the parser ignores it),
  appends the battery's `[zxq]` pins, and seals the whole file
  under `hash-sha256` — the unified `zenictra.toml`, no legacy
  `zen.toml`, the first load the unified lane itself. The values
  the pixel rows were calibrated on are unchanged (circle, 48 px,
  0.9, adaptive, `#a855f7`).
- **The seat follows (the E2E legs' catch).** The first push's
  full-battery E2E legs went red on `plant_settings() missing 1
  required positional argument` — the supermassive seat
  (`scripts/supermassive/sm_seat.py`) plants the battery's settings
  fixture too, a caller the round's greps had missed (they swept
  `scripts/proof/` only). Its bubble half is now
  `SEAT_BUBBLE_CONFIG`: the product's own default arrow pad (read
  back from a fresh `config-setup-new` plant) under the battery's
  `[global]` mirror — the exact state the legacy flow's first load
  produced, one `hash-sha256` seal over the whole file. The
  refusal probe verifies it healthy (the product's own parse and
  validate).
- **The sweep's harvest, all cut:** `Press::None` (never
  constructed; its `{}` arm with it), `SettingsError::NoHome`
  (never constructed; the config lane's own `NoHome` stays),
  `to_hex128` (no caller), the output bold trio
  `ok_bold` / `error_bold` / `warn_bold` (the doctor rides its own
  local spans over the OPEN constants), the injector's `axes()`
  (mtouch's carries the callers), `Key`'s `is_arrow` / `arrow` /
  `as_char` (the callers ride `BubbleInject::is_arrow` and the ebpf
  filter's own), the `Chrome` menu field (written, never read — the
  window replaced the menu; the `chrome`, `chrome_entry` and
  `chrome_window` constructors and the paint tests' 32 call sites
  follow), the `Scene::skip_birth` wrapper (the state method stays,
  its callers ride it directly), and the dead `plant_settings`
  imports in `pr_click.py` and `pr_window.py`.
- **Restored, not cut.** The spike bin
  (`src/bin/overlay-spike.rs`) is `bubble_count`'s and
  `set_hidden`'s own consumer — the first cut broke its compile
  (an early grep's truncated output had hidden its calls), and both
  methods are back with their seats named in their docs.

What stands after the sweep, each with its consumer named:
`config_root_for` (the config tests), `EV_KEY` (the kani proofs and
mtouch's import), `cursor_shape_verdict`, `window_surface_centered`,
`window_surface_centered_at`, `pills`, `console_box` (the paint and
scene tests), `bubble_count` / `set_hidden` (the spike),
`AdcStyle::ALL` (the paint tests), `to_toml` / `save_at` (the
settings test seam), and `SceneBuffer.pool` — never read, never
dead: the `wl_shm_pool` is the buffers' lifetime anchor, and the
drop-order law above the field names it. The `INNOVATIONS.md`
ledger row stands as history, as before.

Verified by: `cargo fmt --check` clean, `cargo clippy --all-targets`
clean, `cargo test --locked` 404 passed / 0 failed / 3 ignored —
the first pass's baseline, unchanged; `py_compile` on the four
proof scripts; the final sweep's warnings each traced to a named
consumer. The proof battery did not run here (no compositor, no
uinput); the fixture now proves the current seal, and CI's Proof
lane is its verdict.
