<!--
  SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# The master conversion recipe

The active master is produced on the 1254x1254 canvas with the
round-corner alpha-mask recipe the repository's asset toolkit
documents (`assets/tools.md`) - the same recipe the sibling estates
of the owner's project family carry. The recipe pins the visual
standard; the three hash lanes in `manifests/` pin the approved
bytes.

```sh
magick input.png \
  \( -size 1254x1254 xc:none -fill white \
     -draw 'roundrectangle 0,0 1253,1253 68,68' \) \
  -alpha off -compose CopyOpacity -composite \
  output.png
```

- Canvas: 1254x1254; a white rounded rectangle spans the full canvas
  with a 68-pixel corner radius, composed as the alpha mask
  (`CopyOpacity`) - the corners become transparent, every interior
  pixel keeps its original color.
- Input: the raw artwork pick (1,447,142 bytes, 1254x1254, the
  2026-12-27 second-master pick), recorded in
  `00-original-master/`.
- Output: the selected master (1,209,099 bytes, 1254x1254), recorded
  in `02-selected-master/` and active at
  `assets/zenictra-original-logo-2026.png`.

Honesty notes, on purpose:

- The 2026-12-27 master bytes were rendered through the recipe's
  Pillow expression: the rendering host of this session carried no
  ImageMagick binary, so the identical full-canvas rounded-rectangle
  geometry (the 68px corner radius, the same mask composition) was
  drawn as a 1254x1254 alpha mask and applied by pixel copy. The
  recipe is the standard; the rendered corners were verified at the
  exact arc geometry (corners transparent, edges and interior
  opaque, boundary at distance 68 from each corner arc center) and
  the alpha channel was verified pixel-identical to the first
  master's mask (zero differing pixels over the full 1,572,516-pixel
  canvas) before the bytes were pinned.
- Byte-identity across ImageMagick versions is deliberately not
  claimed - encoder metadata can differ between builds - because the
  evidence system does not need it: the master's integrity is carried
  by the three hash lanes, which pin the approved bytes, not a
  re-rendering of them.

The master is the owner's approved rendering of the original pick -
one master, one recipe, no reinterpretations.
