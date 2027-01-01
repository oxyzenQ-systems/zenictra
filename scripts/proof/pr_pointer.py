# SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The edit battery's pointer (night-masterclass-2): a Wayland client.

The proof seat boots sway with WLR_BACKENDS=headless, and wlroots
creates ONLY the backends named there. The session therefore owns no
libinput backend: no /dev/uinput mouse can ever reach the seat, the
seat owns no pointer device, advertises no pointer capability, and
the player (by the Wayland contract) never binds a wl_pointer. The
first two CI runs of the edit battery lost every press to exactly
this. The uinput keyboard is unaffected - the eBPF tap reads it, not
the compositor.

The pointer that does reach the seat is the one the Wayland
protocol carries: zwlr_virtual_pointer_v1. sway adds the virtual
pointer to its seat as an input device (that is what raises the
pointer capability), and every motion and button the client sends
rides the compositor's own pointer dispatch - the focus by input
region, the enter and motion events, the implicit grab. That is the
lane the product depends on. What this battery does not exercise is
a kernel evdev pointer; the click battery covers that on the
player's own injector.

Pure stdlib. The wire format is libwayland's: a message is the
object id, then the size and opcode packed as one word, then the
arguments. Every request is followed by a round trip (wl_display
sync) that returns only after the compositor has processed it, so
no gesture depends on a sleep or a race. Run with --selftest to
exercise the codec against a fake compositor on a socket.

Not for the owner's desktop: the battery only.
"""

from __future__ import annotations

import os
import socket
import struct
import sys
import tempfile
import threading
import time

sys.dont_write_bytecode = True

SYNC_TIMEOUT_S = 5.0           # a request the compositor never answered
WALK_STEPS = 12                # the small motions of one walk
WALK_GAP_S = 0.02              # the pause between two walk motions

# Object ids the client allocates (the display is always 1, the
# registry the first object it asks for).
_DISPLAY = 1
_REGISTRY = 2
_FIRST_FREE = 3

# The requests this client sends. An opcode is the request's INDEX
# among its interface's requests in the protocol XML - not its `since`
# version (wl_registry.bind is since 3 and opcode 0; reading the two
# apart cost a CI round). Read from wayland.xml and wlroots 0.17's
# wlr-virtual-pointer-unstable-v1.xml; the selftest pins the table.
_DISPLAY_SYNC = 0
_DISPLAY_GET_REGISTRY = 1
_REGISTRY_BIND = 0
_MANAGER_CREATE_VIRTUAL_POINTER = 0
_POINTER_MOTION_ABSOLUTE = 1
_POINTER_BUTTON = 2
_POINTER_FRAME = 4

# The events this client can receive, as argument signatures in their
# protocol XMLs' order: u = uint, s = a length-prefixed string.
_EVENTS = {
    "wl_display": {0: "uus", 1: "u"},     # error(object, code, message), delete_id
    "wl_registry": {0: "usu", 1: "u"},   # global(name, interface, version), global_remove
    "wl_callback": {0: "u"},             # done
}

_HEADER = struct.Struct("<II")
_U32 = struct.Struct("<I")
_BUTTON_LEFT = 0x110                     # BTN_LEFT, linux/input-event-codes.h
_BUTTON_RIGHT = 0x111                   # BTN_RIGHT, linux/input-event-codes.h
_BUTTON_RELEASED = 0                     # WL_POINTER_BUTTON_STATE_RELEASED
_BUTTON_PRESSED = 1                      # WL_POINTER_BUTTON_STATE_PRESSED


class SeatPointerError(Exception):
    """A named step of the pointer lane failed."""


def _pad4(raw: bytes) -> bytes:
    return raw + b"\0" * (-len(raw) % 4)


def encode(obj: int, opcode: int, args: tuple) -> bytes:
    """One message on the wire. An argument is (kind, value) with kind
    'u' (uint), 'i' (int), 'n' (a new object id, sent as a uint) or
    's' (a string: a uint length that COUNTS the terminating NUL,
    then the bytes and the NUL, padded to the word boundary - the
    rule libwayland's connection.c marshals and verifies)."""
    body = b""
    for kind, value in args:
        if kind == "u" or kind == "n":
            body += _U32.pack(value)
        elif kind == "i":
            body += struct.pack("<i", value)
        elif kind == "s":
            raw = value.encode("utf-8")
            body += _U32.pack(len(raw) + 1) + _pad4(raw + b"\0")
        else:
            raise SeatPointerError(f"unknown argument kind {kind!r}")
    size = _HEADER.size + len(body)
    return _HEADER.pack(obj, (size << 16) | opcode) + body


def decode_header(head: bytes) -> tuple[int, int, int]:
    """The first word pair of a message: (object, opcode, the whole
    message's size in bytes)."""
    if len(head) < _HEADER.size:
        raise SeatPointerError("a message shorter than its header")
    obj, word = _HEADER.unpack_from(head, 0)
    size, opcode = word >> 16, word & 0xFFFF
    if size < _HEADER.size or size % 4:
        raise SeatPointerError(f"a message size of {size} bytes")
    return obj, opcode, size


def decode(data: bytes) -> tuple[int, int, bytes]:
    """One whole message off the wire: (object, opcode, the argument
    bytes)."""
    obj, opcode, size = decode_header(data)
    if size > len(data):
        raise SeatPointerError(f"a message size of {size} over {len(data)} bytes")
    return obj, opcode, data[_HEADER.size:size]


def decode_args(signature: str, body: bytes) -> list:
    """The values of a message's arguments in the signature's order."""
    values = []
    offset = 0
    for kind in signature:
        if kind == "s":
            if offset + _U32.size > len(body):
                raise SeatPointerError("a string argument without its length")
            (length,) = _U32.unpack_from(body, offset)
            offset += _U32.size
            if length == 0 or offset + length > len(body):
                raise SeatPointerError("a string argument longer than its message")
            if body[offset + length - 1] != 0:
                raise SeatPointerError("a string argument without its terminating NUL")
            values.append(body[offset:offset + length - 1].decode("utf-8", "replace"))
            offset += len(_pad4(body[offset:offset + length]))
        else:
            if offset + _U32.size > len(body):
                raise SeatPointerError("a word argument beyond its message")
            (value,) = _U32.unpack_from(body, offset)
            values.append(value)
            offset += _U32.size
    return values


def _now_ms() -> int:
    return int(time.monotonic() * 1000) & 0xFFFFFFFF


class SeatPointer:
    """A virtual pointer held on the compositor's seat.

    open() connects, discovers the seat and the virtual-pointer
    manager, binds both and creates the pointer; the pointer stays
    on the seat until close(). Every motion and button is one
    request followed by a round trip.
    """

    def __init__(self, runtime_dir: str, display: str, width: int, height: int) -> None:
        self.runtime_dir = runtime_dir
        self.display = display
        self.width = width
        self.height = height
        self.sock: socket.socket | None = None
        self.next_id = _FIRST_FREE
        self.globals: dict[str, tuple[int, int]] = {}   # interface -> (name, version)
        self.pointer_id = 0

    def __enter__(self) -> "SeatPointer":
        self.open()
        return self

    def __exit__(self, exc_type, exc, tb) -> bool:
        self.close()
        return False

    # ── the wire ────────────────────────────────────────────────────────

    def _new_id(self) -> int:
        self.next_id += 1
        return self.next_id - 1

    def _send(self, obj: int, opcode: int, *args) -> None:
        assert self.sock is not None
        try:
            self.sock.sendall(encode(obj, opcode, args))
        except OSError as exc:
            raise SeatPointerError(f"the socket write: {exc}") from exc

    def _read_exact(self, count: int) -> bytes:
        assert self.sock is not None
        data = b""
        while len(data) < count:
            try:
                chunk = self.sock.recv(count - len(data))
            except socket.timeout as exc:
                raise SeatPointerError("the compositor never answered the round trip") from exc
            except OSError as exc:
                raise SeatPointerError(f"the socket read: {exc}") from exc
            if not chunk:
                raise SeatPointerError("the compositor closed the connection")
            data += chunk
        return data

    def _read_message(self) -> tuple[int, int, bytes]:
        obj, opcode, size = decode_header(self._read_exact(_HEADER.size))
        return obj, opcode, self._read_exact(size - _HEADER.size)

    def _sync(self) -> None:
        """wl_display.sync, then read until its callback is done. A
        wl_display.error on the way is the compositor's own verdict
        and ends the lane with its message; the registry's globals
        are kept as they arrive."""
        callback = self._new_id()
        self._send(_DISPLAY, _DISPLAY_SYNC, ("n", callback))
        while True:
            obj, opcode, body = self._read_message()
            if obj == _DISPLAY and opcode == 0:
                code, message = decode_args(_EVENTS["wl_display"][0], body)[1:]
                raise SeatPointerError(f"the compositor's protocol error {code}: {message}")
            if obj == _REGISTRY and opcode == 0:
                name, interface, version = decode_args(_EVENTS["wl_registry"][0], body)
                self.globals[interface] = (name, version)
            if obj == callback and opcode == 0:
                return

    # ── the lane ─────────────────────────────────────────────────────────

    def open(self) -> str:
        """Put the pointer on the seat. Returns the seat's own name
        for the row's detail."""
        path = self.display
        if not os.path.isabs(path):
            path = os.path.join(self.runtime_dir, path)
        try:
            self.sock = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
            self.sock.settimeout(SYNC_TIMEOUT_S)
            self.sock.connect(path)
        except OSError as exc:
            raise SeatPointerError(f"the display socket {path}: {exc}") from exc
        self._send(_DISPLAY, _DISPLAY_GET_REGISTRY, ("n", _REGISTRY))
        self._sync()
        wanted = ("wl_seat", "zwlr_virtual_pointer_manager_v1")
        missing = [name for name in wanted if name not in self.globals]
        if missing:
            raise SeatPointerError("the compositor advertises no " + ", ".join(missing))
        seat_id = self._new_id()
        manager_id = self._new_id()
        self.pointer_id = self._new_id()
        seat_name = self.globals["wl_seat"][0]
        self._send(
            _REGISTRY, _REGISTRY_BIND,
            ("u", seat_name), ("s", "wl_seat"), ("u", 1), ("n", seat_id),
        )
        self._send(
            _REGISTRY, _REGISTRY_BIND,
            ("u", self.globals["zwlr_virtual_pointer_manager_v1"][0]),
            ("s", "zwlr_virtual_pointer_manager_v1"), ("u", 1), ("n", manager_id),
        )
        self._send(
            manager_id, _MANAGER_CREATE_VIRTUAL_POINTER, ("u", seat_id), ("n", self.pointer_id),
        )
        self._sync()
        return f"a virtual pointer on the seat's global {seat_name}"

    def close(self) -> None:
        """Take the pointer off the seat: the connection's end
        destroys every object the client created."""
        if self.sock is not None:
            try:
                self.sock.close()
            finally:
                self.sock = None

    def move(self, x: int, y: int) -> None:
        """Absolute motion to the pixel on the proof output. The
        compositor takes the fraction raw / extent, so the pixel and
        the output's pixel count are sent as they are; a frame
        closes the motion."""
        self._send(
            self.pointer_id, _POINTER_MOTION_ABSOLUTE,
            ("u", _now_ms()), ("u", x), ("u", y), ("u", self.width), ("u", self.height),
        )
        self._send(self.pointer_id, _POINTER_FRAME)
        self._sync()

    def press(self) -> None:
        """Press the left button; it stays down until release()."""
        self._send(
            self.pointer_id, _POINTER_BUTTON,
            ("u", _now_ms()), ("u", _BUTTON_LEFT), ("u", _BUTTON_PRESSED),
        )
        self._send(self.pointer_id, _POINTER_FRAME)
        self._sync()

    def release(self) -> None:
        """Release the left button."""
        self._send(
            self.pointer_id, _POINTER_BUTTON,
            ("u", _now_ms()), ("u", _BUTTON_LEFT), ("u", _BUTTON_RELEASED),
        )
        self._send(self.pointer_id, _POINTER_FRAME)
        self._sync()

    def press_right(self) -> None:
        """Press the RIGHT button (night-masterzen-1: the edit
        gesture's wire — three right-clicks on a bubble's ring)."""
        self._send(
            self.pointer_id, _POINTER_BUTTON,
            ("u", _now_ms()), ("u", _BUTTON_RIGHT), ("u", _BUTTON_PRESSED),
        )
        self._send(self.pointer_id, _POINTER_FRAME)
        self._sync()

    def release_right(self) -> None:
        """Release the right button."""
        self._send(
            self.pointer_id, _POINTER_BUTTON,
            ("u", _now_ms()), ("u", _BUTTON_RIGHT), ("u", _BUTTON_RELEASED),
        )
        self._send(self.pointer_id, _POINTER_FRAME)
        self._sync()

    def click_right(self, x: int, y: int) -> None:
        """One right-click at the pixel: move, press, release."""
        self.move(x, y)
        self.press_right()
        self.release_right()

    def click(self, x: int, y: int) -> None:
        """One click at the pixel: move, press, release."""
        self.move(x, y)
        self.press()
        self.release()

    def hold(self, x: int, y: int) -> None:
        """Move to the pixel and press the button - it stays down."""
        self.move(x, y)
        self.press()

    def drag(self, from_xy: tuple[int, int], to_xy: tuple[int, int]) -> None:
        """The held drag as one gesture: press at the grab point, walk
        the pointer with the button down (the Wayland implicit grab:
        every motion is delivered to the surface that saw the press),
        release at the target."""
        self.hold(*from_xy)
        self.walk(from_xy, to_xy)
        self.release()

    def walk(self, from_xy: tuple[int, int], to_xy: tuple[int, int]) -> None:
        """Twelve small motions so the compositor streams each one."""
        fx, fy = from_xy
        tx, ty = to_xy
        for step in range(1, WALK_STEPS + 1):
            self.move(
                fx + (tx - fx) * step // WALK_STEPS,
                fy + (ty - fy) * step // WALK_STEPS,
            )
            time.sleep(WALK_GAP_S)


# ── The selftest: a fake compositor on a real socket ─────────────────────
# The pointer request signatures the fake compositor reads, by opcode.
_POINTER_REQUESTS = {
    _POINTER_MOTION_ABSOLUTE: "uuuuu",
    _POINTER_BUTTON: "uuu",
    _POINTER_FRAME: "",
}


def _fake_compositor(server: socket.socket, log: list, fail_create: bool) -> None:
    """One connection on an already listening socket: answer the
    registry, the binds and the syncs, and log every request the
    client sends. With fail_create the manager's request is answered
    with a protocol error instead."""
    conn, _ = server.accept()
    seat_id = manager_id = pointer_id = 0

    def send(obj: int, opcode: int, *args) -> None:
        conn.sendall(encode(obj, opcode, args))

    try:
        while True:
            head = conn.recv(_HEADER.size)
            if not head:
                break
            obj, opcode, size = decode_header(head)
            body = conn.recv(size - _HEADER.size)
            if obj == _DISPLAY and opcode == _DISPLAY_GET_REGISTRY:
                for name, interface, version in (
                    (7, "wl_seat", 9), (12, "zwlr_virtual_pointer_manager_v1", 2),
                ):
                    send(_REGISTRY, 0, ("u", name), ("s", interface), ("u", version))
                log.append(("get_registry", decode_args("n", body)[0]))
            elif obj == _DISPLAY and opcode == _DISPLAY_SYNC:
                callback = decode_args("n", body)[0]
                send(callback, 0, ("u", 0))
            elif obj == _REGISTRY:
                name, interface, version, new_id = decode_args("usun", body)
                if interface == "wl_seat":
                    seat_id = new_id
                    log.append(("bind", interface, name, version, new_id))
                else:
                    manager_id = new_id
                    log.append(("bind", interface, name, version, new_id))
            elif obj == manager_id:
                if fail_create:
                    send(_DISPLAY, 0, ("u", obj), ("u", 3), ("s", "no pointer for this seat"))
                else:
                    seat, pointer_id = decode_args("un", body)
                    log.append(("create", seat, pointer_id))
            elif obj == pointer_id:
                signature = _POINTER_REQUESTS.get(opcode)
                if signature is None:
                    break
                values = decode_args(signature, body) if signature else []
                log.append(("pointer", opcode, values[1:] if values else []))
    except OSError:
        pass
    conn.close()
    server.close()


def _selftest() -> bool:
    """The codec against the fake compositor: the discovery, the two
    binds, the pointer's creation, and every gesture's exact words."""
    ok = True

    def check(label: str, condition: bool) -> None:
        nonlocal ok
        print(("PASS: " if condition else "FAIL: ") + label)
        ok = ok and condition

    # The wire bytes of one bind, written out by hand from libwayland's
    # rules (connection.c): the second word is size << 16 | opcode with
    # the size counting the 8-byte header (object 2, opcode 3, 32
    # bytes), and a string length that counts the terminating NUL. The
    # fake compositor shares this module's codec, so only a literal can
    # hold the codec to the real format - the first CI run lost the seat
    # to exactly that string word.
    bind = bytes.fromhex(
        "02000000" "00002000" "07000000" "08000000"
        "776c5f73" "65617400" "01000000" "04000000"
    )
    check(
        "the wire bytes of a bind match libwayland's format",
        encode(_REGISTRY, _REGISTRY_BIND, (("u", 7), ("s", "wl_seat"), ("u", 1), ("n", 4))) == bind
        and decode_args("usun", bind[8:]) == [7, "wl_seat", 1, 4],
    )
    short = bind[:12] + bytes.fromhex("07000000") + bind[16:]
    try:
        decode_args("usun", short)
        refused = False
    except SeatPointerError:
        refused = True
    check("a string length that leaves out the NUL is refused", refused)
    # The opcodes as the protocol XMLs order their requests: wl_display
    # sync, get_registry; wl_registry bind; the manager's
    # create_virtual_pointer; the pointer's motion_absolute, button,
    # frame.
    check(
        "the request opcodes are the XMLs' request indexes",
        (_DISPLAY_SYNC, _DISPLAY_GET_REGISTRY, _REGISTRY_BIND,
         _MANAGER_CREATE_VIRTUAL_POINTER, _POINTER_MOTION_ABSOLUTE,
         _POINTER_BUTTON, _POINTER_FRAME) == (0, 1, 0, 0, 1, 2, 4),
    )

    for label, fail_create in (("the lane", False), ("the protocol-error lane", True)):
        workdir = tempfile.mkdtemp(prefix="zenptr-")
        path = os.path.join(workdir, "wayland-test")
        log: list = []
        server = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        server.bind(path)
        server.listen(1)
        server.settimeout(10.0)
        thread = threading.Thread(
            target=_fake_compositor, args=(server, log, fail_create), daemon=True,
        )
        thread.start()
        pointer = SeatPointer(workdir, "wayland-test", 1280, 720)
        try:
            note = pointer.open()
            opened = True
        except SeatPointerError as exc:
            note = str(exc)
            opened = False
        if fail_create:
            check(f"{label}: the error carries the compositor's message",
                  not opened and "no pointer for this seat" in note)
            pointer.close()
        else:
            check(f"{label}: the pointer opened", opened and "global 7" in note)
            try:
                pointer.move(324, 244)
                pointer.press()
                pointer.walk((309, 229), (700, 460))
                pointer.release()
                pointer.click(500, 600)
            except SeatPointerError as exc:
                check(f"{label}: the gestures ran ({exc})", False)
            pointer.close()
        thread.join(timeout=10)
        if not fail_create:
            check(f"{label}: the registry was asked once",
                  log[0] == ("get_registry", _REGISTRY))
            check(f"{label}: the seat and the manager were bound at version 1",
                  log[1] == ("bind", "wl_seat", 7, 1, 4)
                  and log[2] == ("bind", "zwlr_virtual_pointer_manager_v1", 12, 1, 5))
            check(f"{label}: the pointer was created on the bound seat",
                  log[3] == ("create", 4, 6))
            gestures = [entry for entry in log[4:] if entry[0] == "pointer"]
            motions = [g[2] for g in gestures if g[1] == _POINTER_MOTION_ABSOLUTE]
            buttons = [g[2] for g in gestures if g[1] == _POINTER_BUTTON]
            check(f"{label}: the absolute motion carries pixel and extent",
                  motions[0] == [324, 244, 1280, 720] and motions[-1] == [500, 600, 1280, 720])
            check(f"{label}: the walk is twelve motions",
                  len(motions) == 2 + WALK_STEPS and motions[1] == [341, 248, 1280, 720]
                  and motions[12] == [700, 460, 1280, 720])
            check(f"{label}: the button words are press, release, press, release",
                  [b[1] for b in buttons] == [1, 0, 1, 0]
                  and all(b[0] == _BUTTON_LEFT for b in buttons))
            check(f"{label}: every gesture is closed by a frame",
                  sum(1 for g in gestures if g[1] == _POINTER_FRAME) == len(motions) + len(buttons))
    print(f"SELFTEST-VERDICT: {'PASS' if ok else 'FAIL'}")
    return ok


def main() -> int:
    """The selftest lane: `python3 scripts/proof/pr_pointer.py --selftest`."""
    return 0 if _selftest() else 1


if __name__ == "__main__":
    raise SystemExit(main())


def fold_boot_window(
    runtime_dir: str,
    display: str,
    width: int,
    height: int,
    settle_s: float = 0.5,
) -> str:
    """Fold the boot-open oQs-control window on a seat
    (night-cybermaster-5, the owner's ask: `zenictra on` starts with
    the window already standing). One console click folds it through
    its own fade — the measurement batteries (the idle contract, the
    render metrics) fold it to keep measuring the QUIET player their
    rows pin: a standing window repaints its living backdrop at the
    rim's own pace by design, and that liveliness is UI, never the
    engine's idle floor. Returns the note for the caller's ledger;
    raises SeatPointerError when the pointer cannot open. The console
    parks in the reserved top-right corner until it is dragged (the
    config's own law), so its center is (width - 36, 36) — the corner
    at (width - 60, 12) plus half the 48 px bubble.
    """
    pointer = SeatPointer(runtime_dir, display, width, height)
    pointer.open()
    try:
        time.sleep(settle_s)  # the player's wl_pointer bind settle
        pointer.click(width - 36, 36)
        time.sleep(settle_s)  # the fold's fade (180 ms) and repaint
    finally:
        pointer.close()
    return (
        f"the standing window folded on one console click at "
        f"({width - 36}, 36) — the idle floor is the engine's alone"
    )
