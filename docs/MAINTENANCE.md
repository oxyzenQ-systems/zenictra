<!--
  SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# zenictra Maintenance Handbook

The maintainer lane: the commands and contracts that keep the gates
green, refresh the locks, and cut releases. Everything here is the
Owner's jurisdiction; contributors read this to understand why the
gates exist, not to run the levers.

## The version law

No agent bumps a version, no agent cuts a tag, no agent publishes —
the owner alone moves the release surface, through the single
sanctioned tool (`scripts/dev/version-to.sh`, night-infra-1):

```bash
./scripts/dev/version-to.sh v0.2.0 --commit
```

What it does (all lanes verified in-situ):

1. Validates the version shape (strict v-semver).
2. Runs the changelog ledger as a PRE-FLIGHT before any file moves
   (the zyntralium shape, night-cybermaster-7): the ledger must
   carry exactly one `## [Released]` and one `## [Unreleased]`
   heading, Released first, nothing but blank lines and bare
   version lines inside the Released block (a block sitting below
   Unreleased relocates above it, loudly; anything else refuses);
   the bump must be a step up from the ledger's top line by SemVer
   2.0.0 precedence — a pre-release promotes to its own release,
   any lower version refuses unless `--force` records the
   deliberate release-line reset.
3. Rewrites the root manifest and every own-version sibling
   manifest the scan discovers, wherever it sits (today `ebpf/`
   and `fuzz/`, each carrying its own `version =` line; discovery
   is dynamic — a manifest added tomorrow rides the next bump
   with zero script changes — and segment-scoped: any `/target/`,
   `/vendor/` or `/.git/` path component is excluded at any depth).
4. Syncs the root `Cargo.lock` and every touched sibling's own
   lock (two-speed offline/online resync), then verifies every
   member's lock entry actually moved.
5. Writes the bare version line under `## [Released]` in
   CHANGELOG.md, newest first — and NOTHING else. The running
   notes under `## [Unreleased]` stay where the owner wrote them;
   no section is carried, spliced, dated or titled by the tool (the
   detail carry it once performed is gone). The write is verified
   (the line inside the block exactly once, Released above
   Unreleased) and a failed verification restores the file. A
   re-run at a recorded version writes nothing. The README version
   surface is probed the same way (none exists — the honest
   no-surface verdict is the expected steady state).
6. `--commit` rides the release commit (`release: vX.Y.Z`).

The MSRV pairing (the root `rust-version` must equal the stable
channel pin) moves only when the toolchain pin moves. The commit
gate checks the version mirror (root Cargo.toml == ebpf/Cargo.toml)
on every commit; the release lanes verify the tag matches the
manifest before anything builds.

## The local gates

```bash
./scripts/build.sh check-all -q    # fmt, clippy -D warnings, tests, the eBPF build
./scripts/gate-keepers.sh          # the seventeen wholesale sections
```

The pre-commit hook (gate-keepers section 0 self-installs it) runs
the commit gate: the version mirror, the staged permissions law
(644 files, 755 shebang scripts), and the actions-pin freshness
sweep (advisory at commit time, the CI lane owns the strict verdict).

The sections and their home gates:

| # | Section | Gate |
|---|---------|------|
| 1 | Build prerequisites (rustup pins, components, bpf-linker) | inline in `gate-keepers.sh` |
| 2 | File permissions (644/755, shebang parity) + the tracked-names sweep + the proof-reachability sweep + the key-domain audit + the proof pointer's codec selftest | inline + `scripts/gates/check-tracked-names.sh` + `scripts/proof/audit_reachability.py` + `scripts/proof/audit_keys.py` + `scripts/proof/pr_pointer.py` |
| 3 | SPDX headers (every code/config/doc file, the two hook shims named by path) | inline |
| 4 | Version mirror + MSRV pairing | inline |
| 5 | Manifest hygiene (names, bin, repository URLs) | inline |
| 6 | Name casing (the lowercase law) | inline |
| 7 | Language discipline (English-only tree, no emoji) | inline |
| 8 | Dependency bans (the serde family law) | `scripts/gates/check-dep-bans.sh` |
| 9 | Actions pins health (the remote freshness sweep) | `scripts/gates/check-actions-pins.sh` |
| 10 | Evidence hashes (the master identity's freeze) | `scripts/gates/check-evidence-hashes.sh` |
| 11 | Release parity (the alias/matrix optimization-tier contract) | `scripts/gates/check-release-parity.sh` |
| 12 | Version parity (the read-only CI arm of the bump) | `scripts/gates/check-version-parity.sh` |
| 13 | Prebuilt eBPF parity (the registry lane's provenance pins) | `scripts/gates/check-prebuilt-parity.sh` |
| 14 | Version-to batteries (the bump's regression tests) | `scripts/dev/test-version-to-changelog.sh` + `test-version-to-sibling-scan.sh` |
| 15 | Rust source LOC cap (600) + src root layout | `scripts/gates/check-loc.sh` |
| 16 | Scripts LOC cap (1000) | `scripts/gates/check-scripts-loc.sh` |
| 17 | Docs index completeness (every docs/ page indexed, every relative link resolving) | `scripts/gates/check-docs-index.sh` |

A new gate joins this table and the orchestrator in the same commit —
a gate that is not wired is a wish, not a gate.

Before pushing a tag, run the parity pair locally:

```bash
bash scripts/gates/check-release-parity.sh   # the alias/matrix -C token contract
bash scripts/gates/check-version-parity.sh    # root == every sibling manifest and lock
```

## The dependency refresh

```bash
./scripts/dev/update-deps.sh       # every tracked lock: root, ebpf/, fuzz/
```

The weekly lane (maintenance.yml, Sunday 03:00 UTC) runs the same
script and ships the drift through the zero-secret ship lane: the
validate job proves the locks and the prebuilt parity, then
`scripts/ci/ship-dependency-lane.sh` opens the lane pull request
from `chore/deps-YYYY-MM-DD` (the zylaxion dated family, the exact
regex the hygiene scripts judge), arms auto-merge, and rides the
shared watchdog engine (scripts/ci/lane-watchdog.sh) — green merges
the lane, red closes and deletes it, a window timeout exits green
only when auto-merge still stands armed. The daily janitor
(lane-janitor.yml, 03:00 UTC) expires an unresolved lane pull request
past its one-day window (scripts/ci/lane-expiry.sh) and sweeps every
lane branch no open pull request claims (scripts/ci/lane-janitor.sh);
the maintenance lane's weekly queue-reset job runs the same two
passes on every Sunday run, so the queue resets even on a
scheduler-silent day. A manual run must ship the same shape:
a pull request, never a push — the lane never lingers, human work
never does.

## The proof instruments

| Instrument | Command | The verdict relay |
| --- | --- | --- |
| the proof battery | `sudo python3 scripts/proof/nightproof.py --binary target/release/zenictra --user "$(id -un)"` | `PROOF-VERDICT: PASS` |
| the resource contract | `sudo python3 scripts/resource-contract/resource-contract.sh session --binary target/release/zenictra --user "$(id -un)"` | `RRC-VERDICT: PASS` |
| supermassive (full) | `sudo scripts/supermassive/supermassive-test.sh --full --binary target/release/zenictra` | `MASS-VERDICT: PASS` |
| supermassive (rootless) | `scripts/supermassive/supermassive-test.sh --self-test --binary target/release/zenictra` | `MASS-VERDICT: PASS` |
| the contract selftest | `python3 scripts/resource-contract/resource_contract_selftest.py` | `SELFTEST-VERDICT: PASS` |
| the proof pointer's codec | `python3 scripts/proof/pr_pointer.py --selftest` | `SELFTEST-VERDICT: PASS` |

The fleet runs them all on every push; locally, run the one that
answers the question you are asking.

## Cutting a release (the owner's moves, in order)

1. Bump through the one command — `./scripts/dev/version-to.sh
   vX.Y.Z --commit` moves the root manifest, both sibling
   manifests, every lock, and the CHANGELOG ledger line in one
   change (the tool above; the two-file rule it replaces is still
   the law it enforces — never one file alone). The ledger write
   is the version line alone; the notes and the release-detail
   sections are yours to place.
2. The release commit lands; let the fleet run green.
3. Tag `vX.Y.Z` (strict v-semver; a hyphen suffix marks the
   pre-release — the hyphen law classifies it) with an ANNOTATED,
   GPG-signed tag, cut at your own console: `git tag -s vX.Y.Z`. The
   Release lane refuses a lightweight or unsigned tag, a tag whose
   signature does not verify under the pinned primary fingerprint
   (`assets/gpg/pinned-maintainer-fpr.txt`), and a tag that does not
   point at the commit it builds. Your primary private key never
   enters CI.
4. The Release lane builds the v3 static-musl artifact (the one
   musl leg — the shipping shape is fully static, no glibc floor),
   verifies the binary's own identity surfaces and its embedded
   owner mark, writes the archive's `.sha256sum` sidecar, and signs
   the archive with the dedicated release-signing subkey — the
   `GPG_SUBKEY_SEC` / `GPG_SUBKEY_PW` repository secrets, imported
   into an isolated keyring in the build job alone and checked
   against their pinned fingerprint. A missing secret, a wrong
   fingerprint, or a failed signature fails the release: there is
   no unsigned release. The release job verifies every `.asc` with
   the tracked public key, mints the artifact attestation over the
   archive and its sidecar, verifies it with the GitHub CLI, asserts
   the three-file inventory per archive, ships the draft, and
   publishes. The signing steps' local proof is
   `scripts/dev/dryrun-release-signing.sh` (a throwaway subkey, ten
   cases, nothing published).
5. The crates-io lane waits for the whole board to be green, runs
   the 413 size gate, probes the registry for idempotency, and
   publishes with the token secret.
6. Verify the artifacts per docs/VERIFY_RELEASE.md — including the
   reproducible rebuild (`scripts/release/repro-build.sh`), whose
   bytes must equal the release bytes.

## The contract ceilings

The resource contract's RSS ceiling is a first-contract value,
named calibration-open. The maintenance path: read the standing
head's measured datum from the RRC report artifact, tighten the
ceiling to a defensible multiple of it, and name the change in the
ledger. Never tighten by wish; never leave a measured breach red.

## The pin tables

The supply-chain tables are the ONLY legal way their artifacts
change, each change with a documented cause: the kernel pins in
supermassive-e2e.yml, and every GitHub Action in every workflow at a
full reviewed commit SHA (gate-keepers section 9 sweeps the pins).
The digest lanes need no table: every manifest in the tree is
SHA-256 from coreutils' own sha256sum since night-critical-estate-2,
so there is no digest binary to pin. Everything else rides the
lockfiles and the freshness sweep.
