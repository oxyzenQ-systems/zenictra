<!--
  SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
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
| 2026-12-27 | `23d704a` | The owner approves the second artwork master (the night-cafe round three change): the new raw pick (1,447,142 bytes, 1254x1254) replaces `00-original-master/zenictra-logo-master.png`; the active master `assets/zenictra-original-logo-2026.png` takes the new artwork on the same round-corner canvas (1,209,099 bytes, the 68px radius recipe of `assets/tools.md`, alpha geometry verified pixel-exact against the first master's mask); `02-selected-master/` mirrors the new bytes; the superseded first master is archived under `01-design-iterations/` (`zenictra-original-logo-2026-superseded-2026-12-27.png`) — the seat's first occupant, per the standard's archive policy. The three evidence manifests and the three signature sidecars are regenerated over the new bytes in the same commit, and the stale first-master `.asc` is removed — the owner cuts the fresh signature at their own console after pulling. |
| 2026-12-28 | `aa438d6` | The owner cuts the fresh detached signature at their own console (`gpg --local-user 825D1B98FC8233A21FDF33266CB3A1E31A796990 --armor --detach-sign`, 03:11 WIB): `assets/zenictra-original-logo-2026.png.asc` returns, binding the second master's exact bytes — verified against the repo-pinned key alone (Good signature, the SIGN-LOCAL subkey, primary `42A3 798A 67CA A831 A6B3  A926 9877 FF11 4331 17A3`). The fourth evidence lane is whole again after the swap removed its stale first-master predecessor in the same commit as the new bytes. |
| 2027-01-02 | this commit | The owner approves the third artwork master (night-latenight-2, the owner's 2027 pick, uploaded 1254x1254): the active master takes the year's name `assets/zenictra-original-logo-2027.png` on the same round-corner canvas (1,200,757 bytes, the 68px radius recipe of `assets/tools.md`, the corners rendered through the recipe's Pillow expression and verified at the arc geometry); `02-selected-master/` mirrors the new bytes under the 2027 name; the superseded second master is archived under `01-design-iterations/` (`zenictra-original-logo-2026-superseded-2027-01-02.png`). The three evidence manifests and the three signature sidecars are regenerated over the new bytes in the same commit, and the stale second-master `.asc` is removed — the owner cuts the fresh signature at their own console after pulling. |
| 2027-01-02 | `cbc5513` | The owner cuts the fresh detached signature at their own console (`gpg --local-user 825D1B98FC8233A21FDF33266CB3A1E31A796990! --armor --detach-sign`, 18:46 WIB): `assets/zenictra-original-logo-2027.png.asc` arrives, binding the 2027 master's exact bytes — verified against the repo-pinned key alone (Good signature, the SIGN-LOCAL subkey, primary `42A3 798A 67CA A831 A6B3 A926 9877 FF11 4331 17A3`). The fourth evidence lane is whole again after the swap removed its stale second-master predecessor in the same commit as the new bytes. |
| this commit | this commit | The asset-governance standard is adopted for this project (`docs/MASTER-ASSET-GOVERNANCE.md`): the master is frozen for the project's lifetime, the provenance record is built from git-pinned bytes (this directory), and the triple-hash manifests are installed with the estate. The enforcement lane rides this series and lands in the row below. |
| this commit | this commit | The freeze becomes a rule the build enforces: the evidence gate (`scripts/gates/check-evidence-hashes.sh`) and the one recalculation recipe (`scripts/dev/generate-evidence-manifests.sh`) land; gate-keepers section 10 carries the verdict on every wholesale run, and the Dragon Guard lane installs the pinned b3sum so the evidence seat never sleeps on a push. |

From this commit forward, the master identity is immutable by rule
and by gate: any edit to the selected master, its active copy, or any
evidence byte turns the build red before it can reach `main`.
