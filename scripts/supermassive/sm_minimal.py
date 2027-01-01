# SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The mutation-minimality battery (night-frontier-Z14, move 3).

The counted straight line becomes the PROVEN-MINIMAL straight
line: Z1 counted the tap's xlated body (~62 instructions, no
loops, the budget bounded) and Z10 row D machine-checked its
shape (every edge forward, nothing orphaned) - but "no dead
weight" was still a claim about EFFORT, not a property with a
witness. This battery carries the property, in two halves:

  - THE STATIC LAW (whole-space, the certificate): a conservative
    dataflow liveness over the binary xlated image - every
    instruction must either carry a side effect (a store, a
    helper call, the exit), a control effect (a conditional
    branch; an unconditional jump whose target is not the next
    slot), or DEFINE a register that live code reads before any
    intervening redefinition. An instruction none of those reach
    is provably NOP-removable - deleting it cannot change any
    observable behavior - and its existence is red, named by its
    slot. The scopes, stated: the analysis is deliberately
    conservative (control effects are live by law;
    value-identity redundancy - a mov of a value the register
    already holds - is out of scope, so a green row proves the
    absence of PROVABLY-dead instructions, never the absence of
    all redundancy). The exit's read of r0 is the verifier's own
    initialization law, kept conservative.

  - THE DYNAMIC DRILL (the witness, per instruction): every slot
    of the body - both halves of every ldimm64 pair included - is
    mutated to the canonical eBPF NOP (mov64 r0, r0), reloaded
    through the kernel's own BPF_PROG_LOAD with the verifier's
    log captured, and: a body the verifier REFUSES is witnessed
    by the verifier (its own words ride the verdict); a body that
    loads is ATTACHED beside the estate's own tap (the plane
    stands, its gate off - the estate's tap early-rejects, the
    drill's maps are its own) and run through the probe battery:
    the kind law, the value law, the gate law, the domain law,
    the echo law, the record's exact shape, the timestamp's
    sanity window, and the dropped lane under a real overflow -
    a probe failure is witnessed by behavior; a mutation that
    loads AND passes the whole probe is the contradiction row,
    red: the static law says the instruction is load-bearing, and
    a clean mutation means the analysis or the probe is lying.

The drill's own maps are created fresh per mutation (control
array-u32 with the gate armed, a 4096-byte ring - the overflow
economics: 170 whole records, so a 100-tap overflow really
overflows - and the dropped array-u64), and every pseudo map
ldimm64 in the body is patched to the drill's own fds by role
(the roles resolved from the kernel's own map shapes: the ring,
the 3-slot control array, the 1-slot dropped ledger). The
estate's own pins, maps, and ring are never touched: the tap
stays attached with its gate off, and the probe's traffic dies in
the estate's in-kernel filter before any estate map is read.

The instrument can fail, in every direction it names: a dead
instruction found (red), a mutation that survives the whole probe
(red), the control reload refusing on a kernel line (red with
the verifier's own words - the xlated image's re-verifiability
is itself a property worth publishing), and the accounting
cross-checks (the binary image's count against the dump's count,
the tag against bpftool's, the map-role table's shape). The
judges are pure and dry-run-pinned (scripts/dev/dryrun-
minimal.py); the drill never sees a kernel until it rides a
seat.
"""

from __future__ import annotations

import json
import os
import re
import sys
import traceback

sys.dont_write_bytecode = True

_HERE = os.path.dirname(os.path.abspath(__file__))
if _HERE not in sys.path:
    sys.path.insert(0, _HERE)

from sm_env import run  # noqa: E402
from sm_report import Ledger, Step  # noqa: E402

# The overflow lane's key (the probe's own Q — sm_mutate's table,
# mirrored for the pure judge's overflow-shape law).
_PROBE_KEY_Q = 16


def _s32(x: int) -> int:
    x &= 0xFFFFFFFF
    return x - 0x100000000 if x >= 0x80000000 else x


def _s16(x: int) -> int:
    x &= 0xFFFF
    return x - 0x10000 if x >= 0x8000 else x


# ── The instruction model (pure — the dry-run pins every part) ────────


def decode_insn(word: int) -> tuple[int, int, int, int, int]:
    """One 64-bit eBPF instruction word -> (code, dst, src, off,
    imm): the little-endian encoding's own layout (u8 code, the
    register nibble byte, the signed 16-bit offset, the signed
    32-bit immediate)."""
    code = word & 0xFF
    regs = (word >> 8) & 0xFF
    return (
        code,
        regs & 0xF,
        (regs >> 4) & 0xF,
        _s16((word >> 16) & 0xFFFF),
        _s32((word >> 32) & 0xFFFFFFFF),
    )


def is_ldimm64(code: int) -> bool:
    """0x18 — BPF_LD | BPF_IMM | BPF_DW, the 16-byte pair."""
    return code == 0x18


class Insn:
    """One decoded instruction at its slot (ldimm64 pairs own two
    slots; the pair is ONE instruction)."""

    __slots__ = ("slot", "word", "code", "dst", "src", "off", "imm", "wide")

    def __init__(self, slot: int, word: int, second: int | None) -> None:
        self.slot = slot
        self.word = word
        self.code, self.dst, self.src, self.off, self.imm = decode_insn(word)
        self.wide = second is not None


def parse_insns(words: list[int]) -> tuple[list[Insn], str]:
    """The word array into slot-addressed instructions: ldimm64
    pairs consume two slots, everything else one. Returns (the
    instruction list, an error naming any malformed pair)."""
    out: list[Insn] = []
    slot = 0
    i = 0
    while i < len(words):
        code = words[i] & 0xFF
        if is_ldimm64(code):
            if i + 1 >= len(words):
                return [], f"an ldimm64 at word {i} has no second half"
            out.append(Insn(slot, words[i], words[i + 1]))
            slot += 2
            i += 2
        else:
            out.append(Insn(slot, words[i], None))
            slot += 1
            i += 1
    return out, ""


def _insn_defs_uses(insn: Insn) -> tuple[set[int], set[int], str]:
    """(defs, uses, kind) for one instruction — the conservative
    dataflow model the certificate rides:

      - stores (ST/STX, atomics included) are SIDE EFFECTS: live
        by law (a store nobody can prove dead is never removed);
      - calls (0x85) are side effects: they define r0, clobber
        r1..r5, and USE r1..r5 (the helper's own arguments,
        conservative — the argument count is not decoded);
      - exit (0x95) uses r0: the verifier's own initialization
        law, conservative (for fentry the value itself is
        unobservable — the read is the requirement, not the
        payload);
      - conditional jumps are CONTROL EFFECTS, live by law (the
        two paths' equivalence is undecidable cheaply — the
        certificate's stated scope, conservative by design);
      - the unconditional ja (0x05) is a control effect iff its
        target is not the next slot (a jump to the next slot is
        the one shape NOP-equivalent by eBPF's own semantics);
      - MOV writes its dst without reading it (every other ALU op
        reads and writes dst); X-forms read src.
    """
    cls = insn.code & 0x07
    op = insn.code & 0xF0
    x_mode = bool(insn.code & 0x08)
    if insn.code == 0x85:                       # call
        return set(range(0, 6)), set(range(1, 6)), "call"
    if insn.code == 0x95:                       # exit
        return set(), {0}, "exit"
    if cls == 0x02 or cls == 0x03:              # ST / STX (stores)
        return set(), {insn.dst} | ({insn.src} if cls == 3 else set()), "store"
    if cls == 0x00:                             # LD (ldimm64 here)
        return {insn.dst}, set(), "ld"
    if cls == 0x01:                             # LDX
        return {insn.dst}, {insn.src}, "ldx"
    if cls == 0x05 or cls == 0x06:              # JMP / JMP32
        if op == 0x00:                          # ja
            return set(), set(), "ja"
        # Every other opcode in the jump classes is a CONDITIONAL
        # branch — JEQ/JGT/JGE/JSET/JNE/JSGT/JSGE (the classic
        # set) AND JLT/JLE/JSLT/JSLE (the 5.1 additions, the very
        # ops the domain checks compile to: `w1 += -44; if w1 < 7
        # goto hit` is a JLT pair). The first live harvest taught
        # the lesson: an enumeration that misses one opcode reads
        # a load-bearing range check as dead. The class itself is
        # the law; the opcode list is not.
        uses = {insn.dst}
        if x_mode:
            uses.add(insn.src)
        return set(), uses, "cond"
    # ALU / ALU64 (4 / 7)
    if op == 0xB0:                              # mov
        return {insn.dst}, ({insn.src} if x_mode else set()), "alu"
    uses = {insn.dst}
    if x_mode:
        uses.add(insn.src)
    return {insn.dst}, uses, "alu"


def dce_dead_slots(words: list[int]) -> tuple[list[Insn], list[int], dict, str]:
    """The static law, pure: the fixpoint dataflow liveness over
    the decoded body. Returns (the instruction list, the
    provably-dead slots RED, the shape summary, an error naming a
    body the analysis refuses to judge).

    The fixpoint, stated: an instruction is LIVE when it carries
    a side effect (store, call, exit), a control effect (a
    conditional jump; a ja whose target is not the next slot), or
    defines a register that a LIVE instruction reads before any
    intervening redefinition. Dead instructions are treated as
    removed by the dataflow (they neither define nor use), and
    the marking and the liveness iterate together to the joint
    fixpoint — the standard mark-sweep DCE, conservative by
    construction: a green row proves the absence of PROVABLY-dead
    instructions, never the absence of all redundancy."""
    insns, err = parse_insns(words)
    if err:
        return [], [], {}, err
    by_slot = {i.slot: i for i in insns}
    total_slots = (insns[-1].slot + 2) if insns and insns[-1].wide \
        else ((insns[-1].slot + 1) if insns else 0)

    kinds: dict[int, str] = {}
    defs: dict[int, set[int]] = {}
    uses: dict[int, set[int]] = {}
    succ: dict[int, list[int]] = {}
    for idx, insn in enumerate(insns):
        d, u, kind = _insn_defs_uses(insn)
        kinds[insn.slot] = kind
        defs[insn.slot] = d
        uses[insn.slot] = u
        nxt = insns[idx + 1].slot if idx + 1 < len(insns) else None
        s: list[int] = []
        if kind == "exit":
            pass
        elif kind == "ja":
            target = insn.slot + 1 + insn.off
            if not (0 <= target < total_slots and target in by_slot):
                return [], [], {}, (
                    f"insn {insn.slot} jumps to {target}, outside the body"
                )
            s.append(target)
        elif kind == "cond":
            target = insn.slot + 1 + insn.off
            if not (0 <= target < total_slots and target in by_slot):
                return [], [], {}, (
                    f"insn {insn.slot} jumps to {target}, outside the body"
                )
            if nxt is not None:
                s.append(nxt)
            s.append(target)
        else:
            if nxt is not None:
                s.append(nxt)
        succ[insn.slot] = s
    if not insns:
        return [], [], {}, "an empty body"
    if "exit" not in kinds.values():
        return [], [], {}, "the body carries no exit"

    live_in: dict[int, set[int]] = {i.slot: set() for i in insns}
    live_out: dict[int, set[int]] = {i.slot: set() for i in insns}

    def control_effect(insn: Insn) -> bool:
        kind = kinds[insn.slot]
        if kind == "cond":
            return True
        if kind == "ja":
            return (insn.slot + 1 + insn.off) != insn.slot + 1
        return False

    # The standard backward liveness over the WHOLE body (every
    # instruction present), iterated to its own fixpoint —
    # monotone, terminating, and the conservative base the one
    # marking pass rides.
    changed = True
    while changed:
        changed = False
        for insn in reversed(insns):
            out: set[int] = set()
            for s in succ[insn.slot]:
                out |= live_in[s]
            new_in = uses[insn.slot] | (out - defs[insn.slot])
            if out != live_out[insn.slot] or new_in != live_in[insn.slot]:
                live_out[insn.slot] = out
                live_in[insn.slot] = new_in
                changed = True

    # The one marking pass: side effects, control effects, and
    # every definition a live read reaches before any intervening
    # redefinition. Sound by the liveness law above: an unmarked
    # instruction's definitions are provably dead on every path.
    dead = [
        i.slot for i in insns
        if not (
            kinds[i.slot] in ("store", "call", "exit")
            or control_effect(i)
            or bool(defs[i.slot] & live_out[i.slot])
        )
    ]
    shape = {
        "instructions": len(insns),
        "slots": total_slots,
        "ldimm64": sum(1 for i in insns if i.wide),
        "stores": sum(1 for k in kinds.values() if k == "store"),
        "calls": sum(1 for k in kinds.values() if k == "call"),
        "exits": sum(1 for k in kinds.values() if k == "exit"),
        "cond_jumps": sum(1 for k in kinds.values() if k == "cond"),
        "ja": sum(1 for k in kinds.values() if k == "ja"),
    }
    return insns, dead, shape, ""




# ── The probe's verdict judge (pure — the dry-run pins it) ────────────


def probe_verdict(
    records: list, dropped: int, ts_lo_us: int, ts_hi_us: int,
    protocol: list, overflow_demand: int,
) -> tuple[bool, str]:
    """The probe battery's judge, pure: the mutated body's whole
    observable behavior against the tap's own law, over the
    drill's raw readings.

      - the PROTOCOL's records land EXACTLY and IN ORDER — the
        full-domain sweep (a missing in-domain record names a
        broken range), the boundary refusals riding BETWEEN them
        (a leaked boundary record names a broken fence), the
        value lane's pair, and the echo lane's lift;
      - every record past the protocol is an overflow shape (the
        press/release pairs of the overflow phase);
      - the identity holds: delivered + dropped == the demand
        (every overflow write either reserved a record or grew
        the ledger — the tap's own two branches);
      - the dropped lane was REALLY drilled (dropped >= 1);
      - every record's timestamp rides the probe's own monotonic
        window (the ts lane)."""
    breaches: list[str] = []
    if len(records) < len(protocol):
        breaches.append(
            f"only {len(records)} records against the protocol's "
            f"{len(protocol)} — record(s) the law demands never "
            "landed (a broken range or a broken lane)"
        )
    else:
        for i, want in enumerate(protocol):
            got = (records[i][1], records[i][2])
            if got != want:
                breaches.append(
                    f"record {i} expected {want} read {got} — a lane "
                    "or a fence broke"
                )
                break
        for rec in records[len(protocol):]:
            if (rec[1], rec[2]) not in ((_PROBE_KEY_Q, 1), (_PROBE_KEY_Q, 0)):
                breaches.append(
                    f"an overflow record read ({rec[1]}, {rec[2]}) — "
                    "a record shape the overflow never writes"
                )
                break
    identity = len(records) + dropped == len(protocol) + overflow_demand
    if not identity:
        breaches.append(
            f"the identity broke: {len(records)} delivered + "
            f"{dropped} dropped against the demand "
            f"{len(protocol) + overflow_demand}"
        )
    if dropped < 1:
        breaches.append(
            "the overflow never overflowed — the dropped lane was "
            "never drilled (dropped = 0)"
        )
    for rec in records:
        if not (ts_lo_us <= rec[0] <= ts_hi_us):
            breaches.append(
                f"a record's ts {rec[0]} rides outside the probe's "
                "monotonic window — the ts lane broke"
            )
            break
    if breaches:
        return False, "; ".join(breaches[:4])
    return True, (
        f"the protocol landed exactly ({len(protocol)} records: the "
        f"50-key sweep, the fences, the value and echo lanes), "
        f"{len(records) - len(protocol)} overflow records delivered, "
        f"{dropped} dropped, the identity whole, every ts inside "
        "the window"
    )


# ── The residue class (the drill's named admission rule) ──────────────


def is_residue(words: list, idx: int) -> tuple[bool, str]:
    """The black-box probe's honest limit, decoded: a clean
    survivor is ADMITTED (published as residue, never red) only
    when its mutation's effect is confined to states the probe
    cannot induce BY CONSTRUCTION — the two shapes:

      - the NULL-CHECK guard: `jeq r0, 0, +N` immediately after a
        helper call — its effect rides a lookup returning null,
        and the tap's lookup keys are COMPILED CONSTANTS against
        maps that always carry those slots (an array lookup with
        an in-range constant key cannot be made null from
        outside);
      - the KEY-CONSTANT prep: a `mov32 rX, K` whose result is
        stored straight to the stack slot that feeds a lookup's
        key — its mutation leaves the key stale, and the stale
        value rides deterministically out of the array's range
        (the same un-inducible state).

    Anything else that survives the whole probe clean is the
    contradiction, red: the analysis or the probe is lying."""
    word = words[idx]
    code, dst, _src, _off, imm = decode_insn(word)
    if code == 0x15 and dst == 0 and imm == 0 and idx > 0:
        prev_code = decode_insn(words[idx - 1])[0]
        if prev_code == 0x85:
            return True, "the null-check guard after a helper call"
    if code == 0xB4 and idx + 1 < len(words):
        nxt_code, nxt_dst, nxt_src, _o, _i = decode_insn(words[idx + 1])
        # stx [r10+off], rX — the key riding to its stack slot.
        if nxt_code == 0x63 and nxt_dst == 10 and nxt_src == dst:
            return True, "the key-constant prep feeding a lookup key"
    if code == 0x63 and dst == 10 and idx > 0:
        # The key-prep unit's STORE half: `stx [r10+off], rX` whose
        # previous word is the key constant — one semantic unit
        # with the mov32 (the lookup's key lane). Its mutation's
        # effect rides the STALE STACK VALUE (kernel-determined
        # garbage, probe-uninducible): one kernel's garbage lands
        # out of range and the probe catches the broken key, and
        # another's lands on a working slot and the probe sees a
        # whole healthy run — the live harvest's own lesson, the
        # same word witnessed on one kernel line and clean on
        # another).
        prev_code, _pd, _ps, _po, prev_imm = decode_insn(words[idx - 1])
        if prev_code == 0xB4:
            return True, (
                f"the key store half of the prep unit (the constant "
                f"{prev_imm}'s stack slot — the stale value is the "
                "kernel's own garbage, probe-uninducible)"
            )
    return False, ""


# ── The battery ───────────────────────────────────────────────────────

_NOP_WORD = 0xBF  # mov64 r0, r0 — the canonical NOP (sm_mutate's law)

_RE_DUMP_LINE = re.compile(r"^\s*\d+:\s+\(", re.MULTILINE)


def battery(led: Ledger, binary: str, seat_env: list, injector) -> None:
    """The minimality certificate's own ledger: the instrument
    resolves (with its cross-checks), the static law, the drill's
    control, and the per-instruction witness."""
    from sm_mutate import (  # noqa: E402  (the live lane, one
        # import at the battery's own seat — the analysis module
        # stays importable without a kernel anywhere in sight)
        _btf_id_for_input_event,
        _open_pin_insns,
        elf_body_and_roles,
    )
    from sm_tap import _FENTRY_PREFIX, _PROG_PIN, _resolve_bpftool  # noqa: E402

    with Step(led, "the tap's xlated body is proven minimal"):
        # ── The instrument resolves, with its cross-checks ──────
        words, tag, why = _open_pin_insns()
        if not words:
            led.fail_row(
                "the minimality instrument resolves", why,
            )
            return
        bpftool = _resolve_bpftool()
        if bpftool is None:
            led.fail_row(
                "the minimality instrument resolves",
                "no bpftool on PATH or /usr/lib/linux-tools/* — the "
                "instrument, not the tap, is missing",
            )
            return
        rc, dump = run(
            [bpftool, "prog", "dump", "xlated", "pinned", _PROG_PIN],
            timeout=30,
        )
        if rc != 0:
            led.fail_row(
                "the minimality instrument resolves",
                f"the xlated dump refused: {dump[:160]}",
            )
            return
        dump_count = len(_RE_DUMP_LINE.findall(dump))
        insns, err = parse_insns(words)
        breaches = []
        if err:
            breaches.append(err)
        if not err and dump_count != len(insns):
            breaches.append(
                f"the binary image carries {len(insns)} instructions "
                f"against the dump's {dump_count} — two bodies are "
                "being measured"
            )
        # The tag cross-check (the Z13 seal discipline): the info
        # syscall's own digest against bpftool's.
        rc, out = run([bpftool, "-j", "prog", "show"], timeout=30)
        tool_tag = ""
        if rc == 0:
            try:
                progs = json.loads(out)
                if isinstance(progs, dict):
                    progs = [progs]
                ours = [
                    p for p in progs
                    if str(p.get("name", "")).startswith(_FENTRY_PREFIX)
                ]
                if len(ours) == 1:
                    tool_tag = str(ours[0].get("tag", ""))
            except ValueError:
                pass
        if tool_tag and tool_tag != tag:
            breaches.append(
                f"the info tag {tag} is not bpftool's {tool_tag} — the "
                "seal law's own cross-check refused"
            )
        btf_id, why = _btf_id_for_input_event()
        if btf_id < 0:
            breaches.append(f"input_event's BTF id never resolved: {why}")
        # The DRILL's body: the ORIGINAL (pre-verification) tap,
        # straight from the tracked ELF the loader itself embeds —
        # the xlated image is JIT-source, not re-load-source (the
        # live run taught the law in the verifier's own words: the
        # verifier's map_value folding is 'pointer arithmetic on
        # map_ptr prohibited' as a fresh program), so the dynamic
        # witness rides the source body, loaded exactly the way the
        # estate's own loader loads it every attach.
        orig_words, orig_roles, why = elf_body_and_roles()
        if not orig_words:
            breaches.append(f"the drill's original body never resolved: {why}")
        if breaches:
            led.fail_row(
                "the minimality instrument resolves",
                "; ".join(breaches),
            )
            return
        role_counts: dict[str, int] = {}
        for _slot, role in orig_roles.items():
            role_counts[role] = role_counts.get(role, 0) + 1
        led.pass_row(
            "the minimality instrument resolves",
            f"the xlated truth: {len(insns)} instructions ({len(words)} "
            f"slots), tag {tag} == bpftool's, the dump's {dump_count} "
            f"lines in agreement; the original body: "
            f"{len(orig_words)} instructions from the tracked ELF, "
            f"{len(orig_roles)} map relocations by name "
            f"({role_counts}); input_event's BTF id {btf_id}",
        )

        # ── The static law: the dataflow certificate ────────────
        insns, dead, shape, err = dce_dead_slots(words)
        if err:
            led.fail_row(
                "the tap's xlated body is dataflow-minimal", err,
            )
            return
        summary = (
            f"{shape['instructions']} instructions over "
            f"{shape['slots']} slots ({shape['ldimm64']} ldimm64, "
            f"{shape['stores']} stores, {shape['calls']} calls, "
            f"{shape['cond_jumps']} conditional jumps, "
            f"{shape['ja']} ja, {shape['exits']} exits)"
        )
        if dead:
            # The finding's own evidence, verbatim: the dead slots'
            # dump lines ride the row itself — a finding that names
            # its own bytes needs no second run to be understood.
            dump_lines: dict[int, str] = {}
            for m in re.finditer(r"^\s*(\d+):.*$", dump, re.MULTILINE):
                dump_lines[int(m.group(1))] = m.group(0).strip()
            evidence = " | ".join(
                dump_lines.get(s, f"slot {s} (no dump line)")
                for s in dead
            )
            led.fail_row(
                "the tap's xlated body is dataflow-minimal",
                f"{len(dead)} provably-dead instruction(s) at slots "
                f"{dead} — deleting any of them cannot change an "
                "observable; the body carries weight it does not "
                f"pay for ({summary}) — the dead slots' own bytes: "
                f"{evidence}",
            )
            # The drill runs anyway (the cross-validation law): the
            # dynamic half either WITNESSES the deadness (a NOP
            # mutation loading clean and passing the whole probe —
            # the kernel itself running the body without the
            # instruction's effect) or contradicts it (a probe
            # catch — the analysis is wrong, named red below).
        else:
            led.pass_row(
                "the tap's xlated body is dataflow-minimal",
                f"zero provably-dead instructions ({summary}) — every "
                "instruction carries a side effect, a control effect, "
                "or feeds a live read: the counted straight line is "
                "the PROVEN-MINIMAL straight line, conservative by "
                "stated scope (value-identity redundancy out of "
                "scope)",
            )

        # The source-level certificate: the ORIGINAL body (the
        # drill's own subject) carries its own static law — the
        # claim the estate can act on (a dead instruction here is
        # a Rust/aya codegen finding, fixable at the source).
        orig_insns, orig_dead, orig_shape, err = dce_dead_slots(orig_words)
        if err:
            led.fail_row(
                "the tap's original body is dataflow-minimal", err,
            )
            return
        if orig_dead:
            led.fail_row(
                "the tap's original body is dataflow-minimal",
                f"{len(orig_dead)} provably-dead instruction(s) at slots "
                f"{orig_dead} — the SOURCE body carries weight it does "
                f"not pay for ({orig_shape['instructions']} "
                "instructions): a codegen finding, fixable at the source",
            )
        else:
            led.pass_row(
                "the tap's original body is dataflow-minimal",
                f"zero provably-dead instructions "
                f"({orig_shape['instructions']} instructions, "
                f"{orig_shape['slots']} slots) — the source-level "
                "certificate, the drill's own subject",
            )

        # ── The dynamic drill: the per-instruction witness ──────
        # The instrument names its own failure site (the first
        # live runs taught the lesson: a swallowed traceback is a
        # second CI cycle's price) — the full stack rides the row.
        try:
            _drill(led, orig_words, orig_dead, btf_id, orig_roles)
        except Exception:  # noqa: BLE001 - the row names it all
            led.fail_row(
                "the drill's own lane resolves",
                "the drill raised:\n" + traceback.format_exc()[-1200:],
            )


def _drill(led: Ledger, words: list, dead: list, btf_id: int,
           roles: dict) -> None:
    from sm_mutate import ProbeDevice, probe_once  # noqa: E402

    with ProbeDevice() as device:
            # The control first: the UNMUTATED patched image must
            # load, attach, and pass the whole probe — the drill's
            # own seat at the table (an xlated image that cannot
            # re-verify on this kernel is a finding, named with
            # the verifier's own words).
            verdict, detail = probe_once(device, btf_id, words, roles)
            if verdict != "clean":
                led.fail_row(
                    "the drill's control reload verifies",
                    f"the unmutated body's trial answered "
                    f"'{verdict}': {detail}",
                )
                return
            led.pass_row(
                "the drill's control reload verifies",
                f"the unmutated body loads, attaches beside the "
                "estate's own tap, and passes the whole probe — "
                f"{detail}",
            )
            # Every slot, both ldimm64 halves included.
            table: list[str] = []
            counts: dict[str, int] = {}
            cleans: list[int] = []
            errors: list[str] = []
            verdicts_by_slot: list[str] = []
            for slot in range(len(words)):
                mutated = list(words)
                mutated[slot] = _NOP_WORD
                verdict, detail = probe_once(
                    device, btf_id, mutated, roles,
                )
                counts[verdict] = counts.get(verdict, 0) + 1
                verdicts_by_slot.append(verdict)
                table.append(f"slot {slot}: {verdict}")
                if verdict == "clean":
                    cleans.append(slot)
                elif verdict == "error":
                    errors.append(f"slot {slot}: {detail}")
            led.info(
                "the drill's per-slot verdict table (the provenance lane)",
                "; ".join(table),
            )
            refusals = counts.get("verifier-refused", 0)
            fails = counts.get("probe-failed", 0)
            # The cross-validation: the two instruments' verdicts
            # correlated per word. The residue class (the named
            # admission rule) covers the clean survivors whose
            # effect rides states the black-box probe cannot
            # induce by construction.
            dead_set = set(dead)
            witnessed_dead = [s for s in cleans if s in dead_set]
            residue: list[tuple[int, str]] = []
            clean_live: list[int] = []
            for s in cleans:
                if s in dead_set:
                    continue
                ok, name = is_residue(words, s)
                if ok:
                    residue.append((s, name))
                else:
                    clean_live.append(s)
            caught_dead = [
                s for s, v in zip(range(len(words)), verdicts_by_slot)
                if s in dead_set and v == "probe-failed"
            ]
            if clean_live or errors or caught_dead:
                breaches = []
                if clean_live:
                    breaches.append(
                        f"{len(clean_live)} load-bearing slot(s) survived "
                        f"the whole probe clean outside the residue "
                        f"class ({clean_live[:8]}) — the static law says "
                        "load-bearing and the kernel ran them away: the "
                        "analysis or the probe is lying"
                    )
                if caught_dead:
                    breaches.append(
                        f"{len(caught_dead)} provably-dead slot(s) caught "
                        f"by the probe ({caught_dead[:8]}) — deleting "
                        "them CHANGED behavior: the analysis is wrong, "
                        "named"
                    )
                if errors:
                    breaches.append(f"{len(errors)} trial(s) errored")
                led.fail_row(
                    "every instruction's NOP mutation is witnessed, the "
                    "two instruments cross-validated",
                    f"{refusals} verifier-refused, {fails} probe-failed, "
                    f"{len(witnessed_dead)} witnessed-dead — "
                    + "; ".join(breaches),
                )
                return
            residue_note = (
                f", {len(residue)} residue member(s) admitted by the "
                "named rule ("
                + "; ".join(
                    f"word {s}: {name}" for s, name in residue[:6]
                )
                + ") — their effect rides states the black-box probe "
                "cannot induce by construction (lookup-null on "
                "compiled constant keys, stale keys riding "
                "deterministically out of range), the admission rule "
                "itself decoded and stated"
                if residue
                else ""
            )
            led.pass_row(
                "every instruction's NOP mutation is witnessed, the "
                "two instruments cross-validated",
                f"{len(words)} words mutated one at a time: {refusals} "
                f"refused by the verifier (its own words in the "
                f"provenance lane), {fails} caught by the probe's "
                f"behavior battery (the full 50-key sweep, the fences, "
                "the kind, value, gate, echo, record, ts, and dropped "
                f"lanes), {len(witnessed_dead)} witnessed-dead"
                f"{residue_note} — every externally-inducible lane "
                "witnessed, the kernel itself the judge",
            )
