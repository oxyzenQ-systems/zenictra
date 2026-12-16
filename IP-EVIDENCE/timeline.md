<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# The master identity timeline

Every row carries its commit pin, so each fact is checkable against
the repository history instead of this page. Byte counts are the
exact blob sizes at the pinned commits.

| Date | Commit | Event |
|---|---|---|
| 2026-12-15 | `4ccb9be` | The owner contributes the raw artwork pick (uploaded as `zenictra-original-logo-2026.png`, 1,162,455 bytes, 1254x1254; archived verbatim under `00-original-master/` as `zenictra-logo-master.png`). The same commit raises the active master: `assets/zenictra-original-logo-2026.png` (1,145,145 bytes, 1254x1254) takes the round-corner canvas the toolkit documents (`assets/tools.md`). |
| 2026-12-15 | `1959954` | The live asset estate gets its three-lane sidecars: BLAKE3, SHA-512, and SHAKE256 at the 64-byte output pin every active asset, the master included (`assets/signature-assets.md`). |
| this commit | this commit | The asset-governance standard is adopted for this project (`docs/MASTER-ASSET-GOVERNANCE.md`): the master is frozen for the project's lifetime, the provenance record is built from git-pinned bytes (this directory), and the triple-hash manifests are installed with the estate. The enforcement lane rides this series and lands in the row below. |
| this commit | this commit | The freeze becomes a rule the build enforces: the evidence gate (`scripts/gates/check-evidence-hashes.sh`) and the one recalculation recipe (`scripts/dev/generate-evidence-manifests.sh`) land; gate-keepers section 10 carries the verdict on every wholesale run, and the Dragon Guard lane installs the pinned b3sum so the evidence seat never sleeps on a push. |

From this commit forward, the master identity is immutable by rule
and by gate: any edit to the selected master, its active copy, or any
evidence byte turns the build red before it can reach `main`.
