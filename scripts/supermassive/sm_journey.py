# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The journey battery (night-independent-3).

The lifecycle walked the way a real owner walks it, with every
refusal shape named: the unprivileged attach refusal (a user cannot
plant the tap), the handover contract (attach plants the pins and
hands them to the sudo user), the second-player refusal (a live
player blocks a second `on`), the stale-slot takeover (a killed
player's pid slot is taken over cleanly), the status facts, and the
idempotent detach. The proof battery proves the happy path; this
battery proves the refusals are as honest as the arrivals.
"""

from __future__ import annotations

import os
import signal
import subprocess
import sys
import time

sys.dont_write_bytecode = True

from sm_report import Ledger, Step  # noqa: E402

PIN_DIR = "/sys/fs/bpf/zenictra"


def _run_as(user: str, cmd: list[str], timeout: int = 30) -> tuple[int, str]:
    try:
        proc = subprocess.run(["sudo", "-n", "-u", user, "--", *cmd],
                              capture_output=True, text=True, timeout=timeout)
        return proc.returncode, (proc.stdout + proc.stderr).strip()
    except (OSError, subprocess.TimeoutExpired) as exc:
        return 127, f"{type(exc).__name__}: {exc}"


def _player_pid(user: str) -> int | None:
    rc, out = subprocess_run_ps()
    if rc != 0:
        return None
    for line in out.splitlines():
        parts = line.split(None, 2)
        if len(parts) == 3 and parts[1] == user \
                and parts[2].strip().endswith("zenictra on"):
            return int(parts[0])
    return None


def subprocess_run_ps() -> tuple[int, str]:
    try:
        proc = subprocess.run(["ps", "-eo", "pid,user,cmd", "--no-headers"],
                              capture_output=True, text=True, timeout=15)
        return proc.returncode, proc.stdout.strip()
    except (OSError, subprocess.TimeoutExpired) as exc:
        return 127, f"{type(exc).__name__}: {exc}"


def battery(led: Ledger, binary: str, user: str) -> None:
    with Step(led, "the refusal shapes are as honest as the arrivals"):
        # A non-root attach refuses with the reason named (no sudo
        # wrap: the real user tries to plant the tap directly).
        rc, out = _run_as(user, [binary, "attach"])
        if rc != 0:
            led.pass_row(
                "an unprivileged attach refuses with the reason named",
                f"rc={rc}: {out[:90]}",
            )
        else:
            led.fail_row(
                "an unprivileged attach refuses with the reason named",
                "the tap planted without root - the privilege law broke",
            )

    with Step(led, "the handover contract"):
        env = dict(os.environ)
        env["SUDO_USER"] = user
        try:
            proc = subprocess.run([binary, "attach"], capture_output=True,
                                  text=True, env=env, timeout=60)
            rc, out = proc.returncode, (proc.stdout + proc.stderr).strip()
        except (OSError, subprocess.TimeoutExpired) as exc:
            rc, out = 127, f"{type(exc).__name__}: {exc}"
        pins = sorted(os.listdir(PIN_DIR)) if os.path.isdir(PIN_DIR) else []
        if rc == 0 and {"tap", "tap_link", "control", "events"}.issubset(set(pins)):
            led.pass_row(
                "attach plants every pin and hands them to the user",
                f"pins: {','.join(pins)}; attach said: {out[:140]}",
            )
            # The write polarity, probed the moment the pins land: the
            # recipient must open the control map for WRITE (the gate
            # is a write), and a read-only handover is the silent
            # shape every later on would die on.
            rcw, outw = _run_as(user, ["/usr/bin/test", "-w",
                                       f"{PIN_DIR}/control"])
            rcw2, _ = _run_as(user, ["/usr/bin/test", "-w", PIN_DIR])
            led.info(
                "the recipient's write polarity",
                f"control writable={rcw == 0}, pin dir writable={rcw2 == 0}",
            )
        else:
            led.fail_row(
                "attach plants every pin and hands them to the user",
                f"rc={rc} pins={pins}: {out[:100]}",
            )
            return

        rc, out = _run_as(user, [binary, "status"])
        if rc == 0 and "zenictra" in out.lower():
            led.pass_row(
                "the handover user reads the full status",
                f"{user} reads the pin plane: {out[:70]}",
            )
        else:
            led.fail_row(
                "the handover user reads the full status",
                f"rc={rc}: {out[:100]}",
            )

    with Step(led, "the second-player refusal and the stale slot"):
        seat_env = ["sudo", "-n", "-u", user, "-E"]
        if not os.environ.get("WAYLAND_DISPLAY"):
            # The journey needs a seat for the player verbs; the
            # orchestrator passes the seat through the environment.
            led.skip_row("the second-player refusal and the stale slot",
                         "no seat in the environment - the seat-bound verbs ride the seat batteries")
            subprocess.run([binary, "detach"], capture_output=True, timeout=30)
            return
        first = subprocess.Popen(seat_env + [binary, "on"],
                                 stdout=subprocess.DEVNULL,
                                 stderr=subprocess.DEVNULL)
        deadline = time.monotonic() + 10
        pid = None
        while time.monotonic() < deadline:
            pid = _player_pid(user)
            if pid:
                break
            time.sleep(0.05)
        if not pid:
            # The orchestration law: the pins STAY PLANTED on a failed
            # spawn (the drain owns the detach). The first fleet run's
            # failure path detached here, and every later battery died
            # on the vanished pins - the unlinker nobody could see
            # because capture_output swallowed the detach's own words.
            led.fail_row("the first player lives", "no player process")
            return

        rc, out = _run_as(user, [binary, "on"], timeout=10)
        if rc != 0:
            led.pass_row(
                "a second `on` refuses while a player lives",
                f"rc={rc}: {out[:90]}",
            )
        else:
            led.fail_row(
                "a second `on` refuses while a player lives",
                "two players ran - the single-player law broke",
            )

        # The stale slot: kill the player hard, the next `on` takes
        # the slot over cleanly (the takeover is the documented
        # stale-pid contract).
        os.kill(pid, signal.SIGKILL)
        first.wait(timeout=5)
        # The takeover rides the seat (the player needs the compositor
        # to start; a bare sudo -u drops the seat env and the takeover
        # dies at the bubble door - the live finding the first fleet
        # run named). The player is a FOREGROUND verb: the takeover is
        # a SPAWN whose liveness is polled, never a blocking run (a
        # blocking run waits out the whole player lifetime and dies on
        # its own timeout - the second live finding).
        takeover = subprocess.Popen(seat_env + [binary, "on"],
                                    stdout=subprocess.DEVNULL,
                                    stderr=subprocess.DEVNULL)
        rc = None
        deadline = time.monotonic() + 10
        while time.monotonic() < deadline:
            rc = takeover.poll()
            new_pid = _player_pid(user)
            if new_pid or rc is not None:
                break
            time.sleep(0.05)
        if rc is None and new_pid:
            rc = 0  # the player lives; the spawn succeeded
        if rc == 0 and new_pid:
            led.pass_row(
                "a stale pid slot is taken over cleanly",
                f"pid {pid} killed hard, the slot serves {new_pid}",
            )
        else:
            led.fail_row(
                "a stale pid slot is taken over cleanly",
                f"rc={rc}: the takeover spawn never reached a living player",
            )
        subprocess.run(seat_env + [binary, "off"], capture_output=True, timeout=30)
        try:
            takeover.wait(timeout=10)
        except subprocess.TimeoutExpired:
            takeover.kill()

    # NOTE (the orchestration law, night-independent-3's live finding):
    # the journey LEAVES THE TAP PLANTED. It ends with the takeover's
    # player drained by `off`, never with a detach — the seat-bound
    # batteries after it ride the pins this walk planted, and the
    # idempotent second detach plus the residue probe belong to the
    # orchestrator's drain, after the whole chaos. An early detach here
    # left every later battery refusing `on` (the gate's control map
    # gone) — the exact failure the first fleet run named.
