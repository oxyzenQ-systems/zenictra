# SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The crash battery (night-frontier-Z4).

The torn-save impossibility, made empirical: the atomic-save law
(src/config, night-masterzen-4) says a crash mid-save leaves
either the old file or the new one, never a torn one — reasoning
about O_EXCL + write + fsync + rename that no battery has ever
made fail. This battery is the physics proof, and every write it
storms rides the PRODUCT's own save lane:

  - A valid OLD row is planted SEALED (four bubbles at known
    homes — the layout the player LOADS at spawn, through its own
    parser; night-cybermaster-6, the LTS close: a seal-less file
    refuses at spawn now, so the plant rides the same sealed lane
    the product's own writer leaves).
  - The player enters the edit mode through the ring gesture (the
    terminal verb retired with its bell, night-masterzen-1 — the
    overlay's own lanes are the mode's only entries), and the battery
    drags the 'w' bubble to a new home through the seat's virtual
    pointer — press, walk, release, the exact gesture the owner's
    hand makes. The release drops the carry, the loop-top
    persist lane runs, and the unified save writes the NEW bytes
    (the dragged position) through the whole atomic pipeline.
  - The player is SIGKILLed at a randomized offset inside that
    drag-and-save window, and the cycle repeats: plant, spawn,
    edit, drag, kill, judge. Dozens of rounds, every offset the
    OS RNG throws — the crash window is hit from every side.
  - The boot law is proven first, as bytes: a healthy sealed file
    boots UNTOUCHED — the boot-side write died with the migration
    lane (night-cybermaster-6), so the planted row survives a
    whole boot byte-for-byte, and the battery reads it back
    before any storm runs.
  - The judge is the law itself, per cycle: the config on disk
    must equal one of the cycle's OWN two real byte streams —
    the planted bytes or the drag-save's write. The two streams
    are captured LIVE from un-killed reference cycles this very run
    (the 2026-12-23 lesson, named: the judge once hardcoded the
    new stream as a naive text replace of the old one, the
    ONE-file unification changed the save lane's whole shape,
    and twenty-five honest saves read as 'torn' — a stale
    template lying about the product's atomicity; the bytes the
    reference cycles capture cannot go stale because they ARE
    the product's own output, this run, this binary). A file
    that matches neither is a torn save (the new
    prefix over the old tail, a truncated write); a MISSING
    file fails harder (the save never deletes what it did not
    write). The strongest possible equality, no parser
    opinions between the law and the bytes.
  - The stranded-temp census: a crashed save may strand its own
    temp (the law promises the CONFIG, never the temp's corpse),
    so the census is counted and published per run — the number
    a future leak hunt reads, not a hidden embarrassment.

The instrument can FAIL: one torn or missing config in any cycle
is a red row with the cycle number and the file's own bytes named
— the difference between "documented honestly" and "pinned by
battery" is exactly that row's existence.

The kill signal is SIGKILL (kernel-level, uncatchable — the
player's handlers never run), and the offset RNG is the OS's own
(SystemRandom — no two storms are the same storm). What this
battery deliberately does NOT prove, stated: the fsync's power
loss domain (a host power cut behind the page cache is the
hardware's contract, not the kernel's rename atomicity — the law
pinned here is the CRASH window, the process dying mid-save,
which is what a SIGKILL is).

The naming law (the minor-bump-only contract): no verb, no flag,
no new surface — a battery module inside scripts/, riding the
existing supermassive lanes, like sm_survival before it.
"""

from __future__ import annotations

import os
import random
import signal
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

from pr_pointer import SeatPointer, SeatPointerError  # noqa: E402
from pr_tap import plant_settings  # noqa: E402
from pr_window import _PlayerReader  # noqa: E402
from sm_report import Ledger, Step  # noqa: E402

# The OLD config the battery plants: four hold bubbles at known
# homes, valid by the product's own parser (the load gate runs at
# spawn — an invalid planted old fails the battery before any
# crash ran). The 'w' bubble sits at (300, 400), well inside the
# 1280x720 proof seat.
_OLD_CONFIG = (
    '[[bubbles]]\nkey = "w"\nx = 300\ny = 400\n\n'
    '[[bubbles]]\nkey = "a"\nx = 240\ny = 460\n\n'
    '[[bubbles]]\nkey = "s"\nx = 300\ny = 520\n\n'
    '[[bubbles]]\nkey = "d"\nx = 360\ny = 460\n\n'
)

# The drag's waypoint: the grabbed position the release drops is
# the POINTER's home minus the grab offset, so the drag's waypoint
# is chosen to land 'w' exactly at (640, 200): grab at the bubble's
# center, release at (640, 200), and the saved x/y is the release
# point (the click-center law's mirror — the drop settles where
# the pointer stands). The SAVED byte stream itself is never
# hardcoded — the reference cycles capture the product's own
# output live (the 2026-12-23 stale-template lesson).
_DRAG_WAYPOINT = (640, 200)
_GRAB_POINT = (300, 400)  # the 'w' bubble's center in the OLD row
# A point on the 'w' bubble's ring band: the bubble is 48 px at
# (300, 400), so the center is (324, 424) and the band sits 20..24 px
# from it — (324, 446) is inside the band the play mode makes
# interactive (the ring gesture's entry lane).
_RING_CLICK_PX = (324, 446)

# The storm: how many kill cycles the battery runs. Each cycle is
# a fresh player, a fresh old-config plant, one edit-mode entry,
# one drag, and one randomized kill offset inside the
# drag-and-save window — 25 cycles puts the crash window under
# fire from twenty-five sides inside a CI budget of minutes.
_CRASH_CYCLES = 25

# The reference cycles' save-settle budget: the loop-top persist
# runs on the poll wake after the release, so the save banner lands
# within a wake or two — 5 s is the honest ceiling, not the shape.
_SAVE_WAIT_S = 5.0

# The kill offset band, drawn AFTER the drag's release: the drop
# settles, the loop-top persists, the save pipeline runs — the
# whole window from the release to the settled state. Uniform over
# [0, _KILL_OFFSET_MAX_S): too narrow a band would only ever kill
# the same instant, which is a sample of one, not a storm.
_KILL_OFFSET_MAX_S = 0.30

# The mode marker await budget (the [set]/[play] toggle the
# product's own verb rings).
_MARKER_WAIT_S = 5.0
_SETTLE_S = 0.15
# The bind settle (pr_edit's POINTER_BIND_S law): the wl_pointer bind
# is its round trips long; 0.15 was not always enough for the first
# gesture (the CI round-2 catch).
_BIND_S = 0.5

# The seat pointer's output size (the proof seat's own shape).
_OUTPUT_PX = (1280, 720)


def _config_paths(config_home: str) -> tuple[str, str]:
    """(config path, temp prefix) inside the seat's config home."""
    planted_dir = os.path.join(config_home, "zenictra")
    return (
        os.path.join(planted_dir, "zenictra.toml"),
        os.path.join(planted_dir, "zenictra.toml.tmp."),
    )


def _read_config(path: str) -> tuple[bytes | None, str]:
    """The config's bytes, or (None, the named reason)."""
    try:
        with open(path, "rb") as fh:
            return fh.read(), ""
    except FileNotFoundError:
        return None, (
            "the config file is MISSING — the save deleted what it "
            "never wrote"
        )
    except OSError as exc:
        return None, f"the config file does not read: {exc}"


def _stray_temps(prefix: str) -> list[str]:
    """The crashed saves' stranded temps (named, counted)."""
    try:
        return sorted(
            name for name in os.listdir(os.path.dirname(prefix))
            if name.startswith(os.path.basename(prefix))
        )
    except OSError:
        return []


def _clean_temps(prefix: str) -> None:
    """The between-cycles sweep: a stranded temp from cycle N must
    not look like cycle N+1's catch (each cycle judges its own
    corpse only)."""
    directory = os.path.dirname(prefix)
    stem = os.path.basename(prefix)
    try:
        for name in os.listdir(directory):
            if name.startswith(stem):
                os.unlink(os.path.join(directory, name))
    except OSError:
        pass


def _judge_cycle(cycle: int, config_path: str,
                  lanes: list[tuple[str, bytes]]) -> tuple[str, str]:
    """The law itself, one cycle: the config on disk is one of the
    run's own real byte streams (the planted bytes, the
    drag-save's write — all captured live),
    or the row is red with the evidence.

    Returns (verdict, detail): a file whose bytes equal none of the
    lanes is a torn save (the rename's atomicity broke); a missing
    file is the worst tear of all. The equality is against the
    exact byte streams the run itself planted and captured — no
    parser opinions between the law and the bytes, and no
    hardcoded template to go stale (the 2026-12-23 lesson: the
    hardcoded NEW bytes lied about every honest unified save the
    day the ONE-file law changed the save lane's shape).
    """
    data, why = _read_config(config_path)
    if data is None:
        return "torn", f"cycle {cycle}: {why}"
    for name, ref in lanes:
        if data == ref:
            return name, ""
    return "torn", (
        f"cycle {cycle}: the config is none of the run's own byte "
        f"streams ({', '.join(name for name, _ in lanes)}) — a torn "
        f"save survived the rename ({len(data)} B: {data[:120]!r}...)"
    )


def _find_player_pid(user: str, timeout: float = 10.0) -> int | None:
    """The LIVE player's own pid — the sudo wrapper's child, found
    the way the engine's idle witness finds it (ps scan: the
    session user's `zenictra on`). The first live run's catch:
    SIGKILLing the Popen (the sudo wrapper) orphaned the player
    — the wrapper died, the player lived on with the gate open,
    and cycle 2's spawn refused on the live pid. The crash must
    land on the PLAYER, which is the whole point of the physics."""
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        proc = subprocess.run(
            ["ps", "-eo", "pid,user,cmd", "--no-headers"],
            capture_output=True, text=True, timeout=10,
        )
        for line in proc.stdout.splitlines():
            parts = line.split(None, 2)
            if len(parts) == 3 and parts[1] == user \
                    and parts[2].strip().endswith("zenictra on"):
                return int(parts[0])
        time.sleep(0.05)
    return None


def _await_output(reader: _PlayerReader, needle: str,
                  timeout: float) -> bool:
    """True once the player's accumulated output carries the
    needle (polled — the reader's own thread does the reading)."""
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        if needle in "".join(reader.text):
            return True
        time.sleep(0.02)
    return needle in "".join(reader.text)


def _edit_and_drag(pointer: SeatPointer, reader: _PlayerReader,
                   led: Ledger, cycle: int) -> bool:
    """The edit-mode entry and the drag, shared by the reference
    cycle and the kill cycle: three right-clicks on the 'w' ring,
    the marker await, the press-walk-release drag (the release
    itself stays the CALLER's — the kill cycle draws its offset
    first). False with the row already red (the gesture never
    landed)."""
    # The bind settle: the player binds its wl_pointer only when
    # the seat announces the pointer capability THIS pointer
    # raises — the bind is its round trips long, and the gesture
    # needs it landed (the CI round-2 catch: cycle 9's clicks
    # fired at the open, raced the bind, lost).
    time.sleep(_BIND_S)
    reader.marker_seen.clear()
    for _ in range(3):
        pointer.click_right(*_RING_CLICK_PX)
    if not reader.marker_seen.wait(_MARKER_WAIT_S):
        led.fail_row(
            "the crash storm rides the gesture toggle",
            f"cycle {cycle}: the [set] marker never arrived "
            "after three ring right-clicks",
        )
        return False
    time.sleep(_SETTLE_S)

    # The drag — the exact gesture the owner's hand makes, in the
    # two-press law the product's own grab lane demands (pr_edit's
    # catch, carried): a first press on an unselected bubble only
    # SELECTS it (the green ring); the carry attaches on a press on
    # the SELECTED bubble. The old storm pressed ONCE, selected,
    # never attached, and never saved — 25 cycles, "25 old, 0
    # new", a false green that stormed nothing (the reference
    # cycles' awaited save banner named it). The click below
    # selects; the press attaches; the walk drags; the CALLER's
    # release drops and the persist lane saves.
    pointer.click(*_GRAB_POINT)
    time.sleep(_SETTLE_S)
    pointer.press()
    time.sleep(_SETTLE_S)
    pointer.move(*_DRAG_WAYPOINT)
    time.sleep(_SETTLE_S)
    return True


def _spawn_player(seat_env: list[str], binary: str) -> \
        tuple[subprocess.Popen, _PlayerReader]:
    """Spawn the player and wrap its stdout — the shared first
    half of every cycle (reference and kill alike)."""
    player = subprocess.Popen(
        seat_env + [binary, "on"],
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
    )
    assert player.stdout is not None
    return player, _PlayerReader(player.stdout.fileno())


def _reference_cycle(led: Ledger, binary: str, user: str,
                     seat_env: list[str], config_path: str,
                     cycle: int, drag: bool) -> bytes | None:
    """One UN-KILLED cycle that captures a real byte stream the
    storm's judge compares against (the 2026-12-23 stale-template
    fix): `drag=False` boots against the planted row and captures
    the LTS world's own boot law — the healthy sealed file comes
    back UNTOUCHED (the boot-side write died with the migration
    lane, night-cybermaster-6); `drag=True` captures the
    DRAG-SAVE's write (the same cycle shape the kill cycles run,
    minus the kill, awaited to its own save banner).

    Returns the bytes, or None with the row already red (an
    assembly failure — the yardstick the judge needs never
    landed, and the storm refuses to run on a guess)."""
    player, reader = _spawn_player(seat_env, binary)
    try:
        if not reader.gate_on_seen.wait(10):
            led.fail_row(
                "the crash storm spawns its players",
                f"reference cycle {cycle}: the gate-on banner never "
                f"arrived; the player's own words: {reader.snapshot()}",
            )
            return None
        # The LIVE player's own pid — the crash must land on the
        # player, never the sudo wrapper that spawned it.
        player_pid = _find_player_pid(user)
        if player_pid is None:
            led.fail_row(
                "the crash storm finds the live player",
                f"reference cycle {cycle}: no session-user `zenictra on` "
                "process in the table within 10 s — the crash has no "
                "target",
            )
            return None
        if drag:
            pointer = SeatPointer(
                _runtime_dir_from_env(seat_env), _display_from_env(seat_env),
                *_OUTPUT_PX,
            )
            try:
                pointer.open()
                if not _edit_and_drag(pointer, reader, led, cycle):
                    return None
                pointer.release()
            finally:
                pointer.close()
            # The save banner: the persist lane's own words, awaited
            # so the captured bytes are the SETTLED save — never a
            # mid-write sample (the reference IS the law's yardstick;
            # a half-written reference would judge every honest save
            # torn).
            if not _await_output(reader, "saved at (", _SAVE_WAIT_S):
                led.fail_row(
                    "the reference cycle's save lands",
                    f"reference cycle {cycle}: the drag-save banner never "
                    f"arrived within {_SAVE_WAIT_S}s — the player's own "
                    f"words: {reader.snapshot()}",
                )
                return None
        else:
            # The LTS world: the boot writes NOTHING on a healthy
            # sealed file (the migration lane is gone —
            # night-cybermaster-6); the settle covers the spawn's
            # own settling.
            time.sleep(0.5)
        # The reference stream (read BEFORE the kill: the settled
        # state is the yardstick, the corpse merely keeps it).
        data, why = _read_config(config_path)
        if data is None:
            led.fail_row(
                "the reference cycle's stream reads",
                f"reference cycle {cycle}: {why}",
            )
            return None
        # SIGKILL, kernel-level: no save is in flight on an
        # un-killed reference, so the settled state survives the
        # corpse untouched.
        try:
            os.kill(player_pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        try:
            player.wait(timeout=10)
        except subprocess.TimeoutExpired:
            player.kill()
            player.wait(timeout=5)
        return data
    finally:
        if player.poll() is None:
            player.kill()
            player.wait(timeout=5)


def _drag_and_kill(led: Ledger, binary: str, user: str,
                   seat_env: list[str],
                   config_path: str, cycle: int,
                   rng: random.SystemRandom,
                   lanes: list[tuple[str, bytes]]) -> str | None:
    """One kill cycle: spawn, edit, drag, kill. Returns the
    verdict (a lane name, or "torn") or None with the row already
    red (the cycle could not run — an assembly failure, never a
    skip)."""
    player, reader = _spawn_player(seat_env, binary)
    try:
        if not reader.gate_on_seen.wait(10):
            led.fail_row(
                "the crash storm spawns its players",
                f"cycle {cycle}: the gate-on banner never arrived; "
                f"the player's own words: {reader.snapshot()}",
            )
            return None
        # The LIVE player's own pid — the crash must land on the
        # player, never the sudo wrapper that spawned it (the
        # first live run's catch: a wrapper kill orphaned the
        # player and cycle 2 refused on the live pid).
        player_pid = _find_player_pid(user)
        if player_pid is None:
            led.fail_row(
                "the crash storm finds the live player",
                f"cycle {cycle}: no session-user `zenictra on` process "
                "in the table within 10 s — the crash has no target",
            )
            return None
        # The seat's virtual pointer: the mode's entries are the
        # overlay's own lanes now (the terminal verb retired with
        # its bell, night-masterzen-1), and the ring gesture is
        # this storm's entry.
        pointer = SeatPointer(
            _runtime_dir_from_env(seat_env), _display_from_env(seat_env),
            *_OUTPUT_PX,
        )
        try:
            pointer.open()
            if not _edit_and_drag(pointer, reader, led, cycle):
                return None
            # The randomized kill offset, drawn AFTER the release
            # decision point: the offset rides between the release
            # and the settled save. Uniform over the band — the OS
            # RNG, no two storms the same.
            offset = rng.uniform(0.0, _KILL_OFFSET_MAX_S)
            pointer.release()
            time.sleep(offset)
        finally:
            pointer.close()
        # SIGKILL: kernel-level, uncatchable — the player's own
        # handlers never run. This is the crash, and it lands on
        # the PLAYER's own pid (the sudo wrapper merely spawned
        # it; killing the wrapper would orphan the crash target).
        os.kill(player_pid, signal.SIGKILL)
        player.wait(timeout=10)
    finally:
        if player.poll() is None:
            player.kill()
            player.wait(timeout=5)
    # The judge's verdict STRING only — the first live run's catch:
    # the tuple leaked through here and the caller's verdicts[...]
    # died with KeyError ('old', ''). One value crosses this seam.
    verdict, _detail = _judge_cycle(cycle, config_path, lanes)
    return verdict


def _runtime_dir_from_env(seat_env: list[str]) -> str:
    for token in seat_env:
        if token.startswith("XDG_RUNTIME_DIR="):
            return token.split("=", 1)[1]
    return os.environ.get("XDG_RUNTIME_DIR", "/tmp")


def _display_from_env(seat_env: list[str]) -> str:
    for token in seat_env:
        if token.startswith("WAYLAND_DISPLAY="):
            return token.split("=", 1)[1]
    return os.environ.get("WAYLAND_DISPLAY", "wayland-0")


def battery(led: Ledger, binary: str, user: str,
            seat_env: list[str]) -> None:
    """The torn-save impossibility, storm-proven.

    Row 0 (the LTS close's own boot law): a healthy sealed file
    boots UNTOUCHED — the boot-side write died with the migration
    lane (night-cybermaster-6), so the planted bytes survive a
    whole boot byte-for-byte, read back before any storm runs.
    Row 1 (the yardstick): an un-killed drag cycle captures the
    drag-save's write, the product's own output THIS RUN (never a
    hardcoded template; the 2026-12-23 stale-template lesson).
    Row 2: the law holds through every kill cycle — the config is
    always one of the run's own two streams (the planted file or
    the saved one), never torn, never missing. Row 3: the
    stranded-temp census, honestly counted (a crashed save MAY
    strand its own temp — the law promises the config, not the
    temp's corpse — but the census is the number the next leak
    hunt reads).
    """
    rng = random.SystemRandom()

    with Step(led, "the torn-save impossibility under SIGKILL storms"):
        # The seat's config home rides the seat env (the same lane
        # sm_survival rides); the battery owns the plant.
        config_home = None
        for token in seat_env:
            if token.startswith("XDG_CONFIG_HOME="):
                config_home = token.split("=", 1)[1]
                break
        if config_home is None:
            led.fail_row(
                "the crash battery plants its old config",
                "the seat env carries no XDG_CONFIG_HOME — the battery "
                "cannot own the config plane",
            )
            return
        config_path, temp_prefix = _config_paths(config_home)
        os.makedirs(os.path.dirname(config_path), exist_ok=True)

        def _plant_old() -> bytes:
            # night-cybermaster-6, the LTS close: the product
            # refuses a seal-less file at spawn, so the planted row
            # rides the sealed lane — the same shape the product's
            # own writer leaves, mode 0600 — and the planted BYTES
            # return as the judge's own yardstick, read from the
            # disk, never reconstructed.
            plant_settings(config_home, _OLD_CONFIG,
                           style="oQs", opacity="1.0")
            _clean_temps(temp_prefix)
            with open(config_path, "rb") as fh:
                return fh.read()

        verdicts = {"planted": 0, "saved": 0, "torn": 0}
        torn_detail = ""
        temps_total = 0
        try:
            # The LTS close's boot law first, then the yardstick
            # (the 2026-12-23 reference-capture law): the boot
            # cycle proves the no-write law, the un-killed drag
            # cycle captures the one real write left — the
            # drag-save's. The bytes
            # are the product's own output this run, so the judge
            # can never drift from the save lane's shape again (the
            # hardcoded NEW template went stale the day the
            # ONE-file unification landed and twenty-five honest
            # saves read as 'torn').
            planted = _plant_old()
            booted = _reference_cycle(
                led, binary, user, seat_env, config_path, 0, drag=False,
            )
            if booted is None:
                return
            if booted != planted:
                led.fail_row(
                    "the boot writes nothing on a healthy sealed file",
                    "the LTS close removed the boot-side write (the "
                    "migration lane is gone), so a boot against the "
                    "planted row must leave the bytes untouched — the "
                    "file changed across a whole boot with no save "
                    "gesture",
                )
                return
            led.pass_row(
                "the boot writes nothing on a healthy sealed file",
                "the LTS close's own law, read as bytes: the planted "
                "row survived a whole boot untouched (the boot-side "
                "write died with the migration lane — "
                "night-cybermaster-6)",
            )
            _plant_old()
            saved = _reference_cycle(
                led, binary, user, seat_env, config_path, 0, drag=True,
            )
            if saved is None:
                return
            lanes: list[tuple[str, bytes]] = [
                ("planted", planted),
                ("saved", saved),
            ]
            if saved == planted:
                led.fail_row(
                    "the reference streams tell the transitions apart",
                    "the drag-save's reference bytes collapsed into the "
                    "planted stream — the judge cannot tell the crash "
                    "window's real states apart, and the row refuses to "
                    "run on a yardstick that proves nothing",
                )
                return
            for cycle in range(1, _CRASH_CYCLES + 1):
                # The cycle's own stage: plant the old config (the
                # player LOADS it at spawn — the load gate is the
                # product's own parser), clear the last cycle's
                # corpse, then run the cycle.
                _plant_old()

                try:
                    verdict = _drag_and_kill(
                        led, binary, user, seat_env, config_path,
                        cycle, rng, lanes,
                    )
                except SeatPointerError as exc:
                    led.fail_row(
                        "the crash storm rides the seat pointer",
                        f"cycle {cycle}: the virtual pointer refused: "
                        f"{exc}",
                    )
                    return
                if verdict is None:
                    return  # the row is already red, the storm stops
                verdicts[verdict] += 1
                if verdict == "torn" and not torn_detail:
                    torn_detail = _judge_cycle(cycle, config_path, lanes)[1]
                temps_total += len(_stray_temps(temp_prefix))

            if verdicts["torn"] == 0:
                led.pass_row(
                    "a crash mid-save leaves the old file or the new one, never a torn one",
                    f"{_CRASH_CYCLES} SIGKILL cycles at randomized "
                    f"offsets inside the drag-save window, every one "
                    f"landed on one of the run's own real byte "
                    f"streams ({verdicts['planted']} planted, "
                    f"{verdicts['saved']} saved — the streams "
                    f"captured live from un-killed reference cycles, "
                    f"never a hardcoded template) — the rename's "
                    "atomicity held through every crash window the "
                    "RNG threw",
                )
                led.pass_row(
                    "the crash storm's stranded temps are counted, not hidden",
                    f"{temps_total} temp file(s) stranded across "
                    f"{_CRASH_CYCLES} crashes — a crashed save may "
                    "strand its own temp (the law promises the config, "
                    "not the temp's corpse); the census rides here so "
                    "a leak the product ever grows is named in the "
                    "numbers",
                )
            else:
                led.fail_row(
                    "a crash mid-save leaves the old file or the new one, never a torn one",
                    f"{verdicts['torn']} torn save(s) across "
                    f"{_CRASH_CYCLES} SIGKILL cycles — first: "
                    f"{torn_detail}",
                )
        finally:
            # The battery leaves the seat's config plane the way it
            # found it: the engine's own contract row replanted (the
            # sm_survival discipline — the shared seat belongs to the
            # batteries after this one).
            _clean_temps(temp_prefix)
            try:
                import importlib.util

                engine_path = os.path.join(
                    os.path.dirname(os.path.abspath(__file__)),
                    "supermassive-test.py",
                )
                spec = importlib.util.spec_from_file_location(
                    "supermassive_test", engine_path
                )
                if spec is not None and spec.loader is not None:
                    engine = importlib.util.module_from_spec(spec)
                    spec.loader.exec_module(engine)
                    # night-cybermaster-6, the LTS close: the
                    # contract row replants sealed — a seal-less
                    # restore would refuse the next battery's `on`.
                    plant_settings(config_home, engine.MASS_CONFIG,
                                   style="oQs", opacity="1.0")
                    subprocess.run(["chown", "-R", user, config_home],
                                   check=True, timeout=15)
            except (OSError, ValueError) as exc:
                print(
                    f"note: the crash battery's config restore: {exc}",
                    flush=True,
                )
