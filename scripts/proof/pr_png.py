# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""A minimal PNG reader (night-independent-1) — the battery's eyes.

Pure stdlib (zlib + struct): the screenshot lane needs pixel facts,
not an image library. Reads exactly the PNG shape `grim` emits
(non-interlaced, 8-bit, RGB or RGBA) plus the common baseline
shapes (grayscale), unfiltering all five filter types.

What this decoder refuses (by design, loudly, not silently): any
PNG with interlacing (Adam7), bit depths below 8, or palette-based
color — `grim` never produces those, and a proof instrument that
quietly degraded would be a lie.
"""

from __future__ import annotations

import struct
import sys
import zlib

sys.dont_write_bytecode = True


class PngError(Exception):
    """The refusal vocabulary: a shape this reader does not claim."""


def _paeth(a: int, b: int, c: int) -> int:
    # The Paeth predictor, the textbook form.
    p = a + b - c
    pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
    if pa <= pb and pa <= pc:
        return a
    if pb <= pc:
        return b
    return c


def read_png(path: str) -> tuple[int, int, int, list[list[int]]]:
    """Read a PNG into (width, height, bytes_per_pixel, rows).

    `rows` is a list of per-pixel ARGB values (0xAARRGGBB), alpha
    255 for RGB shapes. RGB order is normalized to R,G,B,A.
    """
    with open(path, "rb") as fh:
        data = fh.read()
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise PngError(f"{path}: not a PNG (signature mismatch)")

    width = height = depth = color_type = interlace = None
    idat = bytearray()
    offset = 8
    while offset < len(data):
        (length,) = struct.unpack(">I", data[offset : offset + 4])
        ctype = data[offset + 4 : offset + 8][0:4]
        body = data[offset + 8 : offset + 8 + length]
        offset += 12 + length  # length + type + body + CRC
        if ctype == b"IHDR":
            width, height, depth, color_type, _, _, interlace = struct.unpack(
                ">IIBBBBB", body
            )
        elif ctype == b"IDAT":
            idat.extend(body)
        elif ctype == b"IEND":
            break

    if width is None:
        raise PngError(f"{path}: no IHDR chunk")
    if interlace != 0:
        raise PngError(f"{path}: interlaced PNG — this reader refuses the shape")
    if depth != 8:
        raise PngError(f"{path}: bit depth {depth} — only depth 8 is read")

    if color_type == 6:      # RGBA
        bpp, channels = 4, 4
    elif color_type == 2:    # RGB
        bpp, channels = 3, 3
    elif color_type == 0:    # grayscale
        bpp, channels = 1, 1
    else:
        raise PngError(f"{path}: color type {color_type} — not a shape grim emits")

    raw = zlib.decompress(bytes(idat))
    stride = width * bpp
    if len(raw) != (stride + 1) * height:
        raise PngError(
            f"{path}: inflated data is {len(raw)} bytes, expected {(stride + 1) * height}"
        )

    rows: list[list[int]] = []
    prev = [0] * stride
    pos = 0
    for _ in range(height):
        ftype = raw[pos]
        pos += 1
        line = list(raw[pos : pos + stride])
        pos += stride
        out = [0] * stride
        for i in range(stride):
            a = out[i - bpp] if i >= bpp else 0
            b = prev[i]
            c = prev[i - bpp] if i >= bpp else 0
            if ftype == 0:
                pass
            elif ftype == 1:
                line[i] = (line[i] + a) & 0xFF
            elif ftype == 2:
                line[i] = (line[i] + b) & 0xFF
            elif ftype == 3:
                line[i] = (line[i] + (a + b) // 2) & 0xFF
            elif ftype == 4:
                line[i] = (line[i] + _paeth(a, b, c)) & 0xFF
            else:
                raise PngError(f"{path}: filter type {ftype} out of range")
            out[i] = line[i]
        prev = out

        row: list[int] = []
        for x in range(width):
            base = x * bpp
            if channels == 4:
                r, g, b, a = out[base : base + 4]
            elif channels == 3:
                r, g, b = out[base : base + 3]
                a = 255
            else:
                r = g = b = out[base]
                a = 255
            row.append((a << 24) | (r << 16) | (g << 8) | b)
        rows.append(row)
    return width, height, bpp, rows


def diff_region(
    rows_a: list[list[int]],
    rows_b: list[list[int]],
    region: tuple[int, int, int, int],
    tolerance: int = 16,
) -> int:
    """Count pixels differing beyond `tolerance` inside the region.

    `region` is (x0, y0, x1, y1) exclusive-end. Returns -1 when the
    images do not share the geometry (a comparison that cannot be
    made is never a clean count).
    """
    if len(rows_a) != len(rows_b) or len(rows_a[0]) != len(rows_b[0]):
        return -1
    x0, y0, x1, y1 = region
    changed = 0
    for y in range(y0, min(y1, len(rows_a))):
        row_a, row_b = rows_a[y], rows_b[y]
        for x in range(x0, min(x1, len(row_a))):
            pa, pb = row_a[x], row_b[x]
            if (
                abs(((pa >> 16) & 0xFF) - ((pb >> 16) & 0xFF)) > tolerance
                or abs(((pa >> 8) & 0xFF) - ((pb >> 8) & 0xFF)) > tolerance
                or abs((pa & 0xFF) - (pb & 0xFF)) > tolerance
            ):
                changed += 1
    return changed
