# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The drift battery (night-frontier-Z5).

The verifier-internals depth, the sharp skill's first row: the
Z2 tap battery PUBLISHED the admission cost per kernel leg (65
on the 7.0 seats against 70 on the 6.6/6.8 LTS legs) but its one
fail line — the labeled band of 1000 — is an engineering ceiling,
far too wide to name the drift it publishes. A bump that moves
65 to 70 between pushes, or a new LTS that lands unpinned, rides
today under the same green row. This battery turns the signal
into a FAIL-able instrument:

  - A uname-keyed PIN TABLE, one entry per kernel line, each a
    TIGHT band around the measured admission cost ([pin-4,
    pin+4]): a bump that moves the same kernel's cost between
    pushes is RED the push it moves.
  - An UNPINNED KERNEL is RED as a row of its own (the forcing
    row): a new LTS cannot land silently — the battery refuses
    the run until the table names it, so the LTS bump is named
    in the ledger BEFORE a user meets it, the row's whole
    purpose. The fix discipline is the Z4 calibration law: pin
    from the measured reading, never by widening the band.
  - The pin table is major.minor-keyed (5.6, 6.1, 6.6, 6.8,
    7.0), so the same line's point releases (6.8.0-155 today,
    6.8.0-201 next quarter) ride the SAME entry — the drift that
    matters is between LINES (a new table row), not within one.

The reading is the Z2 instrument's own: bpf(BPF_OBJ_GET) on the
estate's pin (a pinned program cannot be open(2)ed — the pin's
fops answer -EIO), verified_insns from the fd's own fdinfo
(v5.16's field, commit aba64c7da983), the fd closed the moment
the read is done. The tap battery keeps its own verifier row
(the contract checks: type, id, walk, the ceiling); this battery
adds the per-kernel TABLE over the same pin — no second program
is ever loaded, no product line moves.

The below-floor legs never run this battery (their kernels
refuse the attach before any pin exists); the guest legs and
the runner do, each with its own table row. The published detail
carries the reading, the table's band, and the kernel's own
uname, so the ledger between pushes is a one-line diff.
"""

from __future__ import annotations

import os
import sys

sys.dont_write_bytecode = True

_REPO_ROOT = os.path.dirname(
    os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
)
_PROOF_DIR = os.path.join(_REPO_ROOT, "scripts", "proof")
if _PROOF_DIR not in sys.path:
    sys.path.insert(0, _PROOF_DIR)

from sm_report import Ledger, Step  # noqa: E402
from sm_tap import _bpf_obj_get, _PROG_PIN  # noqa: E402

# The pin table, uname-keyed by major.minor: the measured
# admission cost of THIS tap image on that kernel LINE, with a
# tight band of +-4 around the pin. Day-one calibration is the
# Z2 published signal itself (the green runs' logs): 65 on the
# 7.0 seats (runner and the archive head leg), 70 on the 6.6
# floor leg and the 6.8 noble leg. Each entry's comment names
# its provenance; every future entry must name its own (a
# measured reading from a green run, never a guess).
#
# night-cybergym-3 re-bake (2026-12-23): the 50-key domain
# regenerated the tap object (the four arrows joined the filter's
# key set and the echo lane landed), and the verifier's walk on
# the SAME kernel lines moved with the image: 107 processed
# instructions on the 7.0/7.4 lines (was 65), 114 on the
# 6.6/6.8/RT lines (was 70) - measured on every leg of the
# 2026-12-23 push (the readings lines in its logs; the image
# moved the walk, the pin follows the image). The band stays
# +-4: verified_insns is a deterministic property of
# (image, kernel line), not a load reading - the tight band is
# the row's own point.
#
# The band is +-4, not +-0: a single reading is exact, but the
# same LINE may breathe a couple of instructions across its
# point releases (the verifier's own processing state walks the
# same image; the floor's 6.6.162 and a future 6.6.x carry the
# same verifier). A drift WORTH naming moves past the band; the
# band's width is the row's own stated judgment, named here.
_DRIFT_TABLE: dict[str, int] = {
    # 7.0.0-1020-azure (the runner) and 7.0.0-44 (the archive head
    # leg): the 50-key image's own reading (2026-12-23), 107
    # processed instructions - the Z2 day-one reading was 65 on
    # the pre-domain image.
    "7.0": 107,
    # 6.6.162 (the floor's own seat, mainline): the 50-key image's
    # reading (2026-12-23), 114.
    "6.6": 114,
    # 6.8.0-155 (the noble LTS span leg): the 50-key image's
    # reading (2026-12-23), 114.
    "6.8": 114,
    # 7.4.0-070400-generic (the current mainline witness leg):
    # the 50-key image's reading (2026-12-23), 107 — the 7.x
    # verifier family walks the image for the same count the 7.0
    # line carries.
    "7.4": 107,
    # 6.12.117+deb13-rt-amd64 (the PREEMPT_RT witness leg,
    # night-frontier-Z10 row B): the 50-key image's reading
    # (2026-12-23), 114 — the RT scheduler changes the latency
    # physics, never the verifier's walk (the 6.6/6.8 LTS legs'
    # cost).
    "6.12-rt": 114,
}

# The band half-width around each pin (see the table's comment).
_DRIFT_BAND = 4

# The floor's minimum: kernels below 5.6 carry no verified_insns
# field at all (v5.16's aba64c7da983); the refusal legs name that
# themselves. A pinned-table kernel whose fdinfo lacks the field
# is a red row here — the table refuses to judge what it cannot
# read.
_KNOWN_FLOOR = "5.6"


def _read_admission(led: Ledger) -> tuple[int | None, str]:
    """The tap's admission cost on THIS kernel, through the Z2
    instrument's own lane: BPF_OBJ_GET the pin, read verified_insns
    from the fd's fdinfo, close the fd. Returns (cost, uname) or
    (None, the named reason)."""
    fd, why = _bpf_obj_get(_PROG_PIN)
    if fd < 0:
        return None, f"{why} — the pin's own fd never opened"
    try:
        try:
            with open(f"/proc/self/fdinfo/{fd}", encoding="utf-8") as fh:
                text = fh.read()
        except OSError as exc:
            return None, f"/proc/self/fdinfo/{fd} does not read: {exc}"
        facts: dict[str, str] = {}
        for line in text.splitlines():
            key, sep, value = line.partition(":")
            if sep:
                facts[key.strip()] = value.strip()
        if "verified_insns" not in facts:
            return None, (
                "the fdinfo carries no verified_insns — a kernel "
                "older than the v5.16 field, or an unexpected shape"
            )
        try:
            return int(facts["verified_insns"]), facts.get("prog_id", "?")
        except ValueError as exc:
            return None, f"verified_insns does not parse: {exc}"
    finally:
        # The leave-no-residue law: the battery's own fd closes
        # the moment the read is done.
        try:
            os.close(fd)
        except OSError:
            pass


def _major_minor(release: str) -> str | None:
    """'6.8.0-155-generic' -> '6.8'; '6.1.0-50-amd64' -> '6.1';
    '6.12.117+deb13-rt-amd64' -> '6.12-rt'; None if the shape is
    not a kernel version string.

    An RT kernel is its OWN line (night-frontier-Z10 row B): the
    scheduler it carries changes the latency physics a plain
    line's pins must never judge, so the rt marker (Debian's
    '-rt', Ubuntu's 'realtime') keys a distinct line and every
    uname-keyed table — this one source, the single keying the
    drift, latency, storm, witness, clocksource, and daemon
    tables all ride — refuses to let plain-line pins judge an
    RT seat or an RT pin judge a plain one.
    """
    parts = release.split(".")
    if len(parts) < 2 or not parts[0].isdigit() or not parts[1].isdigit():
        return None
    line = f"{parts[0]}.{parts[1]}"
    if "-rt" in release or "realtime" in release:
        line += "-rt"
    return line


def battery(led: Ledger) -> None:
    """The verifier-admission drift table, one row per kernel
    seat. Row 1: the pin table names this kernel and the reading
    rides its band. Row 2 (the forcing row): an unpinned kernel
    is RED — the table refuses to let a new LTS land silently."""
    with Step(led, "the verifier-admission drift table"):
        # The battery's own gate: the pin plane must be live (the
        # below-floor legs never reach here — their kernels refuse
        # the attach before any pin exists — and a full leg whose
        # pin plane died mid-run is an assembly failure, red by
        # name).
        if not os.path.exists(_PROG_PIN):
            led.fail_row(
                "the drift table's pin plane is live",
                f"the pin {_PROG_PIN} does not exist — this battery "
                "runs on the full legs only, and a full leg without "
                "its pin plane is an assembly failure",
            )
            return

        try:
            with open("/proc/sys/kernel/osrelease", encoding="utf-8") as fh:
                release = fh.read().strip()
        except OSError as exc:
            led.fail_row(
                "the drift table reads the kernel's own uname",
                f"/proc/sys/kernel/osrelease does not read: {exc}",
            )
            return

        line = _major_minor(release)
        if line is None:
            led.fail_row(
                "the drift table reads the kernel's own uname",
                f"the osrelease {release!r} does not parse as a "
                "kernel version",
            )
            return

        reading, why = _read_admission(led)
        if reading is None:
            led.fail_row(
                "the drift table reads the admission cost",
                why,
            )
            return

        pin = _DRIFT_TABLE.get(line)
        if pin is None:
            # The forcing row: the table refuses an unnamed kernel
            # line. The fix is the Z4 calibration law — pin from
            # the measured reading with the provenance in the
            # comment, never by widening anything.
            led.fail_row(
                "the drift table names this kernel line",
                f"kernel {release} (line {line}) is NOT in the pin "
                f"table — the reading today is {reading}; pin it "
                "from a measured green run with its provenance in "
                "the comment, so the LTS bump is named in the "
                "ledger before a user meets it",
            )
            return

        low, high = pin - _DRIFT_BAND, pin + _DRIFT_BAND
        if not (low <= reading <= high):
            led.fail_row(
                "the verifier's admission cost holds its band on this kernel line",
                f"kernel {release} (line {line}): the reading is "
                f"{reading} against the pin {pin} (band {low}..{high}) "
                "— the admission cost MOVED between pushes on the "
                "same line; the drift is named here the push it "
                "moved",
            )
            return

        led.pass_row(
            "the verifier's admission cost holds its band on this kernel line",
            f"kernel {release} (line {line}): the admission cost "
            f"reads {reading} against the pin {pin} "
            f"(band {low}..{high}) — the drift signal, published "
            "every push on this leg; a move past the band is red "
            "the push it moves",
        )
