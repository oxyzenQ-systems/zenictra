# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The edit battery (night-masterclass-2): the owner's UX laws, proven.

The M2 proof tree proved the player renders, injects, and toggles.
This battery proves THE EDIT LAWS on the same real stack (a REAL
kernel, a REAL headless sway seat, a REAL uinput mouse, the player's
own scene as the object under test). Every row below is DECLARED to
the ledger (`ledger.require`): a row the battery never reaches is a
FAIL at the verdict, never a silent skip (night-masterclass-1's edit
battery shipped with its whole row block indented past a `return` —
the CI run went green on two residue rows while no edit law ran).

  1. a PRESS selects the bubble — its ring turns amber (pixel fact:
     the ring pixel changes between the edit frame and the frame
     after one click);
  2. the ATTACH never moves the bubble — a press on the selected
     bubble at an off-center point holds it there: the rim box (the
     circle's left edge) is pixel-identical before and after the press
     (the grab offset
     law; night-masterclass-1 re-centered the bubble under the
     pointer and every grab jumped);
  3. the bubble FOLLOWS THE HELD POINTER — the drag walks the mouse
     with the button down (the Wayland implicit grab: every
     compositor delivers these motions) and the bubble leaves its
     home and paints at the pointer;
  4. the RELEASE after the move DROPS it — it parks where the
     pointer lifted it, minus the grab offset, and it STAYS PUT;
  5. the rebind lane HAS NO CLOCK — 1.5 s after the drop (three
     times the retired 500 ms window) a letter press rebinds the
     bubble: the player's stdout prints the rebind line and the
     glyph on screen changes (pixel facts);
  6. a SECOND DRAG, grabbed off-center, parks the bubble at
     `release - offset`, and F8 SAVES that exact place to the config
     file (file facts: x and y equal the release point minus the
     grab offset);
  7. the double-click lane (the owner's first gesture) still works
     where the compositor delivers ungrabbed motion: a double-click
     attaches, the bubble follows the free cursor, a click parks it,
     and the second F8 save persists that place.

What this battery cannot prove and does not claim: the KDE KWin
compositor itself (sway is the proof seat; the layer-shell protocol
is the shared contract — the HELD drag of rows 3-4 is the lane the
protocol guarantees on every compositor, the free-cursor lane of
row 7 is the compositor's choice) and the owner's desktop feel.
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
# carry's waypoint regions never clip, and the letter 'b' is a FREE
# key the rebind row can take without a collision.
PROOF_CONFIG = """\
# zenictra proof config (night-masterclass-2): the edit battery's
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

# The bubble's box (48 px at (300, 220)) with headroom for the ring.
BUBBLE_REGION = (280, 200, 370, 290)
# The first drag's target region: the bubble parked at (691, 451)
# (the release point (700, 460) minus the grab offset (9, 9)).
DROP_REGION = (656, 416, 746, 506)
# The second drag's target region: the bubble parked at (882, 282)
# (the release point (900, 300) minus the grab offset (18, 18)).
DRAG2_REGION = (862, 262, 952, 352)
# The double-click lane's target region: the bubble parked at
# (476, 572) (the click (500, 600) minus the center offset (24, 24)).
DROP2_REGION = (456, 552, 546, 642)
REGION_CHANGED_MIN = 300      # px that must differ when the scene answers
REGION_QUIET_MAX = 250        # px that may differ when it must not
SETTLE_S = 0.5                # the commit + repaint settle
# A fresh uinput mouse reaches the seat only after udev and libinput
# have taken it in, and the player binds its wl_pointer when the seat
# re-announces the pointer capability. A click written before that
# lands in a device nobody is reading yet (the first CI run of this
# battery lost exactly that click). The battery waits for sway's own
# answer, then gives the client's bind its round trip.
SEAT_READY_S = 10.0           # the wait for the seat to advertise a pointer
POINTER_BIND_S = 0.5          # the client's bind after the advertise

# The injected gestures' waypoints (absolute mouse coordinates on
# the 1280x720 output).
BUBBLE_CENTER = (324, 244)    # the bubble's center
# The ring pixel the selection rows read: one pixel inside the
# circle's edge on the horizontal midline (the ring is 4 px wide,
# the edge at 24 px from the center).
RING_PIXEL = (301, 243, 304, 246)
# The rim box at the bubble's home: the left edge of the circle
# (ring and fill) on the horizontal midline, frame columns 0-5. The
# ink of the glyph would tell the same story, but the glyph sits
# under the seat's cursor image once the pointer is on the bubble —
# the rim box stays clear of the cursor at both pointer stations of
# the attach row. A one-pixel move of the bubble shifts the rim.
RIM_HOME = (300, 236, 306, 252)
# The grab point of the first drag: inside the bubble, 9 px off its
# top-left corner — NOT the center. A re-centering attach would move
# the bubble by 15 px here; the grab offset keeps it still.
GRAB_POINT = (309, 229)
DROP_POINT = (700, 460)
# After the first drop the bubble sits at (691, 451): its ring pixel
# and glyph box in that frame.
RING_AFTER_DROP = (692, 474, 695, 477)
GLYPH_AFTER_DROP = (704, 459, 725, 490)
# The second drag: grab 18 px off the top-left of (691, 451), lift
# at (900, 300) — the bubble parks at (882, 282).
GRAB2_POINT = (709, 469)
DRAG2_POINT = (900, 300)
# The double-click lane: the bubble at (882, 282) has its center at
# (906, 306); the walk ends at (500, 600) and the parking click
# leaves the bubble at (476, 572).
CENTER2 = (906, 306)
DROP2_POINT = (500, 600)
# The ring pixel once the bubble parks at (476, 572): the parking
# click's own fact (white while carried, amber once parked).
PARK_RING = (477, 595, 480, 598)

# The rebind letter: KEY_B is the owner's own example ("gue click
# keyboard B buat gantiin A"). 'b' is free in the proof config.
KEY_B = 48  # KEY_B — the owner's own example letter (press b, the bubble becomes b)
# The retired double-click window was 500 ms; the rebind row waits
# three times that before the letter press.
NO_CLOCK_WAIT_S = 1.5

# Every row this battery must conclude — declared to the ledger so a
# row the battery never reaches fails the verdict (see the module
# docstring).
ROWS = (
    "the edit battery's compositor session comes up",
    "`on` starts the player for the edit battery",
    "the bubble renders at its proof home",
    "F8 enters the edit mode",
    "a press selects the bubble",
    "the attach never moves the bubble",
    "the bubble follows the held pointer",
    "the release drops the bubble at the pointer",
    "the dropped bubble stays put",
    "the rebind announces itself",
    "the rebind repaints the glyph",
    "the second drag keeps its grab offset",
    "F8 saves the edit session",
    "F8 re-enters the edit mode",
    "the double-click attaches the bubble to the cursor",
    "the click parks the bubble at the pointer",
    "the second save persists the parked place",
)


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


def _shot(user: str, runtime_dir: str, display: str, path: str):
    """One screenshot's rows, or None when grim failed (the caller's
    row then fails, or the ledger's audit fails it as never run)."""
    if not _grim(user, runtime_dir, display, path):
        return None
    return read_png(path)[3]


def _poll_change(
    user: str,
    runtime_dir: str,
    display: str,
    path: str,
    before,
    region: tuple[int, int, int, int],
    floor: int = REGION_CHANGED_MIN,
    deadline_s: float = 10.0,
):
    """Re-shot until `region` differs from `before` by `floor`, or
    the deadline lapses. Returns (rows, changed); rows is None when
    grim failed."""
    rows = None
    changed = 0
    deadline = time.monotonic() + deadline_s
    while time.monotonic() < deadline:
        rows = _shot(user, runtime_dir, display, path)
        if rows is None:
            return None, -1
        changed = diff_region(before, rows, region)
        if changed >= floor:
            break
        time.sleep(0.25)
    return rows, changed


def _seat_advertises_pointer(user: str, runtime_dir: str) -> bool:
    """sway's own word over its IPC socket: does the seat hold a
    pointer yet? False when swaymsg never answered (the caller keeps
    polling, and the deadline names it)."""
    try:
        sockets = [
            name
            for name in os.listdir(runtime_dir)
            if name.startswith("sway-ipc.") and name.endswith(".sock")
        ]
    except OSError:
        return False
    if not sockets:
        return False
    cmd = [
        "sudo", "-u", user, "--",
        "env", f"XDG_RUNTIME_DIR={runtime_dir}",
        "swaymsg", "-s", os.path.join(runtime_dir, sockets[0]), "-r", "-t", "get_seats",
    ]
    try:
        proc = subprocess.run(cmd, capture_output=True, text=True, timeout=15)
    except (OSError, subprocess.TimeoutExpired):
        return False
    return proc.returncode == 0 and "pointer" in proc.stdout


def _mouse_ready(user: str, runtime_dir: str) -> bool:
    """True once the compositor's seat owns the battery's mouse."""
    deadline = time.monotonic() + SEAT_READY_S
    while time.monotonic() < deadline:
        if _seat_advertises_pointer(user, runtime_dir):
            time.sleep(POINTER_BIND_S)
            return True
        time.sleep(0.1)
    return False


def battery(ledger: Ledger, binary: str, handover_user: str, sway_conf: str) -> None:
    ledger.require(*ROWS)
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

        # The warm shot: the sway-empty frame BEFORE any player —
        # the baseline the bubble's own paint must differ from.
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
        + [f"XDG_CONFIG_HOME={os.path.dirname(os.path.dirname(config_path))}", binary, "on"],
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

        # The baseline: the bubble painted at its proof coordinates,
        # POLLED (the player's first frame may land after the first
        # grim answer).
        warm_rows = read_png(os.path.join(shots, "warm.png"))[3]
        base_rows, startup = _poll_change(
            handover_user, runtime_dir, display,
            os.path.join(shots, "base.png"), warm_rows, BUBBLE_REGION,
        )
        if base_rows is None or startup < REGION_CHANGED_MIN:
            ledger.fail_row(
                "the bubble renders at its proof home",
                f"only {startup} px changed over 10 s — the bubble did not render",
            )
            return
        ledger.pass_row(
            "the bubble renders at its proof home",
            f"{startup} px changed in the bubble's region (48 px at (300, 220)) — "
            "the player is live in play mode",
        )

        # F8 enters the edit mode — the ring repaints.
        if not _press_f8(reader):
            ledger.fail_row("F8 enters the edit mode", "the [edit] marker never arrived")
            return
        edit_rows, edited = _poll_change(
            handover_user, runtime_dir, display,
            os.path.join(shots, "edit.png"), base_rows, BUBBLE_REGION,
        )
        if edit_rows is None or edited < REGION_CHANGED_MIN:
            ledger.fail_row(
                "F8 enters the edit mode",
                f"only {edited} px repainted over 10 s — the edit ring never answered",
            )
            return
        ledger.pass_row(
            "F8 enters the edit mode",
            f"{edited} px repainted under the edit brightening",
        )

        shot = os.path.join(shots, "lane.png")

        def poll(region, before, floor=REGION_CHANGED_MIN, deadline_s=10.0):
            return _poll_change(
                handover_user, runtime_dir, display, shot, before, region,
                floor=floor, deadline_s=deadline_s,
            )

        def snap():
            return _shot(handover_user, runtime_dir, display, shot)

        # Row: a press selects — one click at the center, the ring
        # turns amber.
        seat_note = "the seat advertised the pointer"
        with UinputMouse() as mouse:
            if not _mouse_ready(handover_user, runtime_dir):
                ledger.fail_row(
                    "a press selects the bubble",
                    f"the seat never advertised a pointer within {SEAT_READY_S:.0f} s — "
                    "the mouse never reached the compositor",
                )
                return
            mouse.rest(*BUBBLE_CENTER)
            mouse.click(*BUBBLE_CENTER)
        sel_rows, ring = poll(RING_PIXEL, edit_rows, floor=1, deadline_s=5.0)
        bubble_change = -1
        if sel_rows is not None:
            bubble_change = diff_region(edit_rows, sel_rows, BUBBLE_REGION)
        if sel_rows is None or ring < 1:
            ledger.fail_row(
                "a press selects the bubble",
                f"the ring pixel changed by {ring} px and the bubble's whole box by "
                f"{bubble_change} px ({seat_note}) — the press did not select",
            )
            return
        ledger.pass_row(
            "a press selects the bubble",
            f"{ring} px of the ring pixel changed — the amber selection ring "
            f"({seat_note})",
        )

        # Rows: the held drag, ONE mouse device for the whole gesture
        # (press, walk, release — the button is lifted explicitly,
        # never by tearing the device down). The press on the
        # SELECTED bubble at an off-center point attaches it; the
        # glyph must not move.
        with UinputMouse() as mouse:
            if not _mouse_ready(handover_user, runtime_dir):
                ledger.fail_row(
                    "the attach never moves the bubble",
                    "the seat lost its pointer — the second mouse never reached the compositor",
                )
                return
            mouse.rest(*GRAB_POINT)
            mouse.hold(*GRAB_POINT)
            time.sleep(SETTLE_S)
            attach_rows = snap()
            if attach_rows is None:
                return
            rim_shift = diff_region(sel_rows, attach_rows, RIM_HOME)
            ring_white = diff_region(sel_rows, attach_rows, RING_PIXEL)
            if rim_shift == 0 and ring_white >= 1:
                ledger.pass_row(
                    "the attach never moves the bubble",
                    f"0 px of the rim box moved at the attach (grab offset kept); "
                    f"{ring_white} px of the ring turned white — carried",
                )
            else:
                ledger.fail_row(
                    "the attach never moves the bubble",
                    f"{rim_shift} px of the rim box moved at the attach "
                    f"(ring change {ring_white} px) — the bubble jumped",
                )
                return

            # The walk, button down: the bubble follows.
            _walk(mouse, GRAB_POINT, DROP_POINT)
            time.sleep(SETTLE_S)
            mid_rows, at_pointer = poll(DROP_REGION, warm_rows)
            left_home = -1
            if mid_rows is not None:
                left_home = diff_region(warm_rows, mid_rows, BUBBLE_REGION)
            if mid_rows is None or at_pointer < REGION_CHANGED_MIN or left_home > REGION_QUIET_MAX:
                ledger.fail_row(
                    "the bubble follows the held pointer",
                    f"pointer-region diff {at_pointer} px, home-region diff {left_home} px — "
                    "the bubble never followed the held pointer",
                )
                return
            ledger.pass_row(
                "the bubble follows the held pointer",
                f"the home box is back to the empty canvas ({left_home} px from it); the "
                f"pointer's region gained {at_pointer} px — the bubble followed the walk",
            )

            # The release after the move: the drop. The bubble stays
            # painted there (the pixels cannot tell carried from
            # parked), so the drop's own fact is the ring: white while
            # carried, amber once parked and selected.
            mouse.lift()
            time.sleep(SETTLE_S)
            drop_rows, ring_back = poll(RING_AFTER_DROP, mid_rows, floor=1, deadline_s=5.0)
            at_drop = -1
            if drop_rows is not None:
                at_drop = diff_region(warm_rows, drop_rows, DROP_REGION)
            if drop_rows is None or ring_back < 1 or at_drop < REGION_CHANGED_MIN:
                ledger.fail_row(
                    "the release drops the bubble at the pointer",
                    f"the ring changed by {ring_back} px after the release, "
                    f"drop-region diff {at_drop} px — the carry never dropped",
                )
                return
            ledger.pass_row(
                "the release drops the bubble at the pointer",
                f"{ring_back} px of the ring left the carry white for the selection amber; "
                f"{at_drop} px painted at the drop region — the bubble parked",
            )
            time.sleep(SETTLE_S)
            stay_rows = snap()
            drift = -1
            if stay_rows is not None:
                drift = diff_region(drop_rows, stay_rows, DROP_REGION)
            if drift > REGION_QUIET_MAX:
                ledger.fail_row("the dropped bubble stays put", f"{drift} px of drift")
                return
            ledger.pass_row(
                "the dropped bubble stays put",
                f"{drift} px drift after the settle — the bubble parked",
            )

        # Row: the rebind has no clock — long after the drop, with no
        # fresh click, the letter press rebinds the bubble.
        time.sleep(NO_CLOCK_WAIT_S)
        with UinputKeyboard() as keyboard:
            keyboard.press(KEY_B)
        deadline = time.monotonic() + 5.0
        while time.monotonic() < deadline and "is now bound to" not in "".join(
            reader.text
        ):
            time.sleep(0.05)
        if "is now bound to" in "".join(reader.text):
            ledger.pass_row(
                "the rebind announces itself",
                f"the player's stdout printed the rebind line {NO_CLOCK_WAIT_S:.1f} s "
                "after the drop, with no fresh click",
            )
        else:
            ledger.fail_row(
                "the rebind announces itself",
                f"no rebind line in the player's output: {reader.snapshot()}",
            )
        rebind_rows, glyph_change = poll(GLYPH_AFTER_DROP, stay_rows, floor=1, deadline_s=5.0)
        if rebind_rows is None or glyph_change < 1:
            ledger.fail_row(
                "the rebind repaints the glyph",
                "the glyph box never changed — the rekey never repainted",
            )
            return
        ledger.pass_row(
            "the rebind repaints the glyph",
            f"{glyph_change} px of the glyph box changed — the lowercase 'b' shape "
            "replaced the 'q' shape at the drop point",
        )

        # Row: the second drag, grabbed 18 px off the corner. The
        # press attaches (the bubble is still selected), the walk
        # moves it, the release parks it at release minus offset.
        with UinputMouse() as mouse:
            if not _mouse_ready(handover_user, runtime_dir):
                ledger.fail_row(
                    "the second drag keeps its grab offset",
                    "the seat lost its pointer — the third mouse never reached the compositor",
                )
                return
            mouse.rest(*GRAB2_POINT)
            mouse.drag(GRAB2_POINT, DRAG2_POINT)
        drag_rows, at_drag = poll(DRAG2_REGION, warm_rows)
        left_drop = -1
        if drag_rows is not None:
            left_drop = diff_region(warm_rows, drag_rows, DROP_REGION)
        if drag_rows is None or at_drag < REGION_CHANGED_MIN or left_drop > REGION_QUIET_MAX:
            ledger.fail_row(
                "the second drag keeps its grab offset",
                f"target-region diff {at_drag} px, old-region diff {left_drop} px — "
                "the second drag never moved the bubble",
            )
            return
        ledger.pass_row(
            "the second drag keeps its grab offset",
            f"the bubble paints at the second target ({at_drag} px) and left its "
            f"old box ({left_drop} px from the empty canvas)",
        )

        # Row: F8 saves — the file carries the parked place.
        _save_row(
            ledger, reader, config_path, "F8 saves the edit session",
            'key = "b"', 882, 282,
            "the release (900, 300) minus the grab offset (18, 18)",
        )

        # Row: F8 re-enters the edit mode for the double-click lane.
        if not _press_f8(reader):
            ledger.fail_row("F8 re-enters the edit mode", "the [edit] marker never arrived")
            return
        ledger.pass_row("F8 re-enters the edit mode", "the [edit] marker arrived")

        # Row: the double-click lane — nothing is selected after the
        # settle; the double-click selects then attaches, the free
        # cursor (no button) walks the bubble, a click parks it.
        with UinputMouse() as mouse:
            if not _mouse_ready(handover_user, runtime_dir):
                ledger.fail_row(
                    "the double-click attaches the bubble to the cursor",
                    "the seat lost its pointer — the fourth mouse never reached the compositor",
                )
                return
            mouse.rest(*CENTER2)
            mouse.double_click(*CENTER2)
            time.sleep(SETTLE_S)
            _walk(mouse, CENTER2, DROP2_POINT)
            time.sleep(SETTLE_S)
            free_rows, at_free = poll(DROP2_REGION, warm_rows)
            left_second = -1
            if free_rows is not None:
                left_second = diff_region(warm_rows, free_rows, DRAG2_REGION)
            if free_rows is None or at_free < REGION_CHANGED_MIN or left_second > REGION_QUIET_MAX:
                ledger.fail_row(
                    "the double-click attaches the bubble to the cursor",
                    f"walk-target diff {at_free} px, old-box diff {left_second} px — "
                    "the bubble never followed the free cursor",
                )
                return
            ledger.pass_row(
                "the double-click attaches the bubble to the cursor",
                f"the bubble paints at the walk's end ({at_free} px) and left its old box "
                f"({left_second} px from the empty canvas) — it followed the free cursor",
            )
            mouse.click(*DROP2_POINT)
            time.sleep(SETTLE_S)
            parked_rows, ring_parked = poll(PARK_RING, free_rows, floor=1, deadline_s=5.0)
            parked = -1
            if parked_rows is not None:
                parked = diff_region(warm_rows, parked_rows, DROP2_REGION)
            if parked_rows is None or ring_parked < 1 or parked < REGION_CHANGED_MIN:
                ledger.fail_row(
                    "the click parks the bubble at the pointer",
                    f"the ring changed by {ring_parked} px after the click, "
                    f"park-region diff {parked} px — the bubble never parked",
                )
                return
            ledger.pass_row(
                "the click parks the bubble at the pointer",
                f"{ring_parked} px of the ring left the carry white; {parked} px painted "
                "at the park point — the bubble parked",
            )

        # Row: the second save — the parked place persists.
        _save_row(
            ledger, reader, config_path, "the second save persists the parked place",
            'key = "b"', 476, 572,
            "the click (500, 600) minus the center offset (24, 24)",
        )
    finally:
        if player.poll() is None:
            player.terminate()
            try:
                player.wait(timeout=5)
            except subprocess.TimeoutExpired:
                player.kill()
                player.wait(timeout=10)


def _walk(mouse: UinputMouse, from_xy: tuple[int, int], to_xy: tuple[int, int]) -> None:
    """Twelve small motions so the compositor streams each one."""
    fx, fy = from_xy
    tx, ty = to_xy
    for i in range(1, 13):
        mouse._to(
            fx + (tx - fx) * i // 12,
            fy + (ty - fy) * i // 12,
        )
        time.sleep(0.02)


def _grim_retry(
    user: str, runtime_dir: str, display: str, shot: str, tries: int = 10
) -> bool:
    for _ in range(tries):
        if _grim(user, runtime_dir, display, shot):
            return True
        time.sleep(1.0)
    return False


def _save_row(
    ledger: Ledger,
    reader: "_PlayerReader",
    config_path: str,
    name: str,
    key_line: str,
    want_x: int,
    want_y: int,
    law: str,
) -> None:
    """F8 leaves the edit mode and the file must carry the place."""
    if not _press_f8(reader):
        ledger.fail_row(name, "the [play] marker never arrived")
        return
    text = ""
    deadline = time.monotonic() + 10.0
    while time.monotonic() < deadline:
        try:
            text = open(config_path).read()
        except OSError as exc:
            ledger.fail_row(name, f"read failed: {exc}")
            return
        if f"x = {want_x}" in text and f"y = {want_y}" in text:
            break
        time.sleep(0.25)
    ok_x = f"x = {want_x}" in text
    ok_y = f"y = {want_y}" in text
    ok_key = key_line in text
    if ok_x and ok_y and ok_key:
        ledger.pass_row(
            name,
            f'the file carries {key_line} at ({want_x}, {want_y}) — {law}',
        )
    else:
        ledger.fail_row(
            name,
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
