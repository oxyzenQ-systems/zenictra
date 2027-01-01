# SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The tornado drill (night-frontier-Z12).

The zero-drop law's DIRTY half, drilled live. The law has two
halves: the burst half (arithmetic — the ring holds the whole
demand, kani-proven) and the sustained half (the counted ledger
plus the anti-tornado resync, night-masterzen-4). The clean half
is drilled everywhere (the survival battery's flat ledger through
churn and S3); the dirty half — the player stalled past the ring's
capacity, the ledger growing, the resync lifting everything held,
the desktop NOT dragged — had never been drilled with intent. The
one live drop the estate ever observed was an accident (the 6.8
leg's 214 under an unpaced injector), and the resync's own words
were never judged on the wire.

The drill, one player, one window:

  1. A REAL held finger AND a REAL held arrow: KEY_LEFT down
     (the left bubble — the click inject, the default) presses the
     finger (BTN_TOUCH 1 on the virtual touchscreen's own wire,
     EVIOCGKEY on the node's fd), and KEY_Z down (the z bubble
     carries inject = "left") holds a real arrow on the pointer's
     own wire — the exact desktop-drag state the resync exists to
     lift. The witnesses that what follows is lifted was genuinely
     held. (The coordinates sit inside the seat's 1280x720 output —
     the first live round's 1920x1200-scaled positions put a
     bubble's center past the seat's edge, and the player named the
     refusal.)
  2. The stall: the player's OWN pid (read from the control map's
     PLAYER_PID slot — the product's contract, the same lane `off`
     rides) takes SIGSTOP; the held finger stays on the wire
     (the kernel's device state persists while the owner is
     stopped).
  3. The storm: full-speed press/release PAIRS through the real tap
     while the consumer is stopped — the ring fills (2730 records by
     the single-sourced arithmetic), the reservation fails, the tap
     COUNTS the drop in the overflow ledger. The loop stops at the
     first growth (the drill wants one counted overflow, not a
     flood). The pairs balance: an unpaired storm keydown would
     replay a held state after the resync — the first live round read
     exactly that.
  4. The resync: SIGCONT; the player's loop reads the grown
     ledger and lifts EVERYTHING (the anti-tornado resync's own
     words on its stdout). The backlog's own records drain first
     (the stopped consumer's whole ring echoes letter by letter);
     then both wires are judged flat — the touchscreen's BTN_TOUCH
     0, the pointer's held arrow released.
  5. The recovery: a fresh arrow press after the resync lands its
     own down/up on the wire — the player answers, not merely
     lifted.

The honest rows, and what the drill refuses to fake: the drill
runs a stopped consumer on purpose — the drops are the kernel's
own backpressure, the construction's own arithmetic (the storm's
demand past the derived capacity); a drill that cannot make the
ledger grow is the instrument's own red, never a pass. The wire
judge is the touchscreen's BTN_TOUCH bit read through EVIOCGKEY,
never a claim about the desktop.
"""

from __future__ import annotations

import ctypes
import fcntl
import os
import signal
import subprocess
import sys
import time

sys.dont_write_bytecode = True

_REPO_ROOT = os.path.dirname(
    os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
)

_PROOF_DIR = os.path.join(_REPO_ROOT, "scripts", "proof")
if _PROOF_DIR not in sys.path:
    sys.path.insert(0, _PROOF_DIR)

from pr_click import BTN_TOUCH, _find_node  # noqa: E402
from pr_inject import UinputKeyboard, _letter_codes  # noqa: E402
from pr_tap import plant_settings  # noqa: E402
from pr_window import _PlayerReader  # noqa: E402
from sm_latency import _restore_config  # noqa: E402
from sm_report import Ledger, Step  # noqa: E402
from sm_storm import _ring_capacity  # noqa: E402
from sm_survival import _read_control_slot, _read_dropped  # noqa: E402

# The drill's storm bound: full-speed presses while the consumer is
# stopped; the loop STOPS at the ledger's first growth, and this
# bound only names the pathological shape (a tap that never drops —
# the instrument's own red, never a silent pass). The ring's
# capacity is 2730 records = 1365 presses; the bound is the
# capacity's own arithmetic with the margin named.
_STORM_MAX_PRESSES = 4000

# The player's pid slot in the control map (ebpf/src/main.rs
# control_slots::PLAYER_PID = 1 — the same lane `off` wakes).
_PID_SLOT = 1

# The held-key witnesses: EVIOCGKEY(96) — the key-state bitmap over
# the device's own fd (BTN_TOUCH is bit 330: byte 41, bit 2).
_KEY_BITMAP_BYTES = 96
_EVIOCGKEY = (0x80000000 | (_KEY_BITMAP_BYTES << 16) | (0x45 << 8) | 0x18)

# The held key must be an ARROW: the drill's OWN layout (planted
# below) puts arrow bubbles on the four arrow keys and nothing on a
# letter, so a letter press touches nothing (the product's default
# is the a/b/c pointer row since night-cybermaster-7 — the drill
# plants its own arrow layout for exactly this reason). The drill
# holds KEY_LEFT (its bubble's finger on
# the touchscreen AND the arrow it injects on the pointer — the exact
# desktop-drag state the anti-tornado resync exists to lift), and the
# recovery rides KEY_UP.
_ARROW_LEFT = 105  # KEY_LEFT
_ARROW_UP = 103    # KEY_UP
_ARROW_RIGHT = 106  # KEY_RIGHT
_ARROW_DOWN = 108   # KEY_DOWN

# The drill's OWN injector: the battery's shared UinputKeyboard
# declares the letter domain only (pr_inject's default keybits), and
# the input core silently drops a write for an undeclared key — the
# drill's first two live rounds pressed arrows into that silence. The
# drill's device declares the letters AND the four arrows (the whole
# 50-key domain it touches), its own device for its own window.
_DRILL_KEYBITS = _letter_codes() + [
    _ARROW_UP, _ARROW_LEFT, _ARROW_RIGHT, _ARROW_DOWN,
]

# The resync's own words (src/commands/player_feed.rs's resync line —
# the player announces the lift itself; the drill waits on the
# announcement AND judges the wire).
_RESYNC_WORDS = "anti-tornado resync"

# The drill's OWN layout (the latency battery's plant/restore
# discipline): the seat's shared config home at the drill's point is
# the render metrics' MASS_CONFIG (the qwert letters — no arrow
# bubbles), so a held arrow would touch nothing. The drill plants the
# default config's four arrow bubbles (src/config/mutate.rs
# default_config — the movement square), runs its window, and
# restores the engine's contract layout after — both directions,
# the same law the latency battery rides.
# The drill's layout: the four arrow bubbles (the click inject, the
# default — a held arrow key holds a real finger) and one letter
# bubble carrying an arrow INJECT (the 'z' bubble injects LEFT — the
# desktop-drag state on the pointer). The coordinates sit well inside
# the headless seat's 1280x720 output: the first live round's default
# positions (scaled for 1920x1200) put a bubble's center at y=744,
# past the seat's own 719 edge — the player named it ("a bubble sits
# beyond the session's output size") and the touch never pressed.
_DRILL_CONFIG = (
    '[[bubbles]]\nkey = "up"\nx = 400\ny = 250\n\n'
    '[[bubbles]]\nkey = "left"\nx = 300\ny = 350\n\n'
    '[[bubbles]]\nkey = "down"\nx = 400\ny = 450\n\n'
    '[[bubbles]]\nkey = "right"\nx = 500\ny = 350\n\n'
    '[[bubbles]]\nkey = "z"\nx = 600\ny = 350\ninject = "left"\n\n'
)

# The held keys: KEY_LEFT holds the left bubble's FINGER (the click
# inject), and KEY_Z holds the z bubble's injected ARROW on the
# pointer (the drag state the resync must lift). Both stay down with
# no release until the resync.
_HOLD_LETTER = 44  # KEY_Z — the arrow-inject bubble's key


def _plant_config(led: Ledger, seat_env: list[str]) -> bool:
    """The drill's arrow layout into the seat's own config home —
    the latency battery's plant shape, its own layout. The path
    security law rides with it (0600, the user's own)."""
    config_home = None
    for token in seat_env:
        if token.startswith("XDG_CONFIG_HOME="):
            config_home = token.split("=", 1)[1]
            break
    if config_home is None:
        led.fail_row(
            "the drill plants its own arrow layout",
            "the seat env carries no XDG_CONFIG_HOME — the drill "
            "cannot plant the layout the held arrow needs",
        )
        return False
    # night-cybermaster-6, the LTS close: a seal-less file refuses
    # at `on` now (the one-file law), so the row plants sealed —
    # the product's own default look (the oQs silhouette at
    # opacity 1.0), mode 0600 (the path-security law the battery
    # obeys).
    plant_settings(config_home, _DRILL_CONFIG, style="oQs", opacity="1.0")
    user = seat_env[seat_env.index("-u") + 1] if "-u" in seat_env else "root"
    subprocess.run(["chown", "-R", user, config_home], check=True, timeout=15)
    return True


def _key_bit(node: str, code: int) -> tuple[bool | None, str]:
    """One key bit of a virtual device's own wire, read through
    EVIOCGKEY on the node's fd: (True/False, "") or (None, the named
    reason). The wire's truth, never a claim about the desktop."""
    try:
        fd = os.open(node, os.O_RDONLY | os.O_NONBLOCK)
    except OSError as exc:
        return None, f"{node} does not open: {exc}"
    try:
        buf = bytearray(_KEY_BITMAP_BYTES)
        try:
            fcntl.ioctl(fd, _EVIOCGKEY, buf)
        except OSError as exc:
            return None, f"EVIOCGKEY on {node} refused: {exc}"
        byte = buf[code // 8]
        return bool(byte & (1 << (code % 8))), ""
    finally:
        os.close(fd)


def _btn_touch(node: str) -> tuple[bool | None, str]:
    """The virtual touchscreen's BTN_TOUCH bit (the finger's wire)."""
    return _key_bit(node, BTN_TOUCH)


# ── The drill's pure judges (the dry-run plants every shape) ───────────────


def judge_held(down: bool | None, why: str = "") -> tuple[bool, str]:
    """The held-finger witness's verdict: the bit answered 1, or the
    instrument's own red."""
    if down is None:
        return False, why
    if not down:
        return False, (
            "BTN_TOUCH answers 0 while the key is held — the finger "
            "never reached the wire; the drill has nothing to lift"
        )
    return True, (
        "BTN_TOUCH answers 1 on the virtual touchscreen's own wire — "
        "the held key holds a real finger"
    )


def judge_overflow(dropped_before: int | None, dropped_after: int | None,
                    presses: int) -> tuple[bool, str]:
    """The overflow witness's verdict: the ledger grew through the
    stopped-consumer storm. A ledger that never grew is the
    instrument's red — the drill cannot pass on a flood it failed
    to cause."""
    if dropped_before is None or dropped_after is None:
        return False, (
            f"the dropped ledger did not read around the storm "
            f"(before {dropped_before}, after {dropped_after})"
        )
    if dropped_after <= dropped_before:
        return False, (
            f"{presses} full-speed presses through a stopped consumer "
            f"and the ledger never grew ({dropped_before} -> "
            f"{dropped_after}) — the overflow the drill exists to "
            "cause never happened; the instrument's own red"
        )
    return True, (
        f"{presses} presses through the stopped consumer; the ledger "
        f"grew {dropped_before} -> {dropped_after} — the ring's "
        "capacity was passed and the tap COUNTED the drop"
    )


def judge_resync(resync_seen: bool, up: bool | None,
                  arrow_flat: bool | None = True) -> tuple[bool, str]:
    """The lift witness's verdict: the player announced the resync AND
    the wire answers everything flat — the touchscreen's finger AND
    the pointer's held arrow. All the halves — the words and both
    wires — or it is not proven."""
    if not resync_seen:
        return False, (
            f"the player never printed the resync line "
            f"({_RESYNC_WORDS!r}) — the lift was not announced"
        )
    if up is None:
        return False, "BTN_TOUCH did not read after the resync"
    if up:
        return False, (
            "the resync announced and BTN_TOUCH STILL answers 1 — the "
            "finger survived the lift; the desktop would drag"
        )
    if arrow_flat is None:
        return False, (
            "the pointer's arrow state did not read after the resync"
        )
    if not arrow_flat:
        return False, (
            "the finger lifted and the pointer's held arrow is STILL "
            "down — the desktop would keep moving"
        )
    return True, (
        "the player announced the resync; BTN_TOUCH answers 0 and the "
        "pointer's held arrow is flat — everything held was lifted"
    )


def judge_recovery(down_seen: bool, up_seen: bool) -> tuple[bool, str]:
    """The recovery verdict: a fresh press after the resync lands its
    own down AND up — the player answers, not merely lifted."""
    if not down_seen:
        return False, (
            "a fresh press after the resync never reached the wire — "
            "the player lifted but does not answer"
        )
    if not up_seen:
        return False, (
            "the fresh press reached the wire and its release never "
            "lifted — a new hold leaked after the resync"
        )
    return True, (
        "a fresh press after the resync lands its own down and up on "
        "the wire — the player recovered, not merely lifted"
    )


def _resync_seen(reader: _PlayerReader) -> bool:
    return any(_RESYNC_WORDS in text for text in reader.text)


def _wait_resync(reader: _PlayerReader, timeout_s: float) -> bool:
    deadline = time.monotonic() + timeout_s
    while time.monotonic() < deadline:
        if _resync_seen(reader):
            return True
        time.sleep(0.05)
    return _resync_seen(reader)


def _wait_quiet(reader: _PlayerReader, quiet_s: float,
                 timeout_s: float) -> bool:
    """Wait until the player's own stream goes quiet (no new letter
    for `quiet_s`) or the window closes: the backlog's drain witness.
    True when quiet was reached, False on the timeout."""
    deadline = time.monotonic() + timeout_s
    last_count = len(reader.letters)
    quiet_since = time.monotonic()
    while time.monotonic() < deadline:
        count = len(reader.letters)
        if count != last_count:
            last_count = count
            quiet_since = time.monotonic()
        elif time.monotonic() - quiet_since >= quiet_s:
            return True
        time.sleep(0.05)
    return False


def _wait_bit(node: str, want: bool, timeout_s: float) -> tuple[bool, str]:
    """Poll BTN_TOUCH until it answers `want` or the window closes:
    (reached, the last read's detail). The FIRST live round's own
    lesson: the raw bit's value is not the wait's verdict — a flat
    read (False) IS the lifted state the release wait wants, and the
    caller read the bit as the verdict (a false red on a lifted
    wire)."""
    deadline = time.monotonic() + timeout_s
    last: tuple[bool | None, str] = (None, "no read")
    while time.monotonic() < deadline:
        last = _btn_touch(node)
        if last[0] == want:
            return True, ""
        time.sleep(0.02)
    return False, f"the wire answered {last[0]!r} ({last[1]})"


def battery(led: Ledger, binary: str, seat_env: list[str]) -> None:
    """The drill, one player, one window: hold, stall, storm,
    resync, recover. The drill plants its OWN arrow layout (the
    default config's movement square — the seat's shared config home
    is the render metrics' letter layout, which carries no arrow
    bubbles), spawns its OWN arrow-capable injector (the battery's
    shared one declares letters only, and an undeclared key's write is
    silently dropped by the input core), and restores the engine's
    contract layout after — the latency battery's discipline both
    directions."""
    if not _plant_config(led, seat_env):
        return
    try:
        injector = UinputKeyboard(keybits=_DRILL_KEYBITS)
        injector.__enter__()
    except OSError as exc:
        led.fail_row(
            "the drill's arrow-capable injector rises",
            f"the uinput device refused: {exc}",
        )
        _restore_config(seat_env)
        return
    try:
        _drill_window(led, binary, seat_env, injector)
    finally:
        injector.__exit__(None, None, None)


def _drill_window(led: Ledger, binary: str, seat_env: list[str],
                  injector: UinputKeyboard) -> None:
    """The drill's window proper, under its own stage banner: one
    player, hold, stall, storm, resync, recover."""
    with Step(led, "the tornado drill (night-frontier-Z12)"):
        player = subprocess.Popen(
            seat_env + [binary, "on", "-v"],
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
        )
        stopped = False
        pid: int | None = None
        try:
            assert player.stdout is not None
            reader = _PlayerReader(player.stdout.fileno())
            if not reader.landed_seen.wait(15):
                led.fail_row(
                    "the drill's player lands",
                    "the landing line never arrived within 15 s; the "
                    f"player's own words: {reader.text[-1][-160:] if reader.text else '(none)'}",
                )
                return

            # The player's own words on record (the honesty law: a
            # refusal names itself) — the banner and the landing
            # lines the drill's window opened on.
            led.info("the drill player's own words, observed",
                    (reader.snapshot() or "(none)")[-400:])

            # ── 1. The held finger and the held arrow ──────────
            codes = _letter_codes()
            injector.press(_ARROW_LEFT)  # the keydowns with no release:
            injector.press(_HOLD_LETTER)  # the finger AND the arrow
            time.sleep(0.5)  # the aim settle's own gap before the arrow write
            touch_node = _find_node("zenictra-virtual-touchscreen", timeout=10)
            if touch_node is None:
                led.fail_row(
                    "the drill's touchscreen node resolves",
                    "no zenictra-virtual-touchscreen device appeared "
                    "within 10 s",
                )
                return
            pointer_node = _find_node("zenictra-virtual-pointer", timeout=10)
            if pointer_node is None:
                led.fail_row(
                    "the drill's pointer node resolves",
                    "no zenictra-virtual-pointer device appeared within "
                    "10 s",
                )
                return
            down, why = _btn_touch(touch_node)
            arrow_down, arrow_why = _key_bit(pointer_node, _ARROW_LEFT)
            ok, detail = judge_held(down, why)
            if not ok or not arrow_down:
                led.info(
                    "the drill's wires and words, observed",
                    f"touch {touch_node} BTN_TOUCH={down!r} ({why}); "
                    f"pointer {pointer_node} KEY_LEFT={arrow_down!r} "
                    f"({arrow_why}); the player's words: "
                    f"{(reader.snapshot() or '(none)')[-400:]}",
                )
            if ok:
                led.pass_row("the held key holds a real finger on the wire", detail)
            else:
                led.fail_row("the held key holds a real finger on the wire", detail)
            if arrow_down:
                led.pass_row(
                    "the held arrow is down on the pointer's own wire",
                    "KEY_LEFT answers 1 on zenictra-virtual-pointer — "
                    "the desktop-drag state the resync exists to lift",
                )
            else:
                led.fail_row(
                    "the held arrow is down on the pointer's own wire",
                    f"KEY_LEFT answers {arrow_down!r} on the pointer "
                    f"({arrow_why or 'the bubble injected nothing'})",
                )
            if not ok:
                return

            # ── 2. The player's own pid ────────────────────────
            pid, why = _read_control_slot(_PID_SLOT)
            if pid is None or pid <= 0:
                led.fail_row(
                    "the control map carries the player's pid",
                    f"slot {_PID_SLOT} read {pid!r}: {why} — the stall "
                    "cannot target the player without it",
                )
                return
            led.pass_row(
                "the control map carries the player's pid",
                f"slot {_PID_SLOT} answers {pid} — the same lane `off` wakes",
            )

            # ── 3. The stall and the storm ─────────────────────
            dropped_before, _why0 = _read_dropped()
            os.kill(pid, signal.SIGSTOP)
            stopped = True
            try:
                presses = 0
                dropped_now = dropped_before
                while (
                    presses < _STORM_MAX_PRESSES
                    and (dropped_now is None or dropped_before is None
                         or dropped_now <= dropped_before)
                ):
                    # press/release PAIRS: the storm's own records must
                    # balance (an unpaired storm keydown would replay a
                    # held state after the resync — the first live round
                    # read exactly that: the resync lifted everything and
                    # the backlog's unpaired 'z' re-pressed the arrow).
                    injector.tap(codes[(presses * 7 + 3) % len(codes)], hold_ms=0)
                    presses += 1
                    if presses % 32 == 0:
                        dropped_now, _ = _read_dropped()
            finally:
                os.kill(pid, signal.SIGCONT)
                stopped = False
            dropped_after, _why1 = _read_dropped()
            ok, detail = judge_overflow(dropped_before, dropped_after, presses)
            if ok:
                led.pass_row(
                    "the stopped consumer overflows the ring and the tap counts",
                    detail,
                )
            else:
                led.fail_row(
                    "the stopped consumer overflows the ring and the tap counts",
                    detail,
                )
            if not ok:
                return

            # The law's own arithmetic rides beside the reading: the
            # storm's demand past the derived capacity is the
            # construction's own shape (sm_storm's single-sourced row).
            capacity, stride, ring_bytes, drift = _ring_capacity()
            if drift:
                led.fail_row(
                    "the overflow is the construction's own",
                    drift,
                )
            else:
                led.pass_row(
                    "the overflow is the construction's own",
                    f"the ring holds {capacity} records (stride {stride} B, "
                    f"ring {ring_bytes} B); {presses} presses demand "
                    f"{presses * 2} records — past the capacity by "
                    f"{presses * 2 - capacity}, the counted drop the "
                    "ledger just published",
                )

            # ── 4. The resync ──────────────────────────────────
            resync_seen = _wait_resync(reader, 12.0)
            # The backlog's own records drain before the wires are
            # judged: the stopped consumer's whole ring echoes letter
            # by letter, and a wire read mid-drain would judge a
            # replay's transient, not the resync's landing.
            _wait_quiet(reader, 0.5, 30.0)
            up, why = _btn_touch(touch_node)
            arrow_down_after, _ = _key_bit(pointer_node, _ARROW_LEFT)
            arrow_flat = (
                None if arrow_down_after is None else not arrow_down_after
            )
            ok, detail = judge_resync(resync_seen, up, arrow_flat)
            if ok:
                led.pass_row("the resync lifts everything held", detail)
            else:
                led.fail_row("the resync lifts everything held", detail)
            if not ok:
                return

            # ── 5. The recovery: a fresh press lands ───────────
            # The backlog's own records drain first (the stopped
            # consumer's whole ring, echoed letter by letter on a slow
            # seat); the windows are sized to the slowest honest seat.
            time.sleep(2.0)
            injector.press(_ARROW_UP)
            down_seen, _ = _wait_bit(touch_node, True, 3.0)
            injector.release(_ARROW_UP)
            up_seen, _ = _wait_bit(touch_node, False, 3.0)
            ok, detail = judge_recovery(bool(down_seen), bool(up_seen))
            if ok:
                led.pass_row("the player answers a fresh press after the resync",
                             detail)
            else:
                led.fail_row(
                    "the player answers a fresh press after the resync",
                    f"{detail}; the wires now: BTN_TOUCH="
                    f"{_btn_touch(touch_node)[0]!r}, pointer KEY_LEFT="
                    f"{_key_bit(pointer_node, _ARROW_LEFT)[0]!r}; the "
                    f"player's words: {(reader.snapshot() or '(none)')[-300:]}",
                )
        finally:
            if stopped and pid is not None:
                try:
                    os.kill(pid, signal.SIGCONT)
                except OSError:
                    pass
            subprocess.run(
                seat_env + [binary, "off"],
                capture_output=True,
                timeout=30,
            )
            try:
                player.wait(timeout=10)
            except subprocess.TimeoutExpired:
                player.kill()
            # The engine's own contract layout back the way the seat
            # found it — the batteries after this one ride it.
            _restore_config(seat_env)
