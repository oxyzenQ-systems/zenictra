# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The tap metrics battery (night-independent-3).

The tap measured as an instrument, not a story: the full observation
domain typed once (all 26 letters through the kernel filter), the
tap-to-player latency measured per key with percentiles, and the
per-letter delivery asserted loss-free. The proof battery proves the
letters arrive (10 keys); this battery measures the whole domain and
its latency distribution (26 keys, p50/p95/max against the 200 ms
bound the proof lane publishes).

Since night-frontier-Z1 the battery also carries the per-event kernel
budget, the construction half of the tap's own cost: the kernel's
BPF run-time accounting (bpf_stats_enabled, armed for the typing
window and restored after it — the leave-no-residue law) beside the
xlated instruction count of the loaded program, read with the stock
bpftool (named, never wrapped — the elegance-3 discipline). The
count is the construction: a straight-line body with no loops, so
the per-event work is bounded by a body that cannot walk; the
measured average rides under the counted ceiling with the margin
labeled conservative — an engineering margin, stated as one.

Since night-frontier-Z2 the battery also carries the
verifier-contract row, the LTS-drift instrument (the vault's E):
the kernel's own admission cost for the loaded program — the
verifier's processed-instruction count, read from the pinned
program's own fdinfo (verified_insns, the field commit aba64c7da983
landed in v5.16 — every floor-leg kernel carries it; the battery
holds the pin's fd itself through bpf(BPF_OBJ_GET), the kernel's
own syscall ABI — a pinned program cannot be open(2)ed, and no
stock tool prints the field yet) — pinned per push per kernel leg,
cross-checked against the bpftool row's own program id and xlated
count. An LTS bump that silently changes the admission cost is
named here before a user meets it; the published number is the
drift signal, the labeled band is the fail line.

Since night-frontier-Z10 row D the counted straight line is
machine-checked as a SHAPE, not a count: the verifier admits
bounded loops since v5.3, so "a body that cannot walk" is a
property of this body — proven structurally from the dump the
budget row already holds (every explicit control edge
in-bounds and forward, no fall-through past an exit or an
unconditional jump, nothing orphaned, an exit present), red
the push a structure change lands. The counted ceiling keeps
its own arithmetic; this row gives the count its teeth.
"""

from __future__ import annotations

import ctypes
import glob
import json
import os
import re
import subprocess
import sys
import time

sys.dont_write_bytecode = True

_PROOF_DIR = os.path.join(
    os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))),
    "scripts", "proof",
)
if _PROOF_DIR not in sys.path:
    sys.path.insert(0, _PROOF_DIR)

from pr_inject import UinputKeyboard, _letter_codes, letter_for_code  # noqa: E402
from pr_window import _PlayerReader  # noqa: E402
from sm_env import run  # noqa: E402
from sm_report import Ledger, Step  # noqa: E402

LATENCY_BOUND_MS = 200.0

# The budget clock's seat (night-frontier-Z1): the kernel's own BPF
# run-time accounting, armed for the typing window and restored
# after — never left on, the leave-no-residue law.
_BPF_STATS = "/proc/sys/kernel/bpf_stats_enabled"

# The loaded tap program's name, as the kernel's BPF_NAME_LEN window
# truncates it ("fentry_input_event" -> "fentry_input_ev"): the
# prefix is the honest matcher, truncation-agnostic.
_FENTRY_PREFIX = "fentry_input"

# BPF_PROG_TYPE_TRACING (26) — the fentry family's own type; the
# fdinfo row pins it so a wrong-type program can never pass
# silently.
_PROG_TYPE_TRACING = 26

# The verifier-contract row's labeled engineering band
# (night-frontier-Z2): the admission cost must stay under 1000
# processed instructions for a straight-line body whose xlated
# image is ~62 — a labeled band, stated as one, never a law: an LTS
# bump that inflates the admission cost past it is caught here
# before a user meets it, and the published number below the band is
# the drift signal between pushes.
_VERIFIER_BAND = 1000

# The program pin the verifier row opens (the estate's pin plane:
# the loader pins the tap under /sys/fs/bpf/zenictra/ at attach
# time — the live session's own program, the one bpftool names).
_PROG_PIN = "/sys/fs/bpf/zenictra/tap"

# The pinned program's fd through the kernel's own syscall ABI:
# bpf(BPF_OBJ_GET, {pathname}). A pinned program cannot be open(2)ed
# (the pin's fops answer -EIO — kernel/bpf/inode.c's bpffs_obj_fops),
# and no stock tool prints verified_insns yet (the bpftool-side patch
# was still under review upstream when this row landed), so the
# battery holds the pin's fd ITSELF for the read — one documented
# syscall on the kernel's own surface, the same ABI bpftool rides
# internally, never a wrapper around anything.
# __NR_bpf per arch: x86_64 321, aarch64 (asm-generic) 280.
_BPF_NR = {"x86_64": 321, "aarch64": 280}
_BPF_OBJ_GET = 7

# The straight-line structure's own parse (night-frontier-Z10
# row D): the xlated dump's numbered instruction lines (index,
# opcode, text) and the explicit control edges the kernel's
# own disassembler prints (kernel/bpf/disasm.c's "goto pc%+d"
# over the RAW off field, which the eBPF ISA counts from the
# FOLLOWING instruction: a taken branch lands at
# slot + 1 + off, the verifier's own arithmetic). The slot
# model, learned from the live runs and kept: bpftool's plain
# dumper (xlated_dumper.c) prints each instruction at its SLOT
# index and SKIPS the second slot of every ldimm64 (opcode 18,
# the 16-byte pair) — so the printed numbering is dense over
# instructions with a one-slot gap after each pair, and the
# CFG walk must reconstruct the slot space (fall-through
# spans the pair, jump targets address slots). The two
# opcodes that terminate a fall-through: exit (95) and ja
# (05, the unconditional goto) — the shape's reachability
# model is exact over them, not an approximation.
_EXIT_OPCODE = "95"
_JA_OPCODE = "05"
_LDIMM64_OPCODE = "18"
_INSN_RE = re.compile(
    r"^\s*(\d+):\s+\(([0-9a-f]+)\)\s*(.*?)\s*$", re.MULTILINE
)
_PC_RE = re.compile(r"pc([+-]\d+)")

_LIBC = ctypes.CDLL(None, use_errno=True)
_LIBC.syscall.restype = ctypes.c_long


class _BpfPathAttr(ctypes.Structure):
    """union bpf_attr's pathname member (a u64 pointer at offset 0 —
    the only field BPF_OBJ_GET reads)."""

    _fields_ = [("pathname", ctypes.c_uint64)]


def _bpf_obj_get(pin: str) -> tuple[int, str]:
    """The pinned object's own fd: (fd, "") or (-1, the named
    reason). One bpf(2) syscall, no wrapper — the kernel's ABI."""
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


def _resolve_bpftool() -> str | None:
    """The stock instrument, named not wrapped — but PROBED, never
    trusted: the linux-tools dispatcher keys on `uname -r` and
    refuses on mainline kernel builds (the KVM guest's 6.6.162
    measured exactly that: "bpftool not found for kernel 6.6.162"),
    so a candidate must actually run before it serves. The PATH
    binary probes first, the versioned binary second — any version
    speaks the same netlink ABI to any kernel."""
    candidates = ["bpftool"]
    candidates += sorted(glob.glob("/usr/lib/linux-tools/*/bpftool"))
    for cand in candidates:
        rc, out = run([cand, "--version"], timeout=10)
        if rc == 0 and out.strip():
            return cand
    return None


def _verifier_rows(led: Ledger, prog_id: int | None,
                    xlated_count: int | None) -> None:
    """The verifier-contract row (night-frontier-Z2, the vault's E):
    the kernel's own admission cost for the loaded program, read
    from the pinned program's own fdinfo — verified_insns is the
    count of instructions the verifier PROCESSED (env->insn_processed,
    commit aba64c7da983, v5.16 — every floor-leg kernel carries it).
    The fd comes from bpf(BPF_OBJ_GET) on the estate's own pin: a
    pinned program cannot be open(2)ed (the pin's fops answer
    -EIO), and no stock tool prints the field yet, so the battery
    holds the pin's fd itself — one documented syscall on the
    kernel's own ABI, read from the kernel's own fdinfo, closed
    after (the leave-no-residue law). The row pins, per push per
    kernel leg: exactly one tracing-family program, its id
    cross-checked against the bpftool row's own program, the
    admission cost nonzero and at least the whole final image (the
    verifier never admits an image it never walked), and inside the
    labeled engineering band. The published number is the LTS-drift
    signal; the band is the fail line."""
    fd, why = _bpf_obj_get(_PROG_PIN)
    if fd < 0:
        led.fail_row(
            "the verifier's admission cost reads",
            f"{why} — the pin's own fd never opened (the live "
            "session's pin plane is the row's whole subject)",
        )
        return
    try:
        try:
            with open(f"/proc/self/fdinfo/{fd}", encoding="utf-8") as fh:
                text = fh.read()
        except OSError as exc:
            led.fail_row(
                "the verifier's admission cost reads",
                f"/proc/self/fdinfo/{fd} does not read: {exc}",
            )
            return
        facts: dict[str, str] = {}
        for line in text.splitlines():
            key, sep, value = line.partition(":")
            if sep:
                facts[key.strip()] = value.strip()
    finally:
        # The leave-no-residue law: the battery's own fd closes the
        # moment the read is done — nothing leaks past the row.
        try:
            os.close(fd)
        except OSError:
            pass
    if "prog_type" not in facts:
        led.fail_row(
            "the verifier's admission cost reads",
            f"the pin's fdinfo carries no prog_type (keys: "
            f"{sorted(facts)}) — the pin is not holding a program, or "
            "an unexpected fdinfo shape",
        )
        return
    try:
        fd_prog_type = int(facts["prog_type"])
        verified = int(facts["verified_insns"])
    except (KeyError, ValueError) as exc:
        led.fail_row(
            "the verifier's admission cost reads",
            f"the prog fd's fdinfo does not carry the fields ({exc}) — "
            "a kernel older than the v5.16 field, or an unexpected "
            "fdinfo shape",
        )
        return
    release = ""
    try:
        with open("/proc/sys/kernel/osrelease", encoding="utf-8") as fh:
            release = fh.read().strip()
    except OSError:
        pass
    # The cross-checks, each named: the type, the program identity,
    # the walk covering the image, the band.
    breaches: list[str] = []
    if fd_prog_type != _PROG_TYPE_TRACING:
        breaches.append(
            f"prog_type {fd_prog_type} is not the tracing family "
            f"({_PROG_TYPE_TRACING}) — a wrong-type program is loaded"
        )
    if prog_id is not None:
        try:
            if int(facts.get("prog_id", "-1")) != int(prog_id):
                breaches.append(
                    f"fdinfo prog_id {facts.get('prog_id')} is not "
                    f"bpftool's {prog_id} — two programs are being "
                    "measured"
                )
        except ValueError:
            breaches.append("the fdinfo prog_id does not parse")
    if verified <= 0:
        breaches.append("verified_insns is zero — the kernel never filled it")
    if xlated_count is not None and verified < xlated_count:
        breaches.append(
            f"the verifier processed {verified} instructions but the "
            f"final image is {xlated_count} — an image never walked"
        )
    if verified >= _VERIFIER_BAND:
        breaches.append(
            f"{verified} processed instructions rides the labeled "
            f"band ({_VERIFIER_BAND}) — a bump changed the admission "
            "cost fundamentally"
        )
    if breaches:
        led.fail_row(
            "the verifier's admission cost is pinned per kernel leg",
            f"kernel {release or '(unreadable)'}: " + "; ".join(breaches),
        )
        return
    led.pass_row(
        "the verifier's admission cost is pinned per kernel leg",
        f"kernel {release or '(unreadable)'} admitted the tap at "
        f"{verified} verifier-processed instructions"
        + (f" over the {xlated_count}-insn final image" if xlated_count else "")
        + (f", prog id {prog_id}" if prog_id is not None else "")
        + " — the LTS-drift signal, published every push on this leg; "
        f"the fail line is the labeled band of {_VERIFIER_BAND}",
    )


def _cfg_rows(led: Ledger, dump: str, count: int,
              prog_id) -> None:
    """The straight-line structure, machine-checked
    (night-frontier-Z10 row D): Z1 counted the body ("no loops
    to walk, so the per-event work is bounded by a body that
    cannot walk") but a count is not a shape — the verifier
    admits bounded loops since v5.3, so the claim is a property
    of THIS body, and this row proves it structurally from the
    dump the budget row already holds:

      - the slot model, reconstructed: bpftool's plain dumper
        prints each instruction at its SLOT index and skips the
        second slot of every ldimm64 pair, so the printed
        numbering must advance one slot per instruction and two
        across a pair (a gap anywhere else refuses judgment);
      - every explicit control edge (the raw off the kernel's
        own disassembler prints, counted from the jumping
        instruction's own slot) lands in-bounds, on a real
        instruction boundary (never inside an ldimm64 pair),
        and points FORWARD (a back-edge is a cycle the verifier
        must walk, and the counted ceiling stops being a
        bound);
      - the body carries at least one exit (95);
      - nothing is orphaned: reachability walks the explicit
        edges plus the REAL fall-throughs (adjacency breaks at
        exit and at the unconditional ja — eBPF's own
        semantics), so a region no path enters is dead code,
        red.

    A structure change is red the push it lands; the healthy
    note publishes the shape (instruction count, forward-edge
    count, ldimm64 pair count, slot count, exit count) so the
    ledger between pushes is a one-line diff."""
    insns = [
        (int(m.group(1)), m.group(2), m.group(3))
        for m in _INSN_RE.finditer(dump)
    ]
    name = "the tap's xlated body is a machine-checked straight line"
    if len(insns) != count:
        led.fail_row(
            name,
            f"id {prog_id}: the dump parses {len(insns)} "
            f"instructions against the counted {count} — a parse "
            "desync; the row refuses to judge a dump it cannot "
            "read whole",
        )
        return
    breaches: list[str] = []
    # The slot model: each printed line's number IS its slot
    # index; an ldimm64 pair consumes the next slot too, which
    # the dumper never prints.
    entries: list[tuple[int, str, str]] = []
    slot = 0
    ldimm64_pairs = 0
    for idx, op, rest in insns:
        if idx != slot:
            breaches.append(
                f"the printed numbering jumps to {idx} where {slot} "
                "was expected — a slot layout (an ldimm64 gap "
                "misplaced) the row refuses to judge"
            )
        entries.append((slot, op, rest))
        if op == _LDIMM64_OPCODE:
            ldimm64_pairs += 1
            slot += 2
        else:
            slot += 1
    total_slots = slot
    exits = [s for s, op, _rest in entries if op == _EXIT_OPCODE]
    if not exits:
        breaches.append("the body carries no exit instruction")
    edge_count = 0
    adjacency: dict[int, set[int]] = {s: set() for s, _op, _r in entries}
    # The REAL fall-through: consecutive printed instructions
    # (the pair's second slot spanned); adjacency breaks at
    # exit (95) and at the unconditional ja (05).
    for pos, (s, op, _rest) in enumerate(entries):
        if op in (_EXIT_OPCODE, _JA_OPCODE) or pos + 1 >= len(entries):
            pass
        else:
            adjacency[s].add(entries[pos + 1][0])
    landed = {s for s, _op, _r in entries}
    for s, _op, rest in entries:
        for m in _PC_RE.finditer(rest):
            n = int(m.group(1))
            # The eBPF ISA's own semantics (the verifier's own
            # arithmetic): the offset counts from the FOLLOWING
            # instruction — a taken branch lands at
            # slot + 1 + off. The second live run taught the +1
            # (the first fix's from-own-slot reading put the
            # filter's early exits one slot short, inside the
            # map pair's never-printed half).
            target = s + 1 + n
            if not (0 <= target < total_slots):
                breaches.append(
                    f"insn {s} jumps to pc{m.group(1)} = {target}, "
                    f"outside the body (0..{total_slots - 1})"
                )
                continue
            if target not in landed:
                breaches.append(
                    f"insn {s} jumps to pc{m.group(1)} = {target}, "
                    "inside an ldimm64 pair — not an instruction "
                    "boundary"
                )
                continue
            if target <= s:
                breaches.append(
                    f"insn {s} carries a BACK-EDGE to {target} — a "
                    "cycle the verifier must walk; the counted "
                    "ceiling is no longer a bound"
                )
                continue
            edge_count += 1
            adjacency[s].add(target)
    reached = {entries[0][0]} if entries else set()
    frontier = [entries[0][0]] if entries else []
    while frontier:
        node = frontier.pop()
        for nxt in adjacency.get(node, ()):
            if nxt not in reached:
                reached.add(nxt)
                frontier.append(nxt)
    dead = [s for s, _op, _r in entries if s not in reached]
    if dead:
        breaches.append(
            f"a dead region grew: {len(dead)} instruction(s) no "
            f"path enters ({dead[:8]}...)"
        )
    if breaches:
        led.fail_row(name, f"id {prog_id}: " + "; ".join(breaches))
        return
    led.pass_row(
        name,
        f"id {prog_id}: {count} instructions ({ldimm64_pairs} "
        f"ldimm64 pair(s), {total_slots} slots), {edge_count} "
        f"forward edge(s), no back-edge, no dead region, "
        f"{len(exits)} exit(s) — a body that cannot walk, "
        "machine-checked from the dump itself (the verifier "
        "admits bounded loops since v5.3; this body provably "
        "carries none), red the push a structure change lands",
    )


def _budget_rows(led: Ledger, seat_env: list[str]) -> None:
    """The per-event kernel budget (night-frontier-Z1): the xlated
    instruction count (the construction — a straight-line body the
    verifier admits, so the per-event work is bounded by a body that
    cannot walk) beside the kernel's own measured average run time
    on the same window. The ceiling is the count times a labeled
    conservative margin of one microsecond per instruction — an
    engineering margin, stated as one, never sold as a law.
    night-frontier-Z2: the same window now also pins the
    verifier-contract row (the admission cost the loader paid, read
    from the program fd's own fdinfo) — the budget and the admission
    are one story now: what the verifier admitted, and what it costs
    per event."""
    bpftool = _resolve_bpftool()
    if bpftool is None:
        led.fail_row(
            "the tap's per-event budget instrument resolves",
            "no bpftool on PATH or /usr/lib/linux-tools/* — the "
            "instrument, not the tap, is missing",
        )
        return
    rc, out = run([bpftool, "-j", "prog", "show"], timeout=30)
    if rc != 0:
        led.fail_row(
            "the tap's program accounting reads",
            f"bpftool prog show refused: {out[:160]}",
        )
        return
    try:
        progs = json.loads(out)
    except ValueError as exc:
        led.fail_row(
            "the tap's program accounting reads",
            f"bpftool's JSON did not parse: {exc}",
        )
        return
    if isinstance(progs, dict):
        progs = [progs]
    ours = [p for p in progs if str(p.get("name", "")).startswith(_FENTRY_PREFIX)]
    if len(ours) != 1:
        led.fail_row(
            "the tap's program accounting reads",
            f"expected one fentry_input* program, found {len(ours)}: "
            f"{[str(p.get('name')) for p in ours]}",
        )
        return
    prog = ours[0]
    prog_id = prog.get("id")
    run_cnt = prog.get("run_cnt")
    run_time_ns = prog.get("run_time_ns")
    if prog_id is None or run_cnt is None or run_time_ns is None:
        led.fail_row(
            "the tap's program accounting reads",
            "the run_cnt/run_time_ns fields are absent — the stats "
            "clock did not arm or the tool predates them",
        )
        return
    rc, out = run([bpftool, "prog", "dump", "xlated", "id", str(prog_id)], timeout=30)
    if rc != 0:
        led.fail_row(
            "the tap's xlated body dumps",
            f"bpftool prog dump xlated refused: {out[:160]}",
        )
        return
    insns = re.findall(r"^\s*\d+:\s+\(", out, re.MULTILINE)
    if not insns:
        led.fail_row(
            "the tap's xlated body dumps",
            "no instruction lines parsed from the dump",
        )
        return
    count = len(insns)
    avg_ns = run_time_ns / run_cnt if run_cnt else 0.0
    # The labeled conservative margin: one microsecond per instruction
    # (~3000 cycles at runner clocks) — enormous against a JIT'd
    # straight line, and stated as the engineering margin it is.
    ceiling_ns = count * 1000.0
    led.pass_row(
        "the tap's per-event kernel budget is a counted straight line",
        f"{count} xlated instructions (id {prog_id}) — no loops to "
        "walk, so the input path is never blocked by anything but a "
        "bounded body",
    )
    if 0 < avg_ns <= ceiling_ns and run_cnt >= 52:
        led.pass_row(
            "the tap's per-event kernel time rides under its own ceiling",
            f"avg {avg_ns:.0f} ns over {run_cnt} input_event runs; the "
            f"construction ceiling {count} insns x 1000 ns = "
            f"{ceiling_ns:.0f} ns — margin {ceiling_ns / avg_ns:.0f}x "
            "against the labeled conservative margin",
        )
    else:
        led.fail_row(
            "the tap's per-event kernel time rides under its own ceiling",
            f"avg {avg_ns:.0f} ns over {run_cnt} runs against the "
            f"ceiling {ceiling_ns:.0f} ns — the budget row's own bound "
            "breached (the 26-letter window demands at least 52 runs)",
        )
    # The verifier-contract row (night-frontier-Z2): the admission
    # cost the loader paid on THIS kernel, read from the pinned
    # program's own fd — the fdinfo and the bpftool rows name the
    # same program by its id.
    _verifier_rows(led, prog_id, count)
    # The straight-line structure, machine-checked
    # (night-frontier-Z10 row D): the count above becomes a shape
    # — every edge forward, nothing orphaned, an exit present —
    # from the same dump text, red the push a structure change
    # lands.
    _cfg_rows(led, out, count, prog_id)


def _pin_facts() -> str:
    """The pin plane's ownership facts at the moment of a failed spawn:
    the modes, the owners, and the bpffs mount line - the read/write
    polarity the control map needs, named as bytes. The sudo warning
    lines are stripped (the guest's hostname noise drowns the verdict
    otherwise) and the ls verdict rides UNTRUNCATED: the difference
    between ENOENT and EACCES on the pin directory IS the diagnosis."""
    rc, out = run(
        ["sudo", "-n", "stat", "-c", "%A %U:%G %n",
         "/sys/fs/bpf", "/sys/fs/bpf/zenictra",
         "/sys/fs/bpf/zenictra/control", "/sys/fs/bpf/zenictra/events"],
        timeout=15,
    )
    lines = [
        line for line in out.splitlines()
        if line and "unable to resolve host" not in line
    ]
    mount = ""
    mounts = 0
    try:
        for line in open("/proc/mounts", encoding="utf-8"):
            if "/sys/fs/bpf" in line:
                mount = line.strip()
                mounts += 1
    except OSError:
        pass
    return (f"pinstat [{'; '.join(lines) or '(empty)'}] "
            f"mount [{mount}] bpf-mounts [{mounts}]")



def battery(led: Ledger, binary: str, seat_env: list[str],
            injector: UinputKeyboard) -> None:
    with Step(led, "the tap metrics ride the live seat"):
        # The budget clock's prior value (night-frontier-Z1): armed
        # after the gate-on wait, restored in the finally below —
        # the leave-no-residue law holds for sysctls too.
        stats_prior: str | None = None
        player = subprocess.Popen(seat_env + [binary, "on", "-v"],
                                  stdout=subprocess.PIPE,
                                  stderr=subprocess.STDOUT)
        try:
            assert player.stdout is not None
            reader = _PlayerReader(player.stdout.fileno())
            if not reader.gate_on_seen.wait(10):
                led.fail_row(
                    "the player spawns for the metrics window",
                    f"the gate-on banner never arrived within 10 s; "
                    f"the player's own words: {reader.text[-1][-160:] if reader.text else '(none)'}; "
                    f"{_pin_facts()}",
                )
                return
            time.sleep(0.5)

            # Arm the kernel's own BPF run-time accounting for the
            # typing window (night-frontier-Z1). The budget rows below
            # read it; the finally restores the prior value.
            try:
                with open(_BPF_STATS, encoding="utf-8") as fh:
                    stats_prior = fh.read().strip()
                with open(_BPF_STATS, "w", encoding="utf-8") as fh:
                    fh.write("1")
            except OSError as exc:
                stats_prior = None
                led.fail_row(
                    "the tap's budget clock arms",
                    f"{_BPF_STATS}: {exc} — the kernel's own accounting, "
                    "not the tap, is missing",
                )

            latencies: list[float] = []
            for code in _letter_codes():
                ch = letter_for_code(code)
                if ch is None:
                    led.fail_row("the injection table covers the whole domain",
                                 f"keycode {code} has no letter")
                    return
                t0 = time.monotonic()
                injector.press(code)
                seen = reader.await_letter(ch, since=t0, timeout=2.0)
                if seen is None:
                    led.fail_row("the tap delivers every observed letter",
                                 f"{ch} never reached the player")
                    return
                latencies.append((seen - t0) * 1000.0)

            latencies.sort()
            p50 = latencies[len(latencies) // 2]
            p95 = latencies[max(0, int(len(latencies) * 0.95) - 1)]
            worst = latencies[-1]
            delivered = len(latencies)
            # The delivery measure is the AWAIT COUNT, not the queue
            # depth: await_letter CONSUMES each row it answers (the
            # reader's own contract), so a queue depth of 0 after 26
            # successful awaits is 26 deliveries, not zero (the live
            # finding the first fleet run named).
            if delivered >= 26:
                led.pass_row(
                    "the tap delivers every observed letter",
                    f"26/26 letters typed, {delivered} awaited by the player",
                )
            else:
                led.fail_row(
                    "the tap delivers every observed letter",
                    f"26 typed, only {delivered} awaited",
                )
                return

            if worst < LATENCY_BOUND_MS:
                led.pass_row(
                    "the tap-to-player path is fast across the whole domain",
                    f"p50 {p50:.1f} ms, p95 {p95:.1f} ms, max {worst:.1f} ms "
                    f"(bound {LATENCY_BOUND_MS:.0f} ms)",
                )
            else:
                led.fail_row(
                    "the tap-to-player path is fast across the whole domain",
                    f"max {worst:.1f} ms breaches the {LATENCY_BOUND_MS:.0f} ms bound",
                )

            # The per-event kernel budget (night-frontier-Z1) and the
            # verifier-contract row (night-frontier-Z2): the count,
            # the clock, and the admission cost, read while the
            # accounting is still armed and the pins still live.
            if stats_prior is not None:
                _budget_rows(led, seat_env)
        finally:
            # The budget clock's restore rides FIRST (the
            # leave-no-residue law): whatever the typing window did,
            # the kernel's accounting returns to the value it held.
            if stats_prior is not None:
                try:
                    with open(_BPF_STATS, "w", encoding="utf-8") as fh:
                        fh.write(stats_prior)
                except OSError as exc:
                    led.fail_row(
                        "the tap's budget clock restores",
                        f"{_BPF_STATS}: {exc} — the sysctl residue stands, "
                        "named, not hidden",
                    )
            # off rides the seat as the session user; the player exits
            # through its own banner and the pipe drains with it.
            subprocess.run(seat_env + [binary, "off"], capture_output=True,
                           timeout=30)
            try:
                player.wait(timeout=10)
            except subprocess.TimeoutExpired:
                player.kill()
