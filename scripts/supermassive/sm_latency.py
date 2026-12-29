# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# LOC_EXEMPT: the latency physics battery is one self-contained harness by design — every stage shares the injector, the trace capture and the verdict plumbing, so splitting means a module package, not a script (over the 1000 scripts cap under night-cybercryo-3 — tracked debt, the split is its own night task)
"""The latency physics battery (night-frontier-Z6).

The propagation depth: the tap's per-key latency rows measured one
number end to end (inject to letter, inject to frame), and the hold
schedule's 2 ms band pinned the touch-down -> touch-lift gap. What
the estate never published is the CHAIN between those endpoints —
the press propagation decomposed hop by hop, pinned per kernel
line. This battery is that ledger:

  - the PRESS PROPAGATION (the crown row): the kernel's own stamp
    on the injected keyboard's KEY event (the moment input_event()
    ran — the very call the fentry tap hooks) to the kernel's own
    stamp on the virtual touchscreen's down frame (the SYN that
    closes the frame the player wrote), in microseconds, both ends
    stamped by the input core itself — no battery clock, no
    tracer, no bridge. The whole physics of one press: the fentry
    body, the ring submit, the wakeup, the scheduler, the
    player's decision, the uinput write, the frame's admission.
  - the RELEASE PROPAGATION: the hold bubble's keyup stamp to its
    lift-frame stamp — the release half, the same kernel-domain
    arithmetic.
  - the decomposition, in the tracer's own log: the WAKE slice
    (the keyboard stamp to the player's poll return), the
    DECISION slice (poll return to the touchscreen write entry),
    and the WRITE cost (strace's own measured duration) — each an
    independently computed difference of independently measured
    moments, each pinned per kernel line, each red the push it
    drifts.
  - the DOMAIN WITNESS: the keyboard stamp must land inside the
    battery's own monotonic bracket around the injecting write —
    the empirical proof that the input core's stamps ride the
    monotonic clock, the claim every kernel-domain row above
    stands on. It fails red the day any kernel line changes its
    stamping clock, naming the finding.
  - the CLOSURE row: the chain's endpoints are kernel-stamped and
    its middle is tracer-stamped; the two domains meet at ONE
    measured offset, sampled independently at the press and at
    the frame, and their agreement (inside a labeled engineering
    band of 250 us) is the fail-able closure. A step or a slew
    anomaly between the two samples breaks it red with both
    offsets named.

What this battery deliberately refuses, stated: the naive "sum
identity" row — wake + decision + write + deliver reconstructed
against the propagation's endpoints — is ALGEBRAICALLY TAUTOLOGICAL
(the middle segments telescope; any pairing closes the sum to zero
by construction), an instrument that cannot fail is theater, and it
is refused here the way the loom lane was refused: named, with the
reason. The catching power lives where it is real — in the segment
bands (a mispaired poll or a lost record blows a slice wide past
its band) and in the closure row's two independent offset samples.

The honest scoping, named before the rows are: the straced window
measures the player UNDER the tracer (ptrace stops ride the
path), so the pinned propagation rows ride the UNTRACED window —
the product's own numbers — and the straced window's twin readings
publish the tracer's own cost as the A/B observation, never as a
pin. The compositor's wake pattern stays the observed note it
always was (the Z2 law); the poll exit this chain pairs against is
the wake that carried the record, named by the write that follows
it, not a claim about the loop's cadence.

The calibration law (the RRC discipline): the pin tables ship
calibration-open — each row measures, publishes its median and
spread as the day's readings, and passes honestly while the table
is empty; the first green run's logged readings are the pins, baked
with their provenance, and from that push the table refuses an
unpinned kernel line red (the Z5 forcing row) and a drift past the
band red the push it moves. A pin is always a measured reading
from a green run, never a widened band.
"""

from __future__ import annotations

import fcntl
import os
import re
import select
import shutil
import statistics
import struct
import subprocess
import sys
import time

sys.dont_write_bytecode = True

_REPO_ROOT = os.path.dirname(
    os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
)
_PROOF_DIR = os.path.join(_REPO_ROOT, "scripts", "proof")
if _PROOF_DIR not in sys.path:
    sys.path.insert(0, _PROOF_DIR)

from pr_click import (  # noqa: E402
    ABS_MT_SLOT,
    ABS_MT_TRACKING_ID,
    EV_ABS,
    INPUT_EVENT,
    _find_node,
)
from pr_inject import (  # noqa: E402
    EV_KEY,
    EV_SYN,
    SYN_REPORT,
    UinputKeyboard,
)
from pr_window import _PlayerReader  # noqa: E402
from sm_drift import _major_minor  # noqa: E402
from sm_survival import _read_control_slot  # noqa: E402
from sm_economy import (  # noqa: E402
    _DOWN_FRAME_BYTES,
    _find_touch_fd,
    _strip_pid,
)
from sm_report import Ledger, Step  # noqa: E402
import sm_seatload  # noqa: E402
from sm_survival import _read_dropped  # noqa: E402

# The ladder's letters and slots: five tap bubbles (the engine's
# own MASS row, the sm_bubble contract layout, unchanged) plus one
# hold bubble — the release half's lane. The slot law (src/mtouch.rs):
# slot i is bubble i, the config's own order, so q..t ride slots
# 0..4 and the hold bubble rides slot 5.
_LADDER = [
    ("q", 16, 0),
    ("w", 17, 1),
    ("e", 18, 2),
    ("r", 19, 3),
    ("t", 20, 4),
    ("a", 30, 5),
]
_HOLD_LETTER, _HOLD_CODE, _HOLD_SLOT = "a", 30, 5

# The planted row: the engine's MASS_CONFIG row verbatim (the
# render metrics' contract layout) plus the one hold bubble at its
# own home — a battery-owned layout for this battery's own player,
# never a hand edit of the shared seat's state (the suspend
# battery's discipline; the restore on the way out is the engine's
# own constant, imported, no mirror to drift).
_LATENCY_CONFIG = (
    "[global]\n"
    "opacity = 0.8\n"
    'gradient_start = "#a855f7"\n'
    'gradient_end = "#808080"\n'
    "size_px = 48\n\n"
    + "".join(
        f'[[bubbles]]\nkey = "{ch}"\nx = {100 + 60 * i}\ny = 560\nmode = "tap"\n\n'
        for i, ch in enumerate("qwert")
    )
    + f'[[bubbles]]\nkey = "{_HOLD_LETTER}"\nx = 400\ny = 460\nmode = "hold"\n\n'
)

# The paced ladder's own clock: 500 ms between clean presses (one
# record per wake, the pinned identity regime), a 300 ms hold, and
# a 100 ms fast phase (the coalescing shape, observed only).
_CLEAN_GAP_S = 0.5
_HOLD_S = 0.3
_FAST_GAP_S = 0.1
_FRAME_TIMEOUT_S = 2.0
_SETTLE_S = 0.5

# The straced window rides the economy lane's own trace set,
# verbatim (write, ioctl, read, clock_nanosleep, poll, bpf), with
# -tt (microsecond stamps on every line) and -T (the kernel's own
# measured duration per syscall) added — the stamps are the
# instrument this row adds over the economy lane.
_TRACE_SET = "write,ioctl,read,clock_nanosleep,poll,bpf"
_TRACE_DIR = "/tmp/zenmass-latency"
_TRACE_PATH = os.path.join(_TRACE_DIR, "latency.trace")

# The strace -tt stamp (wall-clock HH:MM:SS.microseconds) and the
# -T duration suffix (<seconds>, microseconds precision). The
# tracer's prefix ORDER is not promised — printleader prints the
# -f pid first and the -tt time second on this strace build
# (`12345  17:37:19.123456 write(...)`), so both spellings are
# lifted (time-led and pid-led); the duration is stripped before
# the economy regexes see the line, so the bare shapes parse
# identically here.
_RE_TT_PREFIX = re.compile(r"^(\d{2}):(\d{2}):(\d{2})\.(\d{6})\s+")
_RE_PID_PREFIX = re.compile(r"^(\d+)\s+")
_RE_T_SUFFIX = re.compile(r"\s+<(\d+(?:\.\d+)?)>\s*$")
# poll/ppoll, two spellings: a plain completed line (the fd list's
# own bracket opens the body), and the resumed half of an
# interleaved pair — a multi-tracee log splits a blocking syscall
# into an entry line (skipped below) and a resumed line whose
# stamp IS the return moment.
_RE_POLL = re.compile(r"^(?:p?poll\(|<\.\.\.\s+p?poll\s+resumed>)")
# The interleaved pair's entry half and any write tail it split —
# the entry stamp is not a return moment, and a split write line
# carries no whole frame to count.
_RE_UNFINISHED = re.compile(r"<unfinished \.\.\.>")
# write(fd</dev/uinput>, "...", COUNT) = RET — the economy shape,
# captured here with fd and count (the frame size names the frame:
# 144 is a down frame, 96 a lift).
_RE_WRITE = re.compile(
    r"^write\((\d+)(?:<[^>]*>)?,.*,\s*(\d+)\)\s*=\s*(-?\d+)\s*$"
)

# The pin tables, uname-keyed by kernel line, one entry per line
# carrying this battery's six banded quantities (median, band —
# both in MICROSECONDS): "press", "release", "wake", "decision",
# "write", "deliver". Day one: the table is EMPTY (the
# calibration-open law in the module docstring) — the first green
# run's logged readings are the pins, and every future entry must
# name its own provenance in its comment (a measured reading from
# a green run, never a guess, never a widened band).
_LATENCY_TABLES: dict[str, dict[str, tuple[int, int]]] = {
    # THE CALIBRATION LAW'S OWN LESSON, ROUND 16: the CI fleet's
    # hourly load swings the absolute medians 2-4x (the 6.6
    # guest's press read 37, 45, 52, 69, then 143 us across five
    # green runs; the 7.0 seats' 19, 27, 38, 140, 194, then 211),
    # so the propagation rows' bands span the FLEET's observed
    # hourly swing — they are gross-regression sentinels (a move
    # past the fleet's own envelope trips them), while the FINE
    # drift signal rides the quantities that never swung on any
    # leg, any round: write (19..31 us), closure (1..2 us),
    # deliver (-4..48 us). THE WAKE IS BIMODAL BY THE LOOP'S OWN
    # SHAPE (a blocked poll wakes at ~150-190 us, a ring already
    # readable when the poll re-enters answers at ~3 us — the
    # median names which mode the run caught, and the band spans
    # both). Provenance: the green supermassive and e2e runs of
    # 2026-12-21 (rounds 10-16, the day's readings lines in their
    # logs; the deliver slice crosses zero by design — the kernel
    # stamps the frame's admission INSIDE the write, before the
    # write returns).
    # THE PIN TABLE'S HONEST SHAPE (the round-17 lesson): the CI
    # fleet's hourly load swings the absolute medians 19..217 us
    # across one day's green runs (the press row bit three times,
    # each bite a swing, not a regression), so only the quantities
    # that NEVER swung on any leg any round are pinned — write
    # (19..31 us), deliver (-4..48 us), closure (1..2 us) — and the
    # fleet-swung medians (press, release, wake, decision) publish
    # their readings every push, unpinned until a calmer envelope.
    # The wake is bimodal by the loop's own shape (a blocked poll
    # wakes at ~150-190 us, a ring already readable answers at
    # ~3 us). Provenance: the green runs of 2026-12-21, rounds
    # 10-17, the day's readings lines in their logs.
    # THE FIRST-SWING AMENDMENT (2026-12-22, night-frontier-Z11):
    # the round-17 claim above met its first exception — the 6.8
    # leg's e2e round read write median 51 us (max 98) against the
    # band 13..33, the red named the push it moved, and the whole
    # window rode elevated with it (press 91, release 116, decision
    # 562): the seat-load signature, not a code move. The failed
    # job's re-run on the same commit judged green — the next run's
    # verdict was the arbiter that day — a human click; since
    # night-frontier-Z16 (move 1) the straced window samples the seat
    # and the arbiter is a law (sm_seatload.py: a calm red never
    # re-samples, an elevated red re-samples under a calm gate), and
    # the band stays (a pin is never widened by a red). What the
    # finding buys the reader: a write
    # red with the propagation medians calm is still the regression
    # shape; a write red with the whole window elevated is a
    # seat-load day.
    # THE GUEST-SEAT SWING (2026-12-24, night-cybergym-8's triage):
    # the write row's swing-immunity met its second exception, and
    # this one a single arbiter re-run could not clear. The e2e
    # archive's-head leg (the 7.0 KVM GUEST seat — the strace window
    # runs INSIDE the VM) read write 49 us (max 92) then 39 us
    # (max 98) on two runs TWENTY-THREE minutes apart, both red
    # against the 25 pin — while the byte-identical binary had read
    # 29 us (max 87) GREEN on the same leg at 09:52 (86d3c77's
    # push), the same resolved image 7.0.0-56-generic every time,
    # and the same hour's bare-metal 7.0 seat (the chaos lane's
    # arbiter re-run) read calm and judged green. Same artifact,
    # same kernel, a 20 us median swing inside three hours: on the
    # guest seat the straced median rides the tracer's stop
    # overhead, whose tail (max 87..98) is fat in EVERY run — green
    # or red — and whose median flips with the seat's hourly
    # envelope, the fleet law the round-17 rows already name. The
    # pin stays (a red never widens it); two runs inside one
    # twenty-three-minute window are one finding, not two; the runs
    # a later window carries arbitrate. What the finding buys the
    # reader: a write red on THIS leg, propagation rows calm, a
    # same-artifact green control hours apart — is the guest seat's
    # envelope, not a code move.
    # THE POPULATION CALIBRATION (2026-12-30, night-cybermaster-2).
    # The claim every paragraph above rode - write as a quantity
    # that never swung - is dead by a day of logged readings: SIXTY
    # calm-witness write medians (the latency ledger's dated tables,
    # 2026-12-21..30, plus the two failed seats of the 92da057
    # window), every one on bytes the all-green windows proved, read
    # 18..66 us with a median of 43.5 and a sigma of 11.4 - and 51 of
    # the 60 (85 percent) sat OUTSIDE the band of the line they were
    # read on (top edges 33..40). The pins were the calmest day's
    # floor baked as a fine drift signal; the fleet's envelope is
    # three times wider, so the row read red on one to three seats
    # of every push for a day. This is the retune the ledger's own
    # law names - a calibration rides LOGGED READINGS with their
    # provenance, never a red - and the owner approved it: pin 44
    # (the population's median, itself a logged reading), band 35
    # (three sigma, rounded up): 9..79 on every pinned line, pooled
    # because the per-line medians (40..51 over 6..16 readings each)
    # sit inside the population's own sampling noise. What it keeps:
    # the row stays the GROSS-regression sentinel - a tracer-mediated
    # write at or past 80 us (near twice the fleet's median) is red
    # the push it lands, a reading under 9 us is an instrument no
    # longer seeing the write. What it costs, stated: a drift inside
    # the envelope - tens of microseconds of kernel work - is not
    # this row's to catch; the tracer-mediated duration carries the
    # host's scheduling first (the ledger's blind-spot finding), and
    # the fine signal waits on the cheap-syscall tracer baseline the
    # ledger names (the ring is an mmap'd ringbuf polled by fd - no
    # per-iteration syscall rides the trace to baseline against
    # today). EVALUATED AND REFUSED: centering the band per window on
    # the instrument's own reading (the straced-against-untraced
    # press contrast). The 23 individually logged pairs read r =
    # 0.81 - the physics is real, the same host handoffs inflate
    # both - but the fitted line's residuals span -11..+20 us, a
    # tenth to a third tighter at the price of a one-day, 23-pair
    # model whose slope the naive handoff count does not predict.
    # Marginal gain, real model risk: refused. The arbiter is
    # untouched - non-widening, a calm red never re-sampled, an
    # elevated red re-sampled under the calm gate. The deliver
    # entries are the day-one pins, unchanged (their ten logged
    # readings, 2..7 us, sit inside every line's band).
    # The dry-run replays the whole logged population through this
    # table and the real arbiter (scripts/dev/dryrun-seatload.py,
    # the population replay): every logged reading in band, the
    # gross regressions red, the old bands' refusal of the
    # population pinned as the cause.
    "7.0": {
        "write": (44, 35), "deliver": (22, 30),
    },
    "6.8": {
        "write": (44, 35), "deliver": (14, 25),
    },
    "6.6": {
        "write": (44, 35), "deliver": (20, 30),
    },
    # The RT leg's first run (2026-12-22, night-frontier-Z10 row
    # B, the readings line in its log): write 26 us, deliver
    # -2 us, closure 1 us — the same pinned quantities the
    # plain lines pin (press 35, release 46, wake 142, decision
    # 418 us publish unpinned, the fleet-swing discipline; the
    # RT scheduler's own wake shape stays the published
    # observation it is). Bands mirror the 7.0 entry's. The write
    # entry is the population calibration's since
    # night-cybermaster-2 (the comment above the 7.0 entry).
    "6.12-rt": {
        "write": (44, 35), "deliver": (-2, 30),
    },
    # The current mainline witness (night-cybergym-1's re-bake,
    # 2026-12-22): the line's first run read write 36 us
    # (night-masterzen-1/2, the day's readings line) — and the leg's
    # calm-day shape has since settled to the plain lines' own
    # floor: 23 us on the night-cybergym-1 push (19:08, the readings
    # line) and 23 again on the arbiter re-run — a repeated
    # reading, the seat's shape, not noise (26 in between, the
    # fleet's own swing). The pin followed the repeated measured
    # reading; the day-one 36 stays the named history. A loaded day
    # above the band is the round-17 finding's own shape: the
    # arbiter re-run judges it. Since night-cybermaster-2 the write
    # entry is the population calibration's (the comment above the
    # 7.0 entry); this history stays as the record of the re-bake.
    "7.4": {
        "write": (44, 35), "deliver": (0, 30),
    },
}

# The closure row's labeled engineering band: the two independent
# offset samples (one at the press, one at the frame) span a few
# milliseconds of one record's life; their agreement within 250 us
# is an engineering band, stated as one, never a law — an NTP step
# or a hard slew between the samples breaks it red with both
# offsets named, and that red is the environment's own finding.
_CLOSURE_TOL_US = 250

_DAY_US = 86_400_000_000
_HALF_DAY_US = _DAY_US // 2


def _clock_pair() -> tuple[int, int]:
    """(realtime, monotonic) in whole microseconds, one reading of
    each, taken as close together as the interpreter allows — the
    bridge sample every kernel-domain row below rides."""
    rt = time.clock_gettime_ns(time.CLOCK_REALTIME)
    mono = time.clock_gettime_ns(time.CLOCK_MONOTONIC)
    return rt // 1000, mono // 1000


def _rt_full(stamp_us_of_day: int, rt_now_us: int) -> int:
    """A -tt stamp (microseconds of the day) lifted onto the full
    realtime scale using the battery's own now: the day base is the
    now's own, and a stamp landing half a day away rides the
    neighboring day instead (a window never spans twelve hours; a
    midnight crossing is named by the wrap, not broken by it)."""
    base = rt_now_us - rt_now_us % _DAY_US
    full = base + stamp_us_of_day
    while full - rt_now_us > _HALF_DAY_US:
        full -= _DAY_US
    while rt_now_us - full > _HALF_DAY_US:
        full += _DAY_US
    return full


def _split_line(raw: str) -> tuple[int | None, int | None, str]:
    """One strace line split into (stamp microseconds-of-day,
    duration microseconds, the bare line the economy regexes know).
    Both prefix orders are lifted — the time may lead the pid or
    the pid may lead the time (this tracer's printleader prints
    the pid first, the -tt time second — the seventh CI round's
    own finding: every line was stampless under a time-first
    assumption). Lines without a stamp anywhere (the tracer's own
    bookkeeping markers) parse with both captures None — the
    parser stays honest about what it saw rather than guessing a
    shape."""
    stamp_us: int | None = None

    def _lift_ts(text: str) -> tuple[int | None, str]:
        m = _RE_TT_PREFIX.match(text)
        if m is None:
            return None, text
        h, mi, s, us = (int(g) for g in m.groups())
        return ((h * 60 + mi) * 60 + s) * 1_000_000 + us, text[m.end():]

    stamp_us, raw = _lift_ts(raw)
    if stamp_us is None:
        mp = _RE_PID_PREFIX.match(raw)
        if mp is not None:
            rest = raw[mp.end():]
            stamp_us, rest = _lift_ts(rest)
            if stamp_us is not None:
                raw = rest
    dur_us: int | None = None
    m = _RE_T_SUFFIX.search(raw)
    if m is not None:
        dur_us = round(float(m.group(1)) * 1_000_000)
        raw = raw[: m.start()] + raw[m.end():]
    return stamp_us, dur_us, _strip_pid(raw)


class _UsReader:
    """A raw evdev reader that keeps the kernel's own MICROSECOND
    stamps — pr_click's EvdevReader counts whole milliseconds for
    its gap rows; this lane's quantities are microseconds, so the
    reader is this lane's own (the wire ABI itself is pr_click's
    INPUT_EVENT, single-sourced from there).

    The client's clock, set at open: the kernel's evdev client
    defaults to INPUT_CLK_REAL (drivers/input/evdev.c — the
    kzalloc'd client carries clk_type 0, and input.h's first enum
    IS CLK_REAL), so a reader that never says which clock it
    wants receives CLOCK_REALTIME stamps — every estate reader
    before this one only ever compared stamps to stamps, so the
    default never bit. This lane compares stamps against the
    battery's own monotonic clock, so the reader states its clock
    the way it states its flags: EVIOCSCLOCKID(CLOCK_MONOTONIC),
    the kernel's own per-client clock switch, and a refusal (the
    named errno) rather than a silent domain guess if the ioctl
    will not hold."""

    # EVIOCSCLOCKID — _IOW('E', 0xa0, int), linux/input.h's own
    # line ("Set clockid to be used for timestamps"); the nr is
    # 0xa0, read from the header and quoted here, because 0x01 is
    # EVIOCGVERSION's nr and a from-memory guess at this number is
    # exactly how the second CI round died (the kernel answered
    # the unknown ioctl with EINVAL — the pr_inject lesson, "the
    # ABI is read from the header, not from memory", relearned).
    # The ioctl takes the clockid the CLIENT's stamps should ride.
    EVIOCSCLOCKID = 0x400445A0
    CLOCK_MONOTONIC = 1

    def __init__(self, node: str) -> None:
        self.fd = os.open(node, os.O_RDONLY | os.O_NONBLOCK)
        self.events: list[tuple[int, int, int, int]] = []
        try:
            fcntl.ioctl(
                self.fd, self.EVIOCSCLOCKID,
                struct.pack("i", self.CLOCK_MONOTONIC),
            )
        except OSError as exc:
            os.close(self.fd)
            self.fd = None
            raise RuntimeError(
                f"EVIOCSCLOCKID(CLOCK_MONOTONIC) refused on {node}: "
                f"{exc} — the reader will not guess its stamp domain"
            ) from exc

    def close(self) -> None:
        if self.fd is not None:
            os.close(self.fd)
            self.fd = None

    def _drain(self) -> None:
        while True:
            try:
                chunk = os.read(self.fd, 4096)
            except BlockingIOError:
                return
            if not chunk:
                return
            for off in range(0, len(chunk) - INPUT_EVENT.size + 1,
                             INPUT_EVENT.size):
                sec, usec, etype, code, value = INPUT_EVENT.unpack_from(
                    chunk, off
                )
                self.events.append(
                    (sec * 1_000_000 + usec, etype, code, value)
                )

    def collect(self, window_s: float) -> None:
        """Drain whatever lands inside the window (the settle
        lane); the stamps ride the events themselves."""
        deadline = time.monotonic() + window_s
        while True:
            remaining = deadline - time.monotonic()
            if remaining <= 0:
                return
            ready, _, _ = select.select([self.fd], [], [], remaining)
            if not ready:
                return
            self._drain()

    def collect_until(self, predicate, timeout_s: float) -> bool:
        """Drain until the predicate (over this reader's own event
        list) holds, or the timeout does — True only on the
        predicate, so a missing frame is a named fail, never a
        silent empty window."""
        deadline = time.monotonic() + timeout_s
        while True:
            self._drain()
            if predicate(self.events):
                return True
            remaining = deadline - time.monotonic()
            if remaining <= 0:
                return False
            select.select([self.fd], [], [], min(remaining, 0.05))

    def key_at(self, n0: int, code: int, value: int) -> int | None:
        """The kernel's own stamp of the first (EV_KEY, code, value)
        at or after event INDEX `n0` — the press (or release)
        moment on the wire the input core itself stamped. The floor
        is the reader's own event COUNT, the pr_click idiom (the
        click battery's `start = len(reader.events)` before every
        stimulus): position rides the buffer's own order, never the
        stamp's domain — a same-key event from an earlier round can
        never satisfy a new round's wait."""
        for idx in range(n0, len(self.events)):
            _, etype, ecode, evalue = self.events[idx]
            if etype == EV_KEY and ecode == code and evalue == value:
                return self.events[idx][0]
        return None

    def frames(self, n0: int = 0):
        """The node's events as SYN-closed frames, each yielding
        (the closing SYN's stamp, the frame's events, the device's
        CURRENT SLOT at the frame) — frames whose first event rides
        at or after index `n0` only (the round's own floor; a frame
        that spans the floor belongs to the earlier round). Two
        kernel laws shape this: the input core drops no-op ABS
        values on the wire (input_handle_abs_event — a repeated
        slot or position is INPUT_IGNORE_EVENT; the click battery's
        own finding, "the kernel's no-op axis drop erases the slot
        and position events"), so a frame may carry NO slot event
        of its own — its slot is the one the device still holds.
        The carried slot is therefore tracked from the STREAM'S
        OWN START (index 0), never from the floor: a mid-stream
        frame's slot may have been set by a frame an earlier
        round wrote, and restarting the machine at the floor would
        lose it (the sixth CI round's own finding)."""
        slot = 0
        frame: list[tuple[int, int, int]] = []
        first = 0
        for idx, (stamp, etype, code, value) in enumerate(self.events):
            if etype == EV_SYN and code == SYN_REPORT:
                if first >= n0:
                    yield stamp, frame, slot
                frame = []
                first = idx + 1
            else:
                if (etype, code) == (EV_ABS, ABS_MT_SLOT):
                    slot = value
                frame.append((etype, code, value))


def _down_frame(reader: _UsReader, slot: int, n0: int) -> int | None:
    """The down-frame stamp (microseconds, the closing SYN) for
    `slot` among the frames assembled from event index `n0` on: a
    frame with a live tracking id (>= 0) while the device's
    current slot — carried across frames, the kernel's own MT
    state machine — is `slot`. The tracking id is the frame's
    identity anchor (the click battery's own law: the id pair is
    the rhythm axis that always changes; the slot event itself
    may be dropped from the wire as a no-op when it repeats the
    device's current slot)."""
    for stamp, frame, current in reader.frames(n0):
        if current != slot:
            continue
        ids = [v for (t, c, v) in frame
               if (t, c) == (EV_ABS, ABS_MT_TRACKING_ID)]
        if ids and ids[0] >= 0:
            return stamp
    return None


def _lift_frame(reader: _UsReader, slot: int, n0: int) -> int | None:
    """The lift-frame stamp for `slot` among the frames assembled
    from event index `n0` on: the inactive marker (-1) on the
    tracking id while the device's current slot is `slot` — the
    hold bubble's keyup half on the wire."""
    for stamp, frame, current in reader.frames(n0):
        if current != slot:
            continue
        ids = [v for (t, c, v) in frame
               if (t, c) == (EV_ABS, ABS_MT_TRACKING_ID)]
        if ids and ids[0] < 0:
            return stamp
    return None


def _summarize(reader: _UsReader, limit: int = 6) -> str:
    """The reader's own last events, the failure detail's evidence
    — a red row names what the wire carried, never a bare
    'missing' (the estate's own summarize idiom)."""
    tail = reader.events[-limit:]
    shown = ", ".join(f"({t:#04x},{c},{v})@{s}" for (s, t, c, v) in tail)
    return f"{len(reader.events)} events buffered; tail: {shown or '(empty)'}"


# EVIOCGNAME(len) — _IOC(_IOC_READ, 'E', 0x06, len), linux/input.h's
# own line; the nr and shape are quoted from the header, the
# lesson twice learned this landing.
_EVIOCGNAME_256 = (2 << 30) | (256 << 16) | (0x45 << 8) | 0x06


def _fd_device_name(fd: int | None) -> str:
    """The device's own name, read THROUGH the fd itself — the
    node find's own witness (a name from /proc is a claim; a name
    through the open fd is the device answering)."""
    if fd is None:
        return "(fd closed)"
    import fcntl

    try:
        name = bytearray(256)
        fcntl.ioctl(fd, _EVIOCGNAME_256, name, True)
        return name.split(b"\x00")[0].decode("utf-8", "replace")
    except OSError as exc:
        return f"(EVIOCGNAME refused: {exc})"


def _uinput_echo(injector: UinputKeyboard) -> str:
    """The injector's own /dev/uinput fd is readable back (uinput's
    handler queues every event it passes — uinput_dev_event, the
    read buffer the writer itself can drain). Reading the echo at
    failure time answers the one question a dead evdev client
    cannot: did the events flow through the input core at all?"""
    if injector.fd is None:
        return "(the injector's fd is closed)"
    try:
        chunk = os.read(injector.fd, 96)
    except BlockingIOError:
        return "silent (no echo queued on the uinput fd)"
    except OSError as exc:
        return f"unreadable ({exc})"
    if not chunk:
        return "silent (no echo queued on the uinput fd)"
    shown = []
    for off in range(0, len(chunk) - INPUT_EVENT.size + 1,
                     INPUT_EVENT.size):
        _s, _u, etype, code, value = INPUT_EVENT.unpack_from(chunk, off)
        shown.append(f"({etype:#04x},{code},{value})")
    return f"{len(shown)} echoed events: {' '.join(shown)}"


def _device_map() -> str:
    """The seat's whole input device map at failure time — the
    honest dump a red row carries when the wire's own witness is
    empty."""
    try:
        text = open("/proc/bus/input/devices", encoding="utf-8").read()
    except OSError as exc:
        return f"(unreadable: {exc})"
    return "; ".join(line.strip() for line in text.splitlines() if line)


# One ladder record: the letter's press (and the hold bubble's
# release) with every stamp the chain's rows read — the battery's
# own two clock-domain samples and the kernel's two wire stamps.
class _Press:
    def __init__(self, letter: str, slot: int) -> None:
        self.letter = letter
        self.slot = slot
        self.b0_rt = self.b0_mono = 0
        self.b1_rt = self.b1_mono = 0
        self.c0_rt = self.c0_mono = 0
        self.t_key = 0        # the keyboard node's keydown stamp (us)
        self.t_frame = 0      # the touchscreen's down-frame stamp (us)
        self.r0_rt = self.r0_mono = 0
        self.r1_rt = self.r1_mono = 0
        self.t_keyup = 0      # the hold bubble's keyup stamp (us)
        self.t_lift = 0       # the hold bubble's lift-frame stamp (us)

    @property
    def off_press(self) -> int:
        """The bridge offset sampled across the press bracket (the
        two samples averaged — the slew inside one bracket's few
        hundred microseconds is below the stamp's own floor)."""
        rt = (self.b0_rt + self.b1_rt) // 2
        mono = (self.b0_mono + self.b1_mono) // 2
        return rt - mono

    @property
    def off_collect(self) -> int:
        """The bridge offset sampled when the frame landed — an
        independent reading of the same offset, microseconds to a
        few milliseconds after the press's own sample."""
        return self.c0_rt - self.c0_mono

    @property
    def local_drift(self) -> int:
        """The offset's own movement across the press bracket —
        the local slew witness, published per record."""
        return abs((self.b1_rt - self.b1_mono) - (self.b0_rt - self.b0_mono))


def _run_ladder(led: Ledger, injector: UinputKeyboard, kb: _UsReader,
                touch: _UsReader, fast_phase: bool) -> list[_Press]:
    """The paced ladder itself. Clean presses first (one record
    per wake — the pinned regime), then the hold bubble's
    press/release rounds (the release half), then — only where the
    caller asked — the fast phase (the coalescing shape, observed
    never pinned). Every press is bracketed by two clock-domain
    samples; the frame's landing takes its own; the wire is the
    witness throughout (no stdout lane rides this ladder)."""
    records: list[_Press] = []
    # The pre-drain: anything queued on either node before the
    # ladder begins is stale by construction and must never sit in
    # a wait's window.
    kb.collect(0.05)
    touch.collect(0.05)
    for letter, code, slot in _LADDER:
        rec = _Press(letter, slot)
        # The defensive release before every press: the kernel's
        # key state is DEVICE state (input_get_disposition passes a
        # press only when the key reads UP — a second press of a
        # stuck-down key is INPUT_IGNORE_EVENT, silent at every
        # instrument), so a release of whatever an earlier battery
        # left down clears it first; a release of an up key is the
        # kernel's own no-op. The press that follows always flows.
        injector.release(code)
        n0 = len(kb.events)
        m0 = len(touch.events)
        rec.b0_rt, rec.b0_mono = _clock_pair()
        injector.press(code)
        rec.b1_rt, rec.b1_mono = _clock_pair()
        # Order-based waits throughout, the pr_click idiom (the
        # click battery's own `start = len(reader.events)` before
        # every stimulus): the floor is the reader's own event
        # COUNT, never the stamp's domain — an old round's same-key
        # event cannot satisfy a new round's wait, and no clock
        # assumption rides the matching.
        kb.collect_until(
            lambda ev: kb.key_at(n0, code, 1) is not None,
            _FRAME_TIMEOUT_S,
        )
        kb.collect(_SETTLE_S * 0.1)
        rec.t_key = kb.key_at(n0, code, 1) or 0
        if rec.t_key == 0:
            led.fail_row(
                "the ladder's press lands on the keyboard wire",
                f"the keyboard node never carried {letter}'s (KEY, {code}, "
                f"1) past index {n0} within {_FRAME_TIMEOUT_S:.0f} s — "
                f"keyboard: {_summarize(kb)}; the reader's own device: "
                f"{_fd_device_name(kb.fd)}; the injector's uinput echo: "
                f"{_uinput_echo(injector)}; the device map: "
                f"{_device_map()}",
            )
            return records
        if not touch.collect_until(
            lambda ev: _down_frame(touch, slot, m0) is not None,
            _FRAME_TIMEOUT_S,
        ):
            led.fail_row(
                "the ladder's press lands on the touchscreen wire",
                f"{letter}'s down frame (slot {slot}) never landed past "
                f"index {m0} within {_FRAME_TIMEOUT_S:.0f} s — "
                f"touchscreen: {_summarize(touch)}",
            )
            return records
        rec.c0_rt, rec.c0_mono = _clock_pair()
        rec.t_frame = _down_frame(touch, slot, m0) or 0
        records.append(rec)
        injector.release(code)
        time.sleep(_CLEAN_GAP_S)

    # The hold bubble's release rounds: the keyup-to-lift half.
    for _ in range(3):
        rec = _Press(_HOLD_LETTER, _HOLD_SLOT)
        # The same defensive release (the hold letter's own state
        # is cleared by each round's trailing release, but the
        # battery never assumes an earlier battery's hygiene).
        injector.release(_HOLD_CODE)
        n0 = len(kb.events)
        m0 = len(touch.events)
        rec.b0_rt, rec.b0_mono = _clock_pair()
        injector.press(_HOLD_CODE)
        rec.b1_rt, rec.b1_mono = _clock_pair()
        kb.collect_until(
            lambda ev: kb.key_at(n0, _HOLD_CODE, 1) is not None,
            _FRAME_TIMEOUT_S,
        )
        kb.collect(_SETTLE_S * 0.1)
        rec.t_key = kb.key_at(n0, _HOLD_CODE, 1) or 0
        if rec.t_key == 0:
            led.fail_row(
                "the hold round's press lands on the keyboard wire",
                f"the hold bubble's keydown never landed past index {n0} — "
                f"keyboard: {_summarize(kb)}; the reader's own device: "
                f"{_fd_device_name(kb.fd)}; the injector's uinput echo: "
                f"{_uinput_echo(injector)}",
            )
            return records
        if not touch.collect_until(
            lambda ev: _down_frame(touch, _HOLD_SLOT, m0) is not None,
            _FRAME_TIMEOUT_S,
        ):
            led.fail_row(
                "the hold round's press lands on the touchscreen wire",
                f"the hold bubble's down frame never landed past index "
                f"{m0} — touchscreen: {_summarize(touch)}",
            )
            return records
        rec.c0_rt, rec.c0_mono = _clock_pair()
        rec.t_frame = _down_frame(touch, _HOLD_SLOT, m0) or 0
        time.sleep(_HOLD_S)
        r_n0 = len(kb.events)
        rec.r0_rt, rec.r0_mono = _clock_pair()
        injector.release(_HOLD_CODE)
        rec.r1_rt, rec.r1_mono = _clock_pair()
        kb.collect_until(
            lambda ev: kb.key_at(r_n0, _HOLD_CODE, 0) is not None,
            _FRAME_TIMEOUT_S,
        )
        kb.collect(_SETTLE_S * 0.1)
        rec.t_keyup = kb.key_at(r_n0, _HOLD_CODE, 0) or 0
        if rec.t_keyup == 0:
            led.fail_row(
                "the hold round's release lands on the keyboard wire",
                f"the hold bubble's keyup never landed past index {r_n0} — "
                f"keyboard: {_summarize(kb)}",
            )
            return records
        if not touch.collect_until(
            lambda ev: _lift_frame(touch, _HOLD_SLOT, m0) is not None,
            _FRAME_TIMEOUT_S,
        ):
            led.fail_row(
                "the hold round's release lands on the touchscreen wire",
                f"the hold bubble's lift frame never landed past index "
                f"{m0} — touchscreen: {_summarize(touch)}",
            )
            return records
        # The lift's own stamp — the release chain's far endpoint.
        # (The ninth round's own finding: the wait was here, the
        # frames were landing, and the extraction was missing — every
        # hold record shipped with t_lift 0 and the release row had
        # nothing to judge. The wait and the read are one motion.)
        rec.t_lift = _lift_frame(touch, _HOLD_SLOT, m0) or 0
        records.append(rec)
        time.sleep(_CLEAN_GAP_S)

    if fast_phase:
        # The coalescing shape: presses paced at 100 ms — records
        # share wakes, the observation lane's own shape. No
        # brackets, no pins: the trace's poll/write ratio carries
        # the observation. The keyboard node drains mid-phase so
        # its own 64-event client buffer never fills.
        for idx, (letter, code, slot) in enumerate(_LADDER[:5] * 2):
            injector.press(code)
            time.sleep(_FAST_GAP_S)
            injector.release(code)
            if (idx + 1) % 5 == 0:
                kb.collect(0.02)
        time.sleep(_SETTLE_S)
        touch.collect(_SETTLE_S)
        kb.collect(_SETTLE_S)
    return records


def _parse_trace(path: str, rt_now_us: int) -> tuple[dict | None, str]:
    """The tracer's own log, lifted onto the battery's clock scale:
    the touchscreen fd, every completed syscall's stamp (full
    realtime microseconds) and duration, the poll returns, and the
    down-frame writes (144 B) the chain pairs against. Returns
    (facts, "") or (None, the named reason)."""
    try:
        with open(path, encoding="utf-8", errors="replace") as fh:
            raw_lines = fh.read().splitlines()
    except OSError as exc:
        return None, f"the strace output never landed: {exc}"
    if not raw_lines:
        return None, "the strace output is empty — the trace never started"

    lines: list[str] = []
    stamps: list[int | None] = []
    durs: list[int | None] = []
    for raw in raw_lines:
        stamp_us, dur_us, bare = _split_line(raw)
        if stamp_us is None:
            # The tracer's own bookkeeping lines (the attach and
            # exit markers) carry no stamp and no syscall — they
            # ride the log, never the parse.
            continue
        stamps.append(_rt_full(stamp_us, rt_now_us))
        durs.append(dur_us)
        lines.append(bare)
    if not lines:
        return None, (
            "no trace line carried a -tt stamp — the tracer's own "
            f"first words: {raw_lines[:3]!r}"
        )

    touch_fd, why = _find_touch_fd(lines)
    if touch_fd is None:
        return None, why

    polls: list[int] = []
    down_writes: list[dict] = []
    for idx, line in enumerate(lines):
        if _RE_UNFINISHED.search(line):
            # An interleaved entry half: its stamp is the syscall's
            # ENTRY moment, never a return — counting it would name
            # the wait itself as the wake. The resumed half carries
            # the return.
            continue
        if _RE_POLL.match(line):
            if stamps[idx] is not None and durs[idx] is not None:
                # The poll's own (ENTRY stamp, duration) pair: the
                # -tt stamp is the moment the syscall was ENTERED
                # (the eleventh round's own finding — the wake
                # read -500 ms under a return-stamp assumption:
                # the poll entered at the previous round's loop
                # end and blocked through the clean gap), so the
                # WAKE moment — when the record arrived — is the
                # entry plus the block's own duration.
                polls.append((stamps[idx], durs[idx]))
            continue
        m = _RE_WRITE.match(line)
        if m is None or int(m.group(1)) != touch_fd:
            if "<... write resumed>" in line:
                return None, (
                    "the trace interleaved a write across two lines — "
                    "the parser refuses to guess a split frame's bytes "
                    "(a single-threaded player never produces this "
                    "shape; a red here names a tracee that grew threads)"
                )
            continue
        count, ret = int(m.group(2)), int(m.group(3))
        if count != ret:
            return None, (
                f"a touchscreen write of {count} B returned {ret} B — "
                "a partial write on the device fd"
            )
        if count == _DOWN_FRAME_BYTES and stamps[idx] is not None:
            if durs[idx] is None:
                return None, (
                    "a down-frame write carried no -T duration — the "
                    "tracer was not spawned with the battery's own flags"
                )
            down_writes.append(
                {"ts": stamps[idx], "dur": durs[idx]}
            )
    if not polls:
        return None, "no completed poll return ever rode the trace"
    if not down_writes:
        return None, "no down-frame write ever rode the touchscreen fd"
    facts = {
        "touch_fd": touch_fd,
        "polls": polls,
        "down_writes": down_writes,
    }
    return facts, ""


def _pair_writes(records: list, down_writes: list[dict],
                 tol_us: int) -> list[tuple]:
    """The time-anchored pairing (the tenth round's own finding):
    the straced player drains the ring's BACKLOG before the
    ladder's first press (the earlier batteries' records ride in),
    so the trace's first down-writes belong to the backlog — an
    index pairing maps record 0 to a write that happened before
    its own press (the first green run's readings printed wake
    -499843 us: the backlog's last write minus this record's
    press, one clean gap apart). The honest anchor is TIME: a
    record's write is the first down-write whose ENTRY follows the
    record's own keydown on the wire (a write cannot precede the
    record that caused it), each write consumed once, in order."""
    paired: list[tuple] = []
    cursor = 0
    for rec in records:
        anchor_rt = rec.t_key + rec.off_press
        while cursor < len(down_writes) and (
            # The -tt stamp is the syscall's ENTRY moment (the
            # eleventh round's finding) — and a write cannot
            # precede the record that caused it.
            down_writes[cursor]["ts"]
            < anchor_rt - tol_us
        ):
            cursor += 1
        if cursor >= len(down_writes):
            break
        paired.append((rec, down_writes[cursor]))
        cursor += 1
    return paired


def _median(samples: list[int]) -> int:
    return int(statistics.median(samples))


def _judge(led: Ledger, row: str, what: str, samples: list[int],
           line: str) -> int | None:
    """One banded quantity against its pin table: the median judged
    (the max and the count ride the detail — the median is the
    pinned quantity, the outlier's honesty is the observed lane).
    The empty table is the calibration-open day: the reading
    publishes itself and passes; a table that carries any pin but
    not this line's is the forcing row's own red (the Z5 law), and
    the drift past the band is red the push it moves."""
    if not samples:
        led.fail_row(f"the {what} row has its samples",
                     "the ladder produced no records to judge — an "
                     "instrument failure, not a latency finding")
        return None
    med = _median(samples)
    top = max(samples)
    table = _LATENCY_TABLES.get(line)
    if table is None:
        if _LATENCY_TABLES:
            led.fail_row(
                f"the {what} row pins this kernel line",
                f"kernel line {line} is NOT in the pin table while other "
                f"lines are — pin it from a measured green run with its "
                "provenance in the comment (the Z5 forcing law)",
            )
            return med
        led.pass_row(
            row,
            f"calibration-open day: the {what} median reads {med} us "
            f"(max {top} us over {len(samples)} records) — the first "
            "green reading is the pin, baked with its provenance; a "
            "drift past the band is red the push it moves",
        )
        return med
    entry = table.get(_TABLE_KEY[what])
    if entry is None:
        # A line may pin only the quantities whose seat variance
        # stayed tight (write, deliver, closure) and leave the
        # fleet-swung medians as published observations — the
        # reading prints, the band waits for a calmer envelope
        # (the round-17 lesson: the fleet's hourly load swung the
        # press median 19..217 us across one day's green runs; a
        # band wide enough for that envelope is theater).
        led.pass_row(
            row,
            f"the {what} median reads {med} us (max {top} us over "
            f"{len(samples)} records) — published every push; not "
            f"pinned on this line (the quantity's CI-seat variance "
            "spans the fleet's hourly swing, the band waits for a "
            "calmer envelope)",
        )
        return med
    pin, band = entry
    if not (pin - band <= med <= pin + band):
        led.fail_row(
            row,
            f"the {what} median reads {med} us (max {top} us over "
            f"{len(samples)} records) against the pin {pin} us "
            f"(band {pin - band}..{pin + band}) — the drift is named "
            "here the push it moved",
        )
        return med
    led.pass_row(
        row,
        f"the {what} median reads {med} us (max {top} us over "
        f"{len(samples)} records) against the pin {pin} us "
        f"(band {pin - band}..{pin + band}) — published every push "
        "on this leg",
    )
    return med


# The what-to-table-key lane (one spelling per row, single-sourced).
_TABLE_KEY = {
    "press propagation": "press",
    "release propagation": "release",
    "wake slice": "wake",
    "decision slice": "decision",
    "frame write cost": "write",
    "deliver slice": "deliver",
}


# ── The wake-seat witness (night-frontier-Z12) ────────────────────────────
#
# The latency physics' environment half, published as OBSERVATIONS
# (never pins — the same discipline the wake and decision medians ride):
# the seat's input IRQs, the injector's own CPU (the context the fentry
# body actually ran in — uinput's write path), the player's allowed
# CPUs, and the player's last-run CPU sampled against the injector's.
# The wake's bimodality (a blocked poll ~150-190 us, an
# already-readable ring ~3 us) gains its environment fact: whether the
# wake landed on the writer's own core or crossed cores. The per-wake
# CPU stamp inside the ring record is the parked deeper lane (the
# record's ABI, the owner's word).

_PLAYER_PID_SLOT = 1  # ebpf/src/main.rs control_slots::PLAYER_PID
_SEAT_SAMPLES = 8
_SEAT_SAMPLE_INTERVAL_S = 0.06


def _input_irqs(path: str = "/proc/interrupts") -> tuple[list[str], str]:
    """The seat's keyboard-ish IRQ rows from /proc/interrupts (names
    and the CPU columns' nonzero sums, the environment's own fact).
    ([], "") when the seat carries none — the honest note, not a
    refusal: a virtual-only seat (the guests) has no hardware
    keyboard IRQ; the injected path rides the writer's CPU."""
    rows: list[str] = []
    try:
        with open(path, encoding="utf-8") as fh:
            lines = fh.readlines()
    except OSError as exc:
        return [], f"{path} does not read: {exc}"
    for line in lines[1:]:
        name = line.split(":", 1)[0].strip()
        rest = line.split(":", 1)[1] if ":" in line else ""
        parts = rest.split()
        if len(parts) < 2:
            continue
        label = parts[-1]
        if any(mark in label.lower() for mark in ("i8042", "atkbd", "kbd", "keyboard", "serio")):
            counts = parts[:-1]
            total = sum(int(c) for c in counts if c.isdigit())
            rows.append(f"{name} {label} (total {total})")
    return rows, ""


def _cpu_allowed_list(pid: int) -> tuple[str | None, str]:
    """The player's allowed CPU list from its own status — the
    scheduler's seat for this player."""
    try:
        with open(f"/proc/{pid}/status", encoding="utf-8") as fh:
            for line in fh:
                if line.startswith("Cpus_allowed_list:"):
                    return line.split(":", 1)[1].strip(), ""
    except OSError as exc:
        return None, f"/proc/{pid}/status does not read: {exc}"
    return None, "the status carries no Cpus_allowed_list"


def _last_run_cpu(pid: int) -> tuple[int | None, str]:
    """The CPU of the player's LAST run (stat's processor field) —
    the wake's landing core, read after the fact."""
    try:
        with open(f"/proc/{pid}/stat", encoding="utf-8") as fh:
            stat = fh.read()
        fields = stat.rsplit(")", 1)[1].split()
        return int(fields[36]), ""  # field 39: the last-run processor
    except (OSError, IndexError, ValueError) as exc:
        return None, f"/proc/{pid}/stat does not parse: {exc}"


def _seat_rows(led: Ledger) -> None:
    """The wake-seat witness's rows (night-frontier-Z12): the
    environment half of the latency physics, observed and published.
    The player must be alive (the untraced window's own spawn)."""
    with Step(led, "the wake-seat witness (night-frontier-Z12)"):
        # The battery's own last-run CPU — the writer's context the
        # injector's presses (and the fentry body) ran in. Python's os
        # carries no sched_getcpu; the kernel's own stat field is the
        # honest lane.
        injector_cpu, cpu_why = _last_run_cpu(os.getpid())
        if injector_cpu is None:
            led.fail_row(
                "the injector's own CPU names the tap's context",
                f"/proc/self/stat does not parse: {cpu_why}",
            )
            return
        led.pass_row(
            "the injector's own CPU names the tap's context",
            f"cpu {injector_cpu} — the fentry body ran in this writer's "
            "context (uinput's write path); the wake's other end is "
            "named below",
        )

        rows, why = _input_irqs()
        if why:
            led.fail_row("the seat's input IRQs read", why)
        elif rows:
            led.info("the seat's input IRQs, observed", "; ".join(rows))
        else:
            led.info(
                "the seat's input IRQs, observed",
                "no hardware keyboard IRQ on this seat — the injected "
                "path rides the writer's CPU (uinput carries no IRQ); "
                "the observation names the seat's own shape",
            )

        pid, why = _read_control_slot(_PLAYER_PID_SLOT)
        if pid is None or pid <= 0:
            led.fail_row(
                "the player's pid reads for the seat rows",
                f"control slot {_PLAYER_PID_SLOT} read {pid!r}: {why}",
            )
            return
        allowed, why = _cpu_allowed_list(pid)
        if allowed is None:
            led.fail_row("the player's CPU affinity reads", why)
        else:
            led.info("the player's CPU affinity, observed",
                     f"pid {pid}: Cpus_allowed_list {allowed}")

        samples: list[int] = []
        reason = ""
        for _ in range(_SEAT_SAMPLES):
            cpu, why = _last_run_cpu(pid)
            if cpu is None:
                reason = why
                break
            samples.append(cpu)
            time.sleep(_SEAT_SAMPLE_INTERVAL_S)
        if reason:
            led.fail_row("the player's last-run CPU samples", reason)
        elif samples:
            same = sum(1 for cpu in samples if cpu == injector_cpu)
            led.info(
                "the wake-seat split, observed",
                f"{same} of {len(samples)} samples on the injector's cpu "
                f"{injector_cpu} (same-core surface), "
                f"{len(samples) - same} cross-core; the samples read "
                f"{sorted(set(samples))} — the wake's bimodality gains "
                "its environment half, published every push, unpinned",
            )


def _domain_rows(led: Ledger, records: list[_Press]) -> None:
    """The domain witness: every press's keyboard stamp must land
    inside the battery's own monotonic bracket around the injecting
    write (the stamp is taken by the kernel inside that very
    syscall, so a monotonic-domain stamp is inside by construction
    — and a kernel that changes its stamping clock, or a reader
    that misparses it, is red with the offset named)."""
    for rec in records:
        if not (rec.b0_mono <= rec.t_key <= rec.b1_mono):
            led.fail_row(
                "the tap's stamps ride the kernel's monotonic clock",
                f"{rec.letter}'s keydown stamp {rec.t_key} us landed "
                f"outside its bracket [{rec.b0_mono}, {rec.b1_mono}] — "
                "the input core's stamping clock moved, or the reader "
                "misparsed the wire; every kernel-domain row above "
                "stands on this witness",
            )
            return
    worst = max(rec.t_key - rec.b0_mono for rec in records)
    led.pass_row(
        "the tap's stamps ride the kernel's monotonic clock",
        f"every press's keydown stamp landed inside its own bracket "
        f"({len(records)} records, the widest bracket-to-stamp "
        f"{worst} us) — the kernel-domain rows' own witness, "
        "fail-able the day a kernel line changes its stamping clock",
    )


def _plant_config(led: Ledger, seat_env: list[str]) -> bool:
    """The battery-owned layout into the seat's own config home —
    the suspend battery's discipline, both directions."""
    config_home = None
    for token in seat_env:
        if token.startswith("XDG_CONFIG_HOME="):
            config_home = token.split("=", 1)[1]
            break
    if config_home is None:
        led.fail_row(
            "the latency row plants its own layout",
            "the seat env carries no XDG_CONFIG_HOME — the battery "
            "cannot plant its own layout",
        )
        return False
    planted_dir = os.path.join(config_home, "zenictra")
    os.makedirs(planted_dir, exist_ok=True)
    planted = os.path.join(planted_dir, "zenictra.toml")
    with open(planted, "w", encoding="utf-8") as fh:
        fh.write(_LATENCY_CONFIG)
    # The path-security law (night-masterzen-4): the battery obeys
    # the law it proves.
    os.chmod(planted, 0o600)
    user = seat_env[seat_env.index("-u") + 1] if "-u" in seat_env else "root"
    subprocess.run(["chown", "-R", user, config_home], check=True, timeout=15)
    return True


def _restore_config(seat_env: list[str]) -> None:
    """The engine's own contract layout back the way the seat found
    it — the render metrics after this battery ride the planted
    MASS_CONFIG row, and the shared seat's config home is theirs
    (the suspend battery's replant, verbatim in shape)."""
    try:
        config_home = None
        for token in seat_env:
            if token.startswith("XDG_CONFIG_HOME="):
                config_home = token.split("=", 1)[1]
                break
        if config_home is None:
            return
        import importlib.util

        engine_path = os.path.join(
            os.path.dirname(os.path.abspath(__file__)),
            "supermassive-test.py",
        )
        spec = importlib.util.spec_from_file_location(
            "supermassive_test", engine_path
        )
        if spec is None or spec.loader is None:
            return
        engine = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(engine)
        planted = os.path.join(config_home, "zenictra", "zenictra.toml")
        with open(planted, "w", encoding="utf-8") as fh:
            fh.write(engine.MASS_CONFIG)
        os.chmod(planted, 0o600)
        user = seat_env[seat_env.index("-u") + 1] if "-u" in seat_env \
            else "root"
        subprocess.run(["chown", "-R", user, config_home],
                       check=True, timeout=15)
    except (OSError, ValueError, ImportError) as exc:
        # The restore is the battery's own housekeeping, not a
        # verdict — but it must never be silent.
        print(f"note: the latency row's config restore: {exc}", flush=True)


def _spawn_player(led: Ledger, seat_env: list[str], binary: str,
                  strace: str | None):
    """One player spawn — bare, or under the tracer when the
    straced window asks — with the gate-on banner awaited (the
    _PlayerReader lane, the economy battery's own idiom)."""
    cmd = seat_env + [binary, "on"]
    if strace is not None:
        cmd = seat_env + [strace, "-f", "-y", "-tt", "-T",
                          "-e", f"trace={_TRACE_SET}",
                          "-o", _TRACE_PATH, binary, "on"]
    player = subprocess.Popen(
        cmd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT
    )
    assert player.stdout is not None
    reader = _PlayerReader(player.stdout.fileno())
    if not reader.gate_on_seen.wait(10):
        led.fail_row(
            "the player spawns for the latency window",
            f"the gate-on banner never arrived within 10 s; the "
            f"player's own words: {reader.snapshot()}",
        )
        player.kill()
        player.wait(timeout=5)
        return None, reader
    # night-cybergym-8: the black-hole birth's welcome is a bounded
    # one-shot startup animation (~2-3 s of 30 fps frames); this
    # lane's slices measure the QUIET player, so the window opens
    # after the landing line — not through the animation's render
    # bursts (the first CI run's write slices read the bursts' own
    # noise: a 48 us median against the 28 us pin).
    # night-cybergym-11: the landing marker is "the world stands" —
    # every opening's own line ends in it, whatever the sheet names.
    reader.landed_seen.wait(12)
    return player, reader


def _drain_player(seat_env: list[str], binary: str, player) -> None:
    """The drain rides the off verb (idempotent by contract); the
    trace is complete when strace exits with the player."""
    subprocess.run(seat_env + [binary, "off"], capture_output=True,
                   timeout=30)
    try:
        player.wait(timeout=10)
    except subprocess.TimeoutExpired:
        player.kill()
        player.wait(timeout=5)


def battery(led: Ledger, binary: str, user: str, seat_env: list[str],
            injector: UinputKeyboard) -> None:
    """The latency physics ledger: the gates, then the two windows
    (the plant/restore bracket rides every exit path)."""
    dropped_before = _read_dropped()
    strace = shutil.which("strace")
    if strace is None:
        led.fail_row(
            "the latency physics instrument resolves",
            "no strace on PATH — the decomposition window's "
            "instrument, not the tap, is missing (the lane stages "
            "it; its absence is an assembly bug, never a skip)",
        )
        return
    kb_node = _find_node("zenictra-proof-injector", timeout=10)
    if kb_node is None:
        led.fail_row(
            "the injector's own keyboard node resolves",
            "no zenictra-proof-injector device appeared in "
            "/proc/bus/input/devices within 10 s — the keyboard "
            "half of the kernel-domain witness is missing",
        )
        return
    led.pass_row(
        "the injector's own keyboard node resolves",
        f"{kb_node} — the battery's own injected keyboard, the "
        "press half's kernel-stamped endpoint",
    )
    if not _plant_config(led, seat_env):
        return
    # The plant is the battery's own contract with the seat: every
    # exit path from here restores the engine's contract layout
    # (the render metrics after this battery ride it).
    try:
        _windows(led, binary, user, seat_env, injector, strace, kb_node,
                 dropped_before)
    finally:
        _restore_config(seat_env)


def _windows(led: Ledger, binary: str, user: str, seat_env: list[str],
             injector: UinputKeyboard, strace: str, kb_node: str,
             dropped_before: tuple) -> None:
    """The two measurement windows and their rows (the battery's
    own body, separated from the plant/restore bracket so the
    restore rides every exit path)."""
    with Step(led, "the latency physics of one press"):
        # ── Window A: the untraced product numbers ────────────────
        press: list[int] = []
        release: list[int] = []
        player = None
        try:
            player, _reader = _spawn_player(led, seat_env, binary, None)
            if player is None:
                return
            touch_node = _find_node("zenictra-virtual-touchscreen",
                                    timeout=10)
            if touch_node is None:
                led.fail_row(
                    "the touchscreen node resolves for the clean window",
                    "no zenictra-virtual-touchscreen device appeared "
                    "within 10 s",
                )
                return
            kb = _UsReader(kb_node)
            touch = _UsReader(touch_node)
            # The node find's own witness: the device's name read
            # THROUGH the open fd must be the injector's — a name
            # from /proc is a claim, a name through the fd is the
            # device answering.
            kb_name = _fd_device_name(kb.fd)
            if "zenictra-proof-injector" not in kb_name:
                led.fail_row(
                    "the reader's own node is the injector",
                    f"the fd opened on {kb_node} answers as {kb_name!r} — "
                    "the node find resolved a device that is not the "
                    "injector; the rows below refuse to run",
                )
                kb.close()
                touch.close()
                return
            led.pass_row(
                "the reader's own node is the injector",
                f"the fd opened on {kb_node} answers as "
                f"{kb_name!r} — the node find's own witness",
            )
            try:
                records = _run_ladder(led, injector, kb, touch,
                                      fast_phase=False)
            finally:
                kb.close()
                touch.close()
            if len(records) < 9:
                return  # the ladder's own red rows already named it
            press = [r.t_frame - r.t_key for r in records]
            hold_recs = [r for r in records[-3:]]
            release = [r.t_lift - r.t_keyup for r in hold_recs
                       if r.t_lift and r.t_keyup]
            if not release:
                # The evidence the empty release list demands: the
                # hold rounds' own stamps, named (a release row with
                # no samples is an instrument finding, and the next
                # line must never crash on the emptiness).
                led.info(
                    "the hold rounds' own stamps, observed",
                    "; ".join(
                        f"{r.letter}: key {r.t_key}, frame {r.t_frame}, "
                        f"keyup {r.t_keyup}, lift {r.t_lift}"
                        for r in hold_recs
                    ) or "(no hold records at all — the ladder returned "
                    "early and the rows above named it)",
                )
            _domain_rows(led, records)
            # night-frontier-Z12: the wake-seat witness rides the
            # still-living untraced player — the environment half of
            # the physics the rows above just published.
            _seat_rows(led)
        finally:
            if player is not None:
                _drain_player(seat_env, binary, player)

        # ── Window B: the straced decomposition ────────────────────
        # The kernel line the pins ride (the single sm_drift
        # keying, RT-aware since night-frontier-Z10 row B: an RT
        # kernel is its own line, so a plain line's latency
        # pins never judge an RT seat).
        osrelease = ""
        try:
            with open("/proc/sys/kernel/osrelease", encoding="utf-8") as fh:
                osrelease = fh.read().strip()
        except OSError as exc:
            led.fail_row(
                "the latency rows read the kernel's own uname",
                f"/proc/sys/kernel/osrelease does not read: {exc}",
            )
            return
        line = _major_minor(osrelease)
        if line is None:
            led.fail_row(
                "the latency rows read the kernel's own uname",
                f"the osrelease {osrelease!r} does not parse as a "
                "kernel version",
            )
            return

        # The pin-table forcing row (the Z5 law, over this
        # battery's own table).
        if not _LATENCY_TABLES:
            led.info(
                "the pin table names this kernel line",
                f"calibration-open day one: the table is empty, this leg "
                f"({osrelease}, line {line}) publishes its readings as "
                "the pins' provenance lane; from the first baked pin "
                "forward an unpinned line is red as its own forcing row",
            )
        elif line not in _LATENCY_TABLES:
            led.fail_row(
                "the pin table names this kernel line",
                f"kernel {osrelease} (line {line}) is NOT in the latency "
                "pin table — pin it from a measured green run with its "
                "provenance in the comment, so the LTS bump is named in "
                "the ledger before a user meets it",
            )
        else:
            led.pass_row(
                "the pin table names this kernel line",
                f"kernel {osrelease} (line {line}) carries its pins — "
                "the drift signal, published every push on this leg",
            )

        # The kernel-domain pins (window A, the untraced product).
        press_med = _judge(led, "the press propagation holds its band on "
                                "this kernel line",
                           "press propagation", press, line)
        _judge(led, "the release propagation holds its band on this "
                    "kernel line",
               "release propagation", release, line)

        # The straced window, under the seat-load witness and the
        # non-widening arbiter (night-frontier-Z16, move 1). The first
        # window judges every slice as it always did; a banded slice
        # that reads red under an ELEVATED witness becomes a seat-load
        # finding and the battery re-samples — bounded, each re-sample
        # gated by a CALM witness, the only state whose samples judge.
        rt_now_us, _mono_now_us = _clock_pair()
        straced_rows = (
            ("wake slice", "the wake slice holds its band on this kernel line"),
            ("decision slice",
             "the decision slice holds its band on this kernel line"),
            ("frame write cost",
             "the frame write cost holds its band on this kernel line"),
            ("deliver slice",
             "the deliver slice holds its band on this kernel line"),
        )
        pending: list[tuple[str, str, list[sm_seatload.Reading]]] = []
        re_samples = 0
        window_index = 0
        while True:
            srecords, window = _straced_window(
                led, binary, user, seat_env, strace, kb_node, injector)
            if srecords is None:
                for row, what, trail in pending:
                    # A re-sample window that broke leaves the finding
                    # red with the trail it had — never a pending row
                    # that never resolves. The row keeps its own name.
                    entry = _band_for(what, line)
                    _verdict, text = sm_seatload.arbitrate(
                        trail + [sm_seatload.Reading(
                            0, 0, 0, False, sm_seatload.ABSENT,
                            "the re-sample window broke (the row above)")],
                        what, entry[0], entry[1])
                    led.fail_row(row, text)
                return
            window_index += 1
            facts, why = _parse_trace(_TRACE_PATH, rt_now_us)
            if facts is None:
                led.fail_row("the latency trace parses", why)
                return
            samples = _decompose(led, srecords, facts)
            if samples is None:
                return
            if window is None:
                state, text = sm_seatload.ABSENT, "the witness never sampled"
            else:
                # The instrument's own reading joins the kernel books:
                # the straced press against the untraced one, the
                # tracer's perturbation this very window (the first live
                # reading's teacher — the books the guest keeps cannot
                # see the host's scheduling as the tracer felt it).
                window.update(sm_seatload.instrument(
                    _median(samples["straced press"])
                    if samples["straced press"] else None,
                    press_med))
                led.info(
                    "the seat-load witness, observed (night-frontier-Z16)",
                    sm_seatload.describe(window),
                )
                state, text = sm_seatload.witness(window)
            if window_index == 1:
                for what, row in straced_rows:
                    vals = samples[what]
                    entry = _band_for(what, line)
                    if entry is None or not vals:
                        _judge(led, row, what, vals, line)
                        continue
                    med = _median(vals)
                    reading = sm_seatload.Reading(
                        med, max(vals), len(vals),
                        bool(entry[0] - entry[1] <= med <= entry[0] + entry[1]),
                        state, text)
                    verdict, detail = sm_seatload.arbitrate(
                        [reading], what, entry[0], entry[1])
                    if verdict == "pending":
                        led.info(
                            f"the {what} row's seat-load finding "
                            "(night-frontier-Z16)",
                            detail + " — re-sampled inside the battery, "
                            "bounded, each re-sample gated by a calm witness")
                        pending.append((row, what, [reading]))
                    else:
                        _row_of(led, verdict, row, detail)
                _first_window_rows(led, srecords, facts, samples, press_med,
                                   line, press, release)
            elif pending:
                # The re-sample window: only a CALM witness opens the gate.
                if state != sm_seatload.CALM:
                    led.info(
                        "the re-sample gate stays shut (night-frontier-Z16)",
                        f"re-sample {re_samples} ran under {state} witness "
                        f"({text}) — its samples do not judge; a calm window "
                        "is the only judge")
                    for _row, _what, trail in pending:
                        trail.append(sm_seatload.Reading(
                            _median(samples[_what]), max(samples[_what]),
                            len(samples[_what]), False, state, text))
                else:
                    still: list[tuple[str, str, list[sm_seatload.Reading]]] = []
                    for row, what, trail in pending:
                        vals = samples[what]
                        entry = _band_for(what, line)
                        assert entry is not None
                        med = _median(vals)
                        trail.append(sm_seatload.Reading(
                            med, max(vals), len(vals),
                            bool(entry[0] - entry[1] <= med <= entry[0] + entry[1]),
                            state, text))
                        verdict, detail = sm_seatload.arbitrate(
                            trail, what, entry[0], entry[1])
                        if verdict == "pending":
                            still.append((row, what, trail))
                        else:
                            _row_of(led, verdict, row, detail)
                    pending = still
                led.info(
                    "the day's readings, the re-sample window "
                    "(night-frontier-Z16)",
                    f"line {line}: wake {_median(samples['wake slice'])} us, "
                    f"decision {_median(samples['decision slice'])} us, "
                    f"write {_median(samples['frame write cost'])} us, "
                    f"deliver {_median(samples['deliver slice'])} us — "
                    f"witness {state}: {text}")
            if not pending or re_samples >= _RESAMPLE_MAX:
                break
            re_samples += 1
        for row, what, trail in pending:
            # The bound spent: the seat never calmed — the row keeps its
            # own name and reads the red with its trail.
            entry = _band_for(what, line)
            assert entry is not None
            _verdict, text = sm_seatload.arbitrate(trail, what, entry[0], entry[1])
            led.fail_row(row, text)

        # The dropped bracket over both windows.
        after, why = _read_dropped()
        if after is None:
            led.fail_row(
                "the dropped ledger reads clean through the latency "
                "physics window",
                f"the dropped pin could not be read after the window: "
                f"{why}",
            )
        elif dropped_before[0] is None:
            led.fail_row(
                "the dropped ledger reads clean through the latency "
                "physics window",
                f"the dropped pin could not be read before the window: "
                f"{dropped_before[1]}",
            )
        elif after == dropped_before[0]:
            led.pass_row(
                "the dropped ledger reads clean through the latency "
                "physics window",
                f"{after} dropped before, {after} after — the paced "
                "ladder's whole demand rode the delivery whole",
            )
        else:
            led.fail_row(
                "the dropped ledger reads clean through the latency "
                "physics window",
                f"{dropped_before[0]} dropped before, {after} after — "
                "the ledger GREW through the latency window; the "
                "kernel's own backpressure names it red",
            )



# ── Window B under the seat-load witness (night-frontier-Z16) ────────────
#
# The straced window, its decomposition, and the arbiter's rows. The
# window is a function of its own now (the battery re-samples it under
# the seat-load arbiter); the decomposition hands the slices back as
# samples so the first window's rows and a calm re-sample's judgment
# read the same code. At most two re-samples: a seat that never calms
# inside the bound leaves the row red with its trail named.
_RESAMPLE_MAX = 2


def _band_for(what: str, line: str) -> tuple[int, int] | None:
    """(pin, band) for a banded quantity on a line, None where the table
    pins nothing (the empty table, an unpinned line, a published-only
    quantity — the lanes `_judge` owns)."""
    table = _LATENCY_TABLES.get(line)
    if table is None:
        return None
    return table.get(_TABLE_KEY[what])


def _row_of(led: Ledger, verdict: str, row: str, detail: str) -> None:
    """One row from the arbiter's verdict."""
    if verdict == "pass":
        led.pass_row(row, detail)
    else:
        led.fail_row(row, detail)


def _straced_window(led: Ledger, binary: str, user: str, seat_env: list[str],
                    strace: str, kb_node: str,
                    injector: UinputKeyboard) -> tuple[list[_Press] | None, dict | None]:
    """Window B once: the straced player spawned, the ladder run between
    the seat-load witness's two samples (around the tracee and its
    tracer), the trace left on the disk for the caller to parse.
    Returns (the clean records, the witness window) or (None, None) —
    the rows that broke it already named."""
    os.makedirs(_TRACE_DIR, exist_ok=True)
    subprocess.run(["chown", "-R", user, _TRACE_DIR], check=True,
                   timeout=15)
    if os.path.exists(_TRACE_PATH):
        os.remove(_TRACE_PATH)
    straced_player = None
    try:
        straced_player, _reader = _spawn_player(
            led, seat_env, binary, strace
        )
        if straced_player is None:
            return None, None
        touch_node = _find_node("zenictra-virtual-touchscreen",
                                timeout=10)
        if touch_node is None:
            led.fail_row(
                "the touchscreen node resolves for the straced window",
                "no zenictra-virtual-touchscreen device appeared "
                "within 10 s",
            )
            return None, None
        pid, why = _read_control_slot(_PLAYER_PID_SLOT)
        if pid is None or pid <= 0:
            led.info(
                "the seat-load witness samples (night-frontier-Z16)",
                f"skipped: the tracee's pid reads {pid!r} from control "
                f"slot {_PLAYER_PID_SLOT}: {why} — the window runs "
                "without a witness and a red stays red")
            pid = None
        kb = _UsReader(kb_node)
        touch = _UsReader(touch_node)
        before = sm_seatload.sample(pid) if pid else None
        srecords = None
        try:
            srecords = _run_ladder(led, injector, kb, touch,
                                   fast_phase=True)
        finally:
            after = sm_seatload.sample(pid) if pid else None
            kb.close()
            touch.close()
    finally:
        if straced_player is not None:
            _drain_player(seat_env, binary, straced_player)
    if srecords is None or len(srecords) < 9:
        return None, None
    if before is None or after is None:
        return srecords, None
    # The readings publish in the caller (the loop), beside the
    # instrument's own reading, once the window's slices exist.
    return srecords, sm_seatload.load(before, after)


def _decompose(led: Ledger, srecords: list[_Press],
               facts: dict) -> dict[str, list[int]] | None:
    """The straced window's slices per clean record: the write paired
    with the wake that carried its record (the nearest preceding poll
    return — a write cannot precede its own record's wake), the
    segments each an independent difference of independently measured
    moments. Returns the sample lists by slice name, None when the
    pairing broke (the row named it)."""
    polls = facts["polls"]
    down_writes = facts["down_writes"]
    # The time-anchored pairing (the helper's own docstring
    # carries the finding): the backlog's writes ride ahead of
    # every ladder press and are skipped by the anchor itself.
    paired = _pair_writes(srecords[:9], down_writes, _CLOSURE_TOL_US)
    if len(paired) < 9:
        led.fail_row(
            "the chain pairs every clean write with its wake",
            f"only {len(paired)} of the ladder's 9 records found their "
            "own down-write in the trace (the first write whose entry "
            "follows the record's keydown) — the backlog writes rode "
            "ahead, the pairing refused to guess, the decomposition "
            "rows refuse to run",
        )
        return None
    out: dict[str, list[int]] = {
        "wake slice": [], "decision slice": [], "frame write cost": [],
        "deliver slice": [], "closure": [], "straced press": [],
    }
    for rec, w in paired:
        entry = w["ts"]
        # The poll that carried this record: the LAST poll
        # ENTERED before the write's entry (the single-threaded
        # loop: poll, record, write), woken at its entry plus
        # its own block duration — the -tt stamps are ENTRY
        # moments (the eleventh round's finding).
        prior = [p for p in polls if p[0] <= entry]
        if not prior:
            led.fail_row(
                "the chain pairs every clean write with its wake",
                "a record's write has no poll return before it — the "
                "pairing broke, the decomposition rows refuse to run",
            )
            return None
        poll_entry, poll_dur = prior[-1]
        poll_wake = poll_entry + poll_dur
        out["wake slice"].append(poll_wake - rec.off_press - rec.t_key)
        out["decision slice"].append(entry - poll_wake)
        out["frame write cost"].append(w["dur"])
        # The deliver slice rides the write's RETURN (the entry
        # stamp plus the write's own duration): the frame's
        # admission names the moment the kernel took the whole
        # frame, and the write's cost is its own slice — never
        # counted twice.
        out["deliver slice"].append(
            rec.t_frame - (w["ts"] + w["dur"] - rec.off_collect)
        )
        out["closure"].append(abs(rec.off_press - rec.off_collect))
        out["straced press"].append(rec.t_frame - rec.t_key)
    return out


def _first_window_rows(led: Ledger, srecords: list[_Press], facts: dict,
                       samples: dict[str, list[int]], press_med: int | None,
                       line: str, press: list[int],
                       release: list[int]) -> None:
    """The first straced window's rows beyond the banded slices: the
    closure row, the tracer's own cost, the coalescing shape and the
    day's readings line — the rows that ride the window of record,
    never a re-sample."""
    closure_samples = samples["closure"]
    straced_press = samples["straced press"]
    # The closure row: the two independent bridge samples' own
    # agreement — the fail-able form of the chain's sum (the
    # module docstring's named refusal of the tautological
    # algebra).
    worst_closure = max(closure_samples) if closure_samples else None
    worst_local = max(rec.local_drift for rec in srecords[:9])
    if worst_closure is None:
        led.fail_row(
            "the chain's closure row has its samples",
            "no clean straced record produced a closure reading",
        )
    elif worst_closure <= _CLOSURE_TOL_US:
        led.pass_row(
            "the chain closes through one measured bridge",
            f"the press-side and frame-side offset samples agree "
            f"within {worst_closure} us over {len(closure_samples)} "
            f"records (the labeled band {_CLOSURE_TOL_US} us; the "
            f"brackets' own local drift never above "
            f"{worst_local} us) — the kernel-stamped endpoints and "
            "the tracer-stamped middle meet at one bridge, and its "
            "drift is the row",
        )
    else:
        led.fail_row(
            "the chain closes through one measured bridge",
            f"the two offset samples disagree by {worst_closure} us "
            f"over {len(closure_samples)} records (the labeled band "
            f"{_CLOSURE_TOL_US} us) — a clock step or a hard slew "
            "rode the window; the environment's own finding, named",
        )

    # The A/B observation: the tracer's own cost, published
    # never pinned (window A against window B, both
    # kernel-stamped at the endpoints).
    if press_med is not None and straced_press:
        led.info(
            "the tracer's own cost, observed (never pinned)",
            f"the press propagation reads {_median(straced_press)} us "
            f"under the tracer against {press_med} us untraced — the "
            f"instrument's own perturbation "
            f"({_median(straced_press) - press_med} us at the "
            "medians), the honest price of the decomposition window",
        )

    # The coalescing shape, observed: the fast phase's writes
    # against the wakes that carried them, the window bounded
    # by the phase's own writes. The backlog rode AHEAD of the
    # clean rounds (the pairing's own finding) and the fast
    # phase rode BEHIND them, so the fast phase's writes are
    # the writes after the last PAIRED write — by time, never
    # by index (the index shape was the backlog's own trap).
    down_writes = facts["down_writes"]
    polls = facts["polls"]
    paired = _pair_writes(srecords[:9], down_writes, _CLOSURE_TOL_US)
    if len(down_writes) > 9 and paired:
        clean_end = paired[-1][1]["ts"]
        fast_writes = [w for w in down_writes if w["ts"] > clean_end]
        # The fast phase's wakes: the poll RETURNS (entry plus
        # the block's own duration) inside the phase's window.
        fast_polls = [p for p in polls
                      if clean_end <= p[0] + p[1]
                      <= fast_writes[-1]["ts"] + fast_writes[-1]["dur"]]
        led.info(
            "the coalescing shape, observed (never pinned)",
            f"the 100 ms fast phase landed {len(fast_writes)} down "
            f"frames across {len(fast_polls)} poll returns — the "
            "records-per-wake shape the clean regime refuses to "
            "pin, published as the observation it is",
        )

    # The day's readings — the provenance lane the first green
    # run's pins are baked from (one line, greppable). The
    # empty lists are named, never crashed on (the eighth
    # round's own lesson: the readings line must survive a
    # row's missing samples).
    led.info(
        "the day's readings (the pin table's provenance lane)",
        f"line {line}: press {_median(press)} us (max {max(press)}), "
        f"release "
        + (f"{_median(release)} us (max {max(release)})"
           if release else "(no samples — the hold rounds' stamps "
                           "are named above)")
        + f", wake {_median(samples['wake slice'])} us, "
        f"decision {_median(samples['decision slice'])} us, "
        f"write {_median(samples['frame write cost'])} us, "
        f"deliver {_median(samples['deliver slice'])} us — "
        f"closure {worst_closure} us",
    )
