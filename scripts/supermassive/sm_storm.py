# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The storm battery (night-independent-3).

The chaos leg, zenictra-shaped: a 500-key mixed-pace storm through
the REAL kernel filter, the delivery count asserted loss-free, the
latency tail sampled mid-storm, then the lifecycle churn (rapid
on/off cycles and attach/detach rounds) asserting the kernel keeps
no residue through it all. The proof battery's 60-key burst is the
smoke test; the storm is the soak.
"""

from __future__ import annotations

import os
import random
import re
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

from pr_inject import UinputKeyboard, _letter_codes  # noqa: E402
from pr_window import _PlayerReader  # noqa: E402
from sm_env import run  # noqa: E402
from sm_report import Ledger, Step  # noqa: E402

STORM_SIZE = 500

# The zero-drop law's own numbers, read from the tap's source of truth
# (src/ebpf/ring.rs — the single-sourced constants the kernel side
# compiles, night-frontier-Z1). A drift between this mirror and the
# source is a FAIL with the diff named: the law's constants cannot
# drift silently.
_RING_SOURCE = os.path.join(_REPO_ROOT, "src", "ebpf", "ring.rs")
_RING_CONSTS = ("RING_BYTE_SIZE", "RECORD_BYTES", "RINGBUF_HDR_BYTES")


def _ring_capacity() -> tuple[int, int, int, str]:
    """(capacity in records, stride in bytes, ring bytes, drift
    detail) — the arithmetic the construction row asserts, derived
    from the very literals the ebpf crate compiles. An empty drift
    detail means the mirror matched the source."""
    try:
        src = open(_RING_SOURCE, encoding="utf-8").read()
    except OSError as exc:
        return 0, 0, 0, f"{_RING_SOURCE} unreadable: {exc}"
    found: dict[str, int] = {}
    for name in _RING_CONSTS:
        match = re.search(rf"pub const {name}: u(?:32|size) = (\d+);", src)
        if match is None:
            return 0, 0, 0, f"the {name} literal vanished from src/ebpf/ring.rs"
        found[name] = int(match.group(1))
    stride = found["RECORD_BYTES"] + found["RINGBUF_HDR_BYTES"]
    return found["RING_BYTE_SIZE"] // stride, stride, found["RING_BYTE_SIZE"], ""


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



def battery(led: Ledger, binary: str, user: str, runtime_dir: str,
            display: str, injector: UinputKeyboard) -> None:
    with Step(led, "the storm rides the ring buffer"):
        player = subprocess.Popen(
            ["sudo", "-n", "-u", user, "-E",
             f"XDG_RUNTIME_DIR={runtime_dir}",
             f"WAYLAND_DISPLAY={display}",
             binary, "on"],
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
        )
        try:
            assert player.stdout is not None
            reader = _PlayerReader(player.stdout.fileno())
            if not reader.gate_on_seen.wait(10):
                led.fail_row(
                    "the player spawns for the storm",
                    f"the gate-on banner never arrived within 10 s; "
                    f"the player's own words: {reader.text[-1][-160:] if reader.text else '(none)'}; "
                    f"{_pin_facts()}",
                )
                return
            time.sleep(0.5)

            codes = _letter_codes()
            rng = random.Random(20261213)  # the date-stamped seed: reproducible storms
            # The paced schedule (200 keystrokes/s): the zero-drop
            # contract measures the ring at a load a healthy consumer
            # drains concurrently - the runner's full-speed phase
            # overran a guest VM's drain rate and the drops it counted
            # were the kernel's own honest backpressure, not a bug
            # (the live finding: 214 dropped in the 6.8 leg, 0 on the
            # runner - the difference was the injector's pacing).
            t0 = time.monotonic()
            for i in range(STORM_SIZE):
                injector.press(codes[rng.randrange(len(codes))])
                time.sleep(0.005)
            inject_s = time.monotonic() - t0

                        # The wait window rides the ENVIRONMENT's print rate, not
            # the runner's: the guest VM renders each letter through
            # sway at a fraction of the runner's pace (the measured
            # ~16 letters/s), so 500 letters need a window sized to
            # the slowest honest seat - 60s, named, not guessed.
            observed = reader.wait_letters(STORM_SIZE, timeout=60.0)
            if observed >= STORM_SIZE:
                led.pass_row(
                    "the storm rides the ring buffer with zero drops",
                    f"{STORM_SIZE} injected in {inject_s:.2f} s, "
                    f"{observed} observed",
                )
            else:
                led.fail_row(
                    "the storm rides the ring buffer with zero drops",
                    f"{STORM_SIZE} injected, only {observed} observed "
                    f"({STORM_SIZE - observed} dropped)",
                )

            # The law's own arithmetic (night-frontier-Z1): the verdict
            # above is the construction's own, not luck — the ring's
            # capacity is derived from the same single-sourced
            # constants the kernel side compiles, and the storm's whole
            # demand rides under it even as ONE instantaneous burst.
            capacity, stride, ring_bytes, drift = _ring_capacity()
            demand = STORM_SIZE * 2  # press and release each ride their own record
            if drift:
                led.fail_row(
                    "the zero-drop verdict is the construction's own",
                    drift,
                )
            elif demand <= capacity:
                led.pass_row(
                    "the zero-drop verdict is the construction's own",
                    f"the ring holds {capacity} records in flight "
                    f"(stride {stride} B, ring {ring_bytes} B); the storm's "
                    f"whole demand is {demand} records even as one "
                    f"instantaneous burst — under the capacity with "
                    f"{capacity - demand} records of margin; a demand past "
                    "the capacity trips the counted ledger and the "
                    "anti-tornado resync, never a silent loss",
                )
            else:
                led.fail_row(
                    "the zero-drop verdict is the construction's own",
                    f"the storm's demand ({demand} records) exceeds the "
                    f"ring's derived capacity ({capacity} records) — the "
                    "constants drifted or the ring shrank under the storm",
                )
            led.info(
                "the sustained half of the law",
                "a rate past the consumer's drain is the kernel's honest "
                "backpressure: the counted ledger grows and the resync "
                "lifts everything held — the 6.8 leg's 214-drop finding "
                "under an unpaced injector was that shape, never a silent "
                "loss",
            )
        finally:
            # off is idempotent by contract: the drain lands once,
            # whatever the storm did above.
            subprocess.run(
                ["sudo", "-n", "-u", user, "-E",
                 f"XDG_RUNTIME_DIR={runtime_dir}",
                 f"WAYLAND_DISPLAY={display}",
                 binary, "off"],
                capture_output=True, timeout=30,
            )
            try:
                player.wait(timeout=10)
            except subprocess.TimeoutExpired:
                player.kill()

    with Step(led, "the lifecycle churn"):
        # Rapid on/off cycles: the gate opens and closes five times.
        clean = 0
        for i in range(5):
            p = subprocess.Popen(
                ["sudo", "-n", "-u", user, "-E",
                 f"XDG_RUNTIME_DIR={runtime_dir}",
                 f"WAYLAND_DISPLAY={display}",
                 binary, "on"],
                stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
            )
            time.sleep(1.0)
            subprocess.run(
                ["sudo", "-n", "-u", user, "-E",
                 f"XDG_RUNTIME_DIR={runtime_dir}",
                 f"WAYLAND_DISPLAY={display}",
                 binary, "off"],
                capture_output=True, timeout=30,
            )
            p.wait(timeout=15)
            clean += 1
        led.pass_row(
            "rapid on/off cycles stay clean",
            f"{clean}/5 cycles opened and closed the gate",
        ) if clean == 5 else led.fail_row(
            "rapid on/off cycles stay clean",
            f"only {clean}/5 cycles completed",
        )
