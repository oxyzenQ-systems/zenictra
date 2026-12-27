# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The survival battery (night-frontier-Z3).

The environment-survival leg: the two claims the README's licensing
section has carried since the start — "hotplug-safe and
suspend-safe" — were architecture's word, not an instrument's. This
battery is the instrument (the no-claims-without-proof law closing
on itself):

  - The hotplug rows ride every seat (the runner and every
    above-floor KVM leg): input devices churn AROUND the tap while
    it observes, the way a real desk does — a second keyboard
    plugged and unplugged in rounds, and one destroyed mid-press
    (the yanked-dongle shape, a keydown whose release never
    exists). The fentry hook sits on input_event() itself, ahead
    of every device, so the claim to prove is empirical: the
    letters injected on the SURVIVING keyboard still arrive after
    every round of churn, the destroyed keyboard's press arrives
    exactly once with its missing release changing nothing, and
    the dropped ledger stays at zero (a hole in the delivery
    would have to be counted, not felt).
  - The suspend row rides the KVM legs only, by explicit request
    of the guest's init (the ZENMASS_SUSPEND environment): the
    runner lane never suspends itself — a CI hypervisor it does
    not own is nobody's to freeze — so the flag is the gate, the
    runner prints the honest named-skip row instead, and the
    guest performs a REAL ACPI S3 suspend-to-memory with an RTC
    alarm wake (the q35 machine the e2e lane boots carries the
    RTC; the alarm fires inside the guest and the kernel's own
    suspend path runs for real). The row proves the whole
    survival surface at once, on a hold carried ACROSS the
    freeze: the pin plane's object ids are still the SAME objects
    after the thaw (map_id/prog_id read from the pins' own
    fdinfo, the sm_tap verifier row's own lane), the letters
    still arrive, the hold's post-thaw keyup still lifts its
    touch on the touchscreen wire (the BTN_TOUCH edge, read from
    the evdev node — the wire is the witness), and the dropped
    ledger never grew.

The kernel-side facts this module rides, verified against the
tree: the maps' kernel-visible names are the static symbols
(control, events, dropped — ebpf/src/main.rs), so ids are read
from the PINS themselves, never filtered out of a tool's global
list; the dropped ledger is a one-entry Array<u64> whose value
the player polls — a pin on bpffs cannot be read(2)ed, so the
row reads it through bpf(BPF_MAP_LOOKUP_ELEM) on the pin's own
fd (the kernel's own syscall ABI, the sm_tap discipline).

What this battery deliberately does NOT prove, stated: the host
side of a physical suspend (S3 on real hardware has firmware the
VM does not carry), and the compositor's own resume path (sway
re-arms its frame clocks; the battery proves the TAP and the
PLAYER survive, not the display server's internal state machine).
Both limits are named in the audit record, not hidden.

The naming law (the minor-bump-only contract): no verb, no flag,
no new surface — a battery module inside scripts/, riding the
existing supermassive lanes, like sm_economy before it.
"""

from __future__ import annotations

import ctypes
import os
import sys
import time

sys.dont_write_bytecode = True

_REPO_ROOT = os.path.dirname(
    os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
)
_PROOF_DIR = os.path.join(_REPO_ROOT, "scripts", "proof")
if _PROOF_DIR not in sys.path:
    sys.path.insert(0, _PROOF_DIR)

from pr_inject import EV_KEY, UinputKeyboard, letter_for_code  # noqa: E402
from pr_window import _PlayerReader  # noqa: E402
from sm_report import Ledger, Step  # noqa: E402

# The letters the hotplug rows type on the SURVIVING keyboard (q,
# w on the planted row, supermassive-test.py's MASS_CONFIG). The
# churn keyboards press 'a' (code 30) — a domain letter NOT on the
# planted row, so its print can never be mistaken for the awaited
# survivor's letter (the player prints every domain letter,
# bubble-bound or not — the ring is FIFO, so the churn's 'a'
# arriving is implied by the later 'q' arriving, and the counts
# tell the whole story).
_SURVIVOR_AWAIT_CODE = 16  # q — awaited after every churn round
_SURVIVOR_POST_CODE = 17   # w — awaited after the mid-press destroy
_CHURN_CODE = 30           # a — the churn keyboards' own letter

# The churn cadence: rounds of plug/unplug around the tap, each
# followed by one typed letter on the surviving keyboard. Ten
# rounds is a desk's afternoon, compressed.
_CHURN_ROUNDS = 10

# The planted row is all tap-mode (MASS_CONFIG's shape), so the
# suspend row plants its OWN config for its own player — the
# pr_click discipline (a battery-owned layout, never a hand edit):
# one hold bubble (w) and one tap bubble (e), both well inside the
# 1280x720 proof seat.
_SUSPEND_CONFIG = (
    "[global]\n"
    "opacity = 0.8\n"
    'gradient_start = "#a855f7"\n'
    'gradient_end = "#808080"\n'
    "size_px = 48\n\n"
    '[[bubbles]]\nkey = "w"\nx = 300\ny = 400\nmode = "hold"\n\n'
    '[[bubbles]]\nkey = "e"\nx = 700\ny = 300\nmode = "tap"\n\n'
)
_HOLD_CODE = 17   # w — the hold carried across the freeze
_HOLD_LETTER = "w"
_POST_CODE = 18   # e — the tap that must arrive after the thaw

# The S3 timing: the RTC alarm fires at +5 s; the wall budget for
# the whole freeze/thaw cycle (a wedged guest must never hang the
# battery — the fail line, not a hang, names a suspend that never
# returned).
_RTC_WAKE_OFFSET_S = 5
# The pin plane the rows read (src/ebpf/pin.rs's own names).
_PIN_DIR = "/sys/fs/bpf/zenictra"
_PIN_TAP = f"{_PIN_DIR}/tap"
_PIN_CONTROL = f"{_PIN_DIR}/control"
_PIN_EVENTS = f"{_PIN_DIR}/events"
_PIN_DROPPED = f"{_PIN_DIR}/dropped"

# bpf(2) through the kernel's own syscall ABI (the sm_tap
# discipline, verbatim): __NR_bpf per arch, BPF_OBJ_GET for the
# pins' fds, BPF_MAP_LOOKUP_ELEM for the dropped ledger's value.
# A pin on bpffs cannot be open(2)ed or read(2)ed — the kernel's
# own syscall surface IS the instrument.
_BPF_NR = {"x86_64": 321, "aarch64": 280}
_BPF_OBJ_GET = 7
_BPF_MAP_LOOKUP_ELEM = 1

_LIBC = ctypes.CDLL(None, use_errno=True)
_LIBC.syscall.restype = ctypes.c_long


class _BpfPathAttr(ctypes.Structure):
    """union bpf_attr's pathname member (a u64 pointer at offset 0 —
    the only field BPF_OBJ_GET reads)."""

    _fields_ = [("pathname", ctypes.c_uint64)]


class _BpfLookupAttr(ctypes.Structure):
    """union bpf_attr's map_lookup_elem view: the map fd, a pointer
    to the key, a pointer to the value buffer — the three fields
    BPF_MAP_LOOKUP_ELEM reads."""

    _fields_ = [
        ("map_fd", ctypes.c_uint32),
        ("pad", ctypes.c_uint32),
        ("key", ctypes.c_uint64),
        ("value", ctypes.c_uint64),
    ]


def _bpf_obj_get(pin: str) -> tuple[int, str]:
    """The pinned object's own fd: (fd, "") or (-1, the named
    reason). One bpf(2) syscall, no wrapper — the kernel's ABI
    (sm_tap's own helper, kept verbatim so both rows ride the
    same bytes)."""
    machine = os.uname().machine
    nr = _BPF_NR.get(machine)
    if nr is None:
        return -1, f"no __NR_bpf mapping for {machine}"
    buf = ctypes.create_string_buffer(os.fsencode(pin))
    attr = _BpfPathAttr(
        ctypes.cast(buf, ctypes.c_void_p).value or 0
    )
    ctypes.set_errno(0)
    rc = _LIBC.syscall(
        ctypes.c_long(nr),
        ctypes.c_long(_BPF_OBJ_GET),
        ctypes.byref(attr),
        ctypes.c_long(ctypes.sizeof(attr)),
    )
    if rc < 0:
        err = ctypes.get_errno()
        return -1, f"bpf(BPF_OBJ_GET, {pin}) failed: {os.strerror(err)} ({err})"
    return int(rc), ""


def _read_control_slot(slot: int) -> tuple[int | None, str]:
    """The control map's slot value through the kernel's own bpf(2)
    lane: BPF_OBJ_GET the pin, BPF_MAP_LOOKUP_ELEM the slot, the fd
    closed after (the leave-no-residue law). (value, "") or (None,
    the named reason). The PLAYER_PID slot (1) is the same lane `off`
    wakes — the batteries read the player's own pid through the
    product's own contract (night-frontier-Z12/Z13)."""
    machine = os.uname().machine
    nr = _BPF_NR.get(machine)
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


def _pin_fdinfo(pin: str) -> tuple[dict[str, str], str]:
    """The pin's fdinfo fields (map_id for a map pin, prog_id and
    prog_type for the program pin): ({}, "") on success or
    ({}, the named reason). The fd opens through BPF_OBJ_GET and
    closes the moment the read is done (the leave-no-residue law)."""
    fd, why = _bpf_obj_get(pin)
    if fd < 0:
        return {}, why
    try:
        try:
            with open(f"/proc/self/fdinfo/{fd}", encoding="utf-8") as fh:
                text = fh.read()
        except OSError as exc:
            return {}, f"/proc/self/fdinfo/{fd} does not read: {exc}"
    finally:
        try:
            os.close(fd)
        except OSError:
            pass
    facts: dict[str, str] = {}
    for line in text.splitlines():
        key, sep, value = line.partition(":")
        if sep:
            facts[key.strip()] = value.strip()
    return facts, ""


def _read_dropped() -> tuple[int | None, str]:
    """The overflow ledger's current count through the kernel's own
    bpf(BPF_MAP_LOOKUP_ELEM) on the dropped pin's fd: (count, "")
    or (None, the named reason). The value is a u64 at key 0
    (Array<u64> with one entry, grow-only — ebpf/src/main.rs)."""
    machine = os.uname().machine
    nr = _BPF_NR.get(machine)
    if nr is None:
        return None, f"no __NR_bpf mapping for {machine}"
    fd, why = _bpf_obj_get(_PIN_DROPPED)
    if fd < 0:
        return None, why
    try:
        key = ctypes.c_uint32(0)
        value = ctypes.c_uint64(0)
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
                f"bpf(BPF_MAP_LOOKUP_ELEM, dropped) failed: "
                f"{os.strerror(err)} ({err})"
            )
        return int(value.value), ""
    finally:
        try:
            os.close(fd)
        except OSError:
            pass


def _survival_ids() -> tuple[dict[str, int] | None, str]:
    """The pin plane's live object ids, read from the pins THEMSELVES
    (the tap program's prog_id, the control and events maps'
    map_ids) — the kernel's identity for the objects, not a name
    filtered out of a tool's list. After a thaw the pins must hold
    the SAME ids: a re-created object would carry a new one, and
    the row would name it."""
    prog, why = _pin_fdinfo(_PIN_TAP)
    if why:
        return None, f"the tap pin does not read: {why}"
    control, why = _pin_fdinfo(_PIN_CONTROL)
    if why:
        return None, f"the control pin does not read: {why}"
    events, why = _pin_fdinfo(_PIN_EVENTS)
    if why:
        return None, f"the events pin does not read: {why}"
    try:
        return {
            "tap": int(prog["prog_id"]),
            "control": int(control["map_id"]),
            "events": int(events["map_id"]),
        }, ""
    except (KeyError, ValueError) as exc:
        return None, (
            f"the pins' fdinfo does not carry the id fields ({exc}) — "
            "an unexpected fdinfo shape"
        )


def _spawn_player(seat_env: list[str], binary: str):
    """The player on the shared seat, stdout piped for the reader."""
    import subprocess

    return subprocess.Popen(
        seat_env + [binary, "on", "-v"],
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
    )


def _drain_player(seat_env: list[str], binary: str, player) -> None:
    """The every-exit-path drain (the battery's own contract): off
    is idempotent, the player is reaped or killed, never leaked."""
    import subprocess

    subprocess.run(seat_env + [binary, "off"],
                   capture_output=True, timeout=30)
    try:
        player.wait(timeout=10)
    except subprocess.TimeoutExpired:
        player.kill()


def _dropped_row(led: Ledger, before: tuple[int | None, str],
                 what: str) -> bool:
    """The ledger's honesty row: the overflow count read now against
    the count read before the chaos — never grown, or the row is
    red with both numbers named."""
    after, why = _read_dropped()
    if after is None or before[0] is None:
        led.fail_row(
            f"the dropped ledger reads clean through {what}",
            "the dropped pin could not be read (before="
            f"{before[0]}, after={after}, reason: {why or before[1]}) — "
            "the instrument lost its own read",
        )
        return False
    if after == before[0]:
        led.pass_row(
            f"the dropped ledger reads clean through {what}",
            f"{after} dropped before, {after} after — the delivery held "
            "without one silent loss",
        )
        return True
    led.fail_row(
        f"the dropped ledger reads clean through {what}",
        f"the ledger grew from {before[0]} to {after} — "
        f"{after - before[0]} event(s) never reached the player",
    )
    return False


def hotplug_battery(led: Ledger, binary: str, seat_env: list[str],
                    injector: UinputKeyboard) -> None:
    """The churn rows: input devices come and go around the tap.

    Row 1 (the churn): a SECOND keyboard lives and dies in rounds
    while the tap observes; after every round one letter rides the
    SURVIVING keyboard (the battery's own injector) and must
    arrive. A missed letter is a FAIL with the round named — the
    tap would have had to lose the fentry lane to miss it. The
    dropped ledger brackets the whole churn: zero, or red.

    Row 2 (the mid-press destroy): the second keyboard dies
    keydown-first, its key never released — the exact shape of a
    yanked dongle. The tap is passive by law (no grab, no state on
    the device), so the destroy can leave nothing behind: the row
    asserts the destroyed keyboard's own press arrived exactly
    once, and the next letter on the surviving keyboard arrives
    with the delivery unharmed — no stray, no echo, no loss.
    """
    with Step(led, "the input churn around the tap"):
        player = _spawn_player(seat_env, binary)
        try:
            assert player.stdout is not None
            reader = _PlayerReader(player.stdout.fileno())
            if not reader.gate_on_seen.wait(10):
                led.fail_row(
                    "the player spawns for the churn",
                    "the gate-on banner never arrived within 10 s; "
                    f"the player's own words: {reader.snapshot()}",
                )
                return
            time.sleep(0.5)

            dropped_before = _read_dropped()
            arrived = 0
            churn_arrived = 0
            for round_no in range(1, _CHURN_ROUNDS + 1):
                # A second keyboard plugs in, types one letter, and
                # unplugs — the desk's afternoon, one round. The
                # churn letter ('a') is not the awaited letter ('q'),
                # and BOTH are awaited directly: the reader's
                # await_letter is CONSUMPTIVE (it pops the deque as
                # it scans — the first live run counted zero churn
                # letters because the survivor's await had already
                # eaten them), so a post-hoc count of the deque can
                # never tell the story. The churn's 'a' is awaited
                # with its own before-press timestamp, the
                # survivor's 'q' with its own; both arrivals are
                # counted, both are named if either misses.
                try:
                    t_churn = time.monotonic()
                    with UinputKeyboard() as churn_dev:
                        churn_dev.press(_CHURN_CODE)
                        churn_a = reader.await_letter(
                            letter_for_code(_CHURN_CODE), since=t_churn,
                            timeout=3.0,
                        )
                        time.sleep(0.05)
                except OSError as exc:
                    led.fail_row(
                        "the input churn keeps arriving",
                        f"round {round_no}: the churn keyboard refused to "
                        f"live: {exc}",
                    )
                    return
                if churn_a is None:
                    led.fail_row(
                        "the input churn keeps arriving",
                        f"round {round_no}: the churn keyboard's own letter "
                        "never reached the player — the plug/unplug round "
                        f"lost its delivery; {reader.snapshot()}",
                    )
                    return
                churn_arrived += 1
                # The surviving keyboard's letter: q on the planted
                # row. The since is captured BEFORE the press (the
                # await_letter contract, pr_window's own law).
                t0 = time.monotonic()
                injector.press(_SURVIVOR_AWAIT_CODE)
                seen = reader.await_letter(
                    letter_for_code(_SURVIVOR_AWAIT_CODE), since=t0, timeout=3.0
                )
                if seen is None:
                    led.fail_row(
                        "the input churn keeps arriving",
                        f"round {round_no}: the surviving keyboard's "
                        "letter never reached the player after the churn "
                        f"round — the tap lost the delivery; {reader.snapshot()}",
                    )
                    return
                arrived += 1

            if arrived == _CHURN_ROUNDS and churn_arrived == _CHURN_ROUNDS:
                led.pass_row(
                    "the input churn keeps arriving",
                    f"{arrived}/{_CHURN_ROUNDS} survivor letters and "
                    f"{churn_arrived}/{_CHURN_ROUNDS} churn letters "
                    "arrived, one pair per plug/unplug round of a second "
                    "keyboard around the tap — the fentry lane sits ahead "
                    "of every device, empirically",
                )
            else:
                led.fail_row(
                    "the input churn keeps arriving",
                    f"{arrived}/{_CHURN_ROUNDS} survivor letters, "
                    f"{churn_arrived}/{_CHURN_ROUNDS} churn letters "
                    "arrived — a round's delivery went missing",
                )
            _dropped_row(led, dropped_before, "the input churn")

            # Row 2: the destroy lands keydown-first. The churn
            # keyboard's 'a' press reaches the player (a domain
            # letter on a live device — the tap observes it); the
            # release never exists. The reader's await_letter is
            # CONSUMPTIVE (it pops the deque as it scans — the
            # second live run's lesson: a before/after count of the
            # deque can never tell this story, the awaits hold the
            # arrivals and the leftovers hold the echoes), so the
            # row's evidence is three-sided: the churn 'a' must
            # ARRIVE (awaited with its own before-press timestamp —
            # the no-loss half), the survivor's 'w' after it must
            # ARRIVE (the delivery-whole half), and whatever still
            # sits in the deque after both awaits must carry NO
            # letter stamped after the churn press — a duplicate or
            # a stray would sit there unconsumed (the no-echo
            # half).
            try:
                churn_dev = UinputKeyboard()
                churn_dev.__enter__()
                t_churn = time.monotonic()
                churn_dev.press(_CHURN_CODE)
                # The destroyed keyboard's own press is AWAITED
                # directly (the consumptive-reader lesson from the
                # first live run): its 'a' must arrive exactly once,
                # awaited with its own before-press timestamp.
                churn_a = reader.await_letter(
                    letter_for_code(_CHURN_CODE), since=t_churn, timeout=3.0
                )
                time.sleep(0.05)
                churn_dev.__exit__(None, None, None)
            except OSError as exc:
                led.fail_row(
                    "a destroyed keyboard leaves the delivery whole",
                    f"the mid-press destroy refused to run: {exc}",
                )
                return
            if churn_a is None:
                led.fail_row(
                    "a destroyed keyboard leaves the delivery whole",
                    f"the destroyed keyboard's own press never arrived; "
                    f"{reader.snapshot()}",
                )
                return
            t0 = time.monotonic()
            injector.press(_SURVIVOR_POST_CODE)
            seen = reader.await_letter(
                letter_for_code(_SURVIVOR_POST_CODE), since=t0, timeout=3.0
            )
            if seen is None:
                led.fail_row(
                    "a destroyed keyboard leaves the delivery whole",
                    f"the letter after the mid-press destroy never "
                    f"arrived; {reader.snapshot()}",
                )
                return
            # The no-echo half: both awaited letters were CONSUMED by
            # their awaits, so the deque now holds only what was never
            # awaited — a duplicate 'a', a second 'w', or any stray
            # letter stamped after the churn press would sit here
            # unconsumed. The window tolerance is await_letter's own
            # (the since contract, pr_window's law).
            strays = []
            while reader.letters:
                letter, arrival = reader.letters.popleft()
                if arrival >= t_churn - 0.002:
                    strays.append(letter)
            if not strays:
                led.pass_row(
                    "a destroyed keyboard leaves the delivery whole",
                    "the destroyed keyboard's press arrived exactly once, "
                    "its missing release changed nothing, and the next "
                    "letter on the surviving keyboard arrived with "
                    "nothing stray behind them — the tap holds no state "
                    "on any device",
                )
            else:
                led.fail_row(
                    "a destroyed keyboard leaves the delivery whole",
                    f"stray letter(s) rode the reader after the destroy: "
                    f"{strays} — an echo or a duplicate the destroyed "
                    "keyboard could never have sent twice",
                )
        finally:
            _drain_player(seat_env, binary, player)


def _classify_s3(state_path: str, wakealarm: str,
                 fake_write=None, clock=None) -> tuple[str, str]:
    """The S3 classifier, path-parameterized so the local dry-run
    (scripts/dev/dryrun-survival.py) can drive it against a fake
    sysfs tree — the same discipline sm_economy's parser dry-run
    rides. The battery calls it with the real paths, no fake
    write, and the real clock.

    Returns (outcome, detail) where outcome is "thawed", "absent",
    or "refused":
      - "thawed": the state file swallowed "mem" and the write
        BLOCKED through a real freeze — CLOCK_BOOTTIME (the clock
        that includes suspend time; CLOCK_MONOTONIC deliberately
        does not) jumps forward by the sleep. The first live run
        taught this the hard way: the kernel froze for real (its
        own log carried "Waking up from system sleep state S3",
        the dmesg stamps five seconds apart) while monotonic read
        0.12 s — the classifier called a real freeze a no-op and
        went red on a PASSing suspend. The clock IS the bug
        difference; boottime is the honest one.
      - "absent": the guest's ACPI carries no S3 (no state file, or
        no mem in its supported list) — the honest named-absence
        shape.
      - "refused": the surface exists but the cycle could not run —
        the RTC could not arm, the mem write failed, or it returned
        without freezing (the fail line; the guest init arms the
        flag only on legs that passed the same probe, so a refused
        cycle here is red, never skipped).
    """
    _monotonic = (clock or time).monotonic
    _wall = (clock or time).time
    _boottime = (
        lambda: time.clock_gettime(time.CLOCK_BOOTTIME)
        if clock is None else clock.boottime()
    )

    def _write(path: str, data: str) -> None:
        if fake_write is not None:
            fake_write(path, data)
            return
        with open(path, "w", encoding="utf-8") as fh:
            fh.write(data)

    if not os.path.exists(state_path):
        return "absent", f"{state_path} does not exist on this guest"
    try:
        supported = open(state_path, encoding="utf-8").read()
    except OSError as exc:
        return "absent", f"{state_path} unreadable: {exc}"
    if "mem" not in supported.split():
        # The state file doubles as the supported-modes list; a
        # guest without S3 lists it empty or with freeze/disk only.
        return "absent", f"this guest's supported states: {supported.strip()!r}"
    if not os.path.exists(wakealarm):
        return "refused", (
            f"the RTC wake alarm is missing ({wakealarm}) — the battery's "
            "own wake source cannot arm"
        )

    # Arm the RTC alarm: a wall-clock epoch write; the alarm fires
    # while the OS sleeps and the RTC's own domain wakes the
    # machine (the q35 default machine carries the alarm-capable
    # RTC; the guest init probed it before arming the flag).
    try:
        _write(wakealarm, "0\n")  # clear any armed alarm first
        _write(wakealarm, f"{int(_wall()) + _RTC_WAKE_OFFSET_S}\n")
    except OSError as exc:
        return "refused", f"the RTC wakealarm could not be armed: {exc}"

    boot_before = _boottime()
    clock_before = _monotonic()
    wall_before = _wall()
    try:
        _write(state_path, "mem\n")
    except OSError as exc:
        return "refused", f"the S3 write refused: {exc}"
    # The write returns only on the resume path. The boottime jump
    # is the sleep's own proof — the clock that counts suspend
    # time; a no-op write returns instantly with both clocks
    # standing. (monotonic is reported alongside for the log, never
    # the verdict: it stops by design under suspend.)
    boot_jump = _boottime() - boot_before
    clock_jump = _monotonic() - clock_before
    wall_jump = _wall() - wall_before
    if boot_jump < 1.0:
        return (
            "refused",
            f"the mem write returned in {boot_jump:.2f} s of boottime "
            f"(monotonic read {clock_jump:.2f} s — it stops under suspend "
            "by design) — the kernel never froze (a no-op state write, "
            "not a suspend)",
        )
    return "thawed", (
        f"frozen {boot_jump:.1f} s by the boottime clock "
        f"({wall_jump:.1f} s wall, monotonic {clock_jump:.2f} s — it "
        "stops under suspend by design) — the kernel's own suspend and "
        "resume paths ran"
    )


def _one_s3_cycle() -> tuple[str, str]:
    """One freeze/thaw cycle on the REAL sysfs surface (the
    battery's own call into the classifier)."""
    return _classify_s3("/sys/power/state",
                        "/sys/class/rtc/rtc0/wakealarm")


def suspend_battery(led: Ledger, binary: str, user: str,
                    seat_env: list[str],
                    injector: UinputKeyboard) -> None:
    """The suspend row (the KVM legs, the ZENMASS_SUSPEND gate).

    One player on its own planted config (the hold row), one held
    touch, one REAL ACPI S3 cycle: the RTC alarm wakes the guest,
    the battery proves the tap's whole surface survived the thaw —
    the pin plane's object ids unchanged (the kernel re-creates
    nothing), the letters still delivered, the hold's keyup still
    lifts its touch on the touchscreen wire, the dropped ledger
    never grew. The wire is the witness (pr_click's own law): the
    touchscreen's evdev node is read raw, BTN_TOUCH's edges name
    the plant and the lift.
    """
    import subprocess

    if os.environ.get("ZENMASS_SUSPEND") != "1":
        # The named note (the honesty law, the NOTE shape): the
        # runner lane never suspends a hypervisor it does not own,
        # so the row rides as provenance there — printed, never
        # counted, never a verdict the grep sees. The guest init
        # arms the flag on the legs it owns, and there the rows
        # are real PASS/FAIL. (A SKIP would be wrong twice over:
        # the full lane is strict — a skip is red — and the
        # runner's posture is a named standing fact, not a missing
        # instrument.)
        led.info(
            "the suspend row rides the guest lane",
            "ZENMASS_SUSPEND is not armed — this seat is not the "
            "battery's own micro-VM, and a CI hypervisor nobody owns is "
            "nobody's to freeze (the runner lane's standing posture, "
            "named in the audit record); the KVM legs carry the row",
        )
        return
    if not os.path.exists("/sys/class/rtc/rtc0/wakealarm"):
        led.fail_row(
            "the suspend instrument arms",
            "no /sys/class/rtc/rtc0/wakealarm on this guest — the "
            "battery's own wake source is missing (the guest init "
            "arms the flag only on legs that carry it)",
        )
        return

    from pr_click import BTN_TOUCH, EvdevReader, _find_node

    # The hold row's own config home: the suspend battery plants
    # its OWN layout (one hold, one tap) the way pr_click plants
    # PROOF_CONFIG — never a hand edit of the shared seat's state.
    # The config home rides the seat's env (XDG_CONFIG_HOME points
    # at the seat's workdir), so the plant lands inside the seat's
    # own directory, chowned to the session user like every other
    # battery-owned file there.
    config_home = None
    for i, token in enumerate(seat_env):
        if token.startswith("XDG_CONFIG_HOME="):
            config_home = token.split("=", 1)[1]
            break
    if config_home is None:
        led.fail_row(
            "the suspend row plants its hold row",
            "the seat env carries no XDG_CONFIG_HOME — the battery "
            "cannot plant its own layout",
        )
        return
    planted_dir = os.path.join(config_home, "zenictra")
    os.makedirs(planted_dir, exist_ok=True)
    planted = os.path.join(planted_dir, "zenictra.toml")
    with open(planted, "w", encoding="utf-8") as fh:
        fh.write(_SUSPEND_CONFIG)
    # The path-security law (night-masterzen-4): the config must
    # be owned by the running user and never group/world-writable
    # — the battery obeys the law it proves.
    os.chmod(planted, 0o600)
    subprocess.run(["chown", "-R", user, config_home], check=True, timeout=15)

    player = _spawn_player(seat_env, binary)
    touchscreen = None
    try:
        assert player.stdout is not None
        reader = _PlayerReader(player.stdout.fileno())
        if not reader.gate_on_seen.wait(10):
            led.fail_row(
                "the player spawns for the suspend row",
                f"the gate-on banner never arrived within 10 s; "
                f"the player's own words: {reader.snapshot()}",
            )
            return
        # The touchscreen's node must exist BEFORE the freeze (its
        # post-thaw behavior is the claim).
        touchscreen = _find_node("zenictra-virtual-touchscreen", timeout=10)
        if touchscreen is None:
            led.fail_row(
                "the touchscreen node exists for the suspend row",
                "no zenictra-virtual-touchscreen device appeared in "
                "/proc/bus/input/devices within 10 s",
            )
            return
        evdev = EvdevReader(touchscreen)
        try:
            # The hold lands BEFORE the freeze: w (mode = hold on
            # the planted row) goes down, its touch plants on the
            # touchscreen wire, and the freeze arrives mid-hold —
            # the exact shape of a suspend pressed into a game.
            t0 = time.monotonic()
            injector.press(_HOLD_CODE)
            seen = reader.await_letter(_HOLD_LETTER, since=t0, timeout=3.0)
            if seen is None:
                led.fail_row(
                    "the hold lands before the freeze",
                    f"the hold's letter never reached the player; "
                    f"{reader.snapshot()}",
                )
                return
            mark = len(evdev.events)
            evdev.collect(0.3)
            btn_down = [e for e in evdev.events[mark:]
                        if e[0] == EV_KEY and e[1] == BTN_TOUCH and e[2] == 1]
            if not btn_down:
                led.fail_row(
                    "the hold lands before the freeze",
                    "the touchscreen wire never carried the BTN_TOUCH "
                    f"down edge: {evdev.events[mark:]}",
                )
                return
            led.pass_row(
                "the hold lands before the freeze",
                "the held touch is on the wire (BTN_TOUCH 1) as the "
                "freeze arrives",
            )

            ids_before, why = _survival_ids()
            if ids_before is None:
                led.fail_row("the pin plane's ids read before the freeze", why)
                return
            dropped_before = _read_dropped()

            # The freeze itself. A refused S3 (the write failing or
            # never freezing) is a FAIL — the guest init armed the
            # flag, so this seat promised the cycle. An absent S3
            # (the pocket's kernel carries no mem state) is the
            # honest named row.
            outcome, detail = _one_s3_cycle()
            if outcome == "absent":
                # The guest carried no mem state: a CONTRADICTION —
                # the init gates the flag on the S3 probe passing,
                # so an armed leg that then finds no mem state had
                # its surface change under the battery's feet (the
                # probe raced a module load, or the sysfs shape
                # shifted between the init and the row). Red, with
                # the contradiction named — never a skip that would
                # hide an instrument that lied.
                led.fail_row(
                    "the guest suspends and resumes under the tap",
                    f"the S3 cycle vanished after the init armed the flag: "
                    f"{detail} — the instrument's own gate and the row "
                    "disagree",
                )
                return
            if outcome == "refused":
                led.fail_row(
                    "the guest suspends and resumes under the tap",
                    f"the S3 cycle refused: {detail}",
                )
                return
            led.pass_row("the guest suspends and resumes under the tap", detail)

            # Claim 1: the ids. The same objects, or the kernel
            # re-created something behind the pins — red with both
            # ids named the moment they disagree.
            ids_after, why = _survival_ids()
            if ids_after is None:
                led.fail_row(
                    "the pinned objects survive the thaw as the same ids",
                    f"the post-thaw read failed: {why}",
                )
                return
            drifted = {
                name: (ids_before[name], ids_after[name])
                for name in ids_before
                if ids_after.get(name) != ids_before[name]
            }
            if drifted:
                led.fail_row(
                    "the pinned objects survive the thaw as the same ids",
                    f"the thaw re-created object(s): {drifted} — the pins "
                    "would be holding strangers",
                )
            else:
                led.pass_row(
                    "the pinned objects survive the thaw as the same ids",
                    f"tap(prog {ids_before['tap']}), control(map "
                    f"{ids_before['control']}), events(map "
                    f"{ids_before['events']}) — the kernel re-created "
                    "nothing behind the pins",
                )

            # Claim 2: the delivery. One letter after the thaw must
            # arrive — the ring buffer's wakeup and the player's
            # poll loop both survived the freeze.
            t0 = time.monotonic()
            injector.press(_POST_CODE)
            seen = reader.await_letter(
                letter_for_code(_POST_CODE), since=t0, timeout=5.0
            )
            if seen is not None:
                led.pass_row(
                    "the delivery survives the thaw",
                    "the post-thaw letter arrived — the ring buffer's "
                    "wakeup and the player's loop both carry the letter",
                )
            else:
                led.fail_row(
                    "the delivery survives the thaw",
                    f"the post-thaw letter never arrived; {reader.snapshot()}",
                )

            # Claim 3: the held touch lifts. The keyup after the
            # thaw must lift the hold's own slot on the wire — the
            # BTN_TOUCH 0 edge the resume path could have eaten.
            mark = len(evdev.events)
            t0 = time.monotonic()
            injector.release(_HOLD_CODE)
            evdev.collect(0.5)
            btn_up = [e for e in evdev.events[mark:]
                      if e[0] == EV_KEY and e[1] == BTN_TOUCH and e[2] == 0]
            if btn_up:
                led.pass_row(
                    "the held touch lifts after the thaw",
                    "the post-thaw keyup lifted the hold's own slot — the "
                    "BTN_TOUCH 0 edge rode the wire (no stuck finger "
                    "survives the resume)",
                )
            else:
                led.fail_row(
                    "the held touch lifts after the thaw",
                    f"the BTN_TOUCH up edge never rode the wire: "
                    f"{evdev.events[mark:]}",
                )

            # Claim 4: the ledger. The freeze must not have cost a
            # single event.
            _dropped_row(led, dropped_before, "the freeze and thaw")
        finally:
            evdev.close()
    finally:
        _drain_player(seat_env, binary, player)
        # The hold row's config goes back the way the seat found
        # it: the batteries after this one (the idle witness, the
        # render metrics' samples) ride the planted MASS_CONFIG
        # row, and the shared seat's config home is theirs — the
        # suspend battery plants its own layout for its own player
        # and restores the engine's own contract layout on the way
        # out (the battery-owned-config discipline, both
        # directions; the replant is the engine's own constant,
        # imported — no mirror to drift).
        try:
            config_home = None
            for token in seat_env:
                if token.startswith("XDG_CONFIG_HOME="):
                    config_home = token.split("=", 1)[1]
                    break
            if config_home is not None:
                planted = os.path.join(config_home, "zenictra",
                                       "zenictra.toml")
                # The engine module's name carries a dash (it is a
                # script, not an importable package name — the first
                # live run's ModuleNotFoundError taught that), so
                # the replant reads the engine's own constant
                # through the file loader: no mirror to drift, no
                # importable-name assumption.
                import importlib.util

                engine_path = os.path.join(
                    os.path.dirname(os.path.abspath(__file__)),
                    "supermassive-test.py",
                )
                spec = importlib.util.spec_from_file_location(
                    "supermassive_test", engine_path
                )
                if spec is None or spec.loader is None:
                    print(
                        "note: the suspend row's config restore could not "
                        f"load the engine module at {engine_path}",
                        flush=True,
                    )
                    return
                engine = importlib.util.module_from_spec(spec)
                spec.loader.exec_module(engine)
                with open(planted, "w", encoding="utf-8") as fh:
                    fh.write(engine.MASS_CONFIG)
                os.chmod(planted, 0o600)
                subprocess.run(["chown", "-R", user, config_home],
                               check=True, timeout=15)
        except OSError as exc:
            # The restore is the battery's own housekeeping, not a
            # verdict: a failure here cannot fail a row that
            # already passed, but it must never be silent either —
            # the engine's stdout carries it for the log.
            print(f"note: the suspend row's config restore: {exc}", flush=True)
