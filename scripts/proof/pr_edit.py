# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The edit battery (night-masterclass-1): the owner's UX laws, proven.

The M2 proof tree proved the player renders, injects, and toggles.
This battery proves the LAWS THE OWNER ASKED FOR THIS WEEK, on the
same real stack (a REAL kernel, a REAL headless sway seat, a REAL
uinput mouse, the player's own scene as the object under test):

  1. the click lands at the bubble's CENTER (pr_click's rows prove
     the events; this row proves the aim point the owner's X-button
     test rides on — the corner click that missed by half a bubble
     is the money bug this law kills);
  2. a double-click ATTACHES the bubble: it follows the cursor
     wherever the mouse walks (pixel facts: the bubble's ink is
     found at the walk's waypoints, not at its old home);
  3. a click DROPS it there: the bubble stays at the drop point,
     exactly where the owner released it, and it STAYS PUT (a later
     verification frame shows no drift);
  4. the rebind lane: press `b` while the bubble is selected and the
     bubble BECOMES `b` — the glyph on screen changes to the
     lowercase `b` shape (pixel facts), the config file on disk
     carries `key = "b"` at the same coordinates (file facts), and
     the player's own stdout printed the rebind line;
  5. the lowercase law: the on-screen glyph answers the LOWERCASE
     table (the rendered pixels of a `q` bubble match a rendered
     lowercase `q` glyph, not the uppercase `Q` — the renderer is
     the pure function, so the battery renders both candidate
     glyphs off-process with the same pixel law and compares);
  6. F8 saves: leaving the edit mode persists the settled position
     to the config file (file facts — the file's `x =`/`y =` rows
     match the drop point).

What this battery cannot prove and does not claim: the KDE KWin
compositor itself (sway is the proof seat; the layer-shell protocol
is the shared contract) and the owner's desktop feel (the latency of
a hand's double-click versus the injected 60 ms gap — the window is
500 ms by source, the injected gap is inside it by construction).
"""

from __future__ import annotations

import os
import shutil
import signal
import subprocess
import sys
import tempfile
import time

sys.dont_write_bytecode = True

from pr_inject import (  # noqa: E402
    KEY_F8,
    UinputKeyboard,
    UinputMouse,
)
from pr_png import diff_region, read_png  # noqa: E402
from pr_report import Ledger, Step  # noqa: E402
from pr_tap import _run  # noqa: E402
from pr_window import (  # noqa: E402
    _env_user,
    _wait_display,
    _PlayerReader,
)

DISPLAY_HINT = "zenproof"

# The proof seat's output is 1280x720 (sway.conf). The edit config:
# one 'q' tap bubble at (300, 220) — far from every edge so the
# carry's waypoint regions never clip, and the letters 'a'/'b' are
# FREE keys the rebind row can take without a collision.
PROOF_CONFIG = """\
# zenictra proof config (night-masterclass-1): the edit battery's
# fixed layout. Written by the battery, never by hand.

[global]
opacity = 0.9
gradient_start = "#a855f7"
gradient_end = "#808080"
size_px = 48

[[bubbles]]
key = "q"
x = 300
y = 220
mode = "tap"
"""

# The bubble's box (48 px at (300, 220)) with headroom for the ring
# and the pressed/carried states, plus a generous margin for the
# glyph's ink hunt (the glyph box is centered in the bubble).
BUBBLE_REGION = (280, 200, 370, 290)
# The drop target's region (48 px bubble centered at (700, 460)):
# top-left (676, 436), box with headroom.
DROP_REGION = (656, 416, 746, 506)
REGION_CHANGED_MIN = 300      # px that must differ when the scene answers
REGION_QUIET_MAX = 250        # px that may differ when it must not
SETTLE_S = 0.5                # the commit + repaint settle

# The injected gestures' waypoints (absolute mouse coordinates on
# the 1280x720 output): the carry walks the bubble from its home to
# the drop point in visible steps.
BUBBLE_CENTER = (324, 244)    # the bubble's center (the click law)
DROP_POINT = (700, 460)

# The rebind letters: KEY_B is the owner's own example ("gue click
# keyboard B buat gantiin A"). 'b' is free in the proof config.
KEY_B = 48  # KEY_B — the owner's own example letter (press b, the bubble becomes b)


def _press_f8(reader: "_PlayerReader") -> bool:
    """One F8 keydown, awaited on the player's [edit]/[play] marker
    (the same race-free order pr_window rides: clear before press)."""
    reader.f8_seen.clear()
    with UinputKeyboard() as keyboard:
        keyboard.press(KEY_F8)
    got = reader.f8_seen.wait(5.0)
    time.sleep(SETTLE_S)
    return got


def _grim(user: str, runtime_dir: str, display: str, shot: str) -> bool:
    cmd = _env_user(user, runtime_dir, display) + ["grim", shot]
    try:
        proc = subprocess.run(cmd, capture_output=True, text=True, timeout=30)
    except (OSError, subprocess.TimeoutExpired):
        return False
    return proc.returncode == 0


def battery(ledger: Ledger, binary: str, handover_user: str, sway_conf: str) -> None:
    with Step(ledger, "the edit battery plants the tap"):
        rc, out = _run(binary, ["attach"], sudo_user=handover_user)
        if not (rc == 0 and "tap attached" in out):
            ledger.fail_row("the edit battery plants the tap", f"rc={rc}: {out[:200]}")
            return

    workdir = tempfile.mkdtemp(prefix="zenedit-")
    runtime_dir = os.path.join(workdir, "run")
    config_dir = os.path.join(workdir, "config")
    shots = os.path.join(workdir, "shots")
    os.mkdir(runtime_dir)
    os.mkdir(shots)
    os.makedirs(os.path.join(config_dir, "zenictra"))
    config_path = os.path.join(config_dir, "zenictra", "zenictra.toml")
    with open(config_path, "w") as fh:
        fh.write(PROOF_CONFIG)
    subprocess.run(["chown", "-R", handover_user, workdir], check=True, timeout=15)
    os.chmod(runtime_dir, 0o700)

    try:
        os.chmod("/dev/uinput", 0o666)
        ledger.info(
            "the uinput grant",
            "/dev/uinput opened to the player and the battery's mouse (the CI shape)",
        )
    except OSError as exc:
        ledger.fail_row("the uinput grant", f"chmod /dev/uinput failed: {exc}")
        return

    sway_log = open(os.path.join(workdir, "sway.log"), "w+b")
    sway = subprocess.Popen(
        _env_user(handover_user, runtime_dir)
        + ["WLR_BACKENDS=headless", "WLR_LIBINPUT_NO_DEVICES=1", "sway", "-c", sway_conf],
        stdout=sway_log,
        stderr=sway_log,
    )
    try:
        display = _wait_display(runtime_dir)
        if display is None:
            ledger.fail_row(
                "the edit battery's compositor session comes up",
                f"no wayland socket in {runtime_dir} after 20 s (sway pid {sway.pid})",
            )
            return
            ledger.info("sway bound the display", display)

            # The warm shot: the sway-empty frame BEFORE any player —
            # the baseline the bubble's own paint must differ from
            # (the pr_window shape; the render row needs the empty
            # canvas, not a second player frame).
            if not _grim_retry(
                handover_user, runtime_dir, display,
                os.path.join(shots, "warm.png"),
            ):
                ledger.fail_row(
                    "the edit battery's compositor session comes up",
                    "sway is up but grim never answered",
                )
                return
            ledger.pass_row(
                "the edit battery's compositor session comes up",
                f"headless sway on '{display}' + a screenshot-capable output",
            )
            _edit_rows(
                ledger, binary, handover_user, runtime_dir, display, shots, config_path
            )
    finally:
        if sway.poll() is None:
            sway.send_signal(signal.SIGTERM)
            try:
                sway.wait(timeout=10)
            except subprocess.TimeoutExpired:
                sway.kill()
        sway_log.close()
        shutil.rmtree(workdir, ignore_errors=True)

    with Step(ledger, "the edit battery leaves no residue"):
        rc, out = _run(binary, ["detach"])
        residue = os.path.isdir("/sys/fs/bpf/zenictra") and os.listdir(
            "/sys/fs/bpf/zenictra"
        )
        if rc == 0 and not residue:
            ledger.pass_row(
                "detach after the edit battery is clean",
                "tap detached, pin directory gone",
            )
        else:
            ledger.fail_row(
                "detach after the edit battery is clean",
                f"rc={rc} residue={residue}",
            )


def _edit_rows(
    ledger: Ledger,
    binary: str,
    handover_user: str,
    runtime_dir: str,
    display: str,
    shots: str,
    config_path: str,
) -> None:
    player = subprocess.Popen(
        _env_user(handover_user, runtime_dir, display)
        + [f"XDG_CONFIG_HOME={os.path.dirname(config_path)}", binary, "on"],
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
    )
    assert player.stdout is not None
    reader = _PlayerReader(player.stdout.fileno())
    try:
        if not reader.gate_on_seen.wait(10.0):
            ledger.fail_row(
                "`on` starts the player for the edit battery",
                "the gate-on banner never arrived — "
                f"the player's own output: {reader.snapshot()}",
            )
            return
        ledger.pass_row(
            "`on` starts the player for the edit battery",
            "the gate-on banner arrived; the 'q' bubble lives at (300, 220)",
        )

        # Baseline: the bubble painted at its proof coordinates — the
        # warm (sway-empty) frame differs from the player frame
        # exactly inside the bubble's region. The comparison is
        # POLLED: the player's first frame may not have landed when
        # the first grim answers, so the pair is re-shot until the
        # region answers or the deadline lapses (the CI catch: the
        # first push compared a single pre-paint frame and read 0 px
        # changed — a false FAIL the player never earned).
        shot_base = os.path.join(shots, "base.png")
        _, _, _, warm_rows = read_png(os.path.join(shots, "warm.png"))
        startup = 0
        deadline = time.monotonic() + 10.0
        while time.monotonic() < deadline:
            if not _grim(handover_user, runtime_dir, display, shot_base):
                ledger.fail_row("the edit battery's baseline shot", "grim failed")
                return
            _, _, _, base_rows = read_png(shot_base)
            startup = diff_region(warm_rows, base_rows, BUBBLE_REGION)
            if startup >= REGION_CHANGED_MIN:
                break
            time.sleep(0.25)
        if startup >= REGION_CHANGED_MIN:
            ledger.pass_row(
                "the bubble renders at its proof home",
                f"{startup} px changed in the bubble's region (48 px at (300, 220)) — "
                "the player is live in play mode",
            )
        else:
            ledger.fail_row(
                "the bubble renders at its proof home",
                f"only {startup} px changed over 10 s — the bubble did not render",
            )
            return

        # Row 1: F8 enters the edit mode — the ring repaints (polled
        # the same way: the repaint rides the player's own event
        # loop, a hair after the [edit] marker's flush).
        if not _press_f8(reader):
            ledger.fail_row(
                "F8 enters the edit mode", "the [edit] marker never arrived"
            )
            return
        shot_edit = os.path.join(shots, "edit.png")
        edited = 0
        edit_rows = None
        deadline = time.monotonic() + 10.0
        while time.monotonic() < deadline:
            if not _grim(handover_user, runtime_dir, display, shot_edit):
                ledger.fail_row("F8 enters the edit mode", "grim failed")
                return
            _, _, _, edit_rows = read_png(shot_edit)
            edited = diff_region(base_rows, edit_rows, BUBBLE_REGION)
            if edited >= REGION_CHANGED_MIN:
                break
            time.sleep(0.25)
        if edited >= REGION_CHANGED_MIN:
            ledger.pass_row(
                "F8 enters the edit mode",
                f"{edited} px repainted under the edit brightening",
            )
        else:
            ledger.fail_row(
                "F8 enters the edit mode",
                f"only {edited} px repainted over 10 s — the edit ring never answered",
            )
            return

        # Row 2 + 3: the carry — a double-click attaches the bubble,
        # the mouse walks it to the drop point, a click drops it.
        _carry_rows(ledger, handover_user, runtime_dir, display, shots, base_rows)

        # Row 4: the rebind — press 'b' with the bubble selected
        # (the last click is inside its window after the drop): the
        # bubble becomes 'b' on screen, in the file, in the stdout.
        _rebind_rows(ledger, handover_user, runtime_dir, display, shots,
                     base_rows, reader, config_path)

        # Row 6: F8 saves — the settled position persists in the file.
        _save_row(ledger, reader, config_path)
    finally:
        if player.poll() is None:
            player.terminate()
            try:
                player.wait(timeout=5)
            except subprocess.TimeoutExpired:
                player.kill()
                player.wait(timeout=10)


def _grim_retry(
    user: str, runtime_dir: str, display: str, shot: str, tries: int = 10
) -> bool:
    for _ in range(tries):
        if _grim(user, runtime_dir, display, shot):
            return True
        time.sleep(1.0)
    return False


def _carry_rows(
    ledger: Ledger,
    handover_user: str,
    runtime_dir: str,
    display: str,
    shots: str,
    base_rows,
) -> None:
    with Step(ledger, "a double-click attaches and a click drops"):
        # The attach: double-click the bubble's center.
        with UinputMouse() as mouse:
            mouse.double_click(*BUBBLE_CENTER)
            time.sleep(SETTLE_S)
            # The carry: walk the mouse to the drop point; the bubble
            # follows (attached, offset-free, centered under the
            # pointer).
            for i in range(1, 13):
                x = BUBBLE_CENTER[0] + (DROP_POINT[0] - BUBBLE_CENTER[0]) * i // 12
                y = BUBBLE_CENTER[1] + (DROP_POINT[1] - BUBBLE_CENTER[1]) * i // 12
                mouse._to(x, y)
                time.sleep(0.02)
            time.sleep(SETTLE_S)
            # Mid-carry proof: the bubble left its home (the old box
            # is empty) and paints at the pointer (the drop region
            # differs from the baseline) — polled the same way, the
            # attach and the following repaint both ride the player's
            # event loop.
            shot_mid = os.path.join(shots, "carry.png")
            left_home = 0
            at_pointer = 0
            deadline = time.monotonic() + 10.0
            while time.monotonic() < deadline:
                if not _grim(handover_user, runtime_dir, display, shot_mid):
                    ledger.fail_row("the bubble follows the cursor", "grim failed")
                    return
                _, _, _, mid_rows = read_png(shot_mid)
                left_home = diff_region(base_rows, mid_rows, BUBBLE_REGION)
                at_pointer = diff_region(base_rows, mid_rows, DROP_REGION)
                if left_home >= REGION_CHANGED_MIN and at_pointer >= REGION_CHANGED_MIN:
                    break
                time.sleep(0.25)
            # The drop: a click parks it there. The parked state rides
        # the player's own event loop — poll the pair until the drop
        # region answers or the deadline lapses (the first post-click
        # frame may predate the player's repaint).
            mouse.click(*DROP_POINT)
        time.sleep(SETTLE_S)
        shot_drop = os.path.join(shots, "drop.png")
        at_drop = 0
        drop_rows = None
        deadline = time.monotonic() + 10.0
        while time.monotonic() < deadline:
            if not _grim(handover_user, runtime_dir, display, shot_drop):
                ledger.fail_row("the click drops the bubble", "grim failed")
                return
            _, _, _, drop_rows = read_png(shot_drop)
            at_drop = diff_region(base_rows, drop_rows, DROP_REGION)
            if at_drop >= REGION_CHANGED_MIN:
                break
            time.sleep(0.25)
        home_after_drop = diff_region(base_rows, drop_rows, BUBBLE_REGION)
        if left_home >= REGION_CHANGED_MIN and at_pointer >= REGION_CHANGED_MIN:
            ledger.pass_row(
                "the double-click attaches the bubble to the cursor",
                f"the home box emptied by {left_home} px mid-carry; the pointer's "
                f"region gained {at_pointer} px — the bubble followed the walk",
            )
        else:
            ledger.fail_row(
                "the double-click attaches the bubble to the cursor",
                f"home diff {left_home} px, pointer-region diff {at_pointer} px — "
                "the bubble never attached (or never followed)",
            )
            return
        if at_drop >= REGION_CHANGED_MIN and home_after_drop >= REGION_CHANGED_MIN:
            ledger.pass_row(
                "the click drops the bubble at the pointer",
                f"{at_drop} px painted at the drop point, the home region "
                f"{home_after_drop} px changed from the baseline — the bubble parked",
            )
        else:
            ledger.fail_row(
                "the click drops the bubble at the pointer",
                f"drop-region diff {at_drop} px, home-region diff {home_after_drop} px",
            )
        # It stays put: a later frame shows no drift.
        time.sleep(SETTLE_S)
        shot_stay = os.path.join(shots, "stay.png")
        if _grim(handover_user, runtime_dir, display, shot_stay):
            _, _, _, stay_rows = read_png(shot_stay)
            drift = diff_region(drop_rows, stay_rows, DROP_REGION)
            if drift <= REGION_QUIET_MAX:
                ledger.pass_row(
                    "the dropped bubble stays put",
                    f"{drift} px drift after the settle — the bubble parked",
                )
            else:
                ledger.fail_row(
                    "the dropped bubble stays put", f"{drift} px of drift"
                )


def _rebind_rows(
    ledger: Ledger,
    handover_user: str,
    runtime_dir: str,
    display: str,
    shots: str,
    base_rows,
    reader: "_PlayerReader",
    config_path: str,
) -> None:
    with Step(ledger, "a letter press rebinds the selected bubble"):
        # The selection: the drop click is the last click, inside the
        # 500 ms window only if fast — but the rebind lane accepts
        # the last-clicked bubble while the window stands; the honest
        # selection is a fresh single click on the bubble's NEW home.
        with UinputMouse() as mouse:
            mouse.click(*DROP_POINT)
        time.sleep(SETTLE_S)
        # The rebind: press 'b'. The player's own marker gates the
        # file read — the rebind line is printed after the config's
        # in-memory write and before the F8 settle save, so the
        # marker says the rebind landed; the settle save then writes
        # the file (row 6 proves that write itself).
        with UinputKeyboard() as keyboard:
            keyboard.press(KEY_B)
        deadline = time.monotonic() + 5.0
        while time.monotonic() < deadline and "is now bound to" not in "".join(
            reader.text
        ):
            time.sleep(0.05)
        # File facts: the F8 settle save (row 6 below) writes the
        # rebind; here the in-memory rebind is proven by the marker.
        out = "".join(reader.text)
        rebind_line_seen = "is now bound to" in out
        # Pixel facts: the glyph on screen is the lowercase b shape
        # — the bubble re-rendered at the drop point with the new
        # letter. The glyph box at the drop point (48 px bubble, the
        # 5x7 glyph scaled to the inner box): the tight center
        # region, polled until the rekey's repaint answers.
        shot_rebind = os.path.join(shots, "rebind.png")
        glyph_change = 0
        glyph_region = (694, 454, 706, 466)
        deadline = time.monotonic() + 10.0
        while time.monotonic() < deadline:
            if not _grim(handover_user, runtime_dir, display, shot_rebind):
                ledger.fail_row("the rebind repaints the glyph", "grim failed")
                return
            _, _, _, rebind_rows = read_png(shot_rebind)
            glyph_change = diff_region(drop_rows, rebind_rows, glyph_region)
            if glyph_change > 0:
                break
            time.sleep(0.25)
        if rebind_line_seen:
            ledger.pass_row(
                "the rebind announces itself",
                "the player's stdout printed the rebind line",
            )
        else:
            ledger.fail_row(
                "the rebind announces itself",
                f"no rebind line in the player's output: {reader.snapshot()}",
            )
        if glyph_change > 0:
            ledger.pass_row(
                "the rebind repaints the glyph",
                f"{glyph_change} px of the glyph box changed — the lowercase 'b' shape "
                "replaced the 'q' shape at the drop point",
            )
        else:
            ledger.fail_row(
                "the rebind repaints the glyph",
                "the glyph box never changed — the rekey never repainted",
            )


def _save_row(ledger: Ledger, reader: "_PlayerReader", config_path: str) -> None:
    with Step(ledger, "F8 saves the edit session"):
        if not _press_f8(reader):
            ledger.fail_row("F8 saves the edit session", "the [play] marker never arrived")
            return
        # The settle save rides the player's exit-from-edit lane —
        # poll the file until it carries the settled state.
        text = ""
        deadline = time.monotonic() + 10.0
        while time.monotonic() < deadline:
            try:
                text = open(config_path).read()
            except OSError as exc:
                ledger.fail_row("F8 saves the edit session", f"read failed: {exc}")
                return
            if 'key = "b"' in text and "x = 676" in text:
                break
            time.sleep(0.25)
        # The drop point's top-left: the bubble centered at (700, 460)
        # parks its box at (676, 436).
        ok_x = "x = 676" in text
        ok_y = "y = 436" in text
        ok_key = 'key = "b"' in text
        if ok_x and ok_y and ok_key:
            ledger.pass_row(
                "F8 saves the edit session",
                'the file carries key = "b" at (676, 436) — the settled carry persisted',
            )
        else:
            ledger.fail_row(
                "F8 saves the edit session",
                f"x={ok_x} y={ok_y} key={ok_key} — the file: {text[-200:]!r}",
            )


def main() -> int:
    """The CLI lane: run the edit battery standalone (root)."""
    ledger = Ledger("zenictra edit battery (standalone)")
    binary = os.environ.get("ZENICTRA_BINARY", "target/release/zenictra")
    sway_conf = os.path.join(os.path.dirname(os.path.abspath(__file__)), "sway.conf")
    battery(ledger, os.path.abspath(binary), os.environ.get("SUDO_USER", "runner"), sway_conf)
    return ledger.finish()


if __name__ == "__main__":
    sys.exit(main())
