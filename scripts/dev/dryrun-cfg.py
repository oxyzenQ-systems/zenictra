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
parse desync is a gimmick, and these controls prove it can,
before it ever rides a seat. The fixtures mirror the xlated
dump's real shape (the numbered `(opcode)` lines the budget
row already counts); the judge never sees a kernel.

  - the healthy shape: a conditional forward-jump lane past a
    call, a final exit, everything reachable — green, and the
    pass note publishes the shape (count, forward edges,
    exits).
  - the back-edge: a planted `goto pc-2` is caught RED (the
    cycle the verifier must walk — the counted ceiling's own
    death).
  - the out-of-bounds jump: a planted `goto pc+9` past the
    body is caught RED.
  - the dead region: a body whose first instruction is an exit
    orphans everything after it (no fall-through past an exit,
    eBPF's own semantics) — caught RED.
  - the no-exit body: caught RED.
  - the parse desync: a dump whose parsed instruction count
    disagrees with the counted length refuses judgment, RED.
  - the dense-numbering refusal: a gap in the dump's own
    numbering, RED.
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
# forward-jump lane (the filter's letters-only skip), a helper
# call, and a final exit.
HEALTHY = """int fentry_input_ev(struct pt_regs * ctx):
   0: (b7) r0 = 0
   1: (61) r2 = *(u32 *)(r1 +0)
   2: (55) if r2 != 0x1 goto pc+4
   3: (bf) r1 = r10
   4: (85) call bpf_ringbuf_reserve#131
   5: (b7) r0 = 2
   6: (bf) r0 = r2
   7: (95) exit
"""

# The back-edge: insn 3 jumps backwards (pc-2 -> target 1) — a
# cycle the verifier must walk.
BACK_EDGE = """   0: (b7) r0 = 0
   1: (61) r2 = *(u32 *)(r1 +0)
   2: (bf) r1 = r10
   3: (05) goto pc-2
   4: (95) exit
"""

# The out-of-bounds jump: pc+9 from insn 2 lands past the body.
OOB = """   0: (b7) r0 = 0
   1: (61) r2 = *(u32 *)(r1 +0)
   2: (15) if r2 == 0x61 goto pc+9
   3: (b7) r0 = 0
   4: (95) exit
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

# A gap in the dump's own numbering (1 then 3): not dense.
GAP = """   0: (b7) r0 = 0
   1: (61) r2 = *(u32 *)(r1 +0)
   3: (95) exit
"""


def healthy_dry_run() -> None:
    led = judge("healthy", HEALTHY, 8)
    check(
        "the healthy shape passes and publishes its shape",
        led.failures == 0 and led.rows and led.rows[0][0] == "PASS"
        and "8 instructions" in led.rows[0][2]
        and "1 forward edge" in led.rows[0][2]
        and "1 exit" in led.rows[0][2],
        f"failures={led.failures}, note={led.rows[0][2][:120]!r}",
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
    led = judge("gap", GAP, 3)
    check(
        "a gap in the dump's numbering is caught RED",
        led.failures == 1 and "not dense" in led.rows[0][2],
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
        and insns[2] == (2, "55", "if r2 != 0x1 goto pc+4")
        and insns[7] == (7, "95", "exit"),
        f"first={insns[0]}, jump={insns[2]}",
    )
    check(
        "the parse ignores the dump's header line",
        len(insns) == 8,
        f"parsed={len(insns)}",
    )
    edges = [m.group(1) for m in sm_tap._PC_RE.finditer(
        "if r2 != 0x1 goto pc+4"
    )]
    check(
        "the edge regex reads the relative offset",
        edges == ["+4"],
        f"edges={edges}",
    )
    check(
        "the header's own count regex and the CFG parse agree",
        len(__import__("re").findall(
            r"^\s*\d+:\s+\(", HEALTHY, __import__("re").MULTILINE
        )) == len(insns),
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
