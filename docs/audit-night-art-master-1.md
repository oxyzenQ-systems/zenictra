<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# Audit — night-art-master-1 (2026-12-15)

The owner contributed the 2026 original artwork and asked for the
identity estate: the logo installed in the README at the zylaxion
standard, the toolkit page, the rounded-corner treatment per the
family recipe, the b3sum asset lanes, the IP-EVIDENCE tree, and the
asset references brought current. This record is what landed, what
was verified for real, and what was deliberately not done.

## What the owner asked for, and where it landed

- The logo in the README, 100% the zylaxion style — the family
  header: the centered master at the 260px seat, the centered name,
  the strong tagline, the paragraph, the blockquote, the linked
  support badge, the trademark footer with the family sign-off
  (README.md).
- The rounded corners per the doc — the family recipe verbatim:
  the 1254x1254 canvas, the 68px corner radius, the alpha-mask
  composition (`assets/tools.md`, the recipe page carried from the
  sibling estate).
- tools.md — carried with this tree's honesty: no demo-capture
  section, because no demo capture exists yet; the round-corner
  recipe and the digest-refresh ritual are the whole page.
- b3sum assets — the three sidecar lanes over the live estate
  (`assets/signature.b3sum`, `signature.sha512sum`,
  `signature.shake256`), the registry page
  (`assets/signature-assets.md`), and the evidence manifests over
  the provenance record (`IP-EVIDENCE/manifests/`).
- IP-EVIDENCE — the full estate: the raw pick verbatim, the selected
  master's byte-identical twin, the human record, the decision log,
  the conversion recipe, the timeline, the README, and the
  triple-hash manifests; the governance standard
  (`docs/MASTER-ASSET-GOVERNANCE.md`) adopted with it; the
  enforcement gate (gate-keepers section 10) landed so the freeze
  is a rule the build enforces.
- The other asset references — the branding page's marks section,
  the trademark page's marks list, the credibility ledger (the
  standing deferral closes by landing), the law inventory's new
  rows, the maintenance pin table's third row, the docs index, and
  this record.

## What was verified on this machine (the honest list)

- The master render, at the exact arc geometry, no eyeballs: the
  four extreme corners transparent (alpha 0), the arc's exterior
  points transparent, the edge midpoints and the interior opaque
  (alpha 255, all four edges, the center, the arc center, and a
  point inside the corner arc) — the 68px recipe holds on every
  checked pixel. The anti-aliased boundary itself (~1px) is
  deliberately not asserted: the recipe's own draw smoothing
  produces the gradient, and the hash lanes pin the bytes.
- The raw pick archived verbatim: byte count 1,162,455, the exact
  bytes as uploaded (the upload's own digest recorded in the
  timeline row).
- The selected master's byte-identity with its active copy: `cmp`
  clean; the gate's fifth check names it.
- The three sidecar lanes read back clean: `b3sum -c` (3/3),
  `sha512sum -c` (3/3), and the explicit-squeeze SHAKE256 check
  (3/3) over the live estate.
- The three evidence lanes read back clean: the gate's first run
  green — structure 7 files + the active master, BLAKE3 7/7,
  SHA-512 7/7, SHAKE256 7/7, master byte-identical.
- The cross-pin fact, proven before it was written: the two GPG
  anchor files hash byte-identically with the sibling zylaxion
  registry on all three lanes (the sha256 check ran first; the
  registry page claims exactly what was measured).
- The wholesale gates green with the new section (the full local
  run below).
- What is NOT verified here and stays the owner's/CI's seat: the
  GitHub-rendered look of the README (the committed bytes are the
  contract; a reader's platform renders them), and the live CI
  verdicts on the pushed head.

## The render lane honesty note

The rendering host of this session carried no ImageMagick binary
(no sudo, no apt), so the master bytes were produced through the
recipe's Pillow expression: the identical full-canvas
rounded-rectangle geometry at 4x scale, downsampled with a Lanczos
filter — the anti-aliased corner the recipe's own draw smoothing
produces. The conversion recipe records this in
`05-source-files/CONVERSION.md`, together with the family's own
no-byte-identity-across-encoders law: the recipe pins the visual
standard, the three hash lanes pin the approved bytes. The magick
command stays the canonical recipe in `assets/tools.md` — the
family standard, unchanged.

## The out-hunt findings (what the standing gates had missed)

1. The credibility ledger's claims table carried row 7 twice — the
   click claim and the player-cost claim both numbered 7, and every
   row after them off by one. Fixed with the same edit that adds
   the identity claim (row 14, renumbered tail).
2. The docs index's "newest" pointer still named the vision record
   while the catch record had landed with its own file — the
   pointer chain went stale the day catch-1 landed. Healed to the
   current newest (then to this record).

## The commits (the micro-commit ledger)

1. `4ccb9be` — the artwork lane: the raw pick, the active master,
   the toolkit page.
2. `1959954` — the integrity lane: the three sidecars, the registry
   page, the cross-pin fact.
3. `5b87109` — the provenance lane: the IP-EVIDENCE estate, the
   governance standard, the manifests.
4. `0430c44` — the enforcement lane: the gate, the one recipe,
   section 10, the pinned b3sum, the law rows, the pin table.
5. `0878ef1` — the reference lane: the README header, the marks
   pages, the ledger, the index.
6. this commit — the records: the changelog entry, this file, the
   pointer chain.

## The deliberately-unchanged laws

- No version bump, no tag (the no-bump law; 0.1.0 stays).
- No code, no lockfile, no Cargo lane touched — the A/B benchmark
  is skipped by the estate's own docs-only rule.
- The archive seat stays empty (no superseded state exists; an
  empty scaffold would be theater).
- The signature sidecars and the evidence manifests stay two
  registries pinning different bytes by design.
- The rendered-look acceptance (GitHub's camo pipeline, the
  README's 260px seat on a real screen) stays the owner's eyeball
  run — the bytes and the lanes are the machine's to prove.
