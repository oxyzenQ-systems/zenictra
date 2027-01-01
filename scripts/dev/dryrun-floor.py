# SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The floor certificate's dry-run (night-frontier-Z16, move 2).

Every control FAILS as designed. The controls here are the pure half
of sm_floor.py, pinned against the REAL tap object and synthetic
traces:

  - the shape derivation: the real ELF to the symbol (3 maps by name,
    1 program section), a synthetic ELF whose maps section carries a
    SECTION symbol beside its OBJECT symbols (the section symbol must
    not count), a missing or malformed object naming its reason;
  - every floor's arithmetic against the shape it derives from;
  - the judge: at the floor, one member short (the member named), the
    no-op detach, a verb without a floor (red by law);
  - the spend parser over strace's spellings: pid prefixes, unfinished
    lines, the bpf command split, the uinput ioctl's three spellings,
    the open of /dev/uinput, the families summed;
  - the rows through the REAL allowlist battery's verb walk over a
    scripted seat: the traces written by a stubbed strace, the pin
    plane a temp directory the stub plants and removes, the player's
    window stubbed — every floor row and the plane's row judged by the
    real code, then the walk's red shapes: a pin never planted, a map
    never created, a foreign pin on the plane, an object that does not
    read (no floor derivable — every verb red by law).

Run: python3 -I scripts/dev/dryrun-floor.py
"""

from __future__ import annotations

import os
import struct
import subprocess
import sys
import tempfile
import types

sys.dont_write_bytecode = True

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, os.path.join(REPO, "scripts", "supermassive"))
sys.path.insert(0, os.path.join(REPO, "scripts", "proof"))

import sm_allowlist  # noqa: E402
import sm_floor  # noqa: E402
import sm_report  # noqa: E402

FAILURES = 0
CHECKS = 0


def check(name: str, ok: bool, detail: str = "") -> None:
    global FAILURES, CHECKS
    CHECKS += 1
    mark = "PASS" if ok else "FAIL"
    print(f"[{mark}] {name}" + (f" — {detail}" if detail else ""))
    if not ok:
        FAILURES += 1


# ── The synthetic traces (strace's own shapes) ─────────────────────────────

_EXEC = '4242 execve("/usr/local/bin/zenictra", ["zenictra", "{verb}"], 0x7ff0 /* 40 vars */) = 0'


def _attach_trace(maps: int = 3, pins: int = 5, chowns: int = 6) -> str:
    names = ["control", "events", "dropped"][:maps]
    lines = [_EXEC.format(verb="attach"),
             '4242 openat(AT_FDCWD, "/sys/kernel/btf/vmlinux", O_RDONLY|O_CLOEXEC) = 3',
             "4242 read(3, ...", "<... read resumed>"]
    for n in names:
        lines.append(f'4242 bpf(BPF_MAP_CREATE, {{map_type=BPF_MAP_TYPE_ARRAY, map_name="{n}", ...}}, 128) = 4')
    lines.append("4242 bpf(BPF_PROG_LOAD, {prog_type=BPF_PROG_TYPE_TRACING, ...}, 148) = 7")
    lines.append("4242 bpf(BPF_RAW_TRACEPOINT_OPEN, {name=NULL, prog_fd=7}, 16) = 8")
    for i, n in zip(range(pins), ["tap_link", "tap", "control", "events", "dropped"]):
        lines.append(f'4242 bpf(BPF_OBJ_PIN, {i}, "/sys/fs/bpf/zenictra/{n}") = 0')
    lines.append("4242 bpf(BPF_MAP_UPDATE_ELEM, 4, [0], [0], 0) = 0")
    lines.append('4242 mkdir("/sys/fs/bpf/zenictra", 0777) = 0')
    for n in ["", "/tap_link", "/tap", "/control", "/events", "/dropped"][:chowns]:
        lines.append(f'4242 chown("/sys/fs/bpf/zenictra{n}", 1000, 1000) = 0')
    lines.append('4242 openat(AT_FDCWD, "/var/lib/zenictra/attestation.log", O_WRONLY|O_APPEND|O_CREAT, 0644) = 9')
    lines.append("4242 write(9, \"v2 ...\", 120) = 120")
    return "\n".join(lines) + "\n"


def _on_trace(devices: int = 1, maps: int = 3) -> str:
    lines = [_EXEC.format(verb="on")]
    for _ in range(devices):
        lines.append('4242 openat(AT_FDCWD, "/dev/uinput", O_RDWR|O_NONBLOCK) = 4')
        lines.append("4242 ioctl(4</dev/uinput>, UI_SET_EVBIT, EV_ABS) = 0")
        lines.append("4242 ioctl(4</dev/uinput>, UI_DEV_CREATE) = 0")
    for n in ["dropped", "events", "control"][:maps]:
        lines.append(f'4242 bpf(BPF_OBJ_GET, 0, "/sys/fs/bpf/zenictra/{n}", 0) = 5')
    lines.append("4242 bpf(BPF_MAP_UPDATE_ELEM, 7, [0], [1], 0) = 0")
    return "\n".join(lines) + "\n"


_OFF_TRACE = "\n".join([
    _EXEC.format(verb="off"),
    '4242 bpf(BPF_OBJ_GET, 0, "/sys/fs/bpf/zenictra/control", 0) = 4',
    "4242 bpf(BPF_MAP_UPDATE_ELEM, 4, [0], [0], 0) = 0",
    "4242 kill(4243, SIGUSR1) = 0",
]) + "\n"


def _detach_trace(pins: int = 5, dir_gone: bool = True) -> str:
    lines = [_EXEC.format(verb="detach")]
    for n in ["tap_link", "tap", "control", "events", "dropped"][:pins]:
        lines.append(f'4242 unlinkat(AT_FDCWD, "/sys/fs/bpf/zenictra/{n}", 0) = 0')
    if dir_gone:
        lines.append('4242 rmdir("/sys/fs/bpf/zenictra") = 0')
    return "\n".join(lines) + "\n"


_NOOP_TRACE = _EXEC.format(verb="detach") + "\n"


# ── The shape, from the real ELF and from a synthetic one ──────────────────


def shape_controls() -> None:
    shape, why = sm_floor.elf_shape()
    check("the real tap object derives its shape: 3 maps by name, 1 program",
          shape is not None and shape == sm_floor.Shape(3, 1, ("control", "dropped", "events")),
          f"{shape} — {why}")

    with tempfile.TemporaryDirectory() as tmp:
        # sections: null, .text, maps, fentry/input_event, .symtab, .strtab, .shstrtab
        # — a laid-out object: the symbol table, then its strings, then
        # the section names, then the headers (nothing overlapping).
        names = b"\x00.text\x00maps\x00fentry/input_event\x00.symtab\x00.strtab\x00.shstrtab\x00"
        symstr = b"\x00one\x00two\x00maps\x00sec\x00"

        def sym(name: int, info: int, shndx: int) -> bytes:
            return struct.pack("<IBBHQQ", name, info, 0, shndx, 0, 4)

        # the null symbol, the maps section's SECTION symbol (must not
        # count as a map), and the two OBJECT map symbols.
        symtab = sym(0, 0, 0) + sym(14, 3, 2) + sym(1, 0x11, 2) + sym(5, 0x11, 2)

        def align8(value: int) -> int:
            return (value + 7) & ~7

        text_off, maps_off, prog_off = 0x40, 0x48, 0x50
        sym_off = 0x60
        str_off = sym_off + len(symtab)
        shstr_off = align8(str_off + len(symstr))
        shoff = align8(shstr_off + len(names))
        sections = [
            (0, 0, 0, 0, 0, 0),               # null
            (1, 1, text_off, 0, 8, 0),          # .text PROGBITS
            (7, 1, maps_off, 0, 8, 0),          # maps PROGBITS
            (12, 1, prog_off, 0, 16, 0),        # fentry/input_event
            (30, 2, sym_off, 0, len(symtab), 5),  # .symtab (link -> .strtab)
            (38, 3, str_off, 0, len(symstr), 0),  # .strtab
            (47, 3, shstr_off, 0, len(names), 0),  # .shstrtab
        ]
        data = bytearray(shoff + 64 * 7)
        data[0:4] = b"\x7fELF"
        struct.pack_into("<Q", data, 0x28, shoff)
        struct.pack_into("<HHH", data, 0x3A, 64, 7, 6)
        data[shstr_off:shstr_off + len(names)] = names
        data[str_off:str_off + len(symstr)] = symstr
        data[sym_off:sym_off + len(symtab)] = symtab
        for i, (name, typ, off, addr, size, link) in enumerate(sections):
            struct.pack_into("<IIQQQQIIQQ", data, shoff + i * 64,
                             name, typ, 0, addr, off, size, link, 0, 0, 0)
        path = os.path.join(tmp, "tap.o")
        with open(path, "wb") as fh:
            fh.write(data)
        shape, why = sm_floor.elf_shape(path)
        check("a synthetic object: its two OBJECT map symbols counted, the SECTION symbol not",
              shape is not None and shape.maps == 2 and shape.progs == 1
              and shape.map_names == ("one", "two"), f"{shape} — {why}")
        shape, why = sm_floor.elf_shape(os.path.join(tmp, "missing.o"))
        check("a missing object derives no shape, its reason named",
              shape is None and "never opened" in why, why)
        bad = os.path.join(tmp, "bad.o")
        with open(bad, "wb") as fh:
            fh.write(b"not an elf at all")
        shape, why = sm_floor.elf_shape(bad)
        check("a malformed object is refused by name", shape is None and "not an ELF" in why, why)


# ── The floors and the judge ───────────────────────────────────────────────


def floor_controls() -> None:
    shape = sm_floor.Shape(3, 1, ("control", "dropped", "events"))
    pins = shape.maps + shape.progs + 1
    attach = sm_floor.floors("attach", shape.maps, shape.progs)
    check("attach's floor follows the shape: every map created, the program loaded, every pin planted",
          attach["bpf:BPF_MAP_CREATE"] == shape.maps and attach["bpf:BPF_PROG_LOAD"] == shape.progs
          and attach["bpf:link"] == 1 and attach["bpf:BPF_OBJ_PIN"] == pins
          and attach["bpf:BPF_MAP_UPDATE_ELEM"] == 1, str(attach))
    check("the root verb's hand-over: the directory and every pin (maps + program + link + 1)",
          attach["chown"] == pins + 1 and attach["mkdir"] == 1
          and attach["open"] == 1 and attach["write"] == 1, str(attach))
    on = sm_floor.floors("on", shape.maps, shape.progs)
    check("on's floor: every map pin opened, the gate written, the device born",
          on["bpf:BPF_OBJ_GET"] == shape.maps and on["bpf:BPF_MAP_UPDATE_ELEM"] == 1
          and on["open:/dev/uinput"] == 1 and on["ioctl:UI_DEV_CREATE"] == 1, str(on))
    two_dev = sm_floor.floors("on", 2, 1, devices=2)
    check("the device count is the shape's, never typed in the floor",
          two_dev["ioctl:UI_DEV_CREATE"] == 2 and two_dev["bpf:BPF_OBJ_GET"] == 2, str(two_dev))
    off = sm_floor.floors("off", shape.maps, shape.progs)
    check("off's floor: the control pin, the gate closed, the bell",
          off == {"bpf:BPF_OBJ_GET": 1, "bpf:BPF_MAP_UPDATE_ELEM": 1, "kill": 1, "execve": 1}, str(off))
    standing = sm_floor.floors("detach", shape.maps, shape.progs)
    absent = sm_floor.floors("detach", shape.maps, shape.progs, plane_stands=False)
    check("detach owes every pin and the directory while the plane stands; an absent plane owes nothing but the run",
          standing == {"unlink": pins, "rmdir": 1, "execve": 1}
          and absent == {"execve": 1}, f"{standing} {absent}")
    try:
        sm_floor.floors("status", shape.maps, shape.progs)
        check("a verb the table does not name raises", False, "no raise")
    except KeyError as exc:
        check("a verb the table does not name raises", exc.args == ("status",), repr(exc))

    ok, text, short = sm_floor.judge("attach", sm_floor.spend_from_lines(_attach_trace().splitlines()),
                                     shape.maps, shape.progs)
    check("the judge passes a spend at its floor, every member named with its counts",
          ok and not short and "bpf:BPF_OBJ_PIN 5/5" in text and "chown 6/6" in text and "shape: 3 maps" in text,
          text)
    ok, text, short = sm_floor.judge("attach", sm_floor.spend_from_lines(_attach_trace(maps=2).splitlines()),
                                     shape.maps, shape.progs)
    check("a map never created is BELOW the floor, the member named",
          not ok and short == ["bpf:BPF_MAP_CREATE 2/3"] and "BELOW the floor" in text, text)
    ok, text, short = sm_floor.judge("attach", sm_floor.spend_from_lines(_attach_trace(pins=4).splitlines()),
                                     shape.maps, shape.progs)
    check("a pin never planted is BELOW the floor",
          not ok and short == ["bpf:BPF_OBJ_PIN 4/5"], text)
    ok, text, short = sm_floor.judge("attach", sm_floor.spend_from_lines(_attach_trace(chowns=5).splitlines()),
                                     shape.maps, shape.progs)
    check("a hand-over that skipped a pin is BELOW the floor",
          not ok and short == ["chown 5/6"], text)
    counts = sm_floor.spend_from_lines([
        "1 bpf(BPF_LINK_CREATE, {prog_fd=7}, 32) = 8",
        "2 bpf(BPF_RAW_TRACEPOINT_OPEN, {name=NULL, prog_fd=7}, 16) = 9",
    ])
    check("the link's two spellings sum into one step (the loader's own lane is the raw open)",
          counts["bpf:link"] == 2 and counts["bpf:BPF_LINK_CREATE"] == 1
          and counts["bpf:BPF_RAW_TRACEPOINT_OPEN"] == 1, str(counts))
    ok, text, short = sm_floor.judge("attach", sm_floor.spend_from_lines(_NOOP_TRACE.splitlines()),
                                    shape.maps, shape.progs)
    check("an attach that never opened the link is BELOW the floor, the link member named",
          not ok and "bpf:link 0/1" in short, f"{short} {text}")
    ok, text, _ = sm_floor.judge("detach", sm_floor.spend_from_lines(_NOOP_TRACE.splitlines()),
                                shape.maps, shape.progs, plane_stands=False)
    check("the no-op detach passes its (empty) floor and names the absent plane",
          ok and "honest no-op" in text, text)
    ok, text, _ = sm_floor.judge("detach", sm_floor.spend_from_lines(_NOOP_TRACE.splitlines()),
                                shape.maps, shape.progs, plane_stands=True)
    check("the same trace under a standing plane owes every pin",
          not ok and "unlink 0/5" in text, text)
    ok, text, short = sm_floor.judge("status", {}, shape.maps, shape.progs)
    check("a verb without a floor is red by law",
          not ok and "no floor is named" in text and short == ["verb:status"], text)


# ── The spend parser ──────────────────────────────────────────────────────


def parser_controls() -> None:
    counts = sm_floor.spend_from_lines([
        '4242 execve("/x", ["x"], 0 /* 2 vars */) = 0',
        "4242 bpf(BPF_MAP_CREATE, {map_type=BPF_MAP_TYPE_ARRAY, ...}, 128) = 4<0.000012>",
        "4243  bpf(BPF_OBJ_PIN, 8, \"/sys/fs/bpf/zenictra/tap\") = 0",
        "4242 bpf(0x1 /* BPF_??? */, 0, 0) = -1",
        "4242 ioctl(4</dev/uinput>, UI_DEV_CREATE) = 0",
        "4242 ioctl(5, _IO('U', 1)) = 0",
        "4242 ioctl(6, 0x5501, 0) = 0",
        "4242 ioctl(4, UI_SET_EVBIT, EV_ABS) = 0",
        '4242 openat(AT_FDCWD, "/dev/uinput", O_RDWR|O_NONBLOCK) = 4',
        '4242 open("/dev/uinput", O_RDWR) = 4',
        '4242 openat(AT_FDCWD, "/etc/hosts", O_RDONLY) = 7',
        '4242 unlinkat(AT_FDCWD, "/sys/fs/bpf/zenictra/tap", 0) = 0',
        '4242 unlink("/x") = 0',
        '4242 chown("/a", 1, 1) = 0',
        '4242 fchownat(AT_FDCWD, "/b", 1, 1, 0) = 0',
        '4242 mkdir("/d", 0777) = 0',
        '4242 mkdirat(AT_FDCWD, "/e", 0777) = 0',
        '4242 rmdir("/d") = 0',
        "4242 kill(7, SIGUSR1) = 0",
        "<unfinished ...>",
        "4243 <... futex resumed>) = 0",
        "4242 +++ exited with 0 +++",
        "--- SIGCHLD {si_signo=SIGCHLD, si_code=CLD_EXITED} ---",
        "",
    ])
    check("the bpf lane splits by its command; an undecoded command is named UNKNOWN, never dropped",
          counts["bpf:BPF_MAP_CREATE"] == 1 and counts["bpf:BPF_OBJ_PIN"] == 1
          and counts["bpf:UNKNOWN"] == 1 and counts["bpf"] == 3, str(counts))
    check("the device's creation ioctl in all three spellings, the setup ioctl not counted",
          counts["ioctl:UI_DEV_CREATE"] == 3 and counts["ioctl"] == 4, str(counts))
    check("the open of /dev/uinput in both spellings; the family counts every open",
          counts["open:/dev/uinput"] == 2 and counts["open"] == 3, str(counts))
    check("the families sum their spellings",
          counts["unlink"] == 2 and counts["chown"] == 2 and counts["mkdir"] == 2, str(counts))
    check("unfinished lines, resumptions, exits and signals are not syscalls",
          counts.get("execve") == 1 and "exited" not in counts and "SIGCHLD" not in counts, str(counts))


# ── The rows through the REAL allowlist walk over a scripted seat ─────────


class _FakeSub:
    PIPE = subprocess.PIPE
    STDOUT = subprocess.STDOUT
    DEVNULL = subprocess.DEVNULL
    TimeoutExpired = subprocess.TimeoutExpired

    def run(self, argv, **k):
        # the on branch's own stop: the traced off — its -o names the
        # trace the real strace would write
        if "-o" in argv:
            with open(argv[argv.index("-o") + 1], "w", encoding="utf-8") as fh:
                fh.write(_OFF_TRACE)
        return types.SimpleNamespace(returncode=0, stdout=b"", stderr=b"")

    def Popen(self, argv, **k):
        # the parked `on` window: the fake strace writes the trace the
        # real one would (the -o argument names it)
        path = argv[argv.index("-o") + 1]
        with open(path, "w", encoding="utf-8") as fh:
            fh.write(_on_trace())
        return _FakePlayer()


class _FakePlayer:
    def __init__(self) -> None:
        self.stdout = types.SimpleNamespace(fileno=lambda: 0)

    def wait(self, timeout=None):
        return 0

    def poll(self):
        return 0

    def kill(self):
        return None


def _walk(plane_dir: str, *, attach_trace: str | None = None,
          detach_pins: int = 5, extra_pin: bool = False,
          shape_override=None) -> sm_report.Ledger:
    """The REAL sm_allowlist.battery over a scripted seat: the strace
    stub writes each verb's canned trace (the attach stub plants the
    plane in `plane_dir`, the detach stub with a standing plane removes
    it), the player's window is a fake."""
    fake_pr = types.ModuleType("pr_window")
    fake_pr._PlayerReader = lambda fd: types.SimpleNamespace(
        gate_on_seen=types.SimpleNamespace(wait=lambda t: True), snapshot=lambda: "gate on")
    saved = (sm_allowlist._trace_verb, sm_allowlist.subprocess, sm_allowlist.shutil.which,
             sm_allowlist.time.sleep, sm_floor.PIN_DIR, sm_floor.PINS,
             sm_allowlist._LIFETIME_TABLE, sys.modules.get("pr_window"))
    sm_allowlist.shutil.which = lambda name: "/usr/bin/strace"
    sm_allowlist.time.sleep = lambda s: None
    sm_allowlist.subprocess = _FakeSub()
    sys.modules["pr_window"] = fake_pr
    # The root-lifetime table planted for THIS host's line (the
    # dry-run's walk must judge the row green against a planted
    # pin — the real table is calibration-open, its forcing red is
    # the LIVE lane's own first-run shape, planted in the judge's
    # direct controls below).
    try:
        with open("/proc/sys/kernel/osrelease", encoding="utf-8") as fh:
            _release = fh.read().strip()
    except OSError:
        _release = ""
    _line = sm_allowlist._major_minor(_release)
    if _line is not None:
        sm_allowlist._LIFETIME_TABLE = {_line: 120}
    sm_floor.PIN_DIR = plane_dir
    sm_floor.PINS = tuple(os.path.join(plane_dir, n) for n in
                         ("tap", "tap_link", "control", "events", "dropped"))
    detaches = {"n": 0}

    def fake_trace(strace, trace_path, seat_env, binary, verb, sudo_user=None):
        if verb == "attach":
            text = attach_trace if attach_trace is not None else _attach_trace()
            os.makedirs(plane_dir, exist_ok=True)
            for n in ("tap", "tap_link", "control", "events", "dropped"):
                open(os.path.join(plane_dir, n), "w").close()
            if extra_pin:
                open(os.path.join(plane_dir, "stray"), "w").close()
        elif verb == "detach":
            detaches["n"] += 1
            stood = sm_floor.plane_stands()
            text = _detach_trace(pins=detach_pins) if stood else _NOOP_TRACE
            if stood:
                for n in os.listdir(plane_dir):
                    os.remove(os.path.join(plane_dir, n))
                os.rmdir(plane_dir)
        elif verb == "on":
            text = _on_trace()
        else:
            text = _OFF_TRACE
        with open(trace_path, "w", encoding="utf-8") as fh:
            fh.write(text)
        # The root verb's wall life under the fake trace: the load
        # lane's own plausible reading against the planted pin.
        return True, "", (120.0 if verb == "attach" else 40.0)

    sm_allowlist._trace_verb = fake_trace
    saved_shape = sm_floor.elf_shape
    if shape_override is not None:
        sm_floor.elf_shape = lambda: shape_override
    try:
        with tempfile.TemporaryDirectory() as tmp:
            sm_allowlist._TRACE_DIR = os.path.join(tmp, "traces")
            led = sm_report.Ledger("dryrun: the floor certificate's walk")
            sm_allowlist.battery(led, "zenictra", "seatuser", ["sudo", "-u", "seatuser"])
            return led
    finally:
        (sm_allowlist._trace_verb, sm_allowlist.subprocess, sm_allowlist.shutil.which,
         sm_allowlist.time.sleep, sm_floor.PIN_DIR, sm_floor.PINS,
         sm_allowlist._LIFETIME_TABLE, _pr) = saved
        if _pr is None:
            sys.modules.pop("pr_window", None)
        else:
            sys.modules["pr_window"] = _pr
        sm_floor.elf_shape = saved_shape


def _rows(led: sm_report.Ledger, kind: str | None = None) -> list[tuple[str, str, str]]:
    return [(k, r, d) for k, r, d in led.rows
            if r.endswith("meets its derived floor") or r.startswith("the pin plane")
            if kind is None or k == kind]


def walk_controls() -> None:
    with tempfile.TemporaryDirectory() as tmp:
        plane = os.path.join(tmp, "plane")
        led = _walk(plane)
        rows = _rows(led)
        names = [r for _k, r, _d in rows]
        check("the walk names every verb's floor row and the plane's row — six rows, all green",
              len(rows) == 6 and all(k == "PASS" for k, _r, _d in rows)
              and names[2].startswith("the pin plane") and led.failures == 0,
              f"{[(k, r[:30]) for k, r, _d in rows]} failures={led.failures}")
        noop = [d for k, r, d in rows if r.startswith("the detach") and "honest no-op" in d]
        check("the first detach (an absent plane) passes its no-op floor, named",
              len(noop) == 1, str(noop))
        plane_d = [d for _k, r, d in rows if r.startswith("the pin plane")][0]
        check("the plane row counts the live directory against the ELF's declaration",
              "exactly 5 entries" in plane_d and "control, dropped, events" in plane_d, plane_d)
        attach_d = [d for k, r, d in rows if r.startswith("the attach")][0]
        check("attach's row publishes the shape and every member's count (the root verb's due-diligence picture)",
              "shape: 3 maps, 1 program, 1 device, 5 pins" in attach_d
              and "bpf:BPF_OBJ_PIN 5/5" in attach_d and "chown 6/6" in attach_d
              and "zenictra-tap.o: 3 map symbol" in attach_d, attach_d)

        led = _walk(os.path.join(tmp, "plane2"), detach_pins=4)
        rows = _rows(led)
        red = [(k, d) for k, r, d in rows if r.startswith("the detach") and k == "FAIL"]
        check("a pin the removal skipped is red: unlink 4/5, the member named",
              led.failures == 1 and len(red) == 1 and "unlink 4/5" in red[0][1], str(red))

        led = _walk(os.path.join(tmp, "plane3"), attach_trace=_attach_trace(maps=2))
        red = [(r, d) for k, r, d in _rows(led) if k == "FAIL" and "attach" in r]
        check("a map the loader never created is red in attach's row only",
              led.failures == 1 and len(red) == 1 and "BPF_MAP_CREATE 2/3" in red[0][1], str(red))

        led = _walk(os.path.join(tmp, "plane4"), extra_pin=True)
        red = [d for k, r, d in _rows(led) if k == "FAIL" and r.startswith("the pin plane")]
        check("a foreign pin on the plane is red: the live directory against the declaration",
              len(red) == 1 and "stray" in red[0], f"{red} failures={led.failures}")

        led = _walk(os.path.join(tmp, "plane5"), shape_override=(None, "the tap object never opened: x"))
        rows = _rows(led)
        check("an object that does not read leaves NO floor derivable — every verb red by law",
              led.failures == 6 and len(rows) == 6
              and all("no floor can be derived" in d for _k, r, d in rows if "meets" in r), str([r[:40] for _k, r, _d in rows]))


def lifetime_controls() -> None:
    """The root-lifetime certificate's judges (night-frontier-Z18),
    planted on every shape: the forcing row (a line the table does
    not name, the reading published for the bake), the green
    window (the pin's sixteen-wide band named — the spawn-time
    physics: the same seat swings more than two-fold with load),
    the grown window (red past four times the pin — a real growth
    rides past seconds, not the seat's load), and the lost window
    (red under a quarter — the instrument no longer sees the
    verb's whole job)."""
    ok, detail = sm_allowlist._judge_lifetime(120.0, 120, "7.4.0-070400", "7.4")
    check("a reading at the pin is green, the band named",
          ok and "band 30..480" in detail and "root lives this long" in detail,
          detail)
    ok, detail = sm_allowlist._judge_lifetime(230.0, 120, "7.4.0-070400", "7.4")
    check("a reading inside the ceiling is green — the measured swing rides inside the band",
          ok and "230 ms" in detail, detail)
    ok, detail = sm_allowlist._judge_lifetime(481.0, 120, "7.4.0-070400", "7.4")
    check("a reading past four times the pin is red — the root window grew",
          not ok and "GREW" in detail and "481" in detail and "blocking wait" in detail,
          detail)
    ok, detail = sm_allowlist._judge_lifetime(29.0, 120, "7.4.0-070400", "7.4")
    check("a reading under a quarter of the pin is red — the instrument lost the window",
          not ok and "LOST the window" in detail and "29" in detail, detail)
    ok, detail = sm_allowlist._judge_lifetime(120.0, None, "7.5.0-generic", "7.5")
    check("an unnamed line is the forcing row, the reading published for the bake",
          not ok and "NOT in the root-lifetime" in detail and "120 ms" in detail
          and "Z4 calibration" in detail, detail)


def main() -> int:
    shape_controls()
    floor_controls()
    parser_controls()
    lifetime_controls()
    walk_controls()
    print()
    if FAILURES:
        print(f"FAIL: {FAILURES} control(s) red — the certificate is not honest")
        return 1
    print(f"PASS: all {CHECKS} floor-certificate controls green")
    return 0


if __name__ == "__main__":
    sys.exit(main())
