# SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

"""The pristine-pad battery (night-cybermaster-5): the adaptive canvas,
read on a REAL seat.

The owner's law is that zenictra is adaptive and nothing about the
screen size is switched by hand, and the canvas pills are retired.
Until this night the law was a claim: the pad a first run plants was
spaced for the file's STORED canvas — always the base 1920x1200 on a
first run, whatever the panel — and on a smaller panel the lower
row stood off screen. The lane under test (player_persist's
`space_pristine_pad`) gives a still-pristine pad the output the
compositor just configured, repaints the scene on it, and writes the
sealed file once. This battery reads all three halves back:

  Row A — the first run plants the pad on the LIVE output: the
          sealed file read back, the four a/b/c/d bubbles
          (night-cybermaster-7) at the places the product's own
          proportion law names for the canvas THE PLAYER ITSELF
          reported (never the battery's assumption).
  Row B — the scene paints the spaced pad: the seat's screenshot
          against the warm frame, ink where the file says, nothing
          at the base canvas's place.
  Row C — the second boot rewrites nothing: `off`, `on` again — the
          file's bytes and its modification time stand (the diff law;
          the layout is no longer pristine).

The seat is the proof lane's own: headless sway at the fixed output
(scripts/proof/sway.conf), a fresh EMPTY XDG_CONFIG_HOME the battery
plants under the handover user's home (the product's path law), and
no config planted by hand — the first run is the shape under test.

Run lane (root, the same shape CI runs): through nightproof.py, or

    sudo python3 scripts/proof/pr_pristine.py --binary target/release/zenictra --user runner
"""

from __future__ import annotations

import argparse
import os
import re
import shutil
import signal
import subprocess
import sys
import time

sys.dont_write_bytecode = True

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from pr_png import diff_region, read_png  # noqa: E402
from pr_report import Ledger, Step  # noqa: E402
from pr_tap import _run, _run_as_user, safe_workdir  # noqa: E402
from pr_window import (  # noqa: E402
    REGION_CHANGED_MIN,
    REGION_QUIET_MAX,
    SETTLE_S,
    _env_user,
    _grim,
    _grim_retry,
    _player_diag,
    _PlayerReader,
    _wait_display,
)

# The default pad on the BASE canvas (src/config/mutate.rs
# default_config, night-cybermaster-7): the a/b/c/d pointer row — a
# bubble's file word and its top-left corner. A pointer bubble
# writes no `inject` line; the reader below keys on the three
# lines every bubble carries.
BASE_PAD: dict[str, tuple[int, int]] = {
    "a": (120, 560),
    "b": (230, 560),
    "c": (340, 560),
    "d": (450, 560),
}
BASE_CANVAS = (1920, 1200)
BUBBLE_PX = 48  # the settings' default button size
GATE_ON_S = 10.0
LANDING_S = 12.0
# The player's own verbose fact: "scene live — WxH canvas".
_LIVE_CANVAS = re.compile(r"scene live — (\d+)x(\d+) canvas")
_BUBBLE = re.compile(r'\[\[bubbles\]\]\s*key = "(\w+)"\s*x = (\d+)\s*y = (\d+)')


def _spaced_pad(canvas: tuple[int, int]) -> dict[str, tuple[int, int]]:
    """The product's proportion law, mirrored for the verdict: the
    base corner scaled by the canvas over the base, integer floor."""
    w, h = canvas
    return {
        key: (x * w // BASE_CANVAS[0], y * h // BASE_CANVAS[1])
        for key, (x, y) in BASE_PAD.items()
    }


def _read_pad(config_path: str) -> dict[str, tuple[int, int]]:
    with open(config_path, encoding="utf-8") as handle:
        text = handle.read()
    return {key: (int(x), int(y)) for key, x, y in _BUBBLE.findall(text)}


def _box(pad: dict[str, tuple[int, int]]) -> tuple[int, int, int, int]:
    """The bounding box the pad's bubbles paint in, exclusive-end."""
    xs = [x for x, _ in pad.values()]
    ys = [y for _, y in pad.values()]
    return (min(xs), min(ys), max(xs) + BUBBLE_PX, max(ys) + BUBBLE_PX)


# The oQs-control window stands at the canvas's center, and on a small
# seat its left edge reaches into the BASE-canvas place of the pad (the
# a/b/c/d row's base place runs to x = 498; on the 1280x720 CI seat the
# window starts painting inside that — the arm64 and x86 proof runs of
# 2026-12-31 read 1296 px there with the pad correctly spaced). The
# stray metric therefore reads the base place OUTSIDE the central half
# of the canvas: the pad's own base bubbles a (x 120..168) and b
# (x 230..278) stand whole left of it, so a pad painted at the base
# place still reads loud (a whole bubble is ~1500 px against the 250 px
# ceiling), while the window's ink is never mistaken for a stray pad.
# A seat whose base place sits entirely inside the lane cannot tell
# the two apart and is refused by the caller, never passed.
WINDOW_LANE = (0.25, 0.75)  # fractions of the canvas width


def _stray_box(pad: dict[str, tuple[int, int]], canvas: tuple[int, int]) -> tuple[int, int, int, int]:
    """The base-canvas place of the pad, left of the window lane."""
    x0, y0, x1, y1 = _box(pad)
    return (x0, y0, min(x1, int(canvas[0] * WINDOW_LANE[0])), y1)


def _whole_bubbles_outside_lane(pad: dict[str, tuple[int, int]], canvas: tuple[int, int]) -> int:
    """How many of the pad's bubbles stand whole left of the window lane."""
    lane = int(canvas[0] * WINDOW_LANE[0])
    return sum(1 for x, _ in pad.values() if x + BUBBLE_PX <= lane)


def _boot(binary: str, handover_user: str, runtime_dir: str, display: str,
          config_dir: str, verbose: bool) -> tuple[subprocess.Popen, _PlayerReader]:
    argv = _env_user(handover_user, runtime_dir, display) + [
        f"XDG_CONFIG_HOME={config_dir}", binary, "on",
    ]
    if verbose:
        argv.append("-v")
    player = subprocess.Popen(
        argv,
        stdout=subprocess.PIPE,
        # The player's eprintln diagnostics ride the same stream the
        # reader consumes (the batteries' own shape).
        stderr=subprocess.STDOUT,
    )
    assert player.stdout is not None
    return player, _PlayerReader(player.stdout.fileno())


def _stop(ledger: Ledger, binary: str, handover_user: str, player: subprocess.Popen,
          reader: _PlayerReader, row: str) -> bool:
    """`off` from another terminal, the player's own exit, the reap."""
    rc, out = _run_as_user(binary, ["off"], handover_user)
    if not (rc == 0 and "gate: off" in out):
        ledger.fail_row(row, f"`off` answered rc={rc}: {out[:160]}")
        return False
    if not reader.player_stopped.wait(GATE_ON_S):
        ledger.fail_row(
            row,
            f"the player never printed its stop banner — live state: {_player_diag()}"
            f" — the player's own output: {reader.snapshot()}",
        )
        return False
    try:
        player.wait(timeout=10)
    except subprocess.TimeoutExpired:
        ledger.fail_row(row, "the player is still running 10 s after `off`")
        return False
    ledger.pass_row(row, f"'player stopped' on the player's stdout, exit {player.returncode}")
    return True


def battery(ledger: Ledger, binary: str, handover_user: str, sway_conf: str) -> None:
    # The tap first (the edit battery's own shape): `on` opens the
    # pinned control map before it opens the gate, and the player
    # refuses without it — the battery's first live run read exactly
    # that refusal, named.
    with Step(ledger, "the pristine battery plants the tap"):
        # The idempotent lane's answer counts (night-latenight-1):
        # the contract is the tap stands AND the grant is armed.
        rc, out = _run(binary, ["attach"], sudo_user=handover_user)
        if not (rc == 0 and ("tap attached" in out or "tap is already attached" in out)):
            ledger.fail_row("the pristine battery plants the tap", f"rc={rc}: {out[:200]}")
            return

    # The workdir plants OUTSIDE the danger lanes (the product's path
    # law): an EMPTY config home — the first run is the shape under
    # test, so no settings are planted by hand.
    workdir = safe_workdir("zenpristine-", handover_user)
    runtime_dir = os.path.join(workdir, "run")
    config_dir = os.path.join(workdir, "config")
    shots = os.path.join(workdir, "shots")
    os.mkdir(runtime_dir)
    os.mkdir(config_dir)
    os.mkdir(shots)
    subprocess.run(["chown", "-R", handover_user, workdir], check=True, timeout=15)
    os.chmod(runtime_dir, 0o700)
    config_path = os.path.join(config_dir, "zenictra", "zenictra.toml")

    sway_log = open(os.path.join(workdir, "sway.log"), "w+b")
    # The seat's own pre-flights: sway and grim must exist on this
    # host — the proof seat's environment facts, named before the
    # wait and the pixel rows.
    if shutil.which("sway") is None:
        ledger.fail_row(
            "the pristine battery's compositor session comes up",
            "sway is not installed on this host — the proof seat's compositor: "
            "install it (pacman -S sway / apt-get install sway) and re-run",
        )
        return
    if shutil.which("grim") is None:
        ledger.fail_row(
            "the pristine battery's compositor session comes up",
            "grim is not installed on this host — the proof seat's screenshot tool: "
            "install it (pacman -S grim / apt-get install grim) and re-run",
        )
        return
    sway = subprocess.Popen(
        _env_user(handover_user, runtime_dir)
        + ["WLR_BACKENDS=headless", "WLR_LIBINPUT_NO_DEVICES=1", "sway", "-c", sway_conf],
        stdout=sway_log,
        stderr=sway_log,
    )
    player: subprocess.Popen | None = None
    try:
        display = _wait_display(runtime_dir)
        if display is None:
            ledger.fail_row(
                "the pristine battery's compositor session comes up",
                f"no wayland socket in {runtime_dir} after 20 s (sway pid {sway.pid})",
            )
            return
        warm = os.path.join(shots, "warm.png")
        if not _grim_retry(handover_user, runtime_dir, display, warm):
            ledger.fail_row(
                "the pristine battery's compositor session comes up",
                "sway is up but grim never answered",
            )
            return
        ledger.pass_row(
            "the pristine battery's compositor session comes up",
            f"headless sway on '{display}' + a screenshot-capable output",
        )

        # ── the first run ──────────────────────────────────────
        player, reader = _boot(binary, handover_user, runtime_dir, display, config_dir, True)
        if not reader.gate_on_seen.wait(GATE_ON_S):
            ledger.fail_row(
                "the first run opens the gate on an empty config home",
                f"the gate-on banner never arrived — the player's own output: {reader.snapshot()}",
            )
            return
        # The player's own canvas fact: the pad is judged against the
        # output THE PLAYER named, never against the battery's guess.
        live = _LIVE_CANVAS.search("".join(reader.text))
        if live is None:
            ledger.fail_row(
                "the first run names the live output",
                f"no 'scene live — WxH canvas' fact in the player's output: {reader.snapshot()}",
            )
            return
        canvas = (int(live.group(1)), int(live.group(2)))
        ledger.info("the live output the player named", f"{canvas[0]}x{canvas[1]}")
        if canvas == BASE_CANVAS:
            # A seat the base canvas fits exactly proves nothing about
            # the lane (the base rewrites by law); the battery refuses
            # to pass on a seat that cannot tell the two apart.
            ledger.fail_row(
                "the seat differs from the base canvas",
                f"the output is the base {BASE_CANVAS[0]}x{BASE_CANVAS[1]} itself — a pad here "
                "is byte-identical before and after the lane; run on another output",
            )
            return
        want = _spaced_pad(canvas)
        if _whole_bubbles_outside_lane(BASE_PAD, canvas) == 0:
            # The stray metric's own precondition (WINDOW_LANE): with no
            # base bubble standing outside the window lane, a misplaced
            # pad and the oQs-control window read the same — the battery
            # refuses to pass on a seat that cannot tell them apart.
            ledger.fail_row(
                "the seat leaves the base pad's place outside the window lane",
                f"on {canvas[0]}x{canvas[1]} every base bubble of the pad stands inside the central "
                f"{WINDOW_LANE[0]:.0%}-{WINDOW_LANE[1]:.0%} lane — a stray pad and the oQs-control "
                "window cannot be told apart here; run on a wider output",
            )
            return
        try:
            got = _read_pad(config_path)
            first = open(config_path, "rb").read()
            mtime = os.stat(config_path).st_mtime_ns
        except OSError as exc:
            ledger.fail_row(
                "the first run plants the pad on the LIVE output",
                f"the sealed file never landed at {config_path}: {exc} — the player's output: "
                f"{reader.snapshot()}",
            )
            return
        if got == want:
            ledger.pass_row(
                "the first run plants the pad on the LIVE output",
                f"the file reads {len(got)} bubbles at {sorted(got.items())} — the proportion law "
                f"for {canvas[0]}x{canvas[1]}, not the base's {sorted(BASE_PAD.items())}",
            )
        else:
            ledger.fail_row(
                "the first run plants the pad on the LIVE output",
                f"the file reads {sorted(got.items())}, the law names {sorted(want.items())}",
            )

        # The scene half: the repaint on the spaced layout.
        if not reader.landed_seen.wait(LANDING_S):
            ledger.fail_row(
                "the scene paints the spaced pad where the file says",
                f"the opening never landed within {LANDING_S:.0f} s — {reader.snapshot()}",
            )
        else:
            time.sleep(SETTLE_S)
            live_shot = os.path.join(shots, "pad.png")
            if not _grim(handover_user, runtime_dir, display, live_shot):
                ledger.fail_row(
                    "the scene paints the spaced pad where the file says", "grim never answered"
                )
            else:
                _, _, _, warm_rows = read_png(warm)
                _, _, _, live_rows = read_png(live_shot)
                ink = diff_region(warm_rows, live_rows, _box(want))
                stray = diff_region(warm_rows, live_rows, _stray_box(BASE_PAD, canvas))
                if ink > REGION_CHANGED_MIN and 0 <= stray <= REGION_QUIET_MAX:
                    ledger.pass_row(
                        "the scene paints the spaced pad where the file says",
                        f"{ink} px of ink in the pad's box, {stray} px at the base canvas's place "
                        f"left of the window lane {sorted(_stray_box(BASE_PAD, canvas))}",
                    )
                else:
                    ledger.fail_row(
                        "the scene paints the spaced pad where the file says",
                        f"{ink} px in the pad's box (want > {REGION_CHANGED_MIN}), "
                        f"{stray} px at the base canvas's place left of the window lane "
                        f"(want <= {REGION_QUIET_MAX})",
                    )

        if not _stop(ledger, binary, handover_user, player, reader,
                     "`off` stops the first-run player"):
            return

        # ── the second boot: the diff law and the pristine state ──
        player, reader = _boot(binary, handover_user, runtime_dir, display, config_dir, False)
        if not reader.gate_on_seen.wait(GATE_ON_S):
            ledger.fail_row(
                "the second boot rewrites nothing",
                f"the gate-on banner never arrived — the player's own output: {reader.snapshot()}",
            )
            return
        if not _stop(ledger, binary, handover_user, player, reader, "`off` stops the second boot"):
            return
        again = open(config_path, "rb").read()
        mtime_again = os.stat(config_path).st_mtime_ns
        if again == first and mtime_again == mtime:
            ledger.pass_row(
                "the second boot rewrites nothing",
                f"{len(again)} bytes and the modification time stand — the layout is the "
                "owner's from the first write on",
            )
        else:
            ledger.fail_row(
                "the second boot rewrites nothing",
                f"bytes {'stand' if again == first else 'CHANGED'}, "
                f"mtime {'stands' if mtime_again == mtime else 'MOVED'}",
            )
    finally:
        if player is not None and player.poll() is None:
            player.terminate()
            try:
                player.wait(timeout=5)
            except subprocess.TimeoutExpired:
                player.kill()
                player.wait(timeout=10)
        if sway.poll() is None:
            sway.send_signal(signal.SIGTERM)
            try:
                sway.wait(timeout=10)
            except subprocess.TimeoutExpired:
                sway.kill()
        sway_log.close()
        shutil.rmtree(workdir, ignore_errors=True)

    with Step(ledger, "the pristine battery leaves no residue"):
        rc, out = _run(binary, ["detach"])
        residue = os.path.isdir("/sys/fs/bpf/zenictra") and os.listdir("/sys/fs/bpf/zenictra")
        if rc == 0 and not residue:
            ledger.pass_row("detach after the pristine battery is clean", "pin directory gone")
        else:
            ledger.fail_row("detach after the pristine battery is clean", f"rc={rc} residue={residue}")


def main() -> int:
    parser = argparse.ArgumentParser(
        prog="pr_pristine",
        description="zenictra proof battery: the pristine pad follows the live output.",
    )
    parser.add_argument("--binary", default="target/release/zenictra")
    parser.add_argument("--user", default=os.environ.get("SUDO_USER", "runner"))
    args = parser.parse_args()
    binary = os.path.abspath(args.binary)
    if not os.access(binary, os.X_OK):
        print(f"pr_pristine: {binary} is not executable — build it first", file=sys.stderr)
        return 2
    ledger = Ledger("zenictra pristine-pad battery")
    ledger.strict_skips = True
    sway_conf = os.path.join(os.path.dirname(os.path.abspath(__file__)), "sway.conf")
    battery(ledger, binary, args.user, sway_conf)
    return ledger.finish()


if __name__ == "__main__":
    sys.exit(main())
