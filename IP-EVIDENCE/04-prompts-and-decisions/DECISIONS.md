<!--
  SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# The decision log

The identity's decision chain, in order, each pinned to its commit.
The prompts and conversations that produced these decisions live with
the owner's records; the commits below are the repository-side
expression of each decision.

1. **Select the candidate** (commit `4ccb9be`): the owner's raw
   artwork pick enters the repository as the design candidate,
   archived under `00-original-master/`
   (`zenictra-logo-master.png`, 1254x1254).
2. **Establish the active master** (commit `4ccb9be`): the identity
   takes the active master name
   (`assets/zenictra-original-logo-2026.png`) with the round-corner
   canvas the toolkit documents (`assets/tools.md`).
3. **Adopt the three-lane asset evidence** (commit `1959954`): the
   BLAKE3, SHA-512, and SHAKE256 sidecar lanes pin every active asset
   including the master.
4. **Freeze the identity** (this commit): the master is declared
   permanent under the asset-governance standard; the provenance
   record (this directory's evidence system), the triple-hash
   manifests, and the governance page are installed. The enforcement
   gate rides this series and lands in the decision below.
5. **Enforce the freeze** (this commit): the evidence gate
   (`scripts/gates/check-evidence-hashes.sh`), the one recalculation
   recipe (`scripts/dev/generate-evidence-manifests.sh`), and
   gate-keepers section 10 land - the freeze becomes a rule the build
   enforces, not a sentence in a document.
6. **Select the second master** (2026-12-27, this commit, the
   night-cafe round three change): the owner approves the
   replacement artwork pick; the new raw bytes replace
   `00-original-master/zenictra-logo-master.png`, the active master
   and its evidence mirror take the new artwork on the same
   round-corner canvas, the superseded first master is archived
   under `01-design-iterations/` (the seat's first occupant), the
   three manifests and three sidecars are regenerated over the new
   bytes in the same commit, and the stale first-master `.asc` is
   removed — the owner cuts the fresh signature at their own
   console after pulling this commit.
7. **Select the third master** (2027-01-02, this commit,
   night-latenight-2, ahead of the LTS release): the owner approves
   the 2027 artwork pick; the active master takes the year's name
   (`assets/zenictra-original-logo-2027.png`) and its evidence
   mirror follows, both carrying the new artwork on the same
   round-corner canvas, the superseded second master is archived
   under `01-design-iterations/`
   (`zenictra-original-logo-2026-superseded-2027-01-02.png`), the
   three manifests and three sidecars are regenerated over the new
   bytes in the same commit, and the stale second-master `.asc` is
   removed — the owner cuts the fresh signature at their own
   console after pulling this commit.
