<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# local tools

The owner's local image toolkit, carried from the sibling zylaxion
estate's assets/tools.md (which carries it from the zejtron
estate). These are the commands that produce the assets this repo
ships — the rounded-corner logo
(`assets/zenictra-original-logo-2026.png`, 1254x1254 with the 68px
corner radius). Nothing here builds or tests the binary; the tools
page exists so the asset shapes reproduce exactly instead of
drifting by hand.

### usually for rounder corner image

```sh
magick input.png \( -size 1254x1254 xc:none -fill white -draw 'roundrectangle 0,0 1253,1253 68,68' \) -alpha off -compose CopyOpacity -composite output.png
```

### the digest-refresh ritual (night-art-master-1)

When an asset file changes, regenerate the three evidence sidecars in
the same commit — one command per lane, run at the repo root:

```sh
b3sum assets/gpg/* assets/zenictra-*.png > assets/signature.b3sum
sha512sum assets/gpg/* assets/zenictra-*.png > assets/signature.sha512sum
python3 - <<'EOF'
import hashlib, pathlib
# The same set the b3sum and sha512sum lanes select above: the gpg
# trust anchors and the tracked png masters. A detached asset
# signature (*.png.asc) is evidence ABOUT a pinned file, never a
# pinned file itself, so it stays outside the sidecar set
# (signature-assets.md carries the law).
files = sorted(
    p for p in list(pathlib.Path('assets/gpg').glob('*'))
    + list(pathlib.Path('assets').glob('zenictra-*.png'))
    if p.is_file())
out = '\n'.join(f'{hashlib.shake_256(p.read_bytes()).hexdigest(64)}  {p}' for p in files)
pathlib.Path('assets/signature.shake256').write_text(out + '\n')
EOF
```

Then verify the three lanes read back clean (`b3sum -c`,
`sha512sum -c`, and the SHAKE256 check in
[signature-assets.md](signature-assets.md)) and commit the sidecars
with the asset. The SHAKE256 output length is always 64 bytes — the
explicit squeeze is the standard, not the library default.
