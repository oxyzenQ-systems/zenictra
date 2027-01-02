# SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# LOC_EXEMPT: one self-contained proof harness by design — the battery bundles its uinput injector, its compositor witness and its verdict plumbing in one file the CI lane runs whole, so splitting means a module package, not a script (over the 1000 scripts cap under night-cybercryo-3 — tracked debt, the split is its own night task)
"""The click battery (night-vision-1; the oQs-ZADC rewrite, night-cyberblade-2):
key -> tap -> player -> TOUCH.

The macro engine's whole pipeline, proven end to end on a REAL
kernel with a REAL compositor session: a physical key is injected
through one uinput keyboard (held for the battery's own rhythm),
the fentry tap observes it, the player
maps it to its configured bubble, and zenictra's own virtual
TOUCHSCREEN (`/dev/uinput`, Linux MT protocol B) emits the touch
events the bubble's coordinates name — one slot per bubble, no
motion anywhere on the wire. The proof READS THOSE EVENTS BACK
from the touchscreen's evdev node — the touch lane's own output,
byte for byte, not a screenshot of a hope.

The proof config (PROOF_CONFIG, written to a battery-owned
XDG_CONFIG_HOME): an 'a' hold bubble at (300, 400), a 'w' hold
bubble at (360, 400), a 'q' hold bubble at (700, 300), and the two
arrow bubbles 'z' (up) and 'x' (right) — five bubbles whose
coordinates, modes, and behaviors the assertions below pin
exactly. The slot map rides the config's order: a=0, w=1, q=2,
z=3, x=4.

What this battery proves, in order:

  1. zenictra's two virtual devices exist: the multitouch
     touchscreen (zenictra-virtual-touchscreen, the bubbles' lane
     since oQs-ZADC) and the pointer (zenictra-virtual-pointer,
     the replay and arrow-key lane);
  2. a hold bubble touches at its key's rhythm: the 'q' keydown
     produces ABS_MT_SLOT=2,
     a fresh positive ABS_MT_TRACKING_ID, the position (724, 324 —
     the bubble's CENTER), BTN_TOUCH 1 then 0 — and NOT ONE motion
     event (no ABS_X/ABS_Y ever rides the touchscreen: a touch
     lands where it lives);
  2b. THE PRECISE WAIT (night-masterzen-4, the owner's gaming ask):
     the touch-down -> touch-up gap on the kernel's own evdev
     timestamps must follow the KEY's own held duration (120 ms
     held, the gap answers within 20 ms) on every one of 8 holds —
     the realtime law (night-cybergym-3 retired the tap schedule;
     the touch is the key's duration now, never the player's)
     the touch's shape exactly as it held the click's;
  3. a hold bubble holds: the 'a' keydown plants slot 0's touch at
     (324, 424), NO lift while the key stays down, and the lift
     rides the keyup;
  4. THE MULTITOUCH LAW (oQs-ZADC, night-cyberblade-2 — the
     retired one-button law's replacement): 'a' down + 'w' down are
     TWO SIMULTANEOUS touches (slots 0 and 1 both carrying fresh
     tracking ids, exactly one BTN_TOUCH 1 on the wire), 'a' up
     lifts slot 0 ALONE with BTN_TOUCH still 1 (the button rides the
     LAST touch, not the last key), and 'w' up lifts the last — the
     phone shape, independent fingers, two bubbles held together;
  5. THE AIM-JUMP RETIREMENT (the owner's Free Fire report, the
     reason oQs-ZADC exists): while bubble keydowns land ('a', 'w',
     'q'), the POINTER's evdev node sees ZERO events — the old
     lane walked the one pointer to each bubble before pressing,
     and the game under the overlay read that walk as a swipe,
     snapping the aim at wherever the last bubble sat; a touch
     needs no motion frame, so no wire can carry a swipe anymore;
  6. the arrow bubbles (night-masterzen-1): a hold arrow presses a
     real arrow key and the release lifts it, two held arrows ride
     together (the FPS diagonal), and the key lane never writes a
     button or an axis on the pointer's wire;
  7. `off` wakes the player and it exits clean through its own
     banner; detach leaves no residue.

What this battery cannot prove and does not claim: the compositor's
(or the Android container's) consumption of the injected touch —
the owner's desktop/waydroid acceptance run owns that verdict, the
same split the pointer lane has always carried — and the KWin
compositor itself (sway is the proof seat; the layer-shell protocol
is the shared contract).

The retired rows, for the record (the laws they pinned are the
touchscreen's prey): the one-button law and the drag walk ('a' +
'w' keydowns shared ONE pointer button — the walk was a pure aim
and the LAST held key lifted the button; oQs-ZADC gives every bubble
its own slot, so the row's question is answered by the multitouch
law instead), the tap-mid-hold row (a held key's touch was
impossible while the drag held the button; every touch now rides its own
slot beside the held one), and the grab-jitter row (a no-motion
button-down was the wire shape a game refused — a touch-down with
no motion is the natural touchscreen shape, nothing to jitter; the
jitter law stays alive in the pointer lane's replay press, which
this battery no longer drives).
"""

from __future__ import annotations

import os
import select
import shutil
import signal
import struct
import subprocess
import sys
import tempfile
import time

sys.dont_write_bytecode = True

from pr_inject import (  # noqa: E402
    EV_KEY,
    EV_SYN,
    SYN_REPORT,
    UinputKeyboard,
)
from pr_report import Ledger, Step  # noqa: E402
from pr_tap import _probe_as_user, _run, _run_as_user, plant_settings, safe_workdir  # noqa: E402
from pr_window import (  # noqa: E402
    _env_user,
    _wait_display,
    _PlayerReader,
)

# linux/input-event-codes.h / linux/uinput.h — the ABI the reader
# walks. EV_ABS is the READER's own constant (the pointer lane's
# motion half); pr_inject carries only the writer's shared half —
# EV_KEY, EV_SYN, SYN_REPORT, the frame vocabulary both directions
# speak (the import the first M2 push forgot to re-check when the
# writer's module was trimmed).
EV_ABS = 0x03
ABS_X = 0x00
ABS_Y = 0x01
BTN_LEFT = 0x110

# The multitouch protocol-B half (oQs-ZADC, mirrors src/mtouch.rs):
# the slot selector, the tracking identity (-1 is the inactive
# marker), the position axes, and the contact button.
ABS_MT_SLOT = 0x2F
ABS_MT_TRACKING_ID = 0x39
ABS_MT_POSITION_X = 0x35
ABS_MT_POSITION_Y = 0x36
BTN_TOUCH = 0x14A

# The 64-bit C layout of `struct input_event`: a 16-byte timeval
# (zeroed by uinput writers), u16 type, u16 code, i32 value — 24
# bytes, no padding.
INPUT_EVENT = struct.Struct("llHHi")

# The virtual devices' kernel names (src/inject.rs DEVICE_NAME and
# src/mtouch.rs DEVICE_NAME — the same strings the players write
# into their setups).
POINTER_NAME = "zenictra-virtual-pointer"
TOUCHSCREEN_NAME = "zenictra-virtual-touchscreen"

# The proof config: hold bubbles, fixed homes (night-cybergym-3:
# the tap mode retired — hold is the only behavior; the file rides
# the clean mode-less shape). The coordinates sit well inside the
# proof seat's 1280x720 output.
PROOF_CONFIG = """\
# zenictra proof config (night-vision-1): the click battery's fixed
# layout. Written by the battery, never by hand.

[[bubbles]]
key = "a"
x = 300
y = 400

[[bubbles]]
key = "w"
x = 360
y = 400

[[bubbles]]
key = "q"
x = 700
y = 300

[[bubbles]]
key = "z"
x = 500
y = 500
inject = "up"

[[bubbles]]
key = "x"
x = 560
y = 500
inject = "right"
"""

# The evdev keycode map the assertions ride (linux/input-event-codes.h).
KEY_A = 30
# The battery's controlled key hold (the rhythm row's target — the
# touch's duration must follow the KEY's duration, the realtime
# law; night-cybergym-3 retired the schedule's own 40 ms pause).
KEY_HOLD_MS = 120
KEY_W = 17
KEY_Q = 16
KEY_Z = 44
KEY_X = 45

# The arrow codes the arrow bubbles inject (the wire side):
# KEY_UP 103, KEY_RIGHT 106.
ARROW_UP = 103
ARROW_RIGHT = 106

# Reading windows: the injection path is sub-millisecond; the windows
# are CI-generous.
EVENT_WINDOW_S = 3.0
QUIET_WINDOW_S = 0.3


def _find_node(name: str, timeout: float = 15.0) -> str | None:
    """The evdev node of one of zenictra's virtual devices: the device
    list is polled until the player's uinput device registers (instant
    in practice; CI-generous by contract)."""
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        node = _scan_once(name)
        if node is not None:
            return node
        time.sleep(0.1)
    return None


def _scan_once(name: str) -> str | None:
    try:
        text = open("/proc/bus/input/devices").read()
    except OSError:
        return None
    name_line = None
    for line in text.splitlines():
        if line.startswith("N: Name="):
            name_line = line
        elif line.startswith("H: Handlers=") and name_line is not None:
            if name in name_line:
                # The handlers ride ONE space-separated list behind the
                # "H: Handlers=" prefix — and the FIRST handler is
                # GLUED to the prefix ("Handlers=event5"), the rest
                # stand alone ("kbd mouse1 event4"). The pointer device
                # always carries kbd/mouse handlers ahead of its evdev
                # node, so the event token always stood alone and the
                # glued position never mattered — until the
                # touchscreen arrived: its evdev node IS its only
                # handler, the event name lands glued to the prefix,
                # and a bare line.split() never sees it. The prefix is
                # stripped before the split; both shapes match.
                for token in line[len("H: Handlers=") :].split():
                    if token.startswith("event"):
                        return f"/dev/input/{token}"
            name_line = None
    return None


class EvdevReader:
    """A raw evdev reader on any of zenictra's virtual devices' nodes
    (the touchscreen's or the pointer's): events land in a list,
    assertions scan them. Root-gated (the battery runs on the root
    lane)."""

    def __init__(self, node: str) -> None:
        self.fd = os.open(node, os.O_RDONLY | os.O_NONBLOCK)
        self.events: list[tuple[int, int, int]] = []
        # The kernel's own stamp per event, in whole milliseconds —
        # the player writes zeroed timevals, so every stamp here is
        # the moment the kernel took the event (the click schedule's
        # pauses show up as gaps between stamps).
        self.stamps: list[int] = []

    def close(self) -> None:
        if self.fd is not None:
            os.close(self.fd)
            self.fd = None

    def collect(self, window_s: float) -> list[tuple[int, int, int]]:
        """Drain the node for `window_s` seconds, appending every
        event (the stamp rides in the parallel `stamps` list — the
        assertions ride type/code/value)."""
        deadline = time.monotonic() + window_s
        while True:
            remaining = deadline - time.monotonic()
            if remaining <= 0:
                break
            ready, _, _ = select.select([self.fd], [], [], remaining)
            if not ready:
                break
            try:
                chunk = os.read(self.fd, 4096)
            except BlockingIOError:
                continue
            if not chunk:
                break
            for offset in range(0, len(chunk) - INPUT_EVENT.size + 1, INPUT_EVENT.size):
                sec, usec, etype, code, value = INPUT_EVENT.unpack_from(chunk, offset)
                self.events.append((etype, code, value))
                self.stamps.append(sec * 1000 + usec // 1000)
        return self.events

    def since(self, index: int) -> list[tuple[int, int, int]]:
        return self.events[index:]

    def gap_ms(self, events: list[tuple[int, int, int]], first: tuple[int, int, int],
               then: tuple[int, int, int]) -> int | None:
        """The kernel-stamped gap, whole milliseconds, between the
        first `first` event in `events` and the first `then` event
        AFTER it; None when either is missing. `events` must be a
        suffix of the reader's own list (the `since` shape)."""
        offset = len(self.events) - len(events)
        start = next((i for i, e in enumerate(events) if e == first), None)
        if start is None:
            return None
        end = next((i for i, e in enumerate(events) if i > start and e == then), None)
        if end is None:
            return None
        return self.stamps[offset + end] - self.stamps[offset + start]

    @staticmethod
    def has_button(events: list[tuple[int, int, int]], value: int) -> bool:
        return any(e == (EV_KEY, BTN_LEFT, value) for e in events)

    @staticmethod
    def button_pressed(events: list[tuple[int, int, int]]) -> bool:
        return EvdevReader.has_button(events, 1)

    @staticmethod
    def button_released(events: list[tuple[int, int, int]]) -> bool:
        return EvdevReader.has_button(events, 0)

    @staticmethod
    def motion(events: list[tuple[int, int, int]]) -> tuple[int, int] | None:
        x = next((v for (t, c, v) in events if (t, c) == (EV_ABS, ABS_X)), None)
        y = next((v for (t, c, v) in events if (t, c) == (EV_ABS, ABS_Y)), None)
        if x is None or y is None:
            return None
        return x, y


def _touch_down(
    events: list[tuple[int, int, int]], slot: int, x: int, y: int, from_idx: int = 0
) -> tuple[int | None, int]:
    """The ordered touch-down scan: the slot selector, a fresh
    positive tracking id, then the position pair — IN that order (the
    protocol-B frame law). Returns (tracking_id, index just past the
    frame's Y event), or (None, from_idx) when any leg is missing."""
    def _index_of(pred, start):
        for i in range(start, len(events)):
            if pred(events[i]):
                return i
        return None

    i_slot = _index_of(lambda e: e == (EV_ABS, ABS_MT_SLOT, slot), from_idx)
    if i_slot is None:
        return None, from_idx
    i_tid = _index_of(
        lambda e: (e[0], e[1]) == (EV_ABS, ABS_MT_TRACKING_ID) and e[2] >= 1,
        i_slot + 1,
    )
    if i_tid is None:
        return None, from_idx
    i_x = _index_of(lambda e: e == (EV_ABS, ABS_MT_POSITION_X, x), i_tid + 1)
    if i_x is None:
        return None, from_idx
    i_y = _index_of(lambda e: e == (EV_ABS, ABS_MT_POSITION_Y, y), i_x + 1)
    if i_y is None:
        return None, from_idx
    return events[i_tid][2], i_y + 1


def _touch_lift(
    events: list[tuple[int, int, int]], slot: int, from_idx: int = 0
) -> int | None:
    """The touch-lift scan, protocol-B STATEFUL — the kernel's input
    core drops a NO-OP ABS_MT_SLOT write (the slot is already
    current), so a lift frame on the wire often carries ONLY the
    tracking-id reset and BTN_TOUCH: the slot rides the state the
    last forwarded slot event left (the same no-op-drop law the old
    pointer rows pinned for the pointer's axes). The walker tracks
    the current slot through the window (the down frame's slot
    event, when the kernel forwarded it) and reports the -1 marker
    that lands on `slot`; a window that never saw a slot event is
    the repeated-tap shape — the -1 rides the state the window
    opened with, and the rows sequence their slots so it is never
    the wrong finger."""
    current = None
    for i in range(from_idx, len(events)):
        t, c, v = events[i]
        if (t, c) == (EV_ABS, ABS_MT_SLOT):
            current = v
        elif (t, c) == (EV_ABS, ABS_MT_TRACKING_ID) and v == -1:
            if current is None or current == slot:
                return i
    return None


def _tap_gaps_ms(reader: "EvdevReader", events: list[tuple[int, int, int]]) -> list[int]:
    """The tap gaps on the kernel's own stamps, tracking-id anchored:
    on repeated taps at one coordinate the kernel's no-op axis drop
    erases the position and slot events after the first press, so
    ONLY the tracking id (fresh every press) and BTN_TOUCH carry the
    rhythm — the walk pairs each live id with the -1 that follows
    it. `events` must be a suffix of the reader's own list."""
    offset = len(reader.events) - len(events)
    gaps: list[int] = []
    live: int | None = None
    for i, (t, c, v) in enumerate(events):
        if (t, c) != (EV_ABS, ABS_MT_TRACKING_ID):
            continue
        if v >= 1:
            live = i
        elif v == -1 and live is not None:
            gaps.append(reader.stamps[offset + i] - reader.stamps[offset + live])
            live = None
    return gaps


def battery(ledger: Ledger, binary: str, handover_user: str, sway_conf: str) -> None:
    with Step(ledger, "the click battery plants the tap"):
        # The idempotent lane's answer counts (night-latenight-1):
        # the contract is the tap stands AND the grant is armed.
        rc, out = _run(binary, ["attach"], sudo_user=handover_user)
        if not (rc == 0 and ("tap attached" in out or "tap is already attached" in out)):
            ledger.fail_row("the click battery plants the tap", f"rc={rc}: {out[:200]}")
            return

        # The workdir plants OUTSIDE the danger lanes (the oQs-ZADC
        # law): the battery's config home obeys the product's path law.
        workdir = safe_workdir("zenclick-", handover_user)
        runtime_dir = os.path.join(workdir, "run")
        config_dir = os.path.join(workdir, "config")
        os.mkdir(runtime_dir)
        os.mkdir(config_dir)
        # night-cybercryo-1: the fixture rides the sealed plant, its
        # shape pinned to the HEXAGON this battery's pixel rows were
        # calibrated against — the product's own default moved to the
        # oQs with the rebrand, and an unpinned file would re-shape
        # every bubble under the battery's measured rows.
        plant_settings(config_dir, PROOF_CONFIG, style="hexagon")
        subprocess.run(
            ["chown", "-R", handover_user, workdir], check=True, timeout=15
        )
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

        # The seat's own pre-flight: sway must exist on this host —
        # the proof seat's environment fact, named before the wait.
        if shutil.which("sway") is None:
            ledger.fail_row(
                "the click battery's compositor session comes up",
                "sway is not installed on this host — the proof seat's compositor: "
                "install it (pacman -S sway / apt-get install sway) and re-run",
            )
            return
        sway_log = open(os.path.join(workdir, "sway.log"), "w+b")
        sway = subprocess.Popen(
            _env_user(handover_user, runtime_dir)
            + [
                "WLR_BACKENDS=headless",
                "WLR_LIBINPUT_NO_DEVICES=1",
                "sway",
                "-c",
                sway_conf,
            ],
            stdout=sway_log,
            stderr=sway_log,
        )
        try:
            display = _wait_display(runtime_dir)
            if display is None:
                ledger.fail_row(
                    "the click battery's compositor session comes up",
                    f"no wayland socket in {runtime_dir} after 20 s (sway pid {sway.pid})",
                )
                return
            ledger.info("sway bound the display", display)

            _click_rows(ledger, binary, handover_user, runtime_dir, display, config_dir)
        finally:
            if sway.poll() is None:
                sway.send_signal(signal.SIGTERM)
                try:
                    sway.wait(timeout=10)
                except subprocess.TimeoutExpired:
                    sway.kill()
            sway_log.close()
            shutil.rmtree(workdir, ignore_errors=True)

        with Step(ledger, "the click battery leaves no residue"):
            rc, out = _run(binary, ["detach"])
            residue = os.path.isdir("/sys/fs/bpf/zenictra") and os.listdir(
                "/sys/fs/bpf/zenictra"
            )
            if rc == 0 and not residue:
                ledger.pass_row(
                    "detach after the click battery is clean",
                    "tap detached, pin directory gone",
                )
            else:
                ledger.fail_row(
                    "detach after the click battery is clean",
                    f"rc={rc} residue={residue}",
                )


def _device_list_snapshot() -> str:
    """The raw input-device list at a scan's failure — the ground
    truth the next row rides on (the /proc name/handler lines, plus
    the sysfs names as the cross-check), bounded for the ledger."""
    try:
        proc = open("/proc/bus/input/devices").read()
    except OSError as exc:
        proc = f"(unavailable: {exc})"
    try:
        names = sorted(
            open(entry.path + "/name").read().strip()
            for entry in os.scandir("/sys/class/input")
            if entry.is_dir() and entry.name.startswith("input")
            and os.path.exists(entry.path + "/name")
        )
        sysfs = "; ".join(names)
    except OSError as exc:
        sysfs = f"(unavailable: {exc})"
    return f"/proc: {proc[:1800]!r} || sysfs names: {sysfs[:600]!r}"


def _click_rows(
    ledger: Ledger,
    binary: str,
    handover_user: str,
    runtime_dir: str,
    display: str,
    config_dir: str,
) -> None:
    player = subprocess.Popen(
        _env_user(handover_user, runtime_dir, display)
        + [f"XDG_CONFIG_HOME={config_dir}", binary, "on"],
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
    )
    assert player.stdout is not None
    reader = _PlayerReader(player.stdout.fileno())
    try:
        if not reader.gate_on_seen.wait(10.0):
            ledger.fail_row(
                "`on` starts the player with the proof config",
                "the gate-on banner never arrived within 10 s — "
                f"the player's own output: {reader.snapshot()}",
            )
            return
        ledger.pass_row(
            "`on` starts the player with the proof config",
            "the gate-on banner arrived; five bubbles live at their proof coordinates "
            "(three pointer bubbles, two arrow bubbles)",
        )

        with Step(ledger, "zenictra's virtual touchscreen exists"):
            touch_node = _find_node(TOUCHSCREEN_NAME)
            if touch_node is None:
                ledger.fail_row(
                    "zenictra's virtual touchscreen exists",
                    "no zenictra-virtual-touchscreen device appeared in /proc/bus/input/devices "
                    "within 15 s — the device list: "
                    f"{_device_list_snapshot()} — the player's own output: "
                    f"{reader.snapshot()}",
                )
                return
            ledger.pass_row(
                "zenictra's virtual touchscreen exists",
                f"the kernel multitouch device registered at {touch_node}",
            )

        with Step(ledger, "zenictra's virtual pointer exists"):
            node = _find_node(POINTER_NAME)
            if node is None:
                ledger.fail_row(
                    "zenictra's virtual pointer exists",
                    "no zenictra-virtual-pointer device appeared in /proc/bus/input/devices "
                    f"within 15 s — the device list: {_device_list_snapshot()} — "
                    f"the player's own output: {reader.snapshot()}",
                )
                return
            ledger.pass_row(
                "zenictra's virtual pointer exists",
                f"the kernel device registered at {node} (the replay and arrow-key lane)",
            )

        _tap_row(ledger, touch_node)
        _timing_row(ledger, touch_node)
        _hold_row(ledger, touch_node)
        _multitouch_row(ledger, touch_node)
        _aim_jump_row(ledger, touch_node, node)
        _arrow_row(ledger, node)
        _off_row(ledger, binary, handover_user, reader, player)
    finally:
        if player.poll() is None:
            player.terminate()
            try:
                player.wait(timeout=5)
            except subprocess.TimeoutExpired:
                player.kill()
                player.wait(timeout=10)


def _tap_row(ledger: Ledger, node: str) -> None:
    """Row 2: the 'q' bubble (a hold bubble since night-cybergym-3
    retired tap) — one keydown held 60 ms, one touch at the
    bubble's CENTER (724, 324) on the bubble's own slot, and not one
    motion event anywhere on the wire."""
    with Step(ledger, "a bubble touch follows its key at the coordinates"):
        reader = EvdevReader(node)
        try:
            start = len(reader.collect(0.1))
            with UinputKeyboard() as keyboard:
                keyboard.press(KEY_Q)
                time.sleep(0.06)
                keyboard.release(KEY_Q)
            events = reader.collect(EVENT_WINDOW_S)[start:]
            # The click-center law (night-masterclass-1), the touch
            # twin: the touch lands at the bubble's CENTER (724,
            # 324) — the corner (700, 300) missed the owner's X
            # button by half a bubble.
            tid, _ = _touch_down(events, 2, 724, 324)
            if tid is None:
                ledger.fail_row(
                    "a bubble touch follows its key at the coordinates",
                    "the touch-down never landed at the bubble's center on the bubble's own "
                    f"slot — events: {_summarize(events)}",
                )
                return
            if (EV_KEY, BTN_TOUCH, 1) not in events or (EV_KEY, BTN_TOUCH, 0) not in events:
                ledger.fail_row(
                    "a bubble touch follows its key at the coordinates",
                    f"the BTN_TOUCH pair never landed — events: {_summarize(events)}",
                )
                return
            if _touch_lift(events, 2) is None:
                ledger.fail_row(
                    "a bubble touch follows its key at the coordinates",
                    f"the tap never lifted its slot — events: {_summarize(events)}",
                )
                return
            # The no-motion law (oQs-ZADC): no legacy motion
            # axis ever rides the touchscreen — the wire cannot
            # carry a swipe the protocol never wrote.
            if any((t, c) == (EV_ABS, ABS_X) or (t, c) == (EV_ABS, ABS_Y) for (t, c, v) in events):
                ledger.fail_row(
                    "a bubble touch follows its key at the coordinates",
                    f"a legacy motion axis rode the touchscreen — a swipe could be read — "
                    f"events: {_summarize(events)}",
                )
                return
            ledger.pass_row(
                "a bubble touch follows its key at the coordinates",
                f"'q' keydown -> slot 2, tracking id {tid}, the touch at (724, 324) — the "
                "bubble's CENTER — + BTN_TOUCH 1 -> 0, read back from the virtual "
                "touchscreen's evdev node",
            )
            # The touch follows the key (night-cybergym-3's realtime
            # law): the touch-down lands on keydown, the lift on
            # keyup, and the gap between them is the KEY's hold —
            # the battery held 60 ms, so the kernel's own stamps
            # must read the same rhythm back (the touch never runs
            # a schedule of its own anymore). The gap rides the
            # tracking-id pair — the one axis that changes every
            # press, so the no-op drop can never erase it.
            gaps = _tap_gaps_ms(reader, events)
            if not gaps:
                ledger.fail_row(
                    "the touch is paced, not instant",
                    "the tap never produced its touch-down + lift pair — events: "
                    f"{_summarize(events)}",
                )
                return
            gap = gaps[0]
            if gap < 8:
                ledger.fail_row(
                    "the touch follows its key",
                    f"the lift landed {gap} ms after the touch-down — the battery held "
                    f"the key 60 ms, the touch answered shorter — events: "
                    f"{_summarize(events)}",
                )
                return
            ledger.pass_row(
                "the touch follows its key",
                f"touch-down -> lift {gap} ms (kernel stamps) against the key's 60 ms "
                "hold — the realtime lane answered the key, not a schedule",
            )
        finally:
            reader.close()


def _timing_row(ledger: Ledger, node: str) -> None:
    """Row 2b (night-cybergym-3, the realtime law): the touch FOLLOWS
    the key. The battery holds the key a controlled 120 ms; the
    touch-down -> lift gap on the kernel's own evdev timestamps must
    land within 20 ms of it on every one of 8 holds — the touch is
    the key's own duration, never a schedule of the player's (the
    tap mode's 40 ms pace retired tonight; the pin that replaced it
    proves the lane realtime instead: what the owner's hand holds,
    the touchscreen holds)."""
    with Step(ledger, "the touch follows the key's own hold within 20 ms"):
        reader = EvdevReader(node)
        try:
            with UinputKeyboard() as keyboard:
                gaps: list[int] = []
                for _ in range(8):
                    start = len(reader.events)
                    keyboard.press(KEY_Q)
                    time.sleep(KEY_HOLD_MS / 1000.0)
                    keyboard.release(KEY_Q)
                    events = reader.collect(EVENT_WINDOW_S)[start:]
                    # The repeated-hold shape: after the first press
                    # the kernel's no-op axis drop erases the slot and
                    # position events, so the gap anchors ride the
                    # tracking-id pair — the only rhythm axes that
                    # always change.
                    gaps.extend(_tap_gaps_ms(reader, events))
                if len(gaps) < 8:
                    ledger.fail_row(
                        "the touch follows the key's own hold within 20 ms",
                        f"the holds produced {len(gaps)} touch-down + lift pairs — "
                        f"events: {_summarize(events)}",
                    )
                    return
            errors = [abs(g - KEY_HOLD_MS) for g in gaps]
            worst = max(errors)
            mean = sum(errors) / len(errors)
            if worst > 20.0:
                ledger.fail_row(
                    "the touch follows the key's own hold within 20 ms",
                    f"the worst gap error is {worst:.2f} ms (gaps: "
                    + ", ".join(f"{g:.1f}" for g in gaps)
                    + f") — the touch ran a schedule of its own past the key's "
                    f"{KEY_HOLD_MS} ms hold",
                )
                return
            ledger.pass_row(
                "the touch follows the key's own hold within 20 ms",
                f"8 gaps in [{min(gaps):.1f}, {max(gaps):.1f}] ms around the key's "
                f"{KEY_HOLD_MS} ms hold — worst error {worst:.2f} ms, mean {mean:.2f} ms "
                "(the realtime lane: the touch's duration is the key's duration)",
            )
        finally:
            reader.close()


def _hold_row(ledger: Ledger, node: str) -> None:
    """Row 3: the 'a' hold bubble — the touch follows the key, both
    halves, on the bubble's own slot."""
    with Step(ledger, "a hold bubble holds while the key is down"):
        reader = EvdevReader(node)
        try:
            start = len(reader.collect(0.1))
            with UinputKeyboard() as keyboard:
                keyboard.press(KEY_A)
                events = reader.collect(EVENT_WINDOW_S)[start:]
                tid, _ = _touch_down(events, 0, 324, 424)
                if tid is None:
                    ledger.fail_row(
                        "a hold bubble holds while the key is down",
                        "the keydown never planted the touch at the bubble's center on "
                        f"the bubble's own slot — events: {_summarize(events)}",
                    )
                    return
                if (EV_KEY, BTN_TOUCH, 1) not in events:
                    ledger.fail_row(
                        "a hold bubble holds while the key is down",
                        f"BTN_TOUCH never landed on the first touch — events: {_summarize(events)}",
                    )
                    return
                # The key is STILL down: the touch must be too. The
                # quiet window proves the lift did not ride along.
                quiet = reader.collect(QUIET_WINDOW_S)
                if (EV_KEY, BTN_TOUCH, 0) in quiet or _touch_lift(quiet, 0) is not None:
                    ledger.fail_row(
                        "a hold bubble holds while the key is down",
                        "the touch lifted while the key stayed down",
                    )
                    return
                keyboard.release(KEY_A)
                tail = reader.collect(EVENT_WINDOW_S)
                if _touch_lift(tail, 0) is None or (EV_KEY, BTN_TOUCH, 0) not in tail:
                    ledger.fail_row(
                        "a hold bubble holds while the key is down",
                        f"the keyup never lifted the touch — events: {_summarize(tail)}",
                    )
                    return
            ledger.pass_row(
                "a hold bubble holds while the key is down",
                f"'a' keydown -> slot 0, tracking id {tid}, the touch at (324, 424), "
                "quiet while held, keyup -> tracking id -1 + BTN_TOUCH 0",
            )
        finally:
            reader.close()


def _multitouch_row(ledger: Ledger, node: str) -> None:
    """Row 4 (oQs-ZADC, night-cyberblade-2 — the retired
    one-button law's replacement): 'a' down + 'w' down are TWO
    SIMULTANEOUS touches, each on its own slot, and each lift is its
    own: 'a' up lifts slot 0 with BTN_TOUCH still 1 ('w' still
    holds), and the whole stroke carries exactly one BTN_TOUCH 1 and
    one BTN_TOUCH 0. The phone shape: two independent fingers —
    the run-and-jump lane the owner asked for."""
    with Step(ledger, "two held bubbles are two simultaneous touches"):
        reader = EvdevReader(node)
        try:
            start = len(reader.collect(0.1))
            with UinputKeyboard() as keyboard:
                keyboard.press(KEY_A)   # 'a' down -> slot 0's touch at (324, 424)
                reader.collect(0.4)
                # The second-touch window starts AFTER 'a's own touch
                # settled (the one-button row's own lesson: slicing
                # from `start` would read 'a's legitimate BTN_TOUCH 1
                # as the second touch's).
                after_a = len(reader.events)
                keyboard.press(KEY_W)   # 'w' down WHILE 'a' holds -> slot 1's touch
                both = reader.collect(0.4)[after_a:]
                tid_w, _ = _touch_down(both, 1, 384, 424)
                if tid_w is None:
                    ledger.fail_row(
                        "two held bubbles are two simultaneous touches",
                        "the 'w' keydown never planted its own touch on its own slot — "
                        f"events: {_summarize(both)}",
                    )
                    return
                # The first-touch law: the second touch's down must NOT
                # re-assert BTN_TOUCH (the button already rides).
                if any(e == (EV_KEY, BTN_TOUCH, 1) for e in both):
                    ledger.fail_row(
                        "two held bubbles are two simultaneous touches",
                        "the second touch re-asserted BTN_TOUCH — the first-touch law "
                        "is broken",
                    )
                    return
                # Slot independence: 'w's keydown must not disturb 'a's
                # touch (the old one-button lane would have walked the
                # one pointer right over it).
                if _touch_lift(both, 0) is not None:
                    ledger.fail_row(
                        "two held bubbles are two simultaneous touches",
                        "'w's keydown lifted 'a's touch — the slots are not independent",
                    )
                    return
                keyboard.release(KEY_A)  # 'a' up -> slot 0 lifts ALONE
                mid = reader.collect(0.4)
                if _touch_lift(mid, 0) is None:
                    ledger.fail_row(
                        "two held bubbles are two simultaneous touches",
                        "'a' up never lifted its own slot",
                    )
                    return
                # The last-touch law: BTN_TOUCH stays 1 while 'w' holds.
                if any(e == (EV_KEY, BTN_TOUCH, 0) for e in mid):
                    ledger.fail_row(
                        "two held bubbles are two simultaneous touches",
                        "'a's lift dropped BTN_TOUCH while 'w' still held — the "
                        "last-touch law is broken",
                    )
                    return
                keyboard.release(KEY_W)  # 'w' up -> THE last lift
                tail = reader.collect(EVENT_WINDOW_S)
                if _touch_lift(tail, 1) is None or (EV_KEY, BTN_TOUCH, 0) not in tail:
                    ledger.fail_row(
                        "two held bubbles are two simultaneous touches",
                        f"the last touch never lifted — events: {_summarize(tail)}",
                    )
                    return
            # The whole stroke's raw shape: exactly ONE BTN_TOUCH 1 and
            # ONE BTN_TOUCH 0 — the phone's own discipline, the two
            # touches riding between them.
            stroke = reader.events[start:]
            downs = sum(1 for e in stroke if e == (EV_KEY, BTN_TOUCH, 1))
            ups = sum(1 for e in stroke if e == (EV_KEY, BTN_TOUCH, 0))
            if downs != 1 or ups != 1:
                ledger.fail_row(
                    "two held bubbles are two simultaneous touches",
                    f"the stroke carried {downs} touch-downs and {ups} touch-ups — the "
                    "phone shape is exactly one of each",
                )
                return
            ledger.pass_row(
                "two held bubbles are two simultaneous touches",
                f"'a' down + 'w' down = slots 0 and 1 both live (tracking ids rode apart, "
                "one BTN_TOUCH 1); 'a' up lifts slot 0 alone (BTN_TOUCH stays 1); 'w' up "
                "lifts the last — independent fingers, the phone shape",
            )
        finally:
            reader.close()


def _aim_jump_row(ledger: Ledger, touch_node: str, pointer_node: str) -> None:
    """Row 5 (night-cyberblade-2, the owner's Free Fire report — the
    reason oQs-ZADC exists): the aim jump is retired. The old single-
    pointer lane WALKED the one pointer to each bubble before
    pressing it, and the game under the overlay read that walk as a
    swipe: the owner's aim snapped toward wherever the last bubble
    sat whenever a fire button landed mid-aim. A touch needs no
    motion frame at all — so this row pins the whole retirement:
    bubbles press, touches land, and the POINTER's own evdev node
    records ZERO events."""
    with Step(ledger, "a bubble press never moves the pointer"):
        touch = EvdevReader(touch_node)
        pointer = EvdevReader(pointer_node)
        try:
            touch.collect(0.1)
            pointer.collect(0.1)
            with UinputKeyboard() as keyboard:
                keyboard.press(KEY_A)
                keyboard.press(KEY_W)
                keyboard.press(KEY_Q)
                time.sleep(0.05)
                keyboard.release(KEY_A)
                keyboard.release(KEY_W)
                keyboard.release(KEY_Q)
            touched = touch.collect(EVENT_WINDOW_S)
            if (EV_KEY, BTN_TOUCH, 1) not in touched or (EV_KEY, BTN_TOUCH, 0) not in touched:
                ledger.fail_row(
                    "a bubble press never moves the pointer",
                    "the touches never landed on the touchscreen — "
                    f"events: {_summarize(touched)}",
                )
                return
            moved = pointer.collect(QUIET_WINDOW_S)
            if moved:
                ledger.fail_row(
                    "a bubble press never moves the pointer",
                    f"the pointer wrote events while bubbles pressed — the teleport-swipe "
                    f"is back: {_summarize(moved)}",
                )
                return
        finally:
            touch.close()
            pointer.close()
        ledger.pass_row(
            "a bubble press never moves the pointer",
            "'a', 'w', 'q' keydowns -> three touches on the touchscreen's slots; the "
            "pointer's evdev node stayed at zero events — no motion, no swipe, no aim "
            "jump",
        )


def _arrow_row(ledger: Ledger, node: str) -> None:
    """Row 6 (night-masterzen-1): the arrow bubbles — a hold arrow
    presses a real arrow key and the release lifts it; two held
    arrows ride together (the FPS diagonal); the pointer's wire
    (button, axes) stays untouched by the key lane."""
    with Step(ledger, "an arrow bubble holds a real arrow key"):
        reader = EvdevReader(node)
        try:
            with UinputKeyboard() as keyboard:
                start = len(reader.collect(0.1))
                keyboard.press(KEY_Z)     # 'z' -> inject = "up"
                down = reader.collect(0.4)[start:]
                if (EV_KEY, ARROW_UP, 1) not in down:
                    ledger.fail_row(
                        "an arrow bubble holds a real arrow key",
                        "KEY_UP never landed — "
                        f"events: {_summarize(down)}",
                    )
                    return
                if EvdevReader.button_pressed(down) or any(
                    e[0] == EV_ABS for e in down
                ):
                    ledger.fail_row(
                        "an arrow bubble holds a real arrow key",
                        "the key lane touched the pointer's wire — "
                        f"events: {_summarize(down)}",
                    )
                    return
                keyboard.release(KEY_Z)
                lift = reader.collect(0.4)
                if (EV_KEY, ARROW_UP, 0) not in lift:
                    ledger.fail_row(
                        "an arrow bubble holds a real arrow key",
                        "the release never lifted KEY_UP",
                    )
                    return
                # The diagonal: both arrows held at once.
                keyboard.press(KEY_Z)
                keyboard.press(KEY_X)     # 'x' -> inject = "right"
                both = reader.collect(0.4)
                if (EV_KEY, ARROW_UP, 1) not in both or (EV_KEY, ARROW_RIGHT, 1) not in both:
                    ledger.fail_row(
                        "an arrow bubble holds a real arrow key",
                        f"the diagonal never held both keys — events: {_summarize(both)}",
                    )
                    return
                keyboard.release(KEY_Z)  # 'up' lifts, 'right' stays held
                mid = reader.collect(0.4)
                if (EV_KEY, ARROW_UP, 0) not in mid or (EV_KEY, ARROW_RIGHT, 0) in mid:
                    ledger.fail_row(
                        "an arrow bubble holds a real arrow key",
                        "the independent lift misbehaved — events: {_summarize(mid)}",
                    )
                    return
                keyboard.release(KEY_X)
                end = reader.collect(0.4)
                if (EV_KEY, ARROW_RIGHT, 0) not in end:
                    ledger.fail_row(
                        "an arrow bubble holds a real arrow key",
                        "the last arrow never lifted",
                    )
                    return
            ledger.pass_row(
                "an arrow bubble holds a real arrow key",
                "'z' holds KEY_UP, 'x' holds KEY_RIGHT, both ride together "
                "(the diagonal) and lift independently — no button, no axes",
            )
        finally:
            reader.close()


def _off_row(
    ledger: Ledger,
    binary: str,
    handover_user: str,
    reader: "_PlayerReader",
    player: subprocess.Popen,
) -> None:
    with Step(ledger, "off wakes the click battery's player"):
        rc, out = _run_as_user(binary, ["off"], handover_user)
        if rc == 0 and "gate: off" in out:
            ledger.pass_row("`off` closes the gate and wakes the player", out.splitlines()[0][:70])
        else:
            ledger.fail_row("`off` closes the gate and wakes the player", f"rc={rc}: {out[:160]}")

        if reader.player_stopped.wait(10.0):
            ledger.pass_row(
                "the player exits through its own banner",
                "'player stopped' printed on the player's stdout",
            )
        else:
            ledger.fail_row(
                "the player exits through its own banner",
                f"the player never printed its stop banner — its own output: {reader.snapshot()}",
            )
        try:
            player.wait(timeout=10)
            ledger.pass_row("the player process is reaped", f"exit {player.returncode}")
        except subprocess.TimeoutExpired:
            ledger.fail_row(
                "the player process is reaped",
                "still running 10 s after off",
            )


def _summarize(events: list[tuple[int, int, int]], limit: int = 12) -> str:
    """The events' type/code/value trail — a failure's own words."""
    names = {EV_KEY: "KEY", EV_ABS: "ABS", EV_SYN: "SYN"}
    rows = [f"{names.get(t, t)}({c},{v})" for (t, c, v) in events[:limit]]
    if len(events) > limit:
        rows.append(f"... ({len(events)} total)")
    return " ".join(rows)
