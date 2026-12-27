#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The latency battery's local dry-run (night-frontier-Z6).

The Z3/Z4 discipline, kept: before the push, every parse-shaped
helper proves itself against synthetic fixtures — the healthy case
pins, and every negative control FAILS as designed. The sandbox
kernel is below the 6.6 floor (the standing posture — the full
battery stays CI-carried), so the rows here are the shapes the
sandbox CAN prove: the strace line splitter over every -tt/-T
spelling (the plain syscall line, the interleaved unfinished and
resumed pair, the tracer's own bookkeeping markers), the trace
parser over a synthetic strace log (the touch fd's discovery, the
poll returns, the down-frame writes, the named refusals), the
frame discriminators over a synthetic wire, the domain witness's
inclusion law, and the band judge's every verdict shape
(calibration-open, the forcing row, the drift, the incomplete
table).
"""

from __future__ import annotations

import os
import sys
import tempfile

sys.dont_write_bytecode = True
_HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(_HERE, "..", "supermassive"))
sys.path.insert(0, os.path.join(_HERE, "..", "..", "scripts", "proof"))

import sm_latency  # noqa: E402
from sm_report import Ledger  # noqa: E402

FAILURES = 0


def check(name: str, ok: bool, detail: str = "") -> None:
    global FAILURES
    mark = "PASS" if ok else "FAIL"
    print(f"[{mark}] {name}" + (f" — {detail}" if detail else ""))
    if not ok:
        FAILURES += 1


def splitter_dry_run() -> None:
    """The strace line splitter over every spelling the tracer
    produces under -f -y -tt -T."""
    raw = ("12:34:56.789012 4242 "
           'write(7</dev/uinput>, "\\x01\\x00", 144) = 144 <0.000031>')
    ts, dur, bare = sm_latency._split_line(raw)
    check(
        "the splitter lifts a -tt stamp",
        ts == ((12 * 60 + 34) * 60 + 56) * 1_000_000 + 789012,
        f"ts={ts}",
    )
    check("the splitter lifts a -T duration", dur == 31, f"dur={dur}")
    check(
        "the splitter strips the pid for the economy regexes",
        bare == 'write(7</dev/uinput>, "\\x01\\x00", 144) = 144',
        repr(bare),
    )
    check("the write regex still matches the bare line",
          sm_latency._RE_WRITE.match(bare) is not None)

    # The pid-led spelling: this tracer's printleader prints the -f
    # pid FIRST and the -tt time second — the seventh CI round's
    # own finding (every line read stampless under a time-first
    # assumption).
    raw_pid_first = ('4242 12:34:56.789012 '
                     'write(7</dev/uinput>, "x", 144) = 144 <0.000031>')
    ts, dur, bare = sm_latency._split_line(raw_pid_first)
    check(
        "the splitter lifts a pid-led stamp",
        ts == ((12 * 60 + 34) * 60 + 56) * 1_000_000 + 789012,
        f"ts={ts}",
    )
    check("the pid-led duration still lifts", dur == 31, f"dur={dur}")
    check(
        "the pid-led bare line still matches the write regex",
        sm_latency._RE_WRITE.match(bare) is not None,
        repr(bare),
    )

    ts, dur, bare = sm_latency._split_line("strace: Process 4242 attached")
    check("a tracer marker carries no stamp",
          ts is None and dur is None and bare == "strace: Process 4242 attached")

    check("a plain poll line matches the poll regex",
          sm_latency._RE_POLL.match(
              "poll([{fd=3, events=POLLIN}], 3, -1) = 1 "
              "([{fd=3, revents=POLLIN}])"
          ) is not None)
    check("a resumed poll line matches the poll regex",
          sm_latency._RE_POLL.match(
              "<... poll resumed>[{fd=3, revents=POLLIN}]) = 1"
          ) is not None)
    check("an interleaved entry half is named unfinished",
          sm_latency._RE_UNFINISHED.search(
              "poll([{fd=3, events=POLLIN}], 3, -1 <unfinished ...>"
          ) is not None)
    check("a plain write line never matches the poll regex",
          sm_latency._RE_POLL.match('write(7, "x", 1) = 1') is None)

    # The midnight wrap: a stamp microseconds into the day, read
    # against a now late in the previous day, lifts onto the day
    # the stamp's own midnight rode.
    now = 86_399_900_000  # 23:59:59.900 of day one
    check("a midnight-crossing stamp lifts onto its own day",
          sm_latency._rt_full(100, now) == 86_400_000_100,
          str(sm_latency._rt_full(100, now)))


def _synthetic_trace() -> str:
    """A whole strace log, every lane the parser walks: two uinput
    fds' setups (the pointer's vocabulary must NOT satisfy the
    touch fd's discovery — exactly one fd may speak ABS_MT), the
    device-create, a plain poll, an interleaved unfinished/resumed
    poll pair (the entry half must not count), the legacy setup
    write (1116 B, never a frame), a down frame, a lift frame, and
    the tracer's own exit marker."""
    return "\n".join([
        "strace: Process 4242 attached",
        "10:00:00.000001 4242 ioctl(4</dev/uinput>, UI_SET_EVBIT, 1) = 0",
        "10:00:00.000002 4242 ioctl(4</dev/uinput>, UI_SET_KEYBIT, BTN_LEFT) = 0",
        "10:00:00.000003 4242 ioctl(5</dev/uinput>, UI_SET_EVBIT, 3) = 0",
        "10:00:00.000004 4242 ioctl(5</dev/uinput>, UI_SET_ABSBIT, ABS_MT_SLOT) = 0",
        "10:00:00.000005 4242 ioctl(5</dev/uinput>, UI_SET_ABSBIT, ABS_MT_TRACKING_ID) = 0",
        "10:00:00.000006 4242 ioctl(5</dev/uinput>, UI_SET_KEYBIT, BTN_TOUCH) = 0",
        "10:00:00.000007 4242 ioctl(5</dev/uinput>, UI_DEV_CREATE, 0) = 0",
        "10:00:00.100000 4242 write(5</dev/uinput>, \"\\0\"..., 1116) = 1116",
        "10:00:01.000000 4242 poll([{fd=3, events=POLLIN}, {fd=8, events=POLLIN}], 2, -1) = 1 ([{fd=3, revents=POLLIN}]) <0.000500>",
        "10:00:01.000500 4242 write(5</dev/uinput>, \"\\x03...\", 144) = 144 <0.000120>",
        "10:00:01.050000 4242 clock_nanosleep(CLOCK_MONOTONIC, TIMER_ABSTIME, ...) = 0 <0.040100>",
        "10:00:01.050200 4242 poll([{fd=3, events=POLLIN}, {fd=8, events=POLLIN}], 2, -1 <unfinished ...>",
        "10:00:01.090100 4242 <... poll resumed>[{fd=3, revents=POLLIN}]) = 1 <0.039900>",
        "10:00:01.090400 4242 write(5</dev/uinput>, \"\\x03...\", 96) = 96 <0.000110>",
        "10:00:01.100000 4242 bpf(BPF_MAP_LOOKUP_ELEM, {map_fd=9}, ...) = 0",
        "10:00:01.200000 4242 +++ exited with 0 +++",
    ]) + "\n"


def parser_dry_run() -> None:
    """The trace parser over the synthetic log: the touch fd's
    discovery (one ABS_MT-speaking fd among two), the poll returns
    (the interleaved entry half never counted, the resumed half
    counted at its own stamp), and the down-frame writes with
    their durations."""
    with tempfile.TemporaryDirectory(prefix="zenz6-") as tmp:
        path = os.path.join(tmp, "latency.trace")
        with open(path, "w", encoding="utf-8") as fh:
            fh.write(_synthetic_trace())
        rt_now = 10 * 3600 * 1_000_000  # 10:00:00 of the same day
        facts, why = sm_latency._parse_trace(path, rt_now)
    check("the synthetic trace parses", facts is not None, why)
    if facts is None:
        return
    check("the touch fd is the ABS_MT speaker, not the pointer",
          facts["touch_fd"] == 5, f"touch_fd={facts['touch_fd']}")
    check(
        "both poll entries carried with their durations, the entry half never",
        len(facts["polls"]) == 2
        and facts["polls"] == [
            # (the ENTRY stamp, the block's own duration): the -tt
            # stamp is the syscall's entry moment (the eleventh
            # round's finding) — the wake is the entry plus the
            # duration, and the unfinished/resumed pair's entry half
            # never counts.
            (10 * 3600 * 1_000_000 + 1_000_000, 500),
            (10 * 3600 * 1_000_000 + 1_090_100, 39_900),
        ],
        str(facts["polls"]),
    )
    check(
        "the one down-frame write counted with its duration",
        facts["down_writes"] == [{
            "ts": 10 * 3600 * 1_000_000 + 1_000_500,
            "dur": 120,
        }],
        str(facts["down_writes"]),
    )


def parser_negative_dry_run() -> None:
    """Every named refusal: a trace without stamps, one without a
    poll, one without a down frame, a partial write, and a write
    the tracer split across an interleaved pair."""
    rt_now = 10 * 3600 * 1_000_000
    setup = (
        "10:00:01.000000 1 ioctl(5</dev/uinput>, UI_SET_ABSBIT, ABS_MT_SLOT) = 0\n"
        "10:00:01.000001 1 ioctl(5</dev/uinput>, UI_SET_ABSBIT, ABS_MT_TRACKING_ID) = 0\n"
        "10:00:01.000002 1 ioctl(5</dev/uinput>, UI_DEV_CREATE, 0) = 0\n"
    )
    cases = [
        ("no -tt stamp anywhere",
         "write(5, \"x\", 144) = 144\n",
         "carried a -tt stamp"),
        ("no poll return",
         setup + "10:00:01.000500 1 write(5</dev/uinput>, \"x\", 144) = 144 <0.000031>\n",
         "no completed poll return"),
        ("no down-frame write",
         # The poll carries a duration (the -T lane) so the parse
         # passes the polls gate and refuses at the missing write.
         setup + "10:00:01.000100 1 poll([{fd=3}], 1, -1) = 1 <0.000400>\n",
         "no down-frame write"),
        ("a partial write on the device fd",
         setup + "10:00:01.000100 1 poll([{fd=3}], 1, -1) = 1\n"
         "10:00:01.000500 1 write(5</dev/uinput>, \"x\", 144) = 96\n",
         "partial write"),
        ("a write split across an interleaved pair",
         setup + "10:00:01.000100 1 poll([{fd=3}], 1, -1) = 1\n"
         "10:00:01.000500 1 write(5</dev/uinput>, \"\\x03\", 144 <unfinished ...>\n"
         "10:00:01.000600 1 <... write resumed>\") = 144\n",
         "refuses to guess"),
    ]
    for name, text, needle in cases:
        with tempfile.TemporaryDirectory(prefix="zenz6-") as tmp:
            path = os.path.join(tmp, "latency.trace")
            with open(path, "w", encoding="utf-8") as fh:
                fh.write(text)
            facts, why = sm_latency._parse_trace(path, rt_now)
        check(f"the parser names its refusal: {name}",
              facts is None and needle in why, why)


def _wire_reader(events: list) -> sm_latency._UsReader:
    """A reader over a synthetic wire — the event list is the
    battery's own truth table, no fd ever opened."""
    reader = sm_latency._UsReader.__new__(sm_latency._UsReader)
    reader.fd = None
    reader.events = events
    return reader


def frames_dry_run() -> None:
    """The frame discriminators over a synthetic touchscreen wire:
    the down frame (a live tracking id) against the lift frame
    (the inactive marker), the index floor, and the slot law."""
    ev_abs, ev_syn = 0x03, 0x00
    slot, tid, pos_x, pos_y = 0x2F, 0x39, 0x35, 0x36
    btn_touch = 0x14A
    events = []
    # A down frame for slot 2 at t=1_000_000, and its lift at
    # t=2_000_000; a down for slot 4 at t=3_000_000.
    for t, frame in [
        (1_000_000, [(ev_abs, slot, 2), (ev_abs, tid, 77),
                     (ev_abs, pos_x, 100), (ev_abs, pos_y, 200),
                     (0x01, btn_touch, 1)]),
        (2_000_000, [(ev_abs, slot, 2), (ev_abs, tid, -1),
                     (0x01, btn_touch, 0)]),
        (3_000_000, [(ev_abs, slot, 4), (ev_abs, tid, 78),
                     (ev_abs, pos_x, 110), (ev_abs, pos_y, 210),
                     (0x01, btn_touch, 1)]),
    ]:
        for etype, code, value in frame:
            events.append((t, etype, code, value))
        events.append((t, ev_syn, 0x00, 0))
    reader = _wire_reader(events)
    check("the down frame for a slot is found at its own stamp",
          sm_latency._down_frame(reader, 2, 0) == 1_000_000)
    check("the lift frame is never a down frame",
          sm_latency._down_frame(reader, 2, 6) is None)
    check("the lift frame is found by its inactive marker",
          sm_latency._lift_frame(reader, 2, 6) == 2_000_000)
    check("an index floor past a frame refuses it",
          sm_latency._down_frame(reader, 2, 6) is None
          and sm_latency._down_frame(reader, 4, 10) == 3_000_000)
    check("a floor inside a frame misses the frame's own slot event",
          sm_latency._down_frame(reader, 4, 11) is None)
    check("another slot's down frame is not this slot's",
          sm_latency._down_frame(reader, 4, 0) == 3_000_000
          and sm_latency._lift_frame(reader, 4, 0) is None)


def dropped_axis_dry_run() -> None:
    """The kernel's no-op axis drop, the exact CI shape: the wire
    drops a repeated ABS_MT_SLOT (and repeated positions) as
    INPUT_IGNORE_EVENT, so a frame may carry NO slot event of its
    own — its slot is the one the device still holds, carried
    across frames by the reader's state machine the way the
    kernel's MT core carries it (the click battery's own finding:
    the tracking-id pair is the anchor that always changes)."""
    ev_abs, ev_syn = 0x03, 0x00
    slot, tid, pos_x, pos_y = 0x2F, 0x39, 0x35, 0x36
    btn_touch = 0x14A
    # The first press on slot 0 of a fresh device: the kernel's
    # current slot IS 0, so the frame's own SLOT event drops as a
    # no-op — the down frame rides [TID, X, Y, BTN, SYN] with no
    # slot event at all (the runner's live tail, verbatim shape).
    events = []
    for t, frame in [
        (1_000_000, [(ev_abs, tid, 584), (ev_abs, pos_x, 124),
                     (ev_abs, pos_y, 584), (0x01, btn_touch, 1)]),
        (1_040_000, [(ev_abs, tid, -1), (0x01, btn_touch, 0)]),
        # A slot change passes the wire: the next bubble's frame
        # carries its own SLOT event.
        (2_000_000, [(ev_abs, slot, 1), (ev_abs, tid, 585),
                     (ev_abs, pos_x, 184), (ev_abs, pos_y, 584),
                     (0x01, btn_touch, 1)]),
    ]:
        for etype, code, value in frame:
            events.append((t, etype, code, value))
        events.append((t, ev_syn, 0x00, 0))
    reader = _wire_reader(events)
    check("a frame with no slot event matches by the carried slot",
          sm_latency._down_frame(reader, 0, 0) == 1_000_000)
    check("the slotless lift matches by the carried slot",
          sm_latency._lift_frame(reader, 0, 0) == 1_040_000)
    check("a slot change rides the wire and re-aims the machine",
          sm_latency._down_frame(reader, 1, 6) == 2_000_000
          and sm_latency._down_frame(reader, 0, 6) is None)


def midstream_slot_dry_run() -> None:
    """The sixth CI round's own shape: a mid-stream floor (n0) with
    a slotless frame whose slot was set by a frame from an EARLIER
    round — the carried slot must be tracked from the stream's own
    start, never restarted at the floor (the hold bubble's down
    frame after the clean loop left the device's current slot at
    5: the frame rides slotless, and the floor's own wait must
    still find it for slot 5)."""
    ev_abs, ev_syn = 0x03, 0x00
    slot, tid, pos_x, pos_y = 0x2F, 0x39, 0x35, 0x36
    btn_touch = 0x14A
    events = []
    frames = [
        # The earlier round: a down on slot 5 (its SLOT event rides
        # the wire — the slot changed to 5), then its lift.
        (1_000_000, [(ev_abs, slot, 5), (ev_abs, tid, 9),
                     (ev_abs, pos_x, 400), (ev_abs, pos_y, 484),
                     (0x01, btn_touch, 1)]),
        (1_040_000, [(ev_abs, tid, -1), (0x01, btn_touch, 0)]),
        # The new round, past the floor: the down on slot 5 again —
        # the SLOT event drops as a no-op (the device still holds
        # slot 5), so the frame rides slotless.
        (2_000_000, [(ev_abs, tid, 10), (ev_abs, pos_x, 400),
                     (ev_abs, pos_y, 484), (0x01, btn_touch, 1)]),
        (2_040_000, [(ev_abs, tid, -1), (0x01, btn_touch, 0)]),
    ]
    for t, frame in frames:
        for etype, code, value in frame:
            events.append((t, etype, code, value))
        events.append((t, ev_syn, 0x00, 0))
    reader = _wire_reader(events)
    # The floor sits after the earlier round's lift: the new
    # round's slotless down frame must still match slot 5.
    floor = 9
    check("a mid-stream slotless frame carries the slot from before the floor",
          sm_latency._down_frame(reader, 5, floor) == 2_000_000)
    check("the mid-stream slotless lift carries the slot too",
          sm_latency._lift_frame(reader, 5, floor) == 2_040_000)
    check("a floor before the earlier round still finds both",
          sm_latency._down_frame(reader, 5, 0) == 1_000_000
          and sm_latency._lift_frame(reader, 5, 0) == 1_040_000)


def key_wait_dry_run() -> None:
    """The key waits' index floor — the exact shape the first CI
    round caught red: an OLD round's same-key event must never
    satisfy a NEW round's wait, and the wait carries no clock
    assumption at all (the floor is the buffer's own event
    count, the pr_click idiom)."""
    ev_key = 0x01
    # Round one's 'a' keydown at index 0; round two's at index 4.
    reader = _wire_reader([
        (10_000, ev_key, 30, 1),   # round one's press
        (10_050, 0x00, 0x00, 0),  # its SYN
        (20_000, ev_key, 30, 0),   # a release
        (20_050, 0x00, 0x00, 0),
        (30_000, ev_key, 30, 1),   # round two's press — the target
        (30_050, 0x00, 0x00, 0),
    ])
    check("the index floor skips the old round's same-key event",
          reader.key_at(4, 30, 1) == 30_000)
    check("the floor at the old event does see it",
          reader.key_at(0, 30, 1) == 10_000)
    check("a floor past the target sees nothing",
          reader.key_at(6, 30, 1) is None)
    check("a key that never rode the wire sees nothing",
          reader.key_at(0, 16, 1) is None)


def domain_dry_run() -> None:
    """The domain witness's inclusion law over synthetic records:
    every stamp inside its bracket passes, one outside is red with
    the offset named."""
    inside = sm_latency._Press("q", 0)
    inside.b0_mono, inside.t_key, inside.b1_mono = 1_000, 1_100, 1_200
    led = Ledger("dry-run-domain")
    sm_latency._domain_rows(led, [inside])
    check("a bracketed stamp passes the domain witness",
          led.rows[-1][0] == "PASS", led.rows[-1][2])

    outside = sm_latency._Press("w", 1)
    outside.b0_mono, outside.t_key, outside.b1_mono = 1_000, 1_500, 1_400
    led2 = Ledger("dry-run-domain-2")
    sm_latency._domain_rows(led2, [outside])
    check("an unbracketed stamp fails the domain witness",
          led2.rows[-1][0] == "FAIL", led2.rows[-1][2])


def judge_dry_run() -> None:
    """The band judge's every verdict shape, over the module's own
    table patched per case (the ledger_dry_run idiom)."""
    original = sm_latency._LATENCY_TABLES
    try:
        # Calibration-open day: the empty table passes with the
        # reading published.
        sm_latency._LATENCY_TABLES = {}
        led = Ledger("dry-run-judge")
        med = sm_latency._judge(
            led, "the press row", "press propagation", [100, 120, 140], "7.0"
        )
        check("calibration-open publishes and passes",
              led.rows[-1][0] == "PASS" and med == 120,
              led.rows[-1][2])

        # A baked table: inside the band passes.
        sm_latency._LATENCY_TABLES = {
            "7.0": {"press": (120, 40)},
        }
        led2 = Ledger("dry-run-judge-2")
        sm_latency._judge(
            led2, "the press row", "press propagation", [100, 120, 140], "7.0"
        )
        check("a median inside the band passes",
              led2.rows[-1][0] == "PASS", led2.rows[-1][2])

        # A drift past the band is red the push it moves.
        led3 = Ledger("dry-run-judge-3")
        sm_latency._judge(
            led3, "the press row", "press propagation",
            [500, 520, 540], "7.0",
        )
        check("a median past the band fails",
              led3.rows[-1][0] == "FAIL", led3.rows[-1][2])

        # The forcing row: an unpinned line under a baked table.
        led4 = Ledger("dry-run-judge-4")
        sm_latency._judge(
            led4, "the press row", "press propagation", [100, 120], "6.6"
        )
        check("an unpinned line under a baked table fails",
              led4.rows[-1][0] == "FAIL", led4.rows[-1][2])

        # A line may pin only the tight quantities and leave the
        # fleet-swung ones as published observations (the
        # round-17 lesson: the missing entry passes, named).
        sm_latency._LATENCY_TABLES = {"7.0": {}}
        led5 = Ledger("dry-run-judge-5")
        sm_latency._judge(
            led5, "the press row", "press propagation", [100, 120], "7.0"
        )
        check("a table without the row's own entry publishes and passes",
              led5.rows[-1][0] == "PASS"
              and "not pinned on this line" in led5.rows[-1][2],
              led5.rows[-1][2])

        # No samples is the instrument's own red.
        led6 = Ledger("dry-run-judge-6")
        sm_latency._judge(
            led6, "the press row", "press propagation", [], "7.0"
        )
        check("an empty sample set fails its own row",
              led6.rows[-1][0] == "FAIL", led6.rows[-1][2])
    finally:
        sm_latency._LATENCY_TABLES = original


def segment_dry_run() -> None:
    """The chain's segment arithmetic over one synthetic record:
    every quantity computed the way the battery computes it, with
    the telescoping checked closed and the signs honest."""
    rec = sm_latency._Press("q", 0)
    # The press bracket (rt/mono pairs around the injecting write)
    # and the collect bracket at the frame's landing — the two
    # bridge offsets 400 us apart, the closure row's own reading.
    rec.b0_rt, rec.b0_mono = 100_000_500, 50_000
    rec.b1_rt, rec.b1_mono = 100_000_700, 50_200
    rec.c0_rt, rec.c0_mono = 100_001_600, 51_500
    rec.t_key = 50_050       # the kernel's stamp, inside the bracket
    rec.t_frame = 51_600     # the down frame, inside the collect
    # The straced middle, in the tracer's own semantics: the -tt
    # stamps are the syscalls' ENTRY moments (the eleventh round's
    # finding — the wake read -500 ms under a return-stamp
    # assumption, the poll's entry riding the previous round's
    # loop end), so the poll ENTERED at rt 100_000_900 and blocked
    # for 100 us (its wake — the record's arrival — is the entry
    # plus the block: rt 100_001_000), and the down write ENTERED
    # at rt 100_001_380 taking 120 us (its return: rt 100_001_500).
    poll_entry, poll_dur = 100_000_900, 100
    write_entry, write_dur = 100_001_380, 120

    off_press = rec.off_press
    check("the press offset averages its bracket",
          off_press == 100_000_600 - 50_100,
          str(off_press))
    check("the local drift reads the bracket's own movement",
          rec.local_drift == abs((100_000_700 - 50_200)
                                 - (100_000_500 - 50_000)),
          str(rec.local_drift))
    wake = (poll_entry + poll_dur) - rec.off_press - rec.t_key
    decision = write_entry - (poll_entry + poll_dur)
    deliver = rec.t_frame - (write_entry + write_dur - rec.off_collect)
    check("the wake slice is the positive kernel half",
          wake == 450, f"wake={wake}")
    check("the decision slice is the same-log difference",
          decision == 380, f"decision={decision}")
    check("the deliver slice is the small wire half",
          deliver == 200, f"deliver={deliver}")
    closure = abs(rec.off_press - rec.off_collect)
    check("the closure is the two independent offsets' distance",
          closure == 400, f"closure={closure}")


def pairing_dry_run() -> None:
    """The time-anchored write pairing — the tenth round's own
    finding, pinned: the straced player drains the ring's backlog
    before the ladder's first press, so the trace's first
    down-writes belong to the BACKLOG; an index pairing maps
    record 0 to a write that predates its own press (the first
    green run printed wake -499843 us — one clean gap early). The
    honest anchor is TIME: each record's write is the first
    down-write whose ENTRY follows the record's keydown."""
    def rec(letter: str, t_key: int, off_press: int) -> sm_latency._Press:
        r = sm_latency._Press(letter, 0)
        r.t_key = t_key
        r.b0_rt = r.b1_rt = t_key + off_press
        r.b0_mono = r.b1_mono = t_key
        return r

    tol = 250
    # Three backlog writes (before every ladder press), then the
    # nine ladder writes in order. Entry = ts - dur.
    writes = [
        {"ts": 1_000_000, "dur": 30},   # backlog
        {"ts": 1_000_500, "dur": 30},   # backlog
        {"ts": 1_001_000, "dur": 30},   # backlog
    ] + [
        {"ts": 2_000_000 + i * 100_000 + 40, "dur": 30}
        for i in range(9)
    ]
    records = [rec(ch, 2_000_000 + i * 100_000 - 200, 0)
               for i, ch in enumerate("qwertyaaa")]
    paired = sm_latency._pair_writes(records, writes, tol)
    check("the backlog writes are skipped by the time anchor",
          len(paired) == 9 and all(w["ts"] >= 2_000_000
                                   for _r, w in paired),
          f"paired {len(paired)}")
    check("each record takes its own write, in order",
          all(paired[i][1]["ts"] == 2_000_000 + i * 100_000 + 40
              for i in range(9)))
    # A record whose press lands after every write finds nothing —
    # the pairing refuses to guess, the length names it.
    late = [rec("q", 5_000_000, 0)]
    check("a press past every write pairs with nothing",
          sm_latency._pair_writes(late, writes, tol) == [])
    # Two records sharing one write: the first consumes it, the
    # second takes the NEXT one (a write is used once).
    tight = [rec("q", 2_000_000 - 200, 0), rec("w", 2_000_100, 0)]
    tp = sm_latency._pair_writes(tight, writes, tol)
    check("a write is consumed exactly once",
          len(tp) == 2 and tp[0][1]["ts"] == 2_000_000 + 40
          and tp[1][1]["ts"] == 2_000_000 + 100_040)


def seat_dry_run() -> None:
    """The wake-seat witness's controls (night-frontier-Z12): the IRQ
    reader over a planted interrupts table, the affinity reader and
    the last-run-CPU reader against the selftest's own pid (live,
    pure userspace — the instrument proves itself)."""
    print("── the wake-seat witness " + "─" * 37)
    with tempfile.NamedTemporaryFile("w", suffix=".interrupts", delete=False) as fh:
        fh.write(
            "           CPU0       CPU1\n"
            "  1:       1002          0  IR-IO-APIC   1-edge      i8042\n"
            "  4:          0          0  IR-IO-APIC   4-edge      ttyS0\n"
            " 12:        512        480  IR-IO-APIC  12-edge      i8042\n"
        )
        planted = fh.name
    try:
        rows, why = sm_latency._input_irqs(planted)
        check("the keyboard IRQs parse with their totals",
              not why and len(rows) == 2
              and any("i8042" in r and "1002" in r for r in rows)
              and any("992" in r for r in rows),
              "; ".join(rows) or why)
    finally:
        os.unlink(planted)
    with tempfile.NamedTemporaryFile("w", suffix=".interrupts", delete=False) as fh:
        fh.write("           CPU0\n  4:   10  IR-IO-APIC  4-edge  ttyS0\n")
        quiet = fh.name
    try:
        rows, why = sm_latency._input_irqs(quiet)
        check("a seat with no keyboard IRQ answers empty, not a refusal",
              not why and rows == [], why or f"{len(rows)} row(s)")
    finally:
        os.unlink(quiet)
    _, why = sm_latency._input_irqs("/nonexistent/interrupts")
    check("an unreadable interrupts table names its absence",
          "does not read" in why, why)

    allowed, why = sm_latency._cpu_allowed_list(os.getpid())
    check("the affinity reader answers the selftest's own mask",
          allowed is not None and allowed != "", why or allowed or "")
    cpu, why = sm_latency._last_run_cpu(os.getpid())
    check("the last-run CPU reader answers an int for a living pid",
          cpu is not None and cpu >= 0, why or str(cpu))
    _, why = sm_latency._last_run_cpu(999_999_999)
    check("a dead pid names its absence",
          "does not parse" in why or "does not read" in why, why)


def main() -> int:
    splitter_dry_run()
    parser_dry_run()
    parser_negative_dry_run()
    frames_dry_run()
    dropped_axis_dry_run()
    midstream_slot_dry_run()
    key_wait_dry_run()
    domain_dry_run()
    judge_dry_run()
    segment_dry_run()
    pairing_dry_run()
    seat_dry_run()
    if FAILURES:
        print(f"DRY-RUN: FAIL ({FAILURES} control(s) did not behave)")
        return 1
    print("DRY-RUN: PASS (every healthy case pinned, every control red)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
