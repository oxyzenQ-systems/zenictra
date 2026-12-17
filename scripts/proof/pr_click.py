# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The click battery (night-vision-1): key -> tap -> player -> CLICK.

The macro engine's whole pipeline, proven end to end on a REAL
kernel with a REAL compositor session: a physical key is injected
through one uinput keyboard, the fentry tap observes it, the player
maps it to its configured bubble, and zenictra's own virtual pointer
(`/dev/uinput`, the ydotool shape) emits the absolute-motion and
button events the bubble's coordinates name. The proof READS THOSE
EVENTS BACK from the virtual pointer's evdev node — the injection
lane's own output, byte for byte, not a screenshot of a hope.

The proof config (PROOF_CONFIG, written to a battery-owned
XDG_CONFIG_HOME): an 'a' hold bubble at (300, 400), a 'w' hold
bubble at (360, 400), and a 'q' tap bubble at (700, 300) — three
bubbles whose coordinates, modes, and behaviors the assertions
below pin exactly.

What this battery proves, in order:

  1. zenictra's virtual pointer exists (the kernel device, named
     zenictra-virtual-pointer, lives while the player lives);
  2. a tap bubble clicks: the 'q' keydown produces ABS_X=700,
     ABS_Y=300, BTN_LEFT 1, BTN_LEFT 0 — one click at the bubble;
  2b. THE PRECISE WAIT (night-masterzen-4, the owner's gaming
     ask): the press-to-release gap on the kernel's own evdev
     timestamps lands within 2 ms of the schedule's 40 ms hold on
     every one of 8 taps — the nanosecond clock
     (clock_nanosleep TIMER_ABSTIME + a 200 us busy-spin tail)
     holds the click's shape under a shared runner's jitter;
  3. a hold bubble holds: the 'a' keydown produces BTN_LEFT 1 at
     (300, 400), NO release while the key stays down, and the
     release rides the keyup;
  4. the one-button law AND the drag law: 'a' down + 'w' down walks
     a PURE AIM (the X axis reaches the 'w' bubble's center, and NOT
     one more BTN_LEFT 1 rides the wire — Y already sits at the
     center and the kernel drops the no-op axis write) + 'a' up
     keeps the button down (the LAST held key lifts the button) —
     'w' up is the release that lands, and the whole stroke carries
     exactly one press and one release on the wire: a human drag;
  4b. the one-button law WIDENED (night-masterzen-3, the owner's
     stuck knight): a TAP keydown mid-hold ('a' down, then the tap
     bubble 'q') is a pure aim too — no BTN event on the wire
     while the drag holds the button, the aim walks to the tap
     bubble's center, and the hold's own keyup releases. The first
     draft let the tap interleave its full click (BTN 1 ... BTN 1
     BTN 0 — the double-down an engine chokes on) and the owner's
     knight stuck on its second move until a real click on the
     piece reset the game;
  5. the grab-jitter law (night-masterzen-1): a second grab at the
     SAME pixel still carries motion ahead of its down (X jitters
     323 and back, Y's no-op stays dropped) — the owner's stuck
     reverse-drag named the no-motion down as the shape a game
     engine refuses;
  6. the arrow bubbles (night-masterzen-1): a hold arrow presses a
     real arrow key and the release lifts it, two held arrows ride
     together (the FPS diagonal) and lift independently, and the
     key lane never touches the pointer's wire (no button, no
     axes);
  7. `off` wakes the player and it exits clean through its own
     banner; detach leaves no residue.

What this battery cannot prove and does not claim: the compositor's
consumption of the injected pointer (the desktop moving the cursor
to (700, 300) and clicking there is compositor-standard behavior —
the owner's KDE desktop acceptance owns that verdict), and the KDE
KWin compositor itself (sway is the proof seat; the layer-shell
protocol is the shared contract).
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
from pr_tap import _run, _run_as_user  # noqa: E402
from pr_window import (  # noqa: E402
    _env_user,
    _wait_display,
    _PlayerReader,
)

# linux/input-event-codes.h / linux/uinput.h — the ABI the reader
# walks. EV_ABS is the READER's own constant (the click's aim half,
# mouse-only); pr_inject carries only the writer's shared half —
# EV_KEY, EV_SYN, SYN_REPORT, the frame vocabulary both directions
# speak (the import the first M2 push forgot to re-check when the
# writer's module was trimmed).
EV_ABS = 0x03
ABS_X = 0x00
ABS_Y = 0x01
BTN_LEFT = 0x110

# The 64-bit C layout of `struct input_event`: a 16-byte timeval
# (zeroed by uinput writers), u16 type, u16 code, i32 value — 24
# bytes, no padding.
INPUT_EVENT = struct.Struct("llHHi")

# The virtual pointer's kernel name (src/inject.rs DEVICE_NAME — the
# same string the injector writes into its setup).
POINTER_NAME = "zenictra-virtual-pointer"

# The proof config: three bubbles, fixed homes, both modes. The
# coordinates sit well inside the proof seat's 1280x720 output.
PROOF_CONFIG = """\
# zenictra proof config (night-vision-1): the click battery's fixed
# layout. Written by the battery, never by hand.

[global]
opacity = 0.9
gradient_start = "#a855f7"
gradient_end = "#808080"
size_px = 48

[[bubbles]]
key = "a"
x = 300
y = 400
mode = "hold"

[[bubbles]]
key = "w"
x = 360
y = 400
mode = "hold"

[[bubbles]]
key = "q"
x = 700
y = 300
mode = "tap"

[[bubbles]]
key = "z"
x = 500
y = 500
mode = "hold"
inject = "up"

[[bubbles]]
key = "x"
x = 560
y = 500
mode = "hold"
inject = "right"
"""

# The evdev keycode map the assertions ride (linux/input-event-codes.h).
KEY_A = 30
# The click schedule's hold pause (mirrors inject.rs's CLICK_HOLD_MS
# — the timing row's target).
CLICK_HOLD_MS = 40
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


def _find_pointer_node(timeout: float = 15.0) -> str | None:
    """The evdev node of zenictra's virtual pointer: the device list
    is polled until the player's uinput device registers (instant in
    practice; CI-generous by contract)."""
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        node = _scan_once()
        if node is not None:
            return node
        time.sleep(0.1)
    return None


def _scan_once() -> str | None:
    try:
        text = open("/proc/bus/input/devices").read()
    except OSError:
        return None
    name_line = None
    for line in text.splitlines():
        if line.startswith("N: Name="):
            name_line = line
        elif line.startswith("H: Handlers=") and name_line is not None:
            if POINTER_NAME in name_line:
                for token in line.split():
                    if token.startswith("event"):
                        return f"/dev/input/{token}"
            name_line = None
    return None


class PointerReader:
    """A raw evdev reader on the virtual pointer's node: events land
    in a list, assertions scan them. Root-gated (the battery runs on
    the root lane)."""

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
        return PointerReader.has_button(events, 1)

    @staticmethod
    def button_released(events: list[tuple[int, int, int]]) -> bool:
        return PointerReader.has_button(events, 0)

    @staticmethod
    def motion(events: list[tuple[int, int, int]]) -> tuple[int, int] | None:
        x = next((v for (t, c, v) in events if (t, c) == (EV_ABS, ABS_X)), None)
        y = next((v for (t, c, v) in events if (t, c) == (EV_ABS, ABS_Y)), None)
        if x is None or y is None:
            return None
        return x, y


def battery(ledger: Ledger, binary: str, handover_user: str, sway_conf: str) -> None:
    with Step(ledger, "the click battery plants the tap"):
        rc, out = _run(binary, ["attach"], sudo_user=handover_user)
        if not (rc == 0 and "tap attached" in out):
            ledger.fail_row("the click battery plants the tap", f"rc={rc}: {out[:200]}")
            return

        workdir = tempfile.mkdtemp(prefix="zenclick-")
        runtime_dir = os.path.join(workdir, "run")
        config_dir = os.path.join(workdir, "config")
        os.mkdir(runtime_dir)
        os.mkdir(config_dir)
        os.makedirs(os.path.join(config_dir, "zenictra"))
        config_path = os.path.join(config_dir, "zenictra", "zenictra.toml")
        with open(config_path, "w") as fh:
            fh.write(PROOF_CONFIG)
        os.chmod(config_path, 0o600)
        subprocess.run(
            ["chown", "-R", handover_user, workdir], check=True, timeout=15
        )
        os.chmod(runtime_dir, 0o700)

        # The uinput grant: on the owner's desktop this is the
        # documented `uinput` group membership; on the proof lane the
        # same access rides the mode bit (root's own grant, named in
        # the ledger — the player's injector refusal is the honest
        # alternative and it must not fire here).
        try:
            os.chmod("/dev/uinput", 0o666)
            ledger.info("the uinput grant", "/dev/uinput opened to the player (the CI \
                        shape of the desktop's udev uaccess rule)")
        except OSError as exc:
            ledger.fail_row("the uinput grant", f"chmod /dev/uinput failed: {exc}")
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
            "the gate-on banner arrived; three bubbles live at their proof coordinates",
        )

        with Step(ledger, "zenictra's virtual pointer exists"):
            node = _find_pointer_node()
            if node is None:
                ledger.fail_row(
                    "zenictra's virtual pointer exists",
                    "no zenictra-virtual-pointer device appeared in /proc/bus/input/devices "
                    "within 15 s — the player's own output: "
                    f"{reader.snapshot()}",
                )
                return
            ledger.pass_row(
                "zenictra's virtual pointer exists",
                f"the kernel device registered at {node}",
            )

        _tap_row(ledger, node)
        _timing_row(ledger, node)
        _hold_row(ledger, node)
        _one_button_row(ledger, node)
        _tap_mid_hold_row(ledger, node)
        _grab_jitter_row(ledger, node)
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
    """Row 2: the 'q' tap bubble — one keydown, one click at
    (700, 300)."""
    with Step(ledger, "a tap bubble clicks at its coordinates"):
        reader = PointerReader(node)
        try:
            start = len(reader.collect(0.1))
            with UinputKeyboard() as keyboard:
                keyboard.press(KEY_Q)
            events = reader.collect(EVENT_WINDOW_S)[start:]
            motion = PointerReader.motion(events)
            # The click-center law (night-masterclass-1): the aim
            # point is the bubble's CENTER (724, 324) — the corner
            # (700, 300) missed the owner's X button by half a bubble.
            if motion != (724, 324):
                ledger.fail_row(
                    "a tap bubble clicks at its coordinates",
                    f"the motion to the bubble's center never landed (got {motion}) — "
                    f"events: {_summarize(events)}",
                )
                return
            if not (PointerReader.button_pressed(events) and PointerReader.button_released(events)):
                ledger.fail_row(
                    "a tap bubble clicks at its coordinates",
                    f"the press+release pair never landed — events: {_summarize(events)}",
                )
                return
            ledger.pass_row(
                "a tap bubble clicks at its coordinates",
                "'q' keydown -> ABS(724, 324) — the bubble's CENTER — + BTN_LEFT 1 -> 0, "
                "read back from the virtual pointer's evdev node",
            )
            # The click schedule (night-masterclass-2): the aim lands,
            # the pointer settles, the press lands, the button is
            # held, the release lands. The kernel's own stamps prove
            # the two pauses — a zero-length click is the shape the
            # owner's browser and IDE did not take smoothly. The floors
            # sit under the schedule's constants on purpose (a stamp
            # rounds down to whole milliseconds).
            aim_to_press = reader.gap_ms(events, (EV_ABS, ABS_Y, 324), (EV_KEY, BTN_LEFT, 1))
            press_to_release = reader.gap_ms(events, (EV_KEY, BTN_LEFT, 1), (EV_KEY, BTN_LEFT, 0))
            if aim_to_press is None or aim_to_press < 8:
                ledger.fail_row(
                    "the tap is paced, not instant",
                    f"the press landed {aim_to_press} ms after the aim frame — "
                    f"events: {_summarize(events)}",
                )
                return
            if press_to_release is None or press_to_release < 20:
                ledger.fail_row(
                    "the tap is paced, not instant",
                    f"the release landed {press_to_release} ms after the press — "
                    f"events: {_summarize(events)}",
                )
                return
            ledger.pass_row(
                "the tap is paced, not instant",
                f"aim -> press {aim_to_press} ms, press -> release {press_to_release} ms "
                "(kernel stamps) — the aim settles and the button is held before it lifts",
            )
        finally:
            reader.close()


def _timing_row(ledger: Ledger, node: str) -> None:
    """Row 2b (night-masterzen-4, the owner's gaming ask): the
    precise wait. The click schedule's hold pause is 40 ms; the
    press-to-release gap on the kernel's own evdev timestamps must
    land within 2 ms of it on every tap — the old millisecond
    `thread::sleep` wandered with the scheduler, and the gaming
    lane (the owner's PUBG/FF/Dota/PB depth testing) asked for
    the nanosecond clock: clock_nanosleep to the absolute
    deadline, then a busy spin over the last 200 us."""
    with Step(ledger, "the precise wait lands the hold gap within 2 ms"):
        reader = PointerReader(node)
        try:
            with UinputKeyboard() as keyboard:
                gaps = []
                for _ in range(8):
                    start = len(reader.events)
                    keyboard.press(KEY_Q)
                    events = reader.collect(EVENT_WINDOW_S)[start:]
                    gap = reader.gap_ms(
                        events, (EV_KEY, BTN_LEFT, 1), (EV_KEY, BTN_LEFT, 0)
                    )
                    if gap is None:
                        ledger.fail_row(
                            "the precise wait lands the hold gap within 2 ms",
                            "a tap never produced its press+release pair",
                        )
                        return
                    gaps.append(gap)
            errors = [abs(g - CLICK_HOLD_MS) for g in gaps]
            worst = max(errors)
            mean = sum(errors) / len(errors)
            if worst > 2.0:
                ledger.fail_row(
                    "the precise wait lands the hold gap within 2 ms",
                    f"the worst gap error is {worst:.2f} ms (gaps: "
                    + ", ".join(f"{g:.1f}" for g in gaps)
                    + ") — the wait wandered past the pin",
                )
                return
            ledger.pass_row(
                "the precise wait lands the hold gap within 2 ms",
                f"8 gaps in [{min(gaps):.1f}, {max(gaps):.1f}] ms around "
                f"{CLICK_HOLD_MS} ms — worst error {worst:.2f} ms, mean {mean:.2f} ms "
                "(clock_nanosleep + the 200 us spin tail)",
            )
        finally:
            reader.close()


def _hold_row(ledger: Ledger, node: str) -> None:
    """Row 3: the 'a' hold bubble — the button follows the key, both
    halves."""
    with Step(ledger, "a hold bubble holds while the key is down"):
        reader = PointerReader(node)
        try:
            start = len(reader.collect(0.1))
            with UinputKeyboard() as keyboard:
                keyboard.press(KEY_A)
                events = reader.collect(EVENT_WINDOW_S)[start:]
                if not PointerReader.button_pressed(events):
                    ledger.fail_row(
                        "a hold bubble holds while the key is down",
                        "the keydown never pressed the button — "
                        f"events: {_summarize(events)}",
                    )
                    return
                if PointerReader.motion(events) != (324, 424):
                    ledger.fail_row(
                        "a hold bubble holds while the key is down",
                        f"the motion to the bubble's center never landed — events: "
                        f"{_summarize(events)}",
                    )
                    return
                # The key is STILL down: the button must be too. The
                # quiet window proves the release did not ride along.
                quiet = reader.collect(QUIET_WINDOW_S)
                if PointerReader.button_released(quiet):
                    ledger.fail_row(
                        "a hold bubble holds while the key is down",
                        "the button released while the key stayed down",
                    )
                    return
                keyboard.release(KEY_A)
                tail = reader.collect(EVENT_WINDOW_S)
                if not PointerReader.button_released(tail):
                    ledger.fail_row(
                        "a hold bubble holds while the key is down",
                        "the keyup never released the button — "
                        f"events: {_summarize(tail)}",
                    )
                    return
            ledger.pass_row(
                "a hold bubble holds while the key is down",
                "'a' keydown -> BTN_LEFT 1 at (300, 400), quiet while held, "
                "keyup -> BTN_LEFT 0",
            )
        finally:
            reader.close()


def _one_button_row(ledger: Ledger, node: str) -> None:
    """Row 4: the one-button law AND the drag law — the LAST held
    key lifts the button, and a keydown while the button is held is
    a pure aim (the raw shape is a human drag: one down, motions,
    one up)."""
    with Step(ledger, "one virtual button: the last held key lifts it"):
        reader = PointerReader(node)
        try:
            start = len(reader.collect(0.1))
            with UinputKeyboard() as keyboard:
                keyboard.press(KEY_A)   # 'a' down  -> button down at (300, 400)
                reader.collect(0.4)
                # The walk window starts AFTER 'a's own press settled:
                # slicing from `start` would read 'a's legitimate
                # BTN_LEFT 1 as the walk's (the first CI run of this
                # row failed exactly there — the false positive both
                # arches named identically).
                after_a = len(reader.events)
                keyboard.press(KEY_W)   # 'w' down  -> the walk aims at (360, 400)
                walked = reader.collect(0.4)[after_a:]
                # The drag law (night-masterclass-5): 'w' down while
                # 'a' holds the button must be a PURE AIM — the motion
                # lands, and NOT one more BTN_LEFT 1 rides the wire
                # (a double-down is the shape a game engine chokes on;
                # the raw bytes are what the reader proves with).
                if PointerReader.button_pressed(walked):
                    ledger.fail_row(
                        "one virtual button: the last held key lifts it",
                        "the 'w' keydown emitted a second BTN_LEFT 1 while the "
                        "button was already held — the walk must be a pure aim",
                    )
                    return
                # The walk's motion: X reaches the 'w' bubble's center
                # (384). Y needs no event of its own — it already sits
                # at 424 from the grab's own frame, and the kernel's
                # input core DROPS a no-op axis write (the second CI
                # round named exactly that: the walk carried ABS_X
                # only). A kernel that DID forward the unchanged Y
                # must say 424; either way the pointer sits at the
                # 'w' center when the release lands.
                walk_x = next(
                    (v for (t, c, v) in walked if (t, c) == (EV_ABS, ABS_X)), None
                )
                walk_y = [v for (t, c, v) in walked if (t, c) == (EV_ABS, ABS_Y)]
                if walk_x != 384 or any(v != 424 for v in walk_y):
                    ledger.fail_row(
                        "one virtual button: the last held key lifts it",
                        "the walk never aimed at the 'w' bubble's center — "
                        f"events: {_summarize(walked)}",
                    )
                    return
                keyboard.release(KEY_A) # 'a' up    -> the button STAYS down
                quiet = reader.collect(QUIET_WINDOW_S)
                if PointerReader.button_released(quiet):
                    ledger.fail_row(
                        "one virtual button: the last held key lifts it",
                        "'a' up released the button while 'w' stayed down",
                    )
                    return
                keyboard.release(KEY_W) # 'w' up    -> THE release
                tail = reader.collect(EVENT_WINDOW_S)
                if not PointerReader.button_released(tail):
                    ledger.fail_row(
                        "one virtual button: the last held key lifts it",
                        "'w' up (the last held key) never released the button",
                    )
                    return
            # The whole stroke's raw shape: exactly ONE button press
            # and ONE release — a human drag on the wire.
            stroke = reader.events[start:]
            presses = sum(1 for e in stroke if e == (EV_KEY, BTN_LEFT, 1))
            releases = sum(1 for e in stroke if e == (EV_KEY, BTN_LEFT, 0))
            if presses != 1 or releases != 1:
                ledger.fail_row(
                    "one virtual button: the last held key lifts it",
                    f"the stroke carried {presses} presses and {releases} releases — "
                    "a human drag is exactly one of each",
                )
                return
            ledger.pass_row(
                "one virtual button: the last held key lifts it",
                "'a' down + 'w' walks a pure aim (X 384 — Y already 424, the "
                "kernel drops the no-op axis write) + 'a' up keeps the "
                "button; 'w' up releases — one down, motions, one up on the wire",
            )
        finally:
            reader.close()


def _tap_mid_hold_row(ledger: Ledger, node: str) -> None:
    """Row 4b (night-masterzen-3): the one-button law widened — a
    TAP keydown while a hold drag holds the button is a PURE AIM
    too. The first draft let the tap interleave its full click and
    the wire carried BTN 1 ... BTN 1 BTN 0 while the drag held the
    button — the double-down an engine chokes on: the owner's
    knight stuck on its second move until a real click on the piece
    reset the game."""
    with Step(ledger, "a tap keydown mid-hold is a pure aim"):
        reader = PointerReader(node)
        try:
            start = len(reader.collect(0.1))
            with UinputKeyboard() as keyboard:
                keyboard.press(KEY_A)   # 'a' down -> the button down at its center
                reader.collect(0.4)
                # The tap window starts AFTER 'a's own press settled
                # (the one-button row's own lesson).
                after_a = len(reader.events)
                keyboard.press(KEY_Q)   # 'q' down (a TAP bubble) mid-hold
                tapped = reader.collect(0.4)[after_a:]
                if any((t, c) == (EV_KEY, BTN_LEFT) for (t, c, v) in tapped):
                    ledger.fail_row(
                        "a tap keydown mid-hold is a pure aim",
                        "the 'q' keydown emitted BTN_LEFT while the hold drag held "
                        "the button — the tap's click is impossible while the button "
                        "is down; only the aim may ride",
                    )
                    return
                # The aim walks to the tap bubble's center (724, 324).
                walk_x = next(
                    (v for (t, c, v) in tapped if (t, c) == (EV_ABS, ABS_X)), None
                )
                if walk_x != 724:
                    ledger.fail_row(
                        "a tap keydown mid-hold is a pure aim",
                        f"the walk never aimed at the 'q' bubble's center — "
                        f"events: {_summarize(tapped)}",
                    )
                    return
                keyboard.release(KEY_A)  # 'a' up -> THE release (the tap never owned it)
                tail = reader.collect(EVENT_WINDOW_S)
                if not PointerReader.button_released(tail):
                    ledger.fail_row(
                        "a tap keydown mid-hold is a pure aim",
                        "'a' up never released the button — the tap keydown must "
                        "never own it",
                    )
                    return
            # The whole stroke: exactly ONE press and ONE release.
            stroke = reader.events[start:]
            presses = sum(1 for e in stroke if e == (EV_KEY, BTN_LEFT, 1))
            releases = sum(1 for e in stroke if e == (EV_KEY, BTN_LEFT, 0))
            if presses != 1 or releases != 1:
                ledger.fail_row(
                    "a tap keydown mid-hold is a pure aim",
                    f"the stroke carried {presses} presses and {releases} releases — "
                    "a human drag is exactly one of each",
                )
                return
            ledger.pass_row(
                "a tap keydown mid-hold is a pure aim",
                "'a' down holds the button; 'q' down (a TAP bubble) walks a pure aim "
                "to (724, 324) with NO BTN event on the wire; 'a' up releases — "
                "one down, motions, one up, exactly as a human drag",
            )
        finally:
            reader.close()


def _grab_jitter_row(ledger: Ledger, node: str) -> None:
    """Row 5 (night-masterzen-1): the grab-jitter law — the second
    grab at the SAME pixel still carries motion ahead of its down.
    The owner's stuck reverse-drag named the shape: a down with no
    fresh pointermove since the last up is what a human never
    produces (the kernel drops a no-op axis write), and chess engines
    refuse to move on it."""
    with Step(ledger, "a same-position grab still carries motion"):
        reader = PointerReader(node)
        try:
            with UinputKeyboard() as keyboard:
                keyboard.press(KEY_A)    # the grab at the 'a' center
                reader.collect(0.4)
                keyboard.release(KEY_A)  # the drop — the pointer stays
                after_up = len(reader.events)
                keyboard.press(KEY_A)    # the REVERSE grab: same pixel
                window = reader.collect(0.4)[after_up:]
            down = (EV_KEY, BTN_LEFT, 1)
            if down not in window:
                ledger.fail_row(
                    "a same-position grab still carries motion",
                    "the second grab never pressed the button",
                )
                return
            # The jitter: X moves one pixel and back (both frames the
            # kernel forwards), Y was already correct and never rides
            # (the no-op axis drop). The down must land AFTER the
            # motion — the settle a human hand makes.
            if (EV_ABS, ABS_X, 323) not in window or (EV_ABS, ABS_X, 324) not in window:
                ledger.fail_row(
                    "a same-position grab still carries motion",
                    f"the jitter never landed — events: {_summarize(window)}",
                )
                return
            down_at = window.index(down)
            if not any(i < down_at for i, e in enumerate(window) if e[0] == EV_ABS):
                ledger.fail_row(
                    "a same-position grab still carries motion",
                    "the down preceded the motion — the wire is a no-motion press",
                )
                return
            if any(e[0] == EV_ABS and e[1] == ABS_Y for e in window):
                ledger.fail_row(
                    "a same-position grab still carries motion",
                    "a Y event rode the jitter — the kernel drops the no-op axis",
                )
                return
            ledger.pass_row(
                "a same-position grab still carries motion",
                "the second grab jitters X 324 -> 323 -> 324 ahead of the down "
                "(Y already 424, no-op dropped) — every down rides fresh motion",
            )
        finally:
            reader.close()


def _arrow_row(ledger: Ledger, node: str) -> None:
    """Row 6 (night-masterzen-1): the arrow bubbles — a hold arrow
    presses a real arrow key and the release lifts it; two held
    arrows ride together (the FPS diagonal); the pointer's wire
    (button, axes) stays untouched by the key lane."""
    with Step(ledger, "an arrow bubble holds a real arrow key"):
        reader = PointerReader(node)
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
                if PointerReader.button_pressed(down) or any(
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
