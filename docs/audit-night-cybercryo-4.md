<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-cybercryo-4..18 audit (2026-12-26)

The owner's ask, as the night received it: verify the 600-LOC
precision law complete or name it a gimmick, with real proof — and
finish it, no mercy: every tracked `*.rs` over the cap gets split,
then the section-15 warn flips hard; keep the CI watched until
green; improve the oQs face again (the owner's report: still hard to
read at small sizes, the curved words worst, `9` against `g`
indistinguishable); and fix the verbose lane's staircase — the
`zenictra: ...` lines walking down and off the right edge of the
terminal under raw mode. The discipline held: every number below was
printed by a script, a test, or an image that was actually looked
at, and what was not verified is named as not verified.

## 1. What landed

- **The staircase fix (night-cybercryo-4).** The terminal guard's
  raw profile cleared `OPOST` wholesale, so every `\n` the player
  wrote under the guard landed one row down at the previous line's
  write column — the staircase, deterministically, exactly as the
  owner's log read. The guarded profile keeps the kernel's output
  disciplines on now (`OPOST`/`ONLCR` ride untouched): the input
  stays raw (`ECHO`/`ICANON`/`ISIG` off, the Ctrl+C forward
  unchanged), and the drop restores the descriptor it actually
  engaged (`engage_on_fd` carries the fd). The law is pinned on a
  real pty: the wire test writes the owner's own saved-at line and
  proves `\n` arrives as `\r\n` on the master side, the input
  clears land, and the restore is byte-faithful.
- **The fuzz include law reads code again (night-cybercryo-5).**
  The three fuzz targets had failed since the font split — not on
  logic, on a COMMENT: the arrow re-export note in `font.rs` carried
  a module-qualified path token, the precheck greps the raw text of
  the three path-included sources, and the prose read as law. The
  prose spells the re-export without the token now; the precheck
  loop passes on the tree.
- **The Kani lane's frame legs name their real seat
  (night-cybercryo-6).** The 600-LOC split moved the ring/frame
  grammar into `kani_frame.rs` nested as `frame_proofs::proofs` —
  the harness NAMES stayed, their fully-qualified paths gained the
  nested seat — and `kani.yml`'s three frame families kept pinning
  the old seat with `--exact`, so the verifier answered honestly
  ("Failed to match the following harness(es)") and ring-capacity,
  touch-frame and touch-books went red on every push since e197c80
  while the four key-domain families proved green. The repin
  carries the real path for all fourteen frame harnesses; the two
  module comments that claimed the names were unchanged state the
  true shape; the moved-whole copy's four dead imports (the parent
  module's key-domain list the verifier's own warnings named)
  retired.
- **The cadence pin runs again (night-cybercryo-7).** The
  three-press gesture law sat in the scene lane compiled as a plain
  fn: no `#[test]`, no caller, run by nothing. A walk over every
  col-zero fn without a `#[test]` above it found exactly one
  orphan; the attribute is back and the law executes.
- **The scene lane splits (night-cybercryo-8).** `scene_tests.rs`
  (2882 lines, the largest tracked debt) cut at top-level `#[test]`
  boundaries into six parts — 527/588/589/488/485/241 lines, every
  test byte-identical, imports re-tailored per part on clippy's own
  verdicts, the wiring in `scene.rs` naming the six seats, the miri
  scope following (the scene filter drops its trailing `::` so one
  seat covers `tests_2..tests_6`, `miri.sh`'s audited list and
  `miri.yml`'s scene lane in lockstep with the drift net). The
  five-part estimate was honest and wrong: the lane's indivisible
  seams (a 177-line paint pin, a 130-line engraving walk) admit no
  contiguous five-way cut under the cap; six is the smallest honest
  partition.
- **The paint lane splits (night-cybercryo-9).**
  `scene_paint_tests.rs` (2392 lines, the last over-cap file) into
  five parts — 509/467/506/517/415 lines, every test
  byte-identical, the walk climbing to the TOP of each test's
  attribute stack (the miri-admitted `cfg(not(miri))` boxes carry
  two attributes; cutting at `#[test]` alone strands the cfg —
  rustc named it), the family's shared ink counter moving to the
  testkit all five parts read, the miri paint filter following the
  same one-seat-covers-the-parts shape. The four-part estimate was
  honest and wrong the same way; five is the smallest honest
  partition.
- **The burn-down window closes (night-cybercryo-10).** Eleven
  pre-split files sat over the cap when the law landed; nine split
  across the earlier waves and the last two split the previous two
  commits. The tree is green, so section 15 fails the run again
  under the wholesale pipefail — the way the TEMP-WARN's own
  comment always promised ("the flip is its own commit, never
  forgotten here"). The estate law's row in `docs/RULES.md` names
  the hard date.
- **The nine stands a straight tail (night-cybercryo-11).** The
  first face's 9 ended in a left curl — the very stroke language
  g's under-sweep wears — so the pair was bowl-plus-left-curl one
  row apart, and the shift-aligned distance sat at exactly the 4-px
  floor. The rebuilt `DIGITS[9]` stands the tail straight: the
  bowl's right rim runs to the baseline in three stem rows, no
  curl. The pair's shift-aligned distance moves 4 -> 6 px, the
  direct 18 -> 19. The face law holds untouched: 9 keeps its
  classic-fallback seat, every font pin passes unchanged except the
  two comments that described the old thin diagonal, and a new pin
  owns the structure (three straight stem rows, no curl) plus the
  pair floors (9 vs g at 8, 9 vs q at 4).
- **The docs.** The stale references the round invalidated were
  chased: the INNOVATIONS instrument line that pointed the pill-ink
  pins at the family's first part now names the part that holds
  them, the RULES row carries the hard date, and this record is the
  round's own dated seat.
- **The CI watch's own tail (nights 12-18).** The round watched
  every push's lanes and fixed what the lanes named: the fuzz
  precheck fix opened the door to the harness builds' own
  zero-warning law (the font re-export reads unused standalone; the
  allows ride the harness modules — the include law's own stated
  shape) and Fuzz went green; the wholesale lane's line-length law
  priced the Kani repin's two longest pins at 121 characters — the
  split's inner `mod proofs` wrapper retired (a copy artifact, the
  paths one seat shorter, the names never moved) and Kani went
  green whole for the first time since e197c80; the miri wall moved
  16 -> 24 on twenty consecutive kill records; the wall's first
  full run named what it had been burying: the keyboard field's pin
  read past its mirrored canvas (index 38422 in a 38400-element
  twin — miri-only, the native canvas never wears it), the walk now
  clips to the canvas the paint clips to, pinned green under the
  local interpreter (164 s); the mirrored seats' native-only
  imports carry their own gate; and the paint family split AGAIN at
  its own weight seam (the early pins | the deep estate), the
  compactness law's own instrument, so every miri leg fits the cap
  the measured way.

## 2. What was verified

- `./scripts/build.sh check-all -q` — exit 0 in 14 s on a warm
  tree: `cargo fmt --check` clean, `cargo clippy --all-targets --
  -D warnings` clean, `cargo test --locked --bin zenictra` 410
  passed / 0 failed / 3 ignored (409 after the terminal and cadence
  work, 410 with the straight-tail pin). `cargo-audit` and
  `cargo-deny` were not installed in the sandbox and soft-skipped —
  the Security Audit CI lane is their verdict.
- `bash scripts/gate-keepers.sh` — all gates passed, section 15
  printing the green hard verdict.
- `scripts/gates/check-loc.sh` — all 147 tracked `.rs` files within
  the 600-line cap, zero over.
- `python3 scripts/proof/audit_keys.py` — exit 0: the written
  domain, the kernel filter, the kernel header and the face agree.
- The pty wire test (the staircase fix's own pin) — green, on a
  real pty pair, in the suite.
- The pair, measured (the session script `font_preview.py`, parsing
  the tables straight out of the sources the way `audit_keys.py`
  does): shift-aligned 9-vs-g 4 -> 6 px, direct 18 -> 19; 9-vs-q
  direct 14 px. And the face was RENDERED twice at 9x from the
  parsed tables — before and after, digits row, the 9/g/q/0/8/6/b/d/p
  trio, the alphabet, the owner's own saved-at line — and both
  images were LOOKED at: the curl and the stem read as two shapes.
  The eye check cybercryo-1 could not do, this round did.
- The fuzz precheck loop over `src/keys/mod.rs`, `src/ebpf/filter.rs`
  and `src/overlay/font.rs` — zero crate-path tokens.

## 3. What was NOT verified here, stated

- **The compositor lanes.** The proof battery, the supermassive E2E
  and the resource contract need a display server and uinput; this
  sandbox has neither. CI's Proof, E2E and Resource-Contract lanes
  are their verdict — watched, not run.
- **The Kani and Miri lanes locally.** Kani 0.68 is not installed
  here; the repinned frame families' green is the CI Kani lane's
  verdict on this push. The miri lane rides CI for the full scope —
  ONE pinned test (the keyboard field's) ran under the local
  interpreter to name its failure exactly, and its fix carries the
  local green.
- **The A/B benchmark.** The repo's perf instruments (the render
  bench rode the suite green; the storm/latency/witness batteries)
  need the compositor lanes or are table-local: a glyph-table swap
  moves two pixels of ink, and the render bench's own rows passed
  unchanged. The 10-second A/B the discipline asks for ran as the
  before/after image pair above — the visual metric the owner
  named — plus the numeric pair distances; the FPS band is CI's.

## 4. Residuals, reported and not cut

- The 9 against the q: the straight tail makes the shifted 9 one
  crown row off the q — shift-aligned 1 px, the same residual class
  the estate already accepted for `i`/`l` at 1 px, while the direct
  comparison holds 14 px and the crown is the at-a-glance cue (the
  1's own language against l and i). A 5x7 grid with a no-adding
  generation law has no third tail: left curl (the old 9), straight
  stem (this 9), or nothing.
- `i`/`l` (1 px) and `c`/`o` (2 px) stand as cybercryo-1 left them:
  the smallest canvas has no more room, and the no-adding law
  blocks the serif that would split them.
- The strict-2-minute local gate ran warm; a cold tree pays the
  nested eBPF build once (~1 min) on the first run, by design.

## 5. Limits, stated

The round changed the terminal guard's output lane, one comment the
fuzz law reads, the Kani lane's harness pins, one restored test
attribute, two test files' shapes (pure moves), one gate's verdict
mode, and one digit glyph. It moved no pin that was not the
deliberate 9, no version, no tag, no key: the domain stays the 50
keys, the guard's input discipline is untouched, and every CI lane
this sandbox cannot carry is named above with its owner.
