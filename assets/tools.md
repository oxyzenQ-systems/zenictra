<!--
  SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# local tools

The owner's local image toolkit, carried from the sibling zylaxion
estate's assets/tools.md (which carries it from the zejtron
estate). These are the commands that produce the assets this repo
ships — the rounded-corner logo
(`assets/zenictra-original-logo-2027.png`, 1254x1254 with the 68px
corner radius). Nothing here builds or tests the binary; the tools
page exists so the asset shapes reproduce exactly instead of
drifting by hand.

### usually for rounder corner image

```sh
magick input.png \( -size 1254x1254 xc:none -fill white -draw 'roundrectangle 0,0 1253,1253 68,68' \) -alpha off -compose CopyOpacity -composite output.png
```

### the digest-refresh ritual (night-art-master-1, re-cut night-critical-estate-2)

When an asset file changes, regenerate the asset digest manifest in
the same commit — one command, run at the repo root:

```sh
sha256sum assets/gpg/* assets/zenictra-*.png > assets/SHA256SUMS
```

Then verify the manifest reads back clean (`sha256sum -c
assets/SHA256SUMS`) and commit it with the asset. The set is the gpg
trust anchors and the tracked png masters; a detached asset
signature (`*.png.asc`) is evidence ABOUT a pinned file, never a
pinned file itself, so it stays outside the manifest
([signature-assets.md](signature-assets.md) carries the law). SHA-256
from coreutils is the owner's single standard digest; the former
three-lane set (BLAKE3, SHA-512, SHAKE256) is retired.
