#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The syscall-floor battery's local dry-run
(night-frontier-Z14, move 1).

The Z3/Z4 discipline, kept: before the push, every pure helper of
the floor instrument proves itself against synthetic fixtures —
the healthy case pins, and every negative control FAILS as
designed. A certificate row that cannot catch a sneaked sleep, an
extra write, a torn batch, or a phantom node is a gimmick, and
these controls prove it can, before it ever rides a seat. The
judges never see a kernel.

  - the floor judge: five touches at exactly ten whole-frame
    writes and zero sleeps ride the floor green; a single
    clock_nanosleep sneaking back into the realtime hold lane is
    caught RED (the retired tap schedule's own shape); two extra
    writes are caught RED (a per-event write lane); a zero-typed
    window refuses judgment, RED;
  - the node diff: exactly one /dev/input/event* node appearing at
    the probe device's creation resolves green; zero nodes and two
    nodes are both caught RED (a probe that cannot name its own
    node refuses to judge);
  - the batch parser: a 48-byte read parses as two whole 24-byte
    events; a torn 50-byte read refuses judgment, RED; the
    key-first shape check pins the delivery order (the key event,
    then the sync that bought it);
  - the wire struct: the probe's input_event packing is exactly 24
    bytes, the 64-bit ABI every full-lane seat speaks.
"""

from __future__ import annotations

import os
import sys

sys.dont_write_bytecode = True
_HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(_HERE, "..", "supermassive"))
sys.path.insert(0, os.path.join(_HERE, "..", "..", "scripts", "proof"))

import sm_economy  # noqa: E402

FAILURES = 0


def check(name: str, ok: bool, detail: str = "") -> None:
    global FAILURES
    mark = "PASS" if ok else "FAIL"
    print(f"[{mark}] {name}" + (f" — {detail}" if detail else ""))
    if not ok:
        FAILURES += 1


def main() -> int:
    # ── The floor judge ───────────────────────────────────────────
    ok, detail = sm_economy._floor_verdict(5, 10, 0)
    check(
        "the floor judge rides the exact economy green",
        ok and "exactly the floor" in detail,
        detail,
    )

    ok, detail = sm_economy._floor_verdict(5, 10, 1)
    check(
        "a sneaked clock_nanosleep is caught RED",
        not ok and "ABOVE the floor" in detail,
        detail,
    )

    ok, detail = sm_economy._floor_verdict(5, 12, 0)
    check(
        "an extra write lane is caught RED",
        not ok and "ABOVE the floor" in detail,
        detail,
    )

    ok, _detail = sm_economy._floor_verdict(0, 0, 0)
    check(
        "a zero-typed window refuses judgment",
        not ok,
        "an empty window has no per-touch economy to judge",
    )

    # ── The node diff ─────────────────────────────────────────────
    node, why = sm_economy._floor_nodes(
        {"/dev/input/event0", "/dev/input/event3"},
        {"/dev/input/event0", "/dev/input/event3", "/dev/input/event7"},
    )
    check(
        "exactly one new node resolves",
        node == "/dev/input/event7" and why == "",
        f"node={node} why={why!r}",
    )

    node, why = sm_economy._floor_nodes(
        {"/dev/input/event0"}, {"/dev/input/event0"},
    )
    check(
        "zero new nodes is caught RED",
        node is None and "no /dev/input/event* node appeared" in why,
        why,
    )

    node, why = sm_economy._floor_nodes(
        {"/dev/input/event0"},
        {"/dev/input/event0", "/dev/input/event4", "/dev/input/event9"},
    )
    check(
        "two new nodes is caught RED",
        node is None and "2 nodes appeared" in why,
        why,
    )

    # ── The batch parser ──────────────────────────────────────────
    key = sm_economy._FLOOR_EVENT.pack(0, 0, 0x01, 183, 1)
    syn = sm_economy._FLOOR_EVENT.pack(0, 0, 0x00, 0x00, 0)
    events, why = sm_economy._floor_parse_batch(key + syn)
    check(
        "a whole 48-byte batch parses as two events",
        len(events) == 2 and why == "",
        f"{len(events)} events, why={why!r}",
    )
    check(
        "the delivery order is key first, then the sync",
        events and events[0] == (0x01, 183, 1) and events[1] == (0x00, 0x00, 0),
        f"{events}",
    )

    events, why = sm_economy._floor_parse_batch(key + syn + b"\x01\x02")
    check(
        "a torn 50-byte read refuses judgment",
        not events and "not whole 24-B events" in why,
        why,
    )

    # ── The wire struct ───────────────────────────────────────────
    check(
        "the probe's input_event packing is the 24-byte ABI",
        sm_economy._FLOOR_EVENT.size == 24,
        f"size={sm_economy._FLOOR_EVENT.size}",
    )

    if FAILURES:
        print(f"\ndryrun-economy: {FAILURES} control(s) failed", flush=True)
        return 1
    print("\ndryrun-economy: every control held", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
