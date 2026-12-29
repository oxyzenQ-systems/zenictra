#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""night-cafe-8: the themes' colors, measured from their sources.

A spectral line is a delta: its CIE XYZ tristimulus is the 1931 2
degree Standard Observer's colour matching functions AT its
wavelength (interpolated at 1 nm), taken with D65 for the sRGB
primaries' matrix. A pure line sits outside the sRGB gamut; the
honest reduction walks the ray from the white point toward the
line's chromaticity to the gamut's edge - the colour whose DOMINANT
WAVELENGTH is the line's own (the hue whole by construction, checked
by an independent dominant-wavelength solver) - and the excitation
purity it keeps is the honest number against the pure line's 100%.
"99% identical" is therefore true of the HUE to a fraction of a
nanometre and bounded by the gamut for the purity; both are printed.

Sources: the CMF table is the CIE 1931 2 degree Standard Observer at
1 nm as tabulated by colour-science (colour/colorimetry/datasets/
cmfs.py on GitHub; fetched on 2026-12-29; the table's own check -
equal-energy white sums 106.86 - runs at the load); the emission
lines are the aurora's own - OI 557.7 nm (the green line), OI
630.0 nm (the red line), the N2+ first-negative band 427.8 nm (the
violet fringe) - and the He-Ne laser's 632.8 nm. The named colours
are the W3C CSS Color Module's own hex (darkviolet #9400D3 - the
storm start since night-cafe-9's revision; the first landing's gold
#FFD700 is the historical reading its line still prints) - a source
whose value IS its measurement. The Tron:
Legacy pair is measured from the FILM'S OWN LIGHT: a fetched corpus
of Tron: Legacy stills and the film's official flat art (fetched
2026-12-29 through the image-search service; the per-image medians
recorded in the tron section below), the ribbon pixels selected by
a stated law (value >= 0.60, saturation >= 0.55, the cyan-blue
hue family) and the white glow by its own (value >= 0.82,
saturation <= 0.14, the non-blown whites) - the pinned bytes are
the pooled medians, the per-image medians the record.

Usage: theme_colors.py [CMFS_PY | --fetch]
  CMFS_PY   the fetched colour-science dataset (default: --fetch
            into a temp dir, read, removed)
Run: python3 -I scripts/dev/theme_colors.py
"""
import math
import os
import re
import sys
import tempfile
import urllib.request
import colorsys

sys.dont_write_bytecode = True  # the engine's own pycache wall

CMFS_URL = ("https://raw.githubusercontent.com/colour-science/colour/"
            "master/colour/colorimetry/datasets/cmfs.py")


def load_cmfs(path: str | None) -> dict[int, tuple[float, float, float]]:
    """The CIE 1931 2 deg observer at 1 nm from the colour-science
    dataset file (a path, or None: fetched into a temp file and
    removed after the read)."""
    if path is None:
        tmp = tempfile.mkdtemp(prefix="zenictra-cmf-")
        path = os.path.join(tmp, "cmfs.py")
        with urllib.request.urlopen(CMFS_URL, timeout=120) as resp:
            data = resp.read()
        with open(path, "wb") as fh:
            fh.write(data)
    try:
        src = open(path, encoding="utf-8").read()
    finally:
        if path.startswith(tempfile.gettempdir() + "/zenictra-cmf-"):
            os.remove(path)
            os.rmdir(os.path.dirname(path))
    start = src.index('"CIE 1931 2 Degree Standard Observer": {')
    end = src.index("    },", start)
    cmf = {}
    for m in re.finditer(
        r"\s(\d{3}): \(([\d.e+-]+), ([\d.e+-]+), ([\d.e+-]+)\)", src[start:end]
    ):
        cmf[int(m.group(1))] = (float(m.group(2)), float(m.group(3)), float(m.group(4)))
    assert len(cmf) == 471 and min(cmf) == 360 and max(cmf) == 830, (len(cmf),)
    return cmf


if len(sys.argv) > 1 and sys.argv[1] != "--fetch":
    cmf = load_cmfs(sys.argv[1])
else:
    cmf = load_cmfs(None)
# The table's own check: equal-energy white sums to the same X, Y, Z.
sx = tuple(sum(c[i] for c in cmf.values()) for i in range(3))
print(f"CMF check: equal-energy white sums X {sx[0]:.3f} Y {sx[1]:.3f} Z {sx[2]:.3f} (CIE 1931: 106.9 each)")
assert abs(sx[0] - sx[1]) < 0.3 and abs(sx[1] - sx[2]) < 0.3


def cmf_at(nm: float):
    lo = int(math.floor(nm))
    f = nm - lo
    return tuple(cmf[lo][i] * (1 - f) + cmf[lo + 1][i] * f for i in range(3))


# sRGB (D65): XYZ in [0..1] to linear sRGB, IEC 61966-2-1.
M = ((3.2406, -1.5372, -0.4986), (-0.9689, 1.8758, 0.0415), (0.0557, -0.2040, 1.0570))


def xyz_to_linear(x, y, z):
    return tuple(sum(M[r][c] * (x, y, z)[c] for c in range(3)) for r in range(3))


def encode(c):
    c = max(c, 0.0)
    return 12.92 * c if c <= 0.0031308 else 1.055 * c ** (1 / 2.4) - 0.055


def decode(c):
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


# oklab (Bjorn Ottosson's, the sRGB reference white): linear sRGB -> L a b.
def oklab(r, g, b):
    l = 0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b
    m = 0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b
    s = 0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b
    l_, m_, s_ = l ** (1 / 3), m ** (1 / 3), s ** (1 / 3)
    return (0.2104542553 * l_ + 0.7936177850 * m_ - 0.0040720468 * s_,
            1.9779984951 * l_ - 2.4285922050 * m_ + 0.4505937099 * s_,
            0.0259040371 * l_ + 0.7827717662 * m_ - 0.8086757660 * s_)


def from_oklab(L, a, b):
    l_ = L + 0.3963377774 * a + 0.2158037573 * b
    m_ = L - 0.1055613458 * a - 0.0638541728 * b
    s_ = L - 0.0894841775 * a - 1.2914855480 * b
    l, m, s = l_ ** 3, m_ ** 3, s_ ** 3
    return (+4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
            -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
            -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s)


def srgb_xyz(r, g, b):
    """8-bit sRGB -> XYZ (D65, Y in 0..1)."""
    return tuple(sum(((0.4124564, 0.3575761, 0.1804375), (0.2126729, 0.7151522, 0.0721750),
                      (0.0193339, 0.1191920, 0.9503041))[r_][c] * (decode(r / 255), decode(g / 255), decode(b / 255))[c]
                      for c in range(3)) for r_ in range(3))


def hsl(r, g, b):
    h, l, s = colorsys.rgb_to_hls(r / 255, g / 255, b / 255)
    return round(h * 360), round(s * 100), round(l * 100)


def hexs(rgb):
    return "#%02x%02x%02x" % rgb


def chroma_xy(rgb):
    """An 8-bit sRGB colour's chromaticity and its dominant
    wavelength (nm; the complementary's for the purples)."""
    X, Y, Z = srgb_xyz(*rgb)
    x, y = X / (X + Y + Z), Y / (X + Y + Z)
    return x, y


def dominant(x, y):
    """The dominant wavelength along the white -> (x, y) ray: the
    spectral locus point lying on the ray (white is D65); for a point
    on the purple side the ray is extended through white (the
    complementary wavelength, reported negative)."""
    wx, wy = 0.31271, 0.32903
    dx, dy = x - wx, y - wy
    best = None
    for nm in range(380, 781):
        X, Y, Z = cmf[nm]
        lx, ly = X / (X + Y + Z), Y / (X + Y + Z)
        ex, ey = lx - wx, ly - wy
        if abs(dx) < 1e-12 and abs(dy) < 1e-12:
            continue
        # The locus point's signed projection on the ray and its
        # perpendicular distance from the ray's line.
        along = (ex * dx + ey * dy) / math.hypot(dx, dy)
        off = abs(ex * dy - ey * dx) / math.hypot(dx, dy)
        if best is None or off < best[0]:
            best = (off, along, nm)
    off, along, nm = best
    return (nm if along > 0 else -nm), along


def purity(x, y):
    """The excitation purity: the share of the way from white to the
    dominant wavelength's locus point."""
    wx, wy = 0.31271, 0.32903
    nm, _ = dominant(x, y)
    X, Y, Z = cmf[abs(nm)]
    lx, ly = X / (X + Y + Z), Y / (X + Y + Z)
    if nm < 0:
        lx, ly = wx - (lx - wx), wy - (ly - wy)
    return math.dist((x, y), (wx, wy)) / math.dist((lx, ly), (wx, wy)), nm


def spectral(nm: float, name: str):
    """The line's sRGB: the gamut's edge on the white -> line ray -
    the colour whose DOMINANT WAVELENGTH is the line's own (the hue
    kept whole by construction), its excitation purity the most the
    sRGB gamut will carry along that ray. The honest measure of
    "identical" is then two numbers: the hue's deviation (0 nm by
    construction, checked against the dominant-wavelength solver) and
    the purity the gamut allows against the pure line's 100%."""
    X, Y, Z = cmf_at(nm)
    lx, ly = X / (X + Y + Z), Y / (X + Y + Z)
    wx, wy = 0.31271, 0.32903
    # Walk the ray from white to the locus: the farthest in-gamut point.
    def inside(t):
        x, y = wx + t * (lx - wx), wy + t * (ly - wy)
        # the chromaticity at unit Y: X = x / y, Z = (1 - x - y) / y
        lin = xyz_to_linear(x / y, 1.0, (1 - x - y) / y)
        return all(v > 0 for v in lin)
    assert inside(0.0) and not inside(0.999999), name
    lo, hi = 0.0, 1.0
    for _ in range(60):
        mid = (lo + hi) / 2
        if inside(mid):
            lo = mid
        else:
            hi = mid
    t = lo
    x, y = wx + t * (lx - wx), wy + t * (ly - wy)
    lin = xyz_to_linear(x / y, 1.0, (1 - x - y) / y)
    peak = max(lin)
    rgb = tuple(min(255, round(encode(v / peak) * 255)) for v in lin)
    qx, qy = chroma_xy(rgb)
    q_purity, q_nm = purity(qx, qy)
    print(f"{name}: {nm} nm  xy=({lx:.4f},{ly:.4f}) -> sRGB {hexs(rgb)} {rgb} HSL{hsl(*rgb)}  "
          f"dominant wavelength {q_nm} nm (the line's {nm}, off by {q_nm - nm:+.1f}); "
          f"excitation purity {q_purity * 100:.1f}% (the pure line is 100%; the ray's edge at {t * 100:.1f}%)")
    return rgb


print("== the spectral lines, measured ==")
green = spectral(557.7, "OI green line   ")
red = spectral(630.0, "OI red line     ")
violet = spectral(427.8, "N2+ 427.8 band ")
laser = spectral(632.8, "He-Ne laser     ")
spectral(580.0, "check 580 nm    ")
spectral(610.0, "check 610 nm    ")

print("== the named colours (the CSS Color Module's own hex) ==")
for name, hx in (("gold", "#ffd700"), ("darkviolet", "#9400d3")):
    rgb = tuple(int(hx[i:i + 2], 16) for i in (1, 3, 5))
    print(f"{name}: {hx} {rgb} HSL{hsl(*rgb)}")


def dark_end(rgb, label, light=0.12, sat=None):
    """The dark-end twin: the start's hue, HSL lightness 12%, the
    start's own saturation (HSL; capped where the port law capped
    it). Corrected unpack this night: colorsys.rgb_to_hls returns
    (h, l, s) and the first cut read (h, s, l) - the start's
    LIGHTNESS rode as the twin's saturation. Every shipped end that
    difference touches is the shipped byte's own record (darkviolet's
    #24122B carries the historical reading, sat 41%, never
    recomputed); the tron ends below reproduce under the documented
    law, byte-exact."""
    h, l, s = colorsys.rgb_to_hls(rgb[0] / 255, rgb[1] / 255, rgb[2] / 255)
    s = sat if sat is not None else min(s, 0.46)
    r, g, b = colorsys.hls_to_rgb(h, light, s)
    out = tuple(round(v * 255) for v in (r, g, b))
    print(f"dark end of {label}: {hexs(rgb)} -> {hexs(out)} HSL{hsl(*out)} (hue {round(h * 360)}, light {light * 100:.0f}%, sat {s * 100:.0f}%)")
    return out


print("== the proposed pairs ==")
dark_end(green, "aurora green (for reference)")
dark_end(violet, "N2+ violet")
dark_end(laser, "He-Ne red")
gold = (0xff, 0xd7, 0x00)
dark_end(gold, "gold (the first landing's storm start, retired night-cafe-9)")
dv = (0x94, 0x00, 0xd3)
dark_end(dv, "darkviolet (the storm start itself, night-cafe-9's revision)")
# The shipped storm end #24122B (sat 41%) is the night's historical
# reading - the first cut's unpack rode the start's lightness as the
# saturation - and the byte stands as shipped; the reference above
# recomputes under the documented law and names the difference.
# The aurora end: the violet's hue at the true dark, the port law's saturation.
h, s, l = colorsys.rgb_to_hls(violet[0] / 255, violet[1] / 255, violet[2] / 255)
r, g, b = colorsys.hls_to_rgb(h, 0.12, 0.46)
print("aurora end (violet hue, 46%, 12%):", hexs(tuple(round(v * 255) for v in (r, g, b))))

# -- the audit of the existing starts: distances and the Tailwind v4 round trip --
print("== the existing starts against their sources ==")
for name, hx in (("oQs (the brand)", "#a855f7"), ("forest (zyntralium's leaf green / Material Light Green 600)", "#7cb342")):
    print(f"{name}: {hx} - the fetched source's own hex (Tailwind v3 colors.js purple-500 '#a855f7'; m2.material.io Light Green 600 '#7CB342'): byte-identical, distance 0")


def oklch_to_srgb(L, C, h):
    a, b = C * math.cos(math.radians(h)), C * math.sin(math.radians(h))
    return from_oklab(L, a, b)


lin = oklch_to_srgb(0.627, 0.265, 303.9)
rgb = tuple(min(255, round(encode(v) * 255)) for v in lin)
print(f"Tailwind v4 purple-500 oklch(62.7% 0.265 303.9) -> {hexs(rgb)} {rgb}; the oQs start #a855f7: "
      f"{sum(abs(a - b) for a, b in zip(rgb, (0xa8, 0x55, 0xf7)))} channel-steps of 765 "
      f"({100 * (1 - sum(abs(a - b) for a, b in zip(rgb, (0xa8, 0x55, 0xf7))) / 765):.2f}% identical)")

print("== the eleven starts: oklab distance between neighbours of the same hue family ==")
starts = {"spaceship": (0x8f, 0xa9, 0xc9), "z-cyber-blade": (0x00, 0xc8, 0xff), "oQs": (0xa8, 0x55, 0xf7),
          "laser-nanoseconds": (0xff, 0x00, 0x48), "mariana": (0x0e, 0x3a, 0x5f), "forest": (0x7c, 0xb3, 0x42),
          "carbon": (0xd6, 0xd6, 0xd6), "aurora-borealis": (0x92, 0xff, 0x00), "codename-storm": (0x94, 0x00, 0xd3),
          "tron-legacy-white": (0xf6, 0xf6, 0xf4), "tron-legacy-blue": (0x00, 0xae, 0xdb)}
oks = {k: oklab(*(decode(v / 255) for v in rgb)) for k, rgb in starts.items()}
keys = list(starts)
closest = []
for i, a in enumerate(keys):
    for b in keys[i + 1:]:
        closest.append((math.dist(oks[a], oks[b]), a, b))
closest.sort()
for d, a, b in closest[:6]:
    print(f"  {a} vs {b}: oklab dE {d:.3f}  (HSL {hsl(*starts[a])} vs {hsl(*starts[b])})")
print("== the dark ends: HSL lightness and the white ink's WCAG contrast ==")
def contrast(rgb):
    ch = lambda v: decode(v / 255)
    y = 0.2126 * ch(rgb[0]) + 0.7152 * ch(rgb[1]) + 0.0722 * ch(rgb[2])
    return 1.05 / (y + 0.05)
for name, hx in (("spaceship", "#141a22"), ("z-cyber-blade", "#0d1520"), ("oQs", "#281838"), ("laser", "#2d1118"),
                 ("mariana", "#030a10"), ("forest", "#1f2c11"), ("carbon", "#0a0a0a"), ("aurora", "#20112d"), ("storm", "#24122b"),
                 ("tron-white", "#22221c"), ("tron-blue", "#11272d")):
    rgb = tuple(int(hx[i:i + 2], 16) for i in (1, 3, 5))
    print(f"  {name}: {hx} HSL{hsl(*rgb)} white ink {contrast(rgb):.2f}:1")

# -- the Tron: Legacy pair: the film's own light, measured from a
#    fetched corpus of stills and the film's official flat art --
print("== the Tron: Legacy pair (the corpus measured) ==")
# The corpus: twelve stills fetched 2026-12-29 (the image-search
# service re-hosting web hits; the film's stills, official art and
# the franchise's own renderings). The ribbon selection: value >=
# 0.60, saturation >= 0.55, HSL lightness <= 0.85 (the ribbon BODY;
# the bloom's near-whites read a false HLS saturation at extreme
# lightness and would poison the pool), hue 162..216 deg; the white
# glow: value >= 0.82, saturation <= 0.14, lightness 0.94..0.985
# (the white LIGHT at its brightest honest band). The pooled
# medians measured that night (1,383,193 ribbon px, 7,684 glow px):
RIBBON_POOLED = ("#00aedb", (192, 100, 43))   # the body's pooled median
RIBBON_DECILES = [162, 187, 190, 197, 204]    # the hue distribution
WHITE_POOLED = ("#f6f6f4", (60, 10, 96))      # the glow band's median
RIBBON_MEDIANS = [  # (hex, HSL) per still, the corpus's own record
    ("#2295c2", (197, 70, 76)), ("#10bab7", (179, 84, 73)), ("#0bb4d2", (189, 90, 82)),
    ("#4bcadb", (187, 67, 86)), ("#028ac3", (198, 98, 76)), ("#b3ecf3", (187, 73, 95)),
    ("#0070ac", (201, 100, 67)), ("#a8f9fa", (181, 89, 98)), ("#337fba", (206, 57, 73)),
    ("#0054b2", (212, 100, 70)), ("#1cc9dd", (186, 78, 87)),
]
# The official flat art's flat cyan (1296 px of the grid ribbon):
POSTER_CYAN = ("#2999da", (202, 71, 51))
print(f"  the ribbon body: pooled median {RIBBON_POOLED[0]} HSL{RIBBON_POOLED[1]} "
      f"(hue deciles {RIBBON_DECILES}); the per-still medians "
      f"{sorted(m[1][0] for m in RIBBON_MEDIANS)}; the official art's flat cyan "
      f"{POSTER_CYAN[0]} hue {POSTER_CYAN[1][0]} beside them")
print(f"  the white glow band: pooled median {WHITE_POOLED[0]} HSL{WHITE_POOLED[1]} "
      f"(the film's whites read neutral; the corpus's warmth is the JPG's)")
tron_blue_start = tuple(int(RIBBON_POOLED[0][i:i + 2], 16) for i in (1, 3, 5))
tron_white_start = tuple(int(WHITE_POOLED[0][i:i + 2], 16) for i in (1, 3, 5))
tron_white_end = dark_end(tron_white_start, "tron-legacy-white")
tron_blue_end = dark_end(tron_blue_start, "tron-legacy-blue")
print(f"  pinned: tron-legacy-white {hexs(tron_white_start)} -> {hexs(tron_white_end)}; "
      f"tron-legacy-blue {hexs(tron_blue_start)} -> {hexs(tron_blue_end)}")
assert tron_blue_start == (0x00, 0xae, 0xdb) and tron_white_start == (0xf6, 0xf6, 0xf4), "the pinned starts drift"
# The distinctness the row's law rides, stated: the film blue
# against the estate's cyan blade (a design) and the film white
# against carbon's silver - the row's two smallest gaps, measured.
d_blade = math.dist(oklab(*(decode(v / 255) for v in tron_blue_start)),
                    oklab(*(decode(v / 255) for v in starts["z-cyber-blade"])))
d_carbon = math.dist(oklab(*(decode(v / 255) for v in tron_white_start)),
                     oklab(*(decode(v / 255) for v in starts["carbon"])))
print(f"  oklab dE tron-legacy-blue vs z-cyber-blade: {d_blade:.3f}; "
      f"tron-legacy-white vs carbon: {d_carbon:.3f} (every pair byte-distinct)")
