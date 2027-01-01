# SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The multitouch ceiling witness battery (night-caffeine-4).

The owner's ask, made a pinned row on every kernel the matrix
boots (the 6.6 LTS floor through the current mainline): the
verbose lane must SHOW what the kernel supports for multitouch,
and the armed band must be the kernel's own word, never a
hardcoded cap. Three rows, one spawn:

  - The DECLARED row: the player's own verbose line — "virtual
    touchscreen — N slots declared (the band's own note)" — read
    from the live `on -v` output. The note names which law won:
    the domain's ceiling accepted as declared, or the kernel's
    own shrunk band (the adaptive arm's EINVAL halving). Pinned to
    the domain's ceiling (50, the 50-key law) as the day-one
    expectation on the matrix's kernels — a kernel that arms less
    is a RED carrying its own name (exactly the visible truth the
    owner asked to see), and a future wider domain lands by the
    same row's update.
  - The SUPPORT row: the kernel multitouch support line's own
    number must AGREE with the declared band — one truth, two
    lines; a drift between them is the red that names the lie.
  - The DEVICE row: the virtual touchscreen exists under
    /proc/bus/input/devices by its own name — the kernel's own
    registry answering what the verbose claims.

The spawn is the owner's own verb shape (`on -v` on the seat),
drained by the idempotent `off`. No product line moves, no flag,
no kernel state: one bounded player spawn and three reads.
"""

from __future__ import annotations

import os
import re
import select
import subprocess
import sys
import time

sys.dont_write_bytecode = True

from sm_report import Ledger, Step  # noqa: E402

# The domain's ceiling — the 50-key law the wire declares (the
# rust-side crate::keys::DOMAIN_SIZE). A domain change lands with
# this row's own update in the same push, the drift-table
# discipline: the row goes red the moment the two disagree.
DOMAIN_CEILING = 50

# The verbose lane's own wording, pinned as the shape the player
# prints (the number is the row's truth, the note the law's name).
_DECLARED_RE = re.compile(
    r"virtual touchscreen — (\d+) slots declared \(([^)]*)\)"
)
_SUPPORT_RE = re.compile(
    r"kernel multitouch support — protocol B carries the declared band "
    r"\((\d+) slots armed on this kernel"
)

# The virtual touchscreen's name in the kernel's own registry
# (/proc/bus/input/devices — the DEVICE row's fact).
_TOUCHSCREEN_NAME = "zenictra-virtual-touchscreen"

# The spawn's own budget: the startup prints immediately; the
# deadline only guards the pathological stall.
_SPAWN_DEADLINE_S = 20.0


def _read_verbose_lines(player: subprocess.Popen) -> list[str]:
    """The player's startup lines, read until both multitouch truths
    land or the spawn's own deadline passes — a select loop, never a
    blocking readline (the player's forever loop prints nothing
    after startup, and a blocked read would outlive the drain)."""
    assert player.stdout is not None
    fd = player.stdout.fileno()
    lines: list[str] = []
    pending = ""
    deadline = time.monotonic() + _SPAWN_DEADLINE_S
    while time.monotonic() < deadline:
        declared = any(_DECLARED_RE.search(line) for line in lines)
        support = any(_SUPPORT_RE.search(line) for line in lines)
        if declared and support:
            break
        ready, _, _ = select.select([fd], [], [], 0.5)
        if not ready:
            continue
        chunk = os.read(fd, 4096)
        if not chunk:
            break
        pending += chunk.decode("utf-8", "replace")
        while "\n" in pending:
            line, pending = pending.split("\n", 1)
            lines.append(line.strip())
    if pending.strip():
        lines.append(pending.strip())
    return lines


def battery(ledger: Ledger, binary: str, seat_env: list[str]) -> None:
    """The multitouch ceiling, witnessed on this kernel."""
    kernel = os.uname().release
    with Step(ledger, "the multitouch ceiling (night-caffeine-4)"):
        player = subprocess.Popen(
            seat_env + [binary, "on", "-v"],
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            text=False,
        )
        registry: str | None = None
        registry_error: str | None = None
        try:
            lines = _read_verbose_lines(player)
            # The registry read rides the LIVE player — the virtual
            # touchscreen dies with it (the destroy on drop), so the
            # kernel's own registry is read BEFORE the drain, never
            # after.
            try:
                with open("/proc/bus/input/devices", encoding="utf-8") as fh:
                    registry = fh.read()
            except OSError as exc:
                registry_error = str(exc)
        finally:
            # The drain rides the off verb (idempotent by contract)
            # — the player exits with the scene torn down, whatever
            # the rows below are about to say.
            subprocess.run(
                seat_env + [binary, "off"],
                capture_output=True,
                timeout=30,
            )
            try:
                player.wait(timeout=10)
            except subprocess.TimeoutExpired:
                player.kill()
                player.wait(timeout=5)
        declared_line = next(
            (line for line in lines if _DECLARED_RE.search(line)), None
        )
        support_line = next(
            (line for line in lines if _SUPPORT_RE.search(line)), None
        )
        if declared_line is None or support_line is None:
            ledger.fail_row(
                "the verbose lane names the multitouch ceiling",
                f"the player's own words never carried both truths on "
                f"kernel {kernel}: {lines[-6:] or '(no output)'}",
            )
            return
        declared_hit = _DECLARED_RE.search(declared_line)
        support_hit = _SUPPORT_RE.search(support_line)
        assert declared_hit is not None and support_hit is not None
        armed, note = int(declared_hit.group(1)), declared_hit.group(2)
        supported = int(support_hit.group(1))
        if armed == DOMAIN_CEILING and "accepted the domain" in note:
            ledger.pass_row(
                "the verbose lane names the multitouch ceiling",
                f"kernel {kernel}: {armed} slots declared and accepted as "
                f"the domain's ceiling — no hardcoded cap below it",
            )
        else:
            ledger.fail_row(
                "the verbose lane names the multitouch ceiling",
                f"kernel {kernel}: {armed} slots declared ({note}) — the "
                f"pinned expectation is the domain's {DOMAIN_CEILING} "
                "accepted as declared; a shrunk band is the kernel's own "
                "word, and this row exists to name it",
            )
        if supported == armed:
            ledger.pass_row(
                "the kernel support line agrees with the declared band",
                f"one truth: {supported} slots armed on kernel {kernel}",
            )
        else:
            ledger.fail_row(
                "the kernel support line agrees with the declared band",
                f"the declared band says {armed} while the support line "
                f"says {supported} — the two truths drifted apart",
            )
        if registry_error is not None:
            ledger.fail_row(
                "the virtual touchscreen lives in the kernel's registry",
                f"/proc/bus/input/devices did not read: {registry_error}",
            )
            return
        assert registry is not None
        if _TOUCHSCREEN_NAME in registry:
            ledger.pass_row(
                "the virtual touchscreen lives in the kernel's registry",
                f"{_TOUCHSCREEN_NAME} answers by name on kernel {kernel}",
            )
        else:
            ledger.fail_row(
                "the virtual touchscreen lives in the kernel's registry",
                f"{_TOUCHSCREEN_NAME} never appeared in "
                "/proc/bus/input/devices while the player lived",
            )
