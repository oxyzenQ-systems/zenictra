# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The uinput injector (night-independent-1) — the battery's fingers.

Creates a virtual keyboard through /dev/uinput, emits key press /
release pairs (each followed by SYN_REPORT, exactly the shape a real
keyboard's driver produces), and destroys the device. The kernel's
input core runs the events through input_event() — the exact
function the fentry tap hooks — so an injected KEY_A is, to the tap,
indistinguishable from a physical A on a physical keyboard.

Root-only (CAP_SYS_ADMIN over /dev/uinput); the battery runs as the
root lane and uses the class in-process, so injection timestamps are
measured inside the same clock the latency rows read. A tiny CLI
mode exists for the owner's manual desktop acceptance.

Pure stdlib: fcntl, os, struct, time. No evdev dependency — the
ioctls are three uinput request codes and the two structs, packed
by hand and validated against the uinput kernel documentation.

The letter keymap mirrors src/keys.rs exactly (the three evdev
rows, linux/input-event-codes.h): 16..25 = qwertyuiop,
30..38 = asdfghjkl, 44..50 = zxcvbnm. Keycodes outside those rows
are NOT in the tap's observation domain — injecting one proves
nothing but the kernel filter working, so the battery only injects
domain members (plus KEY_F8, the one non-letter the domain admits).
"""

from __future__ import annotations

import errno
import fcntl
import os
import struct
import sys
import time

sys.dont_write_bytecode = True

# ── The kernel ABI constants (linux/uinput.h, linux/input.h) ────────────────
# UINPUT_IOCTL_BASE is 'U' (0x55) — capital U. The first live run
# failed every uinput ioctl with EINVAL because this file carried
# ord("u") (0x75): every computed number sat 0x20 off the kernel's
# constants, the switch fell through to its default -EINVAL, and the
# named-step errors pinpointed the first mismatching call. The ABI is
# read from the header, not from memory.
UI_IOCTYPE = ord("U")

_IOC_NRBITS = 8
_IOC_TYPEBITS = 8
_IOC_SIZEBITS = 14
_IOC_DIRBITS = 2

_IOC_NRSHIFT = 0
_IOC_TYPESHIFT = _IOC_NRSHIFT + _IOC_NRBITS          # 8
_IOC_SIZESHIFT = _IOC_TYPESHIFT + _IOC_TYPEBITS      # 16
_IOC_DIRSHIFT = _IOC_SIZESHIFT + _IOC_SIZEBITS       # 30

_IOC_NONE = 0
_IOC_WRITE = 1
_IOC_READ = 2


def _IOC(direction: int, nr: int, size: int) -> int:
    return (
        (direction << _IOC_DIRSHIFT)
        | (size << _IOC_SIZESHIFT)
        | (UI_IOCTYPE << _IOC_TYPESHIFT)
        | (nr << _IOC_NRSHIFT)
    )


UI_SET_EVBIT = _IOC(_IOC_WRITE, 100, 4)
UI_SET_KEYBIT = _IOC(_IOC_WRITE, 101, 4)
UI_DEV_CREATE = _IOC(_IOC_NONE, 1, 0)
UI_DEV_DESTROY = _IOC(_IOC_NONE, 2, 0)

# The MODERN setup protocol (uinput.h, kernel 4.4+): UI_DEV_SETUP
# supersedes the legacy uinput_user_dev write. The struct is tiny —
# input_id + name[80] + ff_effects_max (the abs arrays moved to
# UI_ABS_SETUP, which a keyboard does not carry).
UI_DEV_SETUP = _IOC(_IOC_WRITE, 3, 92)
_UINPUT_SETUP = struct.Struct("=4H80sI")

EV_SYN = 0x00
EV_KEY = 0x01
SYN_REPORT = 0x00

KEY_F8 = 66

# The observation domain's letter rows (mirrors src/keys.rs, the
# three evdev rows from linux/input-event-codes.h).
ROWS = (
    (16, "qwertyuiop"),
    (30, "asdfghjkl"),
    (44, "zxcvbnm"),
)


def _letter_codes() -> list[int]:
    """Every keycode in the tap's letter domain, row order."""
    return [
        code
        for base, letters in ROWS
        for code in range(base, base + len(letters))
    ]


def letter_for_code(code: int) -> str | None:
    """The letter src/keys.rs maps `code` to; None outside the rows."""
    for base, letters in ROWS:
        if base <= code < base + len(letters):
            return letters[code - base]
    return None


# struct input_event (64-bit): struct timeval (2 x long), u16 type,
# u16 code, s32 value — 24 bytes, '=' packing (no padding).
_INPUT_EVENT = struct.Struct("=QQHHi")

# struct uinput_user_dev (the LEGACY setup, written to the fd):
# char name[80], u16 bustype/vendor/product/version, s32
# ff_effects_max, s32 absmax/min/fuzz/flat[64] — 1116 bytes.
_UINPUT_USER_DEV = struct.Struct("=80s4Hi64i64i64i64i")


def _step(name: str, exc: OSError) -> OSError:
    """Re-raise a syscall failure with the step named — the crash row
    then pinpoints the exact ABI call that refused."""
    return OSError(exc.errno, f"{name}: {exc.strerror}")


class UinputKeyboard:
    """A virtual keyboard: a context-managed /dev/uinput device."""

    def __init__(self, keybits: list[int] | None = None) -> None:
        self.keybits = (
            keybits if keybits is not None else _letter_codes() + [KEY_F8]
        )
        self.fd: int | None = None

    def __enter__(self) -> "UinputKeyboard":
        try:
            self.fd = os.open("/dev/uinput", os.O_RDWR | os.O_NONBLOCK)
        except OSError as exc:
            raise _step("open /dev/uinput", exc) from exc
        try:
            fcntl.ioctl(self.fd, UI_SET_EVBIT, EV_KEY)
        except OSError as exc:
            raise _step("UI_SET_EVBIT ioctl (EV_KEY)", exc) from exc
        try:
            for code in self.keybits:
                fcntl.ioctl(self.fd, UI_SET_KEYBIT, code)
        except OSError as exc:
            raise _step(f"UI_SET_KEYBIT ioctl (code {code})", exc) from exc
        self._setup_device()
        try:
            fcntl.ioctl(self.fd, UI_DEV_CREATE)
        except OSError as exc:
            raise _step("UI_DEV_CREATE ioctl", exc) from exc
        return self

    def _setup_device(self) -> None:
        """Name the device and move the state to setup-complete.

        The modern UI_DEV_SETUP ioctl first (uinput.h's own law); the
        legacy 1116-byte write is the documented EINVAL fallback for
        kernels that predate the ioctl."""
        name = b"zenictra-proof-injector".ljust(80, b"\x00")
        try:
            setup = _UINPUT_SETUP.pack(
                0x06, 0x1, 0x1, 0x1,  # BUS_VIRTUAL, vendor, product, version
                name,
                0,                    # ff_effects_max
            )
            fcntl.ioctl(self.fd, UI_DEV_SETUP, bytearray(setup))
            return
        except OSError as exc:
            if exc.errno != errno.EINVAL:
                raise _step("UI_DEV_SETUP ioctl (the modern lane)", exc) from exc
        try:
            legacy = _UINPUT_USER_DEV.pack(
                name, 0x06, 0x1, 0x1, 0x1, 0, *[0] * 256
            )
            os.write(self.fd, legacy)
        except OSError as exc:
            raise _step("the legacy uinput_user_dev write", exc) from exc

    def __exit__(self, exc_type, exc, tb) -> bool:
        if self.fd is not None:
            try:
                fcntl.ioctl(self.fd, UI_DEV_DESTROY)
            except OSError:
                pass
            os.close(self.fd)
            self.fd = None
        return False

    def _event(self, etype: int, code: int, value: int) -> None:
        assert self.fd is not None
        try:
            os.write(self.fd, _INPUT_EVENT.pack(0, 0, etype, code, value))
        except OSError as exc:
            raise _step(
                f"an input_event write (type {etype}, code {code})", exc
            ) from exc

    def press(self, code: int) -> None:
        """One keydown: EV_KEY value 1 + SYN_REPORT — the exact event
        the tap's keydown filter admits (autorepeat and release die
        in the kernel)."""
        self._event(EV_KEY, code, 1)
        self._event(EV_SYN, SYN_REPORT, 0)

    def release(self, code: int) -> None:
        """One keyup: EV_KEY value 0 + SYN_REPORT — the release half
        the M2 value law carries to the player (a hold bubble's
        release lives exactly here)."""
        self._event(EV_KEY, code, 0)
        self._event(EV_SYN, SYN_REPORT, 0)

    def tap(self, code: int, hold_ms: int = 5) -> None:
        """A full press/release pair with a hold between them."""
        self.press(code)
        time.sleep(hold_ms / 1000.0)
        self._event(EV_KEY, code, 0)
        self._event(EV_SYN, SYN_REPORT, 0)


# ── The mouse half (night-masterclass-1) ───────────────────────────────────
# The edit-mode battery's fingers: an absolute-axes virtual mouse —
# the same uinput ABI the player's own injector rides, driven from
# the battery's side so the double-click / carry / drop / rebind
# lanes are exercised by REAL kernel input events, not API calls.

EV_ABS = 0x03
EV_REL = 0x02
ABS_X = 0x00
ABS_Y = 0x01
BTN_LEFT = 0x110

UI_SET_EVBIT = _IOC(_IOC_WRITE, 100, 4)
UI_SET_KEYBIT = _IOC(_IOC_WRITE, 101, 4)
UI_SET_ABSBIT = _IOC(_IOC_WRITE, 103, 4)
UI_DEV_CREATE = _IOC(_IOC_NONE, 1, 0)
UI_DEV_DESTROY = _IOC(_IOC_NONE, 2, 0)

# The axes span the proof seat's output (sway.conf: 1280x720) — the
# same aim domain the player's virtual pointer carries.
MOUSE_MAX_X = 1279
MOUSE_MAX_Y = 719

# struct uinput_abs_setup (uinput.h): u32 code, s32 min, s32 max, s32
# fuzz, s32 flat, s32 resolution — 24 bytes, then the old-API shape
# (uinput_user_dev) still writes absmax/absmin for kernels that read
# them from the legacy write. Both lanes below, like the keyboard's.
_ABS_SETUP = struct.Struct("=Iiiiii")


class UinputMouse:
    """A virtual mouse: absolute X/Y axes + the left button.

    The same create/destroy lifecycle as UinputKeyboard (the shared
    ioctl vocabulary), with UI_ABS_SETUP's modern ioctl first and the
    legacy uinput_user_dev absmax/absmin write as the fallback.
    """

    def __init__(self) -> None:
        self.fd: int | None = None

    def __enter__(self) -> "UinputMouse":
        try:
            self.fd = os.open("/dev/uinput", os.O_RDWR | os.O_NONBLOCK)
        except OSError as exc:
            raise _step("open /dev/uinput (mouse)", exc) from exc
        try:
            fcntl.ioctl(self.fd, UI_SET_EVBIT, EV_KEY)
            fcntl.ioctl(self.fd, UI_SET_EVBIT, EV_ABS)
            fcntl.ioctl(self.fd, UI_SET_KEYBIT, BTN_LEFT)
            fcntl.ioctl(self.fd, UI_SET_ABSBIT, ABS_X)
            fcntl.ioctl(self.fd, UI_SET_ABSBIT, ABS_Y)
        except OSError as exc:
            raise _step("the mouse capability ioctls", exc) from exc
        self._setup_device()
        try:
            fcntl.ioctl(self.fd, UI_DEV_CREATE)
        except OSError as exc:
            raise _step("UI_DEV_CREATE ioctl (mouse)", exc) from exc
        return self

    def _setup_device(self) -> None:
        name = b"zenictra-proof-mouse".ljust(80, b"\x00")
        try:
            setup = _UINPUT_SETUP.pack(
                0x06, 0x1, 0x2, 0x1, name, 0,
            )
            fcntl.ioctl(self.fd, UI_DEV_SETUP, bytearray(setup))
        except OSError as exc:
            if exc.errno != errno.EINVAL:
                raise _step("UI_DEV_SETUP ioctl (mouse)", exc) from exc
            # The modern setup lane refused EINVAL: the legacy write
            # below carries the name and the abs ranges.
        try:
            # The abs axes ride the legacy write even when the modern
            # setup landed: absmax/absmin index ABS_X (0) and ABS_Y
            # (1) in the 64-slot arrays.
            absmax = [0] * 64
            absmin = [0] * 64
            absmax[ABS_X] = MOUSE_MAX_X
            absmax[ABS_Y] = MOUSE_MAX_Y
            legacy = _UINPUT_USER_DEV.pack(
                name, 0x06, 0x1, 0x2, 0x1, 0,
                *absmax, *absmin, *[0] * 64, *[0] * 64,
            )
            os.write(self.fd, legacy)
        except OSError as exc:
            raise _step("the legacy uinput_user_dev write (mouse)", exc) from exc

    def __exit__(self, exc_type, exc, tb) -> bool:
        if self.fd is not None:
            try:
                fcntl.ioctl(self.fd, UI_DEV_DESTROY)
            except OSError:
                pass
            os.close(self.fd)
            self.fd = None
        return False

    def _event(self, etype: int, code: int, value: int) -> None:
        assert self.fd is not None
        try:
            os.write(self.fd, _INPUT_EVENT.pack(0, 0, etype, code, value))
        except OSError as exc:
            raise _step(
                f"a mouse input_event write (type {etype}, code {code})", exc
            ) from exc

    def _syn(self) -> None:
        self._event(EV_SYN, SYN_REPORT, 0)

    def _to(self, x: int, y: int) -> None:
        """Move to the absolute (x, y) on the proof seat's output.

        The axis values map the pixel grid: the kernel scales [0,
        max] onto the compositor's output, so pixel N is value N (the
        same law the player's injector rides — the axes span the
        output's pixel count minus one)."""
        self._event(EV_ABS, ABS_X, max(0, min(MOUSE_MAX_X, x)))
        self._event(EV_ABS, ABS_Y, max(0, min(MOUSE_MAX_Y, y)))
        self._syn()

    def click(self, x: int, y: int) -> None:
        """One click at the pixel: move, press, release."""
        self._to(x, y)
        self._event(EV_KEY, BTN_LEFT, 1)
        self._syn()
        self._event(EV_KEY, BTN_LEFT, 0)
        self._syn()

    def double_click(self, x: int, y: int, gap_ms: int = 60) -> None:
        """Two clicks in place inside the double-click window."""
        self.click(x, y)
        time.sleep(gap_ms / 1000.0)
        self.click(x, y)

    def carry(self, from_xy: tuple[int, int], to_xy: tuple[int, int]) -> None:
        """The owner's first flow as one gesture: a double-click attaches
        the bubble, motions walk it to the target, a final click
        drops it. The motions ride UNGRABBED (no button is down): a
        compositor may or may not deliver them to the surface — the
        held drag below is the lane every compositor guarantees."""
        fx, fy = from_xy
        tx, ty = to_xy
        self.double_click(fx, fy)
        # The carry: small motions so the compositor streams each one.
        steps = 12
        for i in range(1, steps + 1):
            self._to(
                fx + (tx - fx) * i // steps,
                fy + (ty - fy) * i // steps,
            )
            time.sleep(0.02)
        self.click(tx, ty)

    def rest(self, x: int, y: int, settle_s: float = 0.15) -> None:
        """Move to the pixel and let the seat deliver the motion
        BEFORE any button follows it. The press goes to the surface
        under the pointer at press time, and that focus is the
        compositor's answer to a motion it has already read."""
        self._to(x, y)
        time.sleep(settle_s)

    def hold(self, x: int, y: int) -> None:
        """Move to the pixel and press the button — it stays down."""
        self._to(x, y)
        self._event(EV_KEY, BTN_LEFT, 1)
        self._syn()

    def lift(self) -> None:
        """Release the button."""
        self._event(EV_KEY, BTN_LEFT, 0)
        self._syn()

    def drag(self, from_xy: tuple[int, int], to_xy: tuple[int, int]) -> None:
        """The held drag as one gesture: press at the grab point, walk
        the pointer with the button down (the Wayland implicit grab:
        every motion is delivered to the surface that saw the press),
        release at the target."""
        fx, fy = from_xy
        tx, ty = to_xy
        self.hold(fx, fy)
        steps = 12
        for i in range(1, steps + 1):
            self._to(
                fx + (tx - fx) * i // steps,
                fy + (ty - fy) * i // steps,
            )
            time.sleep(0.02)
        self.lift()


def main() -> int:
    """The CLI lane: `sudo python3 scripts/proof/pr_inject.py 30 31 66`.

    Emits the named keycodes as tap() pairs, 100 ms apart. Returns 0.
    """
    codes = [int(arg) for arg in sys.argv[1:]] or _letter_codes()[:3]
    with UinputKeyboard() as keyboard:
        for code in codes:
            keyboard.tap(code)
            time.sleep(0.1)
    print(f"injected: {len(codes)} key(s): {codes}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
