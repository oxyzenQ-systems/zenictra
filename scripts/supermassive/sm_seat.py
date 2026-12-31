# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The shared compositor seat (night-independent-3).

One headless sway session for the whole full battery — the proof
battery's own fixture shape (the compositor runs as the session user,
not above it), brought up once and torn down once, so every seat-bound
battery (the tap metrics, the bubble render metrics, the idle
witness, the storm) rides the same seat without re-rolling the
compositor dice per module.
"""

from __future__ import annotations

import os
import shutil
import signal
import subprocess
import sys
import tempfile
import time

# The proof tree's shared helpers (the cross-tree bridge the other
# sm_* modules carry): the safe workdir law lives there.
_PROOF_DIR = os.path.join(
    os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "proof"
)
if _PROOF_DIR not in sys.path:
    sys.path.insert(0, _PROOF_DIR)
from pr_tap import plant_settings, safe_workdir  # noqa: E402

sys.dont_write_bytecode = True

_REPO_ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
_PROOF_DIR = os.path.join(_REPO_ROOT, "scripts", "proof")
SWAY_CONF = os.path.join(_PROOF_DIR, "sway.conf")

if _PROOF_DIR not in sys.path:
    sys.path.insert(0, _PROOF_DIR)


# The seat's bubble half (night-depth-cleanup-2; the [global] look
# mirror retired at night-cybermaster-6, the LTS close): the arrow
# pad the seat's batteries' pixel rows were calibrated on — the
# product's default until night-cybermaster-7 replaced it with the
# a/b/c pointer row; the seat keeps ITS fixture on purpose (the rows
# were calibrated on these four arrow bubbles, and the battery pins
# its fixture's shape) — with the look's one home in the [zxq] block
# plant_settings seals below.
SEAT_BUBBLE_CONFIG = """\
# zenictra proof config (night-depth-cleanup-2): the supermassive
# seat's bubble half — the arrow pad every seat battery's pixel rows
# were calibrated against (the seat's own fixture; the product's
# default is the a/b/c pointer row since night-cybermaster-7).

[[bubbles]]
key = "up"
x = 120
y = 560
inject = "up"

[[bubbles]]
key = "left"
x = 120
y = 720
inject = "left"

[[bubbles]]
key = "down"
x = 230
y = 720
inject = "down"

[[bubbles]]
key = "right"
x = 230
y = 560
inject = "right"
"""


def wait_display(runtime_dir: str, timeout: float = 20.0) -> str | None:
    """The display name sway actually bound (the hint, or a socket)."""
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        try:
            for name in sorted(os.listdir(runtime_dir)):
                if name.startswith("wayland-"):
                    return name
        except OSError:
            pass
        time.sleep(0.1)
    return None


class Seat:
    """The headless sway session, owned by the battery orchestrator."""

    def __init__(self, user: str) -> None:
        self.user = user
        self.workdir: str | None = None
        self.runtime_dir: str | None = None
        self.config_dir: str | None = None
        self.display: str | None = None
        self.sway: subprocess.Popen | None = None
        self.sway_log_path: str | None = None

    def start(self) -> tuple[str, str] | None:
        """Bring the seat up; (runtime_dir, display) or None on a red seat."""
        if not os.path.exists(SWAY_CONF):
            raise RuntimeError(f"the sway fixture is missing: {SWAY_CONF}")
        # The workdir plants OUTSIDE the danger lanes (the oQs-ZADC
        # OPSEC law, night-masterzen-2): the config home this seat
        # sets must obey the product's own path law — under the
        # seat user's home, never /tmp.
        self.workdir = safe_workdir("zenmass-", self.user)
        self.runtime_dir = os.path.join(self.workdir, "run")
        os.mkdir(self.runtime_dir)
        # The session's config home (the M2 config law: the player
        # seeds a config at spawn and the drag-save regenerates it).
        # The engine's own HOME must never decide where that lands:
        # the micro-VM's init runs with HOME="/" and a sudo -E spawn
        # inherits it, which parked the config at /.config and killed
        # every player spawn (the E2E legs' live catch). The seat
        # owns the config home the way it owns the runtime dir —
        # chowned with the workdir, torn down with it.
        self.config_dir = os.path.join(self.workdir, "config")
        os.mkdir(self.config_dir)
        # The fixture's own estate, planted sealed under the CURRENT
        # lane (night-depth-cleanup-2): the bubble half is the
        # seat's arrow pad (the pixel rows were calibrated
        # on the circle silhouette; the battery pins its fixture's
        # shape — the product's own default is the a/b/c row since
        # night-cybermaster-7), the settings half the battery's pins, one
        # hash-sha256 seal over the whole file.
        plant_settings(self.config_dir, SEAT_BUBBLE_CONFIG)
        subprocess.run(["chown", "-R", self.user, self.workdir], check=True, timeout=15)
        os.chmod(self.runtime_dir, 0o700)
        os.chmod(self.config_dir, 0o700)
        # The compositor's own words, kept: a seat that dies mid-battery
        # names itself here (the runner lane has no other window into
        # sway's failure modes).
        self.sway_log_path = os.path.join(self.workdir, "sway.log")
        sway_log = open(self.sway_log_path, "w+b")
        self.sway = subprocess.Popen(
            ["sudo", "-n", "-u", self.user, "-E",
             f"XDG_RUNTIME_DIR={self.runtime_dir}",
             "WLR_BACKENDS=headless",
             "WLR_LIBINPUT_NO_DEVICES=1",
             "WLR_RENDERER=pixman",
             "sway", "-c", SWAY_CONF],
            stdout=sway_log,
            stderr=subprocess.STDOUT,
        )
        display = wait_display(self.runtime_dir)
        if display is None:
            self._log_tail()
            self.stop()
            return None
        if self.sway.poll() is not None:
            # The socket may exist while sway is already dying; a dead
            # seat owns every later battery's red. Name it now.
            self._log_tail()
            self.stop()
            return None
        self.display = display
        return self.runtime_dir, display

    def _log_tail(self) -> None:
        try:
            tail = open(self.sway_log_path, "rb").read()[-600:].decode(
                "utf-8", "replace"
            )
            print(f"sway log tail: {tail}", flush=True)
        except OSError:
            pass

    def log_tail(self) -> str:
        try:
            return open(self.sway_log_path, "rb").read()[-600:].decode(
                "utf-8", "replace"
            )
        except OSError:
            return "(the sway log is gone)"

    def env_for(self) -> list[str]:
        """The sudo env-assignment prefix that lands a verb on the seat.

        The config home rides with the seat (never the engine's own
        HOME): every player verb seeds or loads its bubbles from the
        session's own config dir."""
        return [
            "sudo", "-n", "-u", self.user, "-E",
            f"XDG_RUNTIME_DIR={self.runtime_dir}",
            f"XDG_CONFIG_HOME={self.config_dir}",
            f"WAYLAND_DISPLAY={self.display}",
        ]

    def stop(self) -> None:
        if self.sway is not None and self.sway.poll() is None:
            self.sway.send_signal(signal.SIGTERM)
            try:
                self.sway.wait(timeout=10)
            except subprocess.TimeoutExpired:
                self.sway.kill()
        if self.workdir:
            shutil.rmtree(self.workdir, ignore_errors=True)
            self.workdir = None
