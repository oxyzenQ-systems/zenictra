# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The syscall economy battery (night-frontier-Z2, the vault's D).

The touch lifecycle counted with a finger, not an adjective: the
player spawned under the stock strace, five keys typed through the
real kernel filter, and the exact syscall count per COMPLETE touch
(press -> ABS_MT frames -> SYN -> lift) pinned from the trace
itself. Buyers of infrastructure love numbers they can count; this
battery counts them:

  - every touch costs exactly TWO write(2) calls on the
    touchscreen — one whole down frame (144 bytes: the slot, the
    fresh tracking id, both positions, BTN_TOUCH on the first
    touch, and the closing SYN — six 24-byte events) and one whole
    lift frame (96 bytes: the slot, the inactive marker, BTN_TOUCH
    on the last lift, and the SYN) — and ZERO clock_nanosleep
    between them: K = 2 syscalls per touch lifecycle. The 40 ms
    hold sleep the row once pinned was the TAP schedule's own
    pacing, and it died with the tap mode (night-cybergym-3): the
    hold lane is realtime — the keydown writes the down frame, the
    keyup writes the lift frame, and the hold's duration is the
    OWNER's own key hold, never the player's schedule;
  - the count is not an average and not a band: 5 typed keys must
    produce exactly 10 writes and exactly 0 sleeps, every run, every
    kernel, or the row goes red — a per-event write lane (the naive
    shape) would read as dozens of 24-byte writes, a per-touch
    ioctl would read as an ioctl, and any reintroduced pacing sleep
    (a schedule sneaking back) would read as a clock_nanosleep —
    all three caught here;
  - nothing else rides the touchscreen's fd inside the lifecycle
    window: no read, no ioctl, no third write — the whole-frame
    discipline IS the economy.

The instrument is the stock strace (named, never wrapped): the
runner lane and the KVM guest's rootfs stage it; a seat without it
fails the row honestly (the instrument, not the tap, is missing).

What the battery deliberately does NOT pin, stated: the loop's own
bookkeeping — the poll(2) wake that carries the key TO the tap and
the bpf(2) lookups the books read — rides an observed NOTE row
only, because the compositor's own wake pattern (frame callbacks,
socket traffic) is not this estate's contract; the touch lane's
economy is, and the ring's own consume stays mmap (zero syscalls
per record, the Z1 arithmetic's twin claim — nothing to count is
the point).
"""

from __future__ import annotations

import os
import re
import shutil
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

from pr_inject import UinputKeyboard, letter_for_code  # noqa: E402
from pr_window import _PlayerReader  # noqa: E402
from sm_report import Ledger, Step  # noqa: E402

# The planted row (supermassive-test.py's MASS_CONFIG): five
# tap-mode bubbles, q..t — the same contract sm_bubble.py's codes
# carry. The economy types exactly these five keys so every
# lifecycle is the same shape: each press lands on an empty
# touchscreen (the previous tap lifted before the next key
# arrives), so every down frame carries BTN_TOUCH and every lift
# frame carries its 0.
_ECONOMY_CODES = [16, 17, 18, 19, 20]  # q w e r t - the planted row

# The exact frame bytes the protocol writes (src/mtouch.rs, 24-byte
# input_events): the down frame is six events (slot, tracking id,
# position X, position Y, BTN_TOUCH, SYN), the lift frame is four
# (slot, the inactive marker, BTN_TOUCH 0, SYN). A drift between
# these mirrors and the frame builders is a FAIL with the sizes
# named — the frames cannot silently change shape.
_DOWN_FRAME_BYTES = 144
_LIFT_FRAME_BYTES = 96

# The traced syscall set: everything the touch lane could possibly
# spend (write, ioctl, read, clock_nanosleep) plus the loop's own
# bookkeeping (poll, bpf) for the observed note row. Unlisted
# syscalls (mmap, epoll setup, wayland's socket writes on its own
# fd) do not ride the trace at all — the touch lane's economy is
# what is counted, not the whole process's noise.
_TRACE_SET = "write,ioctl,read,clock_nanosleep,poll,bpf"

_TRACE_DIR = "/tmp/zenmass-economy"
_TRACE_PATH = os.path.join(_TRACE_DIR, "economy.trace")

# strace prefixes every line with the tracee's pid under -f (a
# single tracee carries it too); the prefix is stripped before any
# parse, so both spellings parse identically.
_PID_PREFIX = re.compile(r"^\d+\s+")

# write(N</dev/uinput>, "...", COUNT) = RET — the greedy body takes
# the LAST ", N) = R" on the line (the count argument and the
# written return), and the pin below demands they agree.
_RE_WRITE = re.compile(r"^write\((\d+)(?:<[^>]*>)?,.*,\s*(\d+)\)\s*=\s*(-?\d+)\s*$")
# ioctl(N</dev/uinput>, NAME[, ARG]) = 0 — the body is split at the
# last comma so an _IOC(...)-decoded name (with its own commas)
# still parses.
_RE_IOCTL = re.compile(r"^ioctl\((\d+)(?:<[^>]*>)?,\s*(.+)\)\s*=\s*(-?\d+)\s*$")
_RE_READ = re.compile(r"^read\((\d+)")
_RE_NANOSLEEP = re.compile(r"^clock_nanosleep\(")
_RE_POLL = re.compile(r"^(?:p?poll)\(")
_RE_BPF = re.compile(r"^bpf\(")

# The touchscreen's own setup vocabulary: BTN_TOUCH (0x14a) and the
# ABS_MT axes (0x2f slot, 0x39 tracking id, 0x35/0x36 positions).
# The estate's other uinput device (the virtual pointer) sets
# BTN_LEFT and the arrows, never these — whichever way strace
# spells the third argument (symbolic or raw hex), the fd whose
# setup speaks this vocabulary is the touchscreen.
_TOUCH_SETUP_TOKENS = (
    "btn_touch", "0x14a", "abs_mt_slot", "0x2f", "abs_mt_tracking_id", "0x39",
    "abs_mt_position_x", "0x35", "abs_mt_position_y", "0x36",
)

# UI_DEV_CREATE = _IO('U', 1) = 0x5501 — the window's start marker
# (the device goes live; every write after it is a frame, never
# setup). Both spellings ride the match.
_DEV_CREATE_TOKENS = ("ui_dev_create", "0x5501")


def _strip_pid(line: str) -> str:
    return _PID_PREFIX.sub("", line, count=1)


def _find_touch_fd(lines: list[str]) -> tuple[int | None, str]:
    """The touchscreen's fd (the uinput fd whose setup vocabulary is
    BTN_TOUCH and the ABS_MT axes) or (None, the named reason)."""
    setup: dict[int, str] = {}
    for line in lines:
        m = _RE_IOCTL.match(line)
        if m is None or "UI_SET_" not in line:
            continue
        fd = int(m.group(1))
        setup[fd] = setup.get(fd, "") + " " + line
    hits = [
        fd for fd, text in setup.items()
        if any(tok in text.lower() for tok in _TOUCH_SETUP_TOKENS)
    ]
    if len(hits) != 1:
        return None, (
            f"expected one touchscreen fd by its setup vocabulary, "
            f"found {len(hits)}: {hits} over fds {sorted(setup)}"
        )
    return hits[0], ""


def _parse_trace(path: str) -> tuple[dict | None, str]:
    """The economy facts from the landed trace, or (None, the named
    reason). The counting window is [after UI_DEV_CREATE on the
    touchscreen fd .. the last lift-frame write, inclusive] — setup
    (the 1116-byte uinput_user_dev write, the UI_SET_* ioctls) and
    teardown (UI_DEV_DESTROY, the exit lane) never ride it."""
    try:
        with open(path, encoding="utf-8", errors="replace") as fh:
            lines = [_strip_pid(l) for l in fh.read().splitlines()]
    except OSError as exc:
        return None, f"the strace output never landed: {exc}"
    if not lines:
        return None, "the strace output is empty — the trace never started"

    touch_fd, why = _find_touch_fd(lines)
    if touch_fd is None:
        return None, why

    created = None
    last_lift = None
    for idx, line in enumerate(lines):
        m = _RE_IOCTL.match(line)
        if m is not None and int(m.group(1)) == touch_fd:
            body = m.group(2).lower()
            if created is None and any(t in body for t in _DEV_CREATE_TOKENS):
                created = idx
        m = _RE_WRITE.match(line)
        if m is not None and int(m.group(1)) == touch_fd:
            count, ret = int(m.group(2)), int(m.group(3))
            if count != ret:
                return None, (
                    f"a touchscreen write of {count} B returned {ret} B — "
                    "a partial write on the device fd"
                )
            if count == _LIFT_FRAME_BYTES:
                last_lift = idx
    if created is None:
        return None, "UI_DEV_CREATE never rode the touchscreen fd — the device never went live"
    if last_lift is None:
        return None, "no lift-frame write ever rode the touchscreen fd — no lifecycle completed"

    window = lines[created + 1:last_lift + 1]
    facts: dict[str, object] = {"touch_fd": touch_fd}
    wins: list[tuple[int, int]] = []
    ioctls = 0
    reads = 0
    sleeps = 0
    polls = 0
    lookups = 0
    for line in window:
        m = _RE_WRITE.match(line)
        if m is not None and int(m.group(1)) == touch_fd:
            wins.append((int(m.group(2)), int(m.group(3))))
            continue
        m = _RE_IOCTL.match(line)
        if m is not None:
            if int(m.group(1)) == touch_fd:
                ioctls += 1
            continue
        m = _RE_READ.match(line)
        if m is not None:
            if int(m.group(1)) == touch_fd:
                reads += 1
            continue
        if _RE_NANOSLEEP.match(line):
            sleeps += 1
            continue
        if _RE_POLL.match(line):
            polls += 1
            continue
        if _RE_BPF.match(line):
            lookups += 1
            continue
    facts["writes"] = wins
    facts["ioctls"] = ioctls
    facts["reads"] = reads
    facts["sleeps"] = sleeps
    facts["polls"] = polls
    facts["lookups"] = lookups
    return facts, ""


def _economy_rows(led: Ledger, facts: dict, typed: int) -> None:
    """The pinned economy: K = 2 syscalls per touch lifecycle (two
    whole-frame writes, ZERO sleeps — the realtime hold law), and
    NOTHING else on the touchscreen's fd inside the window."""
    writes = [c for c, _r in facts["writes"]]
    downs = writes.count(_DOWN_FRAME_BYTES)
    lifts = writes.count(_LIFT_FRAME_BYTES)
    other = [c for c in writes if c not in (_DOWN_FRAME_BYTES, _LIFT_FRAME_BYTES)]
    sleeps = facts["sleeps"]

    if downs == typed and lifts == typed and not other and sleeps == 0:
        led.pass_row(
            "the syscall economy of one touch is exact",
            f"{typed} touches typed cost exactly {len(writes)} writes and "
            f"{sleeps} clock_nanosleep — K = 2 syscalls per lifecycle "
            f"(2 writes + 0 sleeps), the realtime hold: the key's own "
            f"duration IS the hold, never the player's schedule",
        )
    else:
        led.fail_row(
            "the syscall economy of one touch is exact",
            f"{typed} touches typed produced {len(writes)} writes "
            f"({downs} down frames, {lifts} lifts, {other} other-sized) "
            f"and {sleeps} clock_nanosleep — the economy drifted from "
            "K = 2 (2 writes + 0 sleeps) per lifecycle — a sleep here is "
            "a schedule sneaking back into the realtime hold lane",
        )

    if downs == typed and lifts == typed and not other:
        led.pass_row(
            "the touch frames ride whole writes",
            f"every down frame is one write of {_DOWN_FRAME_BYTES} B "
            "(six 24-byte events: slot, tracking id, both positions, "
            "BTN_TOUCH, SYN) and every lift one write of "
            f"{_LIFT_FRAME_BYTES} B (four events) — no per-event write "
            "lane exists",
        )
    else:
        led.fail_row(
            "the touch frames ride whole writes",
            f"expected {typed}x{_DOWN_FRAME_BYTES} B and {typed}"
            f"x{_LIFT_FRAME_BYTES} B; saw {sorted(writes)}",
        )

    if facts["ioctls"] == 0 and facts["reads"] == 0:
        led.pass_row(
            "nothing else rides the touch lane per lifecycle",
            "0 ioctls, 0 reads on the touchscreen fd inside the window — "
            "the device is a write-only lane after its one-time setup",
        )
    else:
        led.fail_row(
            "nothing else rides the touch lane per lifecycle",
            f"{facts['ioctls']} ioctls, {facts['reads']} reads rode the "
            "touchscreen fd inside the lifecycle window",
        )

    led.info(
        "the loop's own bookkeeping, observed (never pinned)",
        f"{facts['polls']} poll wakes and {facts['lookups']} bpf lookups "
        f"over {typed} keys — the delivery and the books, not the touch "
        "lane; the compositor's wake pattern is not this estate's "
        "contract, and the ring's own consume is mmap: zero syscalls "
        "per record is the point, not a number to count",
    )


def battery(led: Ledger, binary: str, user: str, seat_env: list[str],
            injector: UinputKeyboard) -> None:
    with Step(led, "the syscall economy of one touch lifecycle"):
        strace = shutil.which("strace")
        if strace is None:
            led.fail_row(
                "the syscall economy instrument resolves",
                "no strace on PATH — the instrument, not the tap, is "
                "missing (the lane stages it; its absence is an assembly "
                "bug, never a skip)",
            )
            return
        os.makedirs(_TRACE_DIR, exist_ok=True)
        subprocess.run(["chown", "-R", user, _TRACE_DIR], check=True, timeout=15)
        if os.path.exists(_TRACE_PATH):
            os.remove(_TRACE_PATH)

        player = subprocess.Popen(
            seat_env + [strace, "-f", "-y",
                         "-e", f"trace={_TRACE_SET}",
                         "-o", _TRACE_PATH, binary, "on", "-v"],
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
        )
        typed = 0
        try:
            assert player.stdout is not None
            reader = _PlayerReader(player.stdout.fileno())
            if not reader.gate_on_seen.wait(10):
                led.fail_row(
                    "the player spawns for the economy window",
                    f"the gate-on banner never arrived within 10 s; "
                    f"the player's own words: {reader.text[-1][-160:] if reader.text else '(none)'}",
                )
                return
            time.sleep(0.5)

            for code in _ECONOMY_CODES:
                ch = letter_for_code(code)
                if ch is None:
                    led.fail_row(
                        "the economy window types the planted row",
                        f"keycode {code} has no letter",
                    )
                    return
                t0 = time.monotonic()
                injector.press(code)
                seen = reader.await_letter(ch, since=t0, timeout=2.0)
                if seen is None:
                    led.fail_row(
                        "the economy window types the planted row",
                        f"{ch} never reached the player — the window's "
                        "count is broken, the rows below refuse to run",
                    )
                    return
                # The release after the letter: the kernel's key
                # state is DEVICE state (input_get_disposition
                # passes a press only when the key reads UP), so a
                # press without its release leaves the key stuck
                # DOWN for every later battery — the Z6 latency
                # battery's first keydown died exactly there (the
                # injector's uinput echo silent, the evdev client
                # empty, the letter never printed). The release
                # costs nothing this battery counts: no touch
                # writes, no letters, only the record.
                injector.release(code)
                typed += 1
            time.sleep(0.5)
        finally:
            # The drain rides the off verb (idempotent by contract);
            # the trace is complete when strace exits with the player.
            subprocess.run(seat_env + [binary, "off"],
                           capture_output=True, timeout=30)
            try:
                player.wait(timeout=10)
            except subprocess.TimeoutExpired:
                player.kill()
                player.wait(timeout=5)

        facts, why = _parse_trace(_TRACE_PATH)
        if facts is None:
            led.fail_row(
                "the syscall economy trace parses",
                f"{why}",
            )
            return
        _economy_rows(led, facts, typed)
