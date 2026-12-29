# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The trampoline battery's dry-run (night-frontier-Z17, move 3).

Every control FAILS as designed. The controls here pin the pure half
of sm_trampoline.py without a seat:

  - the NULL program's words against the kernel's own instruction
    encoding (the uapi's bit layout, computed);
  - the walk's state sequence over a scripted seat (the NULL loaded at
    phases 1 and 4, released between and after — the leave-nothing
    law), its level contrast from the scripted medians, and a red
    round releasing the held program;
  - the identity's arithmetic (tax - body - dispatch, the body a
    float);
  - the residual judge's whole table: the calibration-open day, a
    pinned line in band, the drift red, a line the table does not
    carry beside pinned ones;
  - the dispatch's sanity ceiling;
  - the rows through the REAL battery_rows over scripted inputs (the
    tap's accounting read first, the walk stubbed), and the
    accounting-absent red.

Run: python3 -I scripts/dev/dryrun-trampoline.py
"""

from __future__ import annotations

import os
import sys

sys.dont_write_bytecode = True

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, os.path.join(REPO, "scripts", "supermassive"))

import sm_trampoline  # noqa: E402
import sm_witness  # noqa: E402

FAILURES = 0
CHECKS = 0


def check(name: str, ok: bool, detail: str = "") -> None:
    global FAILURES, CHECKS
    CHECKS += 1
    mark = "PASS" if ok else "FAIL"
    print(f"[{mark}] {name}" + (f" — {detail}" if detail else ""))
    if not ok:
        FAILURES += 1


# ── The NULL words, against the kernel's encoding ───────────────────────────

BPF_ALU64 = 0x07
BPF_MOV = 0xB0
BPF_K = 0x00
BPF_JMP = 0x05
BPF_EXIT = 0x90


def words_controls() -> None:
    mov_r0_zero = BPF_ALU64 | BPF_MOV | BPF_K | (0 << 4)  # dst r0, imm 0
    exit_insn = BPF_JMP | BPF_EXIT
    words = sm_trampoline.null_words()
    check("the NULL body is two words: r0 = 0 and exit, the kernel's own encoding",
          words == [mov_r0_zero, exit_insn] == [0xB7, 0x95], f"{[hex(w) for w in words]}")
    check("every word is a whole 64-bit instruction with no offset, source or immediate",
          all(0 <= w < 1 << 32 for w in words) and sm_trampoline.null_words() is not words,
          "the words carry stray bits or the builder hands out one list")
    # The kernel's own name law: BPF_OBJ_NAME_LEN counts the terminator.
    # The first live load of a 16-character name was refused with EINVAL
    # before the verifier could speak.
    name = sm_trampoline._NULL_NAME
    check("the NULL program's name fits BPF_OBJ_NAME_LEN with its terminator",
          0 < len(name) < sm_trampoline.BPF_OBJ_NAME_LEN and name.isascii() and b"\x00" not in name,
          f"{name!r} is {len(name)} characters against the limit of "
          f"{sm_trampoline.BPF_OBJ_NAME_LEN - 1}")


# ── The walk over a scripted seat ─────────────────────────────────────────


def _walk(medians: list[list[int]], red_at: tuple[int, int] | None = None
          ) -> tuple[list, list[str], list[dict] | None]:
    """The REAL _walk over scripted medians (per phase, per round); the
    load/release stubbed to log the transitions; the round measure
    stubbed. Returns (ledger rows, transitions, phases)."""
    log: list[str] = []
    held = {"n": 0}
    saved = (sm_trampoline.load_null, sm_trampoline.release_null,
             sm_witness._measure_round, sm_trampoline.time.sleep)

    def fake_load(btf_id: int):
        log.append(f"load:{btf_id}")
        held["n"] += 1
        return (11, 12), ""

    def fake_release(fds) -> None:
        log.append("release")
        held["n"] -= 1

    def fake_round(injector, kb, led):
        # the round measure reads its scripted median from the phase
        # the walk is in (one call per round; three per phase)
        call = fake_round.calls
        fake_round.calls += 1
        phase, rnd = divmod(call, 3)
        if red_at == (phase, rnd):
            led.fail_row("the round's presses land on the keyboard wire", "scripted")
            return None
        return [medians[phase][0]] * sm_witness._PRESSES_PER_ROUND
    fake_round.calls = 0

    sm_trampoline.load_null = fake_load
    sm_trampoline.release_null = fake_release
    sm_witness._measure_round = fake_round
    sm_trampoline.time.sleep = lambda s: None
    try:
        led = sm_witness.Ledger("dryrun: the NULL walk")
        phases = sm_trampoline._walk(led, None, None, 4242)
        return led.rows, log, phases
    finally:
        (sm_trampoline.load_null, sm_trampoline.release_null,
         sm_witness._measure_round, sm_trampoline.time.sleep) = saved
        check("the scripted walk left no NULL program held", held["n"] == 0, f"held={held['n']}")


def walk_controls() -> None:
    rows, log, phases = _walk([[50], [49], [49], [51]])
    check("four phases, the NULL loaded at 1 and 4 and released between and after",
          log == ["load:4242", "release", "load:4242", "release"], str(log))
    check("the walk's rows are the four phase readings and the landed-states pass",
          [r for _k, r, _d in rows] == ["the trampoline walk's phase readings"] * 4
          + ["the NULL walk lands every state"]
          and rows[-1][0] == "PASS", str([r[:28] for _k, r, _d in rows]))
    level, far = sm_witness._level_and_far(phases)
    check("the level contrast from the scripted medians: (50 + 51) // 2 - (49 + 49) // 2",
          level == 1 and far == 1, f"level={level} far={far}")

    rows, _log, phases = _walk([[50], [49], [50], [50]])
    level, far = sm_witness._level_and_far(phases)
    check("the far pairing is the first beside phase minus the last alone phase (50 - 50), the level the two means'",
          level == 1 and far == 0, f"level={level} far={far}")

    rows, log, phases = _walk([[50], [49], [49], [51]], red_at=(3, 1))
    check("a red round in the last phase releases the held NULL and refuses the phases",
          phases is None and log == ["load:4242", "release", "load:4242", "release"]
          and not any(r == "the NULL walk lands every state" for _k, r, _d in rows),
          f"phases={phases is None} log={log}")
    rows, log, phases = _walk([[50], [49], [49], [51]], red_at=(0, 2))
    check("a red round in the first phase releases the NULL too",
          phases is None and log == ["load:4242", "release"], str(log))


# ── The judges ────────────────────────────────────────────────────────────


def judge_controls() -> None:
    residual = sm_trampoline.residual_identity(4, 0.42, 1)
    check("the identity: tax - body - dispatch, the body a float",
          abs(residual - 2.58) < 1e-9, f"{residual}")
    residual = sm_trampoline.residual_identity(0, 0.3, 0)
    check("a sub-resolution tax closes with a negative residual inside the noise",
          abs(residual + 0.3) < 1e-9, f"{residual}")

    saved = dict(sm_trampoline._RESIDUAL_TABLE)
    # the landed table itself: every line of the first green run, judged
    for line, residual in sm_trampoline._RESIDUAL_TABLE.items():
        kind, text = sm_trampoline.judge_residual(residual, line, 4)
        if kind != "pass":
            break
    else:
        kind, text = sm_trampoline.judge_residual(99.0, "6.6", 100)
    check("the landed table: every line's own first reading passes, a far residual is red",
          kind == "fail" and "against the pin -2.2 us" in text and len(sm_trampoline._RESIDUAL_TABLE) == 5,
          f"{sm_trampoline._RESIDUAL_TABLE} {text}")
    try:
        sm_trampoline._RESIDUAL_TABLE.clear()
        kind, text = sm_trampoline.judge_residual(2.58, "7.0", 4)
        check("the calibration-open day publishes the reading and passes",
              kind == "pass" and "calibration-open" in text and "+2.6" in text, text)
        sm_trampoline._RESIDUAL_TABLE.update({"7.0": 2.0, "6.8": 0.0})
        kind, text = sm_trampoline.judge_residual(5.0, "7.0", 6)
        check("a pinned line inside the band passes, the band named",
              kind == "pass" and "against the pin +2.0 us (band -10.0..+14.0)" in text, text)
        kind, text = sm_trampoline.judge_residual(15.0, "7.0", 16)
        check("a residual past the band is red — a cost the two terms do not explain",
              kind == "fail" and "against the pin +2.0 us" in text and "named here the push it moves" in text, text)
        kind, text = sm_trampoline.judge_residual(-10.0, "7.0", 0)
        check("the band's far edge: -10 is +12 from +2 — inside",
              kind == "pass", text)
        kind, text = sm_trampoline.judge_residual(-10.1, "7.0", 0)
        check("one past the band's far edge is red — the band never widens",
              kind == "fail", text)
        kind, text = sm_trampoline.judge_residual(-8.3, "7.0", -7)
        check("a NEGATIVE tax is the noise-floor lane, published never red (the Z9 law kept whole - the identity row's first live red)",
              kind == "pass" and "NEGATIVE" in text and "never a red" in text, text)
        kind, text = sm_trampoline.judge_residual(0.0, "7.0", 0)
        check("a zero tax is judged against its pin like any other reading (the lane is the negative sign's alone)",
              kind == "pass" and "against the pin +2.0 us" in text, text)
        kind, text = sm_trampoline.judge_residual(3.0, "7.4", 4)
        check("a line the table does not carry while others are pinned is red (the forcing law)",
              kind == "fail" and "7.4 is NOT in the residual table" in text, text)
        kind, text = sm_trampoline.judge_residual(0.5, "6.8", 1)
        check("every pinned line judges against its own pin",
              kind == "pass" and "against the pin +0.0 us" in text, text)
    finally:
        sm_trampoline._RESIDUAL_TABLE.clear()
        sm_trampoline._RESIDUAL_TABLE.update(saved)

    kind, text = sm_trampoline.judge_dispatch(0)
    check("the dispatch reading is published as measured (a quiet seat's 0 is the claim)",
          kind == "pass" and "reads 0 us per press pair" in text, text)
    kind, text = sm_trampoline.judge_dispatch(sm_trampoline._NULL_MAX_US)
    check("the sanity ceiling itself passes", kind == "pass", text)
    kind, text = sm_trampoline.judge_dispatch(sm_trampoline._NULL_MAX_US + 1)
    check("a reading past the ceiling names the window, never a pin",
          kind == "fail" and "an EMPTY trampoline cannot cost" in text, text)


# ── The rows through the REAL battery_rows over scripted inputs ───────────


def rows_controls() -> None:
    saved = (sm_trampoline.prog_stats, sm_trampoline._btf_id_for_input_event,
             sm_trampoline._walk)
    calls: list[str] = []

    def fake_walk(led, injector, kb, btf_id):
        calls.append(f"walk:{btf_id}")
        # beside at 1 and 4: medians 50 and 51; alone at 2 and 3: 49 and 49
        rounds = [[m] * sm_witness._PRESSES_PER_ROUND for m in (50, 49, 49, 51)]
        return [{"idx": i + 1, "attached": a, "rounds": [[m] * 30 for _ in range(3)]}
                for i, (a, m) in enumerate(((True, 50), (False, 49), (False, 49), (True, 51)))]
    sm_trampoline.prog_stats = lambda: ((360, 75_000), "")
    sm_trampoline._btf_id_for_input_event = lambda: (4242, "")
    sm_trampoline._walk = fake_walk
    saved_table = dict(sm_trampoline._RESIDUAL_TABLE)
    sm_trampoline._RESIDUAL_TABLE.clear()
    try:
        led = sm_witness.Ledger("dryrun: the trampoline rows")
        with sm_witness.Step(led, "dryrun"):
            sm_trampoline.battery_rows(led, None, None, 4, "7.0")
        rows = {r: (k, d) for k, r, d in led.rows}
        body = rows.get("the tap's own execution is the body the identity rides")
        check("the body row: 75000 ns over 360 dispatches = 2 x 208.33 ns = 0.42 us, read before the walk",
              body is not None and body[0] == "PASS" and "= 0.42 us" in body[1]
              and calls == ["walk:4242"], f"{body} {calls}")
        dispatch = rows.get("the trampoline's dispatch is measured directly")
        check("the dispatch row publishes the NULL contrast (1 us per pair)",
              dispatch is not None and dispatch[0] == "PASS" and "reads 1 us per press pair" in dispatch[1], str(dispatch))
        identity = rows.get("the tax closes as an identity: body + measured dispatch + residual")
        check("the identity row names every term and the residual on its calibration-open day",
              identity is not None and identity[0] == "PASS"
              and "line 7.0: tax 4 us = body 0.42 us + dispatch 1 us + residual +2.6 us" in identity[1]
              and "calibration-open" in identity[1], str(identity))
        check("the whole set is green", led.failures == 0, f"failures={led.failures}")
    finally:
        (sm_trampoline.prog_stats, sm_trampoline._btf_id_for_input_event,
         sm_trampoline._walk) = saved
        sm_trampoline._RESIDUAL_TABLE.clear()
        sm_trampoline._RESIDUAL_TABLE.update(saved_table)

    sm_trampoline.prog_stats = lambda: (None, "bpftool missing")
    try:
        led = sm_witness.Ledger("dryrun: no accounting")
        sm_trampoline.battery_rows(led, None, None, 4, "7.0")
        check("no tap accounting is a red body row and no walk",
              led.failures == 1 and len(led.rows) == 1
              and "never read: bpftool missing" in led.rows[0][2], str(led.rows))
        led = sm_witness.Ledger("dryrun: empty window")
        sm_trampoline.prog_stats = lambda: ((0, 0), "")
        sm_trampoline.battery_rows(led, None, None, 4, "7.0")
        check("an empty accounting window is refused, never divided",
              led.failures == 1 and "run_cnt is 0" in led.rows[0][2], str(led.rows))
    finally:
        sm_trampoline.prog_stats = saved[0]


def main() -> int:
    words_controls()
    walk_controls()
    judge_controls()
    rows_controls()
    print()
    if FAILURES:
        print(f"FAIL: {FAILURES} control(s) red — the trampoline battery is not honest")
        return 1
    print(f"PASS: all {CHECKS} trampoline controls green")
    return 0


if __name__ == "__main__":
    sys.exit(main())
