<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR Commercial
-->
# zenictra Maintenance Handbook

The maintainer lane: the commands and contracts that keep the gates
green, refresh the locks, and cut releases. Everything here is the
Owner's jurisdiction; contributors read this to understand why the
gates exist, not to run the levers.

## The version law

No agent bumps a version, no agent cuts a tag, no agent publishes —
the owner alone moves the release surface. The commit gate checks
the version mirror (root Cargo.toml == ebpf/Cargo.toml == the MSRV
pairing) on every commit; the release lanes verify the tag matches
the manifest before anything builds.

## The local gates

```bash
./scripts/build.sh check-all -q    # fmt, clippy -D warnings, tests, the eBPF build
./scripts/gate-keepers.sh          # the nine wholesale sections + the lint quad
```

The pre-commit hook (gate-keepers section 0 self-installs it) runs
the commit gate: the version mirror, the staged permissions law
(644 files, 755 shebang scripts), and the actions-pin freshness
sweep (advisory at commit time, the CI lane owns the strict verdict).

## The dependency refresh

```bash
./scripts/dev/update-deps.sh       # every tracked lock: root, ebpf/, fuzz/
```

The weekly lane (maintenance.yml, Sunday 03:00 UTC) runs the same
script and ships the drift as a pull request from
`chore/deps-YYYY-MM-DD`; the pr-hygiene sweep closes the expired
namespace daily. A manual run must ship the same shape: a pull
request, never a push — the bot namespace expires, human work never
does.

## The proof instruments

| Instrument | Command | The verdict relay |
| --- | --- | --- |
| the proof battery | `sudo python3 scripts/proof/nightproof.py --binary target/release/zenictra --user "$(id -un)"` | `PROOF-VERDICT: PASS` |
| the resource contract | `sudo python3 scripts/resource-contract/resource-contract.sh session --binary target/release/zenictra --user "$(id -un)"` | `RRC-VERDICT: PASS` |
| supermassive (full) | `sudo scripts/supermassive/supermassive-test.sh --full --binary target/release/zenictra` | `MASS-VERDICT: PASS` |
| supermassive (rootless) | `scripts/supermassive/supermassive-test.sh --self-test --binary target/release/zenictra` | `MASS-VERDICT: PASS` |
| the contract selftest | `python3 scripts/resource-contract/resource_contract_selftest.py` | `SELFTEST-VERDICT: PASS` |

The fleet runs them all on every push; locally, run the one that
answers the question you are asking.

## Cutting a release (the owner's moves, in order)

1. Bump the version in BOTH manifests (root + ebpf/) and the MSRV
   pairing only if the toolchain pin moved — the two-file rule, never
   one alone.
2. Commit with the estate's message shape, let the fleet run green.
3. Tag `vX.Y.Z` (strict v-semver; a hyphen suffix marks the
   pre-release — the hyphen law classifies it).
4. The Release lane builds the v3/v4 gnu artifacts, the three
   checksums, and (when the signing secrets are configured) the
   pinned-signer GPG signatures; the release job asserts the
   inventory, ships the draft, and publishes.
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

Three supply-chain tables are the ONLY legal way their artifacts
change, each change with a documented cause: the b3sum version in
release.yml, the pinned b3sum binary in gate-keepers.yml (the
evidence hash lane's CLI, sha256-pinned), and the kernel pins in
supermassive-e2e.yml. Everything else rides the lockfiles and the
freshness sweep.
