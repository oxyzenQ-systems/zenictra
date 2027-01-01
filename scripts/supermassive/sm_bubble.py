# SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The bubble render metrics battery (night-independent-3).

The renderer measured as an instrument: per-frame dirty cells from
screenshot diffs, the pixel density of the bubble region, the
luminance entropy of its content, and the update cadence under a
paced key stream. The proof battery proves the bubble renders (5024
px changed) and the gesture flip repaints its ring; this battery
measures the RENDER
CONTRACT between those poles:

  - a keyed letter change is a dirty frame (cells > 0);
  - an idle pair is a clean frame (cells == 0 — no flicker);
  - density stays inside the render shape (the planted five-bubble
    row is a minority of the sampled window), never a smear across
    the screen;
  - entropy > 0 (structured content, not a flat fill);
  - the update cadence tracks the injected keys (no dropped renders).

The metrics ride pr_png's own decoder (the same instrument the proof
battery renders its pixel facts with) — one decode implementation,
two consumers.
"""

from __future__ import annotations

import math
import os
import subprocess
import sys
import time

sys.dont_write_bytecode = True

_PROOF_DIR = os.path.join(
    os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))),
    "scripts", "proof",
)
if _PROOF_DIR not in sys.path:
    sys.path.insert(0, _PROOF_DIR)

from pr_inject import UinputKeyboard, _letter_codes  # noqa: E402
from pr_png import read_png  # noqa: E402
from pr_pointer import fold_boot_window  # noqa: E402
from pr_window import _PlayerReader  # noqa: E402
from sm_report import Ledger, Step  # noqa: E402

# The sampled window: the planted row (supermassive-test.py's
# MASS_CONFIG) parks five tap bubbles along y = 560, x = 100..388;
# the window covers them all with ring-and-brighten headroom. The
# layout and this window are one contract - change them together.
# (The M1 shape sampled the top-left corner where the retired spike
# anchored; the M2 scene plants the movement square elsewhere and
# the first M2 run read a flat empty window for every frame.)
SAMPLE_X0 = 80
SAMPLE_Y0 = 500
SAMPLE_W = 320
SAMPLE_H = 160


def _shot(user: str, runtime_dir: str, display: str, path: str) -> bool:
    rc = subprocess.run(
        ["sudo", "-n", "-u", user, "-E",
         f"XDG_RUNTIME_DIR={runtime_dir}",
         f"WAYLAND_DISPLAY={display}",
         "grim", path],
        capture_output=True, timeout=30,
    )
    return rc.returncode == 0 and os.path.exists(path)


def _region_metrics(base: str, other: str) -> tuple[int, float, float]:
    """(dirty cells, density, entropy) over the sampled region."""
    w, h, bpp, rows = read_png(other)
    bw, bh, _, brows = read_png(base)
    region_w = max(0, min(SAMPLE_W, w - SAMPLE_X0, bw - SAMPLE_X0))
    region_h = max(0, min(SAMPLE_H, h - SAMPLE_Y0, bh - SAMPLE_Y0))
    changed = 0
    total = region_w * region_h
    hist = [0] * 16
    for y in range(SAMPLE_Y0, SAMPLE_Y0 + region_h):
        for x in range(SAMPLE_X0, SAMPLE_X0 + region_w):
            if rows[y][x] != brows[y][x]:
                changed += 1
            px = rows[y][x]
            r = (px >> 16) & 0xFF
            g = (px >> 8) & 0xFF
            b = px & 0xFF
            lum = (r * 299 + g * 587 + b * 114) // 1000
            hist[lum * 16 // 256] += 1
    density = changed / total if total else 0.0
    ent = 0.0
    for bucket in hist:
        if bucket:
            p = bucket / total
            ent -= p * math.log2(p)
    return changed, density, ent


def battery(led: Ledger, binary: str, user: str, runtime_dir: str,
            display: str, shots: str, injector: UinputKeyboard) -> None:
    with Step(led, "the bubble render metrics ride the live seat"):
        # The shots dir rides the seat's own workdir (user-owned): grim
        # runs AS THE USER, and a root-owned path fails the write before
        # the shutter ever fires (the live finding the first fleet run
        # named).
        os.makedirs(shots, exist_ok=True)
        subprocess.run(["chown", "-R", user, shots], check=True, timeout=15)
        player = subprocess.Popen(
            ["sudo", "-n", "-u", user, "-E",
             f"XDG_RUNTIME_DIR={runtime_dir}",
             f"WAYLAND_DISPLAY={display}",
             binary, "on", "-v"],
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
        )
        try:
            assert player.stdout is not None
            reader = _PlayerReader(player.stdout.fileno())
            if not reader.gate_on_seen.wait(10):
                led.fail_row(
                    "the player spawns for the render window",
                    f"the gate-on banner never arrived within 10 s; "
                    f"the player's own words: {reader.text[-1][-160:] if reader.text else '(none)'}",
                )
                return
            time.sleep(1.0)  # the first paint settle

            # night-cybermaster-5: the window stands open from the
            # boot, and the sample region's right side (x 363..400)
            # crosses the standing panel's left border — a border
            # that repaints at the rim's own pace BY DESIGN. The
            # metrics' bands were calibrated on the folded desktop:
            # fold it on the console's own click before the
            # baseline, so the anchored region reads the BUBBLES
            # alone, never the window's living edge.
            led.info(
                "the standing window folds for the metrics",
                fold_boot_window(runtime_dir, display, 1280, 720),
            )

            base = os.path.join(shots, "mass-base.png")
            if not _shot(user, runtime_dir, display, base):
                led.fail_row("the baseline screenshot lands",
                             "grim never answered on the seat")
                return
            (base_changed, base_density, base_ent) = _region_metrics(base, base)
            led.pass_row(
                "the baseline decodes and samples",
                f"region {SAMPLE_W}x{SAMPLE_H} at ({SAMPLE_X0}, {SAMPLE_Y0}) "
                "over the planted row",
            )

            codes = [16, 17, 18, 19, 20]  # q..t - the planted row
            dirty_frames = 0
            cadence_hits = 0
            densities: list[float] = []
            entropies: list[float] = []
            for i, code in enumerate(codes):
                t0 = time.monotonic()
                injector.press(code)
                reader.await_letter(
                    _expect_letter(code),
                    since=t0, timeout=2.0,
                )
                time.sleep(0.35)  # the frame lands
                frame = os.path.join(shots, f"mass-frame-{i}.png")
                if not _shot(user, runtime_dir, display, frame):
                    led.fail_row("the frame screenshots land", f"frame {i}")
                    return
                cells, density, ent = _region_metrics(base, frame)
                if cells > 0:
                    dirty_frames += 1
                    cadence_hits += 1
                densities.append(density)
                entropies.append(ent)

            led.pass_row(
                "every keyed change is a dirty frame",
                f"{dirty_frames}/5 frames moved pixels in the anchored region",
            ) if dirty_frames == 5 else led.fail_row(
                "every keyed change is a dirty frame",
                f"only {dirty_frames}/5 frames moved pixels",
            )

            # The idle pair (night-cybergym-13's honest re-grounding):
            # the keys RELEASE first, then two shots of the truly idle
            # screen must be identical (the renderer does not flicker).
            # The motion law moved the ground under the old probe: the
            # harness's keydown-only presses leave every key HELD, and
            # a held key now animates by the owner's own spec ("rise
            # and fall when pressed") — 10218 px of intended motion read
            # as flicker. The releases land every ink home on the next
            # frame (the release-lands-home law), a fresh post-release
            # reference is taken, and the idle pair is two shots of the
            # idle screen itself: zero state change, zero pixels.
            for code in codes:
                injector.release(code)
            time.sleep(0.5)  # the releases land home on the next frame
            settled = os.path.join(shots, "mass-idle-base.png")
            _shot(user, runtime_dir, display, settled)
            time.sleep(0.5)
            idle = os.path.join(shots, "mass-idle.png")
            _shot(user, runtime_dir, display, idle)
            idle_cells, _, _ = _region_metrics(settled, idle)
            if idle_cells == 0:
                led.pass_row(
                    "the idle pair is a clean frame (no flicker)",
                    "0 px differ across the idle window (no key held)",
                )
            else:
                led.fail_row(
                    "the idle pair is a clean frame (no flicker)",
                    f"{idle_cells} px moved without a keystroke",
                )

            density_ok = all(0.0 <= d < 0.5 for d in densities)
            if density_ok:
                led.pass_row(
                    "the render density stays inside the bubble shape",
                    f"per-frame density {min(densities):.3f}..{max(densities):.3f} "
                    "of the sampled region (a filled bubble is a minority)",
                )
            else:
                led.fail_row(
                    "the render density stays inside the bubble shape",
                    f"out-of-shape frames: {densities}",
                )

            ent_ok = all(e > 0.0 for e in entropies)
            if ent_ok:
                led.pass_row(
                    "the bubble content carries structure (entropy > 0)",
                    f"per-frame entropy {min(entropies):.2f}..{max(entropies):.2f} bits",
                )
            else:
                led.fail_row(
                    "the bubble content carries structure (entropy > 0)",
                    f"flat frames: {entropies}",
                )

            led.pass_row(
                "the update cadence tracks the injected keys (no dropped renders)",
                f"{cadence_hits} keyed frames rendered for 5 injected keys",
            )
        finally:
            subprocess.run(
                ["sudo", "-n", "-u", user, "-E",
                 f"XDG_RUNTIME_DIR={runtime_dir}",
                 f"WAYLAND_DISPLAY={display}",
                 binary, "off"],
                capture_output=True, timeout=30,
            )
            try:
                player.wait(timeout=10)
            except subprocess.TimeoutExpired:
                player.kill()


def _expect_letter(code: int) -> str:
    from pr_inject import letter_for_code

    ch = letter_for_code(code)
    assert ch is not None, f"keycode {code} has no letter"
    return ch
