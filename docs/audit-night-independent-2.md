<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-independent-2 — the infra fleet completion

Task: the owner's standing order, restated — the total infra mirrors
zylaxion end to end (CI first, then docs, readme style, code of
conduct, trademark, scripts, contact email, license, proof, the law
inventory), before the owner ever tries zenictra on the local
machine. The three standing demands ride with it: the kernel floor
6+, no X11, no serde; the zylaxion parity end to end; and the CI
proof that zenictra runs (the python battery: floating window, tap
input, performance). night-independent-1 landed the first honest
subset and named its deferrals; this task closes the deferrals that
have real content today and names the ones that still do not.

## Foundation re-audit (the "gimmick" question, re-verified)

- gitconfig identity: the sandbox carried "Z User" / z@container
  again (the session resets it) — fixed to rezky_nightky (oxyzenQ) /
  130107241+oxyzenQ@users.noreply.github.com before any work.
- The inherited state (commit 3d2ce5c, night-frontier-3) was cloned
  fresh and re-read; the live CI verdict was queried from the GitHub
  API before anything changed: all four standing lanes green on the
  standing head (Dragon Guard CI, Security Audit, Gate-keepers,
  Proof). The independent-1 verdict holds: not a gimmick.
- The serde facts re-measured, not remembered: the root lock
  resolves 60 crates and carries zero serde-family members; the ebpf
  lock carries the four documented aya-build passengers
  (serde, serde_core, serde_derive, serde_json), version-exact,
  shape-guarded by scripts/gates/check-dep-bans.sh. The floor is
  6.1 everywhere; no X11 lane exists in the tree.

## What landed (one task, one commit, the hook live)

1. `c2e0ba0` — the docs estate completion: CODE_OF_CONDUCT.md,
   CLA.md, QA.md. zenictra-shaped, not zylaxion copies: the CoC
   carries the honesty-laws clause (a fake verdict is theft of
   trust), the CLA carries the zenictra gate contract (kernel floor,
   serde ban, proof battery, commit shape, the no-bump law), QA.md
   answers five real owner questions with file-sourced facts.
2. `4f4e6f9` — the fuzz lane: fuzz/ (its own workspace), three
   targets path-including the exact pure sources the binary ships,
   the committed seed anchors, the corpus stay-out-of-git law, and
   fuzz.yml (60s per push and PR, 300s on dispatch, the corpus cache
   that grows one asset across runs). The zylaxion include law rides
   verbatim: the included sources must stay crate-import-free, and
   the workflow precheck fails loudly on drift.
3. `dee9f83` — the miri lane: scripts/lib/miri.sh (the audited pure
   families, the admission law, the target/miri-stamp contract),
   build.sh's miri mode (one implementation, two surfaces — the
   contributor's local command is CI's command), and miri.yml
   (--no-install is CI's contract: the pinned toolchain is the only
   nightly the lane may ride).
4. `024ce13` — the CodeQL lane: the Rust security analysis,
   unfiltered push/PR/dispatch, the one deliberate moving-tag
   exception (github/codeql-action, the zylaxion law), no apt
   surface (the pure stack needs no host headers).
5. `4a4a788` — the dependency maintenance lane: Sunday 03:00 UTC
   (10:00 WIB) cron, the scan_only dispatch (the owner's red
   button), scripts/dev/update-deps.sh refreshing EVERY tracked
   lock (root, ebpf/, fuzz/ — a root-only refresh lets the siblings
   drift), the drift shipped as a pull request from
   chore/deps-YYYY-MM-DD, check-all gating the refreshed tree
   before the branch pushes. The one persist-credentials exception,
   named in the workflow header. The zylaxion AXP1-ZnQ mirror
   machinery stays unported — copying it would reference scripts
   this tree does not carry, the exact gimmick the owner banned.
6. `6297b6e` — the pr-hygiene lane: the daily 03:30 UTC sweep that
   closes the expired weekly namespace with a dated comment and a
   branch delete; human work never touched; the honesty rules
   carried whole (an unreachable queue is an honest skip, expiry is
   the PR's own created_at, a zero-close sweep with candidates fails
   and names itself).
7. `c6224f7` — the gates growth and the commit-time hook:
   gate-keepers.sh at nine sections (0: the core.hooksPath
   self-install; 9: the actions-pin freshness engine), the named
   extension-less 755 exception for .githooks/pre-commit, the named
   binary-fixture exception for fuzz/seeds/ in the language gate,
   check-actions-pins.sh (warn default, honest skips, CURRENT
   verdicts cached under the git dir keyed on the workflows' content
   hash), check-commit-gate.sh + the pre-commit shim (the version
   mirror and the staged permissions law fail-closed, the pin sweep
   advisory), and gate-keepers.yml forwarding the per-run
   GITHUB_TOKEN so section 9 reads parsed verdicts on the runner.
8. This commit — the docs sync: README (the fleet paragraph, the
   scripts layout), RULES.md (five new law rows and the pin-law
   row's new enforcement seat), NOTES.md (the pointer),
   CHANGELOG.md (the dated entry), and this record.

## Verification matrix (honest)

Verified for real, in this session, on this machine:

- The rust gates, run separately from the capped check-all
  invocation: cargo fmt CLEAN; cargo clippy --all-targets
  --all-features -D warnings CLEAN; cargo test 37/37 green (the
  miri-ignore edit is test-only; the suite grew nothing).
- The miri lane locally: nightly 1.102.0 + miri 0.1.0;
  ./scripts/build.sh miri PASSED (25 tests, 0 fail, 10.1s). The
  first run FAILED honestly — the player's process-table test calls
  the foreign libc kill(2) — and the fix is the admission law's own
  named cfg_attr(miri, ignore), not a scope weakening.
- The fuzz lane locally: nightly + cargo-fuzz 0.13.2; all three
  targets compile; three 8-second smoke sessions ran
  3.3M/3.5M/3.5M execs with zero crashes. The first build caught a
  real harness bug (the renderability law named keys::glyph; glyph
  lives in the font module) — the fix spans both included sources,
  which is the law's own shape.
- The gates: the wholesale gate-keepers.sh green through all nine
  sections locally (the pin sweep honest-skipped before the token
  was forwarded; with credentials the engine reported 4/4 pins
  CURRENT — checkout, cache, rust-cache, upload-artifact, each on
  its release commit). The pre-commit hook fired live on every
  commit from dee9f83 onward — the commit gate is not a story, it
  ran.
- The lint quad locally (the gate-keepers.yml pins): actionlint
  1.7.7 CLEAN over all eight workflows, yamllint 1.38.0 CLEAN (the
  four pre-existing ci.yml comment warnings are tolerated, exactly
  as on the green main), codespell 2.4.3 CLEAN with the seeds skip
  named in .codespellrc.
- The bash surfaces: bash -n over build.sh, lib/miri.sh,
  update-deps.sh, pr-hygiene.sh, gate-keepers.sh, both new gates,
  and the hook shim.

NOT verifiable here (the sandbox is uid 1001 on kernel 5.10.134 —
below the 6.1 floor the battery itself enforces):

- The proof battery's live run: unchanged by this task (zero
  product-source edits — src/ carries no diff), and its verdict
  belongs to the CI proof lane on the runner kernel, as always.
- The first live verdicts of the new lanes (codeql analysis, fuzz
  sessions on the runner, miri on the runner, the Sunday
  maintenance PR, the daily hygiene sweep): this task's CI
  observation is their acceptance run, recorded below.

## Named deferrals (the honesty law: superseded plans get named)

- **kani.yml** — Kani needs a proofs module (bounded-model-checking
  harnesses over the pure laws). zylaxion's is src/engine/
  kani_proofs.rs, twenty harnesses deep. Inventing a zenictra proofs
  module is core-adjacent work, not infra: it needs its own task,
  its own measurement rounds. The floor-parse and filter laws it
  would prove are pinned by 37 unit tests and three fuzz targets
  today.
- **The release era (release.yml, reproducible.yml,
  resource-contract.yml, crates-io.yml)** — these lanes gate on
  tags and artifacts that do not exist until the owner cuts the
  first release. Porting them now would mean inventing release
  decisions (artifact matrix, signing, provenance) that are the
  owner's calls. The version law stands: no bumps, no tags.
- **The supermassive-e2e KVM kernel matrix** — zylaxion's
  below-floor CI leg. zenictra's floor is 6.1 and its proof battery
  already owns the above-floor runner verdict on every push; a
  below-floor matrix contradicts the floor law until the owner
  says otherwise.

## The CI observation (this task's acceptance run)

Recorded after the push: the standing lanes (ci, audit,
gate-keepers, proof) must stay green, and the new lanes (codeql,
fuzz, miri) must verdict on their first run — plus the dispatch
verdicts of the two clock lanes (maintenance scan_only, pr-hygiene)
fired by hand so neither waits a week for its cron to prove
itself. The ledger, exactly as it happened:

1. The push landed (`3d2ce5c..c2fe528`, nine commits) and **all
   seven push lanes went green on the first run** — no iteration
   was needed:
   - Dragon Guard - CI — success — actions/runs/49124212453
   - Dragon Guard - CodeQL — success (first analysis) — actions/runs/49124212513
   - Dragon Guard - Fuzz — success (3 targets x 60s) — actions/runs/49124212471
   - Dragon Guard - Gate-keepers — success (nine sections) — actions/runs/49124212461
   - Dragon Guard - Miri — success (first interpreted run) — actions/runs/49124212523
   - Dragon Guard - Proof — success — actions/runs/49124212455
   - Dragon Guard - Security Audit — success — actions/runs/49124212444
2. The Proof lane's verdict on the new head, read from the run log:

       PROOF-VERDICT: PASS (29 probe(s), 0 skipped)
       the floating bubble renders on the compositor — PASS
       F8 hides the bubble — PASS
       every injected keydown is observed by the player — PASS
       the tap-to-player path is fast — PASS
       the ring buffer keeps every event under burst (60/60) — PASS
       the player exits through its own banner — PASS

   The owner's no-3 demand (CI proves the floating window, the tap
   input, and the performance before the owner ever tries it
   locally) holds on the new head, not just the inherited one.
3. The two clock lanes, dispatched by hand, both green:
   - Dragon Guard - Dependency Maintenance (scan_only) — success —
     actions/runs/49125303119; the log carries the dry drift
     verdict over all three lock surfaces (root, ebpf, fuzz) and
     the honest "nothing was written" close.
   - Dragon Guard - PR Hygiene — success — actions/runs/49125305665
     (the sweep walked an empty queue: "queue empty - nothing to
     sweep" is the honest shape of a repo with no bot PRs yet).
4. The wholesale gate caught this session's own drift before the
   push (the name-casing law on four new script headers, the
   language law on one arrow glyph) — commit c2fe528 is that fix,
   and the nine-section verdict after it is green locally. The
   gates policed their own author; that is the point of them.
5. The ledger commit itself (eb008bf) rode the same fleet: six
   lanes green, the Proof lane FAILED at apt-get update — the
   runner image's packages.microsoft.com noble repo answered 403
   "no longer signed", the exact third-party-repo failure the
   zylaxion kani lane documents and armors against (the same step
   had passed at 14:53 on a different runner). Not a battery
   failure; a missing armor plate. Commit b7c1c12 lands the
   hardened idiom (the fast path installs from the image's lists,
   only a failed fast path earns the update lane, the update
   attempts run with the third-party repos disabled, three named
   attempts inside their own kill timers).
6. The standing head is b7c1c12: **all seven push lanes green** —
   CI (actions/runs/49126290527), CodeQL (49126290596), Fuzz
   (49126290614), Gate-keepers (49126290702), Miri (49126290643),
   Proof (49126290600), Security Audit (49126290669). The
   observation obligation is met: every lane of every push in this
   task was observed to completion, and the standing state of main
   is a fully green fleet.
