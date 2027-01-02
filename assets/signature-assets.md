<!--
  SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# asset signature checksums

One digest manifest, `assets/SHA256SUMS`, for every image under
`assets/` and for the GPG trust anchors under `assets/gpg/` — the
integrity record for LTS usage. SHA-256 from coreutils is the
owner's single standard digest (night-critical-estate-2 retired the
former three-lane BLAKE3 / SHA-512 / SHAKE256 set, which verified
the same bytes three ways). A logo that does not reproduce its
digest here is a fake, a duplicate, or a silent re-encode, and none
of those ships: the digest is the one command any release, mirror,
or fork page can run before trusting an image file. A swapped or
re-keyed `gpg/maintainer-9877FF11433117A3.asc` fails by name before
it can vouch for anything. The manifest matches the release
tarballs' own `SHA256SUMS`
([VERIFY_RELEASE.md](../docs/VERIFY_RELEASE.md)) — one evidence
standard across the project.

night-art-master-1 (2026-12-15) opens the registry the day the
master identity lands: the owner-contributed logo (the frozen
master under
[MASTER-ASSET-GOVERNANCE.md](../docs/MASTER-ASSET-GOVERNANCE.md))
and the two GPG trust anchors — the two files the release
verification lane reads as its pinned maintainer identity
([VERIFY_RELEASE.md](../docs/VERIFY_RELEASE.md)). A swapped or
re-keyed key file now fails `sha256sum -c` by name BEFORE it can vouch
for anything: the diff is also a checksum mismatch.

The anchor rows cross-pin the sibling estates: the two gpg files
are byte-identical across the family, so their SHA-256 digests match
the siblings' registries wherever those have moved to the standard
digest — the ledgers hold each other on the trust anchors they
share. The logo row is this tree's own: no sibling shares these
bytes.

The 2026-12-27 row refresh: the owner approved a second artwork
master (the night-cafe round three change), the logo row above now
pins those bytes (1,209,099, BLAKE3
`62253579f3ce471c03f18488bbfaa1f2667518dd9526ffde280270eca9fe2f28`),
and the superseded first master is archived under
`IP-EVIDENCE/01-design-iterations/` per the governance standard's
archive policy.

The 2026-12-30 row refresh (night-cybermaster-4): the owner's two
demo stills joined the signed set -
`assets/zenictra-theme-codename-storm.png` and
`assets/zenictra-theme-aurora-borealis.png` (the oQs-control window
open over the bubble field, the README's Demo section) - the digest
ritual's `zenictra-*.png` selector picks them up whole, and the two
rows below pin their bytes. A still re-captured for the README is a
new signed asset: the ritual runs again in the same commit.

The 2027-01-01 re-capture (night-engrave-1): the two demo stills
re-shot for the README after the control window's revision (the
section titles MAIN, ADVANCED and MASTER absolutely centered, the
exit verbs riding the sub-box) - both stills 1143 x 987, the three
other entries byte-identical through the refresh.

The 2027-01-02 third-master change (night-latenight-2): the owner
picked the 2027 artwork master, rendered on the same 1254x1254
canvas with the same 68px round-corner recipe of
[tools.md](tools.md) - the logo row above pins the new bytes
(1,200,757 bytes, its digest in the row
below), the active asset takes the year's name
(`zenictra-original-logo-2027.png`), the superseded second master is
archived under
`IP-EVIDENCE/01-design-iterations/zenictra-original-logo-2026-superseded-2027-01-02.png`,
and the stale second-master `.asc` is removed in the same commit -
the owner cuts the fresh signature at their own console after
pulling (the command below, spelled for the 2027 name).

Tools: `sha256sum` (coreutils) — nothing else.

Verify the whole signed set in one run from the repo root — any
mismatch means the file on disk no longer matches the signed asset:

```bash
sha256sum -c assets/SHA256SUMS
```

| file | bytes | sha256 |
|------|-------|--------|
| gpg/maintainer-9877FF11433117A3.asc | 2,395 | `ca3f9a908b869fdd69bcc531328e6fc9e6873456087c9f1c7a54eef177a010a4` |
| gpg/pinned-maintainer-fpr.txt | 40 | `f27dc4c7ec480aa6327824db9eed2f8b328057dcc0d439f2f2f9bae780bf9278` |
| zenictra-theme-aurora-borealis.png | 67,605 | `7a18a3e707975a2940dca5e8b28f0a450eba06c8b3d9e7aea9df0b8951e665a4` |
| zenictra-theme-codename-storm.png | 68,252 | `c4f0b102da6a9029c8b24995a532c2236b96c9b53d568a6b54643efdd22b5d6e` |
| zenictra-original-logo-2027.png | 1,200,757 | `777a9ad67b31505f81c7c0b69a9beaa62324631581ab55428041677d90dab82d` |

## the logo's detached signature (assets/zenictra-original-logo-2027.png.asc)

The master logo carries a fourth evidence lane the digest manifest
does not and cannot own: a detached OpenPGP signature made by the owner's
local SIGN-LOCAL subkey (`825D1B98FC8233A21FDF33266CB3A1E31A796990`,
the 2-year-cycle local signing subkey of the pinned master, expiring
2028-12-01 — the same role [VERIFY_RELEASE.md](../docs/VERIFY_RELEASE.md)
documents for the tarball lanes). The signature binds the exact
tracked PNG bytes at commit time, and its verification needs only the
repo-pinned key:

    gpg --import assets/gpg/maintainer-9877FF11433117A3.asc
    gpg --verify assets/zenictra-original-logo-2027.png.asc \
                 assets/zenictra-original-logo-2027.png

A `Good signature from "rezky_nightky (oxyzenQ)"` line with the
primary fingerprint
`42A3 798A 67CA A831 A6B3  A926 9877 FF11 4331 17A3` confirms
the logo's provenance end to end — the same trust anchor the
release tarballs and the commit signatures use, no keyserver trip
required. The `.asc` itself stays OUTSIDE the digest manifest and
the signed set on purpose: a signature over the logo is evidence
ABOUT the PNG, not an image or a trust anchor, and the sidecars
pin file bytes, not OpenPGP armor. The signature was cut at the
owner's console on 2026-12-15 (commit c637205) with
`gpg --local-user ... --armor --detach-sign`; re-signing is the
same command, and a re-encoded logo needs a fresh signature in
the same commit or the old `.asc` fails verification exactly as
it should.

The 2026-12-27 master change (the owner's second approved
artwork, night-cafe round three) removed the stale `.asc` in the
same commit that landed the new bytes: a signature over the
superseded master is not evidence for the new one. The owner cut
the fresh signature at their own console after pulling —
`gpg --local-user 825D1B98FC8233A21FDF33266CB3A1E31A796990
--armor --detach-sign --output
assets/zenictra-original-logo-2026.png.asc
assets/zenictra-original-logo-2026.png` — and committed it under
their signing lane (`aa438d6`, 2026-12-28 03:11 WIB, EDDSA over
the new master bytes, verified against this repo's pinned key
alone: Good signature, subkey `825D1B98FC8233A21FDF33266CB3A1E3
1A796990`, primary `42A3 798A 67CA A831 A6B3  A926 9877 FF11
4331 17A3`). The fourth lane is whole again: the digest manifest
pins the bytes, the `.asc` binds the owner to them.

The 2027-01-02 third-master change repeats that ritual: the stale
second-master `.asc` is removed in the same commit that lands the
new bytes (a signature over a superseded master is not evidence for
the new one), and the owner re-cuts the signature at their own
console after pulling —

    gpg --local-user 825D1B98FC8233A21FDF33266CB3A1E31A796990! \
        --armor --detach-sign --output \
        assets/zenictra-original-logo-2027.png.asc \
        assets/zenictra-original-logo-2027.png

— and committed it under their signing lane (`cbc5513`, 2027-01-02
18:46 WIB, EDDSA over the 2027 master's exact bytes). Verified
against this repository's pinned key alone: Good signature, the
SIGN-LOCAL subkey `825D1B98FC8233A21FDF33266CB3A1E31A796990` (the
`!` spelling pins the exact subkey), primary `42A3 798A 67CA A831
A6B3 A926 9877 FF11 4331 17A3`. The fourth lane is whole again: the
digest manifest pins the bytes, the `.asc` binds the owner to
them.

When an asset legitimately changes, refresh the matching row in the
same commit that replaces the file, and regenerate
`assets/SHA256SUMS` over the new bytes (the command above is the
whole ritual; [tools.md](tools.md) carries the toolkit that produced
the assets).
