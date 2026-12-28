# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The mutation lane (night-frontier-Z14, move 3) - the drill's own
hands on the kernel's bpf(2) surface.

One concern one file (the pacing.rs discipline): sm_minimal.py
owns the pure analysis (the decoder, the dataflow certificate,
the verdict judges - every one of them dry-run-pinned against
synthetic fixtures); THIS module owns everything that touches a
kernel: the pinned program's binary xlated image through the
info syscall (the sm_tap ABI law - a pin is read through bpf(2),
never open(2)), the map-shape role resolution, the drill's own
maps (created fresh per mutation), the pseudo-ldimm64 fd
patching (the verifier's own resolve_pseudo_ldimm64 rewrites the
imm to the kernel's map pointer at load time, so a re-load MUST
carry its own fds), BPF_PROG_LOAD with the verifier's log
captured, the fentry link, the ring's consumer/producer read,
the probe's own uinput device, and the one-mutation probe
protocol. Every attr rides a zero-padded 128-byte carrier: the
syscall's own tail-zero law demands the bytes past the size be
zero, and a carrier is safe by construction where a bare heap
struct would be safe by luck.
"""

from __future__ import annotations

import ctypes
import errno
import fcntl
import mmap
import os
import re
import struct
import sys
import time

sys.dont_write_bytecode = True

_HERE = os.path.dirname(os.path.abspath(__file__))
_PROOF_DIR = os.path.join(
    os.path.dirname(os.path.dirname(_HERE)), "scripts", "proof",
)
for _p in (_HERE, _PROOF_DIR):
    if _p not in sys.path:
        sys.path.insert(0, _p)

from pr_inject import (  # noqa: E402
    _INPUT_EVENT,
    _IOC,
    _IOC_WRITE,
    _UINPUT_SETUP,
    UI_DEV_CREATE,
    UI_DEV_DESTROY,
    UI_DEV_SETUP,
    UI_SET_EVBIT,
    UI_SET_KEYBIT,
)

# UI_SET_ABSBIT — _IOW('U', 103, int), the uinput header's own
# arithmetic computed through pr_inject's _IOC (the same
# derivation src/inject/mod.rs documents for its ABI table; the
# probe no longer sets an abs axis, the constant stays as the ABI
# table's own entry for the dry-run's import control).
UI_SET_ABSBIT = _IOC(_IOC_WRITE, 103, 4)
from sm_env import run  # noqa: E402
from sm_minimal import parse_insns  # noqa: E402
from sm_tap import (  # noqa: E402
    _BPF_NR,
    _LIBC,
    _PROG_PIN,
    _bpf_obj_get,
    _resolve_bpftool,
)

# ── The kernel ABI constants (include/uapi/linux/bpf.h) ───────────────
#
# The command numbers, the map types, and the attach types are the
# stable uapi: read from the header's own enumeration order, the
# sm_tap discipline (the syscall number per arch rides sm_tap's own
# table, single-sourced).
_BPF_MAP_LOOKUP_ELEM = 1
_BPF_MAP_UPDATE_ELEM = 2
_BPF_MAP_CREATE = 0
_BPF_MAP_GET_FD_BY_ID = 14
_BPF_OBJ_GET_INFO_BY_FD = 15
_BPF_PROG_LOAD = 5
_BPF_LINK_CREATE = 28

_BPF_MAP_TYPE_ARRAY = 2
_BPF_MAP_TYPE_RINGBUF = 27

_BPF_PROG_TYPE_TRACING = 26   # sm_tap's own constant, the fentry family
_BPF_TRACE_FENTRY = 24        # enum bpf_attach_type's own order: 23 is
# BPF_TRACE_RAW_TP, 24 BPF_TRACE_FENTRY, 25 BPF_TRACE_FEXIT.

# The canonical NOP (the drill's one mutation): mov64 r0, r0 —
# code 0xbf (BPF_ALU64 | BPF_MOV | BPF_X), dst 0, src 0, off 0,
# imm 0: a state no-op in eBPF semantics (writing r0 with r0's own
# value), so the ONLY thing it can break is exactly what the
# original instruction contributed.
_BPF_NOP = 0xBF

# The record the tap publishes (ring.rs's KeyRingEvent, 16 bytes:
# u64 ts_us at 0, u32 keycode at 8, u32 value at 12).
_RECORD = struct.Struct("=QII")

# The drill's own ring: 4096 bytes (one page pair, the smallest
# legal ringbuf), 170 whole records of the 24-byte stride — the
# overflow economics that make the dropped lane drillable in
# bounded time.
_DRILL_RING_BYTES = 4096
_DRILL_RING_CAPACITY = _DRILL_RING_BYTES // 24   # 170

# The probe's own uinput device: the in-domain keys the probe
# exercises (KEY_Q 16, KEY_LEFT 105), the out-of-domain refusal
# (KEY_F1 59 — outside the 50-key law since night-masterclass-5),
# and the ABS lane (EV_ABS 0x03, ABS_HAT0X 0x10 — a code that
# COLLIDES with KEY_Q's keycode while riding a different event
# type, the kind law's sharpest probe: only the EV_KEY check
# refuses it). The device rides the MODERN setup lane end to end:
# UI_ABS_SETUP (the axis's bit AND its range in one ioctl — the
# kernel's own documented replacement for the absbit-plus-legacy-
# write dance), UI_DEV_SETUP, and UI_DEV_CREATE, every constant
# computed through pr_inject's _IOC — the live runs' three scars
# (a swallowed traceback, a hand-derived constant one digit off,
# and an MSC code past MSC_MAX the kernel refused) taught the
# lane its shape.
_PROBE_KEY_Q = 16
_PROBE_KEY_F1 = 59
_PROBE_KEY_LEFT = 105
_PROBE_ABS_HAT0X = 0x10
_EV_KEY = 0x01
_EV_ABS = 0x03
_EV_SYN = 0x00
_SYN_REPORT = 0
# UI_ABS_SETUP — _IOW('U', 4, struct uinput_abs_setup[16]):
# computed, never hand-derived.
_UI_ABS_SETUP = _IOC(_IOC_WRITE, 4, 16)
# struct uinput_abs_setup: u16 code, s16 minimum, s16 maximum,
# s16 fuzz, s16 flat, 2 pad, s32 resolution — 16 bytes, the C
# layout's own alignment.
_ABS_SETUP = struct.Struct("=Hhhhh2xi")

# The overflow: 100 press/release pairs = 200 records against the
# 170-capacity ring — the dropped lane's drill.
_OVERFLOW_TAPS = 100

# The map roles, keyed by the kernel's own map shapes (the shape
# query is the role's whole derivation — no name parsing, no
# order assumptions).
_ROLE_EVENTS = "events"
_ROLE_CONTROL = "control"
_ROLE_DROPPED = "dropped"

_RE_FUNC_INPUT_EVENT = re.compile(
    r"^\[\d+\] FUNC 'input_event' ", re.MULTILINE,
)
_RE_MAP_ID = re.compile(r"map\[id:(\d+)\]")

_PAGE = 4096


# ── The ctypes shapes (union bpf_attr's members, the stable uapi) ─────


class _AttrMapCreate(ctypes.Structure):
    """union bpf_attr's BPF_MAP_CREATE member."""

    _fields_ = [
        ("map_type", ctypes.c_uint32),      # 0
        ("key_size", ctypes.c_uint32),      # 4
        ("value_size", ctypes.c_uint32),    # 8
        ("max_entries", ctypes.c_uint32),   # 12
        ("map_flags", ctypes.c_uint32),     # 16
        ("inner_map_fd", ctypes.c_uint32),  # 20
        ("numa_node", ctypes.c_uint32),     # 24
        ("map_name", ctypes.c_char * 16),   # 28
        ("map_ifindex", ctypes.c_uint32),   # 44
        ("btf_fd", ctypes.c_uint32),        # 48
        ("btf_key_type_id", ctypes.c_uint32),      # 52
        ("btf_value_type_id", ctypes.c_uint32),    # 56
        ("btf_vmlinux_value_type_id", ctypes.c_uint32),  # 60
    ]  # 64 bytes


class _AttrElem(ctypes.Structure):
    """BPF_MAP_LOOKUP_ELEM / BPF_MAP_UPDATE_ELEM's member."""

    _fields_ = [
        ("map_fd", ctypes.c_uint32),     # 0
        ("_pad", ctypes.c_uint32),       # 4 (aligned u64)
        ("key", ctypes.c_uint64),        # 8
        ("value", ctypes.c_uint64),      # 16
        ("flags", ctypes.c_uint64),      # 24
    ]  # 32 bytes


class _AttrMapById(ctypes.Structure):
    """BPF_MAP_GET_FD_BY_ID's member."""

    _fields_ = [
        ("id", ctypes.c_uint32),           # 0
        ("open_flags", ctypes.c_uint32),   # 4
    ]  # 8 bytes


class _AttrInfo(ctypes.Structure):
    """BPF_OBJ_GET_INFO_BY_FD's member."""

    _fields_ = [
        ("bpf_fd", ctypes.c_uint32),   # 0
        ("info_len", ctypes.c_uint32),  # 4
        ("info", ctypes.c_uint64),      # 8
    ]  # 16 bytes


class _AttrProgLoad(ctypes.Structure):
    """BPF_PROG_LOAD's member (the offsets are the uapi's own:
    kern_version 40, prog_flags 44, prog_name 48..64, ifindex 64,
    expected_attach_type 68, prog_btf_fd 72, func_info_rec_size
    76, func_info 80, func_info_cnt 88, line_info_rec_size 92,
    line_info 96, line_info_cnt 104, attach_btf_id 108,
    attach_btf_obj_fd 112 — the pads below force exactly that)."""

    _fields_ = [
        ("prog_type", ctypes.c_uint32),           # 0
        ("insn_cnt", ctypes.c_uint32),            # 4
        ("insns", ctypes.c_uint64),               # 8
        ("license", ctypes.c_uint64),             # 16
        ("log_level", ctypes.c_uint32),           # 24
        ("log_size", ctypes.c_uint32),            # 28
        ("log_buf", ctypes.c_uint64),             # 32
        ("kern_version", ctypes.c_uint32),        # 40
        ("prog_flags", ctypes.c_uint32),          # 44
        ("prog_name", ctypes.c_char * 16),        # 48..64
        ("prog_ifindex", ctypes.c_uint32),        # 64
        ("expected_attach_type", ctypes.c_uint32),  # 68
        ("prog_btf_fd", ctypes.c_uint32),         # 72
        ("func_info_rec_size", ctypes.c_uint32),  # 76
        ("func_info", ctypes.c_uint64),           # 80
        ("func_info_cnt", ctypes.c_uint32),       # 88
        ("line_info_rec_size", ctypes.c_uint32),  # 92
        ("line_info", ctypes.c_uint64),           # 96
        ("line_info_cnt", ctypes.c_uint32),       # 104
        ("attach_btf_id", ctypes.c_uint32),       # 108
        ("attach_btf_obj_fd", ctypes.c_uint32),   # 112
        ("_pad0", ctypes.c_uint32),               # 116
        ("_pad1", ctypes.c_uint32),               # 120
        ("_pad2", ctypes.c_uint64),               # 124..132
        ("_pad3", ctypes.c_uint64),               # 132..140
        ("_pad4", ctypes.c_uint32),               # 140..144
    ]  # 144 bytes


class _AttrLinkCreate(ctypes.Structure):
    """BPF_LINK_CREATE's member (target_btf_id shares the
    bpf_cookie slot at 16; 24 bytes is the fentry shape)."""

    _fields_ = [
        ("prog_fd", ctypes.c_uint32),      # 0
        ("target_fd", ctypes.c_uint32),    # 4
        ("attach_type", ctypes.c_uint32),  # 8
        ("flags", ctypes.c_uint32),        # 12
        ("target_btf_id", ctypes.c_uint32),  # 16
    ]  # 20 bytes; the padded carrier covers the union's tail


class _ProgInfoPrefix(ctypes.Structure):
    """bpf_prog_info's stable prefix through xlated_prog_insns
    (the kernel clamps info_len to its own struct — the uapi's
    append-only compatibility, confirmed against the kernel's own
    min_t clamp — so a prefix read is legal and stable)."""

    _fields_ = [
        ("type", ctypes.c_uint32),            # 0
        ("id", ctypes.c_uint32),              # 4
        ("tag", ctypes.c_uint8 * 8),          # 8
        ("jited_prog_len", ctypes.c_uint32),  # 16
        ("xlated_prog_len", ctypes.c_uint32),  # 20
        ("jited_prog_insns", ctypes.c_uint64),   # 24
        ("xlated_prog_insns", ctypes.c_uint64),  # 32
    ]  # 40 bytes


class _MapInfoPrefix(ctypes.Structure):
    """bpf_map_info's stable prefix through max_entries."""

    _fields_ = [
        ("type", ctypes.c_uint32),       # 0
        ("id", ctypes.c_uint32),         # 4
        ("key_size", ctypes.c_uint32),   # 8
        ("value_size", ctypes.c_uint32),  # 12
        ("max_entries", ctypes.c_uint32),  # 16
    ]  # 20 bytes


def _bpf(cmd: int, attr: ctypes.Structure) -> tuple[int, int]:
    """One bpf(2) syscall: (rc, errno). The arch's own syscall
    number rides sm_tap's table. Every attr rides a zero-padded
    128-byte carrier when it is shorter than the union: the
    syscall's own tail-zero law demands the bytes past the size be
    zero, and a carrier is safe by construction where a bare heap
    struct would be safe by luck."""
    machine = os.uname().machine
    nr = _BPF_NR.get(machine)
    if nr is None:
        return -1, errno.ENOSYS
    size = ctypes.sizeof(attr)
    if size < 128:
        carrier = (ctypes.c_ubyte * 128)()
        ctypes.memmove(carrier, ctypes.byref(attr), size)
        ref, size = carrier, 128
    else:
        ref = attr
    ctypes.set_errno(0)
    rc = _LIBC.syscall(
        ctypes.c_long(nr),
        ctypes.c_long(cmd),
        ctypes.byref(ref),
        ctypes.c_long(size),
    )
    return int(rc), ctypes.get_errno()


# ── The live kernel surface (the drill's own hands) ───────────────────


def _open_pin_insns() -> tuple[list[int], str, str]:
    """The pinned tap's binary xlated image as instruction words
    plus its tag (the kernel's own digest, hex), through the
    kernel's own info syscall (the sm_tap ABI law: a pinned
    program is read through bpf(2), never open(2)). The two-call
    pattern: the first read learns the true length, the second
    fills the buffer."""
    fd, why = _bpf_obj_get(_PROG_PIN)
    if fd < 0:
        return [], "", f"the pin never opened: {why}"
    try:
        info = _ProgInfoPrefix()
        attr = _AttrInfo(
            bpf_fd=fd, info_len=ctypes.sizeof(info),
            info=ctypes.cast(ctypes.byref(info), ctypes.c_void_p).value or 0,
        )
        rc, err = _bpf(_BPF_OBJ_GET_INFO_BY_FD, attr)
        if rc != 0:
            return [], "", (
                f"the info syscall refused: {os.strerror(err)} ({err})"
            )
        if info.xlated_prog_len == 0 or info.xlated_prog_len % 8 != 0:
            return [], "", (
                f"an xlated length of {info.xlated_prog_len} B is not "
                "whole instructions"
            )
        n = info.xlated_prog_len // 8
        tag = bytes(info.tag).hex()
        buf = (ctypes.c_uint64 * n)()
        info2 = _ProgInfoPrefix(
            xlated_prog_len=info.xlated_prog_len,
            xlated_prog_insns=ctypes.cast(buf, ctypes.c_void_p).value or 0,
        )
        attr2 = _AttrInfo(
            bpf_fd=fd, info_len=ctypes.sizeof(info2),
            info=ctypes.cast(ctypes.byref(info2), ctypes.c_void_p).value or 0,
        )
        rc, err = _bpf(_BPF_OBJ_GET_INFO_BY_FD, attr2)
        if rc != 0:
            return [], "", (
                f"the insns read refused: {os.strerror(err)} ({err})"
            )
        return [buf[i] for i in range(n)], tag, ""
    finally:
        try:
            os.close(fd)
        except OSError:
            pass


def _map_shape(map_fd: int) -> tuple[tuple[int, int, int, int] | None, str]:
    """(type, key_size, value_size, max_entries) of one map fd,
    or (None, the named reason)."""
    info = _MapInfoPrefix()
    attr = _AttrInfo(
        bpf_fd=map_fd, info_len=ctypes.sizeof(info),
        info=ctypes.cast(ctypes.byref(info), ctypes.c_void_p).value or 0,
    )
    rc, err = _bpf(_BPF_OBJ_GET_INFO_BY_FD, attr)
    if rc != 0:
        return None, os.strerror(err)
    return (info.type, info.key_size, info.value_size, info.max_entries), ""


def _role_for_shape(shape: tuple[int, int, int, int]) -> str | None:
    """The map's role from the kernel's own shape — the single
    source, no names, no order: the ringbuf is the events ring;
    the array of u32 x 3 is the control plane; the array of u64 x
    1 is the dropped ledger. None when the shape matches nothing
    the tap's body references."""
    mtype, _key, value, entries = shape
    if mtype == _BPF_MAP_TYPE_RINGBUF:
        return _ROLE_EVENTS
    if mtype == _BPF_MAP_TYPE_ARRAY and value == 4 and entries == 3:
        return _ROLE_CONTROL
    if mtype == _BPF_MAP_TYPE_ARRAY and value == 8 and entries == 1:
        return _ROLE_DROPPED
    return None


def _map_roles_from_dump(words: list[int], dump: str) -> tuple[dict, str]:
    """The ldimm64 slot -> role table, from the dump text's own
    map[id:N] annotations (slot-ordered, cross-checked against the
    binary's pseudo-load count) and the kernel's own map shapes.
    The binary's imm field carries the kernel's map POINTER (the
    verifier's own rewrite — resolve_pseudo_ldimm64 replaces the
    fd with the pointer), so the TEXT annotation is the fd-free
    association the shapes key on."""
    insns, err = parse_insns(words)
    if err:
        return {}, err
    pseudo = [i for i in insns if i.wide and i.src == 1]
    ids = [int(m.group(1)) for m in _RE_MAP_ID.finditer(dump)]
    if len(pseudo) != len(ids):
        return {}, (
            f"the binary carries {len(pseudo)} pseudo map loads but the "
            f"dump annotates {len(ids)} — the association refuses to "
            "be guessed"
        )
    roles: dict[int, str] = {}
    for insn, map_id in zip(pseudo, ids):
        fd_attr = _AttrMapById(id=map_id, open_flags=0)
        rc, err = _bpf(_BPF_MAP_GET_FD_BY_ID, fd_attr)
        if rc < 0:
            return {}, (
                f"map id {map_id} never opened: {os.strerror(err)} ({err})"
            )
        try:
            shape, why = _map_shape(rc)
            if shape is None:
                return {}, f"map id {map_id} never answered its shape: {why}"
            role = _role_for_shape(shape)
            if role is None:
                return {}, (
                    f"map id {map_id} carries the shape {shape} — a role "
                    "the tap's body does not reference"
                )
            roles[insn.slot] = role
        finally:
            try:
                os.close(rc)
            except OSError:
                pass
    return roles, ""


def _create_drill_maps() -> tuple[dict, str]:
    """The drill's own three maps, fresh: control (gate ON, echo
    off), the small ring, the dropped ledger. Returns
    {role: fd} or ({}, the named reason)."""
    def create(mtype: int, key: int, value: int, entries: int,
               name: bytes) -> tuple[int, str]:
        attr = _AttrMapCreate(
            map_type=mtype, key_size=key, value_size=value,
            max_entries=entries, map_name=name,
        )
        rc, err = _bpf(_BPF_MAP_CREATE, attr)
        if rc < 0:
            return -1, os.strerror(err)
        return rc, ""

    control_fd, why = create(_BPF_MAP_TYPE_ARRAY, 4, 4, 3, b"zminimal_ctrl")
    if control_fd < 0:
        return {}, f"the control map never created: {why}"
    ring_fd, why = create(
        _BPF_MAP_TYPE_RINGBUF, 0, 0, _DRILL_RING_BYTES, b"zminimal_ring",
    )
    if ring_fd < 0:
        os.close(control_fd)
        return {}, f"the ring never created: {why}"
    dropped_fd, why = create(
        _BPF_MAP_TYPE_ARRAY, 4, 8, 1, b"zminimal_drop",
    )
    if dropped_fd < 0:
        os.close(control_fd)
        os.close(ring_fd)
        return {}, f"the dropped map never created: {why}"
    # The gate armed (slot 0 = 1) and the echo lane clear (slot
    # 2 = 0): array maps are zero-initialized, and an un-armed
    # gate would early-reject every probe key.
    key = ctypes.c_uint32(0)
    val = ctypes.c_uint32(1)
    attr = _AttrElem(
        map_fd=control_fd,
        key=ctypes.cast(ctypes.byref(key), ctypes.c_void_p).value or 0,
        value=ctypes.cast(ctypes.byref(val), ctypes.c_void_p).value or 0,
        flags=0,
    )
    rc, err = _bpf(_BPF_MAP_UPDATE_ELEM, attr)
    if rc != 0:
        os.close(control_fd)
        os.close(ring_fd)
        os.close(dropped_fd)
        return {}, f"the gate never armed: {os.strerror(err)}"
    return {
        _ROLE_CONTROL: control_fd,
        _ROLE_EVENTS: ring_fd,
        _ROLE_DROPPED: dropped_fd,
    }, ""


def _patch_maps(
    words: list[int], roles: dict, maps: dict,
) -> tuple[list[int], str]:
    """The body with every pseudo map ldimm64's imm rewritten to
    the drill's own fd for that role (the verifier's own
    resolve_pseudo_ldimm64 will read OUR fds at load time — the
    xlated image's imm carries the kernel's map pointer, useless
    and un-usable across loads). The two tables, named: `roles`
    maps the ldimm64's SLOT to its role name, `maps` the role
    name to the drill's own fd — the fourth live-run scar was a
    KeyError between them, caught by the traceback row and pinned
    at home ever since (the dry-run's patch control)."""
    insns, err = parse_insns(words)
    if err:
        return [], err
    out = list(words)
    idx = 0
    for insn in insns:
        if insn.wide:
            if insn.src == 1:
                role = roles.get(insn.slot)
                if role is None:
                    return [], (
                        f"the pseudo map load at slot {insn.slot} carries "
                        "no role — the drill refuses to guess"
                    )
                fd = maps.get(role)
                if fd is None:
                    return [], (
                        f"no drill map for the role {role} — the maps "
                        "never carried it"
                    )
                # The encoding law, spelled: the opcode, regs, and
                # offset ride bits 0..31; the IMMEDIATE rides bits
                # 32..63 — the patch keeps the instruction's own
                # low half and replaces the imm with the fd (the
                # fifth scar was this mask inverted, the opcode
                # overwritten by the fd number, every map load
                # destroyed — and the dry-run control pinned the
                # bug because it was written from the same wrong
                # model; the control now round-trips the DECODER,
                # an anchor independent of the patcher's mask).
                out[idx] = (insn.word & 0xFFFFFFFF) | (
                    (fd & 0xFFFFFFFF) << 32
                )
            idx += 2
        else:
            idx += 1
    return out, ""


def _load_prog(words: list[int], btf_id: int) -> tuple[int, str]:
    """One BPF_PROG_LOAD of the (patched, maybe mutated) body:
    (prog fd, "") or (-1, the verifier's own words — the log's
    first verdict lines, named, never paraphrased)."""
    n = len(words)
    buf = (ctypes.c_uint64 * n)(*words)
    license_buf = ctypes.create_string_buffer(b"GPL\x00")
    log = ctypes.create_string_buffer(64 * 1024)
    attr = _AttrProgLoad(
        prog_type=_BPF_PROG_TYPE_TRACING,
        insn_cnt=n,
        insns=ctypes.cast(buf, ctypes.c_void_p).value or 0,
        license=ctypes.cast(license_buf, ctypes.c_void_p).value or 0,
        log_level=1,
        log_size=len(log),
        log_buf=ctypes.cast(log, ctypes.c_void_p).value or 0,
        expected_attach_type=_BPF_TRACE_FENTRY,
        attach_btf_id=btf_id,
        attach_btf_obj_fd=0,
        prog_name=b"zminimal_probe",
    )
    rc, err = _bpf(_BPF_PROG_LOAD, attr)
    if rc < 0:
        # The verdict rides the log's TAIL (the refusal line and
        # the processed-insns summary are the last lines the
        # verifier wrote — the head is the preamble every body
        # shares). The first capture took the head and hid the
        # answer; the tail is the law.
        text = log.value.decode(errors="replace").strip().splitlines()
        tail = text[-6:] if text else []
        words_of_kernel = "; ".join(tail) if tail else os.strerror(err)
        return -1, f"errno {err}: {words_of_kernel}"
    return rc, ""


def _attach(prog_fd: int) -> tuple[int, str]:
    """BPF_LINK_CREATE with the fentry shape (target_fd 0 — the
    attach target was fixed at load; attach_type FENTRY)."""
    attr = _AttrLinkCreate(
        prog_fd=prog_fd, target_fd=0,
        attach_type=_BPF_TRACE_FENTRY, flags=0, target_btf_id=0,
    )
    rc, err = _bpf(_BPF_LINK_CREATE, attr)
    if rc < 0:
        return -1, f"the link refused: {os.strerror(err)} ({err})"
    return rc, ""


def _ring_records(ring_fd: int) -> tuple[list[tuple[int, int, int]], str]:
    """The drill's own ring, read through the consumer/producer
    pages the kernel maps for every ringbuf client: the records
    from the consumer position to the producer position, each
    8-byte header (the busy/discard bits named) then the 16-byte
    KeyRingEvent payload."""
    try:
        # The keywords are the law (the first live harvest's own
        # lesson: a positional PROT in the flags seat is a MAP_
        # PRIVATE|MAP_SHARED chimera, EINVAL on every kernel).
        cons_map = mmap.mmap(
            ring_fd, _PAGE, flags=mmap.MAP_SHARED,
            prot=mmap.PROT_READ | mmap.PROT_WRITE,
        )
    except OSError as exc:
        return [], f"the consumer page never mapped: {exc}"
    try:
        data_map = mmap.mmap(
            ring_fd, _PAGE + 2 * _DRILL_RING_BYTES,
            flags=mmap.MAP_SHARED, prot=mmap.PROT_READ, offset=_PAGE,
        )
    except OSError as exc:
        cons_map.close()
        return [], f"the data page never mapped: {exc}"
    try:
        cons = struct.unpack_from("=Q", cons_map, 0)[0]
        prod = struct.unpack_from("=Q", data_map, 0)[0]
        records: list[tuple[int, int, int]] = []
        pos = cons
        mask = _DRILL_RING_BYTES - 1
        while pos < prod:
            off = _PAGE + (pos & mask)
            hdr = struct.unpack_from("=I", data_map, off)[0]
            length = hdr & 0x3FFFFFFF
            if hdr & 0x80000000 or hdr & 0x40000000:
                return records, (
                    f"a ring header carries the busy/discard bits "
                    f"(0x{hdr:08x}) at pos {pos} — a record the drill "
                    "refuses to read as delivered"
                )
            if length == 0:
                return records, f"a zero-length header at pos {pos}"
            payload = data_map[off + 8:off + 8 + 16]
            ts, code, value = _RECORD.unpack(payload)
            records.append((ts, code, value))
            pos += 8 + ((length + 7) & ~7)
        return records, ""
    finally:
        data_map.close()
        cons_map.close()


def _dropped_count(dropped_fd: int) -> tuple[int, str]:
    key = ctypes.c_uint32(0)
    val = ctypes.c_uint64(0)
    attr = _AttrElem(
        map_fd=dropped_fd,
        key=ctypes.cast(ctypes.byref(key), ctypes.c_void_p).value or 0,
        value=ctypes.cast(ctypes.byref(val), ctypes.c_void_p).value or 0,
        flags=0,
    )
    rc, err = _bpf(_BPF_MAP_LOOKUP_ELEM, attr)
    if rc != 0:
        return -1, os.strerror(err)
    return val.value, ""


def _control_set(control_fd: int, slot: int, value: int) -> str:
    key = ctypes.c_uint32(slot)
    val = ctypes.c_uint32(value)
    attr = _AttrElem(
        map_fd=control_fd,
        key=ctypes.cast(ctypes.byref(key), ctypes.c_void_p).value or 0,
        value=ctypes.cast(ctypes.byref(val), ctypes.c_void_p).value or 0,
        flags=0,
    )
    rc, err = _bpf(_BPF_MAP_UPDATE_ELEM, attr)
    return "" if rc == 0 else os.strerror(err)


def _btf_id_for_input_event() -> tuple[int, str]:
    """input_event's own BTF id, from the stock bpftool's dump of
    the kernel's own vmlinux BTF: the FUNC entry with the exact
    quoted name (the anchored match cannot confuse it with any
    longer spelling)."""
    bpftool = _resolve_bpftool()
    if bpftool is None:
        return -1, "no bpftool on PATH or /usr/lib/linux-tools/*"
    rc, out = run(
        [bpftool, "btf", "dump", "file", "/sys/kernel/btf/vmlinux"],
        timeout=60,
    )
    if rc != 0:
        return -1, f"the btf dump refused: {out[:160]}"
    for line in out.splitlines():
        if _RE_FUNC_INPUT_EVENT.match(line):
            try:
                return int(line.split("]", 1)[0].lstrip("[")), ""
            except ValueError:
                return -1, f"the FUNC line does not parse: {line[:120]}"
    return -1, "no FUNC 'input_event' rides the vmlinux BTF dump"


# ── The probe's own device, and the one-mutation protocol ────────────


class ProbeDevice:
    """The drill's own uinput device: the keys the probe exercises
    (KEY_Q in-domain, KEY_F1 outside the 50-key law, KEY_LEFT the
    echo lane's arrow) and the MSC lane — EV_MSC code 16 collides
    with KEY_Q's keycode while riding a different event type, the
    kind law's sharpest probe (only the EV_KEY check refuses it).
    The modern setup lane (UI_DEV_SETUP and the bit ioctls — the
    floor probe's own proven shape, green on every leg since
    move 1)."""

    NAME = b"zenictra-minimal-probe"

    def __init__(self) -> None:
        self.fd: int | None = None

    def __enter__(self) -> "ProbeDevice":
        self.fd = os.open("/dev/uinput", os.O_RDWR | os.O_NONBLOCK)
        try:
            fcntl.ioctl(self.fd, UI_SET_EVBIT, _EV_KEY)
            fcntl.ioctl(self.fd, UI_SET_EVBIT, _EV_ABS)
            for code in (_PROBE_KEY_Q, _PROBE_KEY_F1, _PROBE_KEY_LEFT):
                fcntl.ioctl(self.fd, UI_SET_KEYBIT, code)
            # The axis: ABS_HAT0X's bit and range in the one
            # modern ioctl (0..1023, the same dignity a real
            # gamepad's hat carries).
            fcntl.ioctl(
                self.fd, _UI_ABS_SETUP,
                bytearray(_ABS_SETUP.pack(_PROBE_ABS_HAT0X, 0, 1023, 0, 0, 0)),
            )
            setup = _UINPUT_SETUP.pack(
                0x06, 0x1, 0x1, 0x1, self.NAME.ljust(80, b"\x00"), 0,
            )
            fcntl.ioctl(self.fd, UI_DEV_SETUP, bytearray(setup))
            fcntl.ioctl(self.fd, UI_DEV_CREATE)
            return self
        except OSError:
            self.__exit__(None, None, None)
            raise

    def __exit__(self, _t, _e, _tb) -> bool:
        if self.fd is not None:
            try:
                fcntl.ioctl(self.fd, UI_DEV_DESTROY)
            except OSError:
                pass
            os.close(self.fd)
            self.fd = None
        return False

    def event(self, etype: int, code: int, value: int) -> None:
        """One event frame: the event plus its closing SYN_REPORT
        (the whole-frame law the floor certificate witnessed)."""
        assert self.fd is not None
        os.write(
            self.fd,
            _INPUT_EVENT.pack(0, 0, etype, code, value)
            + _INPUT_EVENT.pack(0, 0, _EV_SYN, _SYN_REPORT, 0),
        )


def _run_probe_battery(device: ProbeDevice, maps: dict) -> tuple[bool, str]:
    """The probe battery over one freshly loaded (mutated) body:
    every semantic lane the tap's own law carries, driven through
    the device and judged from the drill's own ring and ledger.
    Returns (ok, the detail) — the verdict's JUDGE is pure and
    lives in sm_minimal.py (probe_verdict, dry-run-pinned); this
    runner only drives and reads."""
    t0_us = time.monotonic_ns() // 1000
    # The record law: press, (autorepeat dies), release.
    device.event(_EV_KEY, _PROBE_KEY_Q, 1)
    device.event(_EV_KEY, _PROBE_KEY_Q, 2)   # autorepeat: no record
    device.event(_EV_KEY, _PROBE_KEY_Q, 0)
    # The domain law: F1 is outside the 50-key domain.
    device.event(_EV_KEY, _PROBE_KEY_F1, 1)
    device.event(_EV_KEY, _PROBE_KEY_F1, 0)
    # The kind law: the ABS event carries KEY_Q's own CODE on a
    # different event type — only the EV_KEY check refuses it.
    device.event(_EV_ABS, _PROBE_ABS_HAT0X, 1)
    device.event(_EV_ABS, _PROBE_ABS_HAT0X, 0)
    # The echo law: the armed arrow dies, the disarmed lift lands.
    why = _control_set(maps[_ROLE_CONTROL], 2, _PROBE_KEY_LEFT)
    if why:
        return False, f"the echo arm refused: {why}"
    device.event(_EV_KEY, _PROBE_KEY_LEFT, 1)
    why = _control_set(maps[_ROLE_CONTROL], 2, 0)
    if why:
        return False, f"the echo disarm refused: {why}"
    device.event(_EV_KEY, _PROBE_KEY_LEFT, 0)
    # The gate law: with the gate off, nothing reaches the ring.
    why = _control_set(maps[_ROLE_CONTROL], 0, 0)
    if why:
        return False, f"the gate arm refused: {why}"
    device.event(_EV_KEY, _PROBE_KEY_Q, 1)
    device.event(_EV_KEY, _PROBE_KEY_Q, 0)
    why = _control_set(maps[_ROLE_CONTROL], 0, 1)
    if why:
        return False, f"the gate re-arm refused: {why}"
    # The dropped lane: a REAL overflow against the 170-record
    # ring — 100 press/release pairs, 200 records of demand.
    for _ in range(_OVERFLOW_TAPS):
        device.event(_EV_KEY, _PROBE_KEY_Q, 1)
        device.event(_EV_KEY, _PROBE_KEY_Q, 0)
    t2_us = time.monotonic_ns() // 1000
    records, why = _ring_records(maps[_ROLE_EVENTS])
    if why:
        return False, why
    dropped, why = _dropped_count(maps[_ROLE_DROPPED])
    if dropped < 0:
        return False, f"the dropped ledger never read: {why}"
    # The judge is the caller's (pure, pinned); this runner hands
    # over the raw readings and the ts window.
    import sm_minimal  # the pure judge (no circular import at
    # module level: the import rides the call, the judge lives in
    # the analysis module).
    return sm_minimal.probe_verdict(
        records, dropped, t0_us - 2_000_000, t2_us + 2_000_000,
        [(_PROBE_KEY_Q, 1), (_PROBE_KEY_Q, 0), (_PROBE_KEY_LEFT, 0)],
        2 * _OVERFLOW_TAPS,
    )


def probe_once(
    device: ProbeDevice, btf_id: int, words: list[int], roles: dict,
) -> tuple[str, str]:
    """One trial: (verdict, detail) with the verdict one of
    'verifier-refused' | 'probe-failed' | 'clean' | 'error'. The
    maps are created fresh for every trial (a clean ring, a zeroed
    ledger — no reset semantics to get wrong), the body is
    patched to the drill's own fds, loaded with the verifier's log
    captured, attached beside the estate's own tap, and run
    through the whole probe battery."""
    maps, why = _create_drill_maps()
    if not maps:
        return "error", why
    try:
        patched, why = _patch_maps(words, roles, maps)
        if not patched:
            return "error", why
        prog_fd, why = _load_prog(patched, btf_id)
        if prog_fd < 0:
            return "verifier-refused", why
        try:
            link_fd, why = _attach(prog_fd)
            if link_fd < 0:
                return "error", why
            try:
                ok, detail = _run_probe_battery(device, maps)
                return ("clean" if ok else "probe-failed"), detail
            finally:
                try:
                    os.close(link_fd)
                except OSError:
                    pass
        finally:
            try:
                os.close(prog_fd)
            except OSError:
                pass
    finally:
        for fd in maps.values():
            try:
                os.close(fd)
            except OSError:
                pass
