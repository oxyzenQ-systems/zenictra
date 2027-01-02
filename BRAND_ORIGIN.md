<!--
  SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# zenictra Brand Origin Record

This document is the signed-name origin record for the **zenictra**
brand: who created it, when it was first adopted, and where the
provenance evidence lives. It was written as part of the
night-masterclass-branding-1 session (2026-12-18), the session that
committed the brand's authorship provenance to the tree — the record
rides beside the provenance chain that already existed (the
repository's copyright identity, the pinned maintainer GPG anchors,
and the IP-EVIDENCE vault).

## The record

- **Brand:** zenictra (all lowercase in every context — prose,
  titles, headings, code, CLI output, comments, commit subjects, and
  file paths — the [BRANDING.md](docs/BRANDING.md) name-usage law;
  the one exception is the `ZENICTRA_*` environment-variable and
  binary-identifier family, uppercase by the shell's own convention)
- **Repository:** [oxyzenQ-systems/zenictra](https://github.com/oxyzenQ-systems/zenictra)
  — the project's original and only home; no rename, no redirect,
  one lineage from the first commit to this one
- **Creator and maintainer:** rezky_nightky (oxyzenQ)
  <130107241+oxyzenQ@users.noreply.github.com>
- **First documented adoption:** 2026-12-18 — the date of this
  origin record, the first tree state that binds the name's
  authorship provenance to a signed-name declaration. The name's
  earlier use rides the dated CHANGELOG lineage (the M0 estate
  onward); this record is the earliest provenance-bound declaration
  of the name under the maintainer's control, and it says exactly
  that — no earlier date is invented for it.

## Origin statement

I declare that I created, selected, and adopted the name zenictra
as the identity of my software ecosystem — the Linux eBPF input-tap
and overlay estate. This document records authorship provenance and
the first documented adoption under my control. It is a declaration
of origin and use — it is not a trademark registration, and it does
not assert any registration that has not been filed. The trademark
treatment of the Marks it declares is governed by
[TRADEMARK.md](TRADEMARK.md).

## Where the evidence lives

- The **commit** carrying this file binds the declaration to a dated,
  reviewable tree state; the repository's DCO lane
  ([CLA.md](CLA.md)) requires the Signed-off-by trailer on it.
- The **name and logo** ("the Marks") are governed by
  [TRADEMARK.md](TRADEMARK.md); the master identity's provenance
  record and its enforced freeze live in the
  [IP-EVIDENCE](IP-EVIDENCE/README.md) vault, whose three-lane
  digests (BLAKE3, SHA-512, SHAKE256) pin every historical state.
- The **current assets** carry their own three-lane evidence set in
  [assets/signature-assets.md](assets/signature-assets.md), and the
  master logo carries a detached OpenPGP signature by the owner's
  local signing subkey; the pinned maintainer GPG key
  (`assets/gpg/`) is the trust anchor the build's provenance ladder
  verifies against.
- The **runtime provenance chain** — `zenictra sig`, the six-depth
  ladder over the embedded evidence — is documented in
  [docs/VERIFY_RELEASE.md](docs/VERIFY_RELEASE.md) and pinned by
  tests at the policy, ladder, and stamp layers.

A cryptographic timestamp of this file (the OpenTimestamps receipt,
`BRAND_ORIGIN.md.ots`) rides beside this record: the receipt is
committed at the Pending state and upgraded by the owner (`ots
upgrade` once the Bitcoin attestation lands — `ots verify` answers
the verdict). The receipt pins the DECLARATION'S ORIGINAL COMMITTED
STATE — the 2026-12-18 record at commit `43ba232` (sha256
`14ef675d03e480e3c7681e41ae5891fe92ecbc4260491195c5ddc6eb18278c0a`),
Bitcoin-confirmed by the owner's upgrade (2027-01-02, the
attestations at blocks 980667–980676). This file's later dated edits
(the copyright year and every edit after the declaration) ride the
git history as the canonical chronology, so `ots verify` against the
WORKING file answers "does not match original" by design — the
receipt's verdict is green against the state it timestamps:

    git show 43ba232:BRAND_ORIGIN.md > /tmp/brand-origin-declared.md
    ots verify BRAND_ORIGIN.md.ots /tmp/brand-origin-declared.md

A GPG-signed tag over the declaration remains an owner action by
design: the working session's commit carries the DCO trailer, and
the owner's signature is the act that binds the record to the
maintainer key.

<!-- ZENICTRA_DISCLAIMER -->
<!--
  Documentation Disclaimer — read before relying on any data point.

  This document may contain stale data, hardcoded counts, or outdated
  file paths and symbol names. Maintainers update source code but may
  forget to sync every doc — perfect sync across every .md file is a
  known maintenance burden with diminishing returns.

  Source code (`src/**/*.rs`, `ebpf/src/**/*.rs`) is the single source of
  truth. Always cross-check against the actual source files before
  relying on any specific number (target count, LOC, rate bound),
  file path, function name, or config key.

  If you find a discrepancy, please open a PR — the doc is wrong, not
  the source.
-->
