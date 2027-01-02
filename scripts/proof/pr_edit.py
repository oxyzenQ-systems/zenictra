# SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# LOC_EXEMPT: one self-contained proof harness by design — the battery bundles its uinput injector, its compositor witness and its verdict plumbing in one file the CI lane runs whole, so splitting means a module package, not a script (over the 1000 scripts cap under night-cybercryo-3 — tracked debt, the split is its own night task)
"""The edit battery (night-masterclass-2): the owner's UX laws, proven.

The M2 proof tree proved the player renders, injects, and toggles.
This battery proves THE EDIT LAWS on the same real stack (a REAL
kernel, a REAL headless sway seat, the player's own scene as the
object under test). The pointer is a virtual pointer the battery
puts on the compositor's seat over the Wayland protocol
(pr_pointer.py): the headless proof seat owns no input backend, so
no /dev/uinput mouse can ever reach it, and the motions and buttons
ride the compositor's own seat dispatch either way. Every row below
is DECLARED to the ledger (`ledger.require`): a row the battery never
reaches is a FAIL at the verdict, never a silent skip
(night-masterclass-1's edit battery shipped with its whole row block
indented past a `return` — the CI run went green on two residue rows
while no edit law ran).

  1. a PRESS selects the bubble — its ring turns the selection green
     (pixel fact: the ring pixel changes between the edit frame and
     the frame after one click);
  2. the ATTACH never moves the bubble — a press on the selected
     bubble at an off-center point holds it there: a box of pure
     fill inside the circle is pixel-identical before and after the
     press (the grab offset law; night-masterclass-1 re-centered the
     bubble under the pointer and every grab jumped);
  3. the bubble FOLLOWS THE HELD POINTER — the drag walks the pointer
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
     `release - offset`, and the gesture exit SAVES that exact
     place to the config
     file (file facts: x and y equal the release point minus the
     grab offset);
  7. the held walk (night-masterzen-2) — the retired double-click
     lane's walk, now on the lane the protocol guarantees: press,
     walk with the button down, release parks it. The old lane kept
     the carry attached to a FREE cursor (no button held) after an
     unmoved release; on the owner's KWin desktop that was the
     cursor tornado (the whole-output region swallowed every click
     until `off`), so the release now ALWAYS settles the carry —
     and the second edit-exit save persists the walked place;
  8. the CONSOLE BUBBLE (night-masterzen-3, the oQs face, the
     owner's engrave) — the oQs-control console: a single click
     opens the oQs-ZADC window, ONE complete floating panel at the
     canvas's CENTER; the setup-float-position row enters the edit
     mode, the save-setup row settles the session and returns
     through its own banner — one visible switch, no terminal, no
     gesture;
  9. the RING GESTURE (night-masterzen-1) — three right-clicks on a
     bubble's ring enter the edit mode from play mode (the rings are
     the only bubble-owned interactive pixels there, so the
     gesture's reach is itself the proof of the play-mode ring
     region), and three more save the session and return through the
     settle lane's own banner;
  10. the MOVABLE CONSOLE (night-masterzen-3, the owner's ask) —
     the oQs-control console parks wherever the owner drags it: a press
     and a held walk park it at (640, 40) (the pixel facts: the
     new region paints, the corner empties), the drop persists
     through the same save lane a bubble's drop rides (file facts:
     console_x = 640, console_y = 40), and the window stays
     CENTERED wherever the console parks — the panel paints at the
     canvas's center on the parked chrome's click, and its
     save-setup row settles the session.

What this battery cannot prove and does not claim: the KDE KWin
compositor itself (sway is the proof seat; the layer-shell protocol
is the shared contract — the HELD drag is the one lane the protocol
guarantees on every compositor, and since night-masterzen-2 it is
the ONLY carry lane that remains), a kernel evdev pointer (the
motions and buttons are protocol requests, not /dev/input events),
and the owner's desktop feel.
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

from pr_inject import UinputKeyboard  # noqa: E402
from pr_pointer import SeatPointer, SeatPointerError  # noqa: E402
from pr_png import diff_region, read_png  # noqa: E402
from pr_report import Ledger, Step  # noqa: E402
from pr_tap import _probe_as_user, _run, _run_as_user, safe_workdir, plant_settings  # noqa: E402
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

[[bubbles]]
key = "q"
x = 300
y = 220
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
# (476, 576) (the click (500, 600) minus the center offset (24, 24)).
DROP2_REGION = (456, 552, 546, 642)
REGION_CHANGED_MIN = 300      # px that must differ when the scene answers
REGION_QUIET_MAX = 250        # px that may differ when it must not
SETTLE_S = 0.5                # the commit + repaint settle
# The proof output's pixel grid (sway.conf) - the extent the virtual
# pointer's absolute motions are sent against.
OUTPUT_PX = (1280, 720)
# The player binds its wl_pointer when the seat announces the pointer
# capability the virtual pointer raises; the bind is its round trips
# long, and the row gives them before the first press.
POINTER_BIND_S = 0.5

# The gestures' waypoints (absolute pointer coordinates on the
# 1280x720 output).
BUBBLE_CENTER = (324, 244)    # the bubble's center
# The ring pixel the selection rows read: one pixel inside the
# circle's edge on the horizontal midline (the ring is 4 px wide,
# the edge at 24 px from the center).
RING_PIXEL = (301, 243, 304, 246)
# The position fact of the attach: a box of pure FILL — the gradient
# interior, clear of the ring band, of the glyph ink, and of the
# compositor's own cursor image at the press point — is pixel
# identical before and after the attach. The row first read the rim
# box instead, but the rim IS the ring, and the attach flips the ring
# green -> white by design: the first CI run measured 82 px of "rim
# moved" — the exact count of the ring's own pixels in that box —
# while the bubble sat still at its home (and the ring pixel the
# same row reads for the white changed by its exact 9). A one-pixel
# move of the bubble shifts every fill pixel: 0 px moved = the grab
# offset kept.
FILL_HOME = (336, 241, 342, 248)
# The station the pointer is parked at while a row reads pixels:
# far from every bubble and every drop region, so the compositor's
# own cursor never covers what a row measures.
CURSOR_PARK = (1000, 660)
POINTER_AIM_S = 0.1             # the enter after the aim move
CLICK_BOX = (300, 220, 348, 268)  # the bubble's box: the cursor's footprint
# The ring gesture's click point (night-masterzen-1): the top band of
# the bubble that is LIVE at the gesture rows — the 'b' bubble parked
# at (476, 576) by the second save (x centered, y inside the outer
# 12 px band the play-mode input region carries; the centers stay
# click-through, so the gesture must land ON the ring). The first
# CI round of this row clicked where the 'q' bubble STARTED — the
# drag rows had long since moved it, and the click fell on the
# empty desktop.
# The gesture's two additional ring points (night-masterzen-1, the
# CI round-2 catch): the gesture must land on a ring that is LIVE at
# the toggle's moment. RING_HOME_PX is the 'q' bubble's ring at its
# proof home (300, 220): the center (324, 244) plus 21 px down —
# inside the outer 12 px band the play-mode ring region carries.
# RING_DRAG2_PX is the same geometry for the bubble parked at
# (882, 282) by the second drag (center (906, 306) plus 21).
RING_HOME_PX = (324, 265)
RING_DRAG2_PX = (906, 327)
RING_CLICK_PX = (500, 581)
# The oQs-control chrome (night-masterzen-3, the oQs face;
# night-masterzen-4 re-pinned at the compact pitch — 26 px rows):
# the console's center (home (1220, 12) + 24) — a single click
# opens the oQs-ZADC window, ONE complete panel at the canvas's
# CENTER. The window's geometry is pure (window_surface, pinned by
# the scene tests): at this 1280x720 output the FIXED frame
# (night-cybergym-4, the owner's iPhone-screen law — 553 of
# content, the even-center law makes it 554 wide, 530 tall) sits
# centered at x=363, y=95. The two row centers (night-cybergym-5,
# the owner's vertical order): save-setup FIRST (the settle row,
# the flow's own head), setup-float-position beneath it (the
# mode's door) — both inside the scrolling viewport at scroll zero
# (the battery never scrolls), pinned to the REAL cells by the
# scene suite's the_edit_battery_row_centers_hit_their_cells row.
# The constants below are the CELL CENTERS, not the panel's.
CONSOLE_CENTER = (1244, 36)
WINDOW_REGION = (363, 95, 917, 625)
# night-cybergym-7, the total redesign moved both rows (the MAIN
# title and the dash rules added two rows above the save, two more
# above the float door); night-caffeine-2 retired the copyright row
# and added the rule-margin law (the header one row shorter, 3 px of
# breathing around every content rule) — the unit pin (the edit
# battery row centers test) and these pixels moved together.
# night-cybermaster-5, the owner's gap-line revision retired the
# rule that stood between the save row and the float door: the
# save row holds (440, 282), the float door rose one rule slot to
# (500, 313) — the unit pin and these pixels moved together again.
# Then the owner's gap above the MAIN title: the
# content's lead (SHEET_CONTENT_LEAD, 16 px) stands every row down by
# the air a row keeps under a seam — (440, 298) and (500, 329), the
# unit pin and these pixels moved together a third time.
WINDOW_SETUP_ROW_CENTER = (500, 329)
WINDOW_SAVE_ROW_CENTER = (440, 298)
# The settle lane's two honest verdicts (night-kafein-1, the diff
# law): a settle that moved bytes prints SAVED, a settle over an
# unchanged estate prints UNCHANGED and writes nothing — both prove
# the lane RAN and answered; neither spelling is a missing save.
SESSION_SAVED = "the oQs-control session saved"
SESSION_UNCHANGED = "the oQs-control session unchanged — nothing to write"
def settle_verdict(text):
    """The settle lane's answer in the captured terminal text: the
    banner the diff law (night-kafein-1) prints — SAVED when bytes
    moved, UNCHANGED when the estate already stood byte-for-byte on
    disk. None when the lane never answered."""
    if SESSION_SAVED in text:
        return SESSION_SAVED
    if SESSION_UNCHANGED in text:
        return SESSION_UNCHANGED
    return None

# The movable console (night-masterzen-3): the drag target parks it
# at (640, 40) — the center the drag ends on, the region it paints
# into; the window stays CENTERED wherever the console parks.
CONSOLE_REGION = (1220, 12, 1268, 60)
CONSOLE2_CENTER = (664, 64)
CONSOLE2_REGION = (640, 40, 688, 88)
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
# leaves the bubble at (476, 576).
CENTER2 = (906, 306)
DROP2_POINT = (500, 600)
# The rebind letter: KEY_B is the owner's own example ("I press the
# keyboard B to replace A"). 'b' is free in the proof config.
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
    "the battery's seat pointer binds",
    "the window stands open at boot",
    "the console click folds the standing window",
    "the ring gesture enters the edit mode",
    "a press selects the bubble",
    "the attach never moves the bubble",
    "the bubble follows the held pointer",
    "the release drops the bubble at the pointer",
    "the dropped bubble stays put",
    "the rebind announces itself",
    "the rebind repaints the glyph",
    "the second drag keeps its grab offset",
    "the ring gesture saves the edit session",
    "the ring gesture re-enters the edit mode",
    "the held walk parks the bubble at the release",
    "the second save persists the walked place",
    "the console bubble opens the oQs-ZADC window",
    "the window's setup-float-position row enters the edit mode",
    "the window's save-setup row saves and returns",
    "the ring gesture toggles the edit mode",
    "the ring gesture saves and returns",
    "the console bubble drags to its new place",
    "the console's new place persists",
    "the window stays centered wherever the console parks",
)


def _toggle_edit(
    reader: "_PlayerReader",
    pointer: SeatPointer,
    ring_px: tuple[int, int],
) -> bool:
    """One mode toggle through the ring gesture — three right-clicks
    on a bubble's ring, awaited on the player's [set]/[play] marker
    (night-masterzen-1: the terminal verb is retired with its bell —
    the overlay's own lanes are the edit mode's only entries, and the
    battery drives the same lane the owner's hand drives). The event
    clears before the first click so a stale marker from an earlier
    stage can never satisfy this wait (the race-free order).

    The ring point is a PARAMETER, not a constant: the gesture must
    land on the ring of a bubble that is LIVE at the toggle's moment
    — the CI round of this refactor clicked the ring point of the
    bubble as it stood AFTER the drag rows, while the first toggle
    runs with the bubbles still at their proof homes, and the clicks
    fell on the empty desktop ([set] never arrived). Every call site
    passes the ring of the bubble parked where the row sequence has
    it (RING_HOME_PX for the proof homes, RING_DRAG2_PX after the
    second drag, RING_CLICK_PX after the walk)."""
    reader.marker_seen.clear()
    for _ in range(3):
        pointer.click_right(*ring_px)
    got = reader.marker_seen.wait(5.0)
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


def battery(ledger: Ledger, binary: str, handover_user: str, sway_conf: str) -> None:
    ledger.require(*ROWS)
    with Step(ledger, "the edit battery plants the tap"):
        # The idempotent lane's answer counts (night-latenight-1):
        # the contract is the tap stands AND the grant is armed.
        rc, out = _run(binary, ["attach"], sudo_user=handover_user)
        if not (rc == 0 and ("tap attached" in out or "tap is already attached" in out)):
            ledger.fail_row("the edit battery plants the tap", f"rc={rc}: {out[:200]}")
            return

    # The workdir plants OUTSIDE the danger lanes (the oQs-ZADC law):
    # the battery's config home must obey the product's own path law.
    workdir = safe_workdir("zenedit-", handover_user)
    runtime_dir = os.path.join(workdir, "run")
    config_dir = os.path.join(workdir, "config")
    shots = os.path.join(workdir, "shots")
    os.mkdir(runtime_dir)
    os.mkdir(shots)
    # The fixture's own estate, planted sealed under the CURRENT
    # lane (night-depth-cleanup: no legacy fixture, no migration —
    # the first load is the unified read): the bubble half is
    # PROOF_CONFIG, the settings half the battery's pins (the pixel
    # rows were calibrated on the circle silhouette; the battery
    # pins its fixture's shape).
    plant_settings(config_dir, PROOF_CONFIG)
    config_path = os.path.join(config_dir, "zenictra", "zenictra.toml")
    subprocess.run(["chown", "-R", handover_user, workdir], check=True, timeout=15)
    os.chmod(runtime_dir, 0o700)

    # The uinput grant (night-latenight-1): `sudo zenictra
    # attach` armed it for this user — the player opens the node
    # through the kernel's own arithmetic. No chmod, no group,
    # no root: the desktop's exact shape, proven on the CI seat.
    if _probe_as_user(handover_user, "-r", "-w") == 0:
        ledger.info(
            "the uinput grant",
            "/dev/uinput opens for the player — armed and verified by "
            "`sudo zenictra attach`",
        )
    else:
        ledger.fail_row(
            "the uinput grant",
            "test -r -w /dev/uinput as the player refused — attach did not arm the grant",
        )
        return

    sway_log = open(os.path.join(workdir, "sway.log"), "w+b")
    # The seat's own pre-flights: sway and grim must exist on this
    # host — the proof seat's environment facts, named before the
    # wait and the pixel rows.
    if shutil.which("sway") is None:
        ledger.fail_row(
            "the edit battery's compositor session comes up",
            "sway is not installed on this host — the proof seat's compositor: "
            "install it (pacman -S sway / apt-get install sway) and re-run",
        )
        return
    if shutil.which("grim") is None:
        ledger.fail_row(
            "the edit battery's compositor session comes up",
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
    pointer: SeatPointer | None = None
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

        # The seat's pointer: a virtual pointer the battery puts on the
        # compositor's seat and holds for the whole lane. sway adds it
        # to the seat as an input device, which is what raises the
        # pointer capability the player waits for before it binds.
        # night-masterzen-1: the pointer opens BEFORE the first mode
        # toggle — the terminal verb is retired, the ring gesture is
        # the battery's entry lane, and the gesture needs the seat.
        pointer = SeatPointer(runtime_dir, display, *OUTPUT_PX)
        try:
            seat_note = pointer.open()
        except SeatPointerError as exc:
            ledger.fail_row(
                "the battery's seat pointer binds",
                f"the seat pointer never opened: {exc}",
            )
            return
        ledger.pass_row(
            "the battery's seat pointer binds",
            f"the seat pointer is live on the compositor's seat ({seat_note})",
        )
        # The bind settle: the player binds its wl_pointer only when
        # the seat announces the pointer capability THIS pointer
        # raises — the bind is its round trips long, and the first
        # gesture needs it landed (the CI round-2 catch: a click
        # fired at the open raced the bind and lost).
        time.sleep(POINTER_BIND_S)

        # Row: the window stands open at boot (night-cybermaster-5,
        # the owner's ask: `zenictra on` starts with the oQs-control
        # already standing). The boot rows' own slice is the panel's
        # interior clear of every bubble — the header's chrome and
        # the first rows' ink live here, nothing else does, so the
        # slice reads the WINDOW alone (the 'b' proof bubble's corner
        # sits under the panel's right edge and must not answer for
        # it). Read against the sway-empty warm frame BEFORE any
        # click — the world's first frame after the opening lands.
        boot_slice = (400, 120, 880, 240)
        if not reader.landed_seen.wait(12.0):
            ledger.fail_row(
                "the window stands open at boot",
                f"the opening never landed within 12 s — the player's own output: "
                f"{reader.snapshot()}",
            )
            return
        time.sleep(SETTLE_S)
        open_boot_rows = _shot(handover_user, runtime_dir, display,
                               os.path.join(shots, "open_boot.png"))
        if open_boot_rows is None:
            ledger.fail_row(
                "the window stands open at boot", "grim never answered on the boot shot"
            )
            return
        painted_boot = diff_region(warm_rows, open_boot_rows, boot_slice)
        if painted_boot > REGION_CHANGED_MIN:
            ledger.pass_row(
                "the window stands open at boot",
                f"{painted_boot} px of the panel's interior painted before any click — "
                "the world's first frame carries the window",
            )
        else:
            ledger.fail_row(
                "the window stands open at boot",
                f"only {painted_boot} px painted in the panel's slice — the window "
                "did not stand open at the boot",
            )
            return

        # Row: the console click folds the standing window — the door
        # toggles. The fold frees this battery's whole flow below:
        # the ring rows and the window rows run on the folded
        # desktop their pixels were calibrated against, and the
        # standing window (whose living backdrop repaints at the
        # rim's own pace) can never bleed into a compared frame.
        pointer.click(*CONSOLE_CENTER)
        time.sleep(SETTLE_S)
        fold_boot_rows = _shot(handover_user, runtime_dir, display,
                               os.path.join(shots, "fold_boot.png"))
        if fold_boot_rows is None:
            ledger.fail_row(
                "the console click folds the standing window",
                "grim never answered on the fold shot",
            )
            return
        left_boot = diff_region(open_boot_rows, fold_boot_rows, boot_slice)
        residue_boot = diff_region(warm_rows, fold_boot_rows, boot_slice)
        if left_boot > REGION_CHANGED_MIN and 0 <= residue_boot <= REGION_QUIET_MAX:
            ledger.pass_row(
                "the console click folds the standing window",
                f"{left_boot} px left the panel's slice on the console's click, "
                f"{residue_boot} px of residue — the door toggles",
            )
        else:
            ledger.fail_row(
                "the console click folds the standing window",
                f"{left_boot} px left (want > {REGION_CHANGED_MIN}), "
                f"{residue_boot} px of residue (want <= {REGION_QUIET_MAX})",
            )
            return

        # The ring gesture enters the edit mode — the ring repaints
        # (the 'q' bubble is still at its proof home here).
        if not _toggle_edit(reader, pointer, RING_HOME_PX):
            ledger.fail_row(
                "the ring gesture enters the edit mode",
                "the [set] marker never arrived",
            )
            return
        edit_rows, edited = _poll_change(
            handover_user, runtime_dir, display,
            os.path.join(shots, "edit.png"), base_rows, BUBBLE_REGION,
        )
        if edit_rows is None or edited < REGION_CHANGED_MIN:
            ledger.fail_row(
                "the ring gesture enters the edit mode",
                f"only {edited} px repainted over 10 s — the edit ring never answered",
            )
            return
        ledger.pass_row(
            "the ring gesture enters the edit mode",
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
        # turns the selection green. (The bind settle above already
        # gave the seat its round trips.)
        # The aim move first: the compositor's enter (the surface
        # focus and the pointer's coordinates) answers it; the press
        # then lands on a surface the player already holds focused.
        pointer.move(*BUBBLE_CENTER)
        time.sleep(POINTER_AIM_S)
        pointer.click(*BUBBLE_CENTER)
        aimed_rows = snap()
        # The cursor is parked before the read: the compositor draws
        # it where the click landed, over the bubble's own pixels.
        pointer.move(*CURSOR_PARK)
        sel_rows, ring = poll(RING_PIXEL, edit_rows, floor=1, deadline_s=5.0)
        bubble_change = -1
        if sel_rows is not None:
            bubble_change = diff_region(edit_rows, sel_rows, BUBBLE_REGION)
        if sel_rows is None or ring < 1:
            click_box = -1
            if aimed_rows is not None:
                click_box = diff_region(edit_rows, aimed_rows, CLICK_BOX)
            ledger.fail_row(
                "a press selects the bubble",
                f"the ring pixel changed by {ring} px and the bubble's whole box by "
                f"{bubble_change} px with the pointer parked at {CURSOR_PARK}; the "
                f"bubble's box changed by {click_box} px right after the click "
                f"({seat_note}) — the press did not select",
            )
            return
        ledger.pass_row(
            "a press selects the bubble",
            f"{ring} px of the ring pixel changed — the green selection ring "
            f"({seat_note})",
        )

        # Rows: the held drag, ONE pointer for the whole gesture
        # (press, walk, release). The press on the SELECTED bubble at
        # an off-center point attaches it; the fill must not move.
        pointer.hold(*GRAB_POINT)
        time.sleep(SETTLE_S)
        attach_rows = snap()
        if attach_rows is None:
            return
        fill_shift = diff_region(sel_rows, attach_rows, FILL_HOME)
        ring_white = diff_region(sel_rows, attach_rows, RING_PIXEL)
        if fill_shift == 0 and ring_white >= 1:
            ledger.pass_row(
                "the attach never moves the bubble",
                f"0 px of the fill box moved at the attach (grab offset kept); "
                f"{ring_white} px of the ring turned white — carried",
            )
        else:
            ledger.fail_row(
                "the attach never moves the bubble",
                f"{fill_shift} px of the fill box moved at the attach "
                f"(ring change {ring_white} px) — the bubble jumped",
            )
            return

        # The walk, button down: the bubble follows.
        pointer.walk(GRAB_POINT, DROP_POINT)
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
        # carried, green once parked and selected.
        pointer.release()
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
            f"{ring_back} px of the ring left the carry white for the selection green; "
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
        pointer.drag(GRAB2_POINT, DRAG2_POINT)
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

        # Row: the gesture exit saves — the file carries the parked place.
        _save_row(
            ledger, reader, pointer, RING_DRAG2_PX, config_path,
            "the ring gesture saves the edit session",
            'key = "b"', 882, 282,
            "the release (900, 300) minus the grab offset (18, 18)",
        )

        # Row: the gesture re-enters the mode for the walk row (the
        # bubble still parked at the second drag's target).
        if not _toggle_edit(reader, pointer, RING_DRAG2_PX):
            ledger.fail_row(
                "the ring gesture re-enters the edit mode",
                "the [set] marker never arrived",
            )
            return
        ledger.pass_row(
            "the ring gesture re-enters the edit mode", "the [set] marker arrived"
        )

        # Row (night-masterzen-2): the retired double-click lane's
        # walk, now on the lane the protocol GUARANTEES — the held
        # drag. The old lane attached the bubble to a free cursor
        # (no button held) and asked the compositor to keep
        # delivering ungrabbed motion; the owner's KWin desktop
        # answered with the cursor tornado (the whole-output region
        # swallowing every click while the overlay thrashed), and
        # `zenictra off` was the only way out. The release ALWAYS
        # settle the carry now — press, walk with the button down,
        # release parks it. (A click first selects the bubble: the
        # settle cleared the selection, and only a press on the
        # SELECTED bubble attaches.)
        pointer.click(*CENTER2)
        time.sleep(SETTLE_S)
        pointer.press()
        pointer.walk(CENTER2, DROP2_POINT)
        time.sleep(SETTLE_S)
        pointer.release()
        time.sleep(SETTLE_S)
        walked_rows, at_walk = poll(DROP2_REGION, warm_rows)
        left_second = -1
        if walked_rows is not None:
            left_second = diff_region(warm_rows, walked_rows, DRAG2_REGION)
        if walked_rows is None or at_walk < REGION_CHANGED_MIN or left_second > REGION_QUIET_MAX:
            ledger.fail_row(
                "the held walk parks the bubble at the release",
                f"walk-target diff {at_walk} px, old-box diff {left_second} px — "
                "the bubble never followed the held walk",
            )
            return
        ledger.pass_row(
            "the held walk parks the bubble at the release",
            f"the bubble paints at the walk's end ({at_walk} px) and left its old box "
            f"({left_second} px from the empty canvas) — the button was held the whole way",
        )

        # Row: the second save — the walked place persists.
        _save_row(
            ledger, reader, pointer, RING_CLICK_PX, config_path,
            "the second save persists the walked place",
            'key = "b"', 476, 576,
            "the release (500, 600) minus the center offset (24, 24)",
        )

        # Rows (night-masterzen-3, the oQs face): the console — the
        # oQs-control corner bubble whose single click opens the
        # oQs-ZADC window, ONE complete panel at the canvas's CENTER.
        # The player is in PLAY mode here: the oQs click opens the
        # window (the panel paints centered), the
        # setup-float-position row enters the mode, and the
        # save-setup row settles and returns.
        before_menu = snap()
        pointer.click(*CONSOLE_CENTER)
        menu_rows, menu_paint = poll(WINDOW_REGION, before_menu, deadline_s=5.0)
        if menu_rows is None or menu_paint < REGION_CHANGED_MIN:
            ledger.fail_row(
                "the console bubble opens the oQs-ZADC window",
                f"window-region diff {menu_paint} px — the panel never painted",
            )
            return
        ledger.pass_row(
            "the console bubble opens the oQs-ZADC window",
            f"{menu_paint} px of the complete panel painted at the canvas's center",
        )
        reader.marker_seen.clear()
        pointer.click(*WINDOW_SETUP_ROW_CENTER)
        if not reader.marker_seen.wait(5.0):
            ledger.fail_row(
                "the window's setup-float-position row enters the edit mode",
                "the [set] marker never arrived on the row's click",
            )
            return
        ledger.pass_row(
            "the window's setup-float-position row enters the edit mode",
            "the row entered the edit mode — one click, no terminal, no key",
        )
        reader.marker_seen.clear()
        # Round 2's catch on arm64, carried to the window: the
        # console click and the save row's click ran back to back,
        # and the row's press raced the modal region's COMMIT — the
        # row's box is interactive only once the player's
        # whole-output region lands, and the press fell through to
        # the app below (the [play] marker never arrived). The paint
        # wait is the sync: a human sees the window before clicking
        # a row.
        pre_menu = snap()
        pointer.click(*CONSOLE_CENTER)
        open_rows, open_paint = poll(WINDOW_REGION, pre_menu, deadline_s=5.0)
        if open_rows is None or open_paint < REGION_CHANGED_MIN:
            ledger.fail_row(
                "the window's save-setup row saves and returns",
                f"the second open never painted (window-region diff {open_paint} px)",
            )
            return
        pointer.click(*WINDOW_SAVE_ROW_CENTER)
        if not reader.marker_seen.wait(5.0):
            ledger.fail_row(
                "the window's save-setup row saves and returns",
                "the [play] marker never arrived on the save row's click",
            )
            return
        verdict = settle_verdict("".join(reader.text))
        if verdict is None:
            ledger.fail_row(
                "the window's save-setup row saves and returns",
                "the settle lane never answered (neither saved nor unchanged)",
            )
            return
        ledger.pass_row(
            "the window's save-setup row saves and returns",
            "the save-setup row settled the session and returned to play through "
            f"its own banner ({verdict})",
        )

        # Rows (night-masterzen-1): the ring gesture — three
        # right-clicks on a bubble's ring toggle the edit mode. The
        # player is back in PLAY mode here, where the rings are the
        # ONLY interactive pixels (the centers and the empty desktop
        # stay click-through), so the gesture's reach is itself the
        # proof of the play-mode ring region.
        reader.marker_seen.clear()
        for _ in range(3):
            pointer.click_right(*RING_CLICK_PX)
        if not reader.marker_seen.wait(5.0):
            ledger.fail_row(
                "the ring gesture toggles the edit mode",
                "the [set] marker never arrived on three ring right-clicks",
            )
            return
        ledger.pass_row(
            "the ring gesture toggles the edit mode",
            "three right-clicks on the bubble's ring entered the edit mode — "
            "no terminal, no key",
        )
        reader.marker_seen.clear()
        for _ in range(3):
            pointer.click_right(*RING_CLICK_PX)
        if not reader.marker_seen.wait(5.0):
            ledger.fail_row(
                "the ring gesture saves and returns",
                "the [play] marker never arrived on the second gesture",
            )
            return
        verdict = settle_verdict("".join(reader.text))
        if verdict is None:
            ledger.fail_row(
                "the ring gesture saves and returns",
                "the settle lane never answered (neither saved nor unchanged)",
            )
            return
        ledger.pass_row(
            "the ring gesture saves and returns",
            "three right-clicks again: the [play] marker arrived and the "
            f"settle lane answered ({verdict})",
        )

        # Rows (night-masterzen-3): the movable console — the oQs-control
        # bubble parks wherever the owner drags it, and the menu
        # follows. The drag is the bubble grab law carried to
        # chrome: press, walk with the button held, release parks;
        # an unmoved click opens the menu instead.
        if not _toggle_edit(reader, pointer, RING_CLICK_PX):
            ledger.fail_row(
                "the console bubble drags to its new place",
                "the [set] marker never arrived for the console rows",
            )
            return
        before_drag = snap()
        # Round 1's catch: the press without a move first landed
        # wherever the previous row left the pointer — ON a still-
        # selected bubble, and the walk dragged the BUBBLE while
        # the console never moved. The move comes first; the press
        # lands on the console itself.
        pointer.move(*CONSOLE_CENTER)
        time.sleep(POINTER_AIM_S)
        pointer.press()
        pointer.walk(CONSOLE_CENTER, CONSOLE2_CENTER)
        time.sleep(SETTLE_S)
        pointer.release()
        time.sleep(SETTLE_S)
        parked_rows, parked_paint = poll(CONSOLE2_REGION, before_drag)
        old_corner = -1
        if parked_rows is not None:
            old_corner = diff_region(before_drag, parked_rows, CONSOLE_REGION)
        # BOTH diffs must be BIG: the console paints at the new place
        # AND the corner empties (round 2's catch — the row inherited
        # the bubble rows' quiet-corner assertion and failed a drag
        # that worked: 1789 px painted, 1804 px left the corner).
        if (
            parked_rows is None
            or parked_paint < REGION_CHANGED_MIN
            or old_corner < REGION_CHANGED_MIN
        ):
            ledger.fail_row(
                "the console bubble drags to its new place",
                f"park-region diff {parked_paint} px, old-corner diff {old_corner} px — "
                "the console never followed the held walk",
            )
            return
        ledger.pass_row(
            "the console bubble drags to its new place",
            f"{parked_paint} px painted at (640, 40) and {old_corner} px left the "
            "corner — the console parked where the walk led",
        )

        # Row: the parked place persists (the console drop rides the
        # same save lane a bubble's drop rides).
        with open(config_path, encoding="utf-8") as fh:
            text = fh.read()
        if "console_x = 640" not in text or "console_y = 40" not in text:
            ledger.fail_row(
                "the console's new place persists",
                "the config file never carried console_x = 640 / console_y = 40",
            )
            return
        ledger.pass_row(
            "the console's new place persists",
            "console_x = 640, console_y = 40 — one drop, one save, one file",
        )

        # Row: the window stays centered wherever the console parks
        # (night-masterzen-3, the engrave's own law) — a click at the
        # NEW place opens the window at the canvas's CENTER (the same
        # center region, never under the console), and its
        # save-setup row settles the session and returns.
        reader.marker_seen.clear()
        pre_menu2 = snap()
        pointer.click(*CONSOLE2_CENTER)
        menu2_rows, menu2_paint = poll(WINDOW_REGION, pre_menu2, deadline_s=5.0)
        if menu2_rows is None or menu2_paint < REGION_CHANGED_MIN:
            ledger.fail_row(
                "the window stays centered wherever the console parks",
                f"window-region diff {menu2_paint} px — the panel never painted "
                "at the center",
            )
            return
        pointer.click(*WINDOW_SAVE_ROW_CENTER)
        if not reader.marker_seen.wait(5.0):
            ledger.fail_row(
                "the window stays centered wherever the console parks",
                "the [play] marker never arrived on the centered save row",
            )
            return
        verdict = settle_verdict("".join(reader.text))
        if verdict is None:
            ledger.fail_row(
                "the window stays centered wherever the console parks",
                "the settle lane never answered (neither saved nor unchanged)",
            )
            return
        ledger.pass_row(
            "the window stays centered wherever the console parks",
            f"{menu2_paint} px of panel painted at the canvas's center on the "
            "parked console's click, and its save-setup row settled the "
            "session — the window is the center's, not the chrome's",
        )
    finally:
        if pointer is not None:
            pointer.close()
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


def _save_row(
    ledger: Ledger,
    reader: "_PlayerReader",
    pointer: SeatPointer,
    ring_px: tuple[int, int],
    config_path: str,
    name: str,
    key_line: str,
    want_x: int,
    want_y: int,
    law: str,
) -> None:
    """The gesture exit (at the named bubble's ring) leaves the edit
    mode and the file must carry the place."""
    if not _toggle_edit(reader, pointer, ring_px):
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
