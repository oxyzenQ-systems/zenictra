#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The mutation-minimality battery's local dry-run
(night-frontier-Z14, move 3).

The Z3/Z4 discipline, kept: before the push, every pure helper of
the certificate proves itself against synthetic fixtures — the
healthy case pins, and every negative control FAILS as designed.
The judges never see a kernel; the drill (sm_mutate.py) is the
live lane's own concern. The controls:

  - the decoder: the 64-bit encoding round-trips (code, dst, src,
    the signed offsets and immediates — the negative shapes
    included);
  - the parser: the ldimm64 pair owns two slots, the lone half
    refuses judgment, the slot numbering advances exactly;
  - the dataflow certificate: a healthy straight-line body (the
    tap's own shape — an ldimm64 map load, a lookup call, a
    conditional early-out, the record stores, the exit) reads
    dataflow-minimal; a planted dead mov (its register redefined
    before any read) is caught RED; a ja-to-the-next-slot (the
    one NOP-equivalent jump) is caught RED; a store, a call, a
    conditional jump, and the exit are live by their own laws
    even when nothing reads them; the call's argument mov is
    live through the call's own use; an out-of-bounds jump and a
    body without an exit refuse judgment;
  - the probe verdict judge: the healthy readings ride green; a
    leaked autorepeat record, a shifted head, an overflow record
    of a foreign shape, a broken delivered+dropped identity, a
    never-overflowed ledger, and a stale timestamp are all caught
    RED.
"""

from __future__ import annotations

import os
import sys

sys.dont_write_bytecode = True
_HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(_HERE, "..", "supermassive"))
sys.path.insert(0, os.path.join(_HERE, "..", "..", "scripts", "proof"))

import sm_minimal  # noqa: E402

# The live lane imports WHOLE at the dry-run's own seat — the
# move-3 first live run taught the lesson (an import error inside
# a deferred battery import dies on the seat, never at home): the
# battery imports sm_mutate at its call seat, so the dry-run
# imports it at its own, and any bad name in the live lane's
# import block is caught HERE, red, before a kernel ever sees it.
import sm_mutate  # noqa: E402

FAILURES = 0


def check(name: str, ok: bool, detail: str = "") -> None:
    global FAILURES
    mark = "PASS" if ok else "FAIL"
    print(f"[{mark}] {name}" + (f" — {detail}" if detail else ""))
    if not ok:
        FAILURES += 1


def enc(code: int, dst: int, src: int, off: int, imm: int) -> int:
    """The little-endian 64-bit instruction encoding (the pure
    builder the fixtures ride)."""
    regs = (src & 0xF) << 4 | (dst & 0xF)
    return (
        (code & 0xFF)
        | (regs << 8)
        | ((off & 0xFFFF) << 16)
        | ((imm & 0xFFFFFFFF) << 32)
    )


MOV_R0_1 = enc(0xB7, 0, 0, 0, 1)
MOV_R0_2 = enc(0xB7, 0, 0, 0, 2)
MOV_R1_5 = enc(0xB7, 1, 0, 0, 5)
EXIT = enc(0x95, 0, 0, 0, 0)
CALL_1 = enc(0x85, 0, 0, 0, 1)
JA_NEXT = enc(0x05, 0, 0, 0, 0)          # ja +0: the next slot
JA_FWD = enc(0x05, 0, 0, 1, 0)           # ja +1: lands on the exit
JNE_R3_1_FWD = enc(0x55, 3, 0, 2, 1)     # jne r3, 1, +2 -> slot 4
MOV_R1_R6 = enc(0xBF, 1, 6, 0, 0)        # r1 = r6 (the map)
STX_R2_AT_R1 = enc(0x7B, 1, 2, 0, 0)     # stx *(u64*)(r1+0), r2
LDX_R3_AT_R1 = enc(0x79, 3, 1, 0, 0)     # r3 = *(u64*)(r1+0)
LDIMM64_R6_MAP = enc(0x18, 6, 1, 0, 0x1234)  # ldimm64 r6, map fd


def main() -> int:
    # ── The live lane's own import ─────────────────────────────
    check(
        "the live lane imports whole (the deferred-import lesson)",
        hasattr(sm_mutate, "UI_SET_ABSBIT")
        and sm_mutate.UI_SET_ABSBIT == 0x40045567
        and hasattr(sm_mutate, "ProbeDevice")
        and hasattr(sm_mutate, "probe_once"),
        "sm_mutate's import block answers every name the battery "
        "defers to it",
    )

    # ── The decoder ────────────────────────────────────────────
    code, dst, src, off, imm = sm_minimal.decode_insn(
        enc(0x55, 3, 4, -2, -7)
    )
    check(
        "the decoder round-trips the signed fields",
        (code, dst, src, off, imm) == (0x55, 3, 4, -2, -7),
        f"{(code, dst, src, off, imm)}",
    )
    check(
        "the ldimm64 opcode is the pair's own",
        sm_minimal.is_ldimm64(0x18) and not sm_minimal.is_ldimm64(0x79),
    )

    # ── The parser ─────────────────────────────────────────────
    insns, err = sm_minimal.parse_insns(
        [MOV_R0_1, LDIMM64_R6_MAP, 0, EXIT],
    )
    check(
        "the ldimm64 pair owns two slots",
        not err
        and len(insns) == 3
        and insns[0].slot == 0
        and insns[1].slot == 1
        and insns[2].slot == 3
        and insns[1].wide,
        f"slots={[i.slot for i in insns]} err={err!r}",
    )
    _insns, err = sm_minimal.parse_insns([LDIMM64_R6_MAP])
    check(
        "a lone ldimm64 half refuses judgment",
        bool(err),
        err,
    )

    # ── The dataflow certificate ───────────────────────────────
    # The tap's own shape, in miniature: the gate lookup with its
    # conditional early-out, the record store, the exit.
    healthy = [
        LDX_R3_AT_R1,               # 0: r3 = gate (from r1)
        JNE_R3_1_FWD,               # 1: the gate's early-out
        LDIMM64_R6_MAP,             # 2..3: the map
        0,
        MOV_R1_R6,                  # 4: the call's map argument
        CALL_1,                     # 5: the lookup/reserve
        STX_R2_AT_R1,               # 6: the record store
        EXIT,                       # 7
    ]
    insns, dead, shape, err = sm_minimal.dce_dead_slots(healthy)
    check(
        "a healthy straight-line body reads dataflow-minimal",
        not err and not dead and shape["instructions"] == 7
        and shape["slots"] == 8,
        f"err={err!r} dead={dead} shape={shape}",
    )

    # A planted dead mov: r0 redefined before the exit reads it.
    _ins, dead, _shape, err = sm_minimal.dce_dead_slots(
        [MOV_R0_1, MOV_R0_2, EXIT],
    )
    check(
        "a dead mov (redefined before any read) is caught RED",
        not err and dead == [0],
        f"dead={dead}",
    )

    # The ja-to-next-slot: the one NOP-equivalent jump.
    _ins, dead, _shape, err = sm_minimal.dce_dead_slots(
        [MOV_R0_1, JA_NEXT, EXIT],
    )
    check(
        "a ja to the next slot is caught RED",
        not err and dead == [1],
        f"dead={dead}",
    )

    # A forward ja is a control effect, live by law.
    _ins, dead, _shape, err = sm_minimal.dce_dead_slots(
        [MOV_R0_1, JA_FWD, MOV_R0_2, EXIT],
    )
    check(
        "a forward ja is a control effect, live by law",
        not err and not dead,
        f"dead={dead}",
    )

    # A store nobody reads is live by its own side effect.
    _ins, dead, _shape, err = sm_minimal.dce_dead_slots(
        [MOV_R0_1, STX_R2_AT_R1, EXIT],
    )
    check(
        "a store is live by side effect",
        not err and not dead,
        f"dead={dead}",
    )

    # The call's argument mov is live through the call's use.
    _ins, dead, _shape, err = sm_minimal.dce_dead_slots(
        [MOV_R1_5, CALL_1, MOV_R0_1, EXIT],
    )
    check(
        "the call's argument mov is live through the call",
        not err and not dead,
        f"dead={dead}",
    )

    # The 5.1 conditional ops (the first live harvest's lesson:
    # the domain checks compile to JLT pairs — an analysis that
    # misses one opcode reads a load-bearing range check as dead;
    # these fixtures are the exact pattern the real body rides).
    jlt_pair = [
        enc(0x04, 1, 0, 0, -44),        # w1 += -44
        enc(0xA6, 1, 0, 0, 7),          # if w1 < 0x7 goto +0 (the exit)
        EXIT,
    ]
    _ins, dead, _shape, err = sm_minimal.dce_dead_slots(jlt_pair)
    check(
        "a JLT range pair (the domain check's own shape) is live",
        not err and not dead,
        f"dead={dead} err={err!r}",
    )
    for op, name in [
        (0xB6, "JLE"), (0xC6, "JSLT"), (0xD6, "JSLE"),
        (0x16, "JEQ"), (0x66, "JSGT"),
    ]:
        body = [enc(0x04, 1, 0, 0, -30), enc(op, 1, 0, 0, 9), EXIT]
        _ins, dead, _shape, err = sm_minimal.dce_dead_slots(body)
        check(
            f"a {name} range pair is live",
            not err and not dead,
            f"dead={dead}",
        )

    # An out-of-bounds jump refuses judgment.
    _ins, _dead, _shape, err = sm_minimal.dce_dead_slots(
        [enc(0x05, 0, 0, 9, 0), EXIT],
    )
    check(
        "an out-of-bounds jump refuses judgment",
        bool(err),
        err,
    )

    # A body without an exit refuses judgment.
    _ins, _dead, _shape, err = sm_minimal.dce_dead_slots([MOV_R0_1])
    check(
        "a body without an exit refuses judgment",
        bool(err),
        err,
    )

    # ── The fd patcher (the fifth live-run scar, pinned) ──────
    body = [
        enc(0x18, 1, 0, 0, 0),        # word 0: the control map (src 0)
        0,                             # word 1: the pair's second half
        enc(0x18, 6, 0, 0, 0),        # word 2: the events map
        0,
        enc(0x18, 7, 0, 0, 0),        # word 4: the dropped map
        0,
        EXIT,                          # word 6
    ]
    roles = {0: "control", 2: "events", 4: "dropped"}
    maps = {"events": 31, "control": 32, "dropped": 33}
    patched, why = sm_mutate._patch_maps(body, roles, maps)
    # The round-trip anchor (the fifth scar's own lesson): the
    # patched word must DECODE to the original code, dst, and off,
    # with src_reg the pseudo-fd form (1) and the imm the fd — the
    # decoder is independent of the patcher's mask, so a wrong
    # mask cannot pass this control (the first control was
    # hand-computed from the same wrong model as the bug it
    # pinned).
    def decodes(word):
        return sm_minimal.decode_insn(word)

    ok_patch = (
        not why
        and patched is not None
        and decodes(patched[0]) == (0x18, 1, 1, 0, 32)
        and decodes(patched[2]) == (0x18, 6, 1, 0, 31)
        and decodes(patched[4]) == (0x18, 7, 1, 0, 33)
        and patched[1] == 0 and patched[3] == 0 and patched[5] == 0
        and patched[6] == EXIT
    )
    check(
        "the fd patcher sets the pseudo-fd form and swaps the imm "
        "(the decoder's own round-trip)",
        ok_patch,
        f"why={why!r} decoded0={decodes(patched[0]) if patched else None}",
    )
    # A MUTATED map word (the NOP broke the ldimm64): the patcher
    # skips it — the verifier's own refusal is that mutation's
    # witness, never the patcher's error.
    _p, why = sm_mutate._patch_maps(
        [EXIT] + body[1:], {0: "control", 2: "events", 4: "dropped"}, maps,
    )
    check(
        "a mutated map word is skipped, not refused",
        not why
        and _p is not None
        and _p[0] == EXIT
        and sm_minimal.decode_insn(_p[2]) == (0x18, 6, 1, 0, 31),
        f"why={why!r}",
    )
    _p, why = sm_mutate._patch_maps(body, roles, {"events": 31})
    check(
        "a missing drill map refuses judgment",
        bool(why) and "no drill map" in why,
        why,
    )

    # ── The ELF lane (the tracked prebuilt, the dry-run's own
    # fixture: the real artifact, parsed every push) ───────────
    elf_words, elf_roles, why = sm_mutate.elf_body_and_roles()
    ok_elf = (
        not why
        and len(elf_words) > 0
        and all((elf_words[i] & 0xFF) == 0x18 for i in elf_roles)
        and sorted(elf_roles.values()) == [
            "control", "control", "dropped", "events",
        ]
    )
    check(
        "the tracked ELF's original body parses with its map roles",
        ok_elf,
        f"words={len(elf_words)} roles={elf_roles} why={why!r}",
    )

    # ── The probe verdict judge ────────────────────────────────
    protocol = [(16, 1), (16, 0), (105, 0)]
    demand = 200
    ok, detail = sm_minimal.probe_verdict(
        [(5_000_000, c, v) for c, v in protocol]
        + [(5_000_001, 16, 1), (5_000_002, 16, 0)] * 83
        + [(5_000_003, 16, 1)],
        33, 4_000_000, 6_000_000, protocol, demand,
    )
    check(
        "the healthy readings ride green",
        ok and "identity" in detail,
        detail,
    )

    ok, detail = sm_minimal.probe_verdict(
        [(5_000_000, c, v) for c, v in protocol] + [(5_000_004, 16, 2)],
        200, 4_000_000, 6_000_000, protocol, demand,
    )
    check(
        "a leaked autorepeat record is caught RED",
        not ok and "overflow record" in detail,
        detail,
    )

    ok, detail = sm_minimal.probe_verdict(
        [(5_000_000, 16, 1), (5_000_001, 16, 0)],
        1, 4_000_000, 6_000_000, protocol, demand,
    )
    check(
        "a missing protocol record is caught RED",
        not ok and "never landed" in detail,
        detail,
    )

    # A broken RANGE: the protocol's own mid-sweep record missing
    # (the sweep types 50 keys; a NOP'd range check drops one).
    long_protocol = [(c, v) for c in range(2, 14) for v in (1, 0)]
    torn = [
        (5_000_000 + i, c, v)
        for i, (c, v) in enumerate(long_protocol)
        if not (c == 7 and v == 1)   # the '7' key's press never lands
    ]
    ok, detail = sm_minimal.probe_verdict(
        torn, 200, 4_000_000, 6_000_000, long_protocol, 200,
    )
    check(
        "a broken range (a missing mid-sweep record) is caught RED",
        not ok and "never landed" in detail,
        detail,
    )

    # A leaked FENCE: an out-of-domain record inside the sweep.
    leaky = [
        (5_000_000, 2, 1), (5_000_001, 2, 0),
        (5_000_002, 15, 1),              # the fence code 15 leaked
        (5_000_003, 3, 1),
    ]
    ok, detail = sm_minimal.probe_verdict(
        leaky, 200, 4_000_000, 6_000_000,
        [(2, 1), (2, 0), (3, 1)], 200,
    )
    check(
        "a leaked fence record is caught RED",
        not ok,
        detail,
    )

    ok, detail = sm_minimal.probe_verdict(
        [(5_000_000, c, v) for c, v in protocol]
        + [(5_000_005, 59, 1)],
        200, 4_000_000, 6_000_000, protocol, demand,
    )
    check(
        "a foreign overflow record is caught RED",
        not ok and "overflow record" in detail,
        detail,
    )

    ok, detail = sm_minimal.probe_verdict(
        [(5_000_000, c, v) for c, v in protocol]
        + [(5_000_006, 16, 1)] * 150,
        40, 4_000_000, 6_000_000, protocol, demand,
    )
    check(
        "a broken delivered+dropped identity is caught RED",
        not ok and "identity" in detail,
        detail,
    )

    ok, detail = sm_minimal.probe_verdict(
        [(5_000_000, c, v) for c, v in protocol]
        + [(5_000_007, 16, 1)] * 197,
        0, 4_000_000, 6_000_000, protocol, demand,
    )
    check(
        "a never-overflowed ledger is caught RED",
        not ok and "never overflowed" in detail,
        detail,
    )

    ok, detail = sm_minimal.probe_verdict(
        [(9_000_000, c, v) for c, v in protocol]
        + [(5_000_008, 16, 1)] * 167,
        33, 4_000_000, 6_000_000, protocol, demand,
    )
    check(
        "a stale timestamp is caught RED",
        not ok and "monotonic window" in detail,
        detail,
    )

    # ── The residue class (the named admission rule) ───────────
    null_guard = [
        enc(0x85, 0, 0, 0, 1),        # call 1 (the lookup)
        enc(0x15, 0, 0, 5, 0),        # jeq r0, 0, +5 (the null guard)
        EXIT,
    ]
    ok, name = sm_minimal.is_residue(null_guard, 1)
    check(
        "the null-check guard after a call is admitted residue",
        ok and "null-check" in name,
        name,
    )
    key_prep = [
        enc(0xB4, 1, 0, 0, 2),        # mov32 r1, 2 (the key constant)
        enc(0x63, 10, 1, -8, 0),      # stx [r10-8], r1 (the key slot)
        EXIT,
    ]
    ok, name = sm_minimal.is_residue(key_prep, 0)
    check(
        "the key-constant prep feeding the stack key is admitted "
        "residue",
        ok and "key-constant" in name,
        name,
    )
    ok, name = sm_minimal.is_residue(key_prep, 1)
    check(
        "the key-prep unit's store half is admitted residue (the "
        "stale stack value is kernel garbage, probe-uninducible)",
        ok and "key store half" in name,
        name,
    )
    stray_store = [
        enc(0x07, 2, 0, 0, -4),       # an add, not the key const
        enc(0x63, 10, 2, -4, 0),      # a stack store without the prep
        EXIT,
    ]
    ok, _name = sm_minimal.is_residue(stray_store, 1)
    check(
        "a stack store outside the prep unit is NOT residue",
        not ok,
        "only the key lane's own unit is the class",
    )
    stray = [
        enc(0xB7, 3, 0, 0, 7),        # a plain mov — a clean survivor
        EXIT,                          # outside the class is RED
    ]
    ok, _name = sm_minimal.is_residue(stray, 0)
    check(
        "a clean survivor outside the class is not admitted",
        not ok,
        "the contradiction class stays red",
    )

    if FAILURES:
        print(f"\ndryrun-minimal: {FAILURES} control(s) failed", flush=True)
        return 1
    print("\ndryrun-minimal: every control held", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
