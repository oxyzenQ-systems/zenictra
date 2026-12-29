# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The per-verb syscall floor certificate (night-frontier-Z16, move 2).

The Z14 floor certificate (sm_economy) proves the touch lifecycle pays
exactly its protocol floor: K = 2. Every OTHER lifecycle verb had only
a NAME allowlist (sm_allowlist, the closed set) — a verb could spend a
hundred syscalls of legal names, or silently skip a step of its own
shape (a pin never planted, a map never created, the hand-over never
made), and every name would still be legal. This module names each
verb's FLOOR: the least any implementation of this estate's shape must
spend, DERIVED from the estate itself and never typed as a number —

  - the maps and the program the tap's ELF declares (the `.maps`
    section's symbols; the program sections), read from the tracked
    prebuilt object the loader embeds (the parity gate's own artifact),
  - the device the player creates (one uinput device: the touchscreen —
    the injector's keyboard is the proof battery's own, never the
    player's), a named constant with its source named,
  - the pin plane those imply: every map, the program and the link.

The floors, per verb, each the shape's own arithmetic:

  attach   MAP_CREATE >= maps; PROG_LOAD >= progs; the link opened >= 1
           (LINK_CREATE or RAW_TRACEPOINT_OPEN — the loader's own lane
           is the latter: a raw tracepoint open with a NULL name routes
           a tracing program to the trampoline link); OBJ_PIN >= maps +
           progs + 1 (every map, the program and the link pinned — the
           unprivileged player's whole access);
           MAP_UPDATE_ELEM >= 1 (the gate's own initialization — the
           control plane live); mkdir >= 1 (the pin directory on a fresh
           plane); chown >= maps + progs + 2 (the directory and every
           pin handed to the desktop user — the root verb's whole
           reason); open >= 1 and write >= 1 (the transparency record);
  on       OBJ_GET >= maps (every map pin opened: the gate, the ring,
           the dropped ledger); MAP_UPDATE_ELEM >= 1 (the gate-on write);
           /dev/uinput opened and UI_DEV_CREATE called >= devices;
  off      OBJ_GET >= 1 (the control pin); MAP_UPDATE_ELEM >= 1 (the
           gate closed); kill >= 1 (the bell — the walk traces the off
           that STOPS the parked player, so the bell is inside the
           traced window; a second off against an empty pid slot has
           no bell to ring, and the first live reading said so);
  detach   unlink >= maps + progs + 1 and rmdir >= 1 while the plane
           stands (the removal lane's whole job; an absent plane is the
           honest no-op — the verb ran, nothing to remove, and the row
           names it).

A verb the table does not name is RED — "a system that does not name
a floor is red" (the owner's row): the certificate refuses to pass a
verb it cannot account for. The spend is counted from the SAME
unfiltered strace the allowlist battery rides (the bpf lane split by
its command, the uinput device's ioctl, the open of /dev/uinput, the
unlink/chown/mkdir/open families summed over their spellings). The
floors are lower bounds by design: the names stay the allowlist's
business, the count above the floor is the seat's (the loader's mmap
count is nobody's contract) — what the floor catches is a step of the
estate's shape that never happened. The certificate also witnesses
the plane itself after attach: the pin directory holds exactly the
ELF's maps, its program and the link — the live shape against the
declared one.

`attach` runs as root: the certificate is the due-diligence picture
of a root verb's spend — every name in the closed set, every count at
or above its shape's floor, the plane holding what the ELF declares.

The pure half proves itself against the REAL ELF and synthetic traces
in scripts/dev/dryrun-floor.py: the shape derivation to the symbol,
every floor's arithmetic, the parser's spellings, and every red shape
— a short member, the no-op detach, a verb without a floor, a plane
that holds more or fewer pins than the ELF declares.
"""

from __future__ import annotations

import os
import re
import struct
import sys
from typing import NamedTuple

sys.dont_write_bytecode = True  # the engine's own pycache wall

_REPO_ROOT = os.path.dirname(
    os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
)
_ELF_NAME = "zenictra-tap.o"

# The estate's device shape: ONE uinput device (src/mtouch — the
# virtual touchscreen; the player's only device).
_DEVICES = 1

# The pin plane the loader plants (src/ebpf/pin.rs — the names ARE the
# userspace contract; the plane row reads the directory itself).
PIN_DIR = "/sys/fs/bpf/zenictra"
PINS = (
    os.path.join(PIN_DIR, "tap"),
    os.path.join(PIN_DIR, "tap_link"),
    os.path.join(PIN_DIR, "control"),
    os.path.join(PIN_DIR, "events"),
    os.path.join(PIN_DIR, "dropped"),
)

VERBS = ("attach", "on", "off", "detach")

# ── The shape, derived from the tap's own ELF ─────────────────────────────

_NON_PROGRAM_SECTIONS = frozenset(
    (".text", ".rodata", ".data", ".bss", ".maps", "maps", "license",
     "version", ".BTF", ".BTF.ext", ".comment", "note.gnu.property")
)
_MAP_SECTIONS = (".maps", "maps")


class Shape(NamedTuple):
    """The tap object's declared shape: the map count, the program
    count, and the maps' names (the names ARE the userspace contract
    the pins carry)."""

    maps: int
    progs: int
    map_names: tuple[str, ...]


def elf_shape(path: str | None = None) -> tuple[Shape | None, str]:
    """(the shape, why): the tap object's own shape from its section
    and symbol tables — the OBJECT symbols standing in the maps
    section, and the program sections (every PROGBITS section that is
    neither the runtime's own nor a map section nor a relocation
    table). Pure file arithmetic over the tracked prebuilt object
    (the loader's own single source)."""
    path = path or os.path.join(_REPO_ROOT, "ebpf-prebuilt", _ELF_NAME)
    try:
        with open(path, "rb") as fh:
            data = fh.read()
    except OSError as exc:
        return None, f"the tap object never opened: {exc}"
    if len(data) < 0x40 or data[:4] != b"\x7fELF":
        return None, "the tap object is not an ELF"
    e_shoff, = struct.unpack_from("<Q", data, 0x28)
    e_shentsize, e_shnum, e_shstrndx = struct.unpack_from("<HHH", data, 0x3A)
    if not e_shoff or not e_shnum:
        return None, "the tap object carries no section headers"

    def sh(i: int) -> dict:
        off = e_shoff + i * e_shentsize
        name, typ, _flags, _addr, offset, size, link, _info, _al, entsz = \
            struct.unpack_from("<IIQQQQIIQQ", data, off)
        return dict(name=name, typ=typ, offset=offset, size=size,
                    link=link, entsize=entsz)

    def cstr(base: int, off: int) -> str:
        end = data.index(b"\x00", base + off)
        return data[base + off:end].decode(errors="replace")

    shstr = sh(e_shstrndx)
    sections = [sh(i) for i in range(e_shnum)]
    names = [cstr(shstr["offset"], s["name"]) for s in sections]
    map_idx = [i for i, n in enumerate(names) if n in _MAP_SECTIONS]
    progs = [
        i for i, (n, s) in enumerate(zip(names, sections))
        if s["typ"] == 1 and n not in _NON_PROGRAM_SECTIONS
        and not n.startswith(".rel")
    ]
    map_names: list[str] = []
    for i, (n, s) in enumerate(zip(names, sections)):
        if s["typ"] != 2:  # SHT_SYMTAB
            continue
        if s["link"] >= len(sections):
            return None, "the symbol table names no string table"
        strtab = sections[s["link"]]
        for off in range(s["offset"], s["offset"] + s["size"], s["entsize"] or 24):
            st_name, st_info, _other, shndx, _value, _size = \
                struct.unpack_from("<IBBHQQ", data, off)
            # OBJECT symbols only: a SECTION symbol names its own
            # section and would count as a map.
            if st_info & 0xF != 1 or shndx >= len(sections):
                continue
            if shndx in map_idx:
                map_names.append(cstr(strtab["offset"], st_name))
    if not map_names:
        return None, "the tap object declares no map symbol"
    if not progs:
        return None, "the tap object declares no program section"
    shape = Shape(len(map_names), len(progs), tuple(sorted(map_names)))
    return shape, (
        f"{os.path.basename(path)}: {shape.maps} map symbol(s) in "
        f"{', '.join(names[i] for i in map_idx)} ({', '.join(shape.map_names)}), "
        f"{shape.progs} program section(s) ({', '.join(names[i] for i in progs)})"
    )


# ── The floors (pure: the shape in, the least spend out) ─────────────────


def floors(verb: str, maps: int, progs: int, devices: int = _DEVICES,
           *, plane_stands: bool = True) -> dict[str, int]:
    """The least spend each lifecycle verb's shape requires, as
    {spend key: floor}. A verb the table does not name raises
    KeyError — the certificate never passes a verb it cannot account
    for."""
    pins = maps + progs + 1
    if verb == "attach":
        return {
            "bpf:BPF_MAP_CREATE": maps,
            "bpf:BPF_PROG_LOAD": progs,
            "bpf:link": 1,  # LINK_CREATE or RAW_TRACEPOINT_OPEN — the loader's spelling
            "bpf:BPF_OBJ_PIN": pins,
            "bpf:BPF_MAP_UPDATE_ELEM": 1,
            "mkdir": 1,
            "chown": pins + 1,
            "open": 1,
            "write": 1,
            "execve": 1,
        }
    if verb == "on":
        return {
            "bpf:BPF_OBJ_GET": maps,
            "bpf:BPF_MAP_UPDATE_ELEM": 1,
            "open:/dev/uinput": devices,
            "ioctl:UI_DEV_CREATE": devices,
            "execve": 1,
        }
    if verb == "off":
        return {
            "bpf:BPF_OBJ_GET": 1,
            "bpf:BPF_MAP_UPDATE_ELEM": 1,
            "kill": 1,
            "execve": 1,
        }
    if verb == "detach":
        if plane_stands:
            return {"unlink": pins, "rmdir": 1, "execve": 1}
        # The honest no-op: an absent plane leaves the verb nothing to
        # remove — the row names it; the verb still ran.
        return {"execve": 1}
    raise KeyError(verb)


def judge(verb: str, spend: dict[str, int], maps: int, progs: int,
          devices: int = _DEVICES, *, plane_stands: bool = True
          ) -> tuple[bool, str, list[str]]:
    """(ok, the row's text, the short members): the measured spend
    against the derived floor, every member named with its count."""
    try:
        table = floors(verb, maps, progs, devices, plane_stands=plane_stands)
    except KeyError:
        return False, (
            f"no floor is named for the verb {verb!r} — a system that does "
            "not name a floor is red: the certificate refuses to pass a verb "
            "it cannot account for"
        ), [f"verb:{verb}"]
    short = []
    parts = []
    for key, floor in table.items():
        got = spend.get(key, 0)
        if got < floor:
            short.append(f"{key} {got}/{floor}")
        parts.append(f"{key} {got}/{floor}")
    pins = maps + progs + 1
    head = (f"shape: {maps} maps, {progs} program, {devices} device, {pins} pins"
            f" (the ELF's own); floor met on every member: " + ", ".join(parts))
    if verb == "detach" and not plane_stands:
        head += "; the plane was absent — the honest no-op, the verb ran"
    if short:
        return False, (
            head + f" — BELOW the floor: {short} — a step of the estate's "
            "own shape never happened"
        ), short
    return True, head, short


def plane_holds(shape: Shape, entries: list[str]) -> tuple[bool, str]:
    """The live plane against the declared shape: the pin directory
    holds exactly the ELF's maps (by name — the names ARE the userspace
    contract), the program's pin and the link's."""
    expected = sorted(shape.map_names + ("tap", "tap_link"))
    pins = shape.maps + shape.progs + 1
    if sorted(entries) == expected and len(entries) == pins:
        return True, (
            f"the pin directory holds exactly {pins} entries — the {shape.maps} "
            f"maps ({', '.join(shape.map_names)}), the program and the link, "
            "the ELF's own declaration"
        )
    return False, (
        f"the pin directory holds {sorted(entries)} against the {pins} the "
        f"ELF declares ({', '.join(shape.map_names)}, the program, the link)"
    )


def plane_stands() -> bool:
    return any(os.path.exists(p) for p in PINS)


# ── The spend, counted from the verb's unfiltered trace ───────────────────

_RE_LINE = re.compile(r"^(?:\d+\s+)?([a-zA-Z_][a-zA-Z0-9_]*)\((.*)")
_RE_BPF_CMD = re.compile(r"^BPF_([A-Z_]+)\b")
_RE_UINPUT_OPEN = re.compile(r"^\s*AT_FDCWD,\s*\"(/dev/uinput)\"")

_FAMILIES = {
    "unlink": ("unlink", "unlinkat"),
    "chown": ("chown", "fchownat", "lchown"),
    "mkdir": ("mkdir", "mkdirat"),
    "open": ("open", "openat", "openat2"),
}

# The bpf families: one step of the shape, two of the kernel's
# spellings. The link: the first live reading of this certificate
# taught the loader's own lane — src/ebpf/bpf_syscall.rs opens the
# tracing link through BPF_RAW_TRACEPOINT_OPEN with a NULL name (aya's
# FEntry idiom: a program with attach_btf_id routes to the trampoline
# link), never through BPF_LINK_CREATE; the floor names the STEP, the
# family sums the spellings so the pin is a law, not a lottery.
_BPF_FAMILIES = {
    "bpf:link": ("bpf:BPF_LINK_CREATE", "bpf:BPF_RAW_TRACEPOINT_OPEN"),
}


def spend_from_lines(lines: list[str]) -> dict[str, int]:
    """{spend key: count} from an unfiltered strace's lines: every
    syscall by name, the bpf lane split by its command, the uinput
    device's creation ioctl, the open of /dev/uinput, and the
    families summed over their spellings. Unfinished lines and the
    exit markers are not syscalls."""
    raw: dict[str, int] = {}

    def add(key: str) -> None:
        raw[key] = raw.get(key, 0) + 1

    for line in lines:
        m = _RE_LINE.match(line)
        if m is None:
            continue
        name, rest = m.group(1), m.group(2)
        add(name)
        if name == "bpf":
            cmd = _RE_BPF_CMD.match(rest)
            add("bpf:" + (cmd.group(0) if cmd else "UNKNOWN"))
        elif name == "ioctl":
            # the device's creation, by strace's spellings: the decoded
            # name, the raw request word, or the _IO('U', 1) form the
            # older tables print
            low = rest.lower()
            if "ui_dev_create" in low or "0x5501" in low or "_io('u', 1)" in low:
                add("ioctl:UI_DEV_CREATE")
        elif name in ("open", "openat", "openat2"):
            if "/dev/uinput" in rest:
                add("open:/dev/uinput")
    # the families are the SUM of their members' counts (a family may
    # share its name with a member — never counted twice)
    for family, members in _FAMILIES.items():
        raw[family] = sum(raw.get(member, 0) for member in members)
    for family, members in _BPF_FAMILIES.items():
        raw[family] = sum(raw.get(member, 0) for member in members)
    return raw


def spend(path: str) -> tuple[dict[str, int], str]:
    try:
        with open(path, encoding="utf-8", errors="replace") as fh:
            lines = fh.read().splitlines()
    except OSError as exc:
        return {}, f"the strace output never landed: {exc}"
    if not lines:
        return {}, "the strace output is empty — the trace never started"
    return spend_from_lines(lines), ""


# ── The rows ──────────────────────────────────────────────────────────────


def row(led, verb: str, trace_path: str, shape: Shape | None, why: str,
        *, plane_stands: bool = True) -> None:
    """One verb's certificate row: its spend against its derived floor."""
    name = f"the {verb} verb's syscall spend meets its derived floor"
    if shape is None:
        led.fail_row(name, f"no floor can be derived from the tap's ELF: {why}")
        return
    counts, why2 = spend(trace_path)
    if not counts:
        led.fail_row(name, why2)
        return
    ok, text, _short = judge(verb, counts, shape.maps, shape.progs,
                            plane_stands=plane_stands)
    (led.pass_row if ok else led.fail_row)(
        name, text + f" — {why}")


def plane_row(led, shape: Shape | None, why: str = "") -> None:
    name = "the pin plane holds exactly the ELF's maps, its program and the link"
    if shape is None:
        led.fail_row(name, f"the ELF's declaration does not read: {why}")
        return
    try:
        entries = os.listdir(PIN_DIR)
    except OSError as exc:
        led.fail_row(name, f"{PIN_DIR} does not read: {exc}")
        return
    ok, text = plane_holds(shape, entries)
    (led.pass_row if ok else led.fail_row)(name, text)
