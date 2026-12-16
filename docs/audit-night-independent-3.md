<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-independent-3 — the total infra parity and the 6.6 law

Task: the owner's three mandates, restated — the kernel floor moves
to 6.6 LTS ("minimum support kernel itu versi >6.6 lts+"; no X11 and
no serde ride unchanged), the total infra mirrors zylaxion end to end
(CI first, then docs, readme style, code of conduct, trademark,
scripts, contact email, license, proof, the law inventory, the
pricing), and the CI proves zenictra runs before the owner ever
tries it locally (the python battery: floating window, tap input,
performance). night-independent-2 closed the fleet's first half and
named three deferrals; this task closes all three and lands the
owner's floor law.

## Foundation re-audit (the "gimmick" question, re-verified)

- gitconfig identity: the sandbox carried "Z User" / z@container
  again (the session resets it) — fixed to rezky_nightky (oxyzenQ) /
  130107241+oxyzenQ@users.noreply.github.com before any work.
- The inherited state (commit 91996c3, night-independent-2) was
  cloned fresh and re-read; the live CI verdict was queried from the
  GitHub API before anything changed: all seven standing lanes green
  on the standing head (CI, CodeQL, Fuzz, Gate-keepers, Miri,
  Proof, Security Audit — runs 49126805676..49126805869). The
  Proof lane's log carried the owner's no-3 demand verbatim:
  PROOF-VERDICT: PASS (29 probe(s), 0 skipped) — the bubble renders
  (5024 px), F8 hides it (0 px), the tap delivers 10/10 letters at
  median 0.0 ms / max 0.3 ms, the burst rides 60/60, the lifecycle
  is clean. The independent-2 verdict holds: not a gimmick.
- The pricing and contact parity re-measured against the zylaxion
  README: the tiers ride the same numbers ($1,899 / $2,199 /
  $19,999 / $79,999 + $25,999.80 maintenance), the support policy
  and the licensing contact (oxyzenQ@proton.me) match — no drift.
- The baseline gates ran locally: fmt CLEAN, clippy -D warnings
  CLEAN, tests 37/37 — matching the live CI verdict.

## What landed (one task, one commit, the hook live)

1. `e8803c5` — the kernel floor moves to 6.6 LTS: the loader's
   comparison cell, its messages, the tests (6.1 is the pinned
   supersession case and refuses; the 6.6-rc shape admits by the
   numeric-prefix law), the floor law row, the QA answer, the
   compatibility record's dated history entry.
2. `f2b70a6` — the proven-laws lane (kani.yml +
   src/ebpf/kani_proofs.rs): eight bounded-model-checking harnesses
   in three families (the per-cell reshape of the continuation
   section later widened the lane to twenty-two proofs — the eight
   this commit landed are the six symbolic harnesses plus the two
   corpus walks the reshape retired) — the 6.6 floor verdict equals
   the numeric (major, minor) law over the symbolic release space
   (single- and two-digit minors), the rc suffix is
   verdict-neutral, the component parser is suffix-blind, the
   observation domain is EXACTLY the written evdev rows plus F8
   over all 2^32 keycodes, the filter and the keys table cannot
   drift, every letter glyph is 5-bit-bounded, non-empty, and
   case-folded to one shape.
   Solver boundedness is a design law: every symbolic string a
   harness walks is a one- or two-digit release component (the
   zylaxion string lesson, applied at harness-writing time). The
   root manifest registers the verifier's cfg name; the loom
   verdict rides the header, answered honestly: no loom.
3. `3999f3f` — the release era, dormant until the owner tags: the
   strict-tag Release lane (v3/v4 gnu tiers, full RELRO, the
   reproducible chain's own redacted flag string, the flat-archive
   invariant, three checksums, the fail-closed pinned-signer GPG
   import over the owner's SIGN-CI subkey, the inventory-asserted
   draft-then-publish), the two-host reproducible chain with the
   committed deterministic recipe (no alsa, no alias system — this
   tree carries no C dependency to cross-compile), the CI-gated
   crates.io publish with the 413 size gate and the registry
   idempotency probe, docs/VERIFY_RELEASE.md, and the owner's
   public-key assets (assets/gpg/ — the same maintainer identity
   both estates share).
4. `e02dfc0` — the resource contract: the RRC session over the
   release binary (SURFACE / TAP / SEAT / COLD / WARMUP / HIGH-OP /
   DRAIN), the parser tier selftested rootless (24 checks, PASS in
   this session), the first-contract RSS ceiling named
   calibration-open, the machine-readable report as an artifact,
   the RRC-VERDICT sentinel.
5. `3a1506d` — the supermassive engine: the whole-chaos battery in
   the zelynic lineage's shape (journey with every refusal shape
   named, tap metrics over all 26 letters with percentiles, the
   bubble render metrics — dirty cells, density, entropy, cadence —
   the 500-key storm, the idle witness, the static/repro/BTF
   batteries, the no-residue drain). The self-test lane ran for
   real in this session on the built release binary (15 probes,
   PASS), and its first run caught the author's own regex flagging
   the project's zero-X11 claim TEXT as an X11 surface — the fix
   moved the probe to the honest face of the law (soname linkage,
   case-sensitive). sm_ux is named-skipped in the engine's doc: the
   CLI is five verbs, no palette layer exists to audit, and
   inventing one would be theater.
6. `f40eaba` — the cross-arch parity lane: the whole proof battery
   on the arm64 runner (the bootstrap and the pinned bpf-linker
   carry aarch64 prebuilts) — an x86-only proof is a claim with an
   asterisk, and the asterisk retires here.
7. `89063c5` — the docs estate: FAQ, PHILOSOPHY, GLOSSARY,
   MAINTENANCE, UNPRIVILEGED_BPF_STANCE, EBPF_ONLY_VS_DAEMON,
   BRANDING, CREDIBILITY, and the docs index — written from this
   tree's own facts, every claim naming its instrument.
8. `b35d427` — the docs sync: the README's scripts layout and the
   CI fleet paragraph, the rules inventory's new law rows (the
   release era, the kernel matrix, the resource contract, the pin
   table, the SKIP-honesty row), the notes pointer, the dated
   CHANGELOG entry.
9. `5e2c320` — the gates police their own author: the wholesale
   gate caught the session's own drift before the push (one
   mixed-case example shape in the branding record, one uppercase
   header outside the identifier family in the size gate); fixed
   forward, nine sections green locally.

## The CI observation (this task's acceptance runs)

The push landed and the fleet widened from seven lanes to thirteen;
the observation ran across the fleet's iterations, each red naming
a real contract and each fix landing forward:

- `5e2c320` (nine commits): 13 lanes triggered; three red at
  `actions/upload-artifact@cf430e030ddb4ef0` — an sha that does not
  EXIST on the upstream repo (GitHub answered 422), inherited from
  miri.yml's never-fired conditional step and propagated by this
  session's release-era lanes. `5551e34` unified every pin to the
  real v7 sha and hardened the sweep to the lesson (every
  occurrence verdicts on its own sha; an upstream-nonexistent sha
  is the UNKNOWN verdict, blocking in every mode).
- `7f15d16` (the lint quad's two findings: SC2034's unused
  variable, SC2012's ls-over-wc) -> `35fab80` (the encoded-flags
  leak: CARGO_ENCODED_RUSTFLAGS, which cargo prefers over the plain
  var, carried kani's --kani-compiler and the release matrix's
  x86-64-v3 into the nested eBPF lane; build.rs's env-cleaned
  boundary now removes the encoded variants, and the exact command
  that failed on CI builds clean locally). The two-host
  reproducible chain went GREEN with the fix: byte-identical
  binaries on independent hosts.
- `9c43524` (the orchestration law: the journey leaves the pins
  planted) -> the supermassive runner lane's seat batteries rode the
  planted pins; `098865e` (the takeover spawns instead of blocking,
  the idle pair compares the last keyed frame, the instruments
  gained their voices) -> `d85ddce` (the pin-plane facts ride the
  failed spawn) -> the runner lane went GREEN (the whole chaos:
  journey, metrics, storm, idle, static, repro, BTF, drain).
- The E2E kernel matrix: the 6.1 bookworm witness leg proved the
  whole chain LIVE on the first attempt — attach refusing with the
  floor named, on/off/status refusing below-floor, no residue,
  MASS-VERDICT: PASS (the below-floor refusal witness) — while the
  ubuntu-kernel legs died at PID 1 on a single-argument note call
  under set -u (the builtin-kernel branch; the bookworm leg's deb
  ships modules, so it never hit that branch). `9c43524` fixed the
  argument; the guest legs' player failures then named themselves
  across three instrumented rounds (`c2d1397`, `c6f0561`, `a2c5fe8`:
  the player's own words, the pin plane's stat, the bpffs mount
  ids, the journey's bracket rows, the 50 ms watchdog). The chain
  the instruments assembled: the journey's own failure path was
  DETACHING the pins on a failed spawn (the detach's words
  swallowed by capture_output - the unlinker nobody could see), and
  the guest's headless seat died at the wl_shm allocator because a
  KVM micro-VM has no /dev/dri and the rootfs's /dev/shm mountpoint
  did not survive devtmpfs. `10fa971` + `da11ddf` fixed both (the
  failure path never touches the pins; WLR_RENDERER=pixman; the shm
  mountpoint created before the tmpfs lands).
- The standing head `da11ddf` (the fleet's final shape): TWELVE of
  thirteen lanes GREEN on the same commit - CI (49148533386), Gate-
  keepers (49148533384), Proof (49148533387), Resource Contract
  (49148533436), Supermassive (49148533474), Supermassive E2E
  (49148533467 - all six kernel legs: the 5.4/5.15/6.1 refusal
  witnesses AND the 6.6/6.8/head full batteries), Cross-Arch
  Parity arm64 (49148533416), Reproducible Release Chain
  (49148533368), CodeQL (49148533400), Security Audit
  (49148533404), Fuzz (49148533482), Miri (49148533377).
- The Kani lane: the filter-laws and glyph-laws families PROVED
  GREEN (each leg under two minutes, symbolic quantifiers over the
  domains the SMT carries natively), and the floor-parse family
  proved green after the parse flattened to manual byte scans. The
  floor-VERDICT harnesses carry the task's one measured open item:
  nine verification rounds, each landing a real fix that moved real
  cost - the corpus (60 pairs to the 13-cell boundary), the
  flattening (split + char-filter to manual byte scans, in the
  datapath itself), the pure module (the floor parse extracted from
  the aya-dragging loader so the verifier compiles the law alone),
  the borrow (FloorVerdict borrows the release; the verified path
  allocates nothing), the compile cache, the micro-matrix split,
  the concrete iteration, the static assert messages - and the
  string-slicing + byte-scan path through kernel_floor_verdict
  still outruns the cap in Kani 0.68's pointer model even with
  concrete inputs (the 13-release leg measured past 30 minutes, the
  3-release two-digit leg past 12; the rc and parse legs over the
  SAME function prove in under two minutes, which localizes the
  cost to the corpus-array reasoning, not the law). The floor laws
  are pinned TODAY by the 37-test unit suite, the filter_domain
  fuzz corpus, and the two passing Kani families; the floor-verdict
  harnesses are committed and ride the lane as the named open item
  - the next task's first move, with the whole trail above as its
  starting map. The run trail: 49134592384 (the E0603 privacy
  error), then the cap kills and cancels across seven pushes
  (49147411529, 49146190912, 49164396155, 49166252959,
  49168087703, 49170092887, 49177143710).

## The continuation: the standing item closes

The Kani floor-verdict harnesses' solver cost - the deferral
above's open half - fell to the reshape the trail was pointing at:
the corpus no longer walks as one harness iterating an array, it
rides ONE HARNESS PER CELL (macro-generated): a literal release,
literal numbers, a static assert message. No corpus array, no
byte indexing - the two shapes the pointer model multiplied
through nine rounds (and the walk's own byte helpers were
panic-shaped outside their corpus: a three-char cell reads
bytes[3] out of bounds, a "6.6.1" cell reads the dot and
underflows). The workflow enumerates all sixteen cells by name,
and the twelve-minute cap - the owner's own number - returns to
every leg.

Measured locally before the push, Kani 0.68.0 installed in this
sandbox: the 13-cell leg 0.34 s of solver time, the two-digit leg
0.34 s, the six symbolic harnesses 1.3 s - twenty-two proofs
green on a machine whose kernel sits below the floor the law
refuses. The first push's one red: actionlint 1.7.7 reads the
matrix object shape, and no leg defined the timeout property once
the carve-out died (the quad was not installed locally for that
push - it is now: actionlint 1.7.7, yamllint 1.38.0, codespell
2.4.3, all clean on this machine before the second push). The fix
names the deep leg's twelve minutes in the matrix itself.

The fleet's final shape on `e20f656` - THIRTEEN of thirteen
lanes GREEN on the same commit, the Kani lane's first full
green: CI (49241815810), Gate-keepers (49241815928), Proof
(49241815740), Kani (49241815868 - five legs, 65-81 s each: the
13-cell deep leg 81 s where thirty minutes once died), Resource
Contract (49241815833), Supermassive (49241815838), Supermassive
E2E (49241815825), Cross-Arch Parity arm64 (49241815971),
Reproducible Release Chain (49241816079), CodeQL (49241815828),
Security Audit (49241815892), Fuzz (49241815875), Miri
(49241815814). The shipped binary carries zero delta (the whole
change rides the verifier-only cfg): the product lanes re-proved
the datapath on the same push - the proof battery's probes, the
whole chaos, the contract session, the kernel matrix's six legs -
the A/B the benchmark law asks for, answered by the fleet itself.

## Named deferrals (the honesty law: superseded plans get named)

- **The Kani floor-verdict harnesses' solver cost** (recorded in the
  CI observation above, named here as the standing item) — the
  boundary corpus is committed and rides the lane; the harnesses'
  string-reasoning cost in Kani 0.68's pointer model is the one
  wall the task's nine rounds could not flatten. The floor laws
  themselves are pinned by the unit suite, the fuzz corpus, and the
  two passing Kani families. The next task's first move, with the
  trail as its map. CLOSED by the continuation section above: the
  per-cell reshape landed (one harness per cell, literal inputs),
  every leg green under the universal twelve-minute cap.
- **The IP-EVIDENCE and logo estate** — zylaxion's branding
  evidence tree does not port until the owner contributes
  zenictra's own creative assets; an empty scaffold would be
  theater.
- **sm_ux** — the zylaxion UX battery has no zenictra analog (the
  CLI is five verbs; no palette/spinner layer exists to audit); the
  M2 polish pass is its future home.
- **The provenance-words generator** — zylaxion's masked-signature
  system rides src/info/signature.rs machinery this tree does not
  carry; porting it would mean inventing a signature system, not
  infra. The release lane ships checksums + GPG without it.

## Verification matrix (honest)

Verified for real, in this session, on this machine:

- The rust gates: fmt CLEAN, clippy -D warnings CLEAN, tests 37/37
  green across every change; the floor tests pin 6.6 admit and 6.1
  refuse.
- The contract selftest: 24 checks, PASS (the instrument proves
  itself before the instrument proves the player).
- The supermassive self-test on the built release binary: 15
  probes, PASS — twice (after the static battery's regex fix and
  after the takeover/idle-pair fixes).
- The reproducible recipe's build shape: the exact RUSTFLAGS
  command that failed on CI builds clean locally with the
  encoded-flags fix.
- The gates: gate-keepers nine sections green locally through the
  name-case fix; the lint quad (actionlint 1.7.7 with shellcheck
  0.10.0, yamllint 1.38.0, codespell 2.4.3) CLEAN over all
  workflows.
- The bash surfaces: bash -n over every new script (the release
  recipe, the wait-for-ci watcher, the size gate, the contract
  driver, the engine, the guest init).
- The live fleet (13 lanes x 7 pushes observed to their verdicts):
  the run IDs ride the standing head's observation below.

NOT verifiable here (the sandbox is uid 1001 on kernel 5.10.134 —
below the 6.6 floor the battery itself enforces):

- The proof battery's live run: unchanged product-source behavior
  (the floor change is a stricter refusal; the CI proof lane is its
  verdict lane, as always).
- The Kani verifier's local run: CLOSED with the continuation - the
  verifier is installed in this sandbox now (Kani 0.68.0, CBMC
  6.11.0), and all twenty-two proofs ran green locally before the
  push (the timings ride the continuation section). The lane in CI
  stays the recorded verdict.

## The re-verification (2026-12-14): the live verdict re-proven, the bytecode residue hunted

A fresh session re-ran the owner's three mandates as a verification
pass (the "works or gimmick" question, asked again before the owner
ever touches a local machine), against the standing head `99f1f1d`:

- The gitconfig identity was re-checked first, as the session law
  demands: the sandbox carried "Z User" / z@container again (the
  session resets it), fixed to rezky_nightky (oxyzenQ) /
  130107241+oxyzenQ@users.noreply.github.com before any work.
- The live fleet, queried from the GitHub API before any change:
  THIRTEEN of thirteen lanes GREEN on the standing head - CI
  (49243425823), CodeQL (49243425784), Cross-Arch Parity arm64
  (49243425861), Fuzz (49243425862), Gate-keepers (49243425813),
  Kani (49243425950), Miri (49243425812), Proof (49243425844),
  Reproducible Release Chain (49243425888), Resource Contract
  (49243425912), Security Audit (49243425820), Supermassive
  (49243425917), Supermassive E2E (49243425854).
- The Proof lane's log re-read from the downloaded archive, not
  from memory: PROOF-VERDICT: PASS (29 probe(s), 0 skipped) - the
  bubble renders (5024 px changed in the anchored region, the 80x80
  bubble at the 24 px margin), F8 hides it (0 px differ from
  baseline), the tap delivers 10/10 letters with the per-key
  latency measured, the burst rides 60/60 with zero drops, the
  lifecycle, the drain, and the no-residue checks all green. The
  independent-2 verdict holds under re-verification: not a gimmick.
- The pricing and contact parity re-measured: the tier tables in
  both COMMERCIAL_LICENSE.md files match cell for cell ($1,899 /
  $2,199 / $19,999 / $79,999 OR $129,999 one-time +
  $25,999.80/year maintenance), and both support lanes ride the
  same two doors (opencollective.com/oxyzenQ-systems,
  oxyzenQ@proton.me). No drift.
- The standing deferrals re-read and re-affirmed: the IP-EVIDENCE
  and logo estate still needs the owner's own creative assets (an
  empty scaffold would be theater), sm_ux still has no palette
  layer to audit (the CLI is five verbs), and the provenance-words
  generator still rides signature machinery this tree does not
  carry. Skipping them remains the honest shape.

The hunt then audited the standing head's own tree - and found the
residue every standing gate had missed: FOURTEEN .pyc files under
scripts/resource-contract/__pycache__/ and
scripts/supermassive/__pycache__/, committed by the ledger commit
itself (99f1f1d, the very commit that declared the lane's first
full green). The failure chain, named honestly:

1. .gitignore carried no __pycache__/.pyc rule - the one line
   zylaxion's tree has carried since its own engine landed ("the
   supermassive engine is source, never bytecode"), the parity
   gap this estate's audit had never measured.
2. The spawn-side PYTHONDONTWRITEBYTECODE guard (gate-keepers.sh,
   bootstrap-ebpf.sh) only stops interpreters the gates themselves
   spawn from leaving bytecode beside them - it cannot see files a
   previous session's python runs already wrote and a later
   `git add -A` swept in.
3. The language sweep skips binary files by design ("binary
   artifact, not language") - correct for its law, blind for this
   one.
4. No gate swept the tracked set for bytecode. The residue rode
   the fleet's greenest commit unnoticed.

The fix (one unit, one commit, no over-engineering):

1. The fourteen .pyc files removed from the tracked set (git rm,
   both __pycache__ directories whole).
2. .gitignore gains the zylaxion rule verbatim in spirit:
   __pycache__/ and *.pyc ignored, the same comment shape, the
   engine estate's own words.
3. gate-keepers.sh section 2 - the section that already owns the
   tracked-file shape law - gains the tracked-bytecode sweep: any
   __pycache__ path or .pyc file in `git ls-files` fails the
   section. No section renumbering: every RULES.md row and every
   workflow reference to "gate-keepers section N" stays valid.
4. RULES.md gains the law row (one law, one line, one enforcement
   seat); this dated record and the CHANGELOG carry the sync.

The sweep's own A/B, run for real in this session before the
removal was staged: RED on the standing head (fourteen findings,
one per residue file - the exact failure the sweep was armed
against), GREEN after the removal (zero findings). The gate is
proven against the failure it was built from, not just against a
clean tree.

Honest limits of this session's local lane: the sandbox rides
kernel 5.10.134 (below the 6.6 floor - the runtime battery refuses
by design, as it must) and carries no sudo, so the runtime proof
lanes stay CI's verdict; and the product source is untouched by
this change (zero delta on the shipped binary - the change rides
.gitignore, the gate script, and docs), so the benchmark law's A/B
is answered by the fleet itself re-proving the datapath on the
push, the estate's standing precedent. The push's fleet verdict
rides the ledger commit below.

## The re-verification fleet (2026-12-14): the ledger

The fix commit `ad6d13c` burned the whole fleet on its first run
and every lane went GREEN without a single forward fix - THIRTEEN
of thirteen on the same commit: CI (49269237496), Gate-keepers
(49269237443, the tracked-bytecode sweep's first live CI
verdict), Proof (49269237476), Kani (49269237449), Miri
(49269237412), Fuzz (49269237462), CodeQL (49269237507), Security
Audit (49269237403), Reproducible Release Chain (49269237488),
Resource Contract (49269237446), Supermassive (49269237506),
Supermassive E2E (49269237470, all six kernel legs), Cross-Arch
Parity arm64 (49269237563).

The proof battery's verdict on the new head, re-read from the run
archive: PASS, 29 probes, 0 skipped - the numbers identical to
the standing head's (10/10 letters observed, the 5024 px bubble
render, the 60/60 burst with zero drops): the zero-delta
prediction the product-source-untouched change made, answered by
the fleet itself - the A/B the benchmark law asks for.

The lesson this observation adds to the estate's record: the
residue was found by a session that re-ran the owner's own
question ("verify complete works or gimmick") against the fleet's
greenest commit - and the green fleet hid it, because every
standing gate was green AND the residue was there. A green fleet
proves what its instruments measure; the hunt's job is to find
what they do not. The tracked-bytecode sweep is now one of the
instruments.
