<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-cafe audit (2026-12-25)

The owner's asks, in the order this session answered them. Every
claim below is either a pinned test, a captured byte comparison, or
an honest statement that a thing was not done.

## 1. Complete precision: real, not a gimmick — and already at peak

The ask: "verify complete precision works or gimmick ... prove 100%
it works real ... skip if peak, don't over-engineer". The verdict,
after reading every precision surface in the tree: **the precision
story is honest, measured, and at peak — nothing to fix.**

- The tree never claims nanosecond precision. The night-masterzen-1
  audit grepped every surface (README, FAQ, glossary, changelog,
  sources, scripts, workflows, tests, fuzz) and found exactly one
  `nano` token: a test-fixture directory name built from
  `Duration::as_nanos()` — a uniqueness stamp, not a claim
  (`docs/FAQ.md`, "Does zenictra have nanosecond precision?").
- What IS claimed is bounded and executable: per-key latency is
  measured with a nanosecond-resolution clock read at millisecond
  honesty; `pause_ns`'s wait side is pinned by CI rows
  (night-master-infra-1) — the clock row proves the monotonic read
  resolves below a microsecond (a microsecond-quantized source fails
  the row by construction) and the wait row proves the spin lands
  inside its budget; the click pacing rides the kernel's
  microsecond evdev stamps, reported in whole milliseconds
  (`docs/ENGINE.md`, `docs/INNOVATIONS.md` night-cybergym-2 and
  night-cybergym-13).
- The engine profiles ("adaptive / low-latency / balance") were
  measured live against their spin-tail budgets
  (`the_engine_profiles_buy_their_precision`), so the precision the
  profiles buy is a number, not a word.
- Therefore: **skipped** per the owner's own rule. Adding more
  metrology to an already-pinned lane would be over-engineering at
  peak.

## 2. One name everywhere a human reads it

The set-master sheet's engine row was the last surface carrying the
retired `scheduler-engine` brand; it now reads
`oxyzenQ-77ADC: <profile>` like every other surface, and the FAQ,
INNOVATIONS, README and the sheet's test pin carry the same name.
The night-cybergym-8 name law's historical sentences (the ZXQ-77
settings system and the ZXQ-O2 engine profiles the name replaced)
keep their history. The `Dragon Guard` CI names are the estate's
cross-project guard brand — the zyntralium reference carries the
same names — and cosmostrix's dragon engine keeps its name per the
owner's word.

## 3. The zyntralium reference: what was compared, what changed

The reference was cloned and BUILT in this sandbox
(`target/release/zyntralium`, v80.8.1) and its `--help`, `-V`,
`doctor` and `--check-update` bytes captured; zenictra was rebuilt
and compared line by line.

- **-h/--help:** zenictra carried three grouped headers
  (`Run:` / `Read:` / `Set up:`) where the reference answers one
  `Commands:` header over the whole verb lane. The groups are gone;
  the verb blocks, their order, the banner grammar, the Usage and
  Examples byte laws and the Global options row law stay. The
  header-touch blank law keeps its test.
- **-V:** the Depth-matrix line now ends with the commit-signature
  verdict the build stamped (`commit-sig=<verdict>`), the reference
  line's trailing field, appended after the pinned layers token so
  the fingerprint-token parsers keep their handles. This sandbox's
  lane stamps `unsigned` — the honest degraded state (the clone's
  commits are deliberately unsigned by the owner's policy).
- **doctor:** compared field by field — the same banner grammar, the
  same aligned `Key:      value` rows, the same Warnings block, the
  same exit discipline. No change needed; the row CONTENTS are
  product facts (zenictra reads Wayland/uinput/tap rows, the
  reference reads cgroup/BPF rows) and must differ.
- **--check-update:** zenictra's surface already rides the
  reference's shape (the banner, the aligned Current/Latest/Status
  rows, the never-sudo cooldown). The reference's capture in this
  sandbox hit GitHub's rate limit, so only its error path was
  captured; the success paths were compared from the source, not
  bytes.
- **ebpf-prebuilt:** the directory the owner asked about EXISTS in
  the tree and on origin main (verified through the GitHub
  contents API): `manifest.toml` + `zenictra-tap.o`, the same
  schema-2 blake3 shape the reference carries. The reference has two
  objects because its tap splits into an observer and a limiter; a
  product fact, not a structural gap.

## 4. The tree contracts

`.markdownlint.json` and `.ruff.toml` joined the tree with the
reference's exact rule sets (the explicit-select lint core
E4/E7/E9 + F + I, the 100-column house style), adapted to this
tree's voice. Deliberately NOT copied, with reasons:

- `actionlint.yaml` — the reference's file allowlists the
  `ubuntu-26.04` runner labels its fleet uses; this tree runs
  `ubuntu-24.04` / `ubuntu-24.04-arm`, labels the pinned actionlint
  1.7.7 already knows. An allowlist here would list labels this tree
  never uses.
- `legacy-for-test/`, `proofs/`, `repos-for-ci/`,
  `an-honor-to-curiosity.md` — zyntralium's own content (its
  micro-VM fixtures, its CI helper estate, its prose). A copy here
  would be a lie in zenictra's voice; a zenictra equivalent is the
  owner's call, not a port job.

## 5. The verbose line discipline (the carry-over ask)

The foreground `-v` terminal answered three print laws, all cut:
every banner carried its own blank-line padding; the
`[set]`/`[play]` marker printed without a newline so the next line
glued onto it; the letter run printed bare concatenated tokens.
The discipline is now one shape end to end: every banner and every
marker ends its own line, letters always start at column 0 and ride
space-separated (`a b up down`), and a banner that lands mid-run
closes the letter line first — including at the four drain lanes
that lacked their close (the rebind lane, the toggle's settle print,
the drop loop, the layout load). The proof battery's marker law is
kept: the marker stays the toggle's last bytes, its newline within
the 16-char tail.

## 6. The junk law

The night-cybergym-18 hardening (`70df45d`) stands: `__pycache__/`,
tool caches at any depth, virtual environments, `node_modules`,
coverage output, desktop debris, swap files, logs and core dumps
are ignored; re-verified this session by planting
`__pycache__/probe.pyc` and `junk.tmp` (both report ignored, both
removed). No tracked file matches a new pattern.

## 7. Limits, stated

- No compositor and no `/dev/uinput` in this sandbox: the CLI
  surfaces were verified by capture on real binaries (both projects
  build and run here), but the player's live behavior remains the
  owner's seat's verdict.
- The reference's `--check-update` success path was compared from
  source, not captured bytes (this sandbox hit GitHub's rate limit
  on the reference's lane).
- CI at writing: the round-1 head (`c0151cf`) went fully green
  before the newer pushes superseded its lanes; the final head
  (`1f36daa`) was still running. The watch continues in the
  session's tail — the report states the final verdict.

Commit ladder, one task per commit, all pushed with
`Signed-off-by:` trailers: `c0151cf` (names), `3de5592` (reference
UX), `5173ec1` (tree contracts), `1f36daa` (verbose discipline).
