# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR Commercial
"""The floating-window battery (night-independent-1).

The compositor half of the proof: a REAL Wayland session (headless
sway, the layer-shell compositor the KDE lane shares its protocol
with), a REAL kernel tap (planted by the same attach the owner
runs), a REAL injected keyboard (uinput), and the player's own
bubble as the object under test. What this battery proves, in
order:

  1. the compositor session comes up headless (the proof's stage);
  2. `zenictra on` starts the player against that session;
  3. an injected keydown travels kernel -> fentry tap -> ring
     buffer -> player, and the player prints the letter (the
     diagnostic lane) — measured, for the latency rows;
  4. the bubble RENDERS: screenshots differ in the bubble's
     anchored region exactly when a letter is observed (pixel
     facts, not claims — decoded by the pure-python reader);
  5. F8 hides the bubble — the region returns to baseline;
  6. a 60-key burst rides the ring buffer without a drop;
  7. `off` wakes the player and it exits clean through its own
     banner;
  8. detach leaves no residue.

What this battery cannot prove and does not claim: the click-through
of the bubble's empty input region (no pointer exists in a headless
session — the owner's desktop acceptance owns that verdict), and
the KDE KWin compositor itself (sway is the proof seat; the
layer-shell protocol is the shared contract).
"""

from __future__ import annotations

import os
import shutil
import signal
import subprocess
import sys
import tempfile
import threading
import time
from collections import deque

sys.dont_write_bytecode = True

from pr_inject import (  # noqa: E402
    KEY_F8,
    UinputKeyboard,
    _letter_codes,
    letter_for_code,
)
from pr_png import diff_region, read_png  # noqa: E402
from pr_report import Ledger, Step  # noqa: E402
from pr_tap import _run, _run_as_user  # noqa: E402

# The socket name sway is ASKED to bind (libwayland's
# wl_display_add_socket_auto honors $WAYLAND_DISPLAY for the server
# socket; the fallback name is wayland-0 — the discovery lane below
# accepts either, so the battery never depends on one libwayland
# behavior).
DISPLAY_HINT = "zenproof"

# The bubble's anchored geometry (src/overlay/bubble.rs): an 80x80
# bubble at a 24 px margin from the top-left corner. The proof region
# adds rendering headroom.
BUBBLE_REGION = (0, 0, 150, 150)
REGION_CHANGED_MIN = 300      # px that must differ when the bubble shows
REGION_CHANGED_MAX = 250      # px that may differ when it is hidden
LETTER_LATENCY_MAX_S = 0.200  # the generous CI bound (path is sub-ms)
BURST_KEYS = 60
BURST_GAP_S = 0.003
SETTLE_S = 0.4                # the commit + repaint settle


class _PlayerReader:
    """The player's stdout, read as a live stream with per-char
    arrival timestamps (the player flushes per letter, so each char
    arrives in its own chunk)."""

    def __init__(self, fd: int) -> None:
        self.letters: deque[tuple[str, float]] = deque()
        self.f8_seen = threading.Event()
        self.gate_on_seen = threading.Event()
        self.player_stopped = threading.Event()
        self.text: list[str] = []
        self._tail = ""
        self._fd = fd
        self._thread = threading.Thread(target=self._read, daemon=True)
        self._thread.start()

    def _read(self) -> None:
        while True:
            try:
                chunk = os.read(self._fd, 4096)
            except OSError:
                break
            if not chunk:
                break
            arrival = time.monotonic()
            text = chunk.decode("utf-8", "replace")
            self.text.append(text)
            self._tail = (self._tail + text)[-16:]
            for ch in text:
                if "a" <= ch <= "z":
                    self.letters.append((ch, arrival))
            if "[F8]" in self._tail:
                self.f8_seen.set()
                self._tail = ""
            if "gate: on" in "".join(self.text):
                self.gate_on_seen.set()
            if "player stopped" in "".join(self.text):
                self.player_stopped.set()

    def snapshot(self) -> str:
        """The player's accumulated output, truncated — the hang's
        own words (eprintln spam, a panic, or telling silence)."""
        text = "".join(self.text)
        return repr(text[-400:]) if text else "(no output beyond the banner lane)"

    def count_letters(self) -> int:
        return len(self.letters)

    def wait_letters(self, count: int, timeout: float) -> int:
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            if self.count_letters() >= count:
                break
            time.sleep(0.02)
        return self.count_letters()

    def await_letter(self, ch: str, since: float, timeout: float) -> float | None:
        """The arrival time of the next `ch` after `since`, or None
        on timeout. Letters older than `since` are skipped; a fresh
        non-matching letter is consumed (the batteries inject one
        awaited key at a time, so nothing else arrives in between)."""
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            while self.letters:
                letter, arrival = self.letters.popleft()
                if letter == ch and arrival >= since - 0.002:
                    return arrival
                if arrival < since:
                    continue
            time.sleep(0.002)
        return None


def _player_diag() -> str:
    """The live kernel's answer to 'where is the player stuck': every
    zenictra/sudo process's state, wchan (the kernel function it sleeps
    in), pending/blocked signals, and CPU time — the R-with-zero-wchan
    shape of the first live runs named a busy loop, and utime puts a
    number on it. As root this sees everything."""
    try:
        proc = subprocess.run(
            ["ps", "-eo", "pid,ppid,user,stat,wchan:26,cmd", "--no-headers"],
            capture_output=True, text=True, timeout=15,
        )
    except (OSError, subprocess.TimeoutExpired):
        return "(the ps snapshot failed)"
    lines = [
        line for line in proc.stdout.splitlines()
        if "zenictra" in line or "sudo" in line or "sway" in line
    ]
    blocked = []
    for line in lines:
        try:
            pid = int(line.split()[0])
        except (ValueError, IndexError):
            continue
        try:
            wchan = open(f"/proc/{pid}/wchan").read().strip()
        except OSError:
            wchan = "-"
        sig = ""
        try:
            for status_line in open(f"/proc/{pid}/status"):
                if status_line.startswith(("State:", "SigPnd:", "SigBlk:")):
                    sig += " " + status_line.strip()
        except OSError:
            pass
        cpu = ""
        try:
            # fields 14/15 of /proc/<pid>/stat: utime, stime (clock
            # ticks) — the number that separates a spin from a sleep.
            stat_fields = open(f"/proc/{pid}/stat").read().rsplit(")", 1)[1].split()
            cpu = f" utime={int(stat_fields[11])} stime={int(stat_fields[12])}"
        except (OSError, ValueError, IndexError):
            pass
        blocked.append(f"pid {pid} wchan={wchan}{cpu}{sig}")
    return " | ".join(f"{line.strip()}" for line in lines) + \
        " || " + " ; ".join(blocked) if lines else "(no matching processes)"


def _env_user(user: str, runtime_dir: str, display: str = DISPLAY_HINT) -> list[str]:
    return [
        "sudo", "-u", user, "--",
        "env",
        f"XDG_RUNTIME_DIR={runtime_dir}",
        f"WAYLAND_DISPLAY={display}",
    ]


def _grim(user: str, runtime_dir: str, display: str, shot: str) -> bool:
    cmd = _env_user(user, runtime_dir, display) + ["grim", shot]
    try:
        proc = subprocess.run(cmd, capture_output=True, text=True, timeout=30)
    except (OSError, subprocess.TimeoutExpired):
        return False
    return proc.returncode == 0


def _grim_retry(
    user: str, runtime_dir: str, display: str, shot: str, tries: int = 10
) -> bool:
    for _ in range(tries):
        if _grim(user, runtime_dir, display, shot):
            return True
        time.sleep(1.0)
    return False


def _wait_display(runtime_dir: str, timeout: float = 20.0) -> str | None:
    """The display name sway actually bound: the hint when libwayland
    honors $WAYLAND_DISPLAY, the first wayland-* socket otherwise."""
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        try:
            entries = os.listdir(runtime_dir)
        except OSError:
            entries = []
        for name in entries:
            if name == DISPLAY_HINT or (
                name.startswith("wayland-") and not name.endswith(".lock")
            ):
                return name
        time.sleep(0.05)
    return None


def battery(ledger: Ledger, binary: str, handover_user: str, sway_conf: str) -> None:
    with Step(ledger, "the compositor session comes up headless"):
        rc, out = _run(binary, ["attach"], sudo_user=handover_user)
        if not (rc == 0 and "tap attached" in out):
            ledger.fail_row("the window battery plants the tap", f"rc={rc}: {out[:200]}")
            return

        workdir = tempfile.mkdtemp(prefix="zenproof-")
        runtime_dir = os.path.join(workdir, "run")
        shots = os.path.join(workdir, "shots")
        os.mkdir(runtime_dir)
        os.mkdir(shots)
        subprocess.run(
            ["chown", "-R", handover_user, workdir], check=True, timeout=15
        )
        os.chmod(runtime_dir, 0o700)

        sway_log = open(os.path.join(workdir, "sway.log"), "w+b")
        sway = subprocess.Popen(
            _env_user(handover_user, runtime_dir)
            + [
                "WLR_BACKENDS=headless",
                "WLR_LIBINPUT_NO_DEVICES=1",
                "sway",
                "-c",
                sway_conf,
            ],
            stdout=sway_log,
            stderr=sway_log,
        )
        try:
            display = _wait_display(runtime_dir)
            if display is None:
                ledger.fail_row(
                    "the headless compositor session comes up",
                    f"no wayland socket in {runtime_dir} after 20 s (sway pid {sway.pid})",
                )
                return
            ledger.info("sway bound the display", display)

            if not _grim_retry(
                handover_user, runtime_dir, display,
                os.path.join(shots, "warm.png"),
            ):
                ledger.fail_row(
                    "the headless compositor session comes up",
                    "sway is up but grim never answered (no render after 10 tries)",
                )
                return
            ledger.pass_row(
                "the headless compositor session comes up",
                f"headless sway on '{display}' + a screenshot-capable output",
            )

            _battery_with_session(
                ledger, binary, handover_user, runtime_dir, display, shots
            )
        finally:
            # The compositor teardown: SIGTERM to sway, then the dir.
            if sway.poll() is None:
                sway.send_signal(signal.SIGTERM)
                try:
                    sway.wait(timeout=10)
                except subprocess.TimeoutExpired:
                    sway.kill()
            sway_log.close()
            shutil.rmtree(workdir, ignore_errors=True)

        with Step(ledger, "the window battery leaves no residue"):
            rc, out = _run(binary, ["detach"])
            residue = os.path.isdir("/sys/fs/bpf/zenictra") and os.listdir(
                "/sys/fs/bpf/zenictra"
            )
            if rc == 0 and not residue:
                ledger.pass_row(
                    "detach after the window battery is clean",
                    "tap detached, pin directory gone",
                )
            else:
                ledger.fail_row(
                    "detach after the window battery is clean",
                    f"rc={rc} residue={residue}",
                )


def _battery_with_session(
    ledger: Ledger,
    binary: str,
    handover_user: str,
    runtime_dir: str,
    display: str,
    shots: str,
) -> None:
    with Step(ledger, "the player starts against the session"):
        player = subprocess.Popen(
            _env_user(handover_user, runtime_dir, display) + [binary, "on"],
            stdout=subprocess.PIPE,
            # The player's eprintln diagnostics (poll errors, bubble
            # errors, panics) ride the SAME stream the reader consumes —
            # the first live run lost the hang's answer to DEVNULL.
            stderr=subprocess.STDOUT,
        )
        assert player.stdout is not None
        reader = _PlayerReader(player.stdout.fileno())
        if not reader.gate_on_seen.wait(10.0):
            ledger.fail_row(
                "`on` starts the player against the live compositor",
                "the gate-on banner never arrived within 10 s",
            )
            player.kill()
            return
        ledger.pass_row(
            "`on` starts the player against the live compositor",
            "the gate-on banner arrived; the bubble lives on the Top layer",
        )

        try:
            _latency_rows(ledger, reader)
            _bubble_rows(ledger, handover_user, runtime_dir, display, shots, reader)
            _burst_rows(ledger, reader)
            _off_rows(ledger, binary, handover_user, reader, player)
        finally:
            if player.poll() is None:
                # sudo relays SIGTERM to the zenictra child; the kill is
                # the last resort. The verdict above is already honest.
                player.terminate()
                try:
                    player.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    player.kill()
                    player.wait(timeout=10)


def _latency_rows(ledger: Ledger, reader: "_PlayerReader") -> None:
    with Step(ledger, "tap -> player latency, measured per key"):
        codes = _letter_codes()[:10]
        latencies: list[float] = []
        with UinputKeyboard() as keyboard:
            for code in codes:
                ch = letter_for_code(code)
                sent = time.monotonic()
                keyboard.press(code)
                arrival = reader.await_letter(ch, sent, 5.0)
                if arrival is None:
                    ledger.fail_row(
                        "every injected keydown is observed by the player",
                        f"'{ch}' (code {code}) never arrived",
                    )
                    return
                latencies.append(arrival - sent)
        ledger.pass_row(
            "every injected keydown is observed by the player",
            f"{len(codes)}/{len(codes)} letters printed by the diagnostic lane",
        )
        med = sorted(latencies)[len(latencies) // 2]
        mx = max(latencies)
        if mx < LETTER_LATENCY_MAX_S:
            ledger.pass_row(
                "the tap-to-player path is fast",
                f"median {med * 1000:.1f} ms, max {mx * 1000:.1f} ms "
                f"(bound {LETTER_LATENCY_MAX_S * 1000:.0f} ms)",
            )
        else:
            ledger.fail_row(
                "the tap-to-player path is fast",
                f"max {mx * 1000:.1f} ms exceeded the {LETTER_LATENCY_MAX_S * 1000:.0f} ms bound",
            )


def _press_f8(reader: "_PlayerReader") -> bool:
    """One F8 keydown, awaited on the player's [F8] marker. The event
    is cleared BEFORE the press so a stale marker from an earlier
    stage can never satisfy this wait (the race-free order)."""
    reader.f8_seen.clear()
    with UinputKeyboard() as keyboard:
        keyboard.press(KEY_F8)
    got = reader.f8_seen.wait(5.0)
    time.sleep(SETTLE_S)
    return got


def _bubble_rows(
    ledger: Ledger,
    handover_user: str,
    runtime_dir: str,
    display: str,
    shots: str,
    reader: "_PlayerReader",
) -> None:
    with Step(ledger, "the bubble renders — pixel facts"):
        shot_base = os.path.join(shots, "base.png")
        shot_show = os.path.join(shots, "show.png")
        shot_hide = os.path.join(shots, "hide.png")

        # The latency stage above left the bubble showing its last
        # letter — hide it FIRST so the baseline is bubble-free.
        if not _press_f8(reader):
            ledger.fail_row(
                "the bubble renders — pixel facts",
                "the settling F8 (hide-what-showed) never arrived on the marker",
            )
            return

        # Baseline: the player is live, the bubble hidden.
        if not _grim_retry(handover_user, runtime_dir, display, shot_base):
            ledger.fail_row(
                "the bubble renders — pixel facts",
                "grim failed on the baseline shot",
            )
            return

        # Show a letter: an injected 'a' (code 30, the home row's
        # first letter) renders the bubble with that letter.
        show_code = 30
        show_letter = letter_for_code(show_code)
        sent = time.monotonic()
        with UinputKeyboard() as keyboard:
            keyboard.press(show_code)
        if reader.await_letter(show_letter, sent, 5.0) is None:
            ledger.fail_row(
                "the bubble renders — pixel facts",
                f"the '{show_letter}' that must render the bubble never arrived",
            )
            return
        time.sleep(SETTLE_S)
        if not _grim(handover_user, runtime_dir, display, shot_show):
            ledger.fail_row(
                "the bubble renders — pixel facts",
                "grim failed on the shown shot",
            )
            return

        _, _, _, base_rows = read_png(shot_base)
        _, _, _, show_rows = read_png(shot_show)
        changed = diff_region(base_rows, show_rows, BUBBLE_REGION)
        if changed > REGION_CHANGED_MIN:
            ledger.pass_row(
                "the floating bubble renders on the compositor",
                f"{changed} px changed in the anchored region "
                "(80x80 bubble at the 24 px margin)",
            )
        else:
            ledger.fail_row(
                "the floating bubble renders on the compositor",
                f"only {changed} px changed — the bubble did not render",
            )

        # Hide: F8 hides the bubble; the region returns to baseline.
        if not _press_f8(reader):
            ledger.fail_row(
                "F8 hides the bubble",
                "the [F8] marker never arrived on the diagnostic lane",
            )
            return
        if not _grim(handover_user, runtime_dir, display, shot_hide):
            ledger.fail_row("F8 hides the bubble", "grim failed on the hidden shot")
            return
        _, _, _, hide_rows = read_png(shot_hide)
        residue = diff_region(base_rows, hide_rows, BUBBLE_REGION)
        if residue < REGION_CHANGED_MAX:
            ledger.pass_row(
                "F8 hides the bubble",
                f"{residue} px differ from baseline — the region is back",
            )
        else:
            ledger.fail_row(
                "F8 hides the bubble",
                f"{residue} px still differ from baseline — the bubble stayed",
            )


def _burst_rows(ledger: Ledger, reader: "_PlayerReader") -> None:
    with Step(ledger, f"a {BURST_KEYS}-key burst rides the ring buffer"):
        before = reader.count_letters()
        with UinputKeyboard() as keyboard:
            for _ in range(BURST_KEYS):
                keyboard.press(30)
                time.sleep(BURST_GAP_S)
        got = reader.wait_letters(before + BURST_KEYS, 5.0) - before
        if got == BURST_KEYS:
            ledger.pass_row(
                f"the ring buffer keeps every event under burst ({BURST_KEYS}/{BURST_KEYS})",
                f"{BURST_KEYS} injected, {got} observed, zero dropped",
            )
        else:
            ledger.fail_row(
                f"the ring buffer keeps every event under burst ({BURST_KEYS}/{BURST_KEYS})",
                f"{BURST_KEYS} injected, {got} observed",
            )


def _off_rows(
    ledger: Ledger,
    binary: str,
    handover_user: str,
    reader: "_PlayerReader",
    player: subprocess.Popen,
) -> None:
    with Step(ledger, "off wakes the player and the player exits clean"):
        rc, out = _run_as_user(binary, ["off"], handover_user)
        if rc == 0 and "gate: off" in out:
            ledger.pass_row("`off` closes the gate and wakes the player", out.splitlines()[0][:70])
        else:
            ledger.fail_row("`off` closes the gate and wakes the player", f"rc={rc}: {out[:160]}")

        if reader.player_stopped.wait(10.0):
            ledger.pass_row(
                "the player exits through its own banner",
                "'player stopped' printed on the player's stdout",
            )
        else:
            ledger.fail_row(
                "the player exits through its own banner",
                f"the player never printed its stop banner — live state: {_player_diag()}"
                f" — the player's own output so far: {reader.snapshot()}",
            )
        try:
            player.wait(timeout=10)
            ledger.pass_row("the player process is reaped", f"exit {player.returncode}")
        except subprocess.TimeoutExpired:
            ledger.fail_row(
                "the player process is reaped",
                f"still running 10 s after off — live state: {_player_diag()}",
            )
