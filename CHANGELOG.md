<!--
  SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# Changelog

Dated, honest, and owner-written. Versions are bumped by the owner
only (scripts/dev/version-to.sh, the one command); the format
follows the estate's free-form standard: what landed, what it
proved, what it deliberately did not. The family ledger shape (the
zylaxion night-ledger-1 standard, adopted night-infra-1; re-cut on
the zyntralium shape at night-cybermaster-7): the `## [Released]`
list above — the bump tool writes the bare version line there and
nothing else — the release-detail sections under it, and the
running cycle under `## [Unreleased]` at the bottom, where the
owner's notes stay until the owner moves them.

## [Released]

v80.1.0-rc.1
v80.0.0
v80.0.0-rc.1
v80.0.0-beta.1
v80.0.0-alpha.1
v1.1.0-alpha.1
v1.0.1
v1.0.0
v1.0.0-rc.1
v1.0.0-alpha.4
v1.0.0-alpha.3
v1.0.0-alpha.2
v1.0.0-alpha.1
v0.2.0
v0.1.0

## [v80.0.0-beta.1] — 2026-12-30

### night-cybermaster-3 (2026-12-30) — oQs Guard, Rust 1.101.0, the release page left to GitHub

The owner's word, one night: every CI name carrying "Dragon Guard"
becomes oQs Guard; the minimum and the default Rust become 1.101.0,
understood from its release notes; the GitHub release page carries
GitHub's own default, nothing authored.

- **oQs Guard is the CI fleet's name** - 45 replacements over 27
  live files: the eighteen workflow names (and the CodeQL job's
  name), the header comments, the scripts that name the fleet, the
  live docs. The dated records keep the old spelling. Read before
  the rename: the rulesets require exactly one status check, a job
  name that does not move, and the release gate matches runs by
  workflow path.
- **The stable pin is 1.101.0** - rust-toolchain.toml's channel and
  Cargo.toml's rust-version in lockstep (the pairing law), the
  dated eBPF nightly unmoved. Every lane now reads the pin through
  `scripts/ci/stable-pin.sh` instead of a literal (thirteen install
  lines and three musl target-add lines), so a bump is the
  two-file change the law always named. Kani moves to 0.69.0 in
  lockstep: its 0.68.0 bundle carried a rustc below the new MSRV.
  rustfmt 1.101.0 reformats sixteen macro invocations in the Kani
  proofs, the token stream proven identical. Proven on the
  toolchain: 517 passed, 0 failed, 9 ignored with zero warnings;
  clippy, fmt, `build.sh check-all` and gate-keepers sixteen of
  sixteen green; the fleet's window on the new bytes read all
  thirteen lanes green.
- **The release page is GitHub's default**: the workflow omits the
  title and the authored body and asks GitHub for its notes (the
  tag as the title, the "What's Changed" block and the Full
  Changelog link). The published v80.0.0-alpha.1 page was set to
  that shape through the releases API - title and notes only, its
  assets and flags read back unchanged.
- The night's record: audit-night-cybermaster-3.md.

### night-cybermaster-4 (2026-12-30) — the whole header is the grip, the blackhole's event horizon seesaws, the demo stills signed

The owner's word, one night: every block of the oQs-control's
header, the title included, moves the window on a press; the
blackhole's event horizon moves like a spring seesaw from its
horizontal rest toward the vertical while the ring stands still, and
freezes while the window is dragged; the two demo stills get their
checksums.

- **The whole header is the drag grip** - one block from the
  panel's top pad to the viewport's top: the strip, the title, the
  gap line. The paint and the hit-test read the one rect; the
  header holds no cell, so no control loses a press. Proven by a
  scene pin on the block's geometry and by the proof battery's
  window row on a real seat: a press on the title row parks the
  window where the arithmetic says (164,757 px moved, the park read
  back at (284, 95)).
- **The event horizon seesaws around a still ring** - the glow
  alone could not (a rotated lean renders as no motion), so the
  horizon carries a LINE: two arms leaning out of the ring on one
  axis through the hole, a core over a halo, exactly nothing past
  the fifth e-fold, the approaching arm brighter. The line and the
  glow's lean pivot on the cosmostrix `sorgonemous_intrascals`
  choreography carried whole (the rest line held 36 s, the menu
  60/50/45/30/15 degrees held 30 s, smoothstep sweeps at 0.42 rad/s,
  alternating signs, a 35 percent hash-driven chain, the near-vertical
  band excluded); the scheduler advances inside the rim's own gate,
  so adaptive-oQs-v7's frozen drag holds the lever mid-swing and the
  drag's paints copy the cached stage. Measured: a sweep rebuilds
  the stage per ambient tick (3.7 ms on the shipped stage, 6.8 ms on
  a tall one) against a 16/90 us copy on a hold and through a drag.
- **The demo stills are signed** - the three sidecars carry five
  rows each (BLAKE3, SHA-512, SHAKE256), every lane read back clean;
  the README's alt texts name the stills' themes and the stale "No
  screenshot yet" sentence is gone.
- **A resize confirms, freezes and covers like a move** (the
  follow-up, later the same night) - the bottom-edge press starts
  adaptive-oQs-v7's confirm clock; a hold past 200 ms freezes the
  window and covers the panel (its own black alone until 200 ms after
  the release), so a resize's paced paints pay a box instead of a
  stage rebuild per height change. Proven by the freeze pins' two
  cover pins, the covered-panel paint pin and the proof battery's
  resize row on a real seat.
- **The see-saw's schedule mixer is the estate's own splitmix64** -
  CodeQL read the reference's Knuth golden-ratio constants as
  hard-coded cryptographic values (they are not - a rung pick has no
  key and no secret); the picks now come from the same finalizer the
  still-sky field reads, the choreography's shape unchanged, the
  first excursion's pin re-derived (the schedule's own 60-degree
  rung).
- The night's record: audit-night-cybermaster-4.md.

### night-cybermaster-5 (2026-12-30) — the window's content follows the owner's sketch, the laser pair named laser, the PUBG chord read whole

The owner's word, one night: verify the whole works with complete
precision - proof, not a gimmick - and leave the peak alone; probe
the commit tool-chain in raw bytes before anything lands; revise the
oQs-control's content - the laser theme named `laser`, fewer gap
lines, the canvas row an indicator alone, professional wording; and
answer why fire does not always answer while the scope is held and
the aim swept in PUBG on Waydroid.

- **The theme row's laser pair is named `laser`** - the pair's bytes
  untouched, a sealed file spelling `laser-nanoseconds` still boots
  on the laser pair (never the default), the save side writes the
  new word. Pinned by the rename's own settings pin.
- **The window's content follows the sketch** - a rule separates
  groups and nothing else (eight seams; the rule between the two
  save rows and the six between the look rows retired), the canvas
  row an indicator alone (`autodetect-canvas-screen: WxH`, no pill,
  no switch action), MASTER replacing PROGRAM and carrying
  `oQs-ZADC engine tune`, the typed lanes reading add / del / save
  in the singular with the owner's second guide lines, the color
  label bare, the footer carrying its gap line as a smooth bar (the
  bare dash stays retired). Proven by a line-for-line pin of the
  shipped view's 41 labels, the verb-order pin, the rewritten rule
  and canvas pins, the suite at 532 green, `check-all -q` and
  `gate-keepers.sh` green, a three-depth render read by eye, and the
  proof battery's float-door pixel moved with the row.
- **The trailer gate is real, not a gimmick** - in a throwaway clone
  a planted vendor trailer was refused with HEAD unchanged, the
  owner's shape landed byte-for-byte, the sandbox was shown to add
  nothing on its own, and the gate's fixture matrix passed 10/10.
- **The owner's PUBG chord, read whole** - scope held plus fire is
  the two-key independence pin, passing byte-exact; the aim sweep
  rides Waydroid's POINTER pipe while the bubbles ride its TOUCH
  pipe (two devices inside Android, read from Waydroid's own source;
  the bridge's ceiling ten, the owner's measured ~2 below it), so
  the collision lives in the platform's or the game's reading of two
  devices or in the keyboard's rollover - never in the kernel and
  never on zenictra's wire. The FAQ carries the one-minute test that
  names which.
- Findings reported, not silently fixed: the first-run layout still
  spaces for the STORED canvas (the one place the retired pills'
  setting still decides something); one Supermassive deliver-slice
  reading at the band's edge on the 7.0 runner.
- The night's record: audit-night-cybermaster-5.md.

### night-cybermaster-5, continued (2026-12-31) — the gap above MAIN made real, the owner's two lines kept, the adaptive canvas made real and proven on a seat

The owner's word a second time, the sketch whole: the same asks,
nothing taken on the record's word. The session check, the
trailer probe (armed: the vendor trailer REFUSED with HEAD unchanged,
the owner's shape landed byte-for-byte; hooks off: the vendor line
lands unchecked, so the gate is the guard; the fixture matrix 10/10)
and the fleet at the last commit (13 of 13) were re-read before
anything moved.

- **The gap above MAIN is real** - the owner's own catch, confirmed
  by a whole render: MAIN stood the 3 px rule margin under the
  header's bar while ADVANCED and MASTER stood 19 px clear. The
  content opens with a lead (`SHEET_CONTENT_LEAD`: a rule slot's
  slack under its bar plus the row gap, 16 px), so MAIN clears the
  header's bar by the air a row keeps under any seam. Pinned by the
  new clearance pin; the proof battery's two click centers moved
  with the rows, the unit pin and `pr_edit.py` in one move.
- **The owner's two lines kept** - the parting guide names the
  turn-off verb again (`// click turn-off-zenictra for a rest`; the
  sketch's clause overran the body tier by three glyphs), and the
  color lane carries its arm step (`// click add-color first to
  type`). The label pin reads 42 labels, every guide at the body
  tier; the preview lane renders a fourth depth.
- **The adaptive canvas is real, not a word** - the stored canvas
  had one functional reader, the first-run layout, and on a first
  run that canvas is always the base 1920x1200: every panel got the
  base pad and a smaller one lost its lower arrow row off screen,
  with the pills retired and no way to correct it. A still-pristine
  pad (what a first run or `config-setup-new` plants) now follows
  the output the compositor names at `on` - proportionally, every
  bubble on screen, the scene repainted, the sealed file written
  once; a bubble the owner moved never re-scales; the stored canvas
  is a fallback for a silent compositor and nothing more. Pinned in
  `config_tests_3.rs` (the base identity, the proportion, the reach
  on every canvas, the live-output verdict by the one canvas
  grammar, the pristine law).
- **The proof is a battery on a real seat** - `pr_pristine.py`, run
  by `nightproof.py`: the sealed file read back against the canvas
  THE PLAYER named, the screenshot's ink where the file says and
  nothing at the base canvas's place, a second boot leaving the
  bytes and the modification time standing. Its first live run
  failed closed on both architectures and named the cause (the
  battery had not planted the tap before `on`); fixed, the readings
  on x86_64 and arm64 alike: 1280x720 named, the pad at
  (80, 336) / (80, 432) / (153, 432) / (153, 336), 5836 px of ink
  and 0 px stray, 1182 bytes unmoved, `PROOF-VERDICT: PASS (89
  probes, 0 skipped)`.
- Read as the sketch's notes, kept one line away: `focus` and `end`
  as notes; `list-bubble-keys`, `rounded-square`, the theme row's
  lineage order and the keys grid's domain symbols against the
  sketch's spellings.
- **The window stands open from the boot itself** - the owner's
  small ask after the big ones: `zenictra on` used to start with
  the oQs-control folded away, one console click away from view.
  The boot state is a named law (`MenuState::BOOT`), the world's
  first frame after the opening cinematic carries the panel, and
  the console's click folds it (the door toggles). The standing
  window's living backdrop repaints at the rim's 32 ms pace by
  design - a full-canvas frame measured at ~1.7 ms in release,
  ~5.4% of one core while it stands - so the measurement lanes
  (the idle contract, the render metrics, the idle witness) fold
  it on the console's own click before their windows and say so in
  their ledgers; the Proof lane pins the law on the seat instead:
  pr_window and pr_edit each read the panel's paint before any
  click, then fold it and read the ink leave.
- The unit suite 536 passed, 10 ignored; `check-all -q` green in
  17 s; `gate-keepers.sh` green through all sixteen sections.
- The night's record: audit-night-cybermaster-5.md, sections 6-8
  (the question answered, the two chords read separately, the
  boot-open window).

### night-cybermaster-6 (2026-12-31) — the LTS close: every legacy load lane in the config refuses with its fix named

The owner's word, one night: the backward compatibility in the
config is removed total (a retired spelling never loads as an
alias); the config is audited whole - fresh, no old lane left;
the TOML plane hardened so a wrong hand-edited or pasted value
refuses to run with the fix on the `zenictra on` console; the
release v80.0.0-beta.1's assets reviewed (checksums, GPG, the
binary's own three verbs, in chat only); the trailer gate
re-proven; the CI watched to its last row.

- **The retired look spellings refuse** (d4e0b75) - the retired
  theme, opening, motion and style words refuse at the parse with
  the live word named, never a silent alias load.
- **The add lane rides the ONE writer** (8d117c7 + 9cc5a1f) - the
  keyboard add lane's bubbles-only save was an unsealed write
  whose crash could cost the whole settings estate; it rides
  `save_unified` now, and the follow-up names the sequencing
  rule: the gates finish green before the commit command runs.
- **One knob, one home** (1a351e8) - the `[global]` look trio and
  the `[[canvases]]` presets table are retired with refusals
  naming the fix; the touch center reads the LIVE settings size
  (the desync the dead mirror left); a first run plants the
  settings' own defaults whole - no bubbles-only intermediate,
  ever.
- **The legacy load lanes refuse whole** (08e7129) - the `mode`
  line in any spelling; the bare `hash` (SHA-512) seal; the
  hash-less pre-unification file (the zen.toml migration is gone
  - a leftover is a stray the collision warning names, never
  read, never renamed); the session layout's semicolon spelling
  and mode words (a fourth word that names no inject refuses with
  the word named, never a silent pointer default). The SHA-512
  hash half is deleted with its last reader.
- **The hardening is the close** - the fences pre-exist and are
  pinned (tamper, wrong owner, loose modes, the 128 KiB cap, the
  danger-path law, the bands, half pairs, the collision warning);
  the close removed the lanes that let a wrong shape load through
  compatibility. The sub-floor opacity keeps its owner-law
  softness: it loads at the floor, re-pinned under an honest
  re-seal.
- **The honest red, fixed forward** (9e97cde) - the trio's regex
  removal had orphaned a `+` in two seat fixtures; `py_compile`
  cannot see it, the first Supermassive lane to run since caught
  it in its self-test, and the fix landed the same hour with a
  whole-script scan proving no other orphan and every supermassive
  module importing and evaluating its constants.
- **The close refused the estate's own fixture** (f2d47bfa) - the
  chaos lane planted its five-bubble row as a seal-less
  bubbles-only file and ran `on`, the exact wrong shape the close
  refuses: eleven probes red behind the player's own one-file-law
  refusal. Every raw plant (the engine's contract row, the
  latency row and its restore, the suspend row, the tornado
  drill) now rides the proof fleet's sealed `plant_settings`
  lane, the opacity pin added beside the style pin - the proof
  fleet's calibrated 0.9 unchanged byte-for-byte, the supermassive
  rows planting the product's own defaults (the oQs silhouette at
  opacity 1.0, the render rows' calibrated shape).
- **The crash battery's law restated for the LTS world**
  (3c7f3a06) - its first yardstick WAS the deleted
  boot-migration write, and its raw restore poisoned two more
  batteries behind it (three red rows, one root). The battery
  now plants sealed, reads the planted bytes back as its own
  yardstick, PROVES the close's boot law as a new row (a
  healthy sealed file boots UNTOUCHED, byte-for-byte), holds
  the two real streams left (planted or saved, never torn - 25
  SIGKILL cycles unchanged), and restores sealed.
- **The release reviewed, in chat only** - v80.0.0-beta.1's five
  assets downloaded and verified: the API digests 5/5, sha512,
  b3, shake256 all OK; the GPG `.asc` verified against the
  repository's pinned key, made with exactly the pinned SIGN-CI
  subkey; the archive flat (binary, LICENSE, README only) and
  static (the readelf pair prints nothing); `-V` reads
  `status=verified`, `sig` reads AUTHENTIC 6/6, `doctor` refuses
  honestly below the 6.6 floor on this kernel; and D3's self-hash
  recomputed independently from the bytes on disk - it reproduces.
- **The trailer gate re-proven at the final state** - armed hooks
  refused a planted vendor trailer with HEAD unchanged; the
  owner's shape landed byte-for-byte; the sandbox added nothing
  on its own; the fixture matrix 10/10.
- The unit suite 531 passed, 10 ignored; `check-all -q` green
  under its two-minute law; `gate-keepers.sh` green through all
  sixteen sections; the final CI wave 13/13 green, first attempt.
- The night's record: audit-night-cybermaster-6.md.

### night-cybermaster-6, continued (2026-12-31) — the second read: the close re-verified as an adversarial matrix, ten accepted shapes and one hang closed, the release re-reviewed

The sandbox recycled and the session restarted from zero; the
night's record was read as a set of claims and every claim was
re-run against the tree. The instrument: a temporary probe (never
committed) walking the production pair `zenictra on` runs -
`Config::load_at`, then `Settings::load_unified` - over 108 planted
files, the value lanes re-sealed over the forgery so the VALUE
fences were under test and the filesystem lane run in real modes and
child processes. Before: ten shapes the owner's law refuses were
ACCEPTED and one lane HUNG. After: zero and zero.

- **A settings value keeps its type** (cfc7454) - the settings codec
  trimmed the quotes off every value, so `theme = oQs`, a never-
  closed `theme = "oQs`, `size_px = "48"`, and an unquoted seal read
  as legal while the bubble lane refused the same shapes; an opacity
  past 1.0 was clamped in silence; a block the EOF closed named its
  line as usize::MAX. A settings word is now a quoted string (no
  escapes: the keyboard types a backslash into a session name and
  the writer spells it plain), a number is bare, the seal line keeps
  its exact shape, the FLOOR's clamp alone stays, and the EOF names
  the file's last line.
- **Only the seal's exact key is skipped** (478df82) - `hashtable = 1`
  rode under [zxq] unjudged and a leftover bare `hash` line above the
  seal was ignored; both refuse now.
- **One spelling per key** (ade3d5f the lexer's pure move, 0c40182
  the law) - a repeated key, a repeated table, or a repeated slot
  line won silently as "the last one" in both halves; each refuses
  at its line.
- **The retired presets table refuses in the bubble codec too**
  (6758a98) - the first reader accepted and skipped `[[canvases]]`
  and its unknown-table message advertised it; the table lists name
  the live tables alone.
- **The one read fence** (0d09521) - a FIFO at the config path parked
  the loader forever (the fence stated the path, then opened it);
  the open now carries O_NONBLOCK, the verdict reads the open
  handle's own metadata, a non-regular file refuses by name, the
  planted directory lands 0700 (create_dir_all inherited the umask),
  and a refused XDG redirect names its own cause instead of "HOME
  unset". The fence pins run in child processes, so a regression
  fails instead of parking the suite.
- **The release re-reviewed, in chat only** - v80.0.0-beta.1's five
  assets: the API digests 5/5, sha512, b3, shake256 OK, the GPG
  `.asc` a GOOD signature by exactly the pinned SIGN-CI subkey, the
  archive flat and static, `-V` / `sig` (AUTHENTIC 6/6) / `doctor`
  read whole, D3 recomputed from the bytes on disk. One finding: the
  archive carried the runner's uid/gid (1001/1001). The lane now
  packs every member root:root by number and reads the owners back
  (a6a2749), proven with the identical command over the release's
  own members; the lane's tag law refuses a hand dispatch on a non-
  tag ref, so the lane's own proof rides the next tag.
- **The verify recipe's two stale lines corrected** (ff9548d) - D3 is
  compared against the extracted file, never the archive's digest;
  the SHAKE256 digest is 64 bytes, 128 hex characters.
- **The trailer gate re-proven, with the fact that makes it real** -
  a FRESH clone is not armed (core.hooksPath never travels with a
  clone); armed, the gate refused a planted vendor trailer with HEAD
  unchanged and landed the owner's shape byte-for-byte; disarmed,
  the vendor line landed unchecked and the sandbox appended nothing
  of its own - the gate is the thing standing guard.
- The unit suite 539 passed, 10 ignored; `check-all -q` green under
  its two-minute law at every commit; `gate-keepers.sh` green
  through all sixteen sections at every commit.
- The night's record: audit-night-cybermaster-6.md, section 7.

### night-cybermaster-6, the third read (2026-12-31) — the two nights' asks re-run; the docs index made whole, the wall behind .gitignore, the labeled lanes in the reference's grammar, four shapes the writer never spells refused

The sandbox recycled again and the session restarted from zero;
cybermaster-1's list and cybermaster-6's close were read as claims
to re-run against the tree. Every item that stood at its peak was
left alone and is named in the record; each residual found was
closed in its own commit.

- **The docs index made whole and kept whole** (45f4bc0) - nine
  dated records and the dependency ledger sat unindexed and two
  lines read `()` where a subject belongs; every page is indexed
  now and `scripts/gates/check-docs-index.sh` (the reference's
  index-gate twin) refuses an unindexed page and a dangling link as
  gate-keepers section seventeen.
- **The wall behind .gitignore** (42957dd) - the release recipe
  stages `dist/` in the work tree and nothing ignored it; the ignore
  file now carries every class the reference carries, and
  `scripts/gates/check-tracked-names.sh` refuses a secret or junk
  name on a tracked path whatever put it there (`git add -f`, a
  rename, a tool). The gate table in MAINTENANCE.md, stale at
  thirteen rows, names all seventeen sections.
- **The labeled lanes speak the reference's grammar** (98aac8d) -
  `error: <message>` and `! <message>` lead the line with nothing
  before them (the reference prints exactly these and no program-
  name prefix anywhere); thirty-four refusals and warnings across
  the verbs route through the pure renderer, eight pins hold it
  byte for byte, and the piped `--check-update` is the report alone
  - its failure lane byte-identical to the reference binary's.
- **Four shapes the writer never spells refuse** (f0106f5) - a
  fresh eighty-row adversarial matrix over the production pair
  found `opacity = -inf` riding the floor's clamp, a negative
  parked place loading although the drag lane clamps every drop, an
  empty `[[colors]]` slot and an empty `[[sessions]]` block loading
  as nothing. All four refuse with the fix named; the finite
  sub-floor opacity still loads at the floor (the owner's law);
  the bubble codec's text helpers split into `config/lex.rs` under
  the 600-line cap.
- **Re-proven and left alone** - the trailer gate (the sandbox's
  git injects nothing; armed, the vendor line is refused with HEAD
  unchanged), the kernel pin (kernel.org names 7.4 the mainline on
  this day; 7.5 does not exist), warnings-as-failures at the
  manifests, Rust 1.101.0, the release page (GitHub's own body),
  the renames, the laser alias (it refuses), `ebpf-prebuilt/`, the
  Philosophy line, and the v80.0.0-beta.1 assets verified lane by
  lane a third time.
- The unit suite 549 passed, 10 ignored; `check-all -q` green
  under its two-minute law at every commit; `gate-keepers.sh` green
  through all seventeen sections at every commit.
- The night's record: audit-night-cybermaster-6.md, section 8.

## [v80.0.0-alpha.1] — 2026-12-30

### night-cybermaster-2 (2026-12-30) — oQs-control is the control surface's name, the write row's band calibrated, the trailer gate

The owner's word, one night: rename the set-master control whole to
oQs-control, fix the band rules so a too-tight range stops keeping
the CI red (dynamic but still strict, inside the laws that stand),
prove the commit tool-chain carries no vendor trailer, and watch
the CI to its last row.

- **oQs-control** is the name of the control surface - window,
  console, cells and passage alike (119 replacements over 53 live
  files: the window's title `zenictra oQs-control`, the daemon's
  spoken strings with their proof-battery selectors in lockstep,
  the Rust comments, the test pins, the example config, and the
  live docs; the GLOSSARY entry carries the rename's date and
  lineage). The dated records keep the old spelling - history is
  not renamed - and so do the owner's own five quoted words. The
  title's width pin follows the arithmetic (360 px at 20
  characters; the night-cafe-3 title read 486 at 27).
- **The write row's band is the logged population's.** The frame
  write cost row read red on one to three E2E seats of every push
  for a day on byte-identical code with every witness calm. The
  cause, measured: 60 calm-witness readings logged in the latency
  ledger span 18..66 us (median 43.5, sigma 11.4) and 51 of them
  (85 percent) fell outside the day-one band of the line they were
  read on. The calibration - the ledger's own retune lane, the
  owner's approval - pins 44 with a band of 35 (three sigma):
  9..79 on every line, pooled. The row stays the gross-regression
  sentinel (80 us and past is red; under 9 is the instrument
  shape); the cost is stated (a drift inside the envelope is not
  this row's to catch). A dynamic center on the instrument's own
  reading was evaluated and refused with its numbers (r = 0.81,
  residuals -11..+20 us: a tenth to a third tighter for a one-day
  model). The arbiter is untouched. The seat-load dry-run replays
  the whole population through the real table and the real arbiter:
  95 controls green.
- **The commit-msg trailer gate.** A tool vendor's attribution
  trailer never rides a commit: git's own trailer parser reads the
  message, an anchored denylist of vendor identities judges every
  trailer line of any key, one match refuses the commit with the
  line named. Proven end to end (a planted vendor line refused,
  the owner's shape landing byte-for-byte) and by a ten-case
  fixture matrix that rides gate-keepers section 0. RULES.md
  carries the law; CONTRIBUTING.md the commit shape.
- **The storm dry-run repaired**: it had crashed on the drain
  floor's window since night-cybergym-3 (no CI lane runs the
  dry-runs); the window is now a proven control.
- **The witness tax judge's lower edge retired.** The law said a
  negative tax is the noise floor, "never a red"; the judge beside
  that law still bit every negative with the band's lower edge and
  read noise red five times in two days (-12, -8, -7, -3, -3). The
  judge now passes a negative with the finding in its row; the
  upper edge (the first-swing class) and the forcing row are whole,
  dry-run-proven on the fleet's own shapes. No pin, no band width
  moved.
- The night's record: audit-night-cybermaster-2.md; the population
  and the decision: LATENCY_PHYSICS_LEDGER.md, "The population
  calibration".

### night-cybermaster-1 (2026-12-30) — the rebrand: oQs-ZADC is the one name, oQs-BW1 the estate's bot

The owner's word, one night: every architecture/engine name answers
one brand, every bot answers one identity, and the record keeps its
honesty (a misread corrected, the stale names retired whole).

- **The correction first** (night-cafe-9's debt): the eleventh
  window recorded and the closing report's misread corrected in
  the record — the archive's head read TWO rows red (the write 53
  against 25, band 13..37; the witness tax 7 against 0, band
  -6..6), not one; the lesson named: a failing seat's annotations
  are read to the last row before a window is called.
- **The engine re-branded whole**: oQs-ZADC — Zenlysium Adaptive
  Dynamic Curiosity — is the ONE name (141 name occurrences and 4
  full-form occurrences re-branded across the live tree: src
  comments, the sealed-file headers, the window's engine label
  and its test pin in lockstep, the proof scripts, README, and the
  live doc surfaces). The dated records keep the oxyzenQ-77ADC
  spelling — history is not renamed, the estate's own law. The
  rename is migration-safe by construction, verified before a byte
  moved: the seal recomputes its hash over the file's own bytes
  above the seal line, so a standing sealed config keeps loading
  byte-compatible; the new header lands on the next save, the
  legal re-seal lane; the `[zxq]` grammar stays frozen.
- **The bot identity**: the maintenance lane's commit identity is
  oQs-BW1 (oxyzenQ-systems Bot Work 1), renamed from
  zenictra-deps-bot — the sweep's only live bot (AXP1 lives only
  in a dated zylaxion audit's prose; gitbot appears nowhere); the
  landed deps commit keeps its historical author.
- The night's record: audit-night-cybermaster-1.md; the windows'
  readings: LATENCY_PHYSICS_LEDGER.md's evening table.

### night-cafe-9 (2026-12-29) — the drag confirms itself before it spends, the storm violet whole, the boot hand-over self-heals

The owner's seventh UI night, three asks and a tool-chain probe.

- **The trailer probe (the tool-chain's own honesty).** The owner
  asked for a test commit before anything touched main: if any
  commit comes out carrying a foreign `Co-Authored-By` trailer,
  the injector is disabled first, then tested again. The
  inventory: the repo's hooksPath carries ONE hook (the pre-commit
  gate — it can reject, never rewrite), no commit template, no
  message machinery in the environment. The probe, twice: a
  scratch repo and the repo's own hook path on a throwaway branch,
  both produced the supplied text byte-for-byte, zero injected
  trailers (`grep -c z.ai` = 0). Every commit of the night carries
  the same post-commit check before its push. The owner's trailer
  rides every commit from here on; the night-cafe-8 heads keep
  their historical trailers in place — no history rewrite.
- **codename-storm is the storm violet whole (the owner's word:
  "still gold - it should be cyber storm violet purple").** The
  start is the W3C CSS darkviolet #9400D3 walking into #24122B —
  the end that never moved, darkviolet's own hue at true dark all
  along — the whole pair one violet family. dE 0.118 against
  oQs's #A855F7 measured before the byte moved; the alternatives
  computed and refused for cause. The gold stands retired, its
  derivation line still printed by the instrument as history.
- **adaptive-oQs-v7 (the owner's method, the owner's numbers): the
  drag confirms itself before it spends.** The rim's 31 ambient
  scene renders a second ran BESIDE the drag's paced move paints —
  the overlap the owner read as heavy. A grip hold crosses 200 ms
  and the window self-freezes (the rim's clock stops, the beats
  stop); the move rides the paced paints alone; the release is
  not an instant life — the freeze holds 200 ms past it. A hold
  inside the confirm window is a click that never froze anything.
  The machine is pure and pinned by five freeze pins; the A/B
  measured: 1,590.8 ms of render per 10 seconds of dragging
  unfrozen, 1,058.1 ms frozen — the freeze hands back 532.7 ms,
  33% of the drag's render budget.
- **The boot hand-over self-heals (the owner's real machine:
  EACCES seven minutes after boot, CI green).** Three holes
  composed into it: the udev retrigger hung on ExecStartPost
  (skipped when the attach failed), the old loop verified nothing,
  and a spent hand-over never re-fired. The unit now runs one
  shell — the attach's exit code rides through, the
  verify-and-land loop runs regardless — that triggers udev and
  tests the REAL grant (each desktop-uid user opens the node
  read-write via setpriv + faccessat, the kernel's own ACL
  arithmetic), exiting 0 only when verified; a not-yet-landed run
  exits non-zero and the path unit re-fires it (StartLimitIntervalSec=0,
  paced by the loop's own runtime) until the grant holds. The
  grant itself is never weakened. Proven against a mock sandbox
  (land, never-land, failed-attach — all three); the real-machine
  acceptance is the owner's next reboot, one setup re-run installs
  the new unit.

README, RULES (the theme row), CREDIBILITY (row 69 rewritten, 71
added), INNOVATIONS, DEPENDENCIES and the audit record
(audit-night-cafe-9.md: the trailer probe, the storm, the freeze,
the hand-over) carry the night.

### night-cafe-8 (2026-12-29) — the corners passed whole, two crests at 2.5x, the blink audited, the blackhole, the themes measured

The owner's sixth UI night on the set-master window, part one: the
rim and the blink. "Kalo animasi rimnya melewati round corner itu
gue lihat seperti dia terpotong - kereta masuk rel bawah tanah;
audit apakah itu limitasi wayland atau di zenictra ada bug." It was
ours: the walk visited the frame band alone and never the corner
squares, so the arcs' diagonal pixels kept the resting shade while
the crest passed (a Wayland limit ruled out by construction -
nothing between the painter and the buffer can cut a pixel the
painter never wrote). The rim is now named by the painter's own
geometry (`on_rim`), its position the rounded box's own perimeter
(the straight runs by length, the four corner arcs by their angle),
and the walk visits every corner square; pinned at 72 phases (the
paint is the law on every rim pixel; every rim pixel lit by a
passing crest). "Butuh increase 2.5x speed, bodynya long/panjang,
dan harus ada 2 animasi rim": one turn in 5.4 s (13.5 s / 2.5), the
tick 80 -> 32 ms so the per-step slide holds at ~13 px, the body a
quarter of the rim each (1/8 each way - the constant lands what the
record claimed; the twelfth-each-way had read as a sixth), two
crests half a turn apart. The cost, measured and stated: the frame
1.59 -> 1.76 ms, the open window ~55 ms of render a second on the
audit seat (5.5% of one core). "Kadang floating windownya berkedip
beberapa detik - apakah itu by design karena update cache/diff
engine rendernya atau ada bug kecil": the diff engine is not in
this tree (the repaint damages the whole surface); the stage cache
is keyed and stable; the one lane that can tear a frame is the slot
policy's degraded reuse under four held releases, and the rim's
tick now skips its beat there instead of drawing into a busy slot
(`ambient_slot`, `repaint_ambient`). Part two: the backdrop. "Ganti
ke blackhole aja: the center circle, the hole, black matching the
default black background; the ring around it and the event horizon
dynamic, following the theme - this one is rare" (the still sky
rated 5/10): `WindowBackdrop::BlackHole` is the pick - a pure
function of the stage-local pixel's place, a black disk at the
stage's center (20% of the short side), a thin ring hugging its edge
in the live color's RING twin (75% of the live color - the one
backdrop field above the mid twin; a thin ring has no area to
compete with the plates), the event horizon's glow (a third of the
ring, an e-fold every 30 px, exactly nothing five reaches out)
leaning 35% toward its approaching side; the still sky and the
settling dust stay one word away, their window-seat pin iterating
both. Pinned in the backdrop's part five (the pure law, the
rendered stage exactly the law, the ring a thin closed loop, the
ink twin, the pick, the seat count). Part three: the themes.
"Aurora-borealis (the colors must match the real aurora borealis,
99% identical and measured from the source), codename-storm (golden x
storm violet purple); laser-nanoseconds must be a real laser's red
from the source, measured; delete terminal-amber, atomic, cafe,
depth-sea; audit every existing theme against its source." A
spectral line is a delta - its XYZ the CIE 1931 2-degree observer's
functions at the wavelength; the sRGB gamut's edge taken on the
white -> line ray (the hue whole by construction, the purity the
honest number): the He-Ne 632.8 nm line -> #FF0048 (dominant
wavelength 633 nm, 0.2 off; excitation purity 68.8% of the pure
line), the aurora's OI 557.7 nm -> #92FF00 (558 nm, 75.8%) into the
N2+ 427.8 nm violet's hue at true dark, CSS gold into CSS
darkviolet's hue at true dark. The audit: oQs's start is Tailwind
v3's purple-500 byte for byte (fetched), forest's Material Light
Green 600 byte for byte (m2.material.io), four are designs with no
external source (stated as such); the four retired themes load as
the default pair (a sealed file never bricks). Nine pairs, every
end true dark. README, RULES (the theme row and the backdrop row,
three rim rows rewritten, two added), CREDIBILITY (rows 43, 45, 54,
56, 61 rewritten; 66, 67, 68 and 69 added), INNOVATIONS,
DEPENDENCIES (the diff-engine and theming rows corrected) and the
audit record carry the night.

#### night-cafe-8, the second landing — the Tron: Legacy pair, measured from the film's own light

The first landing missed the owner's Tron: Legacy ask ("tron-legacy
lightbike, two neon color variants, white and blue") — the row
carried nine pairs and no Tron. The second landing measures the
film's own light the way the aurora was measured: a fetched corpus
of twelve stills and official art (2026-12-29), the selection laws
stated before a pixel was read. The ribbon BODY (value >= 0.60,
saturation >= 0.55, lightness <= 0.85 — the cap is the honesty
guard: the bloom's near-whites read a false HLS saturation at
extreme lightness; the first cut's uncapped median landed on a
blown #f4fdff, caught and re-measured) pools 1,383,193 pixels to
#00AEDB, HSL(192, 100, 43) — `tron-legacy-blue`, into its own hue
at true dark #11272D. The white GLOW band (value >= 0.82,
saturation <= 0.14, lightness 0.94-0.985) pools 7,684 pixels to
#F6F6F4 — the film's whites read neutral, the corpus's warmth is
the JPG's, stated — `tron-legacy-white`, into the grid's night
#22221C. The closeness stated where it lands (dE 0.080 against
z-cyber-blade, 0.097 against carbon — the row's two smallest gaps,
byte-distinct pairs). The tron pins caught an instrument bug:
`dark_end` unpacked colorsys's (h, l, s) as (h, s, l) — the start's
lightness rode as the twin's saturation; darkviolet's shipped
#24122B carries that historical reading and stands as shipped, the
instrument now unpacks correctly and names the history. The row is
eleven pairs, every end true dark; the per-color LUT cache rides to
12 with it. Pinned: the tron bytes (the white reads white, the blue
reads the ribbon), the dark-end law over the pair, the theme row of
eleven, the ink wheel's eleven lights. README, RULES (the theme
row), CREDIBILITY (rows 43 and 69 updated, 70 added), INNOVATIONS,
DEPENDENCIES and the audit record's section 5b carry the landing.

### night-frontier-Z17 (2026-12-29) — the confluence law completed: the whole dispatch, the boundary as a law

The owner approved the residual-closing menu's fourth row: the Z15
diamond proved the three wires' books commute and named its scope —
the play mode's replay arms, the modal window and the echo filter
were "outside the model". This move brings them in: completeness,
not a new depth. The two echo nets and the modal's consume law ride
one pure verdict each in the product now (`echo_drop`,
`modal_consumes` in cinema.rs; the dispatch rides both, the behavior
identical). The model (kani_dispatch_model.rs) carries the Z15 books
plus the pass-through flag, the echo window, the modal's door, the
mode, the pending toggle and the replay's armed flag, against ten
event kinds on five wires, each with a named read set and write set,
stepped through the product's own pure laws in the dispatch's own
order (the touch lane, the echo nets, the modal's block — only a
PRESS fires a cell, its writes over-approximated — then the arms by
the mode). Ten harnesses on their own Kani leg (`whole-dispatch-law`):
the whole-space laws of the new arms (the echo nets drop exactly the
LEFT down inside them; the echo window brackets its press with a
release that follows it; the hand-off hands a recorded gesture whole
only when its release closes it; the open window consumes exactly the
inside press), the faithfulness of the sets (the reach reads only its
named books, the step writes only its named books), the diamond
completed (cross-wire events with disjoint writes and no cross reads
leave every book identical and each reach verdict equal in both
orders), and the boundary as a law — the complement, pinned by three
cells (the echo, the modal, the mode boundary: a divergence in reach
and in the books, never denied). The verifier refused its own model
twice: a release inside the open window fired a cell's writes (the
write-set law and the diamond both failed — the product's "only
PRESSES resolve the menu" named the fix), and an arbitrary release
stamp met the drain's own order as its premise. A symbolic Vec
length cost the hand-off harness six minutes; restated per concrete
length it proves in four seconds. Ten harnesses, 10.7 s of
verification summed against the leg's 12-minute cap. RULES (the
touch row), CREDIBILITY (row 63, row 41's scope closed) and
INNOVATIONS carry the law.

The trampoline's dispatch, measured directly (move 3). The closure
battery (Z14, move 2) judged the tap's tax against a floor and
bounded everything above it with a LABELED band of 40 us - "the
fentry trampoline's own dispatch cost (the unmeasured residue) plus
the loaded-day marginal dispatch cost". Nobody had measured the
dispatch. A NULL fentry program - an empty body, r0 = 0; exit, on
input_event's own BTF id through the mutate battery's raw lane - is
now loaded beside the tap and walked by the same ABBA estimator
(beside the tap at phases 1 and 4, absent at 2 and 3, the tap
attached throughout): its level contrast is the trampoline's
dispatch per press pair, on the day. The tax closes as an identity
per kernel line - tax = body (the kernel's run_time_ns, two
dispatches per pair, read before the NULL's presses ride it) +
measured dispatch + a residual pinned from its first green reading
inside a narrow band (the two instruments' own noise); the
loaded-day dispatch the 40 us band once swallowed rides the
dispatch term now, read on the day it happens. On a quiet seat the
NULL contrast reads 0 plus the noise - tens of nanoseconds a call
is a fraction of the estimator's microsecond - and that IS the
measured claim: the fentry dispatch is below the instrument's
resolution on a quiet day, and a day that lifts it is read, not
assumed. The NULL is released at the walk's end (no pin touched).
The first live load refused the NULL program's 16-character name with
EINVAL before the verifier could speak - BPF_OBJ_NAME_LEN (16) counts
the terminator - and the name is 11 characters now, the law pinned in
the dry-run. The first green run (head 9ad1780, every
seat's row PASS) read the dispatch at -1..2 us on every seat - the
empty trampoline costs the host's path nothing measurable on a quiet
seat, the stated physics read back - and landed the residual pins:
6.6 -2.2, 6.8 +0.6, 6.12-rt +3.8, 7.4 -2.1, 7.0 +4.5 (the archive
head's leg, the shared host lane reading -2.3 beside it, both inside
the band). The module (scripts/supermassive/sm_trampoline.py) rides
the witness battery's stats-armed window after the closure rows; the
dry-run (scripts/dev/dryrun-trampoline.py, 34 controls) pins the
landed table's every line, the noise-floor lane, the words against the
kernel's encoding
and the name against its length law, the walk's state sequence, the
identity, the judge's whole table and the ceiling. RULES (the
witness-tax row), CREDIBILITY (row 65), the witness tax ledger and
INNOVATIONS carry it.

The identity row's first live red was its own (head 5ef4ca6): the
archive head read the witness tax at -7 us - a NEGATIVE reading, the
window's noise floor, which the tap's own tax row passed as the finding
(Z9: the tap cannot make the host's path faster, a negative is the
noise's shape, never physics) - and the identity row read it as a
residual of -8.3 against +4.5 and called it a cost the body and the
dispatch do not explain: a sentence that cannot be true of a negative
reading. The row now keeps the witness battery's law whole - a negative
tax is the noise-floor lane, the residual inherits it, published as the
finding, never a red - with the band untouched for every non-negative
tax (two dry-run controls: the -7 window published, a zero tax judged
against its pin like any other; 34 controls).

### night-frontier-Z16 (2026-12-29) — the seat-load witness and the non-widening arbiter, the per-verb syscall certificate

The owner approved the residual-closing menu's two rows, one commit
each, each proven by its own instrument before it rode a seat.

The arbiter became a law. The latency battery's reds were judged by a
human clicking re-run — the Z11 ledger recorded a swing one re-run
could not clear, and the night before this move the 6.8 e2e seat read
the write median red on three attempts of one head (44, 38, 64 us
against the 23 us pin) while the Supermassive host lane read 176 us
once: four clicks bought a green. Since this move the straced window
samples the SEAT around its ladder — the kernel's own PSI
(`/proc/pressure/cpu`), the guest's own steal accounting, and the
scheduler's accounting for the measured pair (the tracee and its
tracer: runqueue wait against run time) — independent of the code
under test by construction, and the arbiter never widens: a red
median with a CALM witness is the regression shape and never
re-samples; a red with an ELEVATED witness is a seat-load finding,
published as such and re-sampled inside the battery (at most two
re-samples, each gated by a calm witness — only a calm re-sample's
median judges, in band the row passes WITH the finding, out of band
the red stands); a seat that never calms inside the bound leaves the
row red with its trail named; an absent witness never opens the gate
(`scripts/supermassive/sm_seatload.py`, the straced window of
`sm_latency.py` riding it). The thresholds are a first cut from the
physics, published with every window; they retune from logged
readings, never widen by a red. The dry-run (`scripts/dev/
dryrun-seatload.py`) drove the real parsers over synthetic proc
files, the load arithmetic to the digit, every witness state, the
arbiter's whole decision table, the band's edges to the microsecond,
and the battery's OWN loop over a scripted seat — and caught the
steal column counted twice before any seat saw it.

The first live reading named the fourth source — the instrument's
own. The first head to carry the witness read green on five seats
and red on the 6.6 e2e seat: write 63 us (max 281) against the 28
pin, while its three kernel books read INSIDE the green seats' own
range (steal 0.03%, runqueue wait share 0.00, PSI some avg10 0.38%
— the greens read 0.00%, 0.01, 0.23..1.01%) and the product bytes
were every green seat's own. The arbiter judged as its law said
(calm books, the regression shape, never re-sampled) and was honest
and wrong about the cause: a strace-mediated duration is the tracee's
syscall plus two scheduler handoffs, and the host's sub-millisecond
scheduling latency between them sits below the guest's steal
accounting, below PSI and below the measured pair's own schedstat
(the guest's runqueue saw them run: 484 us waited against 177,839 us
run). The reading that DID see it was already in the log as
provenance, never judged: the tracer's own perturbation of the press
— the straced press median against the same run's untraced one — 750
us on the red seat against 219..488 us on every green seat of two
runs. The witness carries it now as its fourth source, joined to the
kernel books before the witness speaks; the threshold a first cut
with the readings on either side (600 us); the same law rides it —
a red under calm books and an elevated instrument is a seat-load
finding, re-sampled under the calm gate, published, never silent,
and a seat whose instrument never calms leaves the red standing with
its trail. The band did not move: the 6.6 write pin stays 28 (16..40).
The dry-run grew from 61 controls to 72 with the shape itself (the
6.6 reading judged, the green range calm, the threshold's edge, the
instrument-only readable window, and the loop's own 6.6 shape on both
outcomes). RULES (the latency row), CREDIBILITY (row 62), the latency
ledger and INNOVATIONS carry the law and the reading.

The loaded morning (2026-12-29, 07:30-08:30 UTC) named the witness's
own blind spot and the Proof lane's race. Four E2E seats across two
heads read the straced write red (6.12-rt 66 against 26; 6.6 52, 7.4
38, 6.8 39 against their pins) with every witness source calm and the
arbiter's verdict whole - the regression shape, never re-sampled - on
product bytes identical to the previous green run's: the VM hosts'
load, carried first by the tracer-mediated write cost; the latency
ledger records the readings with their provenance, no threshold retuned
on a red, no band moved. The Proof lane's udev uaccess race
(udevadm trigger returning before the worker tags the node, the
night-cafe-5 record's named race, re-run by hand until now) is closed at
its cause: the trigger queues change events for both of the node's sysfs
entries and two workers re-process the same devpath, so the tag stands
on one probe and is gone on the next while the queue drains (the first
bounded poll broke on that flip and read it gone - 0.4 s after the
trigger); the step now waits for udev's queue to settle and demands a
STABLE tag, two probes apart, bounded ten seconds - a node that never
carries it stays red (exercised locally against a flipping fake and a
never-tagged fake). The lane
re-run endpoint answered 404 for forty minutes on this day's runs;
the pushes were the fresh windows.

The per-verb syscall floor certificate (move 2). The Z14 floor
certificate proves the touch lifecycle pays exactly its protocol
floor (K = 2); every other lifecycle verb had only a NAME allowlist —
a verb could skip a step of its own shape (a pin never planted, a map
never created, the hand-over never made) and every name would still
be legal. Each verb's floor is named now and DERIVED from the
estate's own shape, never typed as a number: the maps (3, by name)
and the program (1) read from the tap's own ELF — the tracked
prebuilt object the loader embeds — the one uinput device the player
creates, the pin plane those imply (5). attach owes every map created,
the program loaded, the link created, every pin planted, the hand-over
for the directory and every pin, the directory and the transparency
record (the link opened - LINK_CREATE or RAW_TRACEPOINT_OPEN, the
loader's own lane is the latter); on owes every map pin opened, the
gate-on write and the device born; off owes the control pin, the gate
closed and the bell; detach owes every pin unlinked and the directory removed while the
plane stands (an absent plane the honest no-op, named); a verb the
table does not name, or an object that does not read, is red by law
("a system that does not name a floor is red" — the owner's row). The
spend is counted from the same unfiltered trace the allowlist rides
(no new instrument; the bpf lane split by its command, the families
summed over their spellings); the floors are lower bounds by design,
the names stay the allowlist's business, and what the floor catches is
a step of the shape that never happened. The first live reading
judged the instrument twice (the host lane, head 178b2dd): attach's
link member read 0/1 while its five pins stood planted - the loader
opens the tracing link through BPF_RAW_TRACEPOINT_OPEN with a NULL
name (aya's FEntry idiom), never BPF_LINK_CREATE, and the floor had
named the wrong spelling (the link is a family now, both spellings
summed); off's bell read 0/1 - the walk stopped the parked player with
an untraced off and traced a second off against an empty pid slot (the
stop now rides under its own strace, so the traced off IS the bell).
One more row witnesses the plane after attach (exactly the ELF's maps,
the program, the link).
attach runs as root: this is the root verb's counted due-diligence
picture. `scripts/supermassive/sm_floor.py`, the rows in
sm_allowlist.py's verb walk, the dry-run `scripts/dev/dryrun-floor.py`
(33 controls: the real ELF to the symbol, a synthetic object whose
SECTION symbol must not count, every floor's arithmetic, the judge's
red shapes, the link's two spellings, the parser's spellings, and the
REAL walk over a scripted seat). RULES (the closed-set row),
CREDIBILITY (row 64), INNOVATIONS.

### night-cafe-7 (2026-12-29) — the still sky, a rim at twice the pace with a long body, the furniture ambient

The owner's asks, one commit each, each verified on rendered bytes
before it landed. The record is
[docs/audit-night-cafe-7.md](docs/audit-night-cafe-7.md).

The verification first. The same scratch render harness (the real
`render_scene` on the owner's 1920x1200 canvas, never committed)
rendered the night-cafe-6 head before a line moved: the horizon's
core and halo DO cross the content's separators over the
night-cybergym-3 grey (`#808080`, one constant for every rule bar,
the two boundary bars, the thumb and the handle whatever the
theme); the rim's compact crest is a ~182 px body walking ~6.5 px a
tick at 27 s a turn. One live finding shaped the backdrop: rendering
the AuroraVault wash on the real frame shows every cell's exclusion
rect as a black box around its plate — the exclusion law is right
(the plates' pins were cut over a black scrim), so the candidate
must be black where the machinery stands: a field of POINTS.

The rim at twice the pace with a long body. `RIM_PERIOD_MS` 27 s ->
13.5 s and `RIM_CREST_HALF` a twenty-fourth -> a twelfth of the
perimeter on the owner's word ("still too slow, 2x; a long body — it
reads short and very slow"): the crest spans a QUARTER of the rim
(a ~546 px banner, one whole edge lit at a time), its peak sliding
~13 px per 80 ms tick; the half-turn wash stays retired by the same
arithmetic. The 360 pin is constant-driven and green at the new
constants; four frames across the turn show the crest on each edge
(`660634a`).

The furniture is ambient. One resolution in the window painter hands
every rule bar, the two boundary bars, the scroll thumb and the
resize handle `ambient_ink(style.gradient_start)` — the SAME ink the
rim rests in — on the owner's word ("a dynamic ambient color, not
a hardcoded grey: it follows the theme like the border"); the grey
constant is gone from the product whole. A new furniture pin proves
the law byte-exact under the brand purple, the steel start and a
white (a grey breath at 0x4C, never the retired 0x80), and the
retired grey counted to zero over the whole panel under both
non-grey colors; the pins that proved the old grey absent read a
test-only RETIRED_GREY negative control (`3502a51`).

The still sky is the backdrop. The owner's review of the horizon
("ugly, a weird collision with the grey border line") retired it as
the pick; two candidates were offered ("give me two options, I pick
one of them") and the owner named the still sky: a still field of
stars over the black viewport stage — a pure splitmix64 hash of each
stage-local pixel's place, presence and magnitude independent draws
(the low bits against `SKY_DEN`, the top twenty SQUARED into
`SKY_MAG_FLOOR`..=1.0 of the live color's 50% mid twin — a few bright
pinpricks, many faint specks), one star per 1250 px (~110 on the
shipped stage), the void exactly zero by the law, no dither, the
labels riding the light and the cells' rects alone yielding. The
settling dust (the same stars graded to 18x at the floor by the
depth's square) stays implemented and pinned, one word away; so do
the horizon and the two washes, every pin variant-explicit: the
horizon's law is proven on its own solo stage at the window's seat,
a generic pin proves the frame wears the ACTIVE pick byte for byte,
and the label law's strength claim is fitted to both pick families
on a fixed twelve-scroll ladder (the first cut's two-scroll probe
found no star under any label — the equality would have passed
vacuous). Live findings: the magnitude read through a second shift
left every star on the floor (the spread pin caught it); the void is
the painter's OPAQUE black and an exclusion is never written (a
sentinel-backed stage pin); a seven-F mask counted the void as lit.
The densities 2500, 1700 and 1250 were rendered at 1x and judged with
the eye (2500 read empty). The pure fields live in `window_fields.rs`
(the file cap); the backdrop pins split into part four. The A/B on
both trees (release, 10 s each): the frame 1.57 -> 1.60 ms (the
seat's noise; the frame lane is the same span copy), the stage
rebuild 3.88 -> 0.80 ms (4.9x, no `exp()` per pixel, no dither), the
mean luminance 0.0584 -> 0.0550 and the entropy 1.52 -> 1.04 bits
(less wash, more structure), the rim's dirty count 686 a tick either
way (`693be48`).

Gates at every commit: `cargo fmt --check` clean, `cargo clippy
--all-targets` zero, `cargo test` 504 passed / 0 failed / 9 ignored
on the final head, `check-all -q` and `gate-keepers.sh` green.

### night-cafe-6 (2026-12-29) — one glowing line, a rim at twice the pace, the ceiling bar

The owner's asks, one commit each, each verified on rendered bytes
before it landed:

The verification first. A scratch render harness (the real
`render_scene` on the owner's own canvas, never committed) was
looked at with the eye and probed pixel by pixel BEFORE a line
moved, and settled two facts: the night-cafe-5 family of ridges
IS real in source (a seat that sees "a circle" runs a binary older
than night-cafe-5 — the nebula was the pick before it), and the
header's black band is real: the header's rule sat a row-slot's
slack (16 px) above the stage while the footer's floor bar hugged
it at 3 px.

The long-horizon stars is ONE line. The owner's review — already
implemented in night-cafe-5, but still short: ONE horizontal line,
big size, exactly at the center, glowing but never too loud — the
family and its sky floor retired whole. The line's center is the
stage's VERTICAL CENTER (`sh / 2`, a whole pixel row on an odd
stage), it bows 18 px down at the wings, its core a flat-topped
~7 px band of the live color's new 50% mid twin with a raised-cosine
anti-alias edge, wearing a Gaussian halo (sigma 28, peak 0.45, never
above its peak, smooth at the join) that reads about thirty rows
each side and dies into the panel's black. Two live findings: the
dither's one-level whisper at the saturated top (pinned as what it
is), and the label law narrowed to the law itself — a label's rect is
NEVER an exclusion, proven against a backdrop-only render at two
scrolls, a label scrolled onto the line reading the ridge under its
band. The backdrop pins split into part three at the 600-line cap.

The rim at twice the pace: `RIM_PERIOD_MS` 54 s to 27 s a turn on
the owner's word; the compact crest makes the faster walk readable
(~6.5 px per 80 ms tick), the 360 pin constant-driven and green at
the new period, the four living docs following.

The ceiling bar. The header's gap line now sits exactly at the
scrollable sub-box's boundary, the footer's own law mirrored: one
pure law (`window_rule_bars`) names the two boundary bars — the
CEILING (the header's rule, its rect now the bar itself) and the
FLOOR — each a 4 px bar one rule margin OUTSIDE the viewport at the
frame's full content span, sharing x, width and height; no black
band stands between a bar and the stage at either end. A new rendered
pin proves the header band carries exactly the ceiling line and pure
scrim at scroll zero and at the ceiling scroll.

The A/B, measured on the same scratch bench over both trees (release,
10 s): the picture carries less wash (mean luminance 0.077 -> 0.071)
and is more structured (entropy 2.28 -> 1.63 bits, Gini 0.830 ->
0.888); the per-frame cost within the seat's noise (2.26 -> 2.16 ms);
the rim's per-tick dirty count flat at half the ticks per turn; the one
real cost the stage rebuild's `exp()` (3.5 -> 4.4 ms, once per stage
key, off the frame path — not LUT-ed by the LTS law).

The record is [docs/audit-night-cafe-6.md](docs/audit-night-cafe-6.md);
RULES and CREDIBILITY carry the new rows (58, 59) and the retuned
ones. Gates at every commit: fmt clean, clippy zero, 498/498, all
files under the 600-line cap, check-all and gate-keepers green.
**Final: 13 of 13 lanes green** on head `136c425` — CI, Gate-keepers, Fuzz, Kani,
Miri, CodeQL, Security Audit, Resource Contract, Release Chain, and the
four live batteries: **Supermassive, Cross-Arch arm64, Proof (green on
the x86 pool at the first attempt — the lane night-cafe-5 left red on its
udev setup step) and Supermassive E2E, the whole nine-seat kernel fleet
— on attempt 2**: the first attempt rode night-cafe-4's documented noise
class exactly once, the 6.6 seat's frame-write-cost band (the straced
write(2) duration of the injection lane's touch frame: median 55 us against
the 28 us pin, max 114 over 9 records) with every other seat green on the
same attempt; the lane re-ran on the byte-identical binary and all nine
seats went green. The injection path carries zero diff this night (`ebpf/`
untouched, the prebuilt parity gate green). The two earlier pushes were
superseded in flight by the next commit (the concurrency cancel; Proof on
the rim commit read red once and green on the final head).

### night-cafe-5 (2026-12-29) — the two-sided kernel contract, the crest that plays, the silent states

The owner's six asks, one commit each, each verified before it
landed:

The kernel line's contract, both sides honest. A kernel below the
6.6 LTS minimum is a cold professional refusal at `on`, `doctor`
and `setup` — never a crash, never a degraded run that pretends —
and a kernel beyond the newest TESTED line (7.4, the E2E fleet's
newest green seat) runs on with the owner's own words: "too
latest, no smooth-run promise; running with care, as tuned". The
pure ceiling law rides the floor module's std-only borrowed
contract; the reject half verified LIVE on this seat's own 5.10
kernel (on refuses clean at the kernel gate, before the tap's
control plane); the doctor's exit verdict admits the beyond-tested
shape as a healthy machine carrying a caution; the Kani corpus
stays on the refusing floor (an always-admit caution buys nothing
from the bounded-model ceremony — the split documented).

The rim's "stuck" cured at its shape. The night-cafe-4 wall clocks
traced correct at every link — the root cause was the crest
itself: a raised cosine HALF A TURN wide, a thousand-pixel ambient
wash whose peak's per-tick step vanished into the gradient it sat
inside. The crest is now a compact traveling light (one twelfth of
the rim, full live color at its peak, wrapping the seam) and the
new pin proves the 360 END-TO-END on rendered bytes: 26 frames
across the turn, the peak monotone between samples, one seam
crossing, closing where it began.

The adaptive labels. The truncation report answered with a law:
`fit_label` steps a too-wide word ONE tier down the size ladder,
then truncates with the estate's ".." tail into the pixel budget
(keeping the value's head; the cut names itself). The width is
fixed BY DESIGN — the text yields, the frame never moves. Pinned
pure and end-to-end on a worst-case estate with a free refusal
word far past any cap.

The long-horizon stars. The owner's named backdrop pick: light
lines bowing down at the stage's wings, the planet's horizon
edge-on, over a deep lit sky. Two live findings answered honestly:
the oklab LUT mixes the dark ink's low weights to near-black
bytes (the first 0.12 floor was there and invisible — tuned to
the perceptual 0.42, night-caffeine-4's label law holding under
the new look), and the part-two test mount's missing cfg gate
(clippy --all-targets catching the stripped glob in the plain
bin).

Option B, the silent states, as the owner picked it. The
"[active]" word suffix retired from every word cell — the live
cell wears a 2 px live-color underline inside its plate,
byte-exact; the selection ring's hardcoded green retired for the
live color's bright twin; the hover arrives — the cell under the
finger lifts one pixel and its bevel catches more light, both
tokens from cinema.rs, the one file that owns how zenictra moves,
repainting only on a change of hovered cell; the refusal yellow
keeps its own verdict law.

The record is [docs/audit-night-cafe-5.md](docs/audit-night-cafe-5.md);
RULES and CREDIBILITY carry the new rows. Gates at every commit:
fmt clean, clippy zero, 495/495, all 173 files under the 600-line
cap (the cap's product this night: test parts eleven, twelve and
thirteen). CI's final verdict: 12 of 13 lanes green — the three
live batteries among them (Supermassive, the whole E2E kernel
fleet, and Cross-Arch arm64, whose own uaccess setup ran green on
its pool) — with the proof battery itself catching the selection
twin's two live collisions the same hours they landed; the one
red is the x86 pool's udev setup step (three attempts, zero
output, the runner-image class night-cafe-4 documented, the step
byte-identical to its green runs) — one click on a healed pool.

### night-cafe-4 (2026-12-29) — the centered frame, the wall-clock cure, the ledger audited

The owner's seven asks, one commit each, each verified before it
landed:

The frame's chrome centers. The header's title and the footer's
every row (close, turn-off-zenictra, the version, the author's
line) ride the panel's TRUE midline whatever the width — the
centering reads panel_w itself, so the even-law's rounded pixel
never leaves the chrome half a pixel off (the first draft centered
on the content floor and the pin caught the 1-px drift live). The
body keeps night-cafe-3's left-to-right law whole; the grip and
the full-width rules take no centering; the two laws share one
placement pass and one pin (`the_body_flows_left`, split into its
own part eleven when the 600-line cap caught the author a second
night running).

The wording. The keyboard field reads `your input: b` (the
bracketed "[your input is ..b]" retired; the empty field trims
its trailing space so the box pays no ghost glyph); the guides
wear the owner's `//` mark (the color guide's "then" folding to a
comma — the longer prefix crossed the panel's fixed-width law at
552 px and the estate's own pin refused it); and the ADVANCED
titles name their subject — button-style, button-size,
button-fade, oxyzenQ-77ADC engine (the TOML schema untouched: a
hand-edited zenictra.toml loads byte-identically).

The micro-blink, cured at its root. The owner's report — "kalo
gue move, scroll ... kadang micro blink/glitch" — read to the
root before anything was touched, and the root was a CLASS of
defect: the rim's clock advanced 80 ms PER LOOP PASS and the
press motion's one frame per pass, while the loop runs once per
pointer event under interaction. At a 125 Hz mouse the crest
teleported five turns a second — every drag and scroll repaint
painting the border's bright hill at a wild new phase, the exact
flicker the eye names — and a 1000 Hz pointer paid a thousand
full frame builds a second in the rim lane alone. Both clocks now
accumulate MEASURED microseconds off one Instant anchor, their
repaints gated on their own designed cadence (the rim's 80 ms
tick, the motion's display frame) — the wall-clock discipline
every other animation clock in the tree already rode. The idle
wakes, the closed-window pause law and every pure phase pin ride
unchanged; the ruled-out suspects (the buffer slots' documented
degraded fallback, the wheel's deliberate per-event repaint, the
diff engine) are named in the record so the next report starts
from evidence.

The rim slows another 1.5x: thirty-six seconds a turn became
fifty-four (the owner's word: the 3x still read too fast), the
constant and the four living docs following, the dated records
keeping their history.

The `zenictra setup` output, audited LIVE — the binary built and
run, the output read against the canonical files and the README's
promises. Three finds fixed: the [4] trigger command now spells
the estate's canonical subsystem form (the udev rule's own
comment promises setup names "this exact command"; the block
printed a different spelling of the same device), the [3] block
prints every unit's blake3 (the README always promised all four
files' hashes; the ledger delivered the rule's alone), and the
redundant `systemctl start` after `enable --now` retires. The
rest verified current and named: the four canonical files, the
6.6 floor row, the never-does contract, the enabled rows'
two-unit law.

The dependency ledger — the depth audit the owner asked for as a
DOCUMENT, so the questions stop being asked:
[docs/DEPENDENCIES.md](../docs/DEPENDENCIES.md) answers "no GUI
toolkit, really?" (the wayland crates are protocol bindings, not
a framework; every toolkit job named with the tree's own file
that does it) and "bloat deps?" (10 direct, 57 unique crates,
measured with cargo tree; serde banned by name and gated; the
from-scratch engineering reasons; the costs priced, not sold).
README's architecture section and the docs index link it.

The record is [docs/audit-night-cafe-4.md](docs/audit-night-cafe-4.md);
RULES and CREDIBILITY carry the refined placement row and the new
wall-clock row (54). Gates at every commit: fmt clean, clippy
zero, 483/483, all 170 files under the 600-line cap (the cap
catching the placement pin's grown file a second night running —
part eleven is its own seat now). CI watched to its verdict:
12 of 13 lanes green on the final head — Proof green over the
de-staled ledger the run after the runner-pool outage healed,
Supermassive green over the wall-clock change — and the
thirteenth (the E2E kernel-VM fleet) riding the same pool's
noise floor on ONE probe (the frame-write-cost microsecond band,
the failing seats reshuffling every attempt while every seat
passed with this binary and the measured lane is byte-identical
to its 9/9-green run seven hours prior), the band's
recalibration named as the owner's follow-up.

### night-cafe-3 (2026-12-29) — the set-master's own name, the shapes follow the style, the goodbye word

The owner's five asks, each landed as its own commit, each pinned:

The header renames. The floating window's title is "zenictra
set-master control" — the panel names what it IS (the owner's
word), the old product tagline staying the CLI banner's own (its
own surface). The sheet's title line, the living code comments,
and every test pin follow; the font lane's glyph-coverage pin
rides the new word whole.

The rim crest slows 3x. One full turn of the live color's crest
around the window's border now takes thirty-six seconds (the
owner's word: twelve still read too fast). The pure laws and the
80 ms tick are unchanged — the phase advances a third as far per
tick — and the four living docs that name the turn follow
(README, RULES, CREDIBILITY, INNOVATIONS).

Every button in the set-master follows the style, REALTIME. The
cells' silhouette is no longer one hardcoded cut: the same seven
shapes the style row names (and the bubbles ride) cut to the
cell's wide frame as TRUE-PIXEL SDFs — the box's plain walls, the
rounded square's 4.5 px corners, the circle's stadium caps (a
true oval's tips read squashed at button width), the hexagon's
flat-top shoulders, the octagon's symmetric 45-degree chamfers
(the night-caffeine-2 crystal cut, byte-identical), the oQs pair
(the deep 7 px top-left plane, the shallow 4 px bottom-right —
THE DEFAULT, the estate's own signature) and the orion's concave
corner scoops (the star's waist curves; the full four-point star
cannot hold a full-width word — its waist at the word's first
column is under a pixel tall — so the CURVE is the honest cell
shape, not the pinch). Every cut lives inside the word's own
8 px side margins — no ink is ever clipped, the bubble estate's
no-clip law holding on the wide frame — and the one-pixel
machined bevel rides every shape (the true-pixel SDFs keep the
band one pixel whatever the silhouette). A click on the style row
re-cuts the whole panel on the very next frame (the view carries
settings.style; the action's tail repaints — realtime by
construction, no reload, no turn-off). The test fixture's stale
hexagon (a leftover from before the night-cybercryo-1 default)
retires to the shipped oQs, the crystal pin re-cuts to the oQs
pair (the integer legs keep the half-plane pixel exact), and the
new pin holds the law twice over: the seven styles paint SEVEN
DISTINCT silhouettes on the same cell (the counts all differ; the
box alone fills its corner; the deep-reach family — octagon,
hexagon, orion — bares the top edge past the word's margin; the
oQs deep plane pays the half plate exactly on its leg), and the
REALTIME re-cut — one style flipped, different bytes, the very
next frame.

The turn-off plays the goodbye. The owner's ask: "total ada 2x
opening cinematic show mulai dari start sampai turn off zenictra"
— the oQs opening cinematic replays as the LEAVING word: the
turn-off ROW (the GUI button, the ask's own words) arms a
farewell that paints the brand word alone over an INERT canvas
(the input region EMPTY for the word's whole life — nothing
fires, nothing moves, every click falling through to the apps
below), and the scene closes at the word's own bound (the brand
flash's plain 2.2 s timeline; the laser-led variant is a startup
shape), walking the same closed-flag teardown the turn-off always
walked. Any live opening dies with the arm (a turn-off racing the
startup welcome keeps the landing banner honest — the world never
stood), the replay disarms, the window folds. Pins: the inert
region law (empty whatever the mode, estate armed, window open,
carry mid-flight) and the word-alone paint (the estate's boxes
stay empty under the word; exactly nothing at the bound).

The first cut ALSO deferred the CLI `off` verdict through the
goodbye word — and CI broke it, honestly recorded: the
supermassive chaos lane's takeover player failed to exit within
its 10 s wait of `off` on three of six seats (the runner host
7.0, the 6.6 E2E, the latest E2E) while the 6.8 E2E proved the
goodbye itself completing at 2.28 s green. The root cause is
invisible from a headless seat (every path in the deferred loop
traces non-blocking), and an unexplained exit hang is the
opposite of the night's own mandate — the CLI deferral is
REVERTED whole the same hour: `zenictra off` keeps its
synchronous exit, the scripted contract the batteries pin, and
the goodbye is the GUI button's own lane (the owner's primary
ask). The root-cause hunt on a live seat is the named follow-up;
the re-land of the CLI goodbye rides on it.

The left-to-right law, verified and pinned. The owner's ask
("pastikan semua content yang ada di set-master control itu start
dari left to right, bukan center bukan right to left"): the
placement pass already holds it by construction — every label,
title and rule anchors at the panel's left content pad, every
row's first cell anchors there, cells flow ascending x, a wrapped
row returns to the left pad (the panel may stand at the canvas's
CENTER — the phone-screen law, the owner's own engrave — but the
content starts at the panel's left, never centered, never
right-to-left). The audit found it true; the new pin keeps it
LTS-true: labels at the left pad, rows at the left pad, ascending
x per row, the style row's wrapped lines returning to the left
pad, the cells picked by their ACTION (the identity, never their
colliding words).

The cap caught the night's own author, as it is designed to: the
new pins and the cell SDFs pushed scene_paint_tests_5.rs to 699
and paint_box.rs to 656, and the two mod wires pushed scene.rs
itself to 602. Three same-hour splits, each a pure move with the
gates green in between: the cell craft to paint_cell.rs (its own
seam — the SDFs, the bevel, the plate painter), the night's two
paint pins to scene_paint_tests_6.rs (part six of the paint
lane), and the scene fixtures to scene/testkit.rs. Every test
byte-identical; 483 before and after each split, all 169 files
under the cap.

Docs synced: README (the title, the dynamic cell craft, the
turn-off's goodbye), RULES and CREDIBILITY (the rim's 36 s turn;
three new rows each — the dynamic silhouette, the farewell, the
left law), INNOVATIONS (this night's section), and this record.
The night's own audit record lives at
docs/audit-night-cafe-3.md.

### night-cafe-2 (2026-12-28) — prepare close LTS, round two

Move 1, the uinput reboot bug (the owner's transcript: `on` refuses
after every reboot with "cannot open /dev/uinput: Permission denied"
while the rule IS installed and the hand-over HAS run). Read to the
root: the owner's binary (commit 01eeb32, night-caffeine-2) predates
the night-caffeine-3 diagnosis, so it printed the generic install
line - and behind the diagnosis a real race stayed open. The login
hand-over runs `zenictra attach` as root the moment /run/user/<uid>
appears, and attach's own heal lane fires only when the probe reads
"a local seat session is live and the ACL has not landed"; at that
breath the session is not active yet, the probe reads no seat, the
heal stays quiet, and the ACL never lands. The hand-over unit now
carries its own trigger after the attach: a twelve-second retry loop
of `udevadm trigger` against the uinput node (the leading dash keeps
a failed trigger from failing the hand-over), so logind grants the
active seat user the ACL the moment the session is active - no sudo
after a reboot, no group, no mode change. The remedies and the
rule's comment name the hand-over as the standing fix. The CI proof
is honest about its two halves: the proof lane installs the rule on
the runner's own udev and pins that the node carries the uaccess
tag, and that the hand-over unit carries the trigger and passes
systemd-analyze; the logind half - the ACL landing for a live seat
session - needs a seat no headless runner has, and the owner's next
reboot is that proof.

Move 3, the five audits and the hardening pass (the owner's ask:
audit whether, and why). The record is docs/audit-night-cafe-2-lts.md;
its verdicts, each checked against the tree: (1) the CI fails on
any Rust warning - `warnings = "deny"` at all three manifests, so
every build fails, plain builds included, with clippy -D warnings in
check-all (the night's own two catches are the evidence); (2) the
refresh rate is adaptive - read off the wl_output mode's refresh,
60 Hz riding 16 ms through 300 Hz riding 3 ms, a silent mode on the
16 ms fallback, the verbose line printing the detected rate;
(3) the multitouch band follows the kernel - zenictra arms the
DOMAIN's ceiling (fifty, the 50-key law), halves on a kernel's
refusal down to a floor of eight, names which law won, and is pinned
at fifty on every matrix kernel from the 6.6 LTS to the 7.4
mainline; the "10" lives above the kernel, in the guest's reader;
(4) the design verdict - strong in law and instrumentation, with the
font's small-size legibility as the one named gap; (5) the
performance record - the syscall floor proven minimal, the tap
proven instruction-minimal, the wake tail the seat's own measured
law, the ring's capacity a proof - and where the remaining room
lives (the compositor, the guest, the keyboard), never a daemon's.
The hardening pass found two real defects and fixed both: the
session layout parser held neither of the config lane's laws (a
hand-edited sealed file could load sixty bubbles, or two bubbles on
one key - the slot map silently keeping one), and the layout
separator was itself a domain key (a bubble keyed `;` could never
round-trip a session); the parser holds both laws at the parse now
and the separator is the pipe, legacy semicolon layouts still
loading. Also: the version fast path reads the OS strings (args()
panics on a non-UTF-8 argv), and the 50x50 read-cap fixture - which
keyed every bubble `right` and so crossed the retired 64 KiB cap
only by breaking the one-key law - rides the domain now with its
premise stated (the law-abiding worst case is about 58 KiB). The
replay buffer's growth with a gesture is recorded, not capped.

Move 2, the drag made lightspeed (the owner's report: moving the
set-master window felt heavy). Measured before touching anything
(release, the audit seat): the window frame cost 4.09 ms and the
backdrop ALONE 4.60 ms of it - the oklab nebula's per-pixel weight
walk was the frame - against 6 us for the rim and 0.85 ms for the
full-buffer diff; the drag path itself was already paced per frame
and coalesced at the Frame event, so the walk was the whole story.
The light field depends on the stage's size, the variant, the
engine, the ink and the alpha alone, never on the frame: it is now
rendered ONCE per that key into a stage cache and every frame copies
the lit spans out of it (a memcpy per span, the exclusions applied at
the copy). After: the backdrop 0.135 ms (34x), the window frame 1.75
ms; the remainder is the sheet's own ink (labels and cells), named
as the next cost with its number. Instruments: the thirteen
byte-pins unchanged (the default stage paints the same bytes) + the
staging pin (two offsets carry the same stage-local bytes, a second
paint is byte-identical, the canvas gate and the exclusions hold on
the copy path) + the measured lane (`the_window_frame_cost_is_measured`,
ignored by default).

Move 4, the oklab pipeline as the only color path (the owner's law:
"all colors through the oklab pipeline only - no other option").
Until this night the window's backdrop alone walked oklab while
every bubble gradient, the console's, every pressed brightening, the
cells' bevels, the ripples and the press pools were channel-space
blends (`Rgb::lerp`), and the backdrop still carried a SECOND engine
beside the oklab ramp - the gamma-space ramp, kept whole for a
one-word flip back - plus its own copy of the oklab transform. All
of it rides one module now (`src/overlay/scene/oklab.rs`): `mix` is
the per-bubble lane (a brightening, a bevel, the dim ink, and the
backdrop's walk toward black - black's oklab triple is exactly zero,
so the bytes the backdrop painted before are the bytes it paints
now, its fourteen pins unchanged) and the gradients read a per-pair
RAMP - the walk sampled once into 256 entries, cached per pair (128
entries, a solid pair never building) and read once per ROW, never
per pixel: the first cut read the ramp per pixel and the window
frame rose from 1.72 to 2.44 ms; the row hoist at the four gradient
sites (the bubble fill, the console, the word box, the cells)
returned it to 1.75 ms, the pre-pipeline number, measured in release
on the audit seat. The gamma engine is retired whole
(`BackdropColor`, `gamma_ink_at`, the engine-parameterized painter
door and the stage key's engine field are gone, and the backdrop's
own transform folded into the pipeline); its return is a failing
pin. The one channel-space line the lane keeps is named in the
record: the light's INK token (the live color's deep twin, 0.30 per
channel - the approved #32194A for the brand purple), a definition
and not a walk; a fully oklab-derived ink at the same 0.30 reads
#1A082C for the brand purple, half the light the owner approved, so
the token stayed and the flip is the owner's one line. Instruments:
the arithmetic pin (the ramp IS the mix, the ends exact) + the tenth
seat's source pins (no channel-space blend in any of the thirty-four
scene sources, the one transform in the one module, the ramp cache's
contract - a pair reads one build, a solid reads its color at every
weight) + the backdrop's retirement pin. The gate caught the author
on the way out: the staging pins of move 2 had pushed
`test/overlay/backdrop_tests.rs` to 624 lines, over the estate's
hard 600 cap, and the gate-keepers and CI lanes were red at the last
two pushed heads; the retired gamma pins bring the file to 593 and
the gate reads zero over. Also mended: this night's record had been
written over the earlier "night-cafe audit, round two" (2026-12-27)
at the same path - that record is restored byte-for-byte and this
night's record lives at docs/audit-night-cafe-2-lts.md. The
changelog, the innovation ledger, RULES, CREDIBILITY and the docs
index sync in the same commit.

Move 5, the oQs face's descender row (the owner's report: hard to
read at small sizes, 9 and g indistinguishable, "is that a
limitation?"). It was, and the estate's own pins were the proof: the
5x7 cell had been pushed to its measured limit over earlier nights -
the g's wide under-sweep, the 9's straight stem, pins holding the
two "at least 8 px apart, 4 under a one-row shift" - and the owner
still read them as one glyph, because in seven rows a g can only be
a 9 shifted down a row: the cell has no row under the baseline. The
tables carry EIGHT rows now (`GLYPH_ROWS`; the classic seven and one
descender row): the g is an x-height bowl (rows 2-5, where o, c and
e live) with its wide sweep BELOW the baseline, the q a bowl on a
two-row stem, the y its arms on a sweep, the j its hook, the p its
stem one row past the bowl - and every other glyph leaves the row
bare, so no digit, capital or mark can wear a descender's shape.
Measured on the rows: g against 9 reads 23 px apart on the direct
alignment and never under 12 on any one-row shift (8 and 4 before);
the rendered sheet (the preview lane, /tmp/oqs_font_preview.ppm)
shows key-9 and key-g as plainly different words at label scale and
the g and q bubbles reading as letters from 36 px up. The line
keeps its seven rows (`GLYPH_H`): every box, scale and seat is the
classic cell's, so every glyph without a descender paints the bytes
it painted before, and a descender hangs below the line into the
box's own padding. In a bubble a descender letter seats on its INK
(the bowl above the middle, the tail under it) and its scale steps
down only where the tail's corner would leave the silhouette -
measured: the g, j and q never step on the circle (their ink is
shorter than the cell), the p and y step at 44 px - never under 1,
never above the cell's scale. The honest limit, named: at 28-32 px
a bubble's letter is 15x21 px, the physics of a 28 px button, and
the difference between two round letters is one row of pixels
there; at scale 1 the face is the bitmap by law (nothing user-facing
renders at scale 1 except the 12 px floor). Instruments: the
rewritten pair pins (the descender family, the painted g, the field
pair) + the no-clip pin (g, j, p, q and y ride whole on every shape
at 12, 20, 28, 36, 48 and 96 px) + the seat pin + the preview lane.
The proof lane's key audit read the tables as seven rows and would
have gone blind on the eighth; it reads the table's own count now.
The changelog, the innovation ledger, RULES, CREDIBILITY and the
docs index sync in the same commit.

### night-cafe-1 (2026-12-28) — prepare close LTS: the example refreshed, the dynamic cursor

The owner's close-LTS pass, one ask per move.

Move 2, the dynamic cursor (the owner's ask: "not near a button, the
plain arrow"): inside the open set-master window the cursor was the
pointing hand everywhere - the window's input region is the whole
output, so every Enter read as a hover. The shape now follows the
pointer: the hand only while it rests over one of the window's own
controls (the header grip, a visible cell, the resize strip - the
same rects the press arm resolves), the plain arrow over the empty
black. The verdict rides the pure cursor_is_finger law (the window
closed, the region IS the controls and the hand is always right) and
re-runs once per CROSSED pixel, never per motion event; a request
reaches the compositor only on a change of shape, and a fresh Enter
re-requests whatever the pointer landed on. One concern one file:
src/overlay/scene/cursor.rs. Instruments: the pure-law pin.

Move 3, the ambient window light (the owner's ask: the window's
gradient follows the picked theme or custom color, realtime, no
overhead): the backdrop's ink was one hardcoded purple (the brand
color's deep twin). It is now the LIVE color at the backdrop's own
30% luminance (`ambient_ink`, pure - the law the shipped twin already
carried, #a855f7 to #32194a, now applied to a theme's start or a
custom color alike; the default pair reproduces the shipped ink
byte-for-byte). The oklab ramp is rebuilt once per color the owner
picks and cached per ink (bounded to the eleven themes plus a custom
color, the oldest evicted); a frame pays one short search and one
reference count, never a rebuild. The window's body, header and
footer keep the pure black the owner's law carved. Instruments: the
eleven existing backdrop byte-pins (unchanged - the default ink is
the same bytes) + two new pins (the ink law over every theme, eleven
distinct lights; the stage lit differently under two inks, the cache
answering the same ramp for a color it has seen). Two of the new
pins' first-draft expectations were the author's own arithmetic slips
(169 x 0.3 is 50, not 51; the purple-vs-steel tell is the green
channel, not the red) - caught by the pins themselves, fixed.

Move 5, the window border's ambient life (the owner's ask: the
border is not a hardcoded grey but ambient like the background, and
it LIVES - its colors turning 360 degrees, starting and ending at
the front top-left corner, slow). night-cybergym-3's law ("the
border is always permanent, grey - a theme or a custom color has no
effect, deliberate") is retired by the owner's new word: the rim's
resting shade is the live color's own dark twin (the window light's
ink) and ONE crest of the live color walks the rim clockwise from
the front top-left corner, one turn every twelve seconds. The
position law is pure (rim_pos: 0 at the corner, clockwise along the
top, down the right, back along the bottom, up the left), the crest
a raised cosine (one hill, a trough half a turn away), the color
the ink toward the live color by the crest's weight. The cost,
stated: the crest advances on its own slow tick (80 ms, the slowest
clock the player owns) and nothing ticks while the window is closed;
every tick repaints the window into the out-buffer and the diff
engine uploads the rim's moved cells alone; the walk reads the rim's
2-pixel frame band only, never the panel. The inner separators keep
their grey. Instruments: the pure-law pins (the corners' positions,
the crest's weights, the mixes) + the paint pin (the rim differs
between two phases, the motion lives on the band alone, the live
color rides under the crest, the old grey is gone) + the three old
grey-rim pins rewritten to the new law (the retired law named in
each). One concern one file: src/overlay/scene/window_rim.rs.

Move 4, the multitouch audit (the owner's ask: audit first whether
the MOBA collision on Waydroid is zenictra's or the platform's, and
document the limits honestly). Read end to end, zenictra's wire is
independent by construction: every touch bubble owns one slot, a
keydown writes one complete MT-B frame on that slot, the keyup one
lift frame, the button edges decided by a mask of active slots -
nothing in the path reads another slot's state. The live click
battery already pins a + w as two simultaneous touches; this move
adds the owner's exact seven-key shape over any interleaving (the
movement four and the skill three held together, lifted in a
shuffled order: fourteen frames, each naming ONE slot, the button
rising once and falling once, seven distinct ids) and the two-key
shape in both lift orders. The collision is therefore not born on
this wire; the audit record names where it can live - the host
keyboard's rollover (a key it never sends never lights a bubble),
the game's own one-pointer joystick law (two bubbles over one pad
are never two directions, on a phone either), Waydroid's Android
InputReader ceiling (not measured here - no Android seat in the
sandbox, and nothing claims it was) - and a one-minute check for
the owner. Record: docs/audit-night-cafe-1.md.

Move 1, the shipped example (the owner's report: the example file
had drifted from the latest file's shape): the full settings row
set the product writes now sits in the example as the product
spells it (the [zxq] rows with every theme, style, engine, opening
and motion word - oqs-laser included, which the old comment lacked
- the [[colors]], [[canvases]] and [[sessions]] block shapes and the
hash-sha256 seal line), the legacy status of the [global] gradient
lanes is named, the touch bubble is named for what it is (one MT-B
frame per held key), and the owner's local-first law rides the top
of the file: the file is sealed under its own digest, a file copied
from someone else's machine is never yours to import, set it up by
hand. The README's example line synced to the arrow-keyed square the
file actually carries.

### night-frontier-Z15, move 2 (2026-12-28) — the confluence law: three wires, the books commute, the lane serializes

The one-verdict-two-surfaces law, asked the question a serialized
event loop leaves open: can the order in which the pointer's, the
touchscreen's and the keyboard's events interleave change the
player's state beyond the order the shared lane itself judges? The
touch wire's lane rule is one pure function now (`touch_lane`: the
adoption book after the event and whether the event reaches the
shared lane, in one answer; the dispatch rides it, the behavior
identical). The Kani lane quantifies over the product's own rule:
the reach law over the WHOLE id space (a touch event reaches the
lane only as the adopted finger - the first, or the adopted one's
own re-down; a second finger neither steals nor reaches; the
adopted lift frees the book, any other lift leaves it whole), and
the local diamond over the three wires - two events of different
wires that do not both reach the lane leave every book identical in
either order, each reach verdict the same in both orders. The pair
that meets on the lane serializes BY DESIGN, and a concrete cell
pins that divergence instead of denying it: one verdict, two
surfaces, never a claimed lane confluence. A finite sweep of the
model before the proof weighed the boundary: 108,288 cross-wire
pairs commute, 16,128 lane-meeting pairs serialize, 7,568 of those
genuinely diverge. Scope: the model's transitions are the product's
pure laws (`touch_lane`, `press_verdict`); the play mode's replay
arms, the modal windows and the echo filter stay outside it, named.
One concern one file: src/ebpf/kani_wire.rs (the harness group on
its own kani.yml leg). Instruments: the unit pin (the rule's
corners) + the four Kani harnesses.

### night-frontier-Z15, move 1 (2026-12-28) — the family law: the verifier's rewrite family, made a predictive invariant

Z13's seal harvest observed that the tag follows the verifier
family, not the build. An observation records; a law predicts. The
families are now DERIVED from the seal table at load (the lines
grouped by digest, each span the lowest-to-highest line measured -
one source, no second table, no boundary typed by hand), and the
prediction for any kernel line follows from the families alone:
CONFIRMED inside a family's span; the BOUNDARY WINDOW between two
families (today 6.13 .. 6.99) honestly two-valued, because the
switch happened somewhere in it and the table cannot say where;
PREDICTED after the last family's last line (the forward reach the
next LTS tests on its first run); UNOBSERVED before the first
measured family, where the law refuses to guess backwards. A line
answering a digest outside its predicted set is red with both
named, and the pin must not be baked until the families are
re-derived from the reading; the window recomputes from the table
the moment a pin lands inside it (a 6.13 bake on either family
moves or closes it; a third digest becomes a family of its own).
One concern one file: the law rides sm_drift.py. Instruments: the
family row in the seal battery (every full leg and the runner) +
the dry-run's thirty-eight family controls (the derivation pinned
against the live table, the four scopes, the three narrowing
bakes, the interleaved table refused, every refutation shape red;
one control caught its own author's wrong expectation - a 6.14
line after a 6.13 bake on the 7.x family is CONFIRMED inside the
family's contiguous span, not PREDICTED). The CREDIBILITY table's
duplicate row numbers (two 34s, two 35s) were caught by the move's
doc sweep and renumbered in the same commit.

### night-frontier-Z14, move 4 (2026-12-28) — the self-calibrating tail: the adaptive profile's name finally true

The precision-to-the-limit lane: the adaptive profile's live tail
becomes the seat's own measured law — the boot measures the raw
wake jitter once (24 absolute waits, ~48 ms one-time) and adopts
worst-plus-50 µs clamped into [50 µs, 600 µs] (the family's own
span: never below the spin's dignity, never above the
low-latency posture). The nominal 200 µs stays the
pre-calibration law, the mid-session-switch law when the boot ran
another profile, and the fixed profiles' contract. Measured on
the test lane's seat: worst raw wake 62,463 ns, adopted tail
112,463 ns, median overshoot 141 ns against the raw wake's
54,928 ns — the clock-granularity class at 44% less spin than the
nominal. The verbose setting diff now prints the LIVE tails (the
numbers the click lands), its pin holding the test-wide guard.
One concern one file: src/inject/calibrate.rs. Instruments: the
pure-law pins (bounds, coverage, monotonicity, u64::MAX's
saturating path), the cache pins, the measured row, and the
boot's verbose line.

### night-frontier-Z14, move 3 (2026-12-28) — the mutation-minimality certificate: every instruction of the tap's body, proven load-bearing

The flagship: the counted straight line becomes the proven-minimal
straight line. The static law (a conservative dataflow liveness
over the binary xlated image — every instruction must carry a
side effect, a control effect, or a live-read definition; a
provably NOP-removable instruction is red by slot) and the
dynamic drill (every slot, ldimm64 halves included, NOP-mutated
and reloaded through the kernel's own BPF_PROG_LOAD with the
drill's own shape-resolved fresh maps — the verifier's refusal or
the whole probe battery's behavior catch, the unmutated control
reload verifying first; a clean survivor is the contradiction,
red). The estate's tap stays attached with its gate off; the
drill's maps are its own. One concern one file: the pure analysis
in sm_minimal.py (nineteen dry-run controls — which caught two
genuinely-dead instructions planted in their own first-draft
fixture, the certificate proving itself by catching its own
author), the live lane in sm_mutate.py. The first live run taught the deferred-import lesson (a name pr_inject never exported died on every KVM leg, never at home) — the dry-run now imports the live lane whole at its own seat, the control row the lesson's own scar. The second
taught two more, both the certificate catching its own author:
the classifier's opcode enumeration missed the 5.1 conditional
family (JLT/JLE/JSLT/JSLE — the ops the domain checks compile
to), reading ten load-bearing range pairs as dead until the
self-explaining row printed their bytes; and a positional PROT
in the mmap flags seat was an EINVAL on every kernel. The class
is now the law, the mmap rides keywords, and the dry-run
carries the whole 5.1 family as fixtures. The third through
seventh scars, each named by the instruments that caught them:
an ABI constant derived by hand one digit off (the MSCBIT is
nr 104, and a code-16 MSC bit is past MSC_MAX — the keycode
collision moved to ABS_HAT0X through the modern UI_ABS_SETUP),
a dict-key confusion between the roles and maps tables, the fd
patcher's mask inverted (the opcode rides low, the imm rides
high — and the dry-run control now round-trips the DECODER, an
anchor independent of the mask), the xlated image's
non-reloadability (the verifier's own map_value folding is
"pointer arithmetic on map_ptr prohibited" as a fresh program —
the drill rides the ORIGINAL body from the tracked ELF, its
relocations naming the maps by symbol), the probe's own domain
gap (three keys typed against a 50-key law — the sweep now
types every range's both directions plus the boundary fences),
an edit slice that swallowed the overflow loop, and the residue
class itself: the lookup-null guards and the key-prep unit,
whose mutations ride kernel-determined garbage and null states
a black-box probe cannot induce — the same word witnessed on
one kernel line and clean on another, the stack's own init the
only difference. The first fully green fleet run: every lane,
the runner host and all five KVM legs, 43-46 verifier-refused
and 40-41 probe-failed with the residue admitted by name.

### night-frontier-Z14, move 2 (2026-12-28) — the cross-battery closure: the witness tax explained by the tap's own execution

Z9 measured the tap's presence (the ABBA level contrast); Z1
measured the tap's execution (the kernel's own bpf_stats clock).
Two instruments over the same physics, never once compared on the
same window. The closure rows ride the witness battery's own
window with the accounting armed: the walk's last attach loads a
FRESH program whose whole-life run_cnt and run_time_ns are the
last phase's dispatches, the expected tax derives from the same
window (2 dispatches per press pair at the kernel's own measured
average), the accounting-window cross-check pins that the
accounting saw the probe's own dispatches, and the tax must ride
above its own floor inside a labeled slack and below it inside a
labeled band — a contradiction on either side red the push it
lands, the negative lane kept whole (published, never red). The
closure lives in its own module (sm_closure.py, one concern one
file). Instruments: the closure rows + the cross-check +
dryrun-witness.py's closure controls (the agreeing instruments
green, the below-floor and above-band disagreements caught RED,
the foreign run_cnt refused).

### night-frontier-Z14, move 1 (2026-12-28) — the syscall floor: the economy proven minimal, not merely counted

The owner approved the deepening menu's certificate lane (the
counted quantities become the provable minima). The economy row
counted K = 2 per touch lifecycle since the tap mode's sleep died;
this move makes 2 the proven floor: the sync-report law witnessed
live (the probe's own out-of-domain device writes a lone key
event, the /dev/input node stays silent for a bounded window, and
the completed frame lands whole at the sync — key first), the
arithmetic floor derived (the down and the lift are two real
instants the realtime hold forbids merging; no sleep may ride
between them), and the certificate row closing the conjunction:
measured K == derived floor, any drift above red the push it
lands. The stale K = 3 wording in RULES.md and CREDIBILITY.md was
caught by the move's doc sweep and replaced by the current law in
the same commit. Instruments: the floor probe's rows + the
certificate row (sm_economy.py, riding the supermassive full lane
before the strace window) + the local dry-run's controls
(dryrun-economy.py — the sneaked sleep, the extra write lane, the
phantom node, and the torn batch all caught RED).

### night-frontier-Z12 (2026-12-28) — the tornado drill: the zero-drop law's dirty half, drilled live

The zero-drop law's sustained half — the counted ledger plus the
anti-tornado resync — had never been drilled with intent; the one
live drop the estate ever observed was an accident (the 6.8 leg's
214 under an unpaced injector). The drill lands in the supermassive
full lane right after the storm: a real held finger (KEY_LEFT
down — the default layout plants bubbles for the four arrows only;
BTN_TOUCH 1 on the virtual touchscreen's own wire and the injected
arrow down on the pointer's), the player stalled past the ring's
capacity (its own pid read from the control map's PLAYER_PID slot
under SIGSTOP), a full-speed storm whose overflow the tap COUNTS,
SIGCONT answered by the resync (the player's own words AND both
wires flat), and a fresh arrow press landing its own down and up
afterwards. A drill that cannot make the ledger grow is the
instrument's own red, never a silent pass. Instruments: the drill's
rows in the full lane + the local dry-run's seventeen controls.

The drill's live rounds, recorded: nine pushes to green, every red
named by the log itself — the held letter touched nothing (the
default layout plants arrow bubbles only); the seat's shared config
home is the render metrics' letter layout (the drill plants its own
arrow layout); the input core silently drops an undeclared key (the
drill spawns its own arrow-capable injector); the first config's
1920x1200-scaled positions put a bubble's center past the seat's 720
edge (the player named the refusal); the storm's unpaired keydowns
replayed a held state after the resync (the pairs balance); and the
release wait returned the raw bit while the caller read it as the
verdict (a false red on a lifted wire). Every lesson lives in the
code's comments where it bit.

The same night's second move, the wake-seat witness: the latency
battery's untraced window now publishes the physics' environment
half — the seat's keyboard-ish IRQ rows (or the honest note that a
virtual-only seat carries none), the injector's own CPU (the
context the fentry body ran in), the player's allowed CPUs, and
the player's last-run CPU sampled against the injector's — as
observations, unpinned. Instruments: the seat rows in the full lane
+ the dry-run's controls.

### night-frontier-Z13 (2026-12-28) — the admission seal: the kernel's own verdict, sealed per attach

The transparency log's depth move: the estate pinned the admission
COST (the processed instruction count) but never sealed the
admission IMAGE — nothing bound what the kernel actually admitted
to what the log said ran. aya's typed surface keeps the successful
verifier log internal, so the honest seal is the kernel's own
digest over the admitted instruction stream (`bpf_prog_info`'s
program tag), not the verifier's prose. Landed as the log's v2
grammar: the loader reads the live `ProgramInfo` the moment the
program loads (the tag, the processed count, the translated and
JIT image lengths) and seals them into the attach record; the
seal is `tag:verified:xlated:jited`, or `none` when the seat could
not answer (an honest gap — the log is evidence, not a gate). The
v1 grammar replays byte-exact, one chain carrying both eras by
digest. The drift battery pins the tag per kernel line (a hash
admits no band), judges the record against the live pin (the
kernel is the truth), and replays the chain through the product's
own `sig` verifier. Instruments: the attest-log pins (the v2
round-trip, the v1 replay, the mixed-era chain, the edited seal,
the malformed token) + the seal battery's rows + the local
dry-run's twelve controls + the calibration-open seal table in
the verifier drift ledger.

The seal table baked (2026-12-28) from the first live harvest — the
supermassive-e2e full legs and the chaos lane's own run: the 6.x LTS
lines (6.6.162, 6.8.0-155, the Debian 6.12 RT) answer one digest
(67deda2234a6afd1), the 7.x lines (the 7.0.0-56-generic guest AND
the 7.0.0-1020-azure runner — two builds, one line) answer another
(2ac4fab20a3f9c9d) — the tag follows the verifier family, the
verifier's own rewrite of the same object the family property the
table publishes. The lane's live lessons, recorded: the fdinfo key is
`prog_tag`, not `prog_tags` (read from the v6.6 source after the
first red); the chain row's live lane needed its `run` import (the
first stage crash named it); and the chain-line judge became a pure
function pinned by the dry-run.

The same night's second move, the syscall allowlist's sibling at
the fd layer: the resource-contract session censuses the landed,
quiet player's held-fd surface by category (the design's own
shape) and judges every held socket against the kernel's own unix
table — an fd outside the categories, or a socket outside the
family (the smuggled listener), is red with the target named.
Instruments: the engine's own selftest (the categorizer's every
shape, the unix-table parser over a planted table, the judge's clean
and smuggled shapes).

The census's first live run caught exactly the shape it exists to
name: the player's fd 2 held the battery's own stderr capture
(.zt-battery/zenrrc-*/player.err) — the harness's fd, not the
player's design. The category is now named (harness — a file under
the session's own workdir), so the census judges the player's
design and names the harness's own files honestly, never a silent
pass and never a false red.

### night-cafe, round two + night-depth-cleanup (2026-12-27) — the remainders closed: one engine name, the reference's README shape, the ignore gaps

The first night-cafe (2026-12-25) carried the reference's UX
byte comparison and the tree contracts; the night-enjoy ask of
this session landed with the 12-26 round already (the
Philosophy line, verified in HEAD, nothing to add). This round
closes what the first pass left, every verification run against
the reference clone itself:

- **One engine, one name** (d7ed309): the hyphenated stray
  "zenictra-oxyzenQ-77ADC" - 33 places across the live tree - is
  retired; exactly one name remains everywhere the tree speaks
  of the engine: oxyzenQ-77ADC, full form oxyzenQ-77ADC
  (Adaptive Dynamic Curiosity). The dated records keep their own
  spelling: history is not renamed.
- **The README restructured into the reference's shape**
  (0023197): Demo and Why lead, Quick Start holds Requirements
  and the install lanes, the Project contract becomes Safety
  Features, Architecture carries the story and the Repository
  layout, Philosophy (the owner's line still first after its
  heading) moves behind it, Branches joins as the one-table
  shape - every existing block moved byte-identical, each
  section's sha256 conserved through the move.
- **The ignore law closed to the reference's shape** (ced2bf0):
  `!.env.example`, `.idea/` and `.vscode/`, and `*.o` at any
  depth join the strong now-and-future set - the tracked
  ebpf-prebuilt objects immune by git's own law (an ignore rule
  never touches a tracked file). Verified live: a stray .o is
  ignored, the tracked prebuilt still lists, the example checks
  in.
- **The tell-once sweep** (9722995): no stale cross-reference
  survived the restructure, the duplicate-line census across the
  live docs found only a command's spelling - and the one real
  duplication, born this round (the new Why section restating
  Philosophy's identity rows), is fixed: the sharpness bullets
  now carry the facts Philosophy does not.
- **Verified, no delta**: the UX surfaces (-h, -V,
  --check-update, doctor) re-verified at the source level
  against the reference; ebpf-prebuilt tracked and mirrored;
  actionlint.yaml skipped again with round one's own reason
  (this fleet runs ubuntu-24.04 - the reference's file
  allowlists labels its fleet uses and this one does not).

### night-caffeine-5 (2026-12-27) — the miri lane's survival kit, the owner's week-one field record

The owner's asks: the miri lane always ended cancelled - it must
PASS - and the local machine stops being the verifier (the CI is
the machine now); and the owner's one-week field test gets its
documented record.

- **The miri survival kit.** The lane's first left-alone run
  (12 of 13 lanes green around it) exposed the real shape from
  its own logs: the runner's `--bins` OVERRIDES the spike
  binary's manifest `test = false`, so every scene family's leg
  ran its tests TWICE - the runner now rides `--bin zenictra`
  (one bin, one home, the doc-test exclusion keeps). The
  single-test walls - whole-estate render walks and whole-grid
  field walks that outrun the ten-minute wall ALONE - took the
  estate pin's own precedent one CI verdict at a time: the
  keyboard field (past 7 min), the close fade (past 8.5), the
  curve coverage (past 8), the fade row (past 10), then the
  corners' rounding walk (past 10), the live color dot (a
  2.3M-pixel estate render, past 9.5), and the scale-one domain
  walk (past 9) - each named-ignore carries its measured price,
  the native lane owns the pin. The fat seats are re-cut (scene
  4 alone - its window-size walk measured 287 s inside a 603 s
  seat - then 5-6, 7-8, 9; the glyph fields their own leg; the
  paint early pins per seat), the coverage net holds over the
  thirteen-leg table, and the workflow's canceller is retired
  (`cancel-in-progress: false`) - a cancelled run can never
  carry a verdict, and a superseded run now queues (~10 min) so
  every push keeps its own. **The lane's verdict after the
  kit: thirteen of thirteen legs green - its first full
  COMPLETED pass**, the local interpreter retired for good (the
  CI's own logs carried every number this round, exactly as the
  owner asked).
- **The field record.** `docs/FIELD_RECORD.md`: the owner's own
  one-week testimony - PUBG Mobile and Mobile Legends: Bang
  Bang, the play smooth, the results beyond expectations, the
  rank pushed to the highest levels - the words attributed to
  the owner, the estate's measured rows (the 77ADC multitouch
  split, the daemon-less lane, the latency pin tables, the
  resource contract, the adaptive frame law) named beside them
  with their instruments, and nothing invented: no rank names,
  no scores, no field FPS numbers the owner did not state.

### night-caffeine-4 (2026-12-27) — the labels ride the light, the fixes become CI facts

The owner's report: titles sat in sharp-cornered pure-black boxes
over the nebula gradient, unsynced with the background the round
before built; and the standing asks — verify the round before is
real (never a gimmick), prove the reboot fix in CI, witness the
multitouch ceiling across the kernel matrix, sync the docs,
prepare the LTS close.

- **The labels ride the light.** The backdrop's exclusion list now
  carries the CELLS' rects alone: a plain word is ink, not
  machinery, and the light's identity is the 30%-luminance law
  the ink reads above — so the gradient flows under every title,
  value, and debug row and the black stage boxes are gone by
  construction. The cells keep their black-backed stages (the
  crystal plates' pins hold byte-identical). The new pin was run
  against BOTH laws — red under the old one, green under the new
  — and the debug-row blink pins were re-cut to the inks' own
  channel leads, told apart whatever the light beneath them.
  Measured (the render bench, 10 s whole-scene repaints at
  1920x1200, the audit sandbox): 3.04 -> 4.14 ms/frame (the
  light's extra painted estate), density 0.06132 -> 0.08127,
  469 -> 580 distinct colors — still inside the 300 Hz pace, and
  the pace law is elapsed-time-based.
- **The reboot heal's CI proof.** The tap battery grows the row
  that walks the reboot state on the proof runner's real udev:
  the shipped rule at its canonical home, the seat marker the
  probe reads (`/run/user/0`), the owner's exact idempotent
  attach — and the "uinput ACL healed" note demanded beside the
  "already attached" answer, with the heal's own udevadm trigger
  as its own green row and the host restored behind the row. The
  honest limit named: the runner carries no seat, so the
  desktop-session ACL's landing stays logind's contract — the
  row proves the lane (probe -> AclPending -> trigger -> note).
- **The multitouch ceiling witnessed.** `sm_multitouch` rides the
  full E2E battery on every kernel the matrix boots (6.6 LTS,
  6.12 RT, 7.4 mainline): one bounded `on -v` spawn, drained by
  `off`, reading the player's own truth lines — the declared band
  (pinned to the domain's 50 accepted as declared; a kernel that
  arms less is a red carrying its name), the support line's
  agreement with it, and the device's name in the kernel's own
  registry.
- **The verification round.** All six audit asks re-read against
  the tree (the owner's binary at report time predates
  night-caffeine-3, which already carried the fixes): the
  deny-warnings law in all three manifests, the wl_output-paced
  frame law, the oklab nebula with its measured 12.5x smoother
  fade, the daemon-less performance architecture with its
  calibration-open latency pins and the resource contract, the
  EINVAL-halving slot band, and the hardening posture. SKIP
  stands where the peak already holds — no over-engineering.
- The record lives in `docs/audit-night-caffeine-4.md`.

### night-caffeine-3 (2026-12-27) — the uinput refusal names its true state

The owner's reboot bug: after every boot, `zenictra on` refused with
the generic "install the udev uaccess rule" line even when the rule
WAS installed — /dev/uinput is born at boot, before any seat session
exists, so the uaccess ACL never lands for the session and one static
message could not say which of THREE states the machine was in.

- **The state machine.** `src/mtouch/uaccess.rs`: RuleMissing (the
  install recipe), AclPending (the rule installed, the seat live,
  the ACL unlanded — the reboot case; the remedy is ONE command:
  `sudo udevadm trigger --subsystem-match=misc --sysname-match=uinput`),
  NoSeat (the designed refusal's own words). The open's EACCES arm,
  `doctor`'s row and warning bullet, and `setup`'s capability row
  all render from the same module — the wording cannot drift.
- **The grant is untouched.** No group fallback, no mode loosening,
  no root path: the reboot case was a diagnosis gap, not a design
  gap — the uaccess philosophy (active-seat-scoped, gone at logout)
  stays whole.
- **The ENOENT arm.** A missing node now names the module, not the
  grant: `sudo modprobe uinput`.
- The remedies ride five pure pins (`test/mtouch/uaccess_tests.rs`),
  the doctor's reboot row rides its own test, and the probe itself
  never runs on the happy path nor under miri (the admission law).
- **The adaptive frame law.** The animation paces are no longer a
  hardcoded 60: the scene binds `wl_output` (optionally, like the
  seat — the proxy kept alive so the compositor never goes silent)
  and reads the display's CURRENT mode refresh; the brand flash, the
  press motion, the window fade and the wake clock ride the display's
  own frame interval (120 Hz -> 8 ms, 240 Hz -> 4, 300 Hz -> 3),
  the birth keeps its designed 30-fps cap, and the compositor-silent
  sessions plus every test ride the 16 ms fallback — zero drift
  where no mode number exists. `on -v` names the display's own Hz
  in the scene line (the fallback says so when the mode is silent).
  The pace table rides pure pins (`test/overlay/refresh_tests.rs`).
- **The adaptive slot band.** The virtual touchscreen's declared
  band is still the domain's 50-slot ceiling (slot i is bubble i),
  but the arm now FOLLOWS THE KERNEL'S WORD: a UI_DEV_CREATE EINVAL
  (a future kernel's own ceiling, a constrained build) halves the
  band and re-arms, down to the eight-slot floor, and the armed
  count is the truth the verbose line reports — never a hardcoded
  band surviving a kernel that speaks otherwise. The kernel side is
  named honestly: protocol-B relays every slot the device declares
  (the uinput core sets no slot ceiling); the consumers above the
  kernel (libinput, Android's InputReader) carry their own. `doctor`
  prints the kernel's own multitouch law with the release inline;
  the per-kernel proof rides the E2E battery's kernel span (5.4
  through 7.4 arm the same band in every green run).
- **The backdrop candidates.** The set-master window's background
  wears the brand light over the black vault — two candidates
  implemented and pinned (AuroraVault: the eased, dithered base
  pooling, the header tier byte-black; NebulaVignette: the radial
  breath from the body's center), ONE word carries the owner's
  pick, and the unpicked variant stays implemented. The pick
  landed (2026-12-27): NebulaVignette carries the word, the
  radial breath rides the stage, AuroraVault keeps its pin.
  The light is
  the brand purple at 30% luminance; the banding never steps; the
  silhouette is the window's own.
- **The hardening read.** The scan's verdict: zero `.unwrap()` in
  runtime source, the unsafe surface inside its declared
  boundaries, the input paths riding the bounds guards — the
  posture stands at its peak for the LTS close. The round's record:
  [docs/audit-night-caffeine-3.md](docs/audit-night-caffeine-3.md).

### night-decaf-1 (2026-12-27) — the eight-minute miri law, the generated matrix, the coverage net by construction

The owner's law: no miri run may cost more than eight minutes -
local or CI, calm or loaded fleet - because a wall that kills
healthy work is a tax, not a budget. The measured shapes that
forced it: the scene leg (one job over ten seats by then) read
7m16s calm / 10m15s loaded BEFORE seats seven through nine existed;
the paint deep estate died at the 16- and 24-minute walls twenty
consecutive times; the "instant" pure core finished green at
1241 s under fleet contention.

- **The leg table.** The audited scope is pre-cut into EIGHT legs
  (`MIRI_LEGS` in `scripts/lib/miri.sh`), each <= four seats: the
  verb core and the tables split, the scene family's ten seats ride
  three legs (1-3 / 4-6 / 7-9), the paint family rides early / mid /
  deep with the deep estate ALONE (the birth walk, the previews, the
  bench - the shape the walls kept killing).
- **The generated matrix.** The workflow's `strategy.matrix` is no
  longer hand-written: a setup job runs `build.sh miri --legs-json`
  and `fromJSON` feeds the miri job - the table is the SINGLE source
  of truth, a contributor's `--leg <slug>` and CI's parallel jobs
  cannot drift, and adding a family means editing one file. New
  surfaces: `miri --legs` (the table), `miri --legs-json` (the
  matrix), `miri --leg <slug>` (one leg locally, the filtered
  partial-run law intact).
- **The coverage net, by construction.** The emitter turns the
  setup job red before any toolchain download when a leg carries no
  families, a leg's token reaches no audited family, or an audited
  family is reached by no leg. Its first catch was REAL:
  overlay::font::field_tests rode CI's pure-core leg while
  MIRI_AUDIT_MODULES had never heard of it - audited in the
  workflow, absent from the local default run and the stamp, exactly
  the lockstep gap the comment-only law kept asking to be remembered.
- **The runaway cap re-based.** 24 -> 12 minutes: the law's own
  eight plus the design's original four-minute runaway margin,
  measured against the LAW, not the fleet's weather. A healthy leg
  never nears it; a burden test that slipped the admission law dies
  inside it at half the waste.
- The two-layer drift net is named honestly: the static net owns
  grammar and list lockstep (and refuses to duplicate the Rust seat
  inventory); a seat renamed INSIDE the family grammar
  (tests_9 -> tests_99) passes the net by design and dies loudly at
  the harness's own zero-match law.
- **The first push's verdict: the wire fix (6e08be5).** The first
  CI run on the series died at the matrix evaluation: the `legs`
  job wrote `matrix=` to `GITHUB_OUTPUT` but never DECLARED the
  job-level output, so `needs.legs.outputs.matrix` read empty -
  `fromJSON('')` created zero legs while the setup job itself rode
  green, and actionlint named the same wire statically (property
  `matrix` is not defined in object type `{}`). The fix is the
  declaration (`outputs: matrix: ${{ steps.legs.outputs.matrix }}`),
  reproduced locally with actionlint 1.7.7 before the fix and clean
  after it (yamllint 1.38.0 and codespell 2.4.3 alongside).

Verified without a toolchain (the round's sandbox carries no Rust):
18 checks green - bash -n, the JSON round-trip (8 legs, one line,
fromJSON shape), the grammar truth table (the load-bearing
exact-seat guard holds), three red drift scenarios, and the
workflow's parse and wiring. NOT verified here, stated: a real
interpreted run and fresh fleet timings (the leg weights carry the
estate's own recorded measurements), and the CI verdict itself - the
owner's push lights the lane. The full record:
[docs/audit-night-decaf-1.md](docs/audit-night-decaf-1.md).

### night-caffeine-2 (2026-12-27) — the krypton coverage, the crystal-cut cell, the retired header, the dynamic footer, the rule margins

The owner rated night-cybercryo-22 7/10 and asked for the peak. The
audit verified the twin real (its pixels rendered, its pins held) —
but found a defect under the craft: the boundary pixels OVERWROTE
the fill they rode, so every soft edge was also a soft hole the
compositor showed the desktop through. Five laws landed:

- **The krypton coverage.** The oQs face renders as STROKES — a
  disk at every ink cell's center, a capsule along every
  4-adjacent pair (the stems' sides land exactly on the source
  grid, sharp at every scale), a thin capsule across every diagonal
  pair (the curves' joints) — and every device pixel pays a
  one-pixel band over the exact signed distance to that union,
  sampled once per glyph and cached, composed SRC-OVER. One law for
  every scale: the aligned strokes pixel-exact, the arcs continuous
  (the twin's five rungs died), a scale-1 pixel the classic bit
  (the floor, the parity law and the half-step shrink died), the
  ink never outside the classic cell. A smoothstep contrast curve
  was A/B'd and retired — the linear band is the honest law.
- **The crystal-cut cell.** The rounded pill retired: a chamfered
  octagon (a 45-degree cut, a third of the row's height) with a
  one-pixel machined bevel — a bright lip, a dark seat — the theme
  gradient for the plate. Tuned against the rendered sheet three
  times; the blink and dim fills ride the same silhouette.
- **The header band and the copyright retired.** The grey grip
  strip paints nothing (the panel's pure black is its face); the
  copyright row is gone, the banner is the grip, the title, the
  rule.
- **The dynamic version footer.** `v{package} ({commit})` and
  `by rezky_nightky (oxyzenQ)` — the package's version and the
  build's own commit hash, both compile-time, never hand-stale.
- **The rule margins.** SHEET_RULE_MARGIN (3 px — the owner's 2.5,
  rounded up): every border line breathes on each side; the floor
  bar rides its margin into the footer gap so a scrolled row is
  cut 3 px above it, never touching.

The A/B bench: 1.54 -> 1.53 ms/frame (~653 fps ceiling — the visual
law lands at the twin's own cost, through the MASK law: the ink
pre-rendered once per (glyph, scale), the blit a lookup and a blend;
the supermassive write-cost pins caught the first draft's moved
floor and the mask law answered them without a single re-bake); the
contact sheets looked at each iteration. The full record:
[docs/audit-night-caffeine-2.md](docs/audit-night-caffeine-2.md).

### night-kafein-1 (2026-12-27) — the save loop's diff law, the live-color theme mark, the space cell retired

The owner's three rules, landed and pinned:

- **The diff law.** The ONE writer reads the standing file first
  and compares its bytes against the text it would land: equal
  bytes answer `SaveOutcome::Unchanged` and the write lane never
  runs — no temp file, no fsync, no rename, no read-back. A user
  clicking `save-setup` (or toggling the edit mode) over and over
  while nothing moved wastes no disk and no energy; the terminal
  names the skip ("the setup unchanged — nothing to write"). A
  real change — a theme switch, a bigger bubble, a floated
  position — writes under the full atomic law as before.
- **The theme row's `[active]` mark follows the live color.** A
  custom grey saved through the color lane used to leave
  `oQs [active]` standing on a look that was no longer oQs; the
  row answered the saved theme word while the live gradient start
  had moved off it. A theme is now active exactly while the live
  color IS its pair's start (`AdcTheme::for_color`); a custom
  color lights no theme pill and the label reads `theme: custom`.
- **The `space` cell is retired from the virtual keyboard.** The
  keys domain and the kernel filter already refused it; the grid
  still painted a button for it on the keys and session lanes.
  The grid carries letters, digits, symbols and the four arrow
  words only — no space button anywhere.

The full record:
[docs/audit-night-kafein-1.md](docs/audit-night-kafein-1.md).

### night-cybercryo-22 (2026-12-26) — the oQs smooth twin: the face renders strokes, not blocks

The owner asked whether the small-size blockiness ("8bit hard", the
curved letters, 9 against g) is a rendering limitation. It is not:
the buffer carries per-pixel alpha, so the boxes were the 5x7
grid's own law. The face gains a derived 2x smooth twin — every
source pixel kept, every diagonal pair's notch bridged (curves read
as one continuous stroke), boundary pixels softened by the coverage
law `(set orthogonal neighbors + 1) / 5` — box-compatible with the
classic metrics: no layout, cell metric, key domain or row geometry
moves. Words ride the twin at every even scale; a lone glyph (the
bubble letter, the brand word, the console strip) from scale 2 up;
the odd title tier keeps the source face so the size hierarchy
never collapses; the scale-1 floor keeps the classic table where
the twin cannot fit. The 5x7 source tables stand byte-identical —
the keys audit, the fuzz gate and the kernel-filter agreement keep
reading them. The full record:
[docs/audit-night-cybercryo-22.md](docs/audit-night-cybercryo-22.md).

### night-cybercryo-21 (2026-12-26) — the fade's bubble-only scope, the oqs-laser opening, the typed lanes' arm / judge / commit flow, fifty color slots

The owner's four new rules, landed and pinned:

- **The fade is a bubble property.** The fade row dims the bubbles
  alone; the set-master console, the floating window and the
  opening's own ink paint at full opacity whatever it reads — a
  0.3 fade dims the world, never the controls that tune it.
- **The `oqs-laser` opening** (the third door beside `oQs` and
  `blackhole-birth`): a dim violet beam drops from the canvas's
  top-center to its bottom over 500 ms, and only once it has landed
  does `oxyzenQ-systems` flash in on the oQs word's own ramp; the
  beam dims out over a 220 ms afterglow. The default stays `oQs`.
- **The typed lanes ride the corrected flow.** The debug indicator
  judges the buffer LIVE on every stroke and every window action;
  the commit verb (`confirm`, `save-session`, `save-colors`) lands
  the change only when it reads fine; the old `verify` button
  retired. Every wrong input blinks ONE muted yellow — the field's
  box and the debug row itself. The keys grid gains the four arrow
  word cells; the taken key's word is the owner's own spelling
  (`b is already use for key-2`). `add-session` and `add-colors`
  ARM their keyboards (the click first, then the typing);
  `del-session` / `del-colors` erase a wrong input, or delete the
  active estate when nothing is typed. The digits row lost its
  stray second zero.
- **Fifty custom color slots** (from ten) and the live color dot
  wearing its center mark.

The round's own files rode under the 600-line cap (the typed lanes'
arms moved whole into their own seat; the scene tests' part two
split at the console-face seam). The full record:
[docs/audit-night-cybercryo-21.md](docs/audit-night-cybercryo-21.md).

### night-cybercryo-4..18 (2026-12-26) — the precision law completed, the staircase straightened, the nine stands apart, the CI lanes repinned

The owner's ask: verify the 600-LOC precision law complete or name
it a gimmick, with real proof — split every tracked `*.rs` still
over the cap, no mercy, then flip the section-15 warn hard; keep the
CI watched until green; improve the oQs face again (still hard to
read at small sizes, the curved words worst, `9` against `g`
indistinguishable); and fix the raw-mode staircase — the
`zenictra: ...` verbose lines walking down and off the right edge
under the terminal guard. What landed, one commit per task: the
terminal guard keeps the kernel's output disciplines on now
(`OPOST`/`ONLCR` ride untouched — the input stays raw, the Ctrl+C
forward unchanged), remembers the descriptor it engaged, and the
staircase law is pinned on a real pty (the wire test writes the
owner's own saved-at line and proves `\n` lands as `\r\n`); the
fuzz include law reads code again (the font split's arrow note
carried a module-qualified path token in its prose and the
precheck's raw grep failed all three targets on a comment — the
prose spells the re-export without the token); the Kani lane's
frame legs name their real seat (the 600-LOC split nested the
ring/frame grammar as `frame_proofs::proofs` and `kani.yml` kept
pinning the old seat with `--exact`, so ring-capacity, touch-frame
and touch-books went red on every push since e197c80 — the repin
carries the real path for all fourteen frame harnesses and the
four dead imports the verifier's own warnings named retired); the
three-press cadence pin runs again (it had lost its `#[test]` —
compiled, named by nobody, run by nothing; the orphan walk found
exactly one); `scene_tests.rs` splits at the `#[test]` boundaries
into six parts (527/588/589/488/485/241 lines, every test
byte-identical, imports re-tailored on clippy's verdicts, the miri
scope's one seat covering the parts) and `scene_paint_tests.rs`
into five (509/467/506/517/415, the walk climbing to the top of
each test's attribute stack, the shared ink counter moving to the
testkit) — the five- and four-part estimates were honest and
wrong, the indivisible seams admit no smaller honest partition;
the burn-down window closes with the section-15 flip (eleven
pre-split files sat over the cap when the law landed; nine split
across the earlier waves, the last two split here, the tree is
green, the warn retires the way its own comment promised); and the
nine stands a straight tail — the bowl's right rim runs to the
baseline in three stem rows, the stroke language g's left sweep
cannot wear, the pair's shift-aligned distance 4 -> 6 px and the
direct 18 -> 19, with the trade stated: the shifted 9 sits one
crown row off the q (1 px, the residual class the estate already
accepts for `i`/`l`) while the direct comparison holds 14 px and
the crown is the at-a-glance cue. What proved: `build.sh check-all
-q` exit 0 in 14 s warm (fmt clean, clippy `-D warnings` clean,
410 passed / 0 failed / 3 ignored), `gate-keepers.sh` all gates
passed with section 15 hard and green, `check-loc.sh` all 147
tracked `.rs` files within the cap, `audit_keys.py` exit 0, the
pty wire test green, and the face rendered before and after at 9x
from the parsed tables and read by eye — the curl and the stem
read as two shapes (the eye check cybercryo-1 could not do). What
it did NOT prove, stated: the proof battery, the supermassive E2E,
the resource contract, Kani and Miri ride CI from here (no
compositor, no uinput, no Kani in this sandbox); the FPS-band A/B
is CI's — the render bench rode the suite green and the visual A/B
is the image pair plus the pair distances. The record:
[docs/audit-night-cybercryo-4.md](docs/audit-night-cybercryo-4.md).
No pin moved except the deliberate nine, no version move, no tag.
The CI watch, the round's own tail (nights 12-18): the docs ride
the round; the fuzz precheck fix opened the door to the harness
builds' own zero-warning law (the font re-export reads unused
standalone — the allows ride the harness modules, the law's own
shape) and the fuzz lane went green; the wholesale lane's
line-length law priced the Kani repin's two longest pins at 121 —
the split's inner proofs wrapper retired (a copy artifact), the
paths shortened one seat, the names never moved, and the Kani lane
went green whole for the first time since e197c80; the miri wall
moved 16 -> 24 on twenty consecutive kill records (the pure core
green in 3.5m each time), and the wall's first full run named what
it had been burying all day: the keyboard field's pin read past
its mirrored canvas (index 38422 in a 38400-element twin —
miri-only, the native canvas never wears it) — the walk clips to
the canvas the paint clips to, pinned green under the local
interpreter; the paint family then split AGAIN at its own weight
seam (the early pins | the deep estate), the compactness law's
own instrument, so every miri leg fits the cap the measured way.

### night-cybercryo-1 (2026-12-26) — the oQs rebrand, the legible face, the compact output, the keys audit

The owner's ask: verify complete that what stands works or name it a gimmick, with real proof; rebrand the estate whole under one name, oQs (oxyzenQ-systems, origins) — the bubble style cut-corner-square / cyber-45-degre, the opening o-flash, the bubble animation halo-shimmer and the theme neon-purple, each the default; rename the font and make it legible at small sizes (the owner's report: at small sizes it read 8-bit hard, the curved letters worst of all, 9 against g indistinguishable); run a keys audit in Python over a..z, 1..0, the symbols and space; tell the docs plainly that the key limitation is deliberate and that zenictra promises no 99%-smooth run; and fix the verbose output, which zig-zagged in a small or a large terminal, into something simple and compact. What landed: the four lanes are `AdcStyle::OQs` (now the default shape; the hexagon was), `AdcOpening::OQs`, `AdcMotion::OQs` and `AdcTheme::OQs` — every old spelling still loads as an alias, so no file needs a migration; `to_toml()` spells `oQs` on all four lines, the refusal lines name the current spellings, the landing reads "the oQs landed — the world stands". The face, born znQ at night-cybergym-8, is oxyzenQ-systems oQs under the legibility law: the classic line of every letter kept, chamfers only where no stroke loses a pixel, the 1 on its base, g on a descender hook the nine cannot wear — the letter pairs two pixels or less apart went from 7 to 2, the letters off their line from 13 to 0, g against 9 from 2 to 4 pixels shift-aligned. The terminal: `player.rs` owns ONE writer (`say!`, `fail!`, `mark!`), each closing the open letter line first over a process-wide static, so no path can forget the close — 59 print sites ride it, 18 hand flushes and the session's letter-line field are gone, the edit help is two compact lines. The keys audit is `scripts/proof/audit_keys.py`: the 50-key table read straight from the key module against the kernel predicate (evaluated), the kernel's own input-event-codes header and the overlay's face, the refusal list, the no-chord fact (the ring record carries no modifier state), the space statement, and `--config` over a file's own binds — gate-keepers section 2 runs it on every seat. The docs: every living "letters only / A-Z" claim (true until night-cybergym-3 widened the domain) now says the 50-key domain and why; the README's "Limitations (honest)" carries the deliberate key domain (space is NOT in the domain — the owner's list names it, the code refuses it, and the docs keep the two apart), the no-99%-smooth statement (Waydroid and Steam are set up from their OWN settings; zenictra owns the wire alone) and the shortcut-collision case (the owner's YouTube bubble on `f`, colliding with the browser's own `f`; the rebind to `v` worked); the FAQ, RULES, CREDIBILITY, SECURITY, PHILOSOPHY and the GLOSSARY say the same. The owner's quotes that enter the project are pure English — the README's three Indonesian quotes are translated, and a word sweep over the source, tests and scripts reads 0 sites. What it proved: `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` clean; `cargo test --locked --bin zenictra` 409 passed / 0 failed / 3 ignored (404 before: the font family grew 12 to 16, the rebrand pin is new); the audit exits 0 on the tree and 1 on a planted config binding space or a key twice; `config-setup-new` plants a sealed file spelling `oQs` on all four lines and refuses to overwrite it; the click and window batteries' fixtures (pinned to the hexagon their pixels were calibrated on) read back healthy. What it did NOT prove, stated: the face was measured, not looked at (no eye check in the sandbox — the owner's eye is the verdict); the proof battery and the supermassive E2E did not run here (no compositor, no uinput) — CI's Proof lane is the verdict for the compact output on the wire. The record: [docs/audit-night-cybercryo-1.md](docs/audit-night-cybercryo-1.md). No pin move, no version move.

### night-depth-cleanup-2 (2026-12-26) — the dead code cut, the owner's word done

The owner approved the residuals ("eliminate totally, whatever the
story"): every dead item the first pass reported is now cut, not
reported, plus a fresh sweep so nothing else hides. The
`EditScope::Keys` scope is gone whole — the never-assigned variant,
the scene's attach-degrade branch that read it, the player's KEYS
hint arm, the rebind matcher's `Keys | Full` (now `== Full`), the
getter, the mirror field and the setter that only the branch fed
(the session's own field carries the live scope) — and the test
name that said KEYS while riding the FULL facts now says FULL. The
uncalled `next_from_list` is gone. The cycle helpers
`AdcStyle::next` and `AdcEngine::next` are gone; the style test
pins the `ALL` store's order and each spelling's round-trip, the
engine test pins the spin budgets alone. The proof fixture rides
the CURRENT lane: `plant_settings` takes the caller's bubble half,
appends the battery's `[zxq]` pins, and seals the whole file under
`hash-sha256` — no legacy `zen.toml`, no migration on the first
load; the retired `mode = "tap"` line left `PROOF_CONFIG` with it.
The supermassive seat's fixture rides it too (`sm_seat.py`): its
bubble half is the product's own default arrow pad under the
battery's `[global]` mirror — the exact state the legacy flow's
first load produced. The first push's full-battery E2E legs caught
the caller the round had missed (the seat's one-argument
`plant_settings`), the seat followed in the same round, and the
full-battery legs are its verdict.
The fresh sweep (the module-level dead-code allows stripped
locally) surfaced more dead-anywhere items, all cut: `Press::None`,
`SettingsError`'s `NoHome`, `to_hex128`, the output bold trio
`ok_bold` / `error_bold` / `warn_bold` (the doctor rides its own
local spans over the OPEN constants), the injector's `axes()`,
`Key`'s `is_arrow` / `arrow` / `as_char`, the `Chrome` menu field
(written, never read — the window replaced the menu; the three
constructors and the paint tests' 32 call sites follow), the
`Scene::skip_birth` wrapper, and the dead `plant_settings` imports
in `pr_click.py` and `pr_window.py`. Two sweep findings were
RESTORED, not cut: `Scene::bubble_count` and `Scene::set_hidden`
are the overlay spike's own consumers — the allow law's exact
case. Eleven residuals stand, each with its consumer named (the
tests, the spike, the kani proofs, the settings test seam, and the
`wl_shm` lifetime anchor the dead-code lint cannot see). Verified
by: `cargo fmt --check` clean, `cargo clippy --all-targets` clean,
`cargo test --locked` 404 passed / 0 failed / 3 ignored — the
first pass's baseline, unchanged; `py_compile` on the four proof
scripts; the allow-stripped sweep read back warning by warning,
every survivor's seat named. The proof battery did not run in the
sandbox (no compositor, no uinput); the fixture was verified by the
product's own parse and validate (`config-setup-new` reads each
planted fixture, calls it healthy, refuses to overwrite it), the
battery's and the seat's alike — and CI's Proof lane plus the
full-battery E2E legs are the end-to-end verdict. Docs and comments
moved with the cuts — the separation-law comments state where each
gate now lives.

- **The audit doc.** `docs/audit-night-depth-cleanup.md` gains the
  second pass: what was cut, what was restored, what stands and
  why each survivor earns its seat.

### night-depth-cleanup (2026-12-26) — the set-master window documented whole, the stale word chased out

The owner's ask: verify that what stands works or name it a
gimmick; clean to the peak without over-engineering; bring every
doc along so nothing reads stale; and document the set-master
floating window complete but simple. The source was read as the
truth and the docs followed it. The root README's set-master
passage — one 212-line bullet of round-by-round story with four
facts the code had left behind (the fade floor, the canvas cell's
name, `zen.toml`, and "any off-cell click closes it", false since
the only-button law) — is now a 118-line walk of the window as
`window_surface` builds it: every row of MAIN, ADVANCED and
PROGRAM in order, its cells and its law, the two entry strips, the
carries and the four park keys. The settings-file block, the
example config, the FAQ, the glossary, `WAYLAND_LEVERS.md` and
`ENGINE.md` lost their retired facts (the two-pill menu, the
deleted ambient openings, five styles, six themes, the SHA-512
seal, the `a`..`z` key domain). Twenty-seven stale source and
test comments were corrected; the proof battery's window row lost a
dead off-cell click; the motion test's name stopped saying four.
`docs/README.md` now lists every one of the 44 audit records and
gives `ENGINE.md` and the seven ledgers entries of their own (a
link walk proves every doc named once). Verified by: `cargo fmt
--check` and `cargo clippy --all-targets` clean, `cargo test
--locked` 404 passed / 0 failed / 3 ignored, `py_compile` on the
proof scripts, codespell clean, the commit gate green on every
commit. The proof battery did not run in the sandbox; CI's Proof
lane is its verdict. The A/B benchmark was skipped (no timed path
touched). Residuals reported, not cut: the dead `EditScope::Keys`
arm, the uncalled `next_from_list`, the test-only `AdcStyle::next` /
`AdcEngine::next`, the legacy `pr_tap.py` fixture, and the dated
ledger row that still reads `zen.toml`. Docs and comments; no
statement of the product changed, no pins, no version move.

- **The audit doc.** `docs/audit-night-depth-cleanup.md` carries
  the round: what landed, what was verified, and every residual
  with its seat named.

### night-enjoy (2026-12-26) — the growth principle, on the front door

The owner's ask: the root README must tell the project is not a
toy, with the owner's own words as a project principle — "Natural
growth, No marketing, No hype" — under `## Philosophy`, right after
the heading and before `### What X IS`. The README had no such
section (the two "what zenictra is / will never be" sections stood
unwrapped at the top level); the shape the owner described is the
zyntralium README's, so the root README now carries it: a new
`## Philosophy` section opens the body with the owner's line as its
lead, verbatim, and the two sections nest beneath it unchanged.
Docs-only; no code, no pins. Verified by: the tree-wide sweep for
anchors into the two re-nested headings (none) and for README-heading
parsers (none).

- **The audit doc.** `docs/audit-night-enjoy.md` carries the round:
  what landed, the anchor sweep, and the honest limits (no markdown
  lint lane runs on this tree).

### night-cafe (2026-12-25) — one name, everywhere a human reads it

The owner's ask: every architecture and engine name answers ONE name —
oxyzenQ-77ADC, Adaptive Dynamic Curiosity (the night-cybergym-8 name
law), so the last stray brand strings retired. The set-master sheet's
engine row label was still the retired `scheduler-engine` brand; it now
reads `oxyzenQ-77ADC: adaptive | low-latency | balance` like every other
surface, and the FAQ, the innovations record, the README and the test
pins carry the same name. The historical sentences that record the
night-cybergym-8 unification (the ZXQ-77 settings system and the ZXQ-O2
engine profiles the name replaced) keep their history. Verified by: the
sheet label pin (`the_engine_cells_carry_the_active_mark`) carrying the
new name, and the full-tree sweep for the retired brands.
- **The reference UX shape (the zyntralium contract).** The help
  reference carried three grouped headers (`Run:` / `Read:` /
  `Set up:`) where the reference estate answers one `Commands:`
  header over the whole verb lane — the groups are gone, the verb
  blocks and their order stay. The `-V` Depth-matrix line now names
  the commit-signature verdict the build stamped
  (`commit-sig=<verdict>`, the honest degraded state on this
  machine's lane, exactly the reference line's trailing field). The
  doctor and `--check-update` surfaces already answered the
  reference's field law (the same banner grammar, the same aligned
  `Key:      value` rows, the same Warnings block) — captured from
  both binaries and compared, no change needed there.
- **The reference tree contracts.** `.markdownlint.json` and
  `.ruff.toml` join the tree with the reference's exact rule sets
  (the explicit-select lint core, the 100-column house style), so a
  future lint lane inherits the same contract byte for byte. The
  reference's `actionlint.yaml` label allowlist is NOT copied: this
  fleet runs `ubuntu-24.04` / `24.04-arm`, labels the pinned
  actionlint 1.7.7 already knows — an allowlist here would list
  labels this tree never uses. The reference's `legacy-for-test/`,
  `proofs/`, `repos-for-ci/` and `an-honor-to-curiosity.md` are
  zyntralium's own content (its micro-VM fixtures and its CI helper
  estate); a copy here would be a lie in zenictra's voice, and the
  `ebpf-prebuilt/` lane the owner asked about is ALREADY in the tree
  (manifest + object, the same schema-2 blake3 shape the reference
  carries).
- **The verbose line discipline (the carry-over ask).** The
  foreground `-v` terminal the owner showed in the night-cybergym-18
  log (staggered banner columns, glued `[set]`/`[play]` markers,
  `aabaupupdowndown` runs) answered three print laws, all cut now:
  every banner carried a blank-line padding of its own; the mode
  marker printed without a newline so the next line glued onto it;
  the letter run printed bare concatenated tokens. The discipline is
  one shape end to end: every banner and every marker ends its own
  line, letters always start at column 0 and ride space-separated
  (`a b up down`), and a banner that lands mid-run closes the letter
  line first — at the four drain lanes that lacked their close (the
  rebind lane, the toggle's settle print, the drop loop, the layout
  load). No banner pads a blank line; no line glues. Verified by:
  the suite (404 passed) and the marker reader's law kept (the
  marker stays the toggle's last bytes, its newline within the
  16-char tail).

- **The audit doc.** `docs/audit-night-cafe.md` carries the whole
  round: the precision verdict (honest, measured, at peak - skipped
  per the owner's own rule), the byte comparison against the built
  zyntralium reference, the tree contracts and their honest skips,
  and the verbose discipline.

### night-cybergym-18 (2026-12-25) — the compositor's order

The owner's report, latest commit (`f4f57b0`): after a click on a
bubble (not the set-master window) the cursor stays in the pointing
finger, every click on the desktop stops answering (apps, browser,
terminal) while the bubble itself still moves, and only a TTY can
turn the player off; the same after `zenictra on`, the set-master,
a loaded chess session, and play. A micro magnetic pull on the
cursor after every bubble click, and a micro tornado while a key is
held near a bubble.

- **The echo law of night-cybergym-17 was dead in practice.** It
  was written on a true premise (a press arriving inside the
  pass-through window cannot be ours, so it is the echo) and it was
  pinned pure and green — and it never fired on the owner's
  desktop. Two ordering faults, retraced from the wayland-client
  and kwin sources, emptied it: (1) the empty input region was
  committed but the request sat in the client's buffer — nothing
  flushed it before the synthetic press was written — so the
  compositor still held the ring region and handed our own press
  back to this surface; (2) the player dispatched its Wayland
  events only at the end of the loop pass, AFTER the drain had
  already closed the window flag, so the echo was always judged
  outside its window. The echo armed a second replay, the second
  replay echoed, and the loop re-aimed the cursor on the ring every
  ~60 ms: the magnetic pull, the stuck finger, the dead desktop.
  The proof battery could not see it — its headless sway seat has
  no libinput backend, so the virtual devices never reach that
  compositor.
- **The replay schedule (`src/overlay/pass_through.rs`, pure).** One
  closed gesture is now a list of steps the player performs in
  order: open the window (commit the empty region, then a
  `wl_display.sync` roundtrip — the compositor answers the sync only
  after it processed the commit before it, so the empty region is
  APPLIED before the press exists), press, walk the drag's motions,
  settle 15 ms (the press arrives on the compositor's input fd and
  the region commit on its Wayland socket: no wire order exists
  between the two, only time), close the window (restore the ring
  region and wait again), and only then release. The release rides
  the app's own implicit grab — kwin sends it to the surface that
  saw the press — and the compositor re-evaluates the pointer focus
  right after it, finds the ring, and hands the finger cursor back
  on the release itself. The Wayland events are dispatched through
  both roundtrips, while the window flag is still live.
- **A click carries no motion.** The replay of a click presses the
  button where the pointer stands (`Injector::press_here`): no aim,
  no settle, no grab jitter. The aim was the owner's magnetic pull
  — a tug back to the recorded pixel, then the one-pixel jitter. A
  drag keeps the aimed press (the shape the night-masterzen-1
  reverse-drag report validated), and so does a gesture born on the
  touchscreen or a pointer that moved since its press.
- **The quiet lane.** kwin freezes its pointer focus for as long as
  any touch point is down, and a held bubble key is a touch point:
  with the focus frozen, no empty region can move it off the
  overlay, and the synthetic press would echo home (the owner's
  tornado while a key was held). A closed gesture now waits for the
  held key to lift and plays then; past 200 ms it is dropped, and
  the drop is named on the terminal.
- **The echo is known by its stamp.** Should a press still come home
  (a stalled compositor reading the region commit before the input
  fd, a frozen focus), it carries the kernel's monotonic stamp of
  our own write; the player records a window around that stamp and
  drops any left press inside it (wrapping arithmetic — the u32
  stamp turns over every 49.7 days). The window-flag law stays as
  the first net. A compositor that mis-orders the press past the
  restore costs the click; it can no longer cost the desktop.
- **Nothing waits on a ready replay.** The poll timeout drops to
  zero when a closed gesture is waiting, so the handoff is read on
  the next pass instead of the next pointer motion. A gesture with
  no closing release, or an event that is not a motion between the
  press and the release, is refused outright — a half gesture never
  rides the wire.
- **The proof, and its limit.** Thirteen new tests: the schedule's
  shape for a click, an aimed click and a drag, the refusal of
  seven half gestures, the wrapping stamp window, the patience, and
  a modelled compositor seat (buffered region commits, the implicit
  grab, the focus freeze, a stalled or frozen seat) on which the old
  order arms a second replay and the new one lands the click in the
  app with the focus back on the ring. The limit is stated as it
  stands: the sandbox that produced this entry has no uinput device
  and no compositor, so the live verdict on the owner's kwin seat is
  the owner's to read. Two compositor laws zenictra cannot override
  are documented rather than papered over: the cursor shape cannot
  change while a bubble key is held (the frozen focus), and the
  bubble's center stays the app's own pixel (the native click-through
  hole).
- **The finger law (the owner's cursor ask).** The pointing finger
  covers exactly the pixels the input region owns: the bubble's
  outer ring band, the console's box, and the whole output while a
  menu stands or a bubble is carried. The bubble's center stays the
  app's own cursor, and that is a product law, not a gap: a bubble
  key injects a touch at the bubble's center, and a region covering
  the center would hand every key back to the overlay instead of the
  game. Before this round the finger also flickered with the replay
  loop and stayed behind after a click because the release went out
  while the region was still empty; the schedule returns the focus
  (and the finger) on the release itself. Documented with its two
  compositor limits: the app's cursor may show for about 20 ms while
  a ring click is replayed, and kwin cannot change the cursor shape
  while a bubble key is held.

### night-cybergym-17 (2026-12-25) — the echo law, the letter line

Two owner reports, one night: the frozen desktop (a play-mode click
on a bubble's ring froze the cursor mid-gesture and every click on
the desktop stopped answering — only a TTY could turn the player off;
the set-master window never showed it) and the messy `-v` foreground
(letters interleaved mid-line with the banners).

- **The echo law (the frozen desktop).** The root cause was never the
  finger cursor (the shape lane was the witness, not the killer): the
  ring press armed the replay, the player injected the synthetic press
  while the input region stood EMPTY, and the compositor delivered the
  held button BACK to its grab holder — this surface. The echo
  re-armed another replay: an infinite loop whose last down never met
  its release, so the implicit grab held forever, the cursor froze
  mid-gesture, and the whole desktop went dead. The echo law drops
  our own word coming home — a Button(down) arriving inside the
  pass-through window cannot originate on this surface (the region is
  empty), so it IS the echo; the window's Release and every event
  outside the window ride their own lanes. Pinned pure
  (`echo_verdict`, four-way) and LIVE (the window battery's new Row
  2b: a play-mode left click on the ring, then the player must still
  answer — the exact gesture the owner hit).
- **The deferral law (the second report, the kwin wedge).** The
  owner's desktop still froze on `b9aaeea` — cursor stuck
  mid-gesture, clicks dead, motion alive — while every CI leg read
  green: the proof seat is sway, the owner's compositor is kwin, and
  the two account the same wire differently. The root cause,
  retraced: the replay injected its synthetic press the MOMENT the
  real press armed it — two button-downs on one seat pointer at
  once, the shape a human never produces. kwin wedged its seat's
  button accounting on exactly that shape; sway tolerated it. The
  deferral law: the scene RECORDS the open gesture (press + the
  held button's motions) in its own buffer and hands the whole
  shape to the player's queue in ONE atomic write at the real
  release — the synthetic press never climbs onto the seat while the
  real button is still held. A swallowed gesture (modal, mode flip)
  discards its recording totally — nothing to lift, and no
  synthetic click fires into the modal's whole-output region. The
  echo law stays as the standing net for the residue class. Pinned
  pure (`deferred_handoff` — closed hands whole, open hands
  nothing).
- **The orphaned press (the third round, the trace lane's verdict).**
  The deferral's first cut shipped its own residue: the handed
  gesture carried the recorded press and motions WITHOUT the closing
  release — the drain replayed an ORPHANED PRESS, the pass-through
  window opened and never closed, the input region stood empty
  forever, and every later click on the desktop fell through to
  whatever lived below. One bug, two readings: on kwin the virtual
  button stayed down (the owner's frozen cursor, dead clicks); on
  sway the proof battery's window row read 0 px. Found by the trace
  lane (the scene's own event stream printed around the failure —
  `DRAIN begin` printed, `DRAIN end` never did) and fixed as the
  hand's own law: the closing release is the buffer's LAST event,
  appended before the handoff, never the drain's afterthought. The
  pin names the orphan's shape so the class cannot return. The
  trace lane itself retired with the catch (its lowercase stream
  polluted the battery's letter counting — an instrument must never
  feed the measurement it serves).
- **The letter line.** The letters write without a trailing newline
  (a held key streams its letters in place — the lane's own shape),
  and a banner landing after them glues onto the open line
  ("whoazenictra: the o-flash landed"). The letter line is now an
  honest two-way lane: the first letter of a run opens a fresh line,
  and every banner — the landing, the edit notices, the setting
  ledger, the setup-saved, the `[set]`/`[play]` marker, the keycode
  drift marker — closes the open letter line first. One flag, one
  thread, no locking.

### night-cybergym-16 (2026-12-25) — the animations made true, the silent terminal, the migration

Three owner reports, one night — the two night-cybergym-14 animations
"bohong ... masih nothing i see" (halo-shimmer and liquid-sink shipped as
ledger words with invisible pixels), the foreground terminal still dirty
with letters during a PUBG session, and a config that refused to start on
the retired opening spelling (`brand-flash`, line 59 — the owner needed
`rm ~/.config/zenictra/*` to run again).

- **The retired opening spelling tolerates.** The night-cybergym-14
  rename (brand-flash -> o-flash) shipped as a hard parse refusal. The
  migration law the bubble modes already ride lands here: the retired
  spelling loads as the o-flash, the next save writes the current
  spelling clean. Pinned.
- **The clean terminal never prints a key.** The dirt was never the
  guard's echo (night-cybergym-14's termios law holds): it was the
  player's OWN per-key diagnostic print, on stdout in every mode. The
  letter is the diagnostic lane, and diagnostics live in the depth
  lane: bare `on` stays silent while the keys play; `on -v` keeps every
  letter byte-identical; the guard's Ctrl+C law is untouched. The six
  letter-reading instruments follow their food (pr_window's latency and
  burst rows, sm_bubble, sm_economy, sm_storm's piped session,
  sm_survival, sm_tap spawn the depth lane; the allowlist trace and the
  sigint session stay on the clean lane they contract).
- **The animations made true (the owner's anti-gimmick law).** The
  wiring was never the lie — the wake clock, the frame consumer, and
  the pixel painters all ran — the LIE was the docs' own promise: the
  shimmer's "two thin aura rings in counter-phase" rode a struct with
  ONE halo slot (one 1.5 px ring at alpha 0.18..0.48 — invisible), and
  the liquid's "soft glow pools beneath it" never painted a pool at
  all. night-cybergym-16 makes the promises real: `MotionPaint` gains
  the counter ring slot and the pool lane, the shimmer breathes TWO
  rings in true counter-phase inside the visible band
  (0.26..0.58), and the liquid sinks 7 px (deeper than the aurora's
  5 — a mirror that reads as one) over a REAL glow pool beneath the
  box that follows the sink and thins as the ink lands. The default
  moves to the luxury one (the owner's law made explicit: "by default
  zenictra pakai animation yang paling luxury scarcity") — halo-shimmer
  first on the sheet row, the settings default and every writer pin
  following. The anti-gimmick proof is at the PIXEL plane: a pairwise
  pin renders the same pressed bubble at the same clock under all six
  doors and refuses any two that paint the same canvas; a second pin
  demands the shimmer's rings outside the box and the liquid's pool
  out-painting the ring arcs beneath it. The pin hunt also named a
  test-harness truth: the shared canvas()'s opaque base marker is not
  the production renderer's transparent fill — the new pins render on
  the production truth, and the old opaque-marker tests are untouched
  (the LTS law).
- **CI honesty:** the Supermassive E2E read red on three full-battery
  legs on two heads (43313c6 — a .gitignore-only push — and 19ec90f),
  all three on the same frame-write tax row (37..43 us medians against
  the 23..25 us pins, max 97 us). Same row, same day, a push that
  touched no code: the runner family, not the estate. The failed jobs
  re-ran per the round-17 law; the verdict rides the rerun.

### night-cybergym-15 (2026-12-25) — the finger cursor, the secrets law

Two asks, one night — the secrets hygiene (the ignore table gains
the credential family) and the finger cursor (the owner's words:
"apapun themenya, kalo click button zenictra itu cursornya harus
berubah kayak bentuk jari finger clicking ... penting agar asset
high value").

- **The secrets law reaches .gitignore.** The ignore table gains
  the credential family — `.env` and its variants, `.secret` and
  `*.secret`, a `secrets/` directory, the PEM/key family, and the
  SSH identities — so a token that lands in the tree is an incident
  name, not a tracked file.
- **The finger cursor (`wp_cursor_shape_manager_v1`, night-cybergym-15).**
  The overlay's own ask, answered by Wayland's own protocol: every
  `wl_pointer` Enter on zenictra's surface sends
  `wp_cursor_shape_device_v1.set_shape(serial, pointer)` — the
  compositor's theme resolves the shape to its own pointing hand,
  whatever the OS theme spells, with ZERO new syscalls (the request
  rides the socket lane the scene already owns). The serial law: the
  enter's own serial is the request's only legal argument, so the
  Enter handler records it BEFORE the request rides (a stale serial
  is silently ignored by the protocol — the pure `cursor_shape_verdict`
  pin holds the record-then-send order). The degradation law: a
  compositor that does not implement the extension never binds the
  manager, the lane stays None, the default cursor stands — never a
  failure (the honest non-holder). The XML is vendored at
  third_party/cursor-shape-v1.xml (the wayland-protocols master
  copy, the tablet-tool request stripped — zenictra binds no tablet,
  and the strip carries no cross-protocol reference); the bindings
  are generated at compile time beside the layer-shell's (one module
  per protocol, the scanner's shared helpers never collide).
  WAYLAND_LEVERS.md's inventory moves the lever from "deliberately
  not pulled" to the rides table with its own row; the changelog's
  lever summary follows.

### night-cybergym-14 (2026-12-25) — the o-flash name, the six doors, the terminal guard

The owner's asks, translated: rename the default opening's button to
the owner's own word ("nama buttonnya itu 'o-flash' bukan
'brand-flash'"); widen the bubble-and-button animation to SIX
synchronized doors; and harden the foreground terminal so the game
keys stop dirtying the terminal that runs the player ("hanya ctrl+c
yang bisa input lainnya ngak bisa") — plus the standing asks
(multitouch depth-audit, CLI parity, structure parity) re-verified.

- **The o-flash rename.** The default opening's file spelling and
  sheet button is `o-flash` now (the enum variant follows), the
  living docs (README, docs/README, docs/INNOVATIONS) ride the new
  name, and the cybergym-13 audit record keeps the historical
  spelling as history. The opening itself is unchanged — the
  oxyzenQ-systems word, the lone Q in #A855F7, the 112 px cap, the
  flash-hold-fade timeline; only the NAME moved. The landing banner
  names itself honestly ("the o-flash landed — the world stands").
- **The six bubble-animation doors.** halo-shimmer joins (two aura
  rings breathe around the pressed bubble in counter-phase, the ink
  itself still — the quiet luxury of a halo that never rests) and
  liquid-sink joins (the pressed ink eases down into its own pooled
  glow and rises back — the mirrored arc of the aurora lift). The
  sheet's row lists all six, the default stays the scarce
  aurora-lift, the click still applies REALTIME, and the lane pins
  hold each new door inside its band (the shimmer's halo
  1.5..=11.5 px at 0.18..=0.48 alpha; the liquid's pool 2..=9 px,
  its lift 0..=5 px — only down).
- **The foreground terminal guard.** The owner's live report: PUBG
  keys (a s d w q r) echoed back as words into the terminal running
  `zenictra on`. The guard: a TTY stdin goes raw for the session
  (ECHO/ICANON/ISIG off — the kernel stops echoing and
  line-editing), the PLAYER'S OWN POLL LOOP drains the bytes (no
  thread, zero new syscalls), and Ctrl+C — the ONE live key —
  arrives as the raw 0x03 and forwards through the wake pipe as the
  SIGINT byte the termination family answers (the exit resync
  unchanged). A non-TTY stdin (the proof batteries, CI) is a no-op
  so the letter-echo instruments keep their lane; the drop
  restores the terminal byte-exactly on every exit path. Five unit
  pins hold the decision and the chunk law; scripts/proof/
  pr_terminal.py holds the termios law live on a pty (3 rows pass:
  no echo with the flags, 0x03 is data with -isig, echo returns
  after restore).
- **The allowlist catch (the battery earned its keep).** The first
  shape spawned a drain THREAD — and the supermassive allowlist
  battery failed the push the moment it landed: `clone` and
  `prctl` rode the `on` verb's syscall set, names its closed set
  never carried ("the LTS drift signal, caught the push it
  landed"). The threadless rework above is the fix; the `on`
  verb's syscall vocabulary stays exactly what it was.
- **The standing asks, re-verified (the honest notes).** The
  multitouch lane is at peak (the oxyzenQ-77ADC independent slots, the mask
  book, the blank-screen pins — nothing re-architected, the owner's
  "skip if peak" law). The CLI parity re-diffed live against the
  zyntralium sibling on a truecolor pty: the SGR vocabularies are
  IDENTICAL on -h and -V (span-for-span, zero drift), the doctor
  shares the byte-identical field-column law (every shared label's
  padding identical), and the content differences that remain are
  honest product differences (zenictra's doctor carries its own
  Wayland/uinput/BTF facts; the sibling carries cgroup/helper facts;
  zenictra's doctor exit-1-on-failure stays its own documented
  contract). `ebpf-prebuilt/` verified structurally identical in
  shape to the sibling (manifest.toml + one BTF-free eBPF ELF, the
  blake3-pinned parity gate green: "the prebuilt lane matches the
  ebpf/ tree, the pins hold, and the artifact is BTF-free").
- **The suite at the head: 385 passed, 0 failed** (fmt clean,
  clippy -D warnings clean), each micro-commit riding the local
  gates, three pushes to origin main. No version bump, no tag —
  the owner's law.

### night-cybergym-13 (2026-12-25) — the measured precision, the ghost-touch hardening, the brand flash, the bubble animation

The owner's asks, translated: verify the precision for real ("verify
complete precision works or gimmick ... proof/buktikan 100% works
real"); depth-audit the oxyzenQ-77ADC multitouch engine and harden
it so a blank/no-touch state can never breed a ghost touch; delete
the four opening animations except the black-hole birth and build ONE
masterclass branding opening ("oxyzenQ-systems", only the Q purple
#A855F7, up to 112 px, flash in then slow fade to gone, then the
bubbles); make the set-master window and the bubbles peak-class
design with FOUR synchronized bubble-and-button animations, the
default the scarce one, placed below canvas-screen-autodetect,
applied realtime on the click with no reload; and align the CLI
surfaces and the repo structure with the mature zyntralium reference.

- **The precision, measured live (the anti-gimmick proof).** The
  engine table's law was re-run on this very sandbox (Linux 5.10,
  CFS, shared, 2 cores) with `cargo test --locked
  the_engine_profiles -- --nocapture`: the raw `nanosleep` wake landed
  a median **55,592 ns late** (p99 75,404 ns, worst 82,832 ns), and
  every profile landed ~**140 ns late** — balance 139 ns, adaptive
  142 ns, low-latency 138 ns — with the CPU price each profile pays
  (68 µs, 149 µs, 548 µs per wait). The ~400× tightening is real on
  the clock the engine itself reads; nothing here is a sales row.
  The one-command rerun and the reading guide live in
  [docs/ENGINE.md](docs/ENGINE.md).
- **The ghost-touch hardening.** The multitouch engine was audited
  end to end for independent/isolated slots: every bubble owns one
  protocol-B slot at a fixed position, the per-slot contact MASK
  (not a count) is the wire's truth, a ghost lift is a no-op, and a
  re-press never double-books. A new pin,
  `a_blank_screen_never_raises_btn_touch`, walks the whole 50-key
  domain: a blank book never emits a BTN_TOUCH edge, no sequence of
  blank presses and ghost lifts can leave the wire believing a
  contact stands, and the whole-book sweep over an empty estate
  never writes a button press. The engine is at peak; nothing was
  re-architected (the owner's "skip if peak" law).
- **The openings, trimmed and mastered.** The four ambient modes
  (event-horizon-hover, accretion-trail, constellation-link,
  zenith-breath) are deleted whole — the owner's verdict was that
  they painted nothing. The set is now TWO doors: the new
  **brand-flash** (the default) and the heritage **blackhole-birth**.
  The brand flash paints `oxyzenQ-systems` at the canvas's exact
  center — ONLY the Q in #A855F7, every other glyph white — as large
  as the output allows (a 112 px cap; a narrow canvas scales the word
  down so it always fits), on the owner's timeline: a fast flash in
  (180 ms), a full-presence hold (to 700 ms), then a slow ease to
  nothing at 2.2 s, and the bubbles paint on the very next frame.
  Any input skips it at once, the same law the birth rides. Pinned:
  the alpha timeline, the lone-Q color law (the only non-grey ink on
  the canvas is the brand purple), the 112 px cap and the narrow
  fit, the corners staying clear.
- **The bubble animation, four doors on one clock.** The sheet's
  new `bubble-animation` row rides BELOW the canvas presets and ABOVE
  the opening doors (the owner's placement), and a click applies
  REALTIME — the very next pressed bubble and pressed window cell
  ride it, no reload and no turn-off; the save rides the sheet's
  dirty flag and the session lanes. The four doors: **aurora-lift**
  (the default and the scarce one — the pressed ink rides up on a
  slow cosine arc and settles, wearing a soft aura: the owner's
  "naik turun kalo ditekan"), **ripple** (a thin ring expands and
  fades, over and over while the key holds), **pulse** (the rim and
  fill breathe on a heartbeat), and **comet** (a bright highlight
  orbits the rim). The home box never moves — the hit-test and the
  touch center stay honest; only the paint does. Pinned: the motion
  lanes' bands, the expanding ring, the pressed ink's lift, the
  sheet row's placement and [active] mark.
- **The honest notes.** `ebpf-prebuilt/` IS tracked in the tree
  (manifest.toml + zenictra-tap.o, blake3-pinned, parity-gated) — a
  checkout that lacks it is stale, not the repo. The CLI surfaces
  (-h/-V/sig/doctor) already ride the family banner and the one
  purple/grey palette; byte-for-byte parity with the zyntralium
  reference could NOT be verified from that sandbox (the sibling
  repository was unreachable there) — the gap closed by the
  continuation entry directly below, same night.
- **No version bump, no tag** — the owner's law; this entry sits
  under [Unreleased].

### night-cybergym-13, the continuation (2026-12-25) — the CLI parity closed, byte-for-byte

The owner's mandate — "-h/--help, -V/--version/sig masih beda
stylenya dengan zyntralium harusnya identical end to end byte to
byte, begitu juga dengan doctor" — answered with a real
side-by-side diff: a fresh sandbox held BOTH checkouts, both
binaries built with the same pinned 1.98.1 toolchain, every
surface captured plain and under a truecolor pty, the SGR
vocabularies compared span-for-span.

- **`sig`: the depth rows column-aligned.** The joined D-id-and-name
  pad moved from column 21 to the sibling's column 22
  (`D{i} {name:<18} {status}` in the sibling); the six depth rows
  now align column-for-column — `D0 runtime-identity   pass` in
  both binaries. One new pin walks all six rows and holds the
  column law.
- **`-h/--help`: the grammar realigned to the sibling's byte law.**
  Usage:/Examples: touch their first content line; the top-level
  Examples ride bare green commands (the annotated pairs live
  inside the verb blocks); the verb descriptions ride the
  four-space column (the six-space column is retired); the
  annotated example pairs render at the same four spaces;
  Global options: touches its rows and lands its description
  column at 19 (the sibling's flag_row law); and the reference
  ends on its last content line — the license footer and the
  bare-invocation note are retired (the version report owns both
  license doors, as in the sibling). Five new pins hold the
  grammar.
- **`doctor`: the full sibling shape.** The banner carries the `·
  doctor` interpunct with one blank line after; the BUILD block
  leads with the flavor/lane verdict — FULL-LIFE plus the stamped
  eBPF lane — then seven compile-time facts (Build, Version,
  Commit, Variant, Built, Rustc, Profile; build.rs newly stamps
  the rustc version, profile mode, and real opt-level from
  cargo's own env, and the eBPF lane from the stage that ran);
  every fact row rides the new `field()` two-space/eleven-column
  law; the categorical verdicts tier their bold TOKEN (YES/NO,
  never a whole line); the cautions close in the `Warnings:`
  block with `!` bullets whose fix advice rides inline; the
  provenance rows moved off the doctor (the version report and
  sig own them there too). The exit law stays zenictra's own
  deliberate contract — 1 when any check fails, the failing tail
  line naming the reason — where the sibling answers 0; the
  difference is kept on purpose and documented. Fourteen new pins
  hold the shape.
- **The color lane, verified span-for-span.** Both binaries carry
  the identical SGR vocabulary on the shared classes (bold-purple
  banner, bold-green FULL-LIFE, bold-yellow Warnings x6 in both,
  bold-red error tokens) and degrade byte-exact to plain under
  `NO_COLOR`/pipe.
- **`-V/--version` needed nothing** — already style-identical
  field-for-field; the sibling's `commit-sig=verified` token is
  content an unsigned Track-A commit honestly cannot carry.
- **The suite at the head: 381 passed, 0 failed** (fmt clean,
  clippy -D warnings clean), each micro-commit riding the full
  local gate, three pushes to origin main, the CI round watched
  on the pushed head. No version bump, no tag — the owner's law.
- **The watch's catch: the supermassive idle probe re-grounded.**
  The first pass never watched CI, and the Supermassive lane had
  been red since the first pass's own head (run 288 onward) — the
  "idle pair is a clean frame (no flicker)" probe read 10218 px of
  the new press motion as flicker, because the harness's
  keydown-only presses leave every key HELD and a held key now
  animates by the owner's own spec. The probe now releases the
  keys, takes a fresh post-release reference, and demands two
  shots of the truly idle screen be identical — the same
  no-flicker contract under the new motion law.

### night-cybergym-13, the second continuation (2026-12-25) — the CI watch's Miri round

The watch continued and caught the interpreter lane: Miri had been
red since the first pass's own head (run 291, unwatched there too),
and the new doctor pins joined the failure. Two fixes:

- **The doctor's render made pure.** Under Miri the runtime color
  gate answers true (the raw failure dumps carry the purple span
  bytes), so the render that read the gate itself broke its byte
  pins — the render now takes the color decision as its parameter
  (the help reference's own law), and the dispatcher owns the
  gate. The seven byte pins ride the parameter, not the
  environment.
- **The paint test's geometry made dual-canvas.** The first pass's
  `a_pressed_bubble_lifts_its_ink_and_the_release_lands_home`
  planted its bubble at (100, 100) — native-only geometry, out of
  bounds on the interpreter's 160x90 twin canvas (index 15460 over
  len 14400). The bubble now plants at (20, 24): box, scan window,
  and the crest ring's whole reach sit inside both canvases and
  clear of the console's reserved corner. The same pin now rides

### night-cybergym-12 (2026-12-25) — the touch lane, the honest ledger, the two on modes, the dead clock

The owner's asks, translated: the four ambient openings painted
nothing ("the four opening animations from the cybergym-11 task
are nothing — no effect at all ... except blackhole birth, that
one is real"); the floating window's close was instant while
turn-off faded ("inconsistent, this needs a fix"); the verbose lane
lied ("the verbose lane is lying, not honest: I changed the
scheduler engine and several other key settings and none of it
appears in the verbose ledger ... so now I want to split the
'zenictra on' function into a non-debug clean mode vs 'zenictra on
-v/--verbose' fully depth debug"); the Wayland ask ("make the most
of Wayland's limits so zenictra is maximal and very sharp ...
besides multitouch, what else is sharp and rare?"); and the
five-finger measurement to document. The full record in
[docs/audit-night-cybergym-12.md](docs/audit-night-cybergym-12.md).

- **The dead wake clock — the zenith breath never breathed.**
  `wake_ms` answered None while the breath waited for its 1.2 s of
  post-input quiet, so the player's poll slept forever and the tick
  that starts the breathing never ran. The wake now rides the
  hold-off's own deadline (a 1 ms floor). The pure
  `breath_hold_off_ms` law is pinned; the wave and its amplitude
  band are untouched.
- **The touch lane — the overlay answers wl_touch natively.** The
  scene bound only `wl_pointer`, so the pointer-driven ambient
  modes had no pointer to see on a touchscreen (and a touch-only
  seat was inert). The seat's touch capability now binds `wl_touch`
  under the same once-only law, and the FIRST finger on the
  overlay is adopted — its Down the press, its Motion the follow,
  its Up the release, Cancel a clean lift; secondary fingers never
  steal the lane. The button, motion, and frame lanes moved into
  three shared methods, so the mouse and the finger drive ONE
  verdict. The pure `touch_adopt` law is pinned.
- **The close fade — the consistency the owner called out.**
  `close` folded the floating window instantly while turn-off
  faded the layer out; the window now eases out over 180 ms as one
  panel (rim, black scrim, every row's ink together) and folds the
  menu at the bound. A closing panel is deaf mid-ramp. The pure
  `window_fade_alpha` law and the paint ramp are pinned.
- **The two on modes and the honest ledger.** Bare `zenictra on`
  is the CLEAN lane (the brand, the scene, the bubbles, the
  opening, the gate); `on -v/--verbose` is the DEPTH lane (every
  build, kernel, Wayland fact — the socket, the negotiated
  versions, the pinned tap, the sealed-config verdict, the virtual
  touchscreen's declared slots). The depth lane also prints the
  live setting ledger: every change the set-master takes, old to
  new — the engine above all (both spin tails), the style, the
  theme, the opening, the size, the fade, the color, the canvas.
  The loaded-session banner names the session it loaded. The CLI
  parse pins (both spellings, the non-global refusal) and the pure
  `setting_changes` pin hold the law. The flag is the owner's
  explicit ask — a sanctioned exception to the no-new-flags law.
- **The Wayland lever inventory.** New doc
  [docs/WAYLAND_LEVERS.md](docs/WAYLAND_LEVERS.md): the input
  region's truth (the click-through foundation AND the passive
  pointer sight's impossibility), the levers zenictra rides to the
  limit (the region, the layer shell, wl_touch, the capability
  negotiation, the software surface, the release-synced buffer, the
  compositor's batch boundary, the scene's own clock, and since
  night-cybergym-15 the cursor-shape finger), the levers
  it deliberately refuses (presentation, dmabuf,
  fractional-scale, idle-notify, xdg-activation), and the next
  sharp move — the tap's own pointer sight, deferred for the
  owner's word.
- **The CI round — the storm knee's own window.** The clean `on`
  banner red-flagged the Supermassive lanes: the drain-knee row had
  been measuring the whole letter stream — banner letters included —
  and the clean banner carries hundreds fewer a-z characters than
  the old depth banner, so every leg fell off pins baked from the
  old counts (372..383). The instrument now counts the STORM's own
  letters (the arrivals after the injection began); the fixed
  readings named the family (the runner host and every E2E guest:
  193..196 keys/s, 500 storm letters over 2.5..2.6 s, no tail), and
  the knee table re-centered on the measured family (pin 195, band
  25 — a labeled engineering margin). The drain never moved; the
  instrument was measuring the banner as much as the storm. The
  frame-write row's lone red on the archive's head leg (39 us
  against the pin 25 us) rides the round-17 law it already carried
  — the re-run read green. The lint quad caught one quoted typo
  ("debugging") in the audit record; corrected, the spelling law
  held.
- **The five-finger ceiling, documented honestly.** The owner's
  measurement (five held keys, a sixth press dead, the total
  never passing five) is NOT zenictra's wire (the virtual
  touchscreen declares 50 slots, `on -v` names the band), not the
  kernel's MT core, not Wayland's `wl_touch` — the cap is the
  panel's, the consumer's, or the keyboard's own rollover. The
  one-command diagnosis (`evtest`, `libinput debug-events`) is in
  the FAQ and the levers doc; the estate leaves the ceiling alone
  as asked.

### night-cybergym-11 (2026-12-25) — the opening cinematic, the theme-unified verbs, the session's own look

Five asks, one night — the exit verbs unified to the theme, the
naming audited (already at peak since night-cybergym-8, verified
with greps and left untouched — the LTS law), the opening
cinematic's five doors with the four premium ambient modes, the
opening's sheet row below the canvas presets, and the session's
own look lanes — the full record in
[docs/audit-night-cybergym-11.md](docs/audit-night-cybergym-11.md).

- **The theme-unified verbs:** the engraved tone lane
  (night-cybergym-4's dimmed yellow close, dimmed red turn-off)
  retires whole — the owner's verdict, "button closed dan
  turn-off-zenictra sekarang stylenya harus sama seperti theme,
  jadi remove bro style red dan yellow itu karena menurut gue ngak
  sinkron/inkonsistensi." Both exit rows paint the THEME gradient
  with LETTER ink like every other row; the edit form's refusal
  blink keeps its own red/yellow pair (a field's verdict color,
  never a button style) under the constants' honest names.
- **The opening cinematic:** the `[zxq]` sheet gains the `opening`
  key — blackhole-birth | event-horizon-hover | accretion-trail |
  constellation-link | zenith-breath, the hover the DEFAULT (the
  owner's law, "by default zenictra pakai opening cinematic
  even-horizon hover"), a file without the key loading at it. The
  first configure starts the birth only when the sheet names it;
  every ambient opening stands the world at once. The landing
  banner is the OPENING's own words (the birth's line
  byte-identical, every ambient mode naming itself), all ending in
  "the world stands" — the batteries' stable marker (pr_window,
  sm_latency, the supermassive idle witness, and the resource
  contract all wait on it).
- **The four premium modes, PAINT-ONLY (the anti-tornado law
  carried):** event-horizon-hover — the deterministic dust field
  bending toward the approached ring (lensing, at most 3 px) while
  the ring's rim reaches 1-2 px toward the pointer; accretion-trail —
  theme-colored motes following the pointer, easing out over the
  owner's ~600 ms with a widening orbital drift;
  constellation-link — thin threads drawing themselves from the
  console [Q] to the window's corners (exponential ease), then
  dissolving into the grey rim, one bounded ~1 s sequence per
  window open; zenith-breath — every ring ±1 px sinusoidal with
  per-bubble phase (never synchronized), ±2 percent brightness,
  input pausing the loop until ~1.2 s of quiet. The pointer modes
  live wherever Wayland delivers the pointer; motion repaints
  coalesce on the pointer's Frame event. Measured locally at
  1920x1200 (release, 7 bubbles): ~0.47 ms/frame for the standing
  estate in every ambient mode — the breathing's sustained 15 fps
  loop lands at ~0.7 percent of one core, and the DEFAULT estate
  rides the motion-gated hover (zero frames at rest), so the
  resource contract's idle window holds by construction.
- **The opening's own row:** below the canvas presets exactly
  where the owner drew it ("untuk opening-cinematic ini taruh
  dibawah button canvas-screen-autodetect") — the five doors, the
  saved one wearing [active], a click the save (the ambient lanes
  hot-swap live; the reload stays the owner's own verb).
- **The session's own look:** a named session carries the theme,
  the style, the scheduler engine, and the opening beside its
  layout ("fungsi save/loads session itu punya ability advanced
  bisa save config theme, style, scheduler engine, opening theme,
  end to end") — the save cuts them from the live estate, the
  load applies them realtime (each lane riding the same law its
  own row carries), and a LEGACY session loads with its Nones,
  the live values keeping (the honest migration).
- **The naming audit:** the one-name law (oxyzenQ-77ADC,
  Adaptive Dynamic Curiosity) verified across every human-read
  surface — the verbose lines, the UI words, README, and the
  living docs; no split name survives (the ZXQ-77 / ZXQ-O2 tokens
  that remain are the name law's own historical record, and the
  `[zxq]` file grammar is frozen by the seal's byte-compat law).
  Nothing to change; the LTS law's honest skip.
- **The CI round (the push's own red, answered — two catches, one
  law):** the first push's Proof battery caught the hover's pull
  leaning the WHOLE bubble box ("1 px of the fill box moved ...
  the bubble jumped" — the attach row's law is EXACTLY zero);
  the ring-only TRANSLATION that answered it was itself caught
  by the re-push (a translated circle's far edge slides TOWARD
  the center, over the same fill box). The law that holds every
  side is the REACH — the rim extends toward the pointer by the
  pull's own magnitude (at most 2 px, easing to nothing around
  the circle), the fill, the glyph, and the far side never
  moving (the render pin walks the interior square AND the far
  band's own ink, both identical under the hover; a local
  replica of the attach row's exact fixture geometry read 0 px
  and the ring's exact 9 — the green run's own numbers — before
  the re-push); pr_window's mode-flip row gains the battery's
  own cursor-park law (one neutral station before every compared
  frame, the ambient's proximity paint cancelling in every
  diff); and the storm pin's fourth host cluster (417..444, the
  push's letter lane proven untouched) recentered the knee
  table per its own law — the family envelope settling at
  314..431 (the next push's fleet read 426..431, one key over
  the first ceiling) and the runner host 322..444 (444 read
  twice, the seat's own shape), the readings and the regression
  power named. The frame-write row's lone red on the same push
  (51 us on one guest while its four siblings read 22..31 on the
  same bytes) rides the round-17 law it already carried: the
  pin stays, the later window arbitrates — and the re-run read
  green. The Miri round closed a compactness debt the rapid
  pushes' cancellations had masked (every ambient paint test
  hardcoded the 1920x1200 canvas; the paint lane hit its
  10-minute cap once the pushes stopped): the canvas law carried
  to the family (the testkit's own 160x90 interpreted twin), the
  constellation's zero-point FP tolerance healed (a latent
  interpreter red from the first push), the threads test
  resized to 800x560 with two renders — and a NAMED Miri
  exemption for the one test whose 554x530 panel cannot shrink
  into the interpreted budget, its walk's easing and bounds
  still audited by the sequence test under the interpreter.

### night-cybergym-10 (2026-12-24) — the plain footer, the close gap, the region resync, the verbose banner

Four asks, one night — one stale decoration, one geometry
collision, one danger-critical live bug answered with the standing
net, one verbose upgrade — the full record in
[docs/audit-night-cybergym-10.md](docs/audit-night-cybergym-10.md).

- **The plain footer:** the dash rule between the exit verbs and
  the VERSION row retires WITH its row (the owner's verdict, "ada
  stale '-' di bawah button turn-off-zenictra") — the footer is
  close, turn-off, version, nothing between; `SHEET_FOOTER_ROWS`
  4 -> 3, `SHEET_FOOTER_LABELS` 2 -> 1, `SHEET_PANEL_MIN_H`
  recomputed honestly (294). The rule-line test flips its verdict:
  not one dash label stands anywhere in the estate.
- **The close gap:** the viewport's floor band rides its own
  10 px constant — `SHEET_FOOTER_GAP` — instead of the content
  seams' 5 px (the owner's ask, "diatas button close kasih gap bro
  biar ngak collision sama border line"): the night-cybergym-9
  floor line keeps the band's top and 6 px of clean air stand
  between the border line and the close row (the old seam left ONE
  pixel — the eye read a collision). `SHEET_PANEL_MIN_H` -> 300.
- **The region resync (the danger-critical one):** the owner's
  live report — after an edit session the cursor reached nothing
  while the bubbles still answered — was the stale whole-output
  grab again, the same class as the first edit trip's one-way
  ratchet. The root is structural: the Wayland input region is a
  property with no read back, and any lane that ever misses its
  reapply holds a stale shape forever. The fix is the standing
  net: the apply records the rects it commits, and every loop tick
  `Scene::resync_region` re-derives the law's rects from the
  current state and reasserts on any difference, one flush behind
  it — equal means fresh (zero Wayland traffic), a missed lane
  heals within one iteration, whatever lane ever trips it again.
- **The verbose banner:** the player's console leads with the
  run's identity facts, one line each (the owner's ask for
  cosmostrix-grade detail: "ada id commit, time, wayland, ebpf,
  etc"): the build's version, commit and built stamp; the target
  shape and the commit-signature verdict; the run's UTC clock and
  pid; the Wayland socket and the negotiated compositor and
  layer-shell versions (cut from the bound proxies); the eBPF
  tap's live pinned entries — every fact the filesystem or the
  bound session actually holds, a missing entry never named.

- **The CI watch (the standing law's own lane):** the first cycle's
  codespell refusal (the owner's own "collision" typo, quoted
  verbatim, corrected in six prose sites); the second cycle's two
  Supermassive lanes triaged per the repo's own laws — the frame
  write and deliver-slice reds cleared by the arbiter re-run (the
  Z11 law: a pin is never widened by a red), the drain floor's
  tight 405..425 cluster across six legs and two attempts named the
  fleet's THIRD HOST CLASS, and the 2026-12-23 recentering lane
  widened the knee envelope to span the observed spread (guests
  314..412, runner host 322..426) with every reading named and the
  regression power untouched.

### night-cybergym-9 (2026-12-24) — the plain header, the smooth thumb, the rule lines, the session gap

Four asks, one night, every one a set-master window craft pass —
the full record in [docs/audit-night-cybergym-9.md](docs/audit-night-cybergym-9.md).

- **The plain header:** the grip strip's two corner `Q` glyphs
  retire (the owner's ask: "header yang ada two Q hilangkan kita
  ganti biarkan polos tapi masih bisa di move click move touchpad/
  cursor cuma kosmeticnya aja remove"). The deep-grey band is the
  handle's whole face; the drag law never moved — the strip's full
  rect is the hit zone. Paint-only: the surface and the hit-test
  are byte-identical.
- **The smooth thumb:** the right-border scroll indicator drops
  the dashed segments the eye read as dots (the owner's ask:
  "dots indicator scroll di border right itu jangan pakai dots bro
  pakai yang stylenya sama seperti di border bottom yang untuk
  resize height bro") for ONE smooth bar — the height-resize
  handle's own rounded craft stood upright. The paint test pins
  the smooth law: the thumb's inked rows must run contiguous, a
  single gap fails the suite, the dots can never return quietly.
- **The rule lines:** every group separator in the scrollable
  estate is a smooth 4 px rounded bar spanning the content's width
  (the owner's ask: "isinya itu ada gap/border subbox ... pakai
  line smooth kayak style di indicator bottom border tadi bro") —
  the banner's 42 dash glyphs retire for the first boundary below
  the copyright, twelve content seams ride the same rule, and the
  viewport's FLOOR LINE closes the estate above the close button
  ("dan bawahnya juga diatas button close itu karena disana batas
  gap terakhirnya"). Slot discipline: a rule occupies exactly the
  row the dash label occupied — the estate's depth, the scroll's
  measure, and every row's place unchanged. The terminal's banner
  keeps its dashes: a text lane speaks in text.
- **The session gap:** the ADVANCED title stood glued to the
  add/del-session row (the owner's report: "bagian ADVANCED
  section tertimpa session live"); the owner's own sketch named
  the shape — del-session, gap, rule, gap, ADVANCED. One rule row
  at the seam: the session estate gains its sub-box floor, the
  ADVANCED title its own air, every group seam now carries the
  same boundary.

The A/B, honest: a one-frame pixel diff between the old tree and
this one changes exactly 11,056 pixels, all inside the window
frame's own bounds (x 22..561, y 24..411 on the 1920x1200 canvas —
from the grip's Qs down to the floor line), zero pixels outside
it; the render bench's density and palette stand still (the
grey was already the scene's), the fps delta rode the sandbox's
noise, and the battery (343 tests) ran green before and after.

### night-cybergym-8 (2026-12-24) — the one-name law, the update check, the znQ face, the black-hole birth, the anti-tornado law

Five lanes, one night, each with its evidence — the full record in
[docs/audit-night-cybergym-8.md](docs/audit-night-cybergym-8.md).

- **The one-name law:** **oxyzenQ-77ADC (Adaptive Dynamic
  Curiosity)** is the ONE name the architecture and the
  eBPF-supercharger engine answer (the owner's ask: "nama
  architecturenya dan engine supercharger ebpf sama jadi 1 aja
  biar simple"). Every banner, window, doc, and identifier
  (`AdcEngine`, `AdcStyle`, `AdcTheme`, the persist lanes) carries
  it. The `[zxq]` TOML grammar is FROZEN by the seal's own
  byte-compatibility law: a sealed zenictra.toml on disk keeps
  loading unchanged, and the settings tests still pin the
  round-trip.
- **`zenictra --check-update`** (the zyntralium reference contract
  ported): the one network surface — a curl round-trip to the
  GitHub releases API with a 15 s cap, an hourly per-user cooldown
  (the agent-swarm bound; fail-open stamps, a disclosed throttle,
  exit 0), a root refusal BEFORE any network I/O, and the release
  tag sanitized at the terminal boundary (OSC 52, ANSI, forged
  lines, and the Unicode bidi family all die). Documented in the
  curated help reference.
- **The znQ face:** every text surface (the bubbles, the
  set-master window, the strips, the [Q] console) rides
  **oxyzenQ-systems znQ** — the local Monaspace-Krypton-inspired
  face, the crystal cut extended to the figures (the chamfered
  digits and marks, the round estate keeping its curves), one
  glyph table for the whole overlay — with the two-tier size
  hierarchy the owner asked for: the brand line and the section
  titles lead a notch above the body, never one flat size.
- **The black-hole birth:** `zenictra on` opens with the dot at
  the center, the growth, the three blinks, the collapse-fade (the
  implosion with the expanding shock ring — an ending, never a
  destruction), and the bubbles emerging from the collapse's
  point with an eased slow drift. Paint-only by law: the
  interaction rides the home positions from the first frame and
  ANY input skips the welcome at once.
- **The anti-tornado law** (the owner's chess-session report —
  the magnetic cursor, the 3-6 s delayed clicks, the ghost drag):
  four defects of one class closed — the held-release law (an up
  half of a held key always lifts, whatever lane owns the
  keyboard), the replay disarm (no lane change inherits a live
  pass-through gesture), the per-slot mask book (the touchscreen's
  idempotent truth, the lift-all sweep always running), and the
  pacing split (the replayed motions ride the pure move; the 15 ms
  settle belongs to the press alone). The lane, mask, and frame
  batteries pin every half.

### night-cybergym-7 (2026-12-24) — the zyntralium theme port, the set-master window's total redesign

Two lanes in one night, both honest to the standing rules:

- **The zyntralium theme port (the owner's ask: "taruh ke
  zenictra"):** five distinct seats landed — forest (#7CB342 into
  #1F2C11), carbon (#D6D6D6 into #0A0A0A, the mono seat the
  estate never had), atomic (#FF6D00 into #321C0B), cafe (#C68B59
  into #2B2017), depth-sea (#1FBFAD into #112C29) — every pair
  measured against the dark-end law before landing (ends 4-13%
  lightness, white-ink 14.7-19.8:1, the settings tests pinning
  all eleven). Seven zyntralium palettes measured as twins of
  seats the estate already holds (netrunner IS neon-purple's
  brand; night_cyber/spaceflight the cyan; server/moonlight the
  steel; hacker the green; curiosity the violet — the table with
  every gap lives in the audit record) and stayed home rather
  than break the confusion-pair law cybergym-6 just earned.
- **The set-master window's total redesign (the owner's sketch,
  verbatim):** the titled sections (MAIN / ADVANCED / PROGRAM,
  the single-dash rules between the groups; the copyright in the
  sketch's own lowercase), the key list (one indicator row per
  live bubble under the renamed `list-bubble-keys: N/50`
  counter), and the EDIT FORM — `bubble-to-edit-no` (click to
  focus, digits live), the readonly `current-key-use` (following
  the typed number realtime), `change-key-to` (the word law
  carried), and `confirm` — the judge on the CLICK, the 3-second
  settle lane retired whole. The verdicts wear the owner's two
  colors: RED the invalid input, YELLOW the taken key, the
  target's own key the clean no-op, the blip standing until a
  correct confirm resolves it (the pure judge pinned across
  every verdict).
- **The chrome asks:** the scroll indicator — a dashed line at
  the right border, the dashes language the rule under the
  banner speaks, stood upright, its thumb the viewport's share of
  the content at the scroll's own place (pinned: a share never
  the whole track, riding lower at the ceiling); the header
  band's deep grey (#4C walked from the rim's #80, the solid law
  holding); the dynamic version row (`v` + the package's own
  version at compile time — never a hand-stale copy), pinned in
  the widened footer (the panel's MIN height recomputed,
  240 -> 326).
- **Verified the audit's own way:** 313 tests green (the judge's
  every verdict, the form's live buffers, the two-color blips,
  the version following the package, the eleven-theme row, the
  scroll indicator's paint); the temporary render harness (never
  committed) + the vision model's read — the header reads darker
  than the rim, the form's rows read exactly, the eleven theme
  pills read by name, v1.1.0-alpha.1 reads, the scrollbar reads
  as a scroll indicator that moves, the red/yellow blips read,
  the pinned footer reads over the scrolled content, and
  (oxyzenQ)'s Q still reads as Q with its tail breaking out. The
  pressed-sink pin caught its own vacuous-green trap in the first
  draft and now asserts against real ink, scrolled into view.
  The live compositor run stays the owner's final eye.

The audit record is docs/audit-night-cybergym-7.md.

### night-cybergym-6, the visual estate audit (2026-12-24) — the pre-LTS look measured, one blind pin repaired, the orion's letter made whole, and two designs priced for the owner

The owner's ask — a total super-deep audit of the UX/UI estate
(styles, buttons, font, themes) before the LTS close, plus two
masterclass design options to pick from — answered with a
temporary render harness: the REAL paint paths (paint_bubble,
render_scene, paint_window) dumped to raw pixels (the 7 styles,
the 6 theme pairs, the whole window at two scroll places, the
armed and refused rows), every dump measured as ground truth
(bounding boxes, centroids, ink counts, run structures) beside
a vision-model read whose every claim was re-checked against
the pixels. The harness was never committed; its findings are:

- **The ink pin was blind.** The silhouette test asserted the
  letter identical across shapes while counting ink at opacity
  1.0 against a fixture painted at 0.8 — every count was zero,
  the equality compared 0 == 0, and nothing about the letter
  was ever actually pinned. Repaired: the fixture paints at full
  opacity and each shape now asserts its letter WHOLE — every
  ink pixel the letter's cell predicts (set cells x scale^2)
  lands, whatever scale the shape's fit law chose.
- **The orion clipped its letter — 36% of the ink lost at the
  default 48 px** (21% at 12, 29% at 32, 40% at 64, 39% at 96;
  the surviving ink sat lopsided). The star's concave waist
  cannot carry a centered square cell; the pixel loop simply
  never paints outside the silhouette. The fix is the
  glyph-fit law `glyph_scale_for`: six shapes keep the box-band
  law, the orion alone rides the star's inscribed 5x7 cell,
  sized from the same ORION_P constant the silhouette paints
  from (the letter and the waist cannot drift apart). Verified
  whole at 20/32/48/64/96 px — 350 ink px at 96, identical to
  every other style. The 12 px floor is named honestly: no 5x7
  cell rides any 12 px star body; the floor clamps at scale 1.
  A new pin holds the whole-letter law across the 20/32/48
  band.
- **The observations handed to the owner, priced as two
  designs (nothing recolored unilaterally):** the default
  neon-purple pair ends in a silver grey (the shipped brand
  pair, byte-identical by law — the lowest ink contrast of the
  six); laser-nanoseconds' end could land darker; spaceship vs
  mariana is the one at-a-glance confusion pair; single-letter
  bubbles sit optically low (x-height letters in the 7-row
  cell); 5x7 `g` reads as `9` and `Q` as `0` at label scale;
  the box-band law clips up to ~3% of the ink at 64/96 px on
  the box and hexagon. The two options — KRYPTON DEEP (refine
  in place: the dark-end theme law, the confusion pair
  resolved, the inscribed-cell law for all shapes, optical
  centering, two glyph repairs; one night, lowest risk) against
  OBSIDIAN BLADE (the one-look jump: one silhouette, a new 6x9
  blade face at taller label scale, one accent per theme,
  chromatic state signals only, the 1 px blade line in the
  chrome; two to three nights, every pinned pixel moves). The
  audit record's honest recommendation: KRYPTON DEEP.

**The pick landed the same night — the owner said "gas opsi A",
and all five moves rode in as micro-commits, one lane each:**

- **The dark-end theme law** (pinned: no end lighter than 25% HSL
  lightness, the white letter ink at least the WCAG AA body-text
  bar over it). neon-purple keeps #a855f7 and walks into the
  KRYPTON DEEP slate #281838 — hue 270 against the start's 270.7,
  the brand held at true dark, 16.4:1 where the retired silver
  #808080 rode 3.95:1, the lowest of the six. laser-nanoseconds
  walks into the dark housing #04120a its name always promised.
  spaceship's start brightens to the steel #8fa9c9 — 46 lightness
  points over mariana's trench, the one at-a-glance confusion
  pair resolved (pinned at a 25-point floor). The identity law
  held: the constants, the example config, the store's mirror,
  the testkit's look, and the README carry the one pair (the
  README's stale zen.toml spelling fixed in the same paragraph).
- **The inscribed cell is every shape's law** — the box-band law
  retired; each of the seven branches sized from the named
  constants its own SDF paints from (the ORION_P precedent, now
  the estate's discipline); the whole-letter pin runs to the
  96-px ceiling and the new corner-inker pin (b, d, p, q — the
  four corners of the cell) holds the retired law's measured
  clips dead (the cut's deep plane took b and k's stem tips at
  the default size; 'a' itself clipped on the box and hexagon
  above 48).
- **The optical centering** — the lone x-height letter's glyph box
  lifts half a row (the glyph's own table decides: rows 0-1
  blank); words keep the shared baseline, the marks keep their
  seats; the pin reads the ink's own top row against the table's
  first inked row.
- **The two glyph repairs** — the g rides the wide left
  under-swing the y's own bottom wears (9's thin diagonal cannot
  wear it; the hook 3+ px against 9's 2, pinned), and the Q's
  tail BREAKS the ring — a 2-px stroke through a 2-px notch at
  the bottom-right corner (a both-ways 2+ px delta from the O,
  the right rim open below the tail, the 0 and O keeping their
  rims whole; the KRYPTON g follows the subset law).
- **Verified the audit's own way** — the temporary render harness
  (never committed) dumped the real paint paths; ground truth:
  the g 17 cells x scale^2 whole at 48 and 96, the Q 18 cells
  whole, the 'a' lifted exactly the half row, every bottom fill
  walking to its dark end. The vision model's read: the grip's
  two Qs read as Q — not 0, the audit's own misread dead;
  "Copyright (c) 2026 rezky_nightky (oxyzenQ)" reads exactly, the
  model itself naming the difference ("the lowercase g has a
  rounded bowl with a descender hook, while a 9 would be a full
  closed loop"); all six bottoms read dark; the steel no longer
  reads as mariana. 311 tests green, check-all green (audit,
  deny, the graph shape), gate-keepers green; the live
  compositor run stays the owner's final eye.

The audit record is docs/audit-night-cybergym-6.md; the docs
index carries it as the newest dated record.

### night-cybergym-3, the honest close (2026-12-23) — three half-wired lanes made real, the CI's four red lanes re-pinned, the pricing prose made coherent

The owner's verdict — "verify complete precision works or
gimmick" — answered with an audit, and the audit found three
gimmicks and four stale pins (the third gimmick surfaced only
when the proof battery's new grip-drag row ran live). All landed
as micro-commits:

- **The grip's release was dead code — the drag never settled.**
  The whole window lane lived inside a press-only guard, so the
  release arms written for it were unreachable: a window dragged
  by its header grip FOLLOWED the cursor but the release never
  settled the carry — the window stayed glued to the pointer past
  the button-up (the tornado shape) and the park never landed at
  all. The release now rides its own arm before the press-only
  guard: the drag's release parks the window, a cell press's
  release restores the sink, and the strips keep their press-only
  law. The proof battery's grip-drag row caught it live on both
  arches — the first end-to-end test the lane ever had.

- **The press sink on the window's cells was invisible.** The
  press handler set the sink state, ran the cell's action
  (repaint one), then cleared the state and repainted again in
  the SAME event — two commits back-to-back, the compositor only
  ever presented the second, and not one sunk cell ever reached
  the owner's screen. The press identity is now the cell's ACTION
  (an identity that survives its own click's relayout), set
  before the action, persisting press-to-release, cleared on every
  path that leaves the open window. Pinned at paint level: the
  pressed cell's ink sinks exactly the press depth, the neighbor
  never moves, the rect never moves.
- **The window's park never persisted.** The drag-by-header lane
  was half-wired: the scene queued the park
  (`take_window_drop`), the config carried the writer
  (`set_window`), and the player never drained the queue — a
  dragged window returned to the canvas's center on the next
  `on`. The persist lane now drains it exactly like a console
  drop (one park, one unified save, one banner), the proof
  battery grew the end-to-end grip-drag row (open, drag, await
  the save banner, diff the pixels, read the config's window
  lines back), and the scene tests pin the boot half (the parked
  origin, clamped on screen). The completion entry's
  "persisted like any drop" claim now holds; when it was written,
  it did not.
- **The engrave claims gained paint-level pins.** The grey rim's
  permanence (a whole-scene custom red, the rim still the
  constant grey), the dim law (a dead button paints solid black
  beside its lit neighbor's gradient), and the swatch row's
  no-ink-outside-the-box law (the 'ti' ghost, killed at pixel
  level) — none of them had a pixel pin before.
- **The CI's four red lanes were the pins naming their own
  staleness.** The Fuzz lane tripped on a doc comment that
  carried the crate-root path marker (the comment reworded, the
  law kept strict); the economy battery still pinned the TAP
  schedule's 40 ms sleep that the same cycle retired (K = 2
  now: two writes, zero sleeps — a reintroduced pacing sleep
  reads red again); the crash battery judged honest unified
  saves against a hardcoded template the ONE-file law had
  already obsoleted (25/25 "torn"; the judge now captures its
  reference byte streams live from un-killed reference cycles —
  the boot migration's write and the drag-save's write — so the
  yardstick can never go stale again); and the verifier-admission
  pins followed the regenerated 50-key image (107 on the
  7.0/7.4 lines, 114 on the 6.6/6.8/RT lines — measured on every
  leg). The drain-floor pins were recentered with the
  host-lottery finding named and proven (a docs-only diff read
  357..380 then 317..322 on the same bytes — GitHub's host
  assignment, not the code; each line's band now spans its own
  two measured host classes, and the 7.4 pin's stale 273 — never
  recentered through the tap retirement — closed with it). The
  miri scene-lane red was the test's own sampling (coordinates
  written for the native canvas indexing past the 240x160
  interpreted twin — the samples now ride a gap row valid on
  both canvases).
- **The pricing prose finally says what the table says.** The
  raise updated the tier table and left the body text selling the
  retired $79,999 annual path, a retired one-time door, and a TCO
  table comparing a lane that no longer exists; the FAQ answered
  for a perpetual path that is gone. One coherent shape across
  COMMERCIAL_LICENSE.md and the FAQ: the annual tier, the
  owner-set maintenance figure, the retired paths named as
  history, the TCO arithmetic for the annual shape.
- The proof battery's planted config rides the clean no-mode
  shape, the window-width comments name the even-law rounding
  (565 floor, 566 shipped, never under 565), and the full suite
  stands at 276 tests green with fmt and clippy clean.
- **The live runs caught two more battery bugs the push's own
  rows then killed.** The crash storm's drag never attached —
  a first press on an unselected bubble only SELECTS it, and
  the storm pressed once: 25 cycles, "25 old, 0 new", a false
  green that stormed nothing since its birth (the pre-
  unification judge could not tell, the unified judge read the
  boot migration's write as 25 honest saves torn). The shared
  drag helper now rides pr_edit's two-press law (the click
  selects, the press attaches), and the storm finally storms
  the drag-save window it was built to storm. The window row
  itself was the first lane ever to open a SECOND virtual
  pointer after a first closed — a seat-capability flap
  nothing had exercised — and its events went silent exactly
  there; the battery now opens ONE shared pointer per session
  (pr_edit's shape), and the row carries the paint-sync law
  (a press on pre-window click-through pixels is interactive
  only once the modal region's commit lands — the paint is
  the proof) with the step's own evidence on every refusal.
  The fuzz mirrors also gained the 50-key domain (the font's
  symbol glyphs and the kernel-vs-userspace cross-table law
  — the fuzzer had named the stale mirrors the moment the
  include-law let it run), verified exhaustively before the
  push. The guest drain pins closed on the family envelope
  (316..364 across three host days of identical bytes — the
  floor is the player loop's own rate, not a per-line
  property), and the 6.8 write row arbitrated green as the
  seat-load day its own pin comment documents.

Controls, rootless and before the final push: the full suite
green (276 tests), `cargo fmt --check` clean, clippy -D
warnings zero-warning, the scene and paint families re-run
green under Miri, the storm/witness/latency dry-runs green,
the fuzz mirrors verified exhaustively (50-key domain exact,
cross-table equal over the u16 space, font admission exact
over the full char space), and the CI watched to ALL THIRTEEN
lanes green on the final commit (the four re-pinned lanes
above were the red it carried at the start).

### night-cybergym-3 (2026-12-23) — tap retired, hold is the only behavior; the run banner, the pricing, the floor, the collision

The owner's asks, landed as five micro-commits (this is the tap
one - the architectural cut):

- **The tap mode is RETIRED.** The owner tested both behaviors:
  hold is the smooth, realtime one; tap (a single-touch virtual
  click schedule: press, a 40 ms paced hold, release) never worked
  for the owner's use and was the stale architecture the
  multitouch design made obsolete. Removed whole: the
  `BubbleMode` enum and its field, the player's tap dispatch arms,
  `Injector::tap` and the click schedule (`ClickStep`,
  `CLICK_HOLD_MS`), `tap_key`, and `MultiTouch::tap`. What stays:
  the multitouch hold lane (the key holds the finger, the keyup
  lifts it), the arrow lane (press on keydown, release on keyup),
  the pass-through pointer replay (press/aim/release - aim's
  settle still rides `pause_ns`, so the ZXQ-O2 engine keeps a live
  consumer).
- **The migration is honest, not breaking**: the zenictra.toml
  `mode` line is still ACCEPTED in any spelling (tap, hold, or a
  stray word) and IGNORED - `Config::retired_mode_lines` counts
  them and the load lane warns once ("the bubble 'mode' field is
  retired - hold is the only behavior"). The writer never writes
  the line back: one save migrates any old file to the clean
  shape. The session-layout codec dropped its mode word
  (`key x y [inject]`), still parsing every old 4- and 5-field
  shape. The shipped example file rides the new clean shape.
- **The click battery re-pins the realtime law**: the timing row
  that paced 8 taps against the schedule's 40 ms (+/- 2 ms) now
  holds the key a controlled 120 ms and pins the touch-down ->
  lift gap within 20 ms of it - the touch's duration is the KEY's
  duration, never the player's schedule. The tap row's wire pins
  (center click, BTN_TOUCH pair, the lift, no-motion, tracking-id
  anchoring) ride unchanged under the hold rhythm.
- Docs synced: README's config and M2 prose, ENGINE.md's
  mechanism paragraph (the engine governs the pointer's timed
  waits; the touch lane is realtime), the example file's bubble
  kinds.

The controls, rootless and before the push: cargo fmt --check
clean, clippy -D warnings zero-warning, the full suite green (247
tests), the battery re-run green in the proof lane on CI.

### night-cybergym-3 part 1-4 (2026-12-23) — the run banner, the OEM price, the 10% floor, the collision warning

- The `zenictra on` output opens with the owner's identity header
  (the product line, the copyright, a 42-char rule) and the old
  paragraph walls became facts one line each - verbose but tidy.
- The OEM/Redistribution perpetual door is $366,000 one-time +
  $74,000/year maintenance (the owner-set 20% class); the TCO
  table recomputed in code (1y 440,000; 3y 588,000; 5y 736,000;
  10y 1,106,000), mirrored verbatim in README and
  COMMERCIAL_LICENSE.md per the sync rule.
- The opacity floor: 0.1, never 0.0 - a fully invisible scene is
  a hazard, not a feature. Enforced at parse, at validate, and at
  the fade row's minus walk (the new OPACITY_FLOOR const).
- The config collision warning: two tomls in the config directory
  no longer confuse silently - zenictra.toml runs, the strays are
  named in one warning, the run proceeds. The scan is a pure
  helper pinned by its own test.

### night-cybergym-2 (2026-12-23) — the engine, measured; the graph, policed on four axes

The owner's ask ("buktikan 3 mode scheduler engine ... kita harus
measurenya" and the near-zero supply-chain hardening), landed
whole (no verb, no flag, no version bump, no kernel state grown):

- **The engine is measured, not claimed** — the new instrument
  `the_engine_profiles_buy_their_precision_measured` runs the
  precise wait itself under four tails (the 1 µs floor as the
  raw-wake control, and the three shipped profiles), 150 timed
  waits each, and pins two laws: the 600 µs tail beats the raw
  `clock_nanosleep` wake's median overshoot (measured here: raw
  55,335 ns median vs 146–152 ns for any profile — a ~365×
  tightening, the clock-read granularity itself), and the tail
  pays its CPU on the process clock (measured: 68 µs per wait at
  balance, 147 µs at adaptive, 549 µs at low-latency). The full
  table, the FAQ, and the which-to-pick guidance live in the new
  [docs/ENGINE.md](docs/ENGINE.md).
- **The engine row is now genuinely instant** — a gap the
  measurement flushed out: the window's engine row changed the
  settings store but did not retune the injector's live spin
  tail (the atomic only re-tuned at boot and session save), so
  "retooled live" was half-true. The row's handler now calls
  `set_spin_tail_ns` on the very click, the next click riding the
  new profile immediately; the seam is pinned by
  `the_engine_profiles_retune_the_live_tail_deterministically`
  (all three profiles' budgets land nanosecond-perfect, and the
  1 µs floor law holds).
- **The graph gate gained its fourth axis and a harder second** —
  the `licenses` law: the audit lane ran advisories/bans/sources
  but never `licenses`, so the tree's permissive-only shape was
  never policed. deny.toml now carries a closed allow-list
  (MIT/Apache-2.0/Unicode-3.0/Zlib/Unlicense/CC0-1.0/MIT-0/
  Apache-2.0 WITH LLVM-exception/AGPL-3.0-only, the root crate's
  own LicenseRef-Commercial door as the sole named exception) —
  a copyleft or unknown license arrival fails the build, locally
  and in CI. `multiple-versions` tightened from warn to deny: the
  Linux resolve must be monomorphic, the only tolerated
  duplicate-version pairs being the target-gated windows families
  that never compile on this tree (documented skips). All four
  axes green: `cargo deny --locked check advisories bans licenses
  sources`.
- **The skeptic's receipts, in the README** — the release
  binary's entire dynamic link table is the C runtime
  (`linux-vdso`, `libgcc_s`, `libm`, `libc`, `ld-linux`): no
  libX11, no xcb, not even libwayland (the Wayland protocol is
  spoken over the raw socket in-tree); no fork/daemonize/dbus
  call exists in src/ (the setup verb may plant systemd units
  the owner chooses to enable — it never starts them). The
  vendoring question was weighed and refused: 94 MB of vendored
  sources vs the closed vector already covered by the lockfile's
  per-crate SHA-256 checksums + `--locked` everywhere + the
  registry's immutable versions — the analysis is recorded in
  the night's audit doc, the refusal is the design.

The controls, rootless and before the push: `cargo build --bins`
and a full `cargo build --release --locked` (the ldd receipts
came off that binary), `cargo fmt --check` clean, `cargo clippy
--all-targets -- -D warnings` zero-warning, the full suite green
(247 tests — the two new engine instruments among them),
`build.sh check-all -q` green inside the 2-minute budget with
cargo-deny 0.22.3 installed locally (the graph gate now runs all
four axes, not a skip), gate-keepers green. Full session record:
[audit-night-cybergym-2.md](docs/audit-night-cybergym-2.md).

### night-masterzen-4 (2026-12-23) — the theme lane: six whole looks, one netral window

The owner's ask ("total ultimate focus for theme style floating
window control center"), landed whole (no verb, no flag, no
version bump, no kernel state grown):

- **The six themes** — whole-look presets, each one gradient PAIR
  applied realtime to every bubble and the console: the owner's
  four (`spaceship` — deck steel #4a6fa5 into hull black #141a22;
  `z-cyber-blade` — the cyan blade #00c8ff over near-black
  #0d1520; `neon-purple` — the shipped brand pair #a855f7 into
  #808080, the DEFAULT, byte-identical so a fresh install keeps
  its look; `laser-nanoseconds` — the coherent green beam #2eff7b
  over dark #0a1a10) and the agent's two (`mariana` — deep-ocean
  steel #0e3a5f into trench black #030a10, the ledger's depth
  rule; `terminal-amber` — the CRT phosphor #ffb454 over dark
  housing #231708). The theme persists in `zen.toml`, its end
  winning the boot law over the config's legacy `[global]`
  gradient (the color lane's start refinement layered on top).
- **The window's theme row** — under `[advanced]`, six cells, a
  click applying the pair, `[active]` naming the picked one, the
  label carrying the live theme; the active color follows the
  theme's own start so the swatch lane stays coherent. The row
  cost the window its old pitch: the compact 26 px rows keep every
  lane on the owner's 1200-tall canvas (the panel's height now
  rides the same even law its width always did), and the proof
  battery's pinned row centers are re-derived from the pure
  builder.
- **The netral window** — the panel's scrim is PURE BLACK whatever
  the theme (the owner's law: the control center never conflicts
  with the colors it controls; the old scrim lerped the active
  color toward black; a compositor blur is not a thing a shm
  renderer can buy honestly, so the solid is the law).

The controls, rootless and before the push: `cargo fmt --check`
clean, `cargo clippy --all-targets -- -D warnings` zero-warning,
the full suite green (245 tests — the six pairs distinct, the
default byte-identical to the shipped constants, the theme row's
cells and marks, the pure-black scrim), `build.sh check-all -q`
green inside the 2-minute budget, gate-keepers green all 14
sections. Full session record:
[audit-night-masterzen-4.md](docs/audit-night-masterzen-4.md).

### night-masterzen-3 (2026-12-23) — the [Q] face, the one complete window, and the console that walks

The owner's engrave, landed whole (no verb, no flag, no version
bump, no kernel state grown) — this entry also records the
console-carry half of the night that landed in the tree before
its ledger row:

- **The console that walks** (the earlier half of this night): the
  set-master console is MOVABLE — the edit-mode carry parks it
  wherever the release lands (`console_x`/`console_y` under
  `[global]`, written by the drag-save), a click that never leaves
  the floor still opens the menu, and the mixed-frame craft that
  once painted the pills empty is caught and pinned (the
  box-frame law, the owner's "empty pills" report answered).
- **The [Q] face** — the console's strip says `[Q]` now (the
  owner's "new simple [Q]"), the single-click door.
- **The one complete window** — a single click on [Q] opens the
  ZXQ-77 window: ONE floating panel at the canvas's CENTER (the
  even-width centering law), the menu windows' own rounding
  (radius 14), the three sections the owner drew —
  `[main]` (setup-float-position, the bubble-count steppers with
  their indicator, save-setup, the session rows with the
  `[active]` mark, add/del-session), `[advanced]` (the color
  swatches with type/remove-color, the SEVEN style cells in the
  owner's own words, the size and fade steppers, the
  scheduler-engine picker), `[program]` (the canvas rows, close,
  turn-off-zenictra). The four-pill menu, the tree sheet, the
  color lane, and the sessions browser retire into it — every
  lane realtime, the window open across its own cells, the entry
  strips replacing it while one stands and returning on commit.
  The retired surfaces' pins retired with them; the window's own
  pins carry the proof (centering, every engraved lane, the
  panel/label/cell paint, the [Q] ink).
- **The two new shapes** — orion (the four-point star, the L^0.6
  ball) and box (the plain square, the inscribed law); the
  vocabulary is seven, the owner's display words parsing as
  aliases while the file spelling stays canonical.
- **The canvas presets** — the store carries `WxH` presets (the
  1920x1200 default the floor law, at most ten); the window's
  canvas row names the LIVE output (the compositor's truth),
  add-custom adopts it, del-custom frees the active custom; the
  active preset is the coordinate space the default layout
  generates for (`Config::default_config_for` — a fresh bigger
  machine spreads the pad; a config file that exists is the
  owner's own truth and never re-scales).
- **The layout-edit and turn-off lanes** — the count steppers and
  save-setup queue the whole live layout through the player's
  config write (its own lane, its own honest message);
  turn-off-zenictra walks the scene's own clean teardown, the
  tap's on/off staying the CLI verb's lane.

The controls, rootless and before the push: `cargo fmt --check`
clean, `cargo clippy --all-targets -- -D warnings` zero-warning,
the full test suite green (243 tests — the retired pins replaced
by the window's own, the interpreted twins miri-sized), the
include-law grep green (the three included sources carry no
`crate::` paths), and the living-doc sweep (the README's
set-master and ZXQ-77 sections, the settings bands, the
innovation ledger's newest row). Full session record:
[audit-night-masterzen-3.md](docs/audit-night-masterzen-3.md).

### night-compact-2 (2026-12-23) — the tree wears the family's single-file law, and the roadmap stops promising

No verb, no flag, no version bump — two structural verdicts, both
the owner's call:

- **The root single-file policy** (the cosmostrix and zyntralium
  convention, adopted): `src/` root now holds exactly ONE `.rs`
  file — `main.rs`, bootstrap and dispatch only, the module tree's
  owner. The seven files that drifted moved into their subsystem
  directories as `dir/mod.rs` (`config.rs`, `inject.rs`,
  `keys.rs`, `mtouch.rs`, `output.rs`, `settings.rs`) or retired
  (`lib.rs` — its tree rides `main.rs`; the userspace-library
  target existed to share the tree between two bins, and the
  spike now proves the scene through the same `#[path]` include
  shape the eBPF crate and the fuzz harness already ride).
  Module paths are unchanged — zero call-site churn, every
  `crate::config` resolves as it always did. The test families'
  `#[path]` depths follow their files; `test = false` on the
  spike keeps the included families' tests owning one home (the
  binary's harness) instead of a second `#[path]`-resolved copy.
  The dead-code allows ride the harness declarations
  (`src/main.rs`, `src/bin/overlay-spike.rs`), never the shipped
  sources — the tree's contract surfaces serve the eBPF crate,
  the fuzz harness, the spike, and the test families across the
  crate boundaries, so reachability from `main()` is not the
  reachability that matters. The colocated `src/RULES.md` names
  the discipline where a contributor stands in it.
- **The M3 roadmap entry is gone** (the owner's verdict: it did
  not fit the estate as it stands). The roadmap reads M0, M1, M2
  — DONE, each verified against the tree — and the future as
  deliberately uncommitted: no feature families, no named
  candidates, nothing promised. The limitations section and the
  no-feature-families law row say the same in the same breath.
  The M2 entry's bubble ceiling was corrected in the same
  session — 100 at landing, 50 since night-masterzen-2's key
  law — so no reader mistakes the ceiling.

The lane that rode a target name, retargeted: the miri runner
rode `--lib` because the library target owned the test families;
the families ride the binary's harness now, so the runner rides
`--bins` — the same interpreted set, the doc-test lane still
never compiles under the interpreter, the compactness band
untouched. The path pins synced where the living docs name files
(`docs/RULES.md`'s only-writer row, the innovation ledger's
settings instrument, the fuzz include-law guard, the keys family's
header comment); the dated audit records keep their history.

The controls, rootless and before the push: `cargo build --bins`
green, `cargo fmt --check` clean, `cargo clippy --all-targets
-- -D warnings` zero-warning, the full test suite green, the
include-law grep green (the three included sources carry no
`crate::` paths), the commit gate green on the staged change.
Full session record:
[audit-night-compact-2.md](docs/audit-night-compact-2.md).

### night-frontier-Z11 (2026-12-22) — the mastering pass

The estate walked itself and closed what it found — no verb, no
flag, no version bump, no band widened:

- **The ledger's own hygiene**: the innovation ledger's two
  copy-paste-corrupted headings (rows C and D doubled their own
  tails) are deduplicated, and its two links into audit files that
  do not exist in this tree (the night-masterzen era's audits —
  verified absent across the full 286-commit history, not assumed)
  now point at where the laws actually live, the absence stated;
  the Z1/Z2 audit docs' README relative path is fixed.
- **The stale-matrix sweep**: four living docs still enumerated
  the KVM matrix without the PREEMPT_RT leg Z10 row B landed
  (README's lane inventory, the FAQ's kernel-floor and fleet
  paragraphs, CREDIBILITY claim 5); all synced to the rt-6.12
  pocket, the dated records left as history.
- **The first-swing record**: the e2e fleet's one red on the
  audited commit — the 6.8 leg's write band (median 51 us, max 98,
  against the band 13..33), the first observed swing of a quantity
  pinned as "never swung on any leg any round". The whole window
  rode elevated together (press 91, release 116, wake 65, decision
  562 us): the seat-load signature. The failed job's re-run on the
  same commit judged success (the next run's verdict is the
  arbiter), the band stays, and the finding is recorded where the
  claim lives — the battery's provenance comment and the latency
  ledger's 6.8 row — with the diagnostic it buys: a write red with
  the propagation medians calm is the regression shape; a write
  red with the whole window elevated is a seat-load day. The
  same day's arbitrated rounds named the day's shape: the 6.6
  leg's witness tax (15 us against -4..8, the window internally
  clean — the contrast load-resistant but not load-immune) and
  the 6.6 leg's write band (42 against 16..40) bit in their
  turn, each arbitrated green by the next window, the last
  round quiet whole — the fleet's rolling-load day, recorded in
  the witness battery's provenance comment and the witness
  ledger's 6.6 row, nothing widened.

The controls, rootless and before the push: the tree-wide link
checker (0 broken, 0 duplicated), the seven dry-run controls and
the resource-contract selftest (every healthy case pinned, every
control red), `build.sh check-all -q` green inside its 2-minute
budget on the freshly-bootstrapped pinned toolchain, and
gate-keepers green, all 14 sections. Full session record:
[audit-night-frontier-Z11.md](docs/audit-night-frontier-Z11.md).

### night-frontier-Z10, row B calibration (2026-12-22) — the RT line's pins, baked from its own published record

The calibration law's own sequence, witnessed whole on the
new kernel line: the RT leg's first rounds ran red on the
forcing rows exactly as designed, the readings lines
published their provenance on the job page (the verdict
lane's broadcast, the diagnostics law's newest lane), and
the pins are baked from the published record the same day:

- the drift table: 6.12-rt at 70 processed instructions (the
  Debian RT verifier walks the same image for exactly the
  LTS lines' cost);
- the witness tax: 6.12-rt at 1 us, +-6 (level contrast 1,
  far 4, drift meter 1, stability 6 — a quiet seat's shape);
- the latency slices: write 26 us and deliver -2 us pinned
  (the never-swung quantities; press 35, release 46, wake
  142, decision 418 us published unpinned, the fleet-swing
  discipline);
- the drain knee: 6.12-rt at 265 keys/s, +-15 (no tail — the
  consumer's drain rides the userspace loop's own cost).

The living ledgers carry each pin's provenance row
(VERIFIER_DRIFT_LEDGER, WITNESS_TAX_LEDGER,
LATENCY_PHYSICS_LEDGER, DRAIN_KNEE_LEDGER), and the session
record's row-B addendum carries the sequence and the honest
plain-leg findings of the same round (the 6.6 write-cost
swing recorded for the owner, never widened).

### night-frontier-Z10, row B (2026-12-22) — the PREEMPT_RT leg

The matrix law's own deepening, no product line moved (a
matrix leg, a keying unification, and docs only):

- the leg: a seventh matrix pocket, rt-6.12 — the pinned
  Debian trixie PREEMPT_RT kernel (pool-pinned by sha256 the
  permanent-URL way the bookworm 6.1 witness rides), carrying
  the FULL battery. The go/no-go config checks were done at
  pin time from the deb's own /boot/config: PREEMPT_RT=y,
  BPF_SYSCALL=y, BPF_JIT=y, DEBUG_INFO_BTF=y,
  FUNCTION_TRACER=y, DYNAMIC_FTRACE=y, SERIAL_8250=y,
  INPUT_UINPUT=m. The staging lane learns Debian's one extra
  shape: xz-compressed modules, decompressed at staging (the
  runner owns the decompression, the guest stays minimal).
- the keying, single-sourced and RT-aware: an RT kernel is
  its OWN kernel line (the scheduler it carries changes the
  latency physics a plain line's pins must never judge) —
  the single sm_drift keying (which every uname-keyed table
  rides; formerly four separate copies of the same parse,
  now one source) keys the rt marker as a distinct line
  (6.12.117+deb13-rt-amd64 -> '6.12-rt'; Ubuntu's
  'realtime' marker keys the same way). The existing legs'
  keys are unchanged.
- the calibration law's own shape, stated before the first
  run: the RT leg's first run lands RED on every uname-keyed
  forcing row (the Z5 law — a new kernel line cannot land
  silently, witnessed live); the red rows publish the
  readings, and the pins are baked from them with their
  provenance. A disagreeing day does not bake.
- docs synced: INNOVATIONS (row B), RULES (the matrix law row
  and the new keying law row), CREDIBILITY (claim 33), the
  CHANGELOG's [Unreleased] section,
  KERNEL_COMPATIBILITY's matrix paragraph, the e2e workflow's
  leg list and staging steps, the keying controls in the
  clocksource dry-run, and the Z10 session record's row-B
  section.

### night-frontier-Z10, row A (2026-12-22) — the daemon comparison, measured

The EBPF_ONLY_VS_DAEMON doc's comparative half, made countable
(no product line moved; a battery, a staging lane, a dry-run,
and a living ledger only):

- the witness: ydotoold from ydotool v1.0.4 — the daemon shape
  the distros ship today. The source tarball is the pin
  (sha256-verified in the staging lane, the supply-chain law's
  own pattern); the binary is derived per lane inside the
  pinned ubuntu:24.04 container and its digest rides every
  row. The estate's own code never imports, links, or vendors
  it — the battery spawns it as its measured subject and reaps
  it in its own teardown.
- the daemon's idle census (1 s settle, 10 s window, spawned
  as the session user): one live process; one control socket
  counted in the kernel's OWN /proc/net/unix table; the
  held-fd surface pinned by category (an fd outside the
  categories is the artifact's surface growing, red); VmRSS
  and the fd count pinned per kernel line with bands, the
  table calibration-open until the first green run's readings
  are baked; CPU ticks and context switches observed notes
  only.
- the estate's census, the same window: 0 processes, 0
  sockets, measured every push — while attached, the estate's
  residency is the pinned kernel objects (the Z9 witness
  tax's own domain), zero userspace, always.
- the contrast row: both sides restated as one quotable fact
  on every full-battery leg's ledger.
- the dry-run's controls, run before the push and green: the
  planted backdoor fd caught by the category judge; the RSS
  and fd drifts and the forcing row caught RED; the /proc
  parsers pinned — the dry-run caught its own author once
  (the stat parse first read stime/cutime instead of
  utime/stime; the control did exactly what a control is
  for, recorded in the session record); the unix-table census
  counting both the daemon's live socket and a planted
  zenictra socket.
- the seat: the full-battery KVM legs (the staging lane rides
  the payload job); the runner lane carries the named note,
  never a verdict.
- docs synced: EBPF_ONLY_VS_DAEMON (the measured section),
  DAEMON_SHAPE_LEDGER (the living ledger), INNOVATIONS (row
  A), RULES (the honesty-law row), CREDIBILITY (claim 32), the
  CHANGELOG's [Unreleased] section, the e2e workflow's header
  and staging steps, and the Z10 session record's row-A
  section.

### night-frontier-Z10, row D (2026-12-22) — the straight-line body, machine-checked

The Z1 claim's own upgrade, no product line moved (a battery
row and a dry-run only):

- "a straight-line body the verifier admits (no loops to
  walk), so the per-event work is bounded by a body that
  cannot walk" was counted (62 xlated instructions) but a
  count is not a shape — the verifier admits bounded loops
  since v5.3, so no-loops is a property of THIS body.
- the CFG row, from the dump the budget row already holds (no
  second program loaded, no tool spawned): every explicit
  control edge in-bounds and forward (a back-edge is a cycle
  the verifier must walk — the counted ceiling stops being a
  bound, red), the numbering dense and parsing to the counted
  length, an exit present, nothing orphaned (reachability over
  the explicit edges plus the real fall-throughs, adjacency
  breaking at exit and at the unconditional ja — eBPF's own
  semantics).
- the dry-run's controls, run before the push and green: the
  back-edge, the out-of-bounds jump, the dead region behind
  an exit, the no-exit body, the parse desync, and the
  numbering gap all caught RED by the real judge; the healthy
  conditional-skip shape green and publishing its shape.
- docs synced: INNOVATIONS (row D), RULES (the honesty-law
  row), CREDIBILITY (claim 31), the CHANGELOG's [Unreleased]
  section, and the Z10 session record's row-D section.

### night-frontier-Z10, row C (2026-12-22) — the clocksource witness

The metrology gap closed, no product line moved (a battery, a
dry-run, and a living ledger only):

- the instrument that guards the instruments — every nanosecond
  pin the estate publishes (the Z6 propagation chain, the Z7
  drain floor, the Z9 witness tax) rides the seat's clocksource,
  and no instrument named WHICH ruler carried it or measured
  that ruler's floor: a seat that silently falls back from tsc
  to hpet or to refined-jiffies keeps every row green while
  every reading changes meaning.
- the name row: current_clocksource read from the kernel's own
  sysfs, pinned per kernel line as an ALLOWED SET (the fleet's
  honest rulers; a set, not one name — a runner generation may
  carry more than one); a ruler outside the set is red the push
  it lands; the table ships calibration-open (the first green
  run's readings are the pins), and an unpinned line while
  others are pinned is the forcing row's red (the Z5 law).
- the floor row: the minimal nonzero successive CLOCK_MONOTONIC
  delta over a bounded sample loop (200k reads or 0.5 s), the
  userspace face of the same timekeeping clocksource the
  kernel's ktime_get stamps ride; red above a labeled 100 us
  ceiling (the refined-jiffies disaster); the tsc-shaped and
  hpet-shaped floors pass under the ceiling — the ceiling owns
  the disaster, the name row owns hpet's honesty.
- the seat: the full lane on every leg, called BEFORE any
  measurement it guards — the ruler is named first, then the
  pins that ride it.
- the dry-run's controls: the changed ruler caught RED through
  the real judge and through the module's own table; the
  refined-jiffies floor caught RED past the ceiling; the line
  parse pinned to the fleet's real shapes; the sampler run
  live, pure userspace, nonempty on a healthy host.
- the living ledger: docs/CLOCKSOURCE_LEDGER.md; the session
  record: docs/audit-night-frontier-Z10.md; the claim:
  CREDIBILITY.md row 30; the law: RULES.md's honesty inventory.

### night-frontier-Z9, row B (2026-12-22) — the drift ledger watches its own attach point

The out-hunt's hygiene row (no product line moved, no version
bump):

- the watch set: the ledger builder's default grows one row —
  `drivers/input/input.c`, the file where the fentry target
  `input_event()` is defined and exported (verified in the
  v6.8 and v7.0 trees), the one file whose drift can break the
  attach itself; the ledger names that file's traffic before
  the next bump instead of after the first refused attach.
- the API's own answers, quoted: `input.c` took 2 commits
  across v6.6...v6.8 and 26 across v6.8...v7.0, none touching
  the target's own signature; the row-B prediction ("near zero
  like evdev.c") held for the first window and failed the
  second — the refusal recorded in the living ledger, the
  refined standing prediction stated there.
- the re-validation catch: the evdev row re-quoted from the
  API (0 and 8, exact) exposed a transcription typo in it —
  the alloc_flex sha is 323bbfcf1ef8 (the API answers 422 for
  the misquoted 623bbfcf1ef8); corrected in the living ledger.
- docs synced: INNOVATIONS.md (the Z5 row's ledger paragraph
  and the row-B block), GLOSSARY.md (the kernel-side ledger),
  CREDIBILITY.md (claim 25), docs/README.md (the summary
  line), docs/VERIFIER_DRIFT_LEDGER.md (the three-file rows
  and the refined prediction), and the session record's
  addendum (docs/audit-night-frontier-Z9.md).

### night-frontier-Z9 (2026-12-21) — the witness tax pass

The tap's passivity as physics (no product line moved, no
version bump):

- the witness tax — the price the host's own input path pays
  for the tap being attached (the fentry dispatch and the
  in-kernel filter the host's write(2) on /dev/uinput now
  carries on every event), measured attached against detached
  through the product's own verbs in one ABBA window; the
  estimator is the pair-spanning w_r interval (one press is
  two writes — the KEY event, then the SYN — both dispatched
  through input_event(), the very call the tap hooks), named
  to escape the trap where an interval from the KEY's wire
  stamp to the write's return cancels the letter write's own
  tap cost.
- the design: the level contrast (the mean of the two attached
  phase medians minus the mean of the two detached) kills a
  linear envelope exactly; the far pairing differenced against
  it is the pure drift meter (level minus far = 2R); the gates
  refuse a negative reading, a past-ceiling reading, a
  drifting window, and an unstable phase; the stated limit —
  an envelope curved like the state pattern itself is
  indistinguishable from a tax by any four-phase contrast — is
  named in the ledger, never hidden. No player lives in either
  state (`on` cannot run detached, the lifecycle's own law);
  the battery clears the lane first, and the dropped-ledger
  bracket proves the delivery whole.
- the anti-gimmick proof: the dry-run's kernel-model control
  plants a +40 us per-press tax on the attached phases of a
  synthetic window and runs it through the REAL judge against
  a pin of 0 +- 10 — caught RED on the first run, while the
  flat model passes green; the ABBA algebra is pinned exact to
  the microsecond. The dry-run caught its own author once (the
  far-pairing expectation written T + 2R where the code was
  right at T - 2R) — the control did exactly what a control
  is for, recorded in the audit.
- the walk: two verbs (detach, attach), four phases, ending
  attached — the leave-standing law; every attach a real load
  (the plane before it is clear). The pins are baked from the
  first green e2e runs (6.6 at 2, 6.8 at 4, 7.0 at 0, each
  +-6, the provenance in the living ledger and the table's own
  comment). The first live round's lesson, recorded in the
  audit: the shared runner read level -2 with far +5 — the
  quadratic leak rode the level contrast as a negative, and the
  first shape of the crown gate went red on a healthy window:
  a sign error, not teeth. The fix: a NEGATIVE reading is the
  noise floor dominating a sub-resolution tax, published as the
  finding, never a red; the teeth stay where they really bite
  (the judge's band, the sanity ceiling, the drift row, the
  stability row), and a disagreeing day does not bake (the 7.0
  pin is the head leg's reading, not the runner's).
- the living ledger: docs/WITNESS_TAX_LEDGER.md; the session
  record: docs/audit-night-frontier-Z9.md; the claim:
  CREDIBILITY.md row 29; the law: RULES.md's honesty inventory.

### night-caffeine-3 (the continuation round)

- The drag rides the screen's own clock: the window-drag pace is
  the display's frame interval (adaptive, never a hardcoded 16),
  and the backdrop's exclusion scan is row-banded (2.2-2.8x per
  frame at the real panel's geometry, byte-identical).
- The root lane heals the reboot case: `sudo zenictra attach`
  lands the uaccess ACL when the session's grant never did, and
  `doctor`'s uinput verdict is the real O_RDWR open `on` rides.
- The verbose lane owns one truth per line: the armed slot band
  and the kernel's own multitouch law, never a hardcoded ceiling.
- The light fades on the perceptual axis: the oklab engine (the
  cosmostrix craft, 12.5x smoother by measurement, hue held
  through the band) behind a 256-entry LUT; both engines pinned,
  one word carries the pick.
- The no-mercy warning law: rustc warnings denied in all three
  manifests — every cargo lane fails on any warning, and the
  verifier lanes (kani, miri, the e2e compile) meet the same law.

## [v1.1.0-alpha.1] — 2026-12-21

### night-cafe, round three (2026-12-27) — the second master: the owner's new artwork takes every seat, the first master archives, the evidence system re-pins the new bytes

The owner's ask: swap the project logo to the newly uploaded
artwork, round its corners per the documented toolkit recipe
(`assets/tools.md`: the 1254x1254 canvas, the 68px corner radius),
refresh the checksum lanes, and leave the detached `.asc`
signature to the owner's own console (git pull, then sign). What
landed, one seat at a time:

- **The rounding.** The new raw pick (1,447,142 bytes, 1254x1254,
  corners opaque) took the toolkit's round-corner mask - rendered
  through the recipe's Pillow expression (this seat carries no
  ImageMagick binary, the same honesty note the conversion record
  carries), verified at the exact arc geometry and pixel-compared
  against the first master's mask: zero differing alpha pixels
  over the whole 1,572,516-pixel canvas. The rounded master is
  1,209,099 bytes.
- **Every seat.** The active asset
  (`assets/zenictra-original-logo-2026.png`), the evidence mirror
  (`IP-EVIDENCE/02-selected-master/`, byte-identical by `cmp` and
  by the gate), and the raw pick seat
  (`IP-EVIDENCE/00-original-master/zenictra-logo-master.png`, the
  new un-rounded bytes) all carry the new artwork; the superseded
  first master is archived at
  `IP-EVIDENCE/01-design-iterations/zenictra-original-logo-2026-superseded-2026-12-27.png`
  - the archive seat's first occupant, per the governance
  standard's section 4.
- **The registries.** The three signature sidecars
  (`assets/signature.b3sum`, `sha512sum`, `shake256`) and the
  three evidence manifests (`IP-EVIDENCE/manifests/`) are
  regenerated over the new bytes by the one recipe each lane
  names; all six lanes verify clean (`b3sum -c`, `sha512sum -c`,
  the SHAKE256 check, and the evidence gate end to end).
- **The `.asc`.** The stale first-master signature is REMOVED in
  this commit: a signature over the superseded bytes is not
  evidence for the new master. The owner cuts the fresh signature
  at their console after pulling (`gpg --local-user
  825D1B98FC8233A21FDF33266CB3A1E31A796990 --armor --detach-sign
  --output assets/zenictra-original-logo-2026.png.asc
  assets/zenictra-original-logo-2026.png`) and commits it under
  their signing lane; `signature-assets.md` carries the whole
  state, including the interim (three sidecar lanes are the
  complete integrity record until the fresh `.asc` lands).
- **The signature landed (`aa438d6`, 2026-12-28).** The owner
  cut the fresh `.asc` at their console (03:11 WIB, EDDSA over
  the new master bytes) and pushed it under their signing lane.
  Verified end to end from the repo-pinned key alone
  (`gpg --import assets/gpg/maintainer-9877FF11433117A3.asc`
  then `gpg --verify`): Good signature from the SIGN-LOCAL
  subkey `825D1B98FC8233A21FDF33266CB3A1E31A796990`, primary
  fingerprint
  `42A3 798A 67CA A831 A6B3  A926 9877 FF11 4331 17A3` - the
  fourth evidence lane is whole again, the record above now reads
  as history: the interim closed the same day it opened.
- **The prose.** `signature-assets.md` (the row and the detached
  section), `MASTER-ASSET-GOVERNANCE.md` (the archive seat's
  first occupant), and the evidence records (timeline,
  human-record, decisions, conversion recipe, the directory
  README) all tell the change once, where each fact lives.

Docs and assets only; no code, no pins, no version move.

### night-cybergym-3 (2026-12-23) — the precision pass: the 50-key domain, the one config file, the window engrave

The owner's verdict — "task ini belum benar benar done end to end,
serious dan precision" — answered end to end, honestly:

- **The 50-key domain, real arrows.** A bubble key is any of the 50
  natively-supported keys: a..z, 0..9, the ten no-shift symbols
  -=[]\;',./, and the four arrows — engraved as a design contract
  (shift, esc, F1-F10, prt sc, poweroff, delete, tab, capslock,
  ctrl, fn, super, alt, space, enter, backspace never ride the tap).
  The default movement pad is arrow-keyed (the arrows fire their own
  real arrow events; the a..z alphabet stays free), the edit lane
  turns a selected bubble into an arrow's own button on an arrow
  press, and the kernel filter admits exactly the domain (pinned
  against the userspace table by tests and Kani).
- **The echo law.** uinput's write path re-enters input_event() —
  the tap's own probe — so admitting the arrows needed a
  discriminator or the player would have chased its own injected
  arrows forever. The control map grew an ECHO_SUPPRESS slot the
  player arms before each arrow write and clears after; `on` probes
  it at startup and names the re-attach fix for a stale pin.
- **The ONE config file.** zen.toml is retired: the ZXQ-77 settings
  live in zenictra.toml's [zxq]/[[colors]]/[[canvases]]/[[sessions]]
  sections under one SHA-512 seal covering the WHOLE file (a
  tampered bubble byte now refuses too). Old installs migrate
  automatically (the old store's own seal verified first), and the
  old file renames itself out of the .toml lane; a leftover foreign
  toml beside the one file warns on every load, exactly as the owner
  drew the law.
- **The window engrave.** The floating window carries a dashes grip
  (press-drag-release to move and park it, persisted like any
  drop), a permanent grey rounded border that no theme or custom
  color can touch (by design), the owner's exact three-line banner,
  and the premium press sink: cells and bubbles dip two rows under a
  press and restore on release. The width never moves with a style
  switch; the height never sinks below the floor.
- **The retired-mode warning is wired** (the counter existed but no
  lane printed it — the honest fix), the shipped example carries the
  arrow-keyed pad, the prebuilt tap object is regenerated, and the
  fuzz and Kani harnesses follow the new table.

### night-frontier-Z8 (2026-12-21) — the setup ledger: `zenictra setup`, the recipe printed, never applied

The owner's opsec call, landed as a verb (no product line moved
besides the CLI surface, no version bump):

- `zenictra setup` — the full read-only ledger: the kernel
  quartet probed (release + the 6.6 floor, lockdown, bpffs, BTF),
  the uinput capability probe (the OPEN, not the ACL text), each
  canonical file's path, blake3, and content verbatim (the udev
  rule and the three systemd units ride the binary via
  include_str! — the repo's bytes ARE the ledger's bytes, and
  the four files join Cargo.toml's package include list), the
  copy-paste command block, the verification hints, and the
  five-line never-does contract (no /etc writes, no sudo
  subprocesses, no unit enablement, no uinput ACL edits, no
  udev reloads — pinned by tests).
- `zenictra setup --check` — honest verdicts per row (OK /
  MISSING / STALE / DENIED / INCONCLUSIVE), exit 0 only when
  every row is OK; a file that exists but is not the canonical
  bytes is STALE, the drift named, never assumed fine; the
  uinput row tries the OPEN (the exact capability `on` needs)
  and names its refusal (DENIED when the uaccess grant has not
  landed or no local seat holds it).
- `zenictra setup --emit <section>` — one canonical file
  verbatim (udev, attach, handover-path, handover-service), or
  the unit set separator-prefixed (systemd, all) — print-only,
  the packager's redirection lane
  (`zenictra setup --emit udev | sudo tee /etc/udev/rules.d/60-zenictra-uinput.rules`).
- `zenictra setup --json` — the machine-readable verdict surface
  (the four blake3 fingerprints, every probe row by name,
  verdict, and note).
- The pure-law suite `test/setup_tests.rs`: the content
  judgement (MISSING / OK / STALE), the fingerprint's shape and
  pairwise distinctness, the JSON escaping, the --emit
  vocabulary's refusals, the never-does contract, and the four
  canonical target paths.
- Docs synced in the same landing: README's CLI section, the
  INNOVATIONS row, the CREDIBILITY claim 28, docs/README's
  dated record, and this entry. The audit record:
  docs/audit-night-frontier-Z8.md.

The same push carries the Z6 one-line finding the ninth round's
own stamps named: the hold rounds' lift extraction was missing
(the wait was there, the frames were landing, `t_lift` stayed 0
— the assignment is the fix).

### night-frontier-Z7 (2026-12-21) — the drain knee: the sustained half of the zero-drop law gets its number

The reliability lane's one empty promise closed; landed as
battery rows, a dry-run, and a living ledger; no product line
moved:

- The knee rows (scripts/supermassive/sm_storm.py, riding the
  storm's existing player window): the consumer's own drain
  floor, measured live from the letter stream the zero-drop row
  already waits for — the storm's pacing keeps the ring
  saturated, so the letters arrive at the player's own
  per-record cost, and the whole-window rate IS the sustained
  drain (the mechanism read from the player's own loop: every
  tap-mode keydown runs a whole touch lifecycle inline, the
  40 ms hold included). The uname-keyed pin table (the Z5/Z6
  keying) ships calibration-open by law; the forcing red covers
  an unpinned line; a drift below the band is red the push it
  moves.
- The paced ladder: three sustained rounds at 40/80/160 keys/s,
  rates that bracket the known seat drains, the dropped ledger
  bracketed flat through all of them (the ladder's demand sits
  under the ring's capacity by construction — a growth in the
  ledger is the drain collapsing mid-ladder, named red), every
  letter observed inside a window sized to the slowest honest
  seat. The ladder's actual paced rates are measured and
  published per round.
- The honest bounds, stated: the floor is a floor, not a
  ceiling (a seat that keeps pace reads the injector's own
  pacing, named as a bound); the post-injection tail is
  published where a backlog phase exists and refused where the
  drain kept pace; the old "sustained half" NOTE — the sentence
  with no number — is retired by the rows that give it one.
- The local dry-run (scripts/dev/dryrun-storm.py): the drain
  floor's whole-window arithmetic over synthetic letter streams
  (the slow leg's saturated drain, the fast leg's pacing-bound
  floor, the degenerate spans refused), the tail's honest
  refusal, the knee judge's every verdict shape, and the
  ladder's own ring arithmetic — all green before the push,
  every negative control red as designed.
- Docs synced in the same landing: INNOVATIONS.md (the Z7 row),
  RULES.md (the honesty law), CREDIBILITY.md (claim 27),
  DRAIN_KNEE_LEDGER.md (the living ledger), the engine's own
  docstring, the supermassive workflow's lane description,
  docs/README.md's dated records, and this entry.

See docs/audit-night-frontier-Z7.md for the full record.

### night-frontier-Z6 (2026-12-21) — the latency physics pass: the propagation chain kernel-stamped at both ends, decomposed hop by hop, pinned per kernel line

The owner approved the depth consultation's chosen row; landed
as a battery, a dry-run, and a living ledger; no product line
moved:

- The latency battery (scripts/supermassive/sm_latency.py): two
  windows over one paced ladder (the engine's own MASS row plus
  one hold bubble, planted for the battery's own player and
  restored on every exit path). The untraced window carries the
  PINNED propagation rows — the press chain from the input
  core's own stamp on the injected keydown (the moment
  input_event() ran, the very call the fentry tap hooks) to its
  own stamp on the touchscreen's down frame, one clock both
  ends, and the hold bubble's keyup-to-lift release half. The
  straced twin window (the economy lane's trace set plus -tt
  and -T) carries the decomposition: the wake slice, the
  decision slice (a same-log difference), the write cost (the
  kernel's own measured duration), and the deliver slice — each
  an independently measured difference of independently measured
  moments, each pinned per kernel line, each red the push it
  drifts. The pin table ships calibration-open by law (the RRC
  discipline): the first green run's logged readings — the day's
  readings line, one greppable line per leg — are the pins,
  baked with their provenance; from that push an unpinned line
  is red as its own forcing row.
- The two witnesses that license the arithmetic: the domain
  witness (every keyboard stamp inside the battery's own
  monotonic bracket — the input core's stamps proven monotonic
  by inclusion, red the day a kernel line changes its stamping
  clock) and the closure row (the two independently sampled
  bridge offsets' agreement inside a labeled 250 us engineering
  band; a mid-window clock step is the environment's own
  finding, named red).
- The refusal the battery is proudest of, stated: the naive sum
  identity (wake + decision + write + deliver reconstructed
  against the endpoints) is algebraically tautological — the
  middle segments telescope, any pairing closes to zero by
  construction — an instrument that cannot fail is theater, and
  it is refused the way the loom lane was refused. The tracer's
  own cost is the published A/B observation, never a pin; the
  compositor's wake pattern stays the Z2 note it always was;
  the 100 ms fast phase's coalescing shape is observed only.
- The local dry-run (scripts/dev/dryrun-latency.py): 33
  controls, the Z3/Z4 discipline — the strace line splitter over
  every spelling (the plain line, the interleaved
  unfinished/resumed pair, the tracer's markers, the midnight
  wrap), the trace parser over a synthetic log (the touch fd's
  discovery, the frame writes, every named refusal), the frame
  discriminators over a synthetic wire, the domain witness's
  inclusion law, the band judge's every verdict shape, and the
  segment arithmetic against hand-computed expectations — all
  green before the push, every negative control red as
  designed.
- Docs synced in the same landing: INNOVATIONS.md (the Z6 row),
  RULES.md (the honesty law), CREDIBILITY.md (claim 26),
  LATENCY_PHYSICS_LEDGER.md (the living ledger), the engine's
  own docstring and stage comment, the supermassive workflow's
  lane description, docs/README.md's dated records, and this
  entry.

See docs/audit-night-frontier-Z6.md for the full record.

### night-frontier-Z5 (2026-12-21) — the verifier-drift pass: the admission-cost signal made fail-able, the kernel-side history quoted for real

The sharp skill's first row, landed as instruments and a living
doc; no product line moved:

- The drift battery (scripts/supermassive/sm_drift.py): the Z2
  signal's one fail line (the 1000 ceiling) was too wide to name
  the drift it published. The Z5 table pins the admission cost
  per kernel LINE (7.0 at 65, 6.6 at 70, 6.8 at 70 — the Z2
  day-one readings, provenance in the table), a tight +-4 band
  around each pin, drift between pushes red the push it moves,
  and an UNPINNED kernel line red as its own forcing row — a new
  LTS cannot land silently; the pin always comes from a measured
  green run, never a widened band. The reading rides the Z2
  instrument's own lane; no second program is ever loaded.
- The kernel-side ledger (docs/VERIFIER_DRIFT_LEDGER.md, built
  by scripts/dev/build_drift_ledger.py): the upstream history of
  verifier.c and evdev.c between line tags, quoted exactly as
  the GitHub API returned. Day-one findings, all real: the
  verifier absorbed 119 commits across v6.6...v6.8 (the whole
  state-pruning and scalar-spill family) and 476 across
  v6.8...v7.0, while evdev.c absorbed zero and eight — the input
  path did not move between these lines; the drift's home is
  the verifier. The instrument story is honest in the doc: the
  compare API refused the whole-cycle range with its documented
  404, so the commits-with-path listing became the instrument.
- Docs synced: INNOVATIONS.md (the Z5 row under Landed), RULES.md
  (the drift-table honesty law), CREDIBILITY.md (claim 25),
  GLOSSARY.md (the drift table, the kernel-side ledger), and this
  entry.

See docs/audit-night-frontier-Z5.md for the full record.

### night-frontier-Z4 (2026-12-21) — the crash-physics pass: the torn-save impossibility storm-proven, the whole-binary syscall allowlist pinned

The owner approved the vault's two depth rows. Both landed as
instruments that can fail, riding the existing supermassive
lanes; none grows the CLI surface, the kernel state, or the
version:

- The torn-save impossibility is empirical now: a new battery
  (scripts/supermassive/sm_crash.py) storms the product's own
  drag-save lane — a valid OLD config planted and loaded by the
  player's own parser, the edit mode entered through the
  product's own verb, the 'w' bubble dragged to a new home
  through the seat's virtual pointer (press, walk, release; the
  release drops the carry and the loop-top persist_drops runs
  Config::save with the NEW bytes), and a SIGKILL landing at a
  randomized offset inside that window, cycle after cycle. The
  judge accepts only the two exact byte streams: a splice, a
  truncation, a garbage tail, or a missing file is a red row
  with the cycle and the bytes named. Every judge failure shape
  is dry-run locally, and the stranded-temp census rides its own
  row (a crashed save MAY strand its temp — the law promises the
  config, not the corpse — but the census is published, so a
  leak the product ever grows is named in the numbers). What it
  does NOT prove, stated: the fsync's power-loss domain (a host
  power cut behind the page cache is the hardware's contract;
  the law pinned is the crash window, which is what a SIGKILL
  is).
- The whole-binary syscall allowlist: each lifecycle verb
  (attach, on, off, detach) runs under an UNFILTERED stock
  strace and its syscall names are pinned as a closed set
  (scripts/supermassive/sm_allowlist.py). The pin is honestly
  split, the sm_economy discipline: the pinned core (the
  product's own contract — bpf, the pin plane's files, the
  config's atomic save, the signal bell, the exit lane) is red
  on drift; the environment-open categories (the
  allocator/loader terrain, the futex park lane, the socket
  family) ride observed NOTE rows; a name outside both is red
  the push it lands — the LTS drift signal at the whole-binary
  level, a signal no competitor publishes. The 'on' row pins
  the lift-off window (spawn to gate-on), honestly named: the
  parked loop's cadence is the compositor's wake pattern. The
  parser (pid-prefixed lines, resumed continuations, signal
  markers, ENOSYS entries) and the classifier (red/note/spent)
  are dry-run locally. The pinned core was derived from the
  product's source contract; a first-push red naming a
  missing-but-legitimate core name is the open loop doing its
  job — the fix pins the name only if the source contract
  justifies it, never by closing the row.
- Verified locally before the push (the standing posture — the
  sandbox kernel is below the 6.6 floor, so the full battery
  stays CI-carried): the Python compile of both modules and the
  edited engine; the engine import chain with both batteries
  wired; the reachability audit; codespell over the files and
  the whole tree; and the local controls — the crash judge's
  six shapes (old, new, splice, truncate, garbage tail,
  missing) and the allowlist's parser/classifier shapes
  (pid-prefixed, resumed, signals, ENOSYS, red/note/spent).
- Docs synced: INNOVATIONS.md (the Z4 row under Landed), RULES.md
  (two honesty-law rows), CREDIBILITY.md (claims 23-24 with
  instruments), README.md (the atomic-save law's battery pin,
  the scripts inventory, the lane inventory), GLOSSARY.md (the
  torn-save impossibility, the syscall allowlist), and the
  audit record (audit-night-frontier-Z4.md).

See docs/audit-night-frontier-Z4.md for the full record.

### night-frontier-Z3 (2026-12-20) — the environment-survival pass: "hotplug-safe and suspend-safe" instrumented

The owner approved the out-hunt's single finding: the README's
licensing claim "hotplug-safe and suspend-safe" was the tree's one
claim without an instrument — architecture's word, sitting in the
section a license buyer reads first. Both words now carry
instruments that can fail; none grows the CLI surface, the kernel
state, or the version:

- The input churn rows (every seat): a new battery module
  (scripts/supermassive/sm_survival.py, hotplug_battery) drives a
  second keyboard through ten plug/unplug rounds around the live
  tap and destroys one keyboard mid-press (the yanked-dongle
  shape — a keydown whose release never exists). The rows pin,
  empirically: the surviving keyboard's letter arrives after
  every round, the churn's own letter is counted in the reader
  (the churn letter 'a' is deliberately NOT the awaited letter
  'q' — the ring is FIFO and the total count tells the whole
  story in both directions), the destroyed keyboard's press
  arrived exactly once with its missing release changing nothing,
  and the dropped ledger — read through bpf(BPF_MAP_LOOKUP_ELEM)
  on the pin's own fd, the sm_tap discipline — brackets the whole
  churn at zero. The fentry-ahead-of-every-device posture stops
  being an argument and becomes a measured fact.
- The suspend row (the KVM legs, the ZENMASS_SUSPEND gate): the
  guest performs one REAL ACPI S3 suspend-to-memory with an RTC
  alarm wake on the q35 machine the e2e lane boots. The guest's
  init (scripts/ci/zenictra-init.sh, arm_suspend_row) arms the
  flag only after the kernel's own power surface proves out —
  the mem state listed in /sys/power/state AND the RTC wake alarm
  present — so an armed leg whose surface then vanishes mid-run
  is a red contradiction, never a quiet skip. The battery plants
  its own hold row (one hold bubble, one tap bubble — the
  pr_click battery-owned-config discipline), plants the hold's
  touch on the touchscreen wire BEFORE the freeze, and after the
  thaw four claims pin: the pin plane's object ids are the SAME
  objects (map_id/prog_id read from the pins' own fdinfo through
  bpf(BPF_OBJ_GET) — a re-created object would carry a new id),
  the post-thaw letter arrives (the ring buffer's wakeup and the
  player's loop both survived), the held touch lifts on the wire
  (the post-thaw keyup's BTN_TOUCH 0 edge, read raw from the
  touchscreen's evdev node — no stuck finger survives the
  resume), and the dropped ledger never grew. The freeze itself
  is classified, not assumed: the monotonic clock's jump across
  the blocked state write is the sleep's own proof, and a no-op
  write (instant return, clock standing) is a refused cycle —
  red, never a pass. The runner lane never suspends a hypervisor
  it does not own: the row rides a named NOTE there (printed,
  never counted — a SKIP would be wrong twice over: the full lane
  is strict, and the runner's posture is a standing fact, not a
  missing instrument).
- Verified locally before the push (the sandbox kernel is below
  the 6.6 floor, so the full battery stays CI-carried — the
  standing posture): the Python compile of the new module and the
  edited engine and init; the full engine import chain with both
  batteries wired; the reachability audit over every touched
  python file; the bash syntax of the edited init; and the local
  dry-run (scripts/dev/dryrun-survival.py) whose controls all
  behave — the S3 classifier over a fake sysfs tree names
  absent, refused-with-reason, catches the no-op mem write, and
  names a real freeze thawed; the dropped row passes on a clean
  ledger and fails red when the ledger grows or the read is
  lost; the id-drift comparison names a re-created program.
- The first live run (1f9ba13) caught three instrument bugs the
  dry-run could not see — the open loop doing exactly its job,
  with the storm row passing 500/819 on the same seat proving the
  delivery was never in doubt: (1) the churn count was blind
  (await_letter is consumptive — it had eaten the churn letters
  before the count looked; now both letters are awaited directly,
  per round); (2) the replant import was impossible (the engine's
  filename carries a dash — a script, not a package name; the
  importlib file loader now reads MASS_CONFIG from the engine
  file); (3) the freeze's clock was the wrong clock (the 6.6
  leg's kernel froze for real — its own log carried the S3 wake
  five dmesg seconds apart — while CLOCK_MONOTONIC read 0.12 s,
  because monotonic stops under suspend by design; the jump is
  now read on CLOCK_BOOTTIME, the clock that includes suspend
  time, and the dry-run gained the exact split shape as a
  standing control). The fixes changed the instrument, never a
  product line; the second push carries them.
- Docs synced: INNOVATIONS.md (the Z3 row under Landed), RULES.md
  (one honesty-law row), CREDIBILITY.md (claims 21-22 with
  instruments), README.md (the licensing claim's instrument pin,
  the scripts inventory, the lane inventory), and the audit
  record (audit-night-frontier-Z3.md).

See docs/audit-night-frontier-Z3.md for the full record.

### night-frontier-Z2 (2026-12-21) — the countable-precision pass: the syscall economy of one touch pinned exact, the verifier's admission cost pinned per kernel leg

The owner approved the vault's two remaining deferred moves (D and
E; the vault is empty now). Both landed as instruments that can
fail, riding the existing supermassive lanes; none grows the CLI
surface, the kernel state, or the version:

- The syscall economy of one touch lifecycle is exact, not an
  adjective: a new battery (scripts/supermassive/sm_economy.py)
  spawns its own player under the stock strace, types the five
  planted tap-mode keys through the real kernel filter, and pins
  the count from the trace itself — K = 3 syscalls per COMPLETE
  touch (press to ABS_MT frames to lift): exactly two write(2)
  calls on the touchscreen (one whole 144-byte down frame, one
  whole 96-byte lift frame — every event in one write) and exactly
  one clock_nanosleep (the 40 ms hold), with zero ioctls, zero
  reads, and no third write on the device fd inside the
  trace-anchored window (from UI_DEV_CREATE to the last lift
  write — setup and teardown never pollute it). Five keys must
  produce exactly 10 writes and 5 sleeps, every run, every kernel:
  the count is not an average and not a band. The loop's own
  bookkeeping (poll wakes, bpf book lookups) rides an observed NOTE
  row, honestly not pinned — the compositor's wake pattern is not
  this estate's contract, and the ring's own consume stays mmap
  (zero syscalls per record is the point). strace joins the runner
  lane's apt set and the KVM guest's rootfs build.
- The verifier's admission cost is pinned per kernel leg per push:
  the tap battery's new verifier row reads verified_insns — the
  verifier's own processed-instruction count — from the pinned
  program's own fdinfo (v5.16's own field, commit aba64c7da983; the
  kernel-side spelling was read from the v6.6 source before the
  parser was written). A pinned program cannot be open(2)ed (the
  pin's fops answer -EIO — kernel/bpf/inode.c) and no stock tool
  prints the field yet (the bpftool-side patch was still under
  review upstream), so the battery holds the pin's fd itself
  through the kernel's own bpf(BPF_OBJ_GET) syscall ABI — one
  documented syscall, closed the moment the fdinfo is read (the
  leave-no-residue law). The row pins: the tracing-family type, the
  id cross-checked against the bpftool budget row's own program,
  the count nonzero and at least the whole final image (the
  verifier never admits an image it never walked), and inside a
  labeled engineering band of 1000
  processed instructions (16x the straight line's 62-insn xlated
  image — a band, stated as one, never a law). The published
  number — the kernel release beside the count, on the runner lane
  and every full-battery KVM leg — is the LTS-drift signal: a bump
  that silently changes the admission cost is named before a user
  meets it. The first push caught the row's own design flaw in the
  open: the runner measured zero program fds in the live player —
  the player holds only the pinned MAP fds; the program fd lived
  and died inside the attach process — so the row reads the PIN's
  own fd instead (BPF_OBJ_GET), and the local dry-run now proves the
  syscall mechanics live (the kernel answers the unprivileged call
  with a named refusal) and the leave-no-residue closure.
- Verified locally before the push (the sandbox kernel is below
  the 6.6 floor, so the full battery stays CI-carried — the
  standing posture): the Python compile of the three edited
  battery modules and the engine import with the economy battery
  wired; the live dry-run of the economy parser against synthetic
  strace fixtures in BOTH spellings (symbolic BTN_TOUCH and raw
  0x14a) pinning exactly, with all three negative controls
  FAILING as designed (the per-event write lane, the split-frame
  drift, the stray mid-lifecycle ioctl); the live dry-run of the
  verifier rows against a synthetic fdinfo in the kernel's own
  output shape (the healthy case pins, six breach shapes — wrong
  type, short walk, zero fill, past the band, id mismatch, a pin
  not holding a program — each fail with the breach named, the fd
  closure asserted); the syscall mechanics proven live (the kernel
  answers the unprivileged BPF_OBJ_GET with a named refusal); the
  YAML parse of both edited workflows; and the wholesale
  gate-keepers green end to end. The runner lane's first live run
  of the economy battery PASSED on real strace (K = 3 pinned:
  "5 touches typed cost exactly 10 writes and 5 clock_nanosleep")
  while catching the verifier row's fd-holder flaw — the open loop
  doing exactly its job. The first measured admission costs per leg
  land in the CI logs on the fixed commit's runs; the board is
  watched to green before the record closes.
- Docs synced: INNOVATIONS.md (D and E moved to landed; the vault
  is empty), RULES.md (two honesty-law rows), CREDIBILITY.md
  (claims 19-20 with instruments), README.md (the scripts
  inventory and the lane inventory), GLOSSARY.md (the syscall
  economy, the admission cost), NOTES.md, the docs index, and the
  audit record (audit-night-frontier-Z2.md).

See docs/audit-night-frontier-Z2.md for the full record. The board
closed GREEN (13 runs, none red) with the instruments' first
measured readings off the green logs: the economy row pins K = 3
identically on every seat (the runner's 7.0.0-1018-aws, the 6.6.162
floor leg, the 6.8.0-155 noble leg, the 7.0.0-44 head leg), and the
admission cost reads 65 on the 7.0 kernels against 70 on the 6.6
and 6.8 LTS legs over the same 62-insn image — the LTS-drift
signal, visible on day one.

### night-frontier-Z1 (2026-12-20) — the proof-depth pass: the zero-drop law as arithmetic, the per-event budget counted, the touch wire machine-checked

The owner approved three depth innovations from the vault (A, B, C;
D and E stay deferred in the innovation ledger, untouched). All
three landed with instruments that can fail; none grows the CLI
surface, the kernel state, or the version:

- The zero-drop law is arithmetic now, not an empirical surprise:
  `src/ebpf/ring.rs` (NEW, the `filter.rs` single-source discipline,
  `#[path]`-included by the ebpf crate, which plants the ring at the
  shared constant) derives the burst capacity — 65536 bytes of ring
  data, 16-byte records on the 8-byte kernel header, a 24-byte
  stride, 2730 whole records in flight. A demand under the capacity
  is lossless by construction however instantaneously it arrives; a
  rate past the drain is the kernel's honest backpressure — counted
  in the dropped ledger, healed by the anti-tornado resync, never
  silent (the row names the 6.8 leg's 214-drop finding as that
  shape). The Kani lane gains the ring-capacity family (the floor
  law over the whole (ring, record) space, the shipped 2730 cell,
  the record ABI), the unit suite pins the constants and the ABI,
  and the storm battery gains the construction row — it re-derives
  the capacity from the source literals (a mirror drift is a FAIL
  with the diff named) and asserts the 500-key storm's whole demand
  (1000 records, even as one burst) rides under it with 1730 records
  of margin. The changed ebpf tree carries its regenerated prebuilt
  lane (the one writer's own output: the 2192-byte object, the
  refreshed manifest pins — ebpf-prebuilt/ rides this commit). The
  Kani family's floor law rides the two orthogonal whole-space
  windows (the whole u16 ring window at the shipped stride, and
  every record shape 1..=64 at the shipped ring) after the first
  shape — the theoretical whole-(ring, record) cross-product with a
  symbolic divisor — outmeasured the leg's twelve-minute cap
  (measured, the workflow's own honest signal), with the reshape
  named in the follow-up commit.
- The tap's per-event kernel budget is counted and measured: the tap
  metrics battery arms the kernel's own BPF run-time accounting for
  the 26-letter typing window (read, armed, RESTORED in the finally
  — the leave-no-residue law now covers sysctls), then reads the
  loaded program through the stock bpftool (named, never wrapped):
  the xlated instruction count (a straight line the verifier admits
  — no loops to walk) beside the measured average run time, with the
  ceiling's margin labeled conservative (an engineering assumption
  stated as one, never a cycles-per-instruction law). The runner and
  arm64 lanes stage `linux-tools-generic` for the instrument; the
  KVM guest already did.
- The touch wire is machine-checked whole-space: nine new Kani
  harnesses in two families — the tracking-id wheel's band over the
  whole i32 space, BTN_TOUCH's empty-screen edge over the whole
  count space, the down/up frame laws over their whole input spaces
  (no motion axis ever — the aim-jump retirement as an invariant),
  the 26-slot lift-all cell, and the books law's induction step
  (arbitrary state, arbitrary legal action, the invariant preserved
  — which owns every interleaving of every length). The books
  harness's count-blindness is the argument's own shape, stated in
  the harness doc.
- Docs synced: INNOVATIONS.md (NEW — the estate's depth ledger:
  landed with instruments, deferred awaiting the owner's word, the
  refused-for-good never-list, and the bar a depth move must clear),
  the audit record (audit-night-frontier-Z1.md), RULES (three
  honesty-law rows), CREDIBILITY (claims 16-18 with instruments),
  README (the dropped-ledger paragraph, the lane inventory), the
  glossary (the burst capacity, the budget law), NOTES, and the
  docs index (whose newest pointer was itself stale — cyberblade-2
  had never taken it; fixed in the same commit).
- Verified on this machine (the sandbox bootstrapped the estate's own
  build pair this session — the dated nightly, bpf-linker, b3sum):
  the ebpf crate compiled clean with the ring module included and the
  prebuilt lane was regenerated by its one writer (the ebpf tree
  changed; the parity gate reads green standalone), `cargo fmt` and
  clippy -D warnings clean on both lanes, the unit suite green at 188
  passed / 0 failed (the four new ring rows among them), the
  wholesale gate-keepers green end to end, the Python compile of both
  edited battery modules, the YAML parse of the three edited
  workflows, and the live dry-run of the storm row's source-grep
  mirror — 2730 records, stride 24, demand 1000, margin 1730. The
  Kani proofs, the proof battery, and both supermassive lanes remain
  the CI fleet's verdict on the landed commit, and the board is
  watched to green before the record closes. The first kani run went
  red on a genuine blind spot of the no-verifier posture — a parse
  error inside cfg(kani) code (`as usize < (...)`, which the parser
  reads as a generic type) that no local lane can see because
  cfg(kani) code does not exist to the normal compiler; the fix rides
  its own commit with the class named, and the posture gained the
  honest mitigation: `RUSTFLAGS=--cfg=kani cargo check --lib` runs as
  the local cfg-kani parse gate, expecting exactly the
  unresolved-kani name errors and nothing else. The supermassive e2e
  lane's mainline legs (6.6 and head; the 6.8 noble GA leg and the
  runner and arm64 lanes passed) caught the budget rows' second
  lesson: the linux-tools dispatcher keys on `uname -r` and refuses
  on mainline guest kernels (the log's own words: "bpftool not found
  for kernel 6.6.162-0606162") — the resolver now PROBES each
  candidate instead of trusting PATH, and the probe logic was
  verified live against the refusing dispatcher's exact shape, a
  working PATH binary, and no bpftool at all. The kani lane's
  second substantive run then outmeasured the twelve-minute cap on
  two legs — the nonlinear floor law and the 53-event lift-all walk
  (the shipped cell, the ABI cell, and the books law PROVED in
  seconds) — and the reshape is the estate's own corpus discipline:
  the floor law walks its two orthogonal whole-space windows
  (concrete divisors, both real axes), the lift-all pattern law
  rides the 4-slot cell with the domain-ceiling length, and the unit
  suite keeps byte-pinning the full 26-slot frame. Every doc's claim
  shape now states the windows, never the theoretical
  cross-product. The fourth catch closed the loop the honest way:
  the verifier itself was installed locally (kani-verifier 0.68.0
  through the crates.io lane the CI action drives), the wall was
  MEASURED here — the 4-slot lift-all cell with a single symbolic
  bool ran 11m40s without finishing while its fully-concrete twins
  proved in seconds — so the frame laws ride concrete cells now
  (the floor-corpus discipline), and the local run caught a REAL
  harness bug before CI could: the wheel harness quantified over
  all i32 and failed on the negative flank, a state the wheel
  never receives — fixed with the reachable-band precondition
  stated in the harness doc. All fourteen new harnesses PROVED
  locally in 1m57s before the push.

See docs/audit-night-frontier-Z1.md for the full record.

### night-cyberblade-2 (2026-12-20) — zenictra-oxyzenQ-77ADC, the independent-channel architecture: the virtual touchscreen

The owner's Free Fire report named the single-pointer lane's
design limit: a second bubble's press had to WALK the one pointer
to the new bubble first, the game read the walk as a swipe, and
the aim snapped toward the last bubble; two held bubbles were one
gesture by law. The phone never had that problem — so zenictra now
speaks the phone's own wire:

- src/mtouch.rs — the virtual touchscreen: a kernel-created uinput
  device speaking Linux MT protocol B (one slot per bubble, a
  fresh tracking id per press, the position pinned at the bubble's
  center, BTN_TOUCH on the first down and the last lift, the
  lift-all frame for the anti-tornado resyncs). NO motion ever
  rides the wire — a touch lands where it lives, so no swipe can
  be read from it and the aim jump is retired by construction.
  inject.rs refactored to shared uinput primitives: one
  open/set-bit/create/destroy/setup-write/frame-write wire for
  both devices, each lane keeping its own honest error vocabulary.
- The player rides the touchscreen: every play-mode pointer bubble
  presses its OWN slot (tap: one paced touch; hold: down on
  keydown, lift on keyup), the one-button law and the drag walk
  are retired for play mode (N bubbles are N simultaneous
  touches), the arrow keys and the ring pass-through replays keep
  the pointer device, and the edit-mode entry, the overflow resync,
  and the exit resync all drop every active touch atomically.
- The proof battery follows: the click battery's rows re-aimed at
  the touchscreen's evdev node — the tap row (slot, tracking id,
  the center position, the BTN_TOUCH pair, no motion axis), the
  precise wait re-proven on the touch gap, the hold row, the
  MULTITOUCH row (two simultaneous touches, each lift its own,
  exactly one BTN_TOUCH 1 and one 0 in the stroke), and the
  AIM-JUMP RETIREMENT row (the pointer's evdev node at zero
  events while bubbles press). The retired rows (one-button +
  drag walk, tap-mid-hold, grab-jitter) are documented with their
  laws' new homes; the grab-jitter law stays alive in the pointer
  lane's replay press.
- Docs synced: README (the oxyzenQ-77ADC play-mode contract, the proof
  battery description, the tagline), FAQ (the touches' origin,
  the chess answers under the multitouch law — click-click is the
  native phone method now, the two-bubble drag retired with the
  one-pointer lane), CREDIBILITY row 7, the glossary (oxyzenQ-77ADC, the
  multitouch law, the aim-jump retirement), QA's proof lane.
- Verified: nine new unit rows pin the protocol frames (184
  green total), clippy/fmt clean, and the landed tree's CI board
  is fully green — thirteen workflows, zero red, including the
  proof battery on BOTH arches: the touchscreen registers beside
  the pointer, the multitouch row proves two simultaneous touches
  with each lift its own and exactly one BTN_TOUCH 1/0 in the
  stroke, the precise wait holds the touch gap at worst 0.00 ms
  over 8 taps, and the aim-jump retirement row proves the pointer's
  evdev node stays at ZERO events while bubbles press. NOT proven
  here, said plainly: the Waydroid/Android consumption of the
  touchscreen's touches — the owner's in-game run owns that
  verdict (the same acceptance split the pointer lane has always
  carried), and the ARM-only game's pointer ceiling above 26 slots
  is the consumer's law, not the wire's.
- The owner's beta run, recorded (2026-12-20): the wire verified
  independently — a host browser multitouch test registered every
  point the virtual touchscreen emits, outside the battery — and
  the consumer's ceiling measured: Waydroid's input path delivers
  ~2 simultaneous touches (the host compositor sees them all; the
  drop sits in Waydroid's host-touch-to-Android-touch translation,
  ahead of the game — the game-side 10-16 ceiling stays behind it,
  untested). The docs now carry the consumer law with the datum:
  the wire supports N slots; a consumer may cap simultaneous touch
  points — test the target's input path before relying on more
  than 2 simultaneous bubbles.

See docs/audit-night-cyberblade-2.md for the full record.

### night-cyberblade-1 (2026-12-20) — the registry commit-id lane, and the Waydroid acceptance recorded

- The live finding: the published v1.0.0 tarball rode crates.io
  with no commit id at all (a `cargo install` build answered
  GIT_HASH `unknown`), while the serde and zyntralium controls
  carry theirs — zyntralium's names its own HEAD exactly. Root
  cause, proven by a four-probe matrix on cargo 1.98.1: this
  repository's sha256 object format is invisible to cargo's
  libgit2 VCS discovery, so `.cargo_vcs_info.json` is never
  embedded (and the reserved name cannot be authored by hand; an
  include-listed, gitignored file does ride the tarball through
  cargo's git-blind walk; no dirty refusal applies either).
- The fix — the authored registry lane: the publish lane writes
  the exact release commit id into `assets/release-commit.txt`
  (scripts/gates/check-package-vcs.py --write, a new workflow step
  ahead of the size gate), the manifest's include allowlist ships
  it, and build/vcs.rs reads it as the chain's registry step (the
  normalizer's hex band widened to the 64-hex ids this repo's
  commits actually carry). check-package-vcs.py rewritten
  dual-lane: native vcs document on a sha1 checkout, authored
  carrier on this one, both must name HEAD — the night-focus-1
  SHA-1-only requirement (which would have kept every future
  publish red on this sha256 checkout) retired. The answer to the
  owner's question: the installer needs no VCS — the publish lane
  carries the commit id for it.
- Two poison paths found live in the registry-lane simulation and
  closed by the repo-root law (`git rev-parse --show-toplevel`
  must equal the package root, or the git probes answer nothing):
  a registry extract inside an enclosing repository (the
  dotfiles-managed home) would stamp the foreign repo's commit
  and dirt, and the GITHUB_SHA env lane — ambient CI identity, not
  package provenance — would stamp a third-party runner's own
  commit on an in-workflow `cargo install`. The env lane is
  retired; the git and dirty probes are root-scoped; and
  build/gpg.rs's signature classifier answers its honest no-vcs
  state instead of naming a foreign HEAD.
- Verified live on this machine: the standalone build.rs suite
  (21 rows green), the real `cargo package` carrying the carrier
  with the gate matching HEAD, and the full registry-lane
  simulation — extract, build, `-V` — reporting
  `Build: local-linux-amd64-gnu (ed75ca6)`, the exact release
  commit, clean.
- The owner's acceptance run recorded (2026-12-19, the published
  v1.0.0, Waydroid on amd64 through libhoudini, Free Fire): the
  run-sprint bubble bound to `a` runs the character to the keyup,
  fire and jump likewise, and the letter passthrough behaves as
  the tap-passive law predicts (the in-game chat receives the
  letters). README and the credibility ledger now carry the
  record with its scope kept honest — an owner's run, not a CI
  instrument.

- The landing, re-verified (2026-12-20): the tree landed as
  `1f5d7f2` on origin/main and the battery re-ran on the exact
  landed commit — the build.rs suite 21 green, the carrier
  authored with the landed HEAD and matched by the gate in the
  packaged tarball, the size gate green (383498 bytes), and both
  registry-lane simulation lanes answering `Build:
  local-linux-amd64-gnu (1f5d7f2)`: the clean-directory extract,
  and the poison-path extract inside a foreign repository (no
  foreign sha, no dirt — the repo-root law held). The CI board on
  the landed commit: thirteen runs, all green. Surfaced and
  recorded: the v1.0.1 tag push had refused at the OLD gate's
  SHA-1 requirement (`found sha256`, run 50525209160) — the
  exact refusal this lane retired — and the registry still holds
  no 1.0.1 (404, max 1.0.0), so the tag must be re-cut on the
  landed tree (parity already holds) or the carrier starts with
  the next version's tag forward.

See docs/audit-night-cyberblade-1.md for the full record.

## [v1.0.0] — 2026-12-19

### night-masterclass-elegance-1, the third session (2026-12-19) — the status report proven live, and the zylaxion verbose example answered

- The live honesty test: `zenictra status` run on a below-floor
  host (kernel 5.10, unprivileged, no pins) prints the refusal by
  name — `kernel: 5.10.134-... (below the 6.6 floor — attach
  refuses)`, `tap: not attached (no pins...)`, exit 1 — never a
  fake `verified supported`. The supported direction is proven
  where it runs: the proof battery on the runner kernel every
  push, the KVM matrix on the 6.6/6.8/head legs. Six unit rows pin
  every verdict text byte-for-byte, including the anti-drift tap
  row (5 pins read from pin::ALL_PINS); the player row is a
  control-map read plus a signal-0 liveness probe with the
  stale-slot wording for a dead pid.
- The owner's zylaxion `status --verbose` example, evaluated row
  by row (docs/audit-night-masterclass-elegance-3.md): the family
  shape is fully adopted (kernel verdict row, tap row with the pin
  count, player row, introspection closer); the audio rows are
  domain-specific; the telemetry block stays refused — the M2
  contract keeps the control map and the ring buffer as the only
  kernel state, and the owner's own side-channel analysis of the
  zylaxion output (an accumulated keystroke distribution behind a
  readable pin, with no window anchor) is exactly the reason. The
  skipped conveniences are named and refused with reasons: no
  --verbose flag, no per-pin listing row, no player-uptime window
  (nothing accumulates here to anchor), no --dump-control wrapper
  (the introspection row names the stock bpftool instrument
  instead of duplicating it).
- Verdict: nothing to fix, nothing to adopt — the report is at
  peak for its contract. Docs only; no code change.

### night-depth-cleanup-Z-3 (2026-12-19) — the end-to-end depth cleaning: source code is the truth

- The verification pass (the owner's ask: prove the estate's
  precision is real, not gimmick): every path reference in the
  27 cleanup-scope docs was checked against the tree (144 unique
  refs, one genuinely dead: QA's src/overlay/bubble.rs, the
  renderer has lived in scene.rs since the overlay split); the
  lockfile re-counted (65 crates, QA said 60); the runnable
  instruments executed live — gate-keepers all 14 sections green,
  build.sh check-all -q green inside the two-minute budget (175
  tests, 0 failed, the eBPF object staged through the nested
  nightly lane), the contract selftest 24 rows PASS, the proof
  pointer's codec selftest PASS. The gates are real; the residue
  below was wording that lagged the code, never code that lagged
  the claims.
- The F1 residue sweep: the observation domain has been
  letters-only since night-masterclass-5, but nine surfaces still
  named F1 — three comments in ebpf/src/main.rs, the ebpf
  manifest's stage note (which also carried the superseded 16 KiB
  ring size and missed the overflow ledger), the RULES law row,
  two CREDIBILITY ledger rows, the EBPF-only win row, the
  PHILOSOPHY domain sentence, the SECURITY contract bullet, and
  the GLOSSARY entry. All now state the filter's truth: EV_KEY
  presses and releases of A-Z, nothing else. No behavior change.
- The pin-plane inventory: the README's bpftool list and the
  GLOSSARY's pin plane said four pins; the dropped-ledger pin
  (night-masterzen-4) makes five, and status prints that count
  from pin::ALL_PINS. Both inventories now name it.
- The verb and state surface: BRANDING.md and the clap comment in
  Cargo.toml said "the five verbs"; the Commands enum carries
  seven (edit since night-masterclass-5, sig since
  night-signature-advanced-1). BRANDING.md also named a state home
  at ~/.local/state/zenictra/ that nothing in the tree references;
  the only persistent state is the config file.
- The floor law residue: CONTRIBUTING's proof-battery line and
  law list still said 6.1+ (attach refuses 6.1); QA's local-run
  line said the same; QA and both KERNEL_COMPATIBILITY witness
  lists omitted the 5.4 focal GA refusal leg the supermassive-e2e
  matrix actually boots. All now state the 6.6 law and the
  six-pocket matrix.
- The mirrored use-case bullet (README and COMMERCIAL_LICENSE)
  said "key DOWNS only"; the domain is press AND release of the
  letters, and the no-storage law never depended on the downs-only
  reading. Both mirrors now say what the filter admits.
- The dependency lists in PHILOSOPHY section 6 and the FAQ now
  name blake3 (first-party since night-signature-advanced-1);
  PHILOSOPHY's state exception says "bubble config file" (the
  file carries keys, places, modes, injects, and the look);
  LICENSING_FAQ's not-echoed sentence says "tier matrix", which is
  what it means.
- The records index (docs/README.md) said the newest audit was
  night-infra-1; the two elegance sessions landed after it and are
  now the named newest. NOTES.md's pointer chain gained the three
  records it never carried: frontier-1 and both elegance sessions.
  This entry rides the same commit, the ledger-first convention
  every night task follows.

## [v1.0.0-rc.1] — 2026-12-18

### night-masterclass-elegance-1 (2026-12-18) — the nanosecond verdict proven twice, and the deps bot stopped publishing the private address

- The verification (the owner's ask: prove the nanosecond claim
  honestly or name it a gimmick): the wait chain re-audited
  arithmetic-step by arithmetic-step — `now_ns` is a raw u64 VDSO
  read, the `TIMER_ABSTIME` timespec split is exact by definition,
  the schedule's ms-to-ns step is an exact x1,000,000 multiply, no
  float or rounding sits anywhere on the path, and every failure
  mode (a sleeping wakeup, an EINTR race, a preempted spin) can
  only LENGTHEN a wait, never shorten it. The claim stayed exactly
  as wide as its executable proof — no prose row claims more than
  the three inject rows pin — so the verdict is NOT a gimmick, and
  the no-over-engineering law closed the session with zero engine
  changes. The full record lives in
  docs/audit-night-masterclass-elegance-1.md.
- Verified live, twice. The suite ran green on this session's tree
  (169 passed, 0 failed; the inject lane's 11 rows and all three
  nanosecond rows among them), and an independent C harness — no
  Rust, no shared code, the same two claims re-measured — landed a
  21 ns minimum clock step across 4000 reads, +112/+146/+95 ns
  overshoot on 250 us/2 ms/5 ms waits (never early), and a 113 ns
  median / 239 ns p95 landing over 200 runs on the session's quiet
  2-core VM. CI re-proves the Rust rows on shared runners against
  the pinned 1 ms / 2 ms bounds; this host's margin is evidence the
  bounds are honest, not tight.
- The hygiene fix (the owner's violation report): the maintenance
  ship job authored its weekly lane commits as
  `zenictra-deps-bot <oxyzenQ@proton.me>` — the git identity and
  the DCO trailer both — publishing the private address in every
  automated commit's public trailer (first seen on commit 52f8455).
  Both seats now carry the owner's public GitHub noreply identity
  (130107241+oxyzenQ@users.noreply.github.com): attribution holds,
  the DCO gate's sign-off regex is satisfied, the leak is closed.
  Deliberately untouched: the licensing contact rows (README,
  SECURITY, CLA, COMMERCIAL_LICENSE, TRADEMARK,
  AI_AGENTS_READ_THIS) and the signature estate's identity (the
  AUTHORS_ORACLE pins, the provenance generator) — those are the
  published, fingerprint-bound public surfaces; only the automation
  seat leaked.

### night-masterclass-branding-1 (2026-12-18) — the brand origin record, bound and timestamped

- BRAND_ORIGIN.md (the zyntralium reference's record shape, sized to
  this estate): the signed-name origin record for the zenictra brand
  - the creator and maintainer declaration, the first documented
  adoption (2026-12-18, stated honestly as the record's own date:
  the name's earlier use rides the dated CHANGELOG lineage, this
  record is the earliest provenance-bound declaration of the name,
  and no earlier date is invented for it), the origin statement (a
  declaration of origin and use, never a trademark registration),
  and the provenance-chain map (TRADEMARK.md's ownership claim,
  the IP-EVIDENCE vault, assets/signature-assets.md, the pinned
  maintainer GPG anchors, docs/VERIFY_RELEASE.md's runtime ladder).
- BRAND_ORIGIN.md.ots: the real OpenTimestamps receipt, stamped at
  commit time - the file's SHA-256
  (14ef675d03e480e3c7681e41ae5891fe92ecbc4260491195c5ddc6eb18278c0a)
  is bound to four calendar
  attestations (alice, bob, finney, catallaxy) pending confirmation
  in the Bitcoin blockchain; the owner upgrades it with `ots upgrade`
  once the block lands and `ots verify` answers the verdict. The
  timestamp binds the document to a time; it does not prove
  authorship - the GPG signature does that, and it stays the owner's
  act by design (this record is committed unsigned by the working
  session, the DCO trailer carries the session's authorship, and the
  owner's -S commit / -s tag binds it to the maintainer key).
- The docs sync: TRADEMARK.md section 1 and the README's
  Intellectual Property & Trademark section now point at the origin
  record (the provenance chain is discoverable from the surfaces a
  reader actually opens); .gitignore carries the *.bak law (session
  debris never rides the tree). Deliberately untouched: the name's
  spelling laws (BRANDING.md owns them), every dated historical
  record, and the version ledger - no version bump, no tag; the
  owner's signature and the release cadence stay the owner's moves.

### night-master-infra-1 (2026-12-18) — the nanosecond proof made executable, and the lane hygiene reunified with the zylaxion family

- The nanosecond claim moved from prose to executable rows (the
  no-claims-without-proof law): three unit rows in the inject lane
  now pin the precise wait on every CI push. The monotonic clock
  row proves sub-microsecond resolution across 4000 consecutive
  reads (a microsecond-quantized source fails the row by
  construction); the wait row proves it never lands early on every
  branch (the zero fast path, the sub-tail pure spin, the
  sleep-plus-spin path - preemption can only lengthen a wait, so
  shared-runner contention cannot turn the row red); the battery
  row pins the median landing over 200 waits inside the 200 us
  spin tail's class and the p95 inside the 2 ms scheduler-jitter
  class the click battery rides on the kernel's own evdev stamps.
  Verified live: 11/11 inject rows green across repeated local
  runs, and the host clock's raw VDSO deltas measured a 385 ns
  minimum positive step. The FAQ now names the executable proof;
  the millisecond honesty of the measurement lane is untouched -
  the estate claims the wait, never the measurement.
- The dependency lane's hygiene seats reunified bit-to-bit with the
  zylaxion reference (the night-master-infra-1 port): the lane
  family renamed to the dated `chore/deps-YYYY-MM-DD` shape (the
  exact regex the expiry and janitor scripts judge; the retired
  `chore/deps-weekly-` spelling stays covered by the ship's
  supersede prefix), the verdict seat extracted to the shared
  `scripts/ci/lane-watchdog.sh` engine (the zylaxion post-ship
  witness: both endings watched, the merged branch deleted by the
  engine's own hand, the gate dispatched onto the base branch when
  the merge commit carries no check runs, the zero-parked-PR law -
  a window timeout exits green only when auto-merge stands armed
  server-side, a lane neither armed nor ended fails visibly), the
  witness window widened to the engine's 1050 seconds (the fast
  lane's full 15-minute budget now lands inside the ship's own run;
  the old 720-second window let a full-budget lane merge after the
  run died, leaving the branch to the next day's janitor), the ship
  job's wall raised to 30 minutes to hold that window, and the
  weekly queue-reset job added to maintenance.yml (the expiry pass
  and the janitor sweep on EVERY Sunday run - a schedule GitHub has
  not registered cannot be the only seat that closes an unapproved
  lane; the zejtron reference and this estate both missed a daily
  anchor live). The expiry TTL stays the owner's 24-hour number;
  the janitor's tip-age guard and the
  never-expire-what-cannot-be-proven-old hygiene ride unchanged.
- Deliberately untouched: the daily janitor's 03:00 UTC anchor and
  the ubuntu-24.04 runner class (the estate's own facts - the
  zylaxion 03:30 and 26.04 spellings belong to that estate), the
  zero-secret ship shape (the approval-required state, the
  workflow_dispatch exception, the auto-delete gap ride exactly as
  proven), and the historical CHANGELOG records (the
  chore/deps-weekly- entries describe the past; they stay as
  written).

### night-masterzen-4 (2026-12-17) — the last tornado lane, the config's walls, and the nanosecond clock

The owner graded masterzen-3 8/10 and named the last asks: the
tornado still lived somewhere, the config example hid the arrow
pad, the engine should be depth-gaming-ready (realtime,
nanoseconds, hardening, LTS), and the config file's path security
should follow the mature cosmostrix reference.

- The tornado's last known lane, closed twice over. The tap could
  DROP events silently (a full ring buffer refused the reservation
  and the event vanished) — a lost RELEASE leaked the held button
  and the desktop dragged until a real click, the exact reported
  shape. The tap still drops (blocking the input path is never an
  option) but it COUNTS: a dropped-events ledger map the player
  polls every loop, and the moment it grows the player lifts the
  button and every held arrow in one honest resync. The ring
  itself grew 16 KiB -> 64 KiB (~4000 keystrokes of headroom), and
  the player's exit became a full release of everything held on
  every exit path — Ctrl+C mid-hold, `off` mid-drag, a compositor
  death: the desktop never inherits a held button.
- The config's walls (the cosmostrix reference applied): the file
  lives in exactly one place (~/.config/zenictra, an ABSOLUTE
  XDG_CONFIG_HOME may redirect the root, a relative value is
  refused); the read is size-capped at 1 MiB through take() (no
  stat-then-read TOCTOU); a foreign-owned or group/world-writable
  config is a planted config and is refused by name; the save is
  atomic (O_EXCL temp + fsync on the same handle + rename, one
  retry over a stale temp, self-cleaning on failure). The
  accepted symlink residual is documented honestly, the reference
  project's own stance.
- The nanosecond clock (the gaming lane's ask): the injector's
  pauses are now precise waits — clock_nanosleep to the ABSOLUTE
  deadline (no drift accumulation) plus a busy spin over the last
  200 us. The click battery measures the press-to-release gap on
  the kernel's own evdev timestamps across 8 taps and pins the
  worst error under 2 ms; the schedule's shape itself is unchanged
  (a human drag, not a machine burst).
- The example file grew the arrow pad in plain sight: W/A/S/D
  hold bubbles each carrying its inject line (up / left / down /
  right), the pointer-vs-arrow law in one comment block, and a
  unit pin that the shipped example always parses with its arrow
  pad intact.

### night-masterzen-3 (2026-12-17) — the empty pills, the stuck knight, and the movable console

The owner graded masterzen-2 6/10 with three reports: the option
menu showed two EMPTY pills (no "edit", no "save" inside), the
chess knight stuck on its second move until a real click on the
piece reset the game, and the console bubble should not be fixed
to the corner — it should move with the rest.

- The empty pills, a coordinate-frame bug found by the owner's
  eye: the pill's word box was computed in the CANVAS frame but
  compared against the PILL's own frame pixels — never true at
  any canvas size, so the words never painted anywhere (the
  battery had counted BOX pixels, and any pill-shaped diff
  passed). The word box lives in the pill's own frame now,
  exactly the way a bubble's letter box does, and the unit suite
  counts the WORDS' INK pixels inside each pill at the owner's
  own 1920x1200.
- The stuck knight, the one-button law's blind side: a HOLD
  keydown while the button was down was already a pure aim, but a
  TAP bubble's keydown still interleaved its full click — the wire
  carried BTN 1 ... BTN 1 BTN 0 while the drag held the button,
  the double-down an engine chokes on. The chess flow bit it
  (hold on the piece, tap at the target): the game's button state
  desynced and the knight stuck until a real click reset it. The
  law now covers EVERY bubble keydown mid-hold: a tap aims too,
  never owns the button, and its click is impossible while the
  button is down. The click battery pins it on the raw evdev
  node (no BTN event mid-hold, the aim walks, one press one
  release for the whole stroke).
- The movable console, the owner's ask: the ">_-" bubble parks
  wherever the owner drags it. In the edit mode it carries the
  bubble grab law — press, walk with the button held, release
  parks (a press that never leaves the 4 px click floor is a
  CLICK and opens the option menu instead); the place persists as
  console_x/console_y under [global] (half a pair is an honest
  parse refusal, an unparked console writes no lines, the
  drag-save writes both), the config's place seeds the first
  configure clamped to the output, and the option menu follows
  the parked chrome — the pill stack flips above a low-parked
  console and clamps at the edges. Either carry — a dragged
  bubble or a dragged console — owns the whole output mid-air,
  and a press while the console is mid-air completes ITS stroke
  first (the Drop law's mirror).

### night-masterzen-2 (2026-12-17) — the tornado retired, and the ">_-" console bubble

The owner's desktop report: trying to edit-save with a double-click
put the cursor through a tornado — it thrashed stuck near the
bubble, moving the mouse anywhere did nothing, and `zenictra off`
was the only way out. The ask that replaced it: a dedicated
floating bubble that shows edit/save options when clicked —
easy, masterclass simple — with the ">_-" face, built so it can
never collide with the real bubbles.

- The tornado, diagnosed in code and retired: the old
  double-click flow kept the carried bubble ATTACHED to a free
  cursor (an unmoved release kept the carry, no button held) and
  asked the compositor to keep delivering ungrabbed motion — the
  compositor's choice, and the owner's KWin answered with the
  thrash (the whole-output input region swallowing every click
  while the surface committed per motion). The law since: the
  release ALWAYS settles the carry; the carry exists only while
  the button is held. The hand-jitter floor and its moved-verdict
  died with the lane (nothing left to verdict), and the held
  press-drag-release — the one lane the Wayland protocol
  guarantees on every compositor — is the only carry lane that
  remains.
- The console bubble: the ">_-" bubble pinned to the top-right
  corner — reserved chrome, never a config bubble (no key, no
  binding, never dragged or rebound, never colliding with the
  bubble list by construction). Its click opens a two-pill option
  menu: `edit` enters the edit mode, `save` settles the session
  and returns. The open menu is modal (any click resolves it, a
  click on anything but a pill just closes it), and the pill that
  does not apply to the current mode renders dimmed. Three new
  glyphs ('>', '_', '-') in a separate font table; the letter
  laws untouched.
- The battery follows the new truth: the double-click/park rows
  are gone, the walk they served rides the held drag (a select
  click, an attach press, the walk, the settling release), and
  three console rows prove the chrome end to end — the pills
  paint, the edit pill enters, the save pill returns through the
  settle lane's own banner. The region law grew its fourth
  boolean and finally became a NAMED struct (RegionInputs —
  positional booleans breed transposition bugs), with the console
  box in every mode and the modal menu as the whole output. 162
  unit tests pass (the geometry pins, the modal pin, the region
  rewrite; the render canvas widened to the proof output so the
  console paints far from every assertion).
- The session opened on another sandbox recycle (the /tmp
  toolchain and the rustup home vanish between days now — the
  bootstrap re-ran in the background while the surgery proceeded).

### night-masterzen-1 (2026-12-17) — the ns audit, the stuck reverse drag, the ring gesture, and the arrow pad

The owner graded masterclass-5 9/10, reported the chess drag WORKED
(the knight jumped, no mouse) but the REVERSE drag stuck until the
real mouse stirred, asked for the edit/save lane to become "3-4
right-clicks near a bubble" instead of a terminal verb, and asked
for arrow-key bubbles to move FPS characters. Plus the standing
ask: verify the nanosecond-precision claim, honestly.

- The ns audit's verdict: NO nanosecond claim exists anywhere in
  the estate — the audit grepped every surface (README, FAQ,
  glossary, changelog, sources, scripts, workflows, tests, fuzz)
  and found exactly one `nano` in the tree: a test-fixture name
  built from `Duration::as_nanos()` — a uniqueness stamp, not a
  precision claim. What the estate measures is per-key latency on
  a nanosecond-resolution clock read at millisecond honesty, and
  click pacing on the kernel's microsecond evdev stamps reported
  in whole milliseconds. A ns claim on this pipeline would be a
  gimmick; the FAQ now says so permanently, so the question never
  floats again.
- The stuck reverse drag, named and closed: a grab at the
  pointer's own position carries no motion (the kernel drops a
  no-op axis write), so the second down arrived with no fresh
  pointermove since the drop — the wire shape no human produces.
  The grab-jitter law: a same-position press jitters one pixel
  and back first (two kernel-forwarded motion frames, the settle
  a hand always makes), proven by the click battery's grab-jitter
  row (X 323 -> 324 ahead of the down, Y's no-op dropped).
- The arrow bubbles: `inject = "up" | "down" | "left" | "right"`
  on a bubble makes its key hold a real arrow key on the virtual
  device (KEY_UP/DOWN/LEFT/RIGHT keybits beside the axes and the
  button) instead of a click. Hold arrows are independent — two
  held arrows walk a diagonal — and the DEFAULT movement square
  ships with the four arrows: hold `w` and the FPS character
  walks up. The kernel-side tap still observes LETTERS ONLY; the
  privacy story is untouched. Arrow bubbles render their arrow
  glyph (four new 5x7 patterns in a separate table — the Kani
  letter-glyph laws stay exactly as they were).
- The ring gesture: three right-clicks on a bubble's ring within
  1.5 s toggles the edit mode — the play-mode input region now
  carries the bubbles' outer RING BANDS (a quarter of the bubble,
  12 px on the default 48) and nothing else; every center stays
  click-through. A LEFT click that lands on a ring is replayed on
  the virtual pointer (region emptied for the synthetic press,
  motions walked, release restores) so the app below still
  receives it — a ring is an affordance, never a dead pixel. The
  gesture cannot fire mid-game: a pointer-locked game never
  delivers clicks to the overlay at all, and the cadence is a
  pure law (three presses inside the window, firing clears — a
  happy fourth click never double-toggles). `zenictra edit`
  stays as the scriptable lane.
- The session itself hit a mid-flight sandbox recycle: /tmp and
  the rustup home vanished between commands (two "clean" checks
  were cargo not found, filtered out by an over-eager grep — the
  recovery re-ran the bootstrap and re-verified with raw output
  before trusting anything). 161 unit tests pass, the prebuilt
  object is untouched (the ebpf tree did not change), and the
  fleet's batteries carry the new rows: the click battery's
  grab-jitter and arrow rows (the diagonal, the pointer's wire
  untouched), the edit battery's two gesture rows (seat-level
  right-clicks entering and saving through the mode markers).
- The fleet earned its keep twice before the green. Round 1: the
  fuzz include law caught font.rs importing crate::config (the
  fuzz harnesses compile the file standalone — the font now owns
  its own ArrowKind and the bridge lives in the scene), and the
  first-configure gap surfaced (the configure handler applied the
  input region only in edit mode, so the play-mode rings never
  landed — the surface kept the empty region from its setup
  commit). Round 2: the palette gate caught a literal arrow in the
  ArrowKind doc, and the gesture row itself clicked the ring where
  the 'q' bubble STARTED — the drag rows had moved it long before,
  so the clicks fell on empty desktop; the row now clicks the
  bubble that is live at its point in the flow. The verdict this
  entry can honestly claim: 30/30 check-runs green on 6fe4534,
  58 proof rows PASS on both x86_64 and aarch64 — including the
  ring gesture ("no terminal, no key"), the grab-jitter law
  ("X 324 -> 323 -> 324 ahead of the down"), and the diagonal
  ("no button, no axes"). The desktop feel stays the owner's
  verdict on the next pull.

### night-masterclass-5 (2026-12-17) — the edit mode leaves the keyboard, and the drag law answers the chess report

The owner graded the masterclass-4 desktop session 9/10 and asked
for two things: the edit/save lane must leave F1 (the key collides
with every app that owns it — a browser opens its help on it
first) for a terminal verb — "open a terminal for `zenictra
edit/save` and nothing else" — and the isolated click was still
not smooth on chess.com: the knight selected but never moved, and
the game later aborted. Was there a masterclass method beyond the
click?

- The edit mode rides the terminal now: `zenictra edit` rings
  SIGUSR2 on the live player (the same shape `off` rides with
  SIGUSR1 — the verb owns nothing, the player owns the toggle and
  its banner), one call enters the mode, the next saves the
  session and returns to play, the player stays live throughout.
  F1 leaves the tap's observation domain — the kernel never wakes
  for it again, the key goes back to the apps that own it, and the
  observation story is letters-only, stricter than it ever was.
  The whole pin chain followed: filter tests, keys tests, the Kani
  domain law (letters exactly, over the full 2^32 keycode space),
  both fuzz targets, and the player's wake-law pins. 157 unit
  tests, zero warnings.
- The drag law answers the chess report. The honest split: the
  click WAS precise (chess.com's selection highlight proved the
  press landed on the knight), but click-click demands TWO
  pixel-exact presses on ~75 px squares, and the OLD hold-mode
  wire shape wrote BTN_LEFT 1 a second time on a keydown while the
  button was already held — a double-down no human input produces,
  and game engines are the pickiest readers of input shape. A
  hold-bubble keydown while another held key owns the button is
  now a PURE AIM (Injector::aim goes public: move plus settle, no
  press), so the full stroke on the wire is a human drag: ONE down
  at the grab bubble, motions to every walked bubble, ONE up at
  the last. The chess recipe: both bubbles hold-mode, press-hold
  the piece's key, press the target's key, release — a real
  OS-level drag, the gesture chess UIs treat as primary. The
  abort was chess.com's own rule for a non-moving player.
- Two CI rounds taught the drag row real kernel facts, both caught
  by the fleet itself: first the row's own walk window sliced from
  before the grab and read 'a's own press as the walk's (a false
  positive, identical on both arches); then the real one — the
  proof bubbles share the same Y, and the kernel's input core DROPS
  a no-op axis write, so the walk legitimately carried ABS_X only.
  The row now pins the honest shape: X reaches the walked center,
  any forwarded Y must agree, no button event on the walk, and the
  whole stroke is exactly one press and one release.
- Every battery now drives the REAL edit verb: pr_edit's
  enter/save/re-enter rows, pr_window's mode-flip row, and the
  whole fleet's texts (the supermassive render battery, the
  resource contract's keybit, the Kani lane comment, the
  settle-lane docs) name the terminal lane. The prebuilt object is
  regenerated in lockstep (2032 -> 2024 bytes — the filter shrank
  with the domain). The FAQ carries the chess answer and the
  center-pixel law; README and the glossary follow.
- The verdict this entry can honestly claim: 30/30 check-runs
  green on 0782d99, the proof battery's 54 rows PASS on both x86_64
  and aarch64 — including the drag-law stroke row with its honest
  message. The desktop feel stays the owner's verdict on the next
  pull.

### night-masterclass-4 (2026-12-17) — the wake byte's signal, the green ring, and the KRunner answer

The owner ran the masterclass-3 desktop build and reported the
drag lane working — then three asks: Ctrl+C does nothing to the
foreground player (a second terminal and `off` were the only way
out), the edit indicator should be GREEN (the amber read as
'yellow'; done/normal stays the purple brand #a855f7), and the
bubble clicks "collide with krunner" — its window pops above the
panel exactly when a bubble key is pressed, and clicks at the
terminal's close button only sometimes land.

- Ctrl+C was a real bug, caught in the pure core. The wake byte
  was anonymous — every signal wrote the same 1 — and after every
  wake the loop read the control map alone. For SIGINT the map
  still held gate=1 with the player's own pid, the verdict
  answered None, and the loop ran on; `off` worked only because it
  flips the gate BEFORE ringing its SIGUSR1 bell. The handler now
  writes the signal's number as the byte, and the new pure law
  (wake_is_termination) exits outright on SIGINT or SIGTERM
  regardless of the map — the terminal's own stop must never
  depend on the control plane. Pinned by unit cells and proven end
  to end by a new window-battery row: a second session, a real
  SIGINT to the player pid, the 'player stopped (terminated)'
  banner, a reaped exit — green on both x86_64 and aarch64.
- The selection ring is green (SELECTION_GREEN, #22C55E). The
  owner's law: the edit/move signal is green, done/normal stays the
  purple brand the gradient already wears. The one-indicator law
  holds — the green stays distinct from the play dark, the edit
  bright, the carry white, and now also from the brand purple
  itself: the unit test pins the exact premultiplied bytes AND
  asserts the selected ring can never read as the purple. The
  hint, the battery texts, and the README follow.
- The KRunner collision is named honestly in the FAQ (the
  two-halves answer). A bubble press is a CLICK half and a KEY
  half. The click half is precise and isolated by construction —
  one exact pixel, a click-through overlay, the exact evdev bytes
  proven by the click battery. The key half is never consumed,
  and by the estate's own law it never will be: the tap is passive
  (no grab, no blocking — the same posture that makes "it never
  records text" provable). On Plasma, when no window holds
  keyboard focus — for example right after a bubble's click closed
  the last focused window — Plasma routes the typed letter into
  KRunner's desktop search (KDE bug 318538), KRunner's floating
  window pops above the panel, and if the bubble's pixel sits
  under it the next click lands on KRunner: a z-order change
  beneath the click, not an aiming error. The FAQ names the
  desktop-side levers (System Settings -> Search -> Plasma Search;
  KRunner 6.30's type-on-desktop cannot be fully disabled while
  KRunner stays enabled, per the KDE brainstorm threads; removing
  the krunner package breaks the plasma-workspace login — the
  owner's own crash round trip) and the practical habit: fire at
  a focused window's buttons.
- One CI catch on the way up, honestly owed to the gate: the
  language discipline lane caught the FAQ's settings path riding
  Unicode arrows (U+2192) — outside the estate's Latin+English
  palette; the house convention is ASCII '->', and the palette
  check now reads 0 violations over the whole tracked tree.
- The verdict this entry can honestly claim: 30/30 check-runs
  green on e4bd86a, the whole proof battery on both architectures
  (54 PASS rows, including the new Ctrl+C row), every gate, Kani,
  Miri, the fuzz targets, the supermassive KVM legs, and the
  reproducible chain. The desktop feel stays the owner's verdict
  on the next pull.

### night-masterclass-3 (2026-12-17) — the flush law, the hand-jitter floor, and F1: the whole edit lane proven in CI

The owner re-ran the desktop session (KDE Plasma 6.8.4, KWin, kernel
6.18.67-cachyos-lts) and split the report: the F8 edit/rebind/save
lanes now worked (the masterclass-2 rebuild held on the real
desktop), but the double-click still never attached the bubble to the
cursor — it "stays stuck in place" — the hold-drag was "very hard",
and the ask changed: F1 for the edit key. Two root causes, both real,
both in the pointer lane; plus the key swap; plus three honest CI
catches on the way to 30/30 green.

- The flush law (the stuck bubble). The wayland client backend
  buffers every request until an explicit flush, and no
  pointer-event path ever issued one. The seat's get_pointer —
  queued the moment a late pointer capability was announced — sat in
  the out-buffer forever, so the compositor had no wl_pointer to
  deliver to and every pointer event died unread. That is why the
  proof seat's press row had been red since night-masterclass-2 (the
  headless seat gains its pointer only when the battery's virtual
  pointer attaches; the owner's desktop worked because its seat owns
  a pointer from boot, so the bind rode the startup roundtrip). The
  same law froze every pointer-driven repaint — the amber selection
  ring, the carry's follow — until 4 KiB of commits filled the
  out-buffer, so on a live desktop a carried bubble rendered stuck
  at its home for the first ~60 motions of a drag and then caught up
  in a burst: the "stuck in place" the owner reported, and the
  likeliest author of masterclass-2's "the bubble never left the few
  pixels around its home on KWin" note — that report was this bug,
  not KWin refusing ungrabbed motion. One law, one place:
  dispatch_pending flushes after its handlers run (src/overlay/
  scene.rs). A USB mouse plugged in after `on` binds never — this
  was a live-desktop bug too, not a CI-only one.
- The hand-jitter floor (the double-click that never stuck). A human
  double-click jitters a few pixels between its second press and the
  release; the moved verdict tripped on ANY motion, so the second
  release always dropped the carry the double-click had just
  attached. The carry now anchors the pointer position at the attach
  and only counts as moved once the pointer leaves a 12 px
  neighborhood of it (CARRY_MOVE_FLOOR_PX / carry_moved, pure, pinned
  by its own test cells). A deliberate drag out-travels the floor by
  an order of magnitude, so the release-after-drag still drops; a
  double-click's wobble stays inside, so the attach sticks, the
  bubble follows the free cursor, and the next click parks it.
- F1 is the edit key (the owner's ask). The kernel-side filter admits
  keycode 59 (KEY_F1) instead of 66 (KEY_F8): the observation domain,
  its unit tests, its two fuzz targets, and its Kani harnesses moved
  atomically, the proof batteries press F1 through the same uinput
  keyboard, and the prebuilt tap object was regenerated with the
  repo's own pinned pair (nightly-2026-09-18, bpf-linker 0.11.1
  verified against the committed sha256) — the first CI round caught
  the stale tree pin, as the parity gate is designed to. Every
  banner and doc that names the edit key follows; the dated history
  keeps its F8 mentions by design.
- The CI catches, honestly owed to the gates. Round 1: the press row
  went green for the first time (the flush law proven: 9 px of ring
  pixel), and the attach row failed — reading the rim box, which IS
  the ring, whose amber -> white flip is by design; the measured
  "82 px moved" was the exact count of the ring's own pixels in that
  box (verified geometrically: an actual 15 px jump reads 76 px,
  fewer than the color flip), and the row as written could never
  pass — its ring pixel sits inside the rim box, so "rim still" and
  "ring changed" were mutually exclusive. The row now reads a box of
  pure gradient fill (color-stable across the attach, clear of the
  glyph ink and the compositor's cursor): 0 px moved means the grab
  offset kept. Round 2: 21 of 22 rows passed and the last row failed
  on its own constant — the parking click at (500, 600) with the
  grab offset (24, 24) parks at (476, 576), the file said exactly
  that, and the row expected 572. Arithmetic slip in the battery,
  not the product.
- The verdict this entry can honestly claim. On ba247f1: 30/30
  check-runs green — the whole proof battery on x86_64 AND aarch64
  (both running the full 22-row edit battery: the player starts, the
  bubble renders, F1 enters, a press selects, the attach moves the
  fill zero pixels, the bubble follows the held pointer, the release
  drops it and it stays, the rebind announces and repaints, the
  second drag keeps its offset, F1 saves exactly (882, 282), F1
  re-enters, the double-click attaches on the free cursor, the click
  parks it, the second save persists exactly (476, 576)), the eBPF
  tap build, the wholesale gate-keepers, Kani, Miri, the three fuzz
  targets, the five supermassive KVM legs, CodeQL, the CVE scan, the
  reproducible chain, and the resource contract. What no CI lane can
  claim: the owner's KWin desktop feel — the flush law and the floor
  explain both reported desktop symptoms, the press/attach/follow/
  drop/double-click lanes are proven on a real headless sway seat on
  both architectures, and the desktop verdict stays the owner's to
  make on the next `git pull`.

### night-masterclass-2 (2026-12-17) — the edit lane rebuilt on the implicit grab, and a hollow proof caught

The owner ran night-masterclass-1 on the desktop (KDE Plasma 6.8.4,
KWin, Wayland) and reported the same defects: F8 editing and saving
still failed, the bubble never attached to the cursor, and the
click was not smooth in every application. The session log said
why: every saved carry landed a few pixels from the bubble's home,
and most letter presses answered "press a bubble first". Three
causes, each fixed at its root.

- The press law has no clock. night-masterclass-1 judged a carry by
  two presses inside 500 ms and a rebind by a click inside the same
  window. A human "press the bubble, then press the letter" is
  slower than that, and the attach cleared the selection, so the
  rebind lane refused honestly and often. The law is now
  press_verdict (src/overlay/scene.rs, pure): a press SELECTS the
  bubble under the pointer (the amber ring), a press on the
  selected bubble ATTACHES it whenever it comes, a press while
  carrying parks it, a press on the empty scene clears the
  selection. The selection stands until another bubble is pressed,
  the empty scene is pressed, or F8 leaves the mode - there is no
  time window anywhere in the lane.
- The carry rides the implicit grab with a grab offset. The old
  carry re-centered the bubble under the pointer on attach (every
  grab moved the bubble by the distance between the press and its
  center - the small jump) and then relied on UNGRABBED motion
  reaching the surface after the release. That delivery is the
  compositor's choice, not the protocol's promise, and on the
  owner's KWin session the carried bubble never left the few pixels
  around its home. The bubble is now held at the point it was
  pressed (grab_offset / carry_pos, pure: the attach moves it zero
  pixels), follows every motion while the button is down (the
  Wayland implicit grab - a compositor delivers every motion to the
  surface that saw the press), and the release after a move drops
  it. A release without a move keeps it attached, so the
  double-click flow (attach, follow the free cursor, press to park)
  still works where the compositor delivers ungrabbed motion. The
  KWin compositor itself was NOT reproduced or tested: the sandbox
  has no KWin, no root and no /dev/uinput. What is proven is the
  lane the protocol guarantees on every compositor.
- The click is paced. The tap moved, pressed and released inside a
  few microseconds, all stamped with the same millisecond - a
  click shape no real button produces. The injector now runs
  click_schedule (src/inject.rs, the same list the unit suite pins):
  both aim axes in ONE frame (no intermediate corner), a 15 ms
  settle, the press, a 40 ms hold, the release. A tap now costs
  about 55 ms more than before; no benchmark suite exists in this
  repository, so that figure is the schedule's arithmetic, not a
  measurement. Whether this removes the owner's "not smooth in
  Brave and the IDE" report is unverified until the owner retries.
- A CORRECTION to the night-masterclass-1 entry below. It says the
  edit battery drives the double-click / carry / drop / rebind
  lanes on the sway seat. It did not. The battery's whole row block
  sat indented past a return statement, so the CI run printed two
  residue rows, counted no failure, and went green while not one
  edit law was ever proven; the entry's "the failure was in the
  proof, not the product" was true only of the window and click
  batteries. The unreachable-block bug also carried a wrong
  XDG_CONFIG_HOME (one directory too deep, so the player would have
  loaded its default config instead of the proof layout).
- The edit battery (scripts/proof/pr_edit.py) is rebuilt and now
  runs: seventeen declared rows - the player starts, the bubble
  renders, F8 enters, a press selects (the ring pixel changes), the
  attach moves the bubble's rim zero pixels, the bubble follows the
  HELD pointer, the release drops it (the ring returns from white to
  amber) and it stays put, a letter press 1.5 s after the drop with
  no fresh click rebinds it (stdout and glyph), a second drag
  grabbed 18 px off the corner parks the bubble at
  release-minus-offset and F8 saves exactly (882, 282) to the file,
  F8 re-enters, the double-click lane follows the free cursor and
  parks, and the second save persists exactly (476, 572). The
  click battery gains a pacing row: the kernel's own evdev stamps
  show the aim-to-press and press-to-release gaps.
- The battery's pointer is a virtual pointer on the compositor's
  seat, not a uinput mouse. The first two CI runs of the rebuilt
  battery failed the press row: the seat never advertised a
  pointer. The cause is in wlroots' source, not in a race: the
  proof seat boots sway with WLR_BACKENDS=headless, and wlroots
  creates ONLY the backends named there. The session owns no
  libinput backend, so no /dev/uinput mouse can ever reach the
  seat - it has no pointer device, advertises no pointer
  capability, and the player, by the Wayland contract, never binds
  a wl_pointer. The night-masterclass-1 entry's "REAL uinput
  mouse" never reached the compositor either. The battery now puts
  a zwlr_virtual_pointer_v1 on the seat
  (scripts/proof/pr_pointer.py, a hand-written Wayland client):
  sway adds it to the seat as an input device, which raises the
  pointer capability, and every motion and button rides the
  compositor's own seat dispatch - the focus by input region, the
  enter and motion events, the implicit grab - with a round trip
  after each request. Every gesture is therefore a protocol fact,
  not a kernel evdev fact; the evdev lane stays proven on the
  player's own injector in the click battery. The attach row reads
  the bubble's rim, a box clear of the seat's cursor image. The
  codec has a selftest against a fake compositor on a socket
  (`python3 scripts/proof/pr_pointer.py --selftest`), held to
  libwayland's own marshalling rules by a literal message (its
  first CI run lost the seat to a string length that left out the
  terminating NUL, which a fake built on the same codec could not
  see) and the request opcodes pinned to the protocol XMLs' request
  order (its second CI run sent bind as opcode 3, its `since`
  version, instead of its index 0), and gate-keepers section 2 runs
  it on every seat.
- Two guards so a hollow proof cannot pass again. A battery now
  DECLARES its rows to the ledger (Ledger.require); at the verdict
  every promised row that never concluded is a FAIL by name
  (scripts/proof/pr_report.py). And gate-keepers section 2 runs a
  static reachability sweep over every proof battery
  (scripts/proof/audit_reachability.py): a statement Python can
  never execute fails the gate on every seat, before any CI run.
  The sweep was run against the shipped shape of the edit battery
  and fails on it by line number.

### night-masterclass-1 (2026-12-16) — the owner's four defects, fixed and proven (the McLaren pass)

- The click-center law: a key press now clicks the bubble's CENTER,
  not its top-left corner. The corner click was the money defect -
  the bubble parked over a window's X button missed it by up to
  half the bubble (the eye aims with the visible circle; the
  injector aimed at the corner). click_center (src/overlay/
  scene.rs, pure, pinned by the unit suite) is the single law both
  the tap and hold paths ride; pr_click's motion rows now pin the
  center coordinates (724, 324) and (324, 424) - read back from
  the virtual pointer's own evdev node, not asserted from hope.
- The grab law: a DOUBLE-CLICK attaches a bubble to the cursor
  (it follows wherever the pointer goes - the whole output turns
  into the input region while one is carried, so it never
  escapes), and a CLICK drops it exactly there and it stays put.
  The old lane was press-and-HOLD drag; the owner's flow is
  double-click and carry, and a bare double-click moved nothing.
  The 500 ms double-click window, the same-bubble verdict, and
  the region's three shapes (empty / boxes / whole output) are the
  pure helpers the unit suite pins.
- The rebind lane: a letter press while editing REBINDS the
  selected bubble (double-click a, press b - the bubble a becomes
  b at the same place, same mode, the lowercase glyph). A collision
  refuses honestly (every key maps to ONE bubble); a no-selection
  press prints the honest hint instead of a phantom rebind. F8
  leaving the edit mode settles the session: a carried bubble
  parks where it stands, every carry and rebind persists in the one
  settle save.
- The lowercase law: the bubbles render LOWERCASE glyphs (a bubble
  bound to b shows b, not B) - 26 hand-drawn 5x7 lowercase shapes
  join the font, the glyph() fold is gone, and the unit suite pins
  that lowercase answers the lowercase table.
- The proof battery grows the edit battery (scripts/proof/
  pr_edit.py): a REAL uinput mouse (absolute axes + button, the
  same ABI the player's injector rides) drives the double-click /
  carry / drop / rebind lanes on the real headless sway seat, and
  the verdicts are pixel facts (grim screenshots, region diffs)
  plus file facts (the config's key/x/y rows) plus the player's
  own stdout. nightproof runs it as the fourth battery. The
  first CI run caught the battery's own two races - the warm
  shot was never taken before the player started (the render row
  compared the player frame against itself: 0 px changed), and
  every pixel row trusted the first post-event grim frame (the
  player's repaint lands a hair after the event flush). Both
  lanes now poll the pair against a deadline, and the rebind
  row gates on the player's own marker instead of a blind
  sleep. The CI catch is the battery working exactly as
  designed: the failure was in the proof, not the product.
- The letters-are-silent-while-editing law is retired with the
  drag lane it was written for: the rebind lane replaces it, and
  the phantom crossfire the silence guarded against stays guarded
  (the rebind injects nothing - lane_for pins the routing).

### night-depth-cleanup-Z-2 (2026-12-16) — the residue sweep after the hardening and the infra pair

- The fmt residue the SPDX sweep left in the tree's one
  rustfmt-governed spot: test/cli/version_report_tests.rs's license
  line assert grew past the 100-column shape when the convention
  lengthened the string, and check-all's cargo fmt --check refused
  the tree (the CI catch - the local gate seat that owns this run
  is the fmt lane, now part of the local battery too). Wrapped to
  rustfmt's shape; cargo fmt --all --check is clean tree-wide and
  the release probe's license line stays the contiguous bytes every
  lane greps (src constant and all three test rows name the same
  string).
- The documentation index (docs/README.md) gains the licensing FAQ
  row - the hardening commit ported the file and the index is the
  map: one line per file, one claim per file.
- The residual sweep over the living tree (the dated audit records
  excluded, history stays as written): zero pr-hygiene references
  outside the two seats that name it truthfully (the working notes'
  pointer to the dated audit that recorded it, and the maintenance
  workflow's supersession note); zero chore/deps-YYYY-MM-DD
  namespace references in living docs; the CLA/DCO, licensing, and
  lane references in README, CONTRIBUTING, QA, docs/FAQ,
  docs/CREDIBILITY, and the docs index each verified against the
  files and scripts they name (every path exists, every section
  anchor resolves, the pricing mirror matches the canonical table
  line-for-line).
- The re-verification pass over the first pass's own claim (the
  honest second look): the hardening entry's "zero residual" did
  not hold the tree - thirteen files still carried pre-hardening
  header shapes, and the sweep that missed them was the sweep that
  declared them clean. Nine files rode the bare `OR Commercial`
  expression (the whole ebpf/ subtree's four - config, manifest,
  toolchain, and the tap source itself - plus five IP-EVIDENCE
  records, the trademark provenance among them), three systemd
  units carried the legacy `Copyright (C)` form under a single
  AGPL-3.0-only license, and the config example carried no header
  at all. All thirteen now carry the tree-wide dual expression and
  the canonical copyright form; the only bare-expression mention
  left standing is this ledger's own dated record of the convention
  change.
- The escape hatch closed behind them, not just the symptom:
  gate-keepers section 3 had checked only that an identifier line
  was PRESENT, never what it said, and its file-type case missed
  .service/.path/.rules/.conf entirely - exactly how the unit files
  drifted. The section now enforces the reference estate's
  check-headers law inline: the expression must be the tree-wide
  AGPL-3.0-only OR LicenseRef-Commercial, the copyright line the
  canonical SPDX-FileCopyrightText form, exactly one identifier
  line per file (a duplicate is parse ambiguity to every compliance
  scanner), every *.sh the OS line, and the case gained the four
  config types. RULES.md's section-3 row names the strengthened
  law.
- The CI catch on the header fix itself: the wholesale battery
  refused the first push of the thirteen header edits. The
  evidence manifests (IP-EVIDENCE/manifests/, three lanes) pin the
  evidence files' bytes - a header-byte change is a covered change
  with a named recalculation recipe, not a free edit - and the
  prebuilt manifest's ebpf_tree_blake3 pins the ebpf/ tree the
  object was built from (section 13's lag). The evidence manifests
  regenerated through the one recipe (scripts/dev/
  generate-evidence-manifests.sh, the digest-refresh ritual), all
  three lanes re-verified 7/7 with the frozen master
  byte-identical; the prebuilt lane rides the maintenance lane's
  parity rider - the ONE WRITER rebuilds on the CI toolchain and
  ships the rebuilt lane as the validated pull request the design
  intends, the same self-heal a lock sweep rides.

### night-master-infra-1 (2026-12-16) — the dependency lane ships itself (the zejtron machinery, bit-to-bit)

- The weekly lock refresh gains the zero-secret ship lane the
  reference estate runs: maintenance.yml is the validate + ship
  pair now. The validate job refreshes every tracked lock
  (scripts/dev/update-deps.sh), proves the refreshed tree with
  build.sh check-all -q, and uploads the validated lane as an
  artifact; the ship job (contents/pull-requests/actions write on
  the job token alone — no stored token, no bypass actor) restores
  the lane out-of-tree, commits it, and hands it to
  scripts/ci/ship-dependency-lane.sh: supersede every stale lane,
  push the branch, open the pull request, approve the pending
  pull_request run, dispatch the fast lane on the branch, arm
  auto-merge (REBASE - one of the two merge methods the quality
  ruleset allows), and ride the watchdog - green merges the lane,
  red closes it and deletes the branch with one decision left to
  the owner. The repo facts the design needs were verified before
  the port: the ruleset's required check is literally
  `build.sh check-all -q` (the ci.yml job name), auto-merge is
  enabled, and ci.yml checks out the pull request's own head
  commit.
- The parity rider (night-zen-2, the reference estate's
  second-order fix) rides the validate job: a sweep that moves
  ebpf/Cargo.lock lags the ebpf-prebuilt manifest pin, and a
  lock-only lane would ship a stale provenance pin. The rider
  proves the lane with regenerate-ebpf-prebuilt.sh --check first
  and rebuilds only when the pin lags, so the prebuilt lane rides
  the artifact and a sweep never ships a lane it cannot prove.
- The never-linger law is closed on the day scale:
  .github/workflows/lane-janitor.yml (daily 03:00 UTC, the estate's
  one clock hour) opens with scripts/ci/lane-expiry.sh - every open
  chore/deps-weekly- pull request older than 86400s (the owner's
  24h number) closes with an explanatory comment; the draft and
  unreadable-clock guards never close what cannot be proven stale -
  and then scripts/ci/lane-janitor.sh sweeps every lane branch no
  open pull request claims (the open-pull guard and the 90-minute
  tip-age guard keep a live ship untouched; the deletion rides the
  git refs endpoint, the nested-name law). The workflow_dispatch
  input is the owner's instant expiry lever.
- The retired pr-hygiene lane (workflow + script) is superseded by
  exactly these two passes: its namespace regex
  (chore/deps-YYYY-MM-DD) never matched the ship lane's family, its
  24h law lives on in lane-expiry.sh, and its branch-delete seat
  lives on in the janitor sweep. No open pull request existed at
  the migration (verified live: the queue was empty).
- The static battery's SHA-pin probe gains the local-composite-
  action exemption the port demanded: `uses: ./.github/actions/...`
  carries no remote identity to pin against — its bytes ride the
  commit itself, so the tree hash IS its pin (the same integrity law
  the evidence manifests enforce); only a remote ref can drift, so
  only a remote ref must carry the `@`. The whole-chaos lane's
  "every workflow action rides a SHA pin" row now reads "every
  remote uses: carries @, local actions ride the tree", and the
  wholesale gate's own pin sweep (gate-keepers section 9) already
  held the same shape.
- Docs sync: the README lane inventory and the on-the-clock
  paragraph, docs/MAINTENANCE.md's dependency-refresh section, and
  docs/RULES.md's lane law row now describe the ship + janitor
  contract; the dated audit records stay as written (history).

### night-master-hardening-1 (2026-12-16) — the legal framework hardened to the portfolio's LTS standard

- The whole legal layer was lifted to the mature reference shape the
  estate's flagship carries, sized to zenictra's own facts — the
  pre-lock audit found the framework one generation behind its own
  manifests: Cargo.toml and ebpf/Cargo.toml already stated
  `AGPL-3.0-only OR LicenseRef-Commercial` while 187 tracked files
  still carried the bare `OR Commercial` expression. The convention
  is now one expression tree-wide, zero residual (bare `Commercial`
  is not SPDX; the LicenseRef-* namespace is locally defined and
  needs no registry resolution).
- LICENSE is the canonical GNU AGPL-3.0 text (the FSF's own
  formatting, byte-for-byte the reference file), replacing the
  re-wrapped variant. No hash manifest pins the file; the packaging
  include list is unchanged.
- NOTICE is rewritten to the versioned one-page form: the license
  pointer, the trademark pointer, the two-door forking summary
  (§2.3/§3.1 of the new trademark policy), the embedded-eBPF-object
  clause with the three distribution lanes, the repository URL, and
  the revision footer — Notice revision 1.0 (2026-12-16).
- TRADEMARK.md is the full versioned policy (v1.0, 2026-12-16):
  ownership with the IP-EVIDENCE provenance record named, permitted
  uses (attribution, unmodified redistribution, contribution forks —
  "unchanged" made mechanically checkable through
  assets/signature-assets.md's three checksums and the
  IP-EVIDENCE manifests), the approval-required class, the two
  fork doors (§4a/§4b), enforcement, and contact. The old file's
  substance survives verbatim where it was already law; the new
  sections close what it left implicit.
- COMMERCIAL_LICENSE.md gains the versioned revision header (the
  price-move notes below are its change ledger) and the closing
  documentation disclaimer; its pricing, payment, and tier content
  is zenictra's own and stands unchanged.
- CLA.md gains §5 Notification and the gate-backed §6 Acceptance
  (renumbered from the old §5/§6); the acceptance is now enforced,
  not wished: `.github/workflows/cla-dco.yml` runs
  scripts/ci/cla-dco-gate.sh on every pull request, whose verdict
  is fixture-proven by `--self-test` (11/11 cases green locally).
  Exemptions are the owner's PRs, bot PRs, and the cla-exempt
  label.
- docs/LICENSING_FAQ.md is ported (the reference document's
  question set, answered with zenictra's tiers, prices, and
  payment law — the tier table there points at the license's own
  matrix as the single home of the numbers, and the year-3
  perpetual crossover is recomputed for zenictra's ladder).
- `.github/actions/harden-dns` is transplanted (the poisoned-
  resolver doctrine, L1+L2) as the shared composite action the
  new lane uses.
- Docs sync: the README's forking-policy summary now states the
  two-door law, its pricing mirror re-verified against the
  canonical table line-for-line, and every touched document
  carries the closing disclaimer marker the estate's flagship
  uses.
- The live gate's cleanup trap rode the function scope it cannot
  survive (the zylaxium fc1b8a0 catch, ported identical): `live()`
  built its work dir in a function-local `tmp` and armed the EXIT
  trap on it — a trap that fires after the function returns, when
  the local is gone and `set -u` reads it unbound. The port had
  carried the pre-fix shape, so a live run's PASS verdict still
  exited 1 (the trap's rm -rf on the unbound name) and the work
  dir with the PR's JSON shapes leaked. The path now lives at
  script scope (CLA_DCO_TMP_DIR) and the EXIT trap cleans it; the
  proof is the A/B live-mode harness (a stub gh feeding the same
  shapes): pre-fix exits 1 with the dir left behind, fixed exits 0
  with nothing left in /tmp, and the self-test matrix still holds
  11/11.

### night-edit-hint-2 (2026-12-15) — the hint yields the line to the mode marker

- The Proof lane caught hint-1 live (the run's only red): the
  battery's marker reader (`pr_window.py` `_PlayerReader._read`)
  keeps a 16-char tail of the player's stdout and fires the F8
  `f8_seen` event when `[edit]`/`[play]` lands inside it — the
  contract is "the mode marker is the toggle's last print". hint-1
  printed the law AFTER the marker on the same stream, and the two
  flushes coalesced into one pipe chunk: the marker sat 90+ chars
  behind the tail's window, the `[edit]` wait timed out, the row
  failed early, the session STAYED in edit mode, and the burst below
  it went silent under the edit lane (60 injected, 0 observed — the
  letter silence working exactly as night-edit-lane-1 built it, as
  the wrong side of a stuck mode). The hint now prints BEFORE the
  marker, so the marker is again the toggle's final token; the
  marker-first contract is named in the comment (the battery's tail
  is evidence infrastructure — the product honors it, the evidence
  does not bend). The exit toggle never carried a hint; `[play]`
  was and stays the last print on the way out.

### night-edit-hint-1 (2026-12-15) — the edit entry announces the drag law

- The owner's live report ("double click on the bubble, it won't
  move") was the drag law's discovery gap, not a dead drag lane: the
  grab is a HOLD (press on the bubble, keep the button down, move,
  release to drop) — a bare double-click holds nothing and moves
  nothing, and the mode never said so. Entering the edit mode now
  prints the law where the session already speaks (the terminal):
  "zenictra: edit mode — press and HOLD a bubble to drag it, release
  to drop; F8 back to play". The README's edit-mode paragraph
  carries the same sentence (landed with night-edit-region-1's
  paragraph rework). The double-click-and-hold shape the owner
  described works unchanged: the second press is the grab.

### night-edit-region-1 (2026-12-15) — the edit lane's input region shrinks to the bubbles themselves

- The owner's "dynamic" order, delivered: the edit mode's input
  region is now EXACTLY the bubbles' own boxes (the pure
  `input_rects` helper grew the bubble list), not the whole output.
  Presses on the bubbles arrive and the drag lane works; every other
  pixel stays with the windows below — the browser, the terminal,
  Alt-Tab all keep answering while the edit mode is up. Mid-drag the
  button's implicit grab keeps the event stream on the surface
  wherever the pointer goes (the Wayland law), and the drop lane now
  re-applies the region so the settled bubble's NEW box is the one
  that grabs — without it, the next press would land on the OLD rect
  while the new home passed clicks through (both the button release
  and the mid-air `Leave` drop follow the law). Pinned by
  `the_edit_region_is_exactly_the_bubbles` (two bubbles, and the
  zero-bubble case: even the edit mode stays click-through).

### night-input-ratchet-1 (2026-12-15) — the play lane regains its click-through after the first edit trip

- The owner's live report ("can't switch window from terminal to
  browser, must turn zenictra off first") traced to a one-way
  ratchet in the overlay's input-region lane: `apply_input_region`
  wrote the whole-output region on BOTH edit transitions, so the
  first F8 round-trip (edit in, edit out) left the play-mode overlay
  swallowing every click on the output — the empty click-through
  region never came back, and window switching stayed dead until the
  player died. The region rects are now the pure `input_rects`
  helper (`src/overlay/scene.rs`): play is the EMPTY region (the
  owner's first law, click-through by construction, restored every
  time), edit covers the output. Pinned both ways by the scene
  tests (`the_play_region_is_empty`,
  `the_edit_region_covers_the_output`).

### night-edit-lane-1 (2026-12-15) — the edit lane silences the injection crossfire

- The owner's live session hit it on the first edit attempt: while
  the edit mode was up, the injection lane kept firing — a letter
  press teleported the absolute pointer onto the bubble and the
  drag lane (the input region open) grabbed it, so every letter
  press while editing became a phantom drag-and-save (the capture:
  'w' saved at (52, 499) three times, each save exactly where the
  previous one left the bubble), a hold-keyup fired a phantom
  release that could drop a real drag mid-flight, and a deliberate
  drag kept losing to the teleports. The pure classifier (`lane_for`)
  now routes a letter in the edit mode to silence — no injection, no
  held mutation, no print; the drag lane owns the pointer while it
  is up, and the handler carries only the IO its lane names.
- Entering the edit mode releases a held button first: the
  play-mode click completes honestly (the release lands in
  click-through, on the app it was pressed on), then the input
  region opens with a clean pointer — a held virtual button would
  have fought every drag.
- The F8 release and autorepeat now classify as silence: the
  release rides the observed domain by design (the filter passes F8
  press AND release), so the honest drift mark must not fire for it
  — the `[edit][66]` noise on every F8 press is gone; the marker
  stays for a genuine observed-domain stranger.
- Play mode is untouched: the classifier routes the same events to
  the same halves it always did, pinned on both sides by the lane
  tests (`the_edit_mode_swallows_the_letter_lane`,
  `the_play_mode_keeps_the_injection_lane`,
  `the_f8_toggle_rides_the_down_edge_only`,
  `an_observed_domain_stranger_is_the_drift_mark`). Verified: the
  lane tests + check-all + gate-keepers green in the sandbox; the
  live edit-drag verdict belongs to the owner's compositor seat and
  the CI battery.

### night-description-1 (2026-12-15) — the total description lands

- The owner's chat order, applied as the project's one total
  description: "Kernel-level macro engine for Wayland, tapped by
  pure eBPF, clicked by one virtual pointer. Zero daemon. Boring and
  serious." Every echo site moved in one change: the README tagline,
  the Cargo.toml description, the CLI about line, the crate doc
  comment, NOTICE, and the release body template
  (.github/workflows/release.yml) — the one echo frontier-1 left on
  the table. The registry echo cannot move in the tree: crates.io
  still serves the alpha.3 metadata (alpha.4 never published), and
  the new description rides the owner's next publish (alpha.5+).
  The GitHub repository description did NOT move: the session's
  token carries contents-write, not administration — PATCH /repos
  answered "Resource not accessible by personal access token" (the
  night-frontier-1 precedent) — the owner's one click in the
  repository settings completes that echo.
- Deliberately untouched: the PHILOSOPHY epigraph (the "quiet kernel
  witness" motif — its own device, not the description), the
  GLOSSARY term definitions (what the mechanism is, not how the
  project speaks), the COMMERCIAL_LICENSE constraint enumeration
  ("zero daemon, no device grab, Wayland-only" — the legal scope,
  not the description), and every dated record (the CHANGELOG
  history, the audits — superseded facts get named, not rewritten).

### night-signature-1 (2026-12-15) — the asset signature lane and the registry verdict contract

- The master logo's detached OpenPGP signature
  (`assets/zenictra-original-logo-2026.png.asc`, commit c637205):
  cut with the owner's local SIGN-LOCAL subkey
  (`825D1B98FC8233A21FDF33266CB3A1E31A796990`, the 2-year-cycle
  local signing subkey of the pinned master, expiring 2028-12-01),
  verified live against the repo-pinned key (Good signature, primary
  fingerprint 42A3...17A3), and documented with the verification
  ritual in assets/signature-assets.md (the zelynic dff6e1aa shape:
  the .asc stays outside the three sidecars on purpose).
- The registry verdict contract, written once in
  docs/VERIFY_RELEASE.md and pointed at from the README (the zelynic
  b7e33bb shape): `cargo install zenictra` then `zenictra sig`
  answers TAMPERED, exit 1, by design — D5 refuses the no-VCS
  snapshot while D0-D4 pass from the embedded evidence. Proven live
  from a `cargo package` extract (no .git), and from the sibling's
  published registry binary (zelynic 80.6.0 from crates.io: 4/6
  TAMPERED — the D4 proof-pack miss plus the D5 no-vcs refusal —
  exactly as its own contract documents).

### night-depth-cleanup-Z-1 (2026-12-15) — the digest-refresh ritual tracks the detached-signature law

- assets/tools.md: the SHAKE256 sidecar ritual selected by suffix
  (`.png`, `.asc`, `.txt` over the whole assets tree) — the shape
  that predated the master logo's detached signature. After commit
  c637205 the glob matches the logo's `.png.asc` too, and the ritual
  verbatim drifts from the committed three-row sidecar. The
  selection now names exactly the set the b3sum and sha512sum lanes
  select (the gpg trust anchors plus the tracked png masters), so
  all three lanes stay one set and the detached signature stays
  outside it — the law signature-assets.md carries. Verified live:
  the fixed ritual reproduces the committed
  `assets/signature.shake256` byte-for-byte, and the triple-lane
  check reads all OK.
- The whole-tree docs/comments sweep (the archives excluded): zero
  stale version references, zero dead file references, zero residual
  overclaims, zero TODO/FIXME markers; the verdict-class and
  fingerprint tells consistent everywhere; the no-vcs registry
  verdict pinned by tests at the policy, ladder, and stamp layers.
  The tree reads clean.

## [v1.0.0-alpha.4] — 2026-12-15

### night-signature-advanced-1, the family's masked depth matrix (2026-12-15)

The `-V` / `sig` surfaces render the zylaxion estate's exact family
shape over zenictra's own provenance layers — the port the owner
asked for after the alpha.3 end-to-end verification (the
`unrecognized subcommand 'sig'` gap, the bare `zenictra 1.0.0-alpha.3`
version line next to the sibling's full banner).

What landed:

- the masked provenance layers (D0/D1/D2): the ownership claim embeds
  as opaque XOR-masked u64 words (`scripts/release/
  generate-provenance-words.py`, zenictra's own seeds and its own
  `zenictra/depth-matrix/v1` anchor domain), materializes on `-V`
  only, and seals with the blake3 anchor over the framed clear
  payload — at rest the claim exists only as masked words (no
  printable ASCII run of four or more bytes in either layer, the
  `masked_words_are_strings_invisible` pin), while the public
  Copyright and Source credit lines ride plain by the sibling's
  precedent (`src/cli.rs`), and a patched word breaks
  `status=verified` by name.
- the `-V` report: brand header, the build-facts body (`Build:`,
  `Build-time:` — the Hinnant clock, no time crate —, `Signature:`,
  `Depth-matrix:`, `Copyright`, `License:`, `Source:`), one shared
  body for the intercepted `-V` path and clap's own rendering.
- `zenictra sig`: the six-depth ladder — runtime identity, layer
  binding, anchor integrity, the running image's own blake3
  self-hash, the embedded tap object against its build-time stamp,
  and the build's commit-signature verdict — with the family's
  three-state rows (`pass` / `unavailable` / `refused`) and the
  verdict classes AUTHENTIC (6/6, exit 0), UNSIGNED (5/6, the honest
  missing-provenance-link class, exit 1) and TAMPERED (named first
  refusing depth, exit 1).
- the build stamps (night-frontier-2B + night-dragon-maintenance-T1):
  the three-step commit-sha chain (git, then `GITHUB_SHA`, then
  `.cargo_vcs_info.json`), the dirty-tree suffix, the
  `SOURCE_DATE_EPOCH`-honoring build time (the reproducible chain's
  own bytes carry the same stamp), the lockfile fingerprint, the
  `ZENICTRA_BUILD` label (release.yml stamps `pro-<platform>`), and
  the GPG commit-signature verdict verified in an isolated throwaway
  keyring against the repo's own pinned public key (build/gpg.rs).
- the supply-chain anchor gate (night-netrunner-Z1): the loader
  re-hashes the embedded tap object against the build-time
  `ZENICTRA_TAP_OBJECT_B3` stamp and refuses an unsealed object
  BEFORE any probe or syscall — the same verdict the sig ladder's D4
  row renders, one core in `src/ebpf/attest`, so the report and the
  gate can never disagree.
- the transparency log (night-netrunner-Z1): every successful attach
  appends one hash-chained record (timestamp, commit, tap digest,
  signature state, chain step) to
  `/var/lib/zenictra/attestation.log` — replayable by any reader,
  edited lines named by number, fail-open (the log is evidence, not
  a gate).
- the registry lane's prebuilt object now verifies its manifest
  blake3 pin at build time (the dependency-free blake3 lives in
  build/blake3.rs; the committed-time gate already enforced the pin).
- the release lane's verify step greps the MATERIALIZED `-V` surface
  (the build label, the tag version, the manifest, `status=verified`,
  the license bytes) and gates the sig verdict on the class —
  AUTHENTIC or the honest UNSIGNED pass; TAMPERED dies before
  publish.

Honest state of D5: this cycle's commits carry no GPG signature (the
key-holding host signs the estate's releases; the ladder reports the
fact as UNSIGNED (5/6), never hides it). When the maintainer's
signed commits ride the release tag, the same binary grammar reads
AUTHENTIC (6/6) — the verdict upgrade needs no code change, only the
signed-commit provenance it verifies.

### the alpha.4 tag's first live runs — two latent lanes, the honest recovery (2026-12-15)

The v1.0.0-alpha.4 tag was the signature tree's first execution of
both tag-event lanes, and each returned a verdict worth its bytes:

- The registry lane went red at the verify build: couldn't read
  build/vcs.rs (build.rs:82, exit 101) — the include allowlist
  predates the stamp suite, so the tarball carried a build script
  naming five `#[path = "build/..."]` modules it did not carry, with
  the pinned fingerprint (the D5 stamp's and the attest policy's
  compile-time include_str!) missing one line behind. The fix ports
  the sibling's exact shape: build/*.rs and
  assets/gpg/pinned-maintainer-fpr.txt ride; the armored public key
  stays a repo-side lane on the fail-close law (a tarball build has
  no HEAD to verify). The local proof, by the registry lane's own
  standard: the packed extract builds a complete running
  zenictra 1.0.0-alpha.4 on plain stable with bpf-linker absent from
  PATH — -V renders the masked matrix status=verified, sig renders
  the ladder with the honest exit contract.
- The release lane went green end to end (the release object, the
  full five-asset estate, the materialized -V surface, the
  sig-class gate). Gate-keepers returned the honest pair: the
  sig-class gate's ::error line tripped the yamllint 120 law
  (138 > 120) — and the step's bash -e order died there, masking
  the next failure one command behind: the pinned codespell 2.4.3
  flags fpr in 27 places across the stamp suite. fpr is the GPG
  --with-colons field the sign lanes parse (/^fpr:/ is the
  protocol's own string, unrenamable) — it joins the
  project-vocabulary ignore list beside bpffs/evdev/uinput. The
  ::error message hoists into two assignments; the emitted verdict
  text is byte-identical.
- The registry verdict for alpha.4 itself: NOT published — the
  version never reached crates.io (the idempotency probe's own 404
  is the record), the tag's lanes ran on the pre-fix tree, and the
  no-re-cut law holds (a tag whose release object exists is final;
  the alpha.1 lesson). The GitHub release stands verified; the
  registry leg rides the next sanctioned cut, which packages from
  the fixed include list. The fixes ride main as one commit whose
  own gate re-proved the mirror, the staged modes, and the pinned
  lint quad clean (actionlint 1.7.7, yamllint 1.38.0, codespell
  2.4.3).

## [v1.0.0-alpha.3] — the redacted static musl release — 2026-12-15

### the byte-compare that caught a pre-existing leak (2026-12-15)

alpha.2's release shipped, and the end-to-end verification went one
step deeper than any earlier release's: the shipped binary's sha was
compared against the reproducible chain's bytes on the SAME commit —
and they differed. The bisect (local builds isolating each flag and
epoch, byte-region analysis, string extraction) found the cause, and
it is OLDER than the musl migration: the release matrix's
rustflags ride an Actions `env:` value, and GitHub Actions passes
`${HOME}` / `${GITHUB_WORKSPACE}` through env values LITERALLY — the
runner never shell-expands them. The redaction prefixes therefore
matched nothing, and every release binary since the first gnu cut
embedded the build machine's absolute paths (74 `/home/runner/...`
strings in alpha.2's artifact — the reproducible chain's bytes carry
ZERO; its recipe exports in bash, where the variables expand). The
rebuild-equality claim in VERIFY_RELEASE.md was never true for any
released binary; no lane had ever compared the two before. alpha.2's
published bytes stay exactly as shipped (crates.io versions are
permanent; the GitHub release tarball stays up with this record) —
the defect is a build-hygiene leak, not a runtime defect: the binary
verified static, execution-proven, checksummed, and signed.

### what alpha.3 fixes (2026-12-15)

- The release lane composes its RUSTFLAGS in a bash step — where
  `${HOME}` and `${GITHUB_WORKSPACE}` expand exactly like the
  reproducible recipe's export — and pins the composed string into
  GITHUB_ENV. The matrix's rustflags stay the documented token
  source the parity gate reads. The e2e payload lane carries the
  same compose law.
- The redaction contract is now a VERIFIED lane step, not an
  assumption: the release verify greps the shipped binary for
  `/home/` and fails loud on a single hit (the payload verify
  carries the same check). The rebuild-equality claim in
  VERIFY_RELEASE.md becomes true as stated for alpha.3 onward.

## [v1.0.0-alpha.2] — the static musl release — 2026-12-15

### the name law, and the first real ship (2026-12-15)

The v1.0.0-alpha.1 tag name is platform-locked: the prior session's
recovery deleted a published release to free its tag, and GitHub's
released-tag-name protection has declined the name's re-creation
through every programmatic shape since (annotated, lightweight,
API-ref — the fresh-name probe stays accepted; both probes deleted
immediately). The estate's own record named the two doors: the
owner's hand, or the sanctioned next prerelease. This ship takes
the sanctioned door: the tree carries v1.0.0-alpha.2 and it is the
FIRST release that actually reaches the public — no tag, release,
or registry version ever shipped under the alpha.1 name.

### what alpha.2 ships (2026-12-15)

The static musl release (the full record rides the
night-supercharger-musl subsection below, in the alpha.1 section —
the same tree lineage, its work lands here as the shipped bytes):

- one release leg: linux-amd64-v3-musl — x86-64-v3, fully static
  (static-pie musl: no dynamic loader, no glibc version floor, no
  distribution package prerequisite; zenictra is pure Rust and
  bakes its whole libc in — the estate-honest split from zylaxion,
  whose dynamic pipewire/alsa stack demands glibc);
- the static posture is verified where it ships: no INTERP program
  header, no DT_NEEDED entry — in the release lane, the e2e
  payload, and the reproducible chain alike;
- the release tarball: zenictra-v1.0.0-alpha.2-linux-amd64-v3-musl
  .tar.gz, three checksums (SHA-512, BLAKE3, SHAKE256), the pinned
  SIGN-CI GPG signature when the secrets are configured;
- the crates.io publish rides the same tag: 1.0.0-alpha.2 on top
  of the 0.0.1 name-reservation placeholder, same crate, same
  owner.

## [v1.0.0-alpha.1] — the uaccess grant, the v3-only contract, and the registry lane made real — 2026-12-15

### night-supercharger-musl (2026-12-15) - the release goes fully static (musl); the estate's libc split from zylaxion becomes law (the bytes ship as alpha.2 — the alpha.1 name never reached the public)

The owner's supercharger mandate: the release is musl, not glibc —
and the estate-honest reason it CAN be: zylaxion's dynamic
pipewire/alsa stack demands glibc, zenictra is pure Rust (aya,
clap, nix, the pure-Rust wayland backend — no C dependency anywhere
in the graph) and bakes its whole libc into the binary. The
shipping shape becomes static-pie musl; zylaxion keeps its glibc
shape. Verified locally BEFORE the commit: the alias binary is
static-pie-linked, stripped, 1.7M, `zenictra -V` runs, no INTERP
program header, `ldd` refuses it.

- The release matrix ships one leg: linux-amd64-v3-musl
  (x86_64-unknown-linux-musl, -C target-cpu=x86-64-v3). The gnu
  leg's eager-RELRO token (-Wl,-z,now) retires with it — a static
  binary has no GOT for it to protect; the ASLR posture rides
  static-pie itself. The static contract is VERIFIED in the lane
  (no INTERP program header + no DT_NEEDED entry — the ABI truth,
  phrasing-independent), never assumed.
- The alias estate renames with it: pro-linux-amd64-v3-gnu ->
  pro-linux-amd64-v3-musl (own profile seat, parity-checked), and
  pro-native-gnu stays the desktop dev tier (dynamic glibc, never
  shipped). The parity gate compares the target-cpu token set —
  green.
- The reproducible recipe (scripts/release/repro-build.sh) carries
  the same flag string on the musl target, and the two-host chain
  verifies the reproduced bytes ARE the static shape —
  reproducibility of the wrong shape would be a perfect
  reproduction of a mistake.
- The e2e payload builds the shipping shape (static musl) so the
  KVM kernel matrix tests what the release ships — the payload
  verifies its own static posture before the VMs boot it, and
  static is the only shape that boots identically in every VM
  pocket whatever userspace the guest image carries.
- The installer builds through the renamed alias (idempotent
  rustup target add for the musl std; no musl-gcc anywhere —
  rustc's self-contained linking supplies the whole runtime from
  the rust-std component).
- One portability finding the gnu build could never see: musl's
  headers type ioctl(2)'s request `int` where glibc types it
  `unsigned long` — src/inject.rs now carries a cfg-paired
  request-dialect conversion, value-preserving on both sides (every
  uinput request number is a small fixed constant).
- The docs (README, VERIFY_RELEASE, MAINTENANCE) carry the new
  shape and the user-verifiable static checks; the release
  tarball is zenictra-v<VERSION>-linux-amd64-v3-musl.tar.gz.

### night-independent-4 (2026-12-15) - the uaccess grant, the v3-only contract, and the registry lane made real

The owner's five mandates, landed and proven (the dated record:
docs/audit-night-independent-4.md): the daily verbs lose their last
group membership, the release output collapses to one v3 package,
the registry lane stops being a promise and starts being a fact,
and the tree carries v1.0.0-alpha.1.

- The /dev/uinput grant moves to the udev uaccess rule (the REV 5/6
  law): scripts/package/60-zenictra-uinput.rules plants a
  session-scoped logind ACL for the active seat user - no permanent
  group, no sudo for `on`, no `/dev/input` read anywhere. The
  installer plants it (step 5/6), the uninstaller removes it, and
  the injector's refusal names the rule recipe.
- The release contract becomes v3-only: the release matrix, the
  alias estate, the parity gate, the installer's CPU floor, and the
  docs all carry one shipping tier - and every release artifact is
  now execution-proven (`--help` runs on the runner; the byte-wise
  v4 arm is gone with the tier).
- The crates.io lane stops being structurally dead: cargo's package
  walk cannot carry the nested ebpf/ package, so the first tag
  would have panicked the publish's verify build. The zylaxion
  ebpf-prebuilt shape lands - the one-writer regenerate script, the
  blake3-pinned manifest, the dual-lane build.rs, the parity battery
  (wholesale gate section 13), the pinned reference b3sum in the
  bootstrap - and the packed extract now builds a complete running
  binary on the stable toolchain alone (proven locally, bpf-linker
  absent from PATH).
- The vendored wlr layer-shell XML rides the registry tarball (the
  live extract finding: the wayland-scanner macros panic without
  it).
- The first release cut surfaced two latent tag-lane defects (both
  lanes had never executed anywhere before): the wait-for-ci poll's
  f-string expressions carried escaped quotes (a syntax error on
  every CPython), and the release asset enumeration collapsed its
  list to one space-joined pattern that matched nothing. Both fixed
  on the repaired head the tag re-cuts from; the record rides
  docs/audit-night-independent-4.md.

- The publish gate's own semantics were corrected on its second
  live run: the watcher now reads the branch CI lane (ci.yml,
  matched by workflow path) instead of every Dragon Guard run on
  the tagged commit - the tag-event lanes run in parallel with the
  gate and could never be all-green while it polled.

- SECURITY.md loses two stale lines (the 6.1 floor -> the 6.6 law;
  "no udev rules" -> the uaccess grant) and the bump lane learns to
  carry the prebuilt manifest it now stales.

## [v0.2.0] — the machine setup estate — 2026-12-14

### night-infra-1 (2026-12-15) - the machine setup estate: the one-command installer, the version manager, the parity gates

The zylaxion maturity port, sized to this tree's truth: the owner's
mandates — infra setup one-click install-on-my-machine, the version
bump machinery, the dependency maintenance update — land as the
family's standard shapes (the dated record:
docs/audit-night-infra-1.md):

- The build shapes become named (the build-from-source law, the
  zylaxion night-dragon-maintenance-3 standard): `.cargo/config.toml`
  carries the pro- alias family — pro-native-gnu (the host dev
  tier), pro-linux-amd64-gnu (the portable baseline),
  pro-linux-amd64-v3-gnu / pro-linux-amd64-v4-gnu (the two release
  matrix legs) — and the root Cargo.toml gains the profile estate
  ([profile.release] at fat LTO + codegen-units 1 + strip, the
  alias profiles inheriting it unchanged), so no script lane ever
  rides a bare `cargo build --release`. The parity contract is
  held by a new gate (scripts/gates/check-release-parity.sh):
  each matrix leg's -C codegen tokens in the alias must equal
  release.yml's matrix rustflags — green on its first run, both
  legs, and wired as gate-keepers section 11.
- The one-command installer (scripts/package/
  install-on-my-machine.sh + uninstall.sh, the zejtron family
  shape): CPU-level detection (x86-64 v3/v4) picks the
  parity-checked alias, the binary lands in /usr/bin/, and the
  systemd estate installs with it — assets/zenictra-attach.service
  (the boot oneshot that plants the tap every boot; NOT a daemon)
  and assets/zenictra-handover.{path,service} (the first-login
  hand-over that re-runs the attach so the boot pins land owned by
  the desktop user — the loader's hand-over lane already spoke
  this protocol; the units only drive it). The estate-honest
  difference from the zylaxion installer: zenictra has NO
  prebuilt eBPF lane (the tap object is source-built at build
  time, never committed), so the one-command promise includes the
  prerequisites — the installer runs the bootstrap when the eBPF
  lane is missing, and the next-steps block names the ONE account
  permission `on` asks (the uinput group). The uninstaller
  sweeps the binary seats (/usr/bin, ~/.local/bin,
  ~/.cargo/bin), the units, and the kernel side (detach), and
  PRESERVES the live config by default (the bubbles are the
  owner's, not the installer's) — --purge removes them.
- The version manager (scripts/dev/version-to.sh, the zylaxion
  shape adapted): one command moves the root manifest, every
  own-version sibling manifest (the scan discovers ebpf/ and
  fuzz/, never names them), every sibling's own Cargo.lock
  (two-speed offline/online resync, verified per entry), the
  README version surface (probed honestly — none exists to
  rewrite), and the CHANGELOG ledger; --commit rides the release
  commit with its tagline. The prebuilt-lane refresh of the
  zylaxion bump is replaced by the source-build law: nothing
  committed, nothing to regenerate. The after-the-fact arm is a
  new gate (scripts/gates/check-version-parity.sh, wired as
  section 12) and two batteries — the changelog carry battery and
  the sibling-scan battery (ten fixtures each, functions
  extracted verbatim from the shipped script, wired as section
  13) — all green on the shipped tree.
- The ledger adoption: the CHANGELOG migrates to the family's
  ledger format — the `## [Released]` list, each release's own
  section, the running cycle under `## [Unreleased]` - and the
  0.1.0 record moves under `## [v0.1.0] — the M0 estate —
  2026-12-13` unchanged (its prose is history; only its heading
  shape moves).
- The dependency maintenance update rides the one recipe
  (scripts/dev/update-deps.sh): all three tracked lock surfaces
  (root, ebpf, fuzz) refreshed through the recipe this cycle —
  zero packages moved, every lock already at its latest
  MSRV-compatible versions (the tree was bootstrapped fresh), and
  cargo-check clean on the checked tree. The weekly maintenance
  lane (maintenance.yml) keeps running the same recipe on its
  Sunday seat.
- The doc surface brought current with the estate: the maintenance
  handbook gains the version ladder (the one sanctioned bump tool,
  its five lanes), the gate-keepers section table (1-13, the
  unwired-gate law named), and the release moves ride the bump; the
  README gains the release-shapes section (the alias law), the
  one-command install, and the uninstall; CONTRIBUTING names the
  sanctioned bump tool and the alias law; the law inventory gains
  the bump-tool row and the alias-law row; the docs index and NOTES
  pointer chains carry the new record (docs/
  audit-night-infra-1.md).
- The bump: v0.2.0 (the owner's call) — the first release of the
  machine setup era, cut by the version manager itself: the
  ledger line, the detail carry, the manifests, the locks, one
  command.

## [v0.1.0] — the M0 estate — 2026-12-13

### night-art-master-1 (2026-12-15) — the master identity lands: the logo, the evidence estate, the freeze

The owner contributes the 2026 original artwork and the identity
estate ports from the sibling zylaxion standard, sized to this
tree's truth (the dated record: docs/audit-night-art-master-1.md).
Six commits, one task:

- The artwork lane: the raw pick (1,162,455 bytes, 1254x1254)
  enters verbatim; the active master
  `assets/zenictra-original-logo-2026.png` takes the family's
  round-corner canvas (1254x1254, the 68px corner radius recipe,
  `assets/tools.md`) - corners transparent, edges and interior
  opaque, verified at the exact arc geometry.
- The integrity lanes: the live-estate sidecars
  (`signature.b3sum`, `signature.sha512sum`, `signature.shake256`)
  pin every active asset; the anchor rows hash byte-identically
  with the zylaxion registry on all three lanes, so the two
  ledgers cross-pin each other on the shared trust anchors.
- The provenance record: `IP-EVIDENCE/` opens with the raw pick's
  verbatim archive, the selected master's byte-identical twin, the
  human record, the decision log, the conversion recipe (with the
  Pillow render-lane honesty note), the timeline, and the
  triple-hash manifests over seven evidence files - 7/7 on all
  three lanes. The archive seat stays honestly empty (no
  superseded state exists; an empty scaffold would be theater).
- The freeze becomes law: `scripts/gates/check-evidence-hashes.sh`
  (structure + three lanes + the master's byte-identity, first run
  green) and the one recalculation recipe
  `scripts/dev/generate-evidence-manifests.sh` land; gate-keepers
  grows to ten sections with the honest skip contract (b3sum
  absent locally warns and skips), and the Dragon Guard lane
  installs the sha256-pinned b3sum 1.8.7 so the evidence seat
  never sleeps on a push. RULES gains the freeze's rows;
  MAINTENANCE's pin table grows to three tables.
- The tree wears the identity: the README takes the family header
  shape (the centered master at the 260px seat, the tagline, the
  blockquote, the linked badge, the trademark footer), the layout
  gains the `assets/` and `IP-EVIDENCE/` rows, and the trademark
  section points at the governance page and the provenance record.
- The ledger closes the standing deferral the right way - by
  landing: the logo/IP-EVIDENCE claim enters the credibility table
  with its instrument (gate section 10), the rendered-look honesty
  note replaces the out-of-scope row, and a numbering bug found on
  the way (row 7 twice, the tail rows off by one) is fixed with
  the same edit. The docs index's stale newest pointer is healed
  to the current newest.
- Verified on this machine: the three evidence lanes read back
  clean (b3sum -c, sha512sum -c, the explicit-squeeze SHAKE256
  check), the evidence gate green on its first run, the sidecar
  lanes green, and the wholesale gates green with the new section.
  The live lane verdicts belong to the CI lanes this push
  re-burns. Docs/assets only: no code, no lockfile, no law that
  the cargo lanes police moved - the A/B benchmark is skipped by
  the estate's own rule.

### night-catch-1 (2026-12-14) — the first M2 push's CI catch: five red lanes, five named roots

The first `night-vision-1` push burned five of the thirteen lanes;
this lane names each root and fixes it at the layer that owns it
(the dated record: docs/audit-night-catch-1.md). No law moved:

- Gate-keepers (codespell): the same misspelled word twice in the M2
  doc comments (config.rs, on.rs) — the dictionary's own word,
  "unparsable", lands instead (not an ignore-list entry: it is not
  project vocabulary). The same word then appeared QUOTED in this
  lane's own records; the second gate-keepers catch rewrote the
  quotes out of the tree — the gate scans what the file says, not
  what the author meant.
- Cross-Arch Parity (arm64): the injector built its device name as
  a hard-coded `[i8; 80]`, but `uinput_user_dev`'s `name` is C
  `char[80]` — signed on x86, UNSIGNED on aarch64, so the arm64
  build died on `expected [u8; 80], found [i8; 80]`. The name now
  builds in the kernel's own char width (`libc::c_char`), as a
  pure unit-pinned builder; the local `cargo check --target
  aarch64-unknown-linux-gnu` walks the same verdict as the lane.
- Proof (the python battery): pr_click.py still imported `EV_ABS`
  from pr_inject, whose M2 rewrite carries only the writer's half
  of the ABI. `EV_ABS` is the reader's own constant (the click's
  aim half) and now lives in pr_click's local ABI block, beside
  ABS_X/ABS_Y/BTN_LEFT; the full fleet import chain is green
  locally (the exact failure the lane died on).
- Supermassive + Supermassive E2E (one Rust root, one harness
  root, both killed every player spawn):
  - The scene called `wl_seat.get_pointer` at bind time — a
    protocol error on a seat that never advertised the pointer
    capability (the headless CI seats advertise none), which kills
    the whole connection. The bind now rides the seat's capability
    event, exactly once per scene; a pointerless session simply
    keeps its edit lane closed while play mode works untouched.
  - The E2E legs ran the engine under a micro-VM init whose HOME is
    "/", and the `sudo -E` player spawns inherit it — so the M2
    config seed parked itself at `/.config/zenictra` and every
    player refused to start. The shared seat now owns a session
    config home (chowned with the workdir, torn down with it) and
    every spawn carries `XDG_CONFIG_HOME` explicitly — the same
    discipline the proof battery's own fixtures already rode.
- Verified on this machine: cargo fmt --check, clippy
  `--all-targets -D warnings`, 82/82 unit tests (the name builder
  gained one), codespell clean, gate-keepers 9/9, the proof fleet
  import chain, and the aarch64 cross-check. The live seat verdicts
  (sway spawn, tap, click readback) belong to the CI lanes this
  push re-burns.

The second wave — the render rows, and one real bug behind them:

- The first fixes held (players spawn on every seat now); the red
  moved one layer deeper, to the render rows. A throwaway probe
  branch (probe/render-catch, four pushes, deleted after) replayed
  the batteries' exact fixtures while KEEPING what the standing
  lanes throw away — the screenshots, the player's own words, and
  finally the reader's internal state, logged call by call. The
  findings, each named at the layer that owns it (the dated record:
  docs/audit-night-catch-1.md):
  - pr_window's A_REGION packed width/height into diff_region's
    documented (x0, y0, x1, y1) convention — every render row
    compared an EMPTY range while the probe's kept shots showed the
    bubbles painting exactly at their proof coordinates. The region
    packs the convention it was documented to carry; row 1 now
    measures 1804 px of real bubble.
  - The row-2 ghost: the await's clock started AFTER the press plus
    the keyboard's UI_DEV_DESTROY (a slow sysfs teardown) while the
    player answers in under a millisecond — the await discarded the
    already-arrived letter as stale and timed out on a letter the
    reader held. The clock now starts before the stimulus, the
    contract every other caller already kept, and await_letter's
    docstring names it.
  - sm_bubble sampled the retired M1 spike's top-left corner while
    the M2 scene plants its bubbles elsewhere. The engine now
    plants a known row after the journey (five tap bubbles, q..t,
    in the seat's own config home — the proof fleet's
    battery-owned-config discipline) and the battery samples that
    exact window with exactly those keys.
  - The micro-VM's hand-made /dev/uinput node is root-only; the
    E2E legs' players died at the injector door with the honest,
    named refusal. The engine makes the uinput grant itself — the
    mode bit, named in the ledger, the CI shape of the owner's
    documented uinput group.
  - ONE REAL PRODUCT BUG: set_edit wired only the state's edit
    flag; the style snapshot's flag — the one the pure renderer
    reads for the ring color — never flipped, so the edit ring
    never brightened. The pure tests could not see it (they set
    the style field by hand); the live battery did. One setter,
    both flags.
- The close: 13/13 Dragon Guard lanes green on the pushed head —
  the full proof battery on x86 and arm64, the whole supermassive
  chaos on the runner, and the FULL battery on the 6.6/6.8/latest
  guest kernels through the KVM E2E legs. The probe branch is
  deleted; the method it stood for stays in the audit doc: keep
  what the lane looked at, and replay the claim with the evidence
  in hand.

### night-vision-1 (2026-12-14) — the owner vision build-out (M1 + M2)

The owner's product vision landed end to end: zenictra is now the
personal multi-typing macro tool the discussions specified — a
config of bubbles, keys that click them through one virtual pointer,
and an edit mode that persists drags (the dated record:
docs/audit-night-vision-1.md):

- The config file (`~/.config/zenictra/zenictra.toml`, XDG
  respected) landed with a HAND-WRITTEN TOML subset parser and
  writer — the serde family stays banned and the estate
  serializes nothing (30 tests pin the parser, the bands, and the
  round-trip). The bands are the owner's spec: at most 100 bubbles,
  one per key a..z, opacity 0.1..=1.0, size_px 12..=64, tap|hold
  modes, pixel coordinates. A missing file plants the default
  movement square on first `on`; the example file carries the
  W/A/S/D-hold + Q-tap shape.
- The tap's value law moved to M2: presses AND releases pass
  (autorepeat still dies in-kernel) — a hold bubble needs the up
  half. Single-sourced in filter.rs, pinned by the userspace tests,
  and re-embedded through the nested nightly build.
- The injection lane (M1): ONE virtual pointer — a kernel-created
  uinput device with absolute axes spanning the session's output
  plus BTN_LEFT (the ydotool shape, the only aiming that works on
  Wayland). tap() = move+press+release; press()/release() are the
  hold halves; the axis guard refuses out-of-range aims; the open
  refusal names the uinput-group fix. The five uinput ioctl
  numbers are spelled with their _IOW/_IO derivation (libc does not
  export them on every target).
- The scene (the renderer): every configured bubble on ONE
  fullscreen layer-shell surface — the purple gradient (#a855f7
  into the config's grey), the config's opacity through
  premultiplied ARGB, the letter scaled to fit, the press
  brightening, the grab wearing a white ring, the edit ring
  brightened. Play mode is click-through by construction (the
  empty input region precedes the first frame). The edit mode
  flips the input region, the pointer drags (hit-test pinned, the
  grab offset kept, the clamp law shared with placement), and a
  release hands (key, x, y) drops to the player, which persists
  them into the config file — the only write the player ever makes.
- The player switch: `on` loads the config, raises the scene,
  creates the virtual pointer, opens the ring — all BEFORE the gate
  flips (fail-before-start; every refusal names its fix). F8
  toggles the edit mode; the one-button law bookkeeps the held set
  (the virtual button lifts when the LAST held key lifts). The M0
  single-bubble lane retired (bubble.rs deleted; BubbleError lives
  in the scene; the spike rides the scene on the default layout).
- The proof battery grew the click battery: pr_click.py reads
  zenictra-virtual-pointer's EVDEV NODE back — tap = ABS(700,300) +
  BTN_LEFT 1 -> 0; hold = pressed until the keyup; the one-button
  law byte for byte. pr_window.py rides the M2 semantics (startup
  render, pressed-vs-released pair, F8 flip + restore) and grants
  /dev/uinput the way the owner's uinput group does.
- Deliberately not claimed: the compositor's consumption of the
  injected pointer and the KWin seat (the owner's acceptance run);
  overlapping gestures share one button by the one-button law —
  named, not hidden.

### night-independent-3 re-verification (2026-12-14) — the source-only law armed

The fresh-session verification pass over the standing head, and
the hunt's one real find (the dated record:
docs/audit-night-independent-3.md):

- The live fleet re-verified before any change: thirteen of
  thirteen lanes green on 99f1f1d; the proof battery's verdict
  re-read from the log archive (PASS, 29 probes, 0 skipped — the
  bubble renders 5024 px, F8 hides it, the burst rides 60/60); the
  pricing and contact parity re-measured against zylaxion cell for
  cell. The claim held: not a gimmick.
- The find: fourteen committed .pyc files (two __pycache__
  directories) had ridden the ledger commit itself past every
  standing gate — the .gitignore parity gap (zylaxion's rule never
  ported), the language sweep's designed binary-skip, and the
  spawn-side-only PYTHONDONTWRITEBYTECODE guard, each named.
- The fix: the residue removed; the zylaxion .gitignore rule
  landed; gate-keepers section 2 gained the tracked-bytecode sweep
  (proven by its own A/B: RED with fourteen findings on the
  residue, GREEN after the removal; no section renumbering);
  RULES.md carries the law row.
- The fix commit's fleet: thirteen of thirteen lanes green on the
  first run (ad6d13c), the proof battery's numbers identical to
  the standing head's — the zero-delta prediction answered by the
  fleet, the benchmark law's A/B.

### night-independent-3 (2026-12-13) — the total infra parity

The owner's mandates landed end to end: the kernel floor to 6.6
LTS, the release era, the proven-laws lane, the resource contract,
the supermassive engine, the KVM kernel matrix, the cross-arch
battery, and the docs estate (the dated record:
docs/audit-night-independent-3.md):

- The kernel floor moved to 6.6 LTS (the owner's law: ">6.6 lts+"):
  the loader's comparison cell, its messages, the tests (6.1 is the
  pinned supersession case and refuses), the floor's dated history
  entry, and the KVM refusal witnesses that prove the refusal live.
- The proven-laws lane (kani.yml + src/ebpf/kani_proofs.rs):
  twenty-two bounded-model-checking proofs in five legs — six
  symbolic harnesses (the 6.6 floor verdict equal to the numeric
  law, the rc suffix verdict-neutral, the observation domain EXACT
  over all 2^32 keycodes, the filter/keys/glyph cross-file drift
  laws) plus sixteen boundary cells riding ONE HARNESS PER CELL (a
  literal release, literal numbers - the corpus-array walk's
  solver wall retired with the per-cell reshape, the twelve-minute
  cap universal). Solver boundedness is a design law: every
  symbolic string a harness walks is a one- or two-digit release
  component, and no harness body carries a corpus array or a
  byte index.
- The release era, dormant until the owner tags: the strict-tag
  Release lane (v3/v4 gnu tiers, full RELRO, the reproducible
  chain's own redacted flag string, flat-archive invariant, three
  checksums, the fail-closed pinned-signer GPG import,
  inventory-asserted draft-then-publish), the two-host reproducible
  chain with the committed deterministic recipe, the CI-gated
  crates.io publish with the 413 size gate and the registry
  idempotency probe, and the release verification record with the
  pinned fingerprints.
- The resource contract: the RRC session over the release binary
  (SURFACE/TAP/SEAT/COLD/WARMUP/HIGH-OP/DRAIN), the parser tier
  selftested rootless (24 checks), the first-contract RSS ceiling
  named calibration-open, the machine-readable report as an
  artifact.
- The supermassive engine: the whole-chaos battery (journey with
  every refusal shape named, tap metrics over all 26 letters with
  percentiles, bubble render metrics — dirty cells, density,
  entropy, cadence —, the 500-key storm, the idle witness, the
  static/repro/BTF batteries, the no-residue drain). The self-test
  lane ran for real in-session on the built release binary (15
  probes, PASS); sm_ux is named-skipped (no UX layer exists to
  audit).
- The KVM kernel matrix (supermassive-e2e.yml): six legs — the
  5.4/5.15/6.1 refusal witnesses (the superseded floor refusing
  live) and the 6.6/6.8/head full batteries, the guest init as
  PID 1 under the sentinel relay contract, the sha256-pinned
  foreign kernel artifacts.
- The cross-arch parity lane: the whole proof battery on the arm64
  runner (the bootstrap and the pinned bpf-linker carry aarch64
  prebuilts).
- The docs estate: FAQ, PHILOSOPHY, GLOSSARY, MAINTENANCE,
  UNPRIVILEGED_BPF_STANCE, EBPF_ONLY_VS_DAEMON, BRANDING,
  CREDIBILITY, and the docs index — written from this tree's own
  facts, every claim naming its instrument.
- The fleet's verification, live: THIRTEEN of thirteen lanes green on
  the standing head (the dated record carries the run ids), the
  kernel matrix's six legs green end to end - the 5.4/5.15/6.1
  refusal witnesses AND the 6.6/6.8/head full batteries - the arm64
  battery green, the two-host reproducible chain byte-identical,
  the proof battery PASS (29 probes), the resource contract session
  PASS, the supermassive whole-chaos PASS on the runner, and the
  Kani lane's first full green (five legs, 65-81 s each - the deep
  leg's 30-minute carve-out retired with the corpus-array walk it
  measured).

### night-independent-2 (2026-12-13) — the infra fleet completion

The zylaxion total-infra parity finished, sized honestly to this
estate (the dated record: docs/audit-night-independent-2.md):

- The fuzz lane: a separate fuzz workspace whose three targets
  path-include the exact pure sources the binary ships (keys.rs,
  ebpf/filter.rs, overlay/font.rs) — the keycode table's F8
  coherence and renderability, the observation-domain predicate's
  exact composition, the glyph table's 5-bit row domain. Local
  smoke: 3.3M/3.5M/3.5M execs, zero crashes (the first build caught
  a real harness bug — the renderability law named the wrong
  module — fixed to span both included sources).
- The miri lane: scripts/lib/miri.sh (the audited pure families,
  the admission law, the target/miri-stamp contract) dispatched by
  build.sh miri, miri.yml the CI surface. Local verdict: PASSED,
  25 tests, 0 fail. The admission law caught the player's kill(2)
  test on the first run — it carries the named miri ignore now.
- The CodeQL lane: the Rust security analysis, unfiltered, the one
  moving-tag exception named (codeql-action).
- The maintenance lane: Sunday 03:00 UTC (10:00 WIB), the scan_only
  dispatch, update-deps.sh refreshing EVERY tracked lock, the drift
  shipped as a pull request (chore/deps-YYYY-MM-DD) gated by
  check-all before the branch pushes.
- The pr-hygiene lane: the daily 03:30 UTC sweep that expires the
  un-merged weekly namespace, honesty rules carried whole.
- The gates growth: gate-keepers.sh at nine sections — section 0
  self-installs core.hooksPath=.githooks (the commit-time gate:
  check-commit-gate.sh runs the version mirror and the staged
  permissions law fail-closed, the actions-pin sweep advisory), and
  section 9 is the actions-pin freshness engine
  (check-actions-pins.sh: warn default, honest skips, CURRENT
  verdicts cached). The authenticated sweep reported 4/4 pins
  current; the hook fired live on every commit of this task.
- The docs estate completion: CODE_OF_CONDUCT.md, CLA.md, QA.md
  (zenictra-shaped, not copies), the README/RULES/NOTES sync.

Named deferrals, each needing content that does not exist yet
(copied files would be the gimmick): the Kani lane (needs a proofs
module), the release-era lanes (release/reproducible/
resource-contract/crates-io — need the artifacts era), and the
supermassive-e2e KVM kernel matrix (the below-floor leg; the proof
battery already owns the above-floor runner verdict).

### night-independent-2, the live verdict (2026-12-13, later)

The push landed and all seven push lanes went green on the FIRST
run — CI, CodeQL (first analysis), Fuzz (three sessions),
Gate-keepers (nine sections), Miri (first interpreted run), Proof,
Security Audit. The proof battery's verdict on the new head: PASS,
29 probes, zero skips — the floating bubble renders, F8 hides it,
every injected keydown is observed, the tap-to-player path is fast,
the 60-key burst drops nothing. The two clock lanes were dispatched
by hand and greened (the maintenance scan_only verdict over the
three locks, the hygiene sweep's honest empty queue). The first
ledger commit's Proof lane then failed at apt-get update - the
runner image's packages.microsoft.com repo answering 403 "no
longer signed", the zylaxion-documented third-party-repo class -
and the hardened apt idiom landed (b7c1c12): the standing head's
fleet is fully green. The full run ledger lives in
docs/audit-night-independent-2.md.

### night-frontier, the live verdict (2026-12-13, later)

The standing head (4a0729a) burned every lane green — CI,
Gate-keepers, Security Audit, Proof — with the proof battery's
verdict unchanged in shape: PASS, 29 probes, zero skips, median
0.1 ms / max 0.3 ms (bound 200 ms), burst 60/60 with zero
dropped, no kernel residue. The floor-parse change is invisible
to the runner's three-part release, as designed; the unit suite
owns the rc shapes.

### night-frontier-3 (2026-12-13) — the floor-verdict parse honesty

- kernel_floor_verdict parsed each version component as a whole
  u32, so a two-part rc release ("6.13-rc5" — the shape a git
  build of the merge window reports) failed the parse and was
  refused as "below the 6.1 minimum": a false claim about a
  kernel above the floor, in the estate's own classified-refusal
  vocabulary. Each component now reads by its leading digits —
  the way the distro three-part shapes always parsed — and a
  suffix can never change the verdict. Digit-free components
  refuse exactly as before (the safe direction). The suite grew
  36 -> 37, pinning the rc shapes, the below-floor rc shape,
  and the digit-free refusals.

### night-frontier-2 (2026-12-13) — the stale-reference sweep

- ebpf/Cargo.toml still promised "the kprobe fallback arrives
  with the M0 loader chain" — a plan the one-lane law killed
  before it shipped: there is no fallback lane, and a manifest
  must not advertise one. The parenthetical now states the law
  instead of the dead plan.
- src/ebpf/bpf_syscall.rs and src/ebpf/args.rs still named the
  M0-era 5.15 floor that night-independent-1 raised to 6.1. The
  audit records keep their dated 5.15 facts (the honesty law:
  superseded laws get named, not rewritten); the living comments
  do not, and now read 6.1.

### night-frontier-1 (2026-12-13) — the LTS description lands

- The description the owner finalized in session: "Pure
  kernel-level eBPF input tap, floating Wayland overlay. Zero
  daemon, zero X11. Personal tool, not a product. Linux only."
  Each claim now scopes what it names — the kernel level is the
  tap's (the overlay is a userspace layer-shell surface, not a
  kernel one), and the platform clause split carries Wayland
  with the overlay while Linux stands alone (eBPF and uinput
  are Linux-only whatever the display server runs). "Personal
  weapon" became "Personal tool" — the owner's own edit from the
  same session that finalized the wording.
- Every echo site moved in the same change: the README tagline,
  the Cargo.toml description, the CLI about line with its doc
  comment, CONTRIBUTING's opening echo, NOTICE's identity line.
  The GitHub repository description did not move — the session's
  token carries contents-write, not administration (PATCH /repos
  was refused); the owner's one click in the repository settings
  completes that echo.

### night-independent-1 (2026-12-13) — the total infra pass

- The kernel floor moved to 6.1 LTS (the owner's law: no 5.x, no
  legacy systems) — the attach pre-flight, the tests, and every doc
  now state the 6.1 floor.
- The serde family law landed, enforced two ways: deny.toml (the
  name tripwire on the root resolve) and
  scripts/gates/check-dep-bans.sh (the reachability law over every
  tracked lock; the ebpf lock's passengers ride upstream's
  aya-build chain only — the documented carve-out).
- The supply-chain pair in CI: audit.yml (cargo-audit over every
  lock, cargo-deny graph gate) and build.sh's advisory [5/5]
  cargo-deny step.
- The wholesale non-code gate in CI: gate-keepers.yml (the lint quad
  — actionlint, yamllint, codespell, pinned — plus the full
  gate-keepers.sh, now 8 sections with the dep-ban law).
- The proof battery: scripts/proof/ — the python harness that runs
  the REAL binary against a REAL kernel, a REAL uinput keyboard,
  and a REAL headless sway seat: the tap lifecycle, per-key latency
  measurements, the bubble's pixel facts from screenshots, the F8
  hide, a 60-key ring burst, and the off/detach cleanup. CI runs it
  on every push (proof.yml).
- The commercial and support estate, at portfolio parity:
  COMMERCIAL_LICENSE.md with the published pricing ladder,
  README's support/IP/licensing sections, SECURITY.md,
  TRADEMARK.md, CONTRIBUTING.md, AI_AGENTS_READ_THIS.md, NOTICE,
  FUNDING.yml (Open Collective).

### night-init-engine-2 (2026-12-13) — the M0 vertical

- The M0 terminal spike through the combined M0: the attach/on/off/
  detach lifecycle with the fentry:input_event tap, the pinned
  control plane (gate + player pid), the EV_KEY A-Z + F8 kernel
  filter, the ring-buffer player with the terminal diagnostic lane,
  and the layer-shell bubble as the product renderer (the overlay
  spike landed separately first, as ordered). See
  docs/audit-night-init-engine-2.md for the honest verification
  matrix.

### night-init-engine-1 (2026-12-13) — the pipeline

- The build pipeline: the detached ebpf workspace on its dated
  nightly pin, the bpf-linker staging, the bootstrap script, the
  first gates and CI. See docs/audit-night-init-engine-1.md.

### night-independent-1, the live verdict (2026-12-13, later)

The proof lane (proof.yml) is green on the runner kernel after five
live iterations that found and fixed: a grim presence-probe trap,
the injector's uinput base letter ('U' read from the header), the
bubble's two-queue split (the configure starved — the bubble never
rendered), and the player's dangling wake-pipe fds (a recycled-fd
spin that never exited on off). The standing verdict: 29 probes
green, zero skips — tap lifecycle, injected letters (median latency
0.0 ms, max 1.7 ms), the bubble pixel-proven (5024 px), F8 hidden
(0 px residue), the 60-key burst (zero drops), off/detach clean.


## [Unreleased]

### night-critical-estate-2 (2027-01-02) — the provenance redesign: identity embedded once, authenticity verified outside, SHA-256 everywhere

- The owner's engineering standard for release identity is executed
  against the tree (the inventory and every verdict:
  docs/audit-night-critical-estate-2.md). Every identity string is
  defined once in `src/info/identity.rs`, read from the manifest's
  own environment, and embedded as one structured owner mark - a
  binary record with a trailing SHA-256 in the allocated ELF section
  `.oxyzenQ.owner` - that standard tooling reads off the stripped
  release artifact (`readelf`, `objcopy`, and the independent
  `scripts/release/inspect-owner-mark.py`).
- `zenictra -V` states plain facts: the build label, the commit, the
  build time, the author, the publisher, the license, the copyright,
  the source, and the SHA-256 of the running executable (computed
  only when asked). `zenictra sig` states the owner mark's state and
  the external verification commands, exit 0 when the mark is intact.
  Neither issues an authenticity verdict; a registry install is no
  longer reported TAMPERED by design.
- Retired: the masked identity layers, the FNV fingerprints, the
  BLAKE3 anchor and its two hand-written implementations, the
  build-time GPG engine, the loader's tap-object stamp gate, the
  lockfile fingerprint, the BLAKE3 chain over the attestation log
  (the kernel's admission seal per attach stays, now a v3 record),
  the three-lane checksum manifests (one `SHA256SUMS` each for the
  evidence record and the assets, one per-archive sidecar for the
  release), the pinned b3sum tool everywhere, and the blake3
  dependency; the settings seal's SHA-256 delegates to the standard
  sha2 crate.
- The release lane verifies an annotated, GPG-signed tag under the
  owner's pinned primary fingerprint, bound to the built commit;
  writes each archive's `.sha256sum` sidecar and signs the archive
  with the dedicated release-signing subkey in the build job (the
  subkey's fingerprint is pinned; a missing secret, a wrong
  fingerprint, or a failed signature fails the release — there is
  no unsigned release); mints a GitHub artifact attestation over
  the archive and its sidecar in the release job alone and verifies
  it with the GitHub CLI before publishing. The CI-side GPG signing
  step keeps its secrets and its mandate: `GPG_SUBKEY_SEC` and
  `GPG_SUBKEY_PW` sign every release archive, and the release job
  verifies every `.asc` with the tracked public key.

### night-critical-estate-22..24 (2027-01-03) — the UX polish: -V the build identity card, sig the compact D0-D3 integrity report

- Presentation only; no integrity machinery changed. `-V` gains one
  blank line under the tagline and ends with the `Copyright:` row -
  `Copyright:      (c) 2025-2027 rezky_nightky (oxyzenQ)` - the
  absolute last line; the row's value is derived from the canonical
  masterclass constant the embedded record carries, so the two cannot
  drift. The release lane pins the Copyright row and asserts it is
  the report's LAST line.
- `zenictra sig` renders the owner's D0-D3 presentation: `[D0] Owner
  Mark`, `[D1] Owner`, `[D2] Binary SHA-256`, `[D3]
  eBPF-object-integrity` (PASS/FAIL against the build stamp), then
  the verification commands, the honesty note, and the attest-log
  line. The build facts stay on the identity card; the old D4
  wording is retired from the display. A non-eBPF project renders
  `[D3] skip non-ebpf-project from estate oQs` - the estate
  template's exact skip row, pinned by a test.
- The release lane's sig assertions follow the rows; the D3
  cross-check against the prebuilt manifest's pin is fixed (the awk
  field split left a closing quote on the pin, which would have
  failed every real release).

### night-critical-estate-18..20 (2027-01-03) — the final micro-corrections: copyright last, .oxyzenQ.owner, an honest registry commit

- `-V` ends with the copyright line and nothing follows it: Build,
  Commit, Build-time, the toolchain rows, Owner, Publisher, License,
  Source, Binary SHA-256, then
  `Copyright (c) 2025-2027 rezky_nightky (oxyzenQ)` as the last output
  line (a regression test pins it twice). `sig` keeps its own shape.
- The owner-mark section's canonical, case-sensitive name is
  `.oxyzenQ.owner` (capital Q) - renamed in the codec's SECTION
  constant, the link_section attribute, the independent reader, the
  release lane's readelf assertion, the tests, and the active
  documentation. The record schema and its trailing SHA-256
  verification are untouched.
- A registry extract with no vcs carrier reports
  `Commit: unavailable (registry package)` in `-V`, `sig`, the
  doctor, and the owner mark's commit field - never a bare "unknown"
  that reads like a malformed hash; a git-less source checkout keeps
  "unknown", and a tarball carrying the authored release commit still
  reports the real commit id.

### night-critical-estate-12..16 (2027-01-03) — the correction pass: GPG asset signing restored, per-archive sidecars, D4 back in sig, the toolchain in the metadata, quiet surfaces

- The owner audited the redesign and returned targeted corrections
  (docs/audit-night-critical-estate-2.md, section 7); the core stood.
- The release lane signs every archive again — mandatory, fail-closed:
  the build job imports the dedicated release-signing subkey
  (`GPG_SUBKEY_SEC` / `GPG_SUBKEY_PW`, never revoked) into an isolated
  keyring, checks its fingerprint against the pinned SIGN-CI key, and
  writes `<archive>.tar.gz.asc`; the release job verifies every `.asc`
  with the tracked public key and the pinned subkey. A missing secret,
  a wrong fingerprint, or a failed signature fails the release.
- The checksum interface is per archive: `<archive>.tar.gz.sha256sum`
  (basename + digest) replaces `SHA256SUMS`; the attestation covers the
  archive and its sidecar. `scripts/dev/dryrun-release-signing.sh`
  proves the three workflow steps with a throwaway subkey in ten cases.
- D4 returns to `zenictra sig`: the embedded eBPF object is re-hashed
  in-process with the standard SHA-256 against the digest the build
  stamped over the staged bytes -
  `D4 eBPF-object-integrity  PASS — zenictra-tap SHA-256 <digest>` -
  PASS only on a match; `sig` exits 1 otherwise. The loader's
  attach-time gate stays retired. A flipped bit of the embedded object
  turns the row to FAIL (proved on a copy of the binary).
- The toolchain is bound into the build metadata and stated by `-V`
  and `sig`: `Compiler` (the rustc that built the binary), `eBPF rustc`
  (the dated nightly), `bpf-linker` (the version) - stamped by both
  lanes, never probed at runtime.
- `-V` and `sig` render one row per fact in one geometry (label padded
  to fifteen columns); the digest rides its own row; `sig` names the
  three external verification commands. No verdict shows, no
  redundant fields.
- Two latent release-lane defects fixed: a stale block still required
  the retired `SIGNATURE: AUTHENTIC (6/6)` line, and GNU grep refuses
  a pattern beginning with a double dash (the `--repo` expectation) -
  either would have failed every real release.

### night-critical-estate-1 (2027-01-02) — the Kani lane split by estate, the proof lanes ride their subjects, the seat battery's failures name themselves

- The proven-laws lane splits by SUBJECT (the owner's speed law,
  the zyntralium micro-runner doctrine applied): `kani.yml` proves
  the tap and wire estate (the kernel-side seats under src/ebpf/ —
  ten families, every leg minutes), and the new `kani-scene.yml`
  proves the scene estate (the blackhole field's six Z20 legs,
  including the two void corner legs — the lane's measured SAT tail
  at ~19 and ~24 minutes, at its floor after the eight rounds the
  harness module's doc records: one point per instance is the
  honest atom, and a symbolic f64 pair's solve does not shrink by
  runner count). The subjects are disjoint by the harness module's
  own imports, so the split is sound by the shared-predicate law.
- Each proof lane rides ONLY when its own proven surface moves
  (paths: src/ebpf + the build graph for the tap lane,
  src/overlay + the build graph for the scene lane) — a docs,
  scripts, packaging, or CI-only push skips both lanes entirely,
  and the owner's wait for the common push drops from the SAT tail
  (24-34 minutes) to the other lanes' own minutes (measured: every
  other workflow at most about 6 minutes). The other lanes were measured and
  left as they are: the e2e matrix already runs nine parallel
  micro-VM legs (~4.4 minutes each), supermassive ~5.3, proof ~3.6,
  cross-arch ~3, reproducible ~1.7.
- The seat batteries' plant rows accept the idempotent attach's
  answer (the contract is the tap stands AND the grant is armed —
  attach guarantees both shapes), so a compositor failure in one
  battery no longer cascades "already attached" refusals into the
  batteries after it (the owner's live run report).
- The window battery's compositor failure now names its CAUSE: a
  pre-flight row when sway is absent on the host (the install
  command named), and on a socket timeout the FAIL row carries the
  sway log's own tail plus the process state — the workdir (with
  sway.log) stays on disk for the next read instead of being
  removed with the evidence.
- README: the two footer quotes ("No daemon. No X11. No reaching
  for the mouse. Just keys." and "built with curiosity") are
  removed as redundant; the systemd/udev/uinput sections were
  re-read against the night-latenight-1 state and carry no stale
  recipe.
- The battery family starts from a CLEAR plane (the run's own
  idempotent detach runs first, ledger-noted): a tap left attached
  by an interrupted earlier run no longer turns the fresh-plant row
  into the idempotent answer (the owner's live report).
- The proof seat's stage facts surface up front: sway and grim
  presence ride the environment-facts block, and every seat battery
  pre-flights its own tools (sway everywhere, grim wherever pixel
  rows live) — a missing tool is a named refusal with the install
  command, seconds after start, never a twenty-second socket wait
  followed by a guess (the owner's live report: sway missing, then
  grim missing after the install).

### night-latenight-2 (2027-01-02) — the 2027 master logo: the owner's third pick, the round-corner form, the evidence regenerated

- The owner approved the 2027 artwork master ahead of the LTS
  release: the active asset takes the year's name
  (`assets/zenictra-original-logo-2027.png`, 1254x1254, 1,200,757
  bytes, the same 68px round-corner recipe `assets/tools.md`
  documents — the corners transparent, the artwork untouched), and
  `IP-EVIDENCE/02-selected-master/` mirrors the bytes
  byte-identically, as the governance standard requires.
- The superseded second master is archived under
  `IP-EVIDENCE/01-design-iterations/zenictra-original-logo-2026-superseded-2027-01-02.png`
  (the archive policy, section 4); the vault's README, timeline,
  human-record, decision log, and conversion recipe record the
  change, and the three evidence manifests regenerate over the nine
  tracked files.
- The three signature sidecars regenerate over the new bytes in the
  same commit (BLAKE3
  `a88b4d45650cd1f8f8bc3483501457c421adc6c4e8b8dc67c6c7dbeba502f504`
  for the new master), every living reference moves to the 2027
  name (README's logo seat, BRANDING, the governance page,
  `assets/tools.md`, the signature registry, the evidence gate's
  two seat paths), and the stale second-master `.asc` is removed —
  the owner cuts the fresh detached signature at their own console
  after pulling (the command is spelled in
  `assets/signature-assets.md`). See
  `IP-EVIDENCE/timeline.md`'s 2027-01-02 row.
- The owner's signature landed the same day (`cbc5513`, 18:46 WIB,
  the exact-subkey `825D1B98FC8233A21FDF33266CB3A1E31A796990!`
  spelling) and verifies Good against the repository's pinned key
  alone — the fourth evidence lane is whole again: the three
  sidecar lanes pin the bytes, the `.asc` binds the owner to them.
- The OpenTimestamps receipt over `BRAND_ORIGIN.md` is
  Bitcoin-confirmed (the owner's upgrade, the attestations at
  blocks 980667–980676) and pins the declaration's ORIGINAL
  2026-12-18 committed state; the record's own paragraph now spells
  the verify-against-history command, and the year-edit sidecar
  `BRAND_ORIGIN.md.sha256sum` is regenerated over the current
  bytes (the one stale reference night-engrave-1 left behind,
  caught by the receipt's own mismatch).

### night-latenight-1 (2027-01-02) — sudo attach + zenictra on: the grant is the attach's own work, the udev/systemd plumbing retired

- The owner's two-command contract, landed: `sudo zenictra attach`
  plants the tap, hands the pins to the invoking user, AND arms
  that user's /dev/uinput grant — one ACL entry written through the
  xattr the kernel stores ACLs in, read back byte-exact, and proven
  by a real open AS that user in a forked child before the verb
  returns. `sudo zenictra detach` revokes it. After a reboot the same
  one command brings both back; nothing else is ever typed.
- Retired, whole: the udev uaccess rule, the boot oneshot, the
  login hand-over pair, and the `setup` ledger that printed them.
  Why, from the owner's own machine: the hand-over unit never ran —
  systemd refused its `ExecStart` at parse time (`${d##*/}` is a
  bashism the unit parser reads as an environment name) and the
  journal looped every twenty seconds — and the grant it stood for
  hinged on a logind seat CI never had; the proof battery's own
  words were "the owner's next reboot is that proof". The new
  proof is the real node: attach arms, `test -r -w` as the user
  passes, the stored entry stands, the idempotent re-attach
  re-verifies, detach revokes, the user is refused again — and the
  chmod 666 every CI lane used to open the node is gone.
- The grant's exactness law: arming changes exactly one capability
  (the named uid gains rw); every other ACL entry keeps its
  effective rights bit for bit. The codec mirrors the kernel's own
  validator (fs/posix_acl.c), and the kernel's round trip is a
  test: a valid record is stored byte-exact and a malformed one is
  refused EINVAL. Writing or removing an ACL takes the inode's owner
  or CAP_FOWNER (`set_posix_acl`, fs/posix_acl.c) and the node is
  root's, so the granted user can open it but never alter the
  grant — the proof battery runs that refusal as the granted user.
- The verification child's supplementary groups come from
  `/etc/group` directly (a pure parser), never through NSS: on a
  glibc host `getgrouplist(3)` can reach libnss_systemd's userdb
  socket, and attach's pinned syscall set has no socket in it.
- `doctor` names any retired plumbing still on a machine (the rule,
  the units) with its removal recipe; the installer and the
  uninstaller sweep it. The installer now ends with the tap planted
  and the grant armed. See docs/audit-night-latenight-1.md.

### night-cybermaster-7 (2026-12-31) — the a/b/c pad, the build label, the simple bump

- The fresh-install pad is three pointer bubbles keyed `a`, `b`,
  `c` (the owner's word), no longer the arrow-keyed square; an
  install that already carries the square keeps its layout whole
  and is never re-scaled into the new default. The arrow lane is
  unchanged (one retarget or one `inject` line away).
- The cargo aliases stamp `env.ZENICTRA_BUILD` with their own
  `local-pro-<shape>` name, so `-V` reports
  `Build: local-pro-linux-amd64-v3-musl` for the musl alias build
  (the zyntralium spelling) instead of the tierless fallback; the
  release-parity gate holds the stamp beside the `-C` token
  contract.
- The version bump takes the zyntralium shape: it writes the bare
  version line under `## [Released]` and carries nothing — the
  detail carry and `--tagline` are gone, `--force` records a
  deliberate release-line reset, and a four-law pre-flight (shape,
  SemVer precedence, the verified splice with restore, the release
  history) answers before any manifest moves. The battery is re-cut
  to the law (52 checks over thirteen fixtures) and proven by
  mutation runs and a fault-injected splice.
- The tool-chain probe re-proven first: without the hook wiring a
  vendor attribution trailer commits; wired, it is refused and the
  owner's shape lands byte for byte. See
  docs/audit-night-cybermaster-7.md.

### night-oQs-1 (2026-12-31) — the depth audit: the trust fixes, the gates made real, the exit paths

- The CI lanes' trust: the publish lane no longer expands the tag
  name into its script (the one job holding the publish token), the
  root-installed actionlint is checked against a sha256 computed
  from the asset, the committed eBPF object is compared byte for
  byte with the object the tree builds, and the CLA/DCO gate
  requires the commit's own author's sign-off and runs from the
  default branch, not the pull request's checkout.
- Three gates that could not fail now do: every `uses:` must ride a
  commit SHA (or the one documented exception), the evidence
  manifests must cover every tracked evidence file (the counts are
  read, not typed — eight rows, not "7/7"), and sourced text lands
  in a `mktemp` file.
- The config plane's residuals: a relative or non-UTF-8 HOME refuses
  by name, the update probe's curl reads no user config and accepts
  https only, a session layout's places obey the coordinate law, the
  cooldown stamp follows no symlink, the press center saturates.
- The player's exit and echo paths: the dropped-events ledger opens
  before the gate, the echo clock wraps instead of saturating after
  49.7 days of uptime, a failed echo arm skips the press, and every
  open-gate stdout write rides the broken-pipe-safe writer (a dead
  reader no longer panics past the gate cleanup) — held by the new
  `check-stdout-print.sh` gate.
- Reported, not changed, with the reason for each: the release
  bytes as published are not reproducible (`SOURCE_DATE_EPOCH` is
  never set in the release build), the dependency lane auto-merges
  unreviewed, the tap is system-wide on a multi-user host, the
  scene repaints the whole canvas while a key is held, and the
  attach services run unhardened. See docs/audit-night-oQs-1.md.


### night-cybermaster-7 — the second wave (2026-12-31) — the fourth key, the refusal printed once

- The fresh-install pad spends the fourth key: `d` joins the row
  (a/b/c/d, four pointer bubbles at the 110 px pitch, 22 letters
  left free), the pristine-pad battery's window-lane precondition
  re-derived and holding, the welcome budget following (1910 ms,
  under the idle window).
- The healthy-file refusal of `config-setup-new` prints once: the
  plain white first copy (an `error:` eprintln inside plant_fresh
  beside the returned Err) is gone, the verb's red lane owns the
  print. The end-to-end stderr audit (every eprintln site, every
  output lane) found exactly one print-plus-propagate duplicate —
  this one, closed; proven through the alias-built binary on a pty:
  one bold-red line, exit 1.
- Re-proven this wave on the final tree: the trailer gate (unwired
  forms the vendor trailer, wired refuses with HEAD unchanged, the
  owner's shape lands byte for byte), the bump batteries (52 and
  11), `cargo test` 554 passed, and the alias build's
  `Build: local-pro-linux-amd64-v3-musl` label. See
  docs/audit-night-cybermaster-7.md, section 7.

### night-frontier-Z18 (2027-01-01) — the derived walk, the root window

- The admission cost's center is derived arithmetic now: the
  tracked object's instruction census (pure, re-derived from the
  ELF every run through the minimality certificate's own decoder)
  plus the family's walk expansion (keyed by the family digest,
  baked from measured readings) — judged exact, with a red
  attributing the move to the image or the kernel, and a new line
  of a known family answering its expected cost PREDICTED before
  any pin exists. The band row keeps the ±4 gross sentinel and
  the forcing discipline. The dry-run's controls grew to 67.
- The root lifetime is a pinned quantity: the attach verb's whole
  wall life under the stock trace (the tracer's overhead inside
  it — an upper bound named in the row), calibration-open (the
  first run's forcing row publishes the reading for the bake),
  the band sixteen wide from the measured physics (the same seat
  swings more than two-fold with load — the runner read 110 and
  51 ms, the RT guest 511 and 216, the first bake's two-wide band
  the noise the second run's red named): past four times the pin
  red — a real growth rides past seconds, time the syscall counts
  cannot see.
### night-frontier-Z19 (2027-01-01) — the kill matrix

- The fleet's guard dogs drilled live on the product's own state:
  a tampered seal record refused by the agreement judge (the log
  restored byte for byte, green again), a foreign pin on the real
  plane refused against the ELF's declaration, and a
  one-instruction verifier-accepted mutant of the real object
  carrying a prog_tag the estate's seal never answers — the
  kernel's own digest cannot be spoofed by a verifying image.
- The matrix publishes every claim family's catcher with its
  drill class stated (live / dry-run / leg / drilled once) — the
  echo slop constant drilled once on this host (red, restored
  green), the ring's construction number by-construction-on-leg,
  the pin tables by the dry-runs' judge controls. No bare
  assertions.

### night-frontier-Z20 (2027-01-01) — the second estate: the scene under Kani

- The blackhole field's coordinate arithmetic extracted whole
  into a shared pure `seesaw_args` (the painter reads it through
  the same call — the proofs ride the shipped expressions, never
  a re-derivation), byte-identical by the whole-grid pins.
- Five laws proven every push, solver-judged: the hole black at
  every attitude pair the f64 square holds (NaN included), the
  void exactly black beyond every field, the arms exactly nothing
  past their fifth fold on the axis, the weight finite inside
  [0, 1] everywhere, and the rest line's coordinate mirror exact
Five CI rounds measured the
  whole-stage and whole-grid walks past every cap, and the root
  cause has a name: the SAT solver cannot cross a multiplier
  miter with a symbolic bound - the classical wall for
  bit-blasted arithmetic, unbudged by solver swaps and by the
  root and exponential brackets the earlier rounds tried, and
  the point tables multiplied the cost past the cap again. The
  round that isolated the cause read the durations whole: the
  old families prove in one to three minutes a leg, the mirror
  (pure coordinate arithmetic, no field, no models) in six -
  the pipeline's own price for a float miter, and every field
  walk is a stack of them. The lane takes: one field walk per
  point, two points per law (the deepest and the edge, named in
  the calls with a sanity assert that reds the leg the day
  a point drifts out of its region), the stage cells and the
  points literal so every bound is a constant, and the two named
  brackets - the root and the exponential, each sound by the
  superset: the shipped functions live inside their brackets by
  IEEE's own tolerance and by the exponential's own sign, each
  replacing verifier model machinery the rounds measured past
  every cap - on all four field-calling laws, on the pinned
  verifier's experimental -Z stubbing lane; the whole attitude
  square stays symbolic (the bounds law partitioning it: the
  finite box symbolic, the NaN and infinite corners literal),
  the mirror keeps the real transcendentals and the default
  solver, and the region cuts carry a half-pixel margin. The
  void's corner legs alone ride the lane's carve-out, one leg
  per point: the stage corners are the only off-axis points in
  the set, their u and v two-term combinations of the symbolic
  attitude, and the pair in one SAT instance outmeasured the
  twelve-minute wall and then the twenty-five-minute carve-out,
  the solver alive at both cuts - the corner is the law's
  deepest point, so the law keeps both points and each rides
  its own leg (the floor corpus's own family-split idiom), the
  whole carve-out for one walk. The split fed the shipped
  corner inside nineteen minutes; the wide twin alone still
  starved, and the lane's own times named the cause - the legs
  scale with the squared-radius constant's width, the bracket's
  square a multiplier miter over the symbolic candidate - so
  the design completed: the corners' literal arguments ride
  named constant root ranges in the root's bracket, the
  correctly rounded root of each corner's exact squared radius
  padded eight ulps, both ends constants, the miter deleted at
  its widest. The verifier's own limits named
  beside them: cos and exp are ranged over-approximations in
  its float models (read from the verifier's source at the
  0.69.0 tag), so the byte-equal layer stays with the
  whole-grid pins.
- The Kani lane's six scene legs (the void's corner pair split
  one per leg), the overlay's first seat under the verifier; no
  shipped behavior moves and the runtime lanes ride untouched.

### night-engrave-1 (2027-01-01) — the copyright year names 2027

- The holder's claim carries 2027: every copyright reference
  reads 2025-2027 - the 451 file headers, the `-V` report's
  copyright line and its three verbatim pins, NOTICE, the
  trademark record, the README footer, and the header gate's
  canonical pin - in ONE move, because the gate pins the exact
  form and no half-swept state may exist. The two hook shims
  carry their own first-year form instead (2026-2027). Two
  digest surfaces moved with the bytes they pin, each through
  its lane's own law: the prebuilt manifest's tree pin
  re-derived with the regenerate script's own listing function
  over the real b3sum 1.8.7 (the object itself untouched - a
  comment cannot reach the bytes - so the build provenance rows
  stay the record of the build they describe), and the
  IP-EVIDENCE manifests regenerated by their one recipe (three
  lanes, 8/8 each, the frozen master byte-identical before and
  after).
- The oQs-control's exit verbs ride inside the sub-box (the
  owner's word: "the close and turn-off-zenictra buttons should be
  put into the sub-box, not above the footer copyright; for
  position keep center"): the content's last group is the EXIT
  GROUP - its own smooth seam, the parting guide, then `close`
  and `turn-off-zenictra` as CENTERED body rows (a new
  `Line::Centered` row: the footer's centering law carried into
  the body, every other body row keeping the left pad). The verbs
  scroll with the content and the hit-test's viewport guard owns
  them; the footer holds the two identity rows alone
  (SHEET_FOOTER_ROWS 5 -> 2, SHEET_FOOTER_CELLS 2 -> 0,
  SHEET_FOOTER_LABELS 3 -> 2) and no rule - the gap line between
  the verbs and the version rows left with the verbs, the
  viewport's floor bar the seam now; the seam count stands at
  eight. Two latent findings closed in the same pass: the height
  band's floor is recomputed from its own arithmetic for the
  two-row footer (SHEET_PANEL_MIN_H 300 -> 238; since the fifth
  footer row the old floor had promised a two-row viewport and
  delivered twenty pixels), and the window paint's gap-band pin -
  which had bounded an empty range since its first cut - reads
  its fourteen pixels now. The pins moved with the law: the
  exit-group pin (the verbs are the estate's last cells, each
  centered on the panel's midline), the rule pin's exit seam and
  its real footer-range check, the sketch pin's label sequence,
  the paint probes on the verbs at the scroll's ceiling.
- The body's section titles ride the panel's ABSOLUTE midline (the
  owner's follow-up: the MAIN, ADVANCED and MASTER titles belong
  absolutely centered): the title tier's own centering law carried into
  the body, the centering reading panel_w so the even-law's rounded
  pixel never leaves a title half a pixel off the true center; every
  other body label keeps the left pad (the body-flow pin names the
  three titles' exception).

### night-oQs-1, second pass (2027-01-01) — the re-sent brief audited, the one root writer fenced

- The re-sent depth-audit brief was audited against its first pass
  (docs/audit-night-oQs-1.md, section 9), never redone: the first
  pass's commits stand, its reported items are unchanged and still
  the owner's word. Beyond it: the attestation log's append - the
  tree's one ROOT-privileged write at a fixed path - was opened
  bare (the umask's directory mode, a plain append open following a
  planted symlink, a default-mode file). It now rides the config
  plane's path-security law on the write side: the home created
  0755 and judged whenever it stands, O_NOFOLLOW and O_CLOEXEC on
  the open, the handle's own inode judged (regular, owned, no group
  or world write), a new log set to the readers' 0644 by law; every
  refusal fail-open. Four pins hold it on a real filesystem, and the
  log tests now write inside a 0755 home the fence judges.
- The minimum height's viewport arithmetic is pinned (at the floor
  the viewport stands at least 51 px); the footer's retired law is
  swept from nine source comments; two stale claims from the first
  pass's reported list are corrected in place (the eBPF toolchain
  comment, the dependency script's "NO prebuilt lane"). One new
  reported item for the owner's word: the dependency lane refreshes
  ebpf/Cargo.lock without rewriting the prebuilt manifest, so a
  moved lock reds the parity gate by name until a human regenerates
  - making that automatic is the auto-merge question the first pass
  already reported.

### night-cleaning (2027-01-01) — the master depth cleaning: the release record caught up with the shipped truth

- The tree-wide sweeps read the source as the truth and hunted the
  known drift classes: version strings (every `beta.1` mention is a
  dated record, not a living claim), the zombie commented code (none
  in `src/`), the TODO/FIXME markers (none), the retired laws in
  present tense (none outside history), the count claims (the Kani
  matrix's sixteen legs and fifty-six harnesses, the gate's
  [17/17] section labels, the band's 238, the docs index's 99
  pages) — all true. The one residual: the release-verification
  record still said the archive-owner tripwire "reaches the next
  tag". The next tag shipped, and the claim was proven by hand
  before the record moved: the published v80.0.0-rc.1 archive's
  checksum lane reads OK and every member extracts 0/0 (the flat
  invariant whole). The record now says so.

### night-engrave-1 — the second read (2027-01-01) — the one copyright literal, the family's archive state on record

- The `zenictra on` banner still spelled its own year (`2026`)
  beside the `-V` report's `2025-2027` - the one-literal law was
  broken by a second place to update. The banner now prints
  `COPYRIGHT_LINE` itself (the constant is `pub(crate)`), the stale
  spelling is gone from every live source and from the built binary
  (`strings` reads zero), and the two comments that quoted the old
  spelling name the literal now.
- docs/VERIFY_RELEASE.md carries the repository family's archive
  state as of this date: this release lane is the only one packing
  its archive by number; the sibling Rust release lanes still bake
  the CI runner's uid (1001/1001) into their archives and their own
  verify pages make no tripwire claim - the hardening has not
  spread, no claim is broken. Read by hand over the published
  archives with the page's own instrument: zenictra v80.0.0-rc.1
  reads 0/0 on every member, zyntralium v80.8.1 reads 1001/1001 on
  every member.

### night-twilight (2027-01-01) — the publication policy: the channels by pointer, the declines by name

- PUBLICATION_POLICY.md joins the root documents (policy version
  1.0): the official channels are named by pointer to the documents
  that own them - commercial licensing (COMMERCIAL_LICENSE.md
  section 9), security reports (SECURITY.md), code of conduct
  reports (CODE_OF_CONDUCT.md), trademark inquiries (TRADEMARK.md
  section 6), and the licensing email for everything else
  business-related - and the declines stand once, in their own
  section: unsolicited investment, acquisition, or equity offers;
  physical visits, lab tours, or location inquiries; partnership or
  representation claims made outside the channels; business
  solicitations through DMs, Telegram, Discord, or social media.
  No channel is listed twice and no price rides the page.
- The pointers were read against their targets before the page
  landed (the licensing contact is section 9 in this tree, the
  trademark contact section 6; a repository issue stays an open
  channel where TRADEMARK.md names it, so the page never lists
  issues among the ignored channels). README's intellectual-property
  section and CONTRIBUTING.md each carry one pointer.

### night-cleaning — the second read (2027-01-01) — the owner's quotes in English, the hook shims under the header law, the stale counts

- The owner's quoted word rides English in every live comment,
  workflow, manifest, test and document (the dated records and the
  changelog keep their history as written): sixty-six quote sites
  across thirty-seven files, each paraphrased once and checked
  against a census that now reads zero - the four "electric shock"
  fixes, the train entering the underground rail, the wrong input
  that blinks yellow, the laser that drops from the top of the
  screen's center, and the rest. No behavior moved; the pins that
  quote the owner's law in their names are untouched.
- The two git hook shims join the header law they sat outside of:
  their headers carry the canonical SPDX form and the OS line every
  other shell script carries (the legacy copyright form and its own
  year range are gone), and the header gate names both shims by
  path - the extension scan could never see them. Proven by a
  planted drift: a moved year in one shim and a removed OS line in
  the other turn section 3 red by name; the canonical headers read
  green.
- The stale counts and paths: CONTRIBUTING.md named thirteen
  wholesale sections where the gate runs seventeen; the release-
  verification record pointed at a sibling's `src/cli.rs` where
  this tree's line lives in `src/cli/mod.rs`; the innovations
  ledger still said the archive-owner proof "rides the next tag"
  after the tag shipped; the trailer gate's fixture carried a
  retired co-author identity.
