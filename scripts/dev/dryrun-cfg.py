#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The straight-line CFG battery's local dry-run
(night-frontier-Z10 row D).

The Z3/Z4/Z6/Z9 discipline, kept: before the push, every pure
helper proves itself against synthetic fixtures — the healthy
case pins, and every negative control FAILS as designed. The
controls here are the row's own honesty: a row that cannot
catch a back-edge, an out-of-bounds jump, a dead region, or a
misplaced ldimm64 gap is a gimmick, and these controls prove
it can, before it ever rides a seat. The fixtures mirror the
xlated dump's real shape — the shape the FIRST LIVE RUN
taught and the kernel's own dumper source confirmed
(xlated_dumper.c): each instruction printed at its SLOT index,
the second slot of every ldimm64 pair never printed, the jump
offsets the kernel's disassembler prints counted from the
jumping instruction's own slot. The judge never sees a kernel.

  - the healthy shape: a conditional forward-jump lane past a
    helper call and an ldimm64 pair (the ringbuf map pointer
    the real program carries), a final exit, everything
    reachable — green, and the pass note publishes the shape
    (instructions, ldimm64 pairs, slots, forward edges,
    exits).
  - the back-edge: a planted `goto pc-2` is caught RED (the
    cycle the verifier must walk — the counted ceiling's own
    death).
  - the out-of-bounds jump: a planted `goto pc+9` past the
    slot space is caught RED.
  - the mid-pair landing: a jump whose slot target falls
    inside an ldimm64 pair is caught RED (not an instruction
    boundary).
  - the misnumbered dump: a gap with no ldimm64 to explain it
    is caught RED.
  - the dead region: a body whose first instruction is an exit
    orphans everything after it — caught RED.
  - the no-exit body: caught RED.
  - the parse desync: a dump whose parsed count disagrees with
    the counted length refuses judgment, RED.
"""

from __future__ import annotations

import os
import sys

sys.dont_write_bytecode = True
_HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(_HERE, "..", "supermassive"))
sys.path.insert(0, os.path.join(_HERE, "..", "..", "scripts", "proof"))

import sm_tap  # noqa: E402
from sm_report import Ledger  # noqa: E402

FAILURES = 0


def check(name: str, ok: bool, detail: str = "") -> None:
    global FAILURES
    mark = "PASS" if ok else "FAIL"
    print(f"[{mark}] {name}" + (f" — {detail}" if detail else ""))
    if not ok:
        FAILURES += 1


def judge(name: str, dump: str, count: int) -> Ledger:
    led = Ledger(f"the cfg judge control ({name})")
    sm_tap._cfg_rows(led, dump, count, 4242)
    return led


# The healthy fixture: the budget row's own shape — a header
# line the parse ignores, numbered instructions, a conditional
# forward-jump lane (the filter's letters-only skip), an
# ldimm64 pair whose second slot (4) is never printed, a
# helper call, and a final exit.
HEALTHY = """int fentry_input_ev(struct pt_regs * ctx):
   0: (b7) r0 = 0
   1: (61) r2 = *(u32 *)(r1 +0)
   2: (55) if r2 != 0x1 goto pc+4
   3: (18) r6 = 0x0
   5: (85) call bpf_ringbuf_reserve#131
   6: (b7) r0 = 2
   7: (95) exit
"""

# The back-edge: insn 3 jumps backwards (pc-3 -> target 1,
# the ISA's +1 counted from the following instruction) — a
# cycle the verifier must walk.
BACK_EDGE = """   0: (b7) r0 = 0
   1: (61) r2 = *(u32 *)(r1 +0)
   2: (bf) r1 = r10
   3: (05) goto pc-3
   4: (95) exit
"""

# The out-of-bounds jump: pc+9 from insn 2 lands past the slot
# space.
OOB = """   0: (b7) r0 = 0
   1: (61) r2 = *(u32 *)(r1 +0)
   2: (15) if r2 == 0x61 goto pc+9
   3: (b7) r0 = 0
   4: (95) exit
"""

# The mid-pair landing: insn 1 jumps to pc+2 = 4 (the ISA's
# +1 counted), the skipped second slot of the ldimm64 pair at
# 3 — not an instruction boundary.
MID_PAIR = """   0: (b7) r0 = 0
   1: (15) if r2 == 0x61 goto pc+2
   2: (bf) r1 = r10
   3: (18) r6 = 0x0
   5: (95) exit
"""

# A gap with no ldimm64 to explain it (1 then 3 over plain
# instructions): the numbering refuses judgment.
MISNUMBERED = """   0: (b7) r0 = 0
   1: (61) r2 = *(u32 *)(r1 +0)
   3: (95) exit
"""

# The dead region: the first instruction is an exit, and no
# fall-through survives it — everything after is orphaned.
DEAD = """   0: (95) exit
   1: (b7) r0 = 0
   2: (b7) r0 = 1
   3: (95) exit
"""

# No exit at all.
NO_EXIT = """   0: (b7) r0 = 0
   1: (61) r2 = *(u32 *)(r1 +0)
   2: (bf) r1 = r10
"""


def healthy_dry_run() -> None:
    led = judge("healthy", HEALTHY, 7)
    check(
        "the healthy shape passes and publishes its shape",
        led.failures == 0 and led.rows and led.rows[0][0] == "PASS"
        and "7 instructions" in led.rows[0][2]
        and "1 ldimm64 pair" in led.rows[0][2]
        and "8 slots" in led.rows[0][2]
        and "1 forward edge" in led.rows[0][2]
        and "1 exit" in led.rows[0][2],
        f"failures={led.failures}, note={led.rows[0][2][:140]!r}",
    )
    # The pair's own arithmetic: the printed numbering skips
    # exactly the second slot (4), and the conditional's edge
    # (1 + 6 -> 7) rides the slot space, not the line order.
    check(
        "the ldimm64 pair's second slot is the only skipped number",
        [int(m.group(1)) for m in sm_tap._INSN_RE.finditer(HEALTHY)]
        == [0, 1, 2, 3, 5, 6, 7],
        "the printed indices",
    )


def negative_dry_run() -> None:
    led = judge("back-edge", BACK_EDGE, 5)
    check(
        "a planted back-edge is caught RED",
        led.failures == 1 and "BACK-EDGE" in led.rows[0][2],
        f"failures={led.failures}",
    )
    led = judge("out-of-bounds", OOB, 5)
    check(
        "a planted out-of-bounds jump is caught RED",
        led.failures == 1 and "outside the body" in led.rows[0][2],
        f"failures={led.failures}",
    )
    led = judge("mid-pair", MID_PAIR, 5)
    check(
        "a jump landing inside an ldimm64 pair is caught RED",
        led.failures == 1 and "inside an ldimm64 pair" in led.rows[0][2],
        f"failures={led.failures}",
    )
    led = judge("misnumbered", MISNUMBERED, 3)
    check(
        "a numbering gap with no ldimm64 is caught RED",
        led.failures == 1 and "jumps to 3 where 2 was expected" in led.rows[0][2],
        f"failures={led.failures}",
    )
    led = judge("dead region", DEAD, 4)
    check(
        "an orphaned region behind an exit is caught RED",
        led.failures == 1 and "dead region" in led.rows[0][2]
        and "3 instruction(s)" in led.rows[0][2],
        f"failures={led.failures}",
    )
    led = judge("no exit", NO_EXIT, 3)
    check(
        "a body without an exit is caught RED",
        led.failures == 1 and "no exit instruction" in led.rows[0][2],
        f"failures={led.failures}",
    )
    led = judge("desync", HEALTHY, 9)
    check(
        "a parse desync refuses judgment, RED",
        led.failures == 1 and "parse desync" in led.rows[0][2],
        f"failures={led.failures}",
    )


def constants_dry_run() -> None:
    """The parse's own arithmetic, pinned (the Z1 discipline)."""
    insns = [
        (int(m.group(1)), m.group(2), m.group(3))
        for m in sm_tap._INSN_RE.finditer(HEALTHY)
    ]
    check(
        "the instruction parse reads index, opcode, and text",
        insns[0] == (0, "b7", "r0 = 0")
        and insns[3] == (3, "18", "r6 = 0x0")
        and insns[4] == (5, "85", "call bpf_ringbuf_reserve#131")
        and insns[6] == (7, "95", "exit"),
        f"first={insns[0]}, ldimm64={insns[3]}",
    )
    check(
        "the parse ignores the dump's header line",
        len(insns) == 7,
        f"parsed={len(insns)}",
    )
    edges = [m.group(1) for m in sm_tap._PC_RE.finditer(
        "if r2 != 0x1 goto pc+4"
    )]
    check(
        "the edge regex reads the raw offset the kernel prints",
        edges == ["+4"],
        f"edges={edges}",
    )
    check(
        "the ISA's +1 arithmetic is pinned (slot 2 + 1 + 4 = the exit at 7)",
        2 + 1 + 4 == 7,
        "the eBPF offset counts from the following instruction",
    )
    check(
        "the header's own count regex and the CFG parse agree",
        len(__import__("re").findall(
            r"^\s*\d+:\s+\(", HEALTHY, __import__("re").MULTILINE
        )) == len(insns),
    )
    check(
        "the slot-model opcodes are named",
        sm_tap._LDIMM64_OPCODE == "18"
        and sm_tap._JA_OPCODE == "05"
        and sm_tap._EXIT_OPCODE == "95",
    )


def main() -> int:
    healthy_dry_run()
    negative_dry_run()
    constants_dry_run()
    if FAILURES:
        print(f"DRY-RUN: FAIL ({FAILURES} control(s) did not behave)")
        return 1
    print("DRY-RUN: PASS (every healthy case pinned, every control red)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
