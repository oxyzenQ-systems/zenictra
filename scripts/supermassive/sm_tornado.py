# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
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

  1. A REAL held finger: a keydown with no release — the touch
     lane presses the bubble's finger and the virtual
     touchscreen's BTN_TOUCH answers 1 on its own wire
     (EVIOCGKEY on the node's fd). The witness that what follows
     is lifted was genuinely held.
  2. The stall: the player's OWN pid (read from the control map's
     PLAYER_PID slot — the product's contract, the same lane `off`
     rides) takes SIGSTOP; the held finger stays on the wire
     (the kernel's device state persists while the owner is
     stopped).
  3. The storm: full-speed presses through the real tap while the
     consumer is stopped — the ring fills (2730 records by the
     single-sourced arithmetic), the reservation fails, the tap
     COUNTS the drop in the overflow ledger. The loop stops at the
     first growth (the drill wants one counted overflow, not a
     flood).
  4. The resync: SIGCONT; the player's loop reads the grown
     ledger and lifts EVERYTHING (the anti-tornado resync's own
     words on its stdout, and BTN_TOUCH answering 0 on the wire).
  5. The recovery: a fresh press after the resync lands its own
     down/up on the wire — the player answers, not merely lifted.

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
from pr_window import _PlayerReader  # noqa: E402
from sm_report import Ledger, Step  # noqa: E402
from sm_storm import _ring_capacity  # noqa: E402
from sm_survival import (  # noqa: E402
    _BPF_MAP_LOOKUP_ELEM,
    _BpfLookupAttr,
    _LIBC,
    _PIN_CONTROL,
    _bpf_obj_get,
    _read_dropped,
)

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

# The held-finger witness: EVIOCGKEY(96) — the key-state bitmap over
# the touchscreen's own fd (BTN_TOUCH is bit 330: byte 41, bit 2).
_KEY_BITMAP_BYTES = 96
_EVIOCGKEY = (0x80000000 | (_KEY_BITMAP_BYTES << 16) | (0x45 << 8) | 0x18)

# The resync's own words (src/commands/player_feed.rs's resync line —
# the player announces the lift itself; the drill waits on the
# announcement AND judges the wire).
_RESYNC_WORDS = "anti-tornado resync"


def _btn_touch(node: str) -> tuple[bool | None, str]:
    """The virtual touchscreen's BTN_TOUCH bit, read through
    EVIOCGKEY on the node's own fd: (True/False, "") or (None, the
    named reason). The wire's truth, never a claim about the
    desktop."""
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
        byte = buf[BTN_TOUCH // 8]
        return bool(byte & (1 << (BTN_TOUCH % 8))), ""
    finally:
        os.close(fd)


def _read_control_slot(slot: int) -> tuple[int | None, str]:
    """The control map's slot value through the kernel's own bpf(2)
    lane (BPF_OBJ_GET the pin, BPF_MAP_LOOKUP_ELEM the slot, the fd
    closed): (value, "") or (None, the named reason)."""
    machine = os.uname().machine
    nr = {"x86_64": 321, "aarch64": 280}.get(machine)
    if nr is None:
        return None, f"no __NR_bpf mapping for {machine}"
    fd, why = _bpf_obj_get(_PIN_CONTROL)
    if fd < 0:
        return None, why
    try:
        key = ctypes.c_uint32(slot)
        value = ctypes.c_uint32(0)
        attr = _BpfLookupAttr(
            map_fd=fd,
            pad=0,
            key=ctypes.addressof(key),
            value=ctypes.addressof(value),
        )
        ctypes.set_errno(0)
        rc = _LIBC.syscall(
            ctypes.c_long(nr),
            ctypes.c_long(_BPF_MAP_LOOKUP_ELEM),
            ctypes.byref(attr),
            ctypes.c_long(ctypes.sizeof(attr)),
        )
        if rc < 0:
            err = ctypes.get_errno()
            return None, (
                f"bpf(BPF_MAP_LOOKUP_ELEM, control slot {slot}) failed: "
                f"{os.strerror(err)} ({err})"
            )
        return int(value.value), ""
    finally:
        try:
            os.close(fd)
        except OSError:
            pass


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


def judge_resync(resync_seen: bool, up: bool | None) -> tuple[bool, str]:
    """The lift witness's verdict: the player announced the resync AND
    the wire answers BTN_TOUCH 0. Both halves — the words and the
    wire — or it is not proven."""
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
    return True, (
        "the player announced the resync and BTN_TOUCH answers 0 on "
        "the wire — everything held was lifted"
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


def _wait_bit(node: str, want: bool, timeout_s: float) -> tuple[bool | None, str]:
    """Poll BTN_TOUCH until it answers `want` or the window closes."""
    deadline = time.monotonic() + timeout_s
    last: tuple[bool | None, str] = (None, "no read")
    while time.monotonic() < deadline:
        last = _btn_touch(node)
        if last[0] == want:
            return last
        time.sleep(0.02)
    return last


def battery(led: Ledger, binary: str, user: str, runtime_dir: str,
            display: str, injector: UinputKeyboard) -> None:
    """The drill, one player, one window: hold, stall, storm,
    resync, recover."""
    with Step(led, "the tornado drill (night-frontier-Z12)"):
        player = subprocess.Popen(
            ["sudo", "-n", "-u", user, "-E",
             f"XDG_RUNTIME_DIR={runtime_dir}",
             f"WAYLAND_DISPLAY={display}",
             binary, "on", "-v"],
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

            # ── 1. The held finger ──────────────────────────────
            codes = _letter_codes()
            held_code = codes[0]
            injector.press(held_code)  # the keydown with no release
            time.sleep(0.3)
            touch_node = _find_node("zenictra-virtual-touchscreen", timeout=10)
            if touch_node is None:
                led.fail_row(
                    "the drill's touchscreen node resolves",
                    "no zenictra-virtual-touchscreen device appeared "
                    "within 10 s",
                )
                return
            down, why = _btn_touch(touch_node)
            ok, detail = judge_held(down, why)
            if ok:
                led.pass_row("the held key holds a real finger on the wire", detail)
            else:
                led.fail_row("the held key holds a real finger on the wire", detail)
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
                    injector.press(codes[(presses * 7 + 3) % len(codes)])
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
            up, why = _btn_touch(touch_node)
            ok, detail = judge_resync(resync_seen, up)
            if ok:
                led.pass_row("the resync lifts everything held", detail)
            else:
                led.fail_row("the resync lifts everything held", detail)
            if not ok:
                return

            # ── 5. The recovery: a fresh press lands ───────────
            time.sleep(1.0)  # the backlog's own letters drain first
            fresh = codes[1] if len(codes) > 1 else codes[0]
            injector.press(fresh)
            down_seen, _ = _wait_bit(touch_node, True, 1.0)
            injector.release(fresh)
            up_seen, _ = _wait_bit(touch_node, False, 1.0)
            ok, detail = judge_recovery(bool(down_seen), bool(up_seen))
            if ok:
                led.pass_row("the player answers a fresh press after the resync",
                             detail)
            else:
                led.fail_row("the player answers a fresh press after the resync",
                             detail)
        finally:
            if stopped and pid is not None:
                try:
                    os.kill(pid, signal.SIGCONT)
                except OSError:
                    pass
            subprocess.run(
                ["sudo", "-n", "-u", user, "-E",
                 f"XDG_RUNTIME_DIR={runtime_dir}",
                 f"WAYLAND_DISPLAY={display}",
                 binary, "off"],
                capture_output=True,
                timeout=30,
            )
            try:
                player.wait(timeout=10)
            except subprocess.TimeoutExpired:
                player.kill()
