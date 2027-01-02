# SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# LOC_EXEMPT: one self-contained proof harness by design — the battery bundles its uinput injector, its compositor witness and its verdict plumbing in one file the CI lane runs whole, so splitting means a module package, not a script (over the 1000 scripts cap under night-cybercryo-3 — tracked debt, the split is its own night task)
"""The floating-window battery (night-independent-1, the M2 shape).

The compositor half of the proof: a REAL Wayland session (headless
sway, the layer-shell compositor the KDE lane shares its protocol
with), a REAL kernel tap (planted by the same attach the owner
runs), a REAL injected keyboard (uinput), and the player's own
SCENE as the object under test. What this battery proves, in
order:

  1. the compositor session comes up headless (the proof's stage);
  2. `zenictra on` starts the player against that session, with a
     battery-owned config (XDG_CONFIG_HOME) the assertions pin;
  3. an injected keydown travels kernel -> fentry tap -> ring
     buffer -> player, and the player prints the letter (the
     diagnostic lane) — measured, for the latency rows;
  4. the scene RENDERS at startup: the configured bubbles are on
     screen before any key arrives (pixel facts, not claims —
     decoded by the pure-python reader);
  5. a keydown brightens its bubble and the keyup restores it (the
     press feedback, compared against the released frame — the
     injected pointer parks the proof seat's cursor inside the
     region, so the pair comparison cancels the cursor and keeps
     only the bubble's own change);
  6. the ring gesture flips the edit mode — the ring repaints, and
     flipping back restores the play-mode frame exactly (the mode
     left the keyboard in night-masterclass-5; its entries are the
     overlay's own lanes since night-masterzen-1, the terminal verb
     retired);
  7. a 60-key burst rides the ring buffer without a drop;
  8. `off` wakes the player and it exits clean through its own
     banner;
  9. Ctrl+C stops a second player session outright — SIGINT exits
     through the player's own termination banner, no `off`, no
     second terminal (the owner's night-masterclass-4 report);
  10. detach leaves no residue.

The click pipeline itself (key -> tap -> player -> virtual pointer)
has its own battery: pr_click.py reads the virtual pointer's evdev
node. What THIS battery cannot prove and does not claim: the
pointer events arriving (no pointer seat consumer is asserted here —
see pr_click) and the KDE KWin compositor itself (sway is the proof
seat; the layer-shell protocol is the shared contract).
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
    UinputKeyboard,
    _letter_codes,
    letter_for_code,
)
from pr_png import diff_region, read_png  # noqa: E402
from pr_pointer import SeatPointer, SeatPointerError  # noqa: E402
from pr_report import Ledger, Step  # noqa: E402
from pr_tap import _probe_as_user, _run, _run_as_user, plant_settings, safe_workdir  # noqa: E402

# The socket name sway is ASKED to bind (libwayland's
# wl_display_add_socket_auto honors $WAYLAND_DISPLAY for the server
# socket; the fallback name is wayland-0 — the discovery lane below
# accepts either, so the battery never depends on one libwayland
# behavior).
DISPLAY_HINT = "zenproof"

# The proof seat's output is 1280x720 (sway.conf). The proof config
# (written to a battery-owned XDG_CONFIG_HOME) parks two bubbles at
# fixed homes the pixel regions below pin, with headroom: 'a' at
# (300, 400) and 'q' at (700, 300). The clean shape since
# night-cybergym-3: no `mode` lines at all (hold is the only touch
# behavior; the retired words are merely tolerated on load).
PROOF_CONFIG = """\
# zenictra proof config (night-vision-1; night-cybergym-3's clean
# shape): the window battery's fixed layout. Written by the
# battery, never by hand.

[[bubbles]]
key = "a"
x = 300
y = 400

[[bubbles]]
key = "q"
x = 700
y = 300
"""

# The 'a' bubble's region: the bubble is 48 px at (300, 400); the
# region adds headroom for the ring and the brightened states.
# diff_region's own convention is (x0, y0, x1, y1) EXCLUSIVE-END —
# the M2 rewrite first packed width/height here, every render row
# compared an empty range, and the lanes read "0 px changed — the
# bubble did not render" while the probe branch's kept shots showed
# the bubbles painted exactly where they should be (the detector's
# convention bug, not the renderer's).
# The proof seat's output is 1280x720 (sway.conf) — the seat pointer
# spans it (the gesture lane's pointer needs the same geometry the
# scene clamps against).
OUTPUT_PX = (1280, 720)
A_REGION = (280, 380, 380, 480)
# The 'a' bubble's ring band, one point on it: the bubble is 48 px at
# (300, 400), so the center is (324, 424) and the ring band sits
# 20..24 px from it — (324, 446) is 22 px below the center, inside
# the band the play mode makes interactive (the ring gesture's lane).
RING_CLICK_PX = (324, 446)
# The scene rows' cursor park (night-cybergym-11, the CI round):
# the ambient openings paint beside the pointer — the event-
# horizon hover bends the lensing dust toward the approached ring
# and leans that ring toward the pointer — so a frame shot with
# the cursor standing on a gesture ring carries paint the base
# frame (cursor wherever the bind left it) does not. The mode
# flip's row measures the MODE's own paint — the flip repaints,
# the restore exact — so the cursor parks at ONE neutral station,
# far from every ring's approach zone (the 'a' ring at (324, 424)
# and the 'q' ring at (724, 324), both hundreds of px away),
# before every compared frame. pr_edit's own CURSOR_PARK law,
# carried to this battery.
CURSOR_PARK = (1000, 660)
REGION_CHANGED_MIN = 300      # px that must differ when the scene answers
REGION_QUIET_MAX = 250        # px that may differ when it must not
LETTER_LATENCY_MAX_S = 0.200  # the generous CI bound (path is sub-ms)
BURST_KEYS = 60
BURST_GAP_S = 0.003
SETTLE_S = 0.4                # the commit + repaint settle
POINTER_BIND_S = 0.5           # the wl_pointer bind settle (pr_edit's law)


class _PlayerReader:
    """The player's stdout, read as a live stream with per-char
    arrival timestamps (the player flushes per letter, so each char
    arrives in its own chunk)."""

    def __init__(self, fd: int) -> None:
        self.letters: deque[tuple[str, float]] = deque()
        self.marker_seen = threading.Event()
        self.gate_on_seen = threading.Event()
        self.player_stopped = threading.Event()
        # night-cybergym-8: the black-hole birth's landing line — the
        # bounded one-shot welcome's own end. The measuring batteries
        # wait for it (their windows open on the landed, quiet
        # player). night-cybergym-11: the opening is one of FIVE now
        # and every landing line ends in "the world stands" — the
        # stable marker every battery waits on, whatever the [zxq]
        # sheet's opening names.
        self.landed_seen = threading.Event()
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
            if "[set]" in self._tail or "[play]" in self._tail:
                self.marker_seen.set()
                self._tail = ""
            if "gate: on" in "".join(self.text):
                self.gate_on_seen.set()
            if "player stopped" in "".join(self.text):
                self.player_stopped.set()
            if "the world stands" in "".join(self.text):
                self.landed_seen.set()

    def snapshot(self) -> str:
        """The player's accumulated output, truncated — the hang's
        own words (eprintln spam, a panic, or telling silence).
        night-cybergym-17's trace round: 2000 chars — the instrument
        lane needs the whole event stream around the failure, not
        the last four lines."""
        text = "".join(self.text)
        return repr(text[-2000:]) if text else "(no output beyond the banner lane)"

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
        awaited key at a time, so nothing else arrives in between).

        The caller's contract: `since` is captured BEFORE the
        stimulus, never after. The player can print the letter in
        under a millisecond while the caller's own after-the-press
        bookkeeping (a device destroy is a slow sysfs teardown) still
        runs — a since captured after the press discards the very
        letter it waits for and the await times out on a letter the
        reader already holds. The row-2 ghost the probe's logger
        caught was exactly that: the letter in the deque, discarded
        as stale, a five-second wait for the already-arrived."""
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
        # The plant row accepts the idempotent lane's answer too: the
        # contract is the tap stands AND the grant is armed — attach
        # guarantees both shapes, a fresh plant and a re-grant
        # (night-latenight-1) alike.
        rc, out = _run(binary, ["attach"], sudo_user=handover_user)
        if not (rc == 0 and ("tap attached" in out or "tap is already attached" in out)):
            ledger.fail_row("the window battery plants the tap", f"rc={rc}: {out[:200]}")
            return

        # The workdir plants OUTSIDE the danger lanes (the oQs-ZADC
        # law): the battery's config home obeys the product's path law.
        workdir = safe_workdir("zenproof-", handover_user)
        runtime_dir = os.path.join(workdir, "run")
        config_dir = os.path.join(workdir, "config")
        shots = os.path.join(workdir, "shots")
        os.mkdir(runtime_dir)
        os.mkdir(shots)
        # night-cybercryo-1: the sealed plant, its shape pinned to
        # the HEXAGON this battery's click rows were calibrated
        # against — the product's default moved to the oQs with the
        # rebrand. The plant writes 0600 (night-masterzen-4: the
        # product refuses a group/world-writable config — the battery
        # obeys its own law).
        plant_settings(config_dir, PROOF_CONFIG, style="hexagon")
        subprocess.run(
            ["chown", "-R", handover_user, workdir], check=True, timeout=15
        )
        os.chmod(runtime_dir, 0o700)

        # The uinput grant (night-latenight-1): the attach above
        # armed it for this user — the player opens the node through
        # the kernel's own arithmetic. No chmod, no group, no root:
        # the desktop's exact shape, proven on the CI seat.
        if _probe_as_user(handover_user, "-r", "-w") == 0:
            ledger.info(
                "the uinput grant",
                "/dev/uinput opens for the player — armed and verified by "
                "`sudo zenictra attach`",
            )
        else:
            ledger.fail_row(
                "the uinput grant",
                "test -r -w /dev/uinput as the player refused — attach did not arm the grant",
            )
            return

        # The seat's own pre-flight: sway must exist on this host —
        # the proof seat's environment fact, named before the wait
        # (a missing binary answers "command not found" into the log
        # and the wait would burn twenty seconds learning it).
        sway_bin = shutil.which("sway")
        if sway_bin is None:
            ledger.fail_row(
                "the headless compositor session comes up",
                "sway is not installed on this host — the proof seat's compositor: "
                "install it (pacman -S sway / apt-get install sway) and re-run",
            )
            return
        # The pixel rows' own pre-flight: grim must exist beside sway
        # — the proof seat's screenshot tool, named before the wait.
        if shutil.which("grim") is None:
            ledger.fail_row(
                "the headless compositor session comes up",
                "grim is not installed on this host — the proof seat's screenshot "
                "tool: install it (pacman -S grim / apt-get install grim) and re-run",
            )
            return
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
                # The seat died or never bound: the log carries the
                # verdict. Name it in the row and KEEP the workdir —
                # the next run and the owner read the same log.
                sway_log.flush()
                sway_log.seek(0)
                tail = sway_log.read().decode(errors="replace").strip()[-400:]
                alive = sway.poll() is None
                ledger.fail_row(
                    "the headless compositor session comes up",
                    f"no wayland socket in {runtime_dir} after 20 s "
                    f"(sway pid {sway.pid}, "
                    f"{'alive' if alive else f'exited rc={sway.returncode}'}): "
                    f"{tail or '(the log is empty)'}",
                )
                sway.terminate()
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
                ledger, binary, handover_user, runtime_dir, display, shots, config_dir
            )
        finally:
            # The compositor teardown: SIGTERM to sway, then the dir —
            # the dir EXCEPT on a seat failure, where the sway log is
            # the evidence the next run and the owner read.
            if sway.poll() is None:
                sway.send_signal(signal.SIGTERM)
                try:
                    sway.wait(timeout=10)
                except subprocess.TimeoutExpired:
                    sway.kill()
            sway_log.close()
            if display is not None:
                shutil.rmtree(workdir, ignore_errors=True)
            else:
                print(
                    f"nightproof: the seat failed — the workdir stays at "
                    f"{workdir} (sway.log inside) for the next read",
                    flush=True,
                )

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
    config_dir: str,
) -> None:
    with Step(ledger, "the player starts against the session"):
        player = subprocess.Popen(
            _env_user(handover_user, runtime_dir, display)
            + [
                "ZENICTRA_TRACE=1",
                f"XDG_CONFIG_HOME={config_dir}", binary, "on", "-v",
            ],
            stdout=subprocess.PIPE,
            # The player's eprintln diagnostics (poll errors, scene
            # errors, panics) ride the SAME stream the reader consumes —
            # the first live run lost the hang's answer to DEVNULL.
            stderr=subprocess.STDOUT,
        )
        assert player.stdout is not None
        reader = _PlayerReader(player.stdout.fileno())
        if not reader.gate_on_seen.wait(10.0):
            ledger.fail_row(
                "`on` starts the player against the live compositor",
                "the gate-on banner never arrived within 10 s — "
                f"the player's own output: {reader.snapshot()}",
            )
            player.kill()
            return
        ledger.pass_row(
            "`on` starts the player against the live compositor",
            "the gate-on banner arrived; the scene lives on the Top layer",
        )

        try:
            _latency_rows(ledger, reader)
            # ONE seat pointer for the whole session (pr_edit's own
            # shape): the scene rows and the window rows share the
            # pointer the seat already knows — a SECOND pointer opened
            # after the first closed is a seat-capability flap no
            # battery had ever exercised, and the window row's first
            # live run went silent exactly there (events delivered to
            # a seat that had stopped and restarted its pointer
            # capability mid-session). One pointer, one capability,
            # the whole lane.
            pointer = SeatPointer(runtime_dir, display, *OUTPUT_PX)
            try:
                pointer.open()
            except SeatPointerError as exc:
                ledger.fail_row(
                    "the battery's seat pointer binds",
                    f"the seat pointer never opened: {exc}",
                )
                return
            # The bind settle (pr_edit's POINTER_BIND_S law): the
            # player binds its wl_pointer only when the seat announces
            # the pointer capability THIS pointer raises.
            time.sleep(POINTER_BIND_S)
            try:
                _scene_rows(ledger, handover_user, runtime_dir, display, shots, reader, pointer)
                _window_rows(
                    ledger, handover_user, runtime_dir, display, shots, reader, config_dir,
                    pointer
                )
            finally:
                pointer.close()
            _burst_rows(ledger, reader)
            _off_rows(ledger, binary, handover_user, reader, player)
            _sigint_rows(ledger, binary, handover_user, runtime_dir, display, config_dir)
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
                # The key is RELEASED before the next press: a
                # latency probe holds nothing. The first M2 run
                # pressed ten keys and let the keyboard die with
                # them down — the kernel's destroy-time release
                # synthesis raced the row-2 await on both arches;
                # the probe branch replayed the arrival at +11 ms
                # over a quiet fixture, so the quiet fixture is
                # what the battery keeps.
                keyboard.release(code)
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


def _toggle_edit(
    reader: "_PlayerReader",
    pointer: SeatPointer,
) -> bool:
    """One mode toggle through the ring gesture — three right-clicks
    on the 'a' bubble's ring, awaited on the player's [set]/[play]
    marker (night-masterzen-1: the terminal verb is retired with its
    bell — the overlay's own lanes are the edit mode's only entries).
    The event is cleared BEFORE the first click so a stale marker from
    an earlier stage can never satisfy this wait (the race-free
    order)."""
    reader.marker_seen.clear()
    for _ in range(3):
        pointer.click_right(*RING_CLICK_PX)
    got = reader.marker_seen.wait(5.0)
    time.sleep(SETTLE_S)
    return got


def _scene_rows(
    ledger: Ledger,
    handover_user: str,
    runtime_dir: str,
    display: str,
    shots: str,
    reader: "_PlayerReader",
    pointer: SeatPointer,
) -> None:
    with Step(ledger, "the scene renders — pixel facts"):
        shot_base = os.path.join(shots, "base.png")
        shot_pressed = os.path.join(shots, "pressed.png")
        shot_released = os.path.join(shots, "released.png")
        shot_edit = os.path.join(shots, "edit.png")
        shot_play2 = os.path.join(shots, "play2.png")
        # The boot-open rows' own slice (night-cybermaster-5): the
        # panel's interior clear of every bubble — the header's
        # chrome and the first rows' ink live here and nothing else
        # does, so the slice reads the WINDOW alone, never a bubble
        # that happens to sit under the panel's edge.
        boot_slice = (400, 120, 880, 240)

        # Row: the window stands open at boot (night-cybermaster-5,
        # the owner's ask: `zenictra on` starts with the oQs-control
        # already standing — no console click needed). The opening
        # cinematic owns the canvas until it lands; the world's
        # first frame after the landing carries the panel, read
        # here against the sway-empty warm frame BEFORE any click.
        if not reader.landed_seen.wait(12.0):
            ledger.fail_row(
                "the window stands open at boot",
                f"the opening never landed within 12 s — the player's own output: "
                f"{reader.snapshot()}",
            )
            return
        time.sleep(SETTLE_S)
        shot_open_boot = os.path.join(shots, "open_boot.png")
        if not _grim(handover_user, runtime_dir, display, shot_open_boot):
            ledger.fail_row(
                "the window stands open at boot", "grim never answered on the boot shot"
            )
            return
        _, _, _, warm_rows = read_png(os.path.join(shots, "warm.png"))
        _, _, _, boot_rows = read_png(shot_open_boot)
        painted_boot = diff_region(warm_rows, boot_rows, boot_slice)
        if painted_boot > REGION_CHANGED_MIN:
            ledger.pass_row(
                "the window stands open at boot",
                f"{painted_boot} px of the panel's interior painted before any click — "
                "the world's first frame carries the window",
            )
        else:
            ledger.fail_row(
                "the window stands open at boot",
                f"only {painted_boot} px painted in the panel's slice — the window "
                "did not stand open at the boot",
            )
            return

        # Row: the console click folds the standing window — the
        # door toggles (the click that OPENED it before
        # night-cybermaster-5 now FOLDS it). The fold's fade is
        # 180 ms; the settle carries it. The evidence is twofold:
        # the panel's ink LEFT (a big diff against the open frame)
        # and the slice reads the bare desktop again (quiet against
        # the warm frame).
        pointer.click(1244, 36)
        time.sleep(SETTLE_S)
        shot_fold_boot = os.path.join(shots, "fold_boot.png")
        if not _grim(handover_user, runtime_dir, display, shot_fold_boot):
            ledger.fail_row(
                "the console click folds the standing window",
                "grim never answered on the fold shot",
            )
            return
        _, _, _, fold_rows = read_png(shot_fold_boot)
        left_boot = diff_region(boot_rows, fold_rows, boot_slice)
        residue_boot = diff_region(warm_rows, fold_rows, boot_slice)
        if left_boot > REGION_CHANGED_MIN and 0 <= residue_boot <= REGION_QUIET_MAX:
            ledger.pass_row(
                "the console click folds the standing window",
                f"{left_boot} px left the panel's slice on the console's click, "
                f"{residue_boot} px of residue — the door toggles",
            )
        else:
            ledger.fail_row(
                "the console click folds the standing window",
                f"{left_boot} px left (want > {REGION_CHANGED_MIN}), "
                f"{residue_boot} px of residue (want <= {REGION_QUIET_MAX})",
            )
            return

        # Baseline: the player is live in play mode — the configured
        # bubbles sit at their proof coordinates, no key has arrived.
        # The cursor parks first (the CI round's law above): every
        # compared frame below carries the pointer at the same
        # neutral station, so the ambient's proximity paint and the
        # compositor's own cursor sprite cancel in every diff.
        pointer.move(*CURSOR_PARK)
        time.sleep(SETTLE_S)
        if not _grim_retry(handover_user, runtime_dir, display, shot_base):
            ledger.fail_row(
                "the scene renders — pixel facts",
                "grim failed on the baseline shot",
            )
            return

        # Row 1: the scene rendered at startup — the warm shot (taken
        # BEFORE `on`) differs from the baseline exactly where the
        # 'a' bubble lives.
        _, _, _, warm_rows = read_png(os.path.join(shots, "warm.png"))
        _, _, _, base_rows = read_png(shot_base)
        startup = diff_region(warm_rows, base_rows, A_REGION)
        if startup > REGION_CHANGED_MIN:
            ledger.pass_row(
                "the scene renders the configured bubbles at startup",
                f"{startup} px changed in the 'a' bubble's region "
                "(48 px bubble at (300, 400)) — before any key arrived",
            )
        else:
            ledger.fail_row(
                "the scene renders the configured bubbles at startup",
                f"only {startup} px changed — the bubble did not render",
            )

        # Row 2: the press feedback — 'a' keydown brightens the
        # bubble, the keyup restores it. The pair comparison cancels
        # the proof seat's cursor (the injected pointer parked it
        # inside the region; it sits in BOTH frames).
        # The press's clock starts BEFORE the stimulus (await_letter's
        # own contract): the player answers in under a millisecond,
        # while a since captured after the press-plus-destroy would
        # discard the already-arrived letter as stale.
        press_since = time.monotonic()
        with UinputKeyboard() as keyboard:
            keyboard.press(30)
        if reader.await_letter("a", press_since, 5.0) is None:
            ledger.fail_row(
                "the scene renders — pixel facts",
                "the 'a' that must brighten its bubble never arrived",
            )
            return
        time.sleep(SETTLE_S)
        if not _grim(handover_user, runtime_dir, display, shot_pressed):
            ledger.fail_row(
                "the scene renders — pixel facts",
                "grim failed on the pressed shot",
            )
            return
        with UinputKeyboard() as keyboard:
            keyboard.release(30)
        time.sleep(SETTLE_S)
        if not _grim(handover_user, runtime_dir, display, shot_released):
            ledger.fail_row(
                "the scene renders — pixel facts",
                "grim failed on the released shot",
            )
            return
        _, _, _, pressed_rows = read_png(shot_pressed)
        _, _, _, released_rows = read_png(shot_released)
        feedback = diff_region(pressed_rows, released_rows, A_REGION)
        if feedback > REGION_CHANGED_MIN:
            ledger.pass_row(
                "the press feedback brightens the bubble and the keyup restores it",
                f"{feedback} px differ between the pressed and released frames",
            )
        else:
            ledger.fail_row(
                "the press feedback brightens the bubble and the keyup restores it",
                f"only {feedback} px differ — the press feedback did not answer",
            )

        # Row 3: the ring gesture flips the edit mode — the ring
        # repaints, and the gesture again restores the play frame
        # exactly. The gesture rides the session's ONE shared
        # pointer (the terminal verb is retired, night-masterzen-1:
        # the overlay's own lanes are the mode's only entries; the
        # bind settle already rode the battery's open).
        if not _toggle_edit(reader, pointer):
            ledger.fail_row(
                "the ring gesture flips the edit mode",
                "the [set] marker never arrived on the gesture lane",
            )
            return
        pointer.move(*CURSOR_PARK)
        time.sleep(SETTLE_S)
        if not _grim(handover_user, runtime_dir, display, shot_edit):
            ledger.fail_row(
                "the ring gesture flips the edit mode", "grim failed on the edit shot"
            )
            return
        if not _toggle_edit(reader, pointer):
            ledger.fail_row(
                "the ring gesture flips the edit mode",
                "the [play] marker never arrived on the gesture lane",
            )
            return
        pointer.move(*CURSOR_PARK)
        time.sleep(SETTLE_S)
        if not _grim(handover_user, runtime_dir, display, shot_play2):
            ledger.fail_row(
                "the ring gesture flips the edit mode", "grim failed on the play shot"
            )
            return
        _, _, _, edit_rows = read_png(shot_edit)
        _, _, _, play2_rows = read_png(shot_play2)
        edited = diff_region(base_rows, edit_rows, A_REGION)
        restored = diff_region(base_rows, play2_rows, A_REGION)
        if edited > REGION_CHANGED_MIN and restored < REGION_QUIET_MAX:
            ledger.pass_row(
                "the ring gesture flips the edit mode",
                f"{edited} px repainted under the edit ring; the play frame restored "
                f"({restored} px from baseline)",
            )
        else:
            ledger.fail_row(
                "the ring gesture flips the edit mode",
                f"edit diff {edited} px, restore diff {restored} px — the mode flip did "
                "not repaint (or did not restore)",
            )

        # Row 2b: the ring click replays through and the desktop
        # lives (night-cybergym-17, the owner's frozen-desktop
        # report: a play-mode click on a bubble's ring froze the
        # cursor mid-gesture and every click on the desktop died
        # until a TTY turned the player off). The bug was the ECHO:
        # the replay injected its synthetic press while the input
        # region stood EMPTY, the compositor delivered the held
        # button back to its grab holder — this surface — and the
        # echo re-armed another replay, an infinite loop whose last
        # down never met its release (the implicit grab held
        # forever). The echo law drops our own word coming home.
        # The proof this battery owns: after the ring click, the
        # player still answers — the window rows below open the
        # oQs-control window through the console's own click lane,
        # the exact answer the frozen desktop never gave. The row
        # rides AFTER the toggle rows (the first placement, before
        # them, starved the gesture lane — the echo's own settle
        # needs the window clean). The click rides the ring's own
        # band (RING_CLICK_PX), play mode (the battery's mode
        # here), the left button.
        reader.marker_seen.clear()
        pointer.click(*RING_CLICK_PX)
        time.sleep(SETTLE_S)
        # The player must still live: the gate line never printed a
        # stop, and the console click below still opens the window
        # (the region restored — the loop would have left it empty
        # and the console dead).
        if reader.player_stopped.is_set():
            ledger.fail_row(
                "the ring click replays through and the desktop lives",
                "the player died on the ring click — the replay loop",
            )
            return
        ledger.pass_row(
            "the ring click replays through and the desktop lives",
            "the ring's synthetic press echoed home and was dropped — "
            "the player answered (night-cybergym-17's echo law)",
        )
        # The settle before the window rows: the replay's own
        # Release (the player's drain closes the pass-through
        # window and restores the region) needs one loop pass to
        # land, and the click's own settle (SETTLE_S above) may
        # race the drain — the window rows' console click rides a
        # region that must already stand restored, so the cursor
        # parks at the neutral station and the settle doubles.
        pointer.move(*CURSOR_PARK)
        time.sleep(SETTLE_S)


def _window_rows(
    ledger: Ledger,
    handover_user: str,
    runtime_dir: str,
    display: str,
    shots: str,
    reader: "_PlayerReader",
    config_dir: str,
    pointer: SeatPointer,
) -> None:
    """night-cybergym-3, the drag-by-header park, end to end: the
    oQs console's click opens the window, the header GRIP drags it,
    the release parks it, and the park PERSISTS — the save banner
    names the place and the config file carries it (the player once
    never drained the park queue: the window dragged live and
    returned to the center on the next `on` — the exact half-wired
    gap this row exists to kill; the grip's release was dead code
    the same row caught live). The row leaves the window where it
    parked: a stray click never closes it (the only-button law,
    night-cybergym-5), and no later row needs it closed — the
    burst rows are keyboard-driven, the off and sigint rows are the
    CLI's own verbs.

    The paint-sync law (pr_edit's round-2 catch, carried here): a
    press on a pixel that was click-through BEFORE the window opened
    is interactive only once the modal region's commit lands at the
    compositor — the PAINT is the sync (a human sees the window
    before dragging its header), so the row polls the window region
    to paint before the grip press, and every failure carries the
    step's own evidence (the region diff, the player's output, the
    config's window lines)."""
    with Step(ledger, "the window drags by its header grip and the park persists"):
        # The oQs console: the reserved top-right corner on this seat
        # (console_home(1280, 48) = (1220, 12); the click lands at its
        # center). A play-mode left click opens the window.
        console_click = (1244, 36)
        # The centered window on this seat (night-cybergym-4, the
        # fixed frame): the panel is 554 wide (553 of content, the
        # even law's rounding) and 530 tall — it FITS the 720-tall
        # seat now, centered at (363, 95). The grip row (the dashes
        # strip the owner drew) spans the first row's 26 px; its
        # center is (363 + 10 + 533/2, 95 + 10 + 26/2) = (639, 118).
        grip = (639, 118)
        # The drag's waypoint: the grab offset is (639-363, 118-95) =
        # (276, 23), so a release at (450, 118) parks the panel at
        # (450-276, 118-23) = (174, 95) — on screen, no clamp (the
        # frame is shorter than the canvas).
        waypoint = (450, 118)
        park = (174, 95)
        window_region = (300, 0, 1000, 720)  # the panel's span, generous
        shot_open = os.path.join(shots, "window_open.png")
        shot_parked = os.path.join(shots, "window_parked.png")

        def _fail(detail: str) -> None:
            # The evidence lane: the player's own words plus the
            # config's own window lines — the step's whole state.
            try:
                with open(
                    os.path.join(config_dir, "zenictra", "zenictra.toml"),
                    encoding="utf-8",
                ) as fh:
                    cfg_window = [
                        line.strip()
                        for line in fh.read().splitlines()
                        if "window" in line
                    ]
            except OSError as exc:
                cfg_window = [f"(the config does not read: {exc})"]
            ledger.fail_row(
                "the window drags by its header grip and the park persists",
                f"{detail} — the player's own output: {reader.snapshot()}; "
                f"the config's window lines: {cfg_window}",
            )

        # Open: a play-mode click on the oQs console — on the
        # session's ONE shared pointer (its bind already settled
        # at the battery's open).
        pointer.click(*console_click)
        # The paint-sync (pr_edit's round-2 law, carried): poll the
        # window region until the panel paints BEFORE any further
        # press — a press on pre-window click-through pixels is
        # interactive only once the modal region's commit lands,
        # and the paint is the observable proof it landed. The poll
        # reads the DIFF, not grim's own success: a screenshot that
        # lands between the click and the commit reads the bare
        # desktop, and the panel's paint rides its own frame's tail
        # (the backdrop's craft added its milliseconds to the
        # window's paint - the first live run lost the open exactly
        # to this race, and the probe's law is to wait for the
        # paint, not to win it).
        _, _, _, base_rows = read_png(os.path.join(shots, "base.png"))
        deadline = time.monotonic() + 15.0
        painted = -1
        probe_shot = os.path.join(shots, "window_probe.png")
        while time.monotonic() < deadline:
            if not _grim_retry(
                handover_user, runtime_dir, display, probe_shot, tries=1
            ):
                _fail("grim never answered on the open probe")
                return
            _, _, _, probe_rows = read_png(probe_shot)
            painted = diff_region(base_rows, probe_rows, window_region)
            if painted >= REGION_CHANGED_MIN:
                break
            time.sleep(0.2)
        if painted < REGION_CHANGED_MIN:
            _fail(
                f"the window never painted after the console click "
                f"(region diff {painted} px, wanted > "
                f"{REGION_CHANGED_MIN})"
            )
            return
        if not _grim(handover_user, runtime_dir, display, shot_open):
            _fail("grim failed on the open shot")
            return
        # Drag: press the grip, walk, release — the release parks.
        pointer.move(*grip)
        time.sleep(SETTLE_S)
        pointer.press()
        time.sleep(SETTLE_S)
        pointer.move(*waypoint)
        time.sleep(SETTLE_S)
        pointer.release()
        # The park's save banner: the persist lane's own words —
        # matched by PREFIX so a place arithmetic that differs from
        # the row's own expectation still reports its truth (the
        # banner's coordinates are the evidence, not the row's).
        deadline = time.monotonic() + 5.0
        banner_line = None
        while time.monotonic() < deadline:
            for line in "".join(reader.text).splitlines():
                if "oQs-control window saved at (" in line:
                    banner_line = line.strip()
                    break
            if banner_line is not None:
                break
            time.sleep(0.02)
        if banner_line is None:
            _fail("the park's save banner never arrived")
            return
        if not _grim(handover_user, runtime_dir, display, shot_parked):
            _fail("grim failed on the parked shot")
            return
        # The window visibly moved: the open frame and the parked
        # frame differ where a 554-wide panel traveled 189 px left.
        _, _, _, open_rows = read_png(shot_open)
        _, _, _, parked_rows = read_png(shot_parked)
        moved = diff_region(open_rows, parked_rows, (0, 0, 1280, 720))
        # The config carries the park: the unified file's own
        # window lines (the next `on` reads them — the boot half
        # is pinned by the scene tests' parked-origin law).
        try:
            with open(
                os.path.join(config_dir, "zenictra", "zenictra.toml"),
                encoding="utf-8",
            ) as fh:
                config_text = fh.read()
        except OSError as exc:
            _fail(f"the unified config does not read: {exc}")
            return
        has_place = (
            f"window_x = {park[0]}" in config_text
            and f"window_y = {park[1]}" in config_text
        )
        # night-cybermaster-4, the owner's revision: the TITLE is a
        # handle too - the whole header block is the grip now (the
        # first row alone before). The panel stands parked at
        # (174, 95); the title is the header's second row (y 136..162,
        # its center line 149) riding the panel's midline (x 450). The
        # grab offset is (450 - 174, 149 - 95) = (276, 54), so a
        # release at (560, 149) parks the panel at (560 - 276,
        # 149 - 54) = (284, 95) - the second park is the evidence
        # that the press on the title grabbed the window at all (a
        # press the header did not take would scroll nothing and park
        # nothing: no banner, no place).
        title = (450, 149)
        title_waypoint = (560, 149)
        title_park = (284, 95)
        shot_titled = os.path.join(shots, "window_titled.png")
        pointer.move(*title)
        time.sleep(SETTLE_S)
        pointer.press()
        time.sleep(SETTLE_S)
        pointer.move(*title_waypoint)
        time.sleep(SETTLE_S)
        pointer.release()
        # The second park's save banner names the second place.
        deadline = time.monotonic() + 5.0
        title_banner = None
        wanted_banner = f"window saved at ({title_park[0]}, {title_park[1]})"
        while time.monotonic() < deadline:
            for line in "".join(reader.text).splitlines():
                if wanted_banner in line:
                    title_banner = line.strip()
                    break
            if title_banner is not None:
                break
            time.sleep(0.02)
        if title_banner is None:
            _fail("the title drag's save banner never arrived")
            return
        if not _grim(handover_user, runtime_dir, display, shot_titled):
            _fail("grim failed on the titled shot")
            return
        _, _, _, titled_rows = read_png(shot_titled)
        title_moved = diff_region(parked_rows, titled_rows, (0, 0, 1280, 720))
        try:
            with open(
                os.path.join(config_dir, "zenictra", "zenictra.toml"),
                encoding="utf-8",
            ) as fh:
                title_text = fh.read()
        except OSError as exc:
            _fail(f"the unified config does not read after the title drag: {exc}")
            return
        title_has_place = (
            f"window_x = {title_park[0]}" in title_text
            and f"window_y = {title_park[1]}" in title_text
        )
        if (
            moved > REGION_CHANGED_MIN
            and has_place
            and title_moved > REGION_CHANGED_MIN
            and title_has_place
        ):
            ledger.pass_row(
                "the window drags by its header grip and the park persists",
                f"{moved} px moved on the grip-row drag; the banner "
                f"'{banner_line}' printed and the unified config "
                f"carries window_x = {park[0]}, window_y = {park[1]} "
                "— the next `on` opens the window where it was parked; "
                f"{title_moved} px moved on the TITLE drag (the whole "
                "header block is the handle, night-cybermaster-4); the "
                f"banner '{title_banner}' printed and the unified config "
                f"carries window_x = {title_park[0]}, window_y = {title_park[1]}",
            )
        else:
            _fail(
                f"grip-row drag moved {moved} px, the config carries its "
                f"place: {has_place}, the banner said '{banner_line}'; "
                f"the title drag moved {title_moved} px (wanted > "
                f"{REGION_CHANGED_MIN} each), the config carries its "
                f"place: {title_has_place}, the banner said '{title_banner}'"
            )
        # The settle before the burst rows (the pointer still, the
        # banner printed); the window stays open — nothing under it
        # answers a stray click while it stands.
        time.sleep(SETTLE_S)

    with Step(ledger, "a held resize covers the window and the cover lifts after the release"):
        # night-cybermaster-4's follow-up (the owner's curtain over a
        # resize): the panel stands parked at (284, 95) by the title
        # drag, 554 wide and 530 tall. The bottom-edge strip (the
        # resize grip, the panel's last 10 px pad) spans y 615..625;
        # its center x is the panel's midline, 284 + 277 = 561. A
        # press there starts the confirm clock; a hold past 200 ms
        # freezes the window and covers its contents; the height
        # follows the finger under the cover; the release holds the
        # cover 200 ms more, then the estate shows again.
        strip = (561, 620)
        grown = (561, 700)  # +80 px: 530 -> 610, inside the band and under the seat's ceiling
        # The title's band (the centered title, its row's full height)
        # and the viewport's middle: where the estate's ink lives.
        title_band = (370, 136, 730, 162)
        shot_covered = os.path.join(shots, "window_resize_covered.png")
        shot_reopened = os.path.join(shots, "window_resize_reopened.png")
        row_name = "a held resize covers the window and the cover lifts after the release"

        def _fail_cover(detail: str) -> None:
            ledger.fail_row(row_name, f"{detail} — the player's own output: {reader.snapshot()}")

        def bright(rows: list[list[int]], x: int, y: int) -> int:
            pixel = rows[y][x]
            return ((pixel >> 16) & 0xFF) + ((pixel >> 8) & 0xFF) + (pixel & 0xFF)

        def lit(rows: list[list[int]], region: tuple[int, int, int, int], floor: int) -> int:
            # A lit pixel reads brighter than the covered panel's own
            # scrim by a clear margin - whatever the seat's desktop
            # shows through the panel's opacity.
            x0, y0, x1, y1 = region
            return sum(
                1
                for y in range(y0, y1)
                for x in range(x0, x1)
                if bright(rows, x, y) > floor + 24
            )

        def scrim_level(rows: list[list[int]], region: tuple[int, int, int, int]) -> int:
            x0, y0, x1, y1 = region
            levels = sorted(bright(rows, x, y) for y in range(y0, y1) for x in range(x0, x1))
            return levels[len(levels) // 2]

        pointer.move(*strip)
        time.sleep(SETTLE_S)
        pointer.press()
        # The hold crosses the confirm window: frozen and covered.
        time.sleep(SETTLE_S)
        pointer.move(*grown)
        time.sleep(SETTLE_S)
        if not _grim(handover_user, runtime_dir, display, shot_covered):
            _fail_cover("grim failed on the covered shot")
            return
        pointer.release()
        # The release lag elapses: the cover lifts.
        time.sleep(SETTLE_S)
        if not _grim(handover_user, runtime_dir, display, shot_reopened):
            _fail_cover("grim failed on the reopened shot")
            return
        _, _, _, titled_rows = read_png(shot_titled)
        _, _, _, covered_rows = read_png(shot_covered)
        _, _, _, reopened_rows = read_png(shot_reopened)
        floor = scrim_level(covered_rows, title_band)
        lit_before = lit(titled_rows, title_band, floor)
        lit_covered = lit(covered_rows, title_band, floor)
        lit_reopened = lit(reopened_rows, title_band, floor)
        # The panel grew under the cover: the taller panel's new BOTTOM
        # RIM (the band 2 px outside its bottom edge, y 703..707 at
        # the height 610 - the rim wears the live color's dark twin,
        # never the scrim, so it differs from whatever the seat shows
        # beneath: a black desktop would hide the scrim's growth) and
        # the strip it now covers differ between the parked frame
        # (the panel 530 tall, its bottom rim at y 623..627, outside
        # this region) and the covered one.
        grew = diff_region(titled_rows, covered_rows, (280, 630, 840, 712))
        # The estate came back: the covered and reopened frames differ
        # where the rows are.
        reopened = diff_region(covered_rows, reopened_rows, (300, 130, 820, 600))
        # The pointer parked away from the window for the rows that follow.
        pointer.move(*CURSOR_PARK)
        if (
            lit_before > 100
            and lit_covered < lit_before // 10
            and lit_reopened > lit_before // 2
            and grew > REGION_CHANGED_MIN
            and reopened > REGION_CHANGED_MIN
        ):
            ledger.pass_row(
                row_name,
                f"the title's band lit {lit_before} px parked, {lit_covered} px under the "
                f"cover (frozen resize, the height 530 -> 610), {lit_reopened} px after the "
                f"release lag; the taller panel covers {grew} px more of the seat and the "
                f"estate's return moved {reopened} px",
            )
        else:
            _fail_cover(
                f"the title's band lit {lit_before} px parked, {lit_covered} px under the "
                f"cover, {lit_reopened} px after the release (wanted > 100, < a tenth, > a "
                f"half); the taller panel covers {grew} px more of the seat and the "
                f"estate's return moved {reopened} px (wanted > {REGION_CHANGED_MIN} each)"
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


def _sigint_rows(
    ledger: Ledger,
    binary: str,
    handover_user: str,
    runtime_dir: str,
    display: str,
    config_dir: str,
) -> None:
    """Ctrl+C's own lane (night-masterclass-4): the terminal's SIGINT
    must stop the player outright — no second terminal, no `off`. A
    second session for it: the main session's player already exited
    through `off` above, and the gate it closed lets this fresh `on`
    start clean."""
    with Step(ledger, "Ctrl+C stops a second session outright"):
        player = subprocess.Popen(
            _env_user(handover_user, runtime_dir, display)
            + [f"XDG_CONFIG_HOME={config_dir}", binary, "on"],
            stdout=subprocess.PIPE,
            # The player's eprintln diagnostics ride the same stream
            # the reader consumes (the first-session shape above).
            stderr=subprocess.STDOUT,
        )
        assert player.stdout is not None
        reader = _PlayerReader(player.stdout.fileno())
        try:
            if not reader.gate_on_seen.wait(10.0):
                ledger.fail_row(
                    "Ctrl+C stops the player",
                    "the second session's gate-on banner never arrived — "
                    f"the player's own output: {reader.snapshot()}",
                )
                return
            # The terminal's ^C delivers SIGINT to the foreground
            # player; the battery delivers the same signal to the
            # same process — the player's own lane is under test.
            os.kill(player.pid, signal.SIGINT)
            if not reader.player_stopped.wait(10.0):
                ledger.fail_row(
                    "Ctrl+C stops the player",
                    "SIGINT never stopped the player — live state: "
                    f"{_player_diag()} — the player's own output: {reader.snapshot()}",
                )
                return
            if "player stopped (terminated)" not in "".join(reader.text):
                ledger.fail_row(
                    "Ctrl+C stops the player",
                    "the player stopped but not through its own termination "
                    f"banner — output: {reader.snapshot()}",
                )
                return
            ledger.pass_row(
                "Ctrl+C stops the player",
                "'player stopped (terminated)' — SIGINT exited without `off`",
            )
            try:
                player.wait(timeout=10)
                ledger.pass_row(
                    "the Ctrl+C'd player is reaped", f"exit {player.returncode}"
                )
            except subprocess.TimeoutExpired:
                ledger.fail_row(
                    "the Ctrl+C'd player is reaped",
                    f"still running 10 s after SIGINT — live state: {_player_diag()}",
                )
        finally:
            if player.poll() is None:
                player.terminate()
                try:
                    player.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    player.kill()
                    player.wait(timeout=10)
