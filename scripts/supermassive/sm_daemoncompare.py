# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The daemon comparison battery (night-frontier-Z10 row A).

The EBPF_ONLY_VS_DAEMON doc's comparative half, measured: the
doc's win rows are each verified by an INTERNAL instrument
(the pid slot, the filter law, the pin plane) but its
daemon-side statements — "a resident userspace process ... a
socket or a D-Bus endpoint ... answers a control protocol
forever" — were architecture-class prose with no numbers. The
Z3 pattern (a claim that rode architecture) applied here: the
comparison becomes a census, measured live on the same seat,
the same kernel, the same push:

  - The witness: ydotoold, the daemon shape every distro
    ships today — the last upstream release (v1.0.4, the
    revision Debian and Ubuntu package), source sha256-pinned
    in the lane that stages it, C99 + libc only, spawned as
    the session user with its socket on a private path. The
    source is the pin; the binary is derived per lane by the
    pinned toolchain, and its sha256 rides every row (the
    cross-run provenance signal).
  - The daemon's idle census (the window): the residency the
    daemon SHAPE must hold to exist — one live process, one
    socket in the kernel's own /proc/net/unix table, the held
    fd surface (each fd categorized: socket, the uinput
    device, anon inodes; an fd outside the pinned categories
    is the artifact's held surface GROWING, red), VmRSS
    pinned per kernel line with a band, the fd count pinned
    with a band. The CPU ticks and context-switch deltas are
    PUBLISHED as observed notes (the scheduler's seat, not
    the artifact's contract — the 'on' row's poll-cadence
    discipline).
  - The estate's census, the same window: the process table
    and the kernel's unix table scanned — the estate between
    sessions holds ZERO processes and ZERO sockets, measured,
    not argued. While attached, the estate's residency is the
    pinned kernel objects (the Z9 witness tax's own domain)
    — zero userspace, always.
  - The contrast row: both sides' numbers restated as one
    quotable fact — the shapes' own difference, in numbers,
    on the same kernel line and the same push.

The seat: the full battery's KVM guest legs (where the pinned
witness is staged at /opt/zenictra/ydotoold); a lane without
the staged witness (the shared runner) carries the named note
instead — printed, never counted, the S3 runner-note
precedent. The pin table ships calibration-open (the Z6 law);
an unpinned kernel line while others are pinned is the
forcing row's red (the Z5 law). No product line moves: the
daemon is the battery's own subject, spawned and reaped
inside the battery, its artifacts cleaned in the teardown,
the estate's lifecycle untouched.
"""

from __future__ import annotations

import hashlib
import os
import re
import subprocess
import sys
import time

sys.dont_write_bytecode = True

from sm_report import Ledger, Step  # noqa: E402
from sm_drift import _major_minor  # noqa: E402

_REPO_ROOT = os.path.dirname(
    os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
)

# The guest legs stage the witness beside the payload (the
# workflow's staging step); a lane without it is the named-note
# lane. The runner-lane build path is reserved for a future
# owner call and stays deliberately unused here.
_WITNESS_PATHS = [
    "/opt/zenictra/ydotoold",
    os.path.join(_REPO_ROOT, "target", "daemonwitness", "ydotoold"),
]

# The daemon's socket home for the battery's window (created,
# owned by the session user, and removed in the teardown — the
# battery cleans its own artifacts; the estate's drain owns
# only the pin plane).
_SOCKET_DIR = "/tmp/zenmass-daemon"
_SOCKET_PATH = os.path.join(_SOCKET_DIR, "ctl.sock")

# The idle window, bounded on every seat (the settle second
# plus the measured window): 10 s of honest signal without
# burning the guest's budget.
_SETTLE_S = 1.0
_WINDOW_S = 10.0

# The pin table, kernel-line-keyed, one entry per line
# carrying the two banded quantities of the daemon's idle
# census (rss_kb, fds — both integers). Day one: the table is
# EMPTY (the calibration-open law) — the first green run's
# readings are the pins, and every future entry must name its
# own provenance in the comment (a measured reading from a
# green run, never a guess). The bands are wide enough for a
# C daemon's allocator to breathe, narrow enough that the
# artifact or the environment changing is named.
_DAEMON_TABLE: dict[str, dict[str, tuple[int, int]]] = {}

# The held-fd surface's pinned CATEGORIES (the artifact's own
# shape, not the seat's): every fd the daemon holds must fall
# in one of these, named by its /proc link target's shape. An
# fd outside them is the held surface GROWING — the drift
# signal for the pinned artifact, red the push it lands.
_FD_CATEGORIES = {
    "socket:": "socket",
    "/dev/uinput": "uinput",
    "anon_inode:": "anon_inode",
    "/dev/null": "/dev/null",
    "/dev/urandom": "/dev/urandom",
}

# The label for an fd the pinned categories do not name.
_FD_UNKNOWN = "unknown"


def _categorize_fd(target: str) -> str:
    """The fd's category from its /proc link target (the
    shape, not the seat): 'socket:[N]' -> socket, the uinput
    device, anon inodes, the null/urandom devices — or
    'unknown', the held surface's own red."""
    for prefix, category in _FD_CATEGORIES.items():
        if target.startswith(prefix):
            return category
    return _FD_UNKNOWN


def _stat_cpu_ticks(stat_text: str) -> tuple[int, int] | None:
    """(utime, stime) in clock ticks from a /proc/<pid>/stat
    line, robust to a comm field carrying spaces or parens
    (the parse starts after the LAST ')')."""
    close = stat_text.rfind(")")
    if close < 0:
        return None
    fields = stat_text[close + 1:].split()
    # fields[0] is the state; the whole line's fields 14/15
    # (utime/stime) sit at fields[11]/[12] after it — the
    # parse is the dry-run's own first catch (the first shape
    # read stime/cutime instead; the control did exactly what
    # a control is for).
    try:
        return int(fields[11]), int(fields[12])
    except (IndexError, ValueError):
        return None


def _status_facts(status_text: str) -> dict[str, int] | None:
    """VmRSS (kB), voluntary_ctxt_switches, and
    nonvoluntary_ctxt_switches from a /proc/<pid>/status
    text — the census's own fields, parsed defensively."""
    facts: dict[str, int] = {}
    for line in status_text.splitlines():
        key, sep, value = line.partition(":")
        if not sep:
            continue
        key = key.strip()
        value = value.strip()
        if key == "VmRSS":
            try:
                facts["rss_kb"] = int(value.split()[0])
            except (IndexError, ValueError):
                return None
        elif key in ("voluntary_ctxt_switches",
                     "nonvoluntary_ctxt_switches"):
            try:
                facts[key] = int(value.split()[0])
            except (IndexError, ValueError):
                return None
    if "rss_kb" not in facts:
        return None
    return facts


def _unix_table_sockets(unix_text: str) -> dict[str, int]:
    """The kernel's own unix-socket table, parsed: the count of
    lines whose path carries each needle — the live-socket
    census (a bound socket is in the kernel's table, a stale
    file is not)."""
    counts: dict[str, int] = {}
    for line in unix_text.splitlines():
        for needle in (_SOCKET_PATH, "zenictra"):
            if needle in line:
                counts[needle] = counts.get(needle, 0) + 1
    return counts


def _witness_sha256(path: str) -> str:
    """The staged binary's own digest — the cross-run
    provenance signal riding every row (the source is the
    pin; the binary is derived; its digest is published)."""
    digest = hashlib.sha256()
    with open(path, "rb") as fh:
        for chunk in iter(lambda: fh.read(1 << 16), b""):
            digest.update(chunk)
    return digest.hexdigest()


def _read_proc(pid: int, leaf: str) -> str | None:
    try:
        with open(f"/proc/{pid}/{leaf}", encoding="utf-8") as fh:
            return fh.read()
    except OSError:
        return None


def _fd_census(pid: int) -> tuple[list[str], list[str]]:
    """(targets, unknowns): every HELD fd's link target and the
    ones the pinned categories do not name. The stdio triple
    (fds 0-2) is the LAUNCHER's plumbing — the battery's own
    pipes and nulls, a daemon's stdio in production being its
    supervisor's business, never the artifact's held surface —
    excluded by number and named here; the census judges the
    daemon's OWN fds (the ydotoold 1.0.4 idle set, read from
    its own source: the uinput device, the bound control
    socket, and nothing else)."""
    targets: list[str] = []
    unknowns: list[str] = []
    fd_dir = f"/proc/{pid}/fd"
    try:
        names = sorted(os.listdir(fd_dir), key=lambda s: int(s) if s.isdigit() else 1 << 30)
    except OSError:
        return targets, unknowns
    for name in names:
        if not name.isdigit():
            continue
        # The launcher's stdio triple — see the docstring.
        if int(name) <= 2:
            continue
        try:
            target = os.readlink(os.path.join(fd_dir, name))
        except OSError:
            continue
        targets.append(target)
        if _categorize_fd(target) == _FD_UNKNOWN:
            unknowns.append(f"fd {name} -> {target}")
    return targets, unknowns


def _judge_census(led: Ledger, line: str, rss_kb: int, fds: int,
                  table: dict[str, dict[str, tuple[int, int]]]) -> None:
    """The census judge, the Z5/Z6 shape: the empty table is
    the calibration-open day (the readings publish and pass);
    an unpinned line while others are pinned is the forcing
    row's red; a reading past its band is red the push it
    moves — the drift signal for the pinned artifact."""
    name = ("the daemon-shape's idle residency is pinned per "
            "kernel line")
    entry = table.get(line)
    if entry is None:
        if table:
            led.fail_row(
                "the daemon census table names this kernel line",
                f"kernel line {line} is NOT in the daemon pin table "
                "while other lines are — pin the line's readings from "
                "a measured green run with their provenance in the "
                "comment, so a new line cannot land silently",
            )
            return
        led.pass_row(
            name,
            f"calibration-open day: the daemon holds {rss_kb} kB RSS "
            f"and {fds} fds on line {line} — the first green readings "
            "are the pins, baked with their provenance; a drift past "
            "the band is red the push it moves",
        )
        return
    breaches: list[str] = []
    for what, reading in (("rss_kb", rss_kb), ("fds", fds)):
        pin = entry.get(what)
        if pin is None:
            continue
        center, band = pin
        if not (center - band <= reading <= center + band):
            breaches.append(
                f"the {what} reading is {reading} against the pin "
                f"{center} (band {center - band}..{center + band}) — "
                "the pinned artifact or its environment moved"
            )
    if breaches:
        led.fail_row(name, f"kernel {line}: " + "; ".join(breaches))
        return
    led.pass_row(
        name,
        f"kernel {line}: the daemon holds {rss_kb} kB RSS and {fds} "
        "fds inside their bands — the drift signal for the pinned "
        "artifact, published every push on this leg",
    )


def battery(led: Ledger, user: str) -> None:
    """The daemon comparison, one step: the witness staged, the
    daemon's idle census taken, the estate's census taken in
    the same window, the contrast stated, the teardown
    clean."""
    with Step(led, "the daemon comparison (the shapes' difference, measured)"):
        witness = None
        for path in _WITNESS_PATHS:
            if os.path.isfile(path) and os.access(path, os.X_OK):
                witness = path
                break
        if witness is None:
            # The named-note lane (the S3 runner-note
            # precedent): the comparison's seats are the guest
            # legs that stage the pinned witness; a lane
            # without it prints the note and never counts it.
            led.info(
                "the daemon comparison rides the staged-witness legs",
                "no ydotoold witness staged on this lane — the "
                "comparison's seats are the full-battery KVM legs "
                "where the pinned artifact rides the rootfs; this "
                "lane carries the note, never a verdict",
            )
            return

        release = ""
        try:
            with open("/proc/sys/kernel/osrelease", encoding="utf-8") as fh:
                release = fh.read().strip()
        except OSError:
            pass
        line = _major_minor(release or "") or "(unreadable)"

        digest = _witness_sha256(witness)
        led.pass_row(
            "the daemon-shape witness is staged and pinned",
            f"{witness} (binary sha256 {digest[:16]}..., the source "
            "tarball sha256-pinned in the staging lane — the ydotool "
            "v1.0.4 release the distros ship)",
        )

        rc, out = _run_id(user)
        if rc != 0 or not out.strip().isdigit():
            led.fail_row(
                "the daemon's session user resolves",
                f"id -u {user}: rc={rc}, out={out[:80]!r}",
            )
            return
        uid = int(out.strip())
        rc, out = _run_gid(user)
        if rc != 0 or not out.strip().isdigit():
            led.fail_row(
                "the daemon's session user resolves",
                f"id -g {user}: rc={rc}, out={out[:80]!r}",
            )
            return
        gid = int(out.strip())

        os.makedirs(_SOCKET_DIR, exist_ok=True)
        os.chmod(_SOCKET_DIR, 0o700)
        os.chown(_SOCKET_DIR, uid, gid)
        # The spawn, the first guest round's own lesson: a sudo
        # WRAPPER would make the wrapper's pid (and the wrapper's
        # fd table — its self-pipe, its policy files) the census's
        # subject, and the held-surface row would red on plumbing
        # that is nobody's subject. The engine's own fork drops
        # to the session user's uid/gid and execs the witness
        # DIRECTLY (Popen's user=/group=, a new session for clean
        # signal semantics): proc.pid IS ydotoold, the census's
        # subject is the daemon itself, and its stdio is the
        # battery's own nulls and pipe.
        proc = subprocess.Popen(
            [witness, "-p", _SOCKET_PATH],
            stdin=subprocess.DEVNULL,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            user=uid,
            group=gid,
            start_new_session=True,
        )
        try:
            deadline = time.monotonic() + 8
            while time.monotonic() < deadline:
                if proc.poll() is not None:
                    tail = b""
                    if proc.stdout is not None:
                        tail = proc.stdout.read()[-300:]
                    led.fail_row(
                        "the daemon-shape witness spawns",
                        f"the witness exited rc={proc.returncode}; its "
                        f"own words: {tail.decode(errors='replace')!r}",
                    )
                    return
                if os.path.exists(_SOCKET_PATH):
                    break
                time.sleep(0.05)
            else:
                led.fail_row(
                    "the daemon-shape witness spawns",
                    f"the socket {_SOCKET_PATH} never appeared within "
                    "8 s — the witness never bound its control lane",
                )
                return

            # The settle, then the window's two samples.
            time.sleep(_SETTLE_S)
            stat0 = _read_proc(proc.pid, "stat")
            status0 = _read_proc(proc.pid, "status")
            if stat0 is None or status0 is None:
                led.fail_row(
                    "the daemon's idle window reads its own /proc",
                    "the first sample did not read — the daemon died "
                    "inside the settle",
                )
                return
            time.sleep(_WINDOW_S)
            stat1 = _read_proc(proc.pid, "stat")
            status1 = _read_proc(proc.pid, "status")
            if stat1 is None or status1 is None:
                led.fail_row(
                    "the daemon's idle window reads its own /proc",
                    "the second sample did not read — the daemon died "
                    "inside the window",
                )
                return
            cpu0 = _stat_cpu_ticks(stat0)
            cpu1 = _stat_cpu_ticks(stat1)
            facts1 = _status_facts(status1)
            facts0 = _status_facts(status0)
            if cpu0 is None or cpu1 is None or facts1 is None or facts0 is None:
                led.fail_row(
                    "the daemon's idle window parses its own /proc",
                    "the stat/status shapes did not parse — the "
                    "instrument, not the daemon, is missing",
                )
                return
            try:
                hz = os.sysconf("SC_CLK_TCK")
            except (ValueError, OSError):
                hz = 100
            cpu_ms = ((cpu1[0] + cpu1[1]) - (cpu0[0] + cpu0[1])) * 1000.0 / hz
            ctxt = (
                facts1.get("voluntary_ctxt_switches", 0)
                - facts0.get("voluntary_ctxt_switches", 0)
                + facts1.get("nonvoluntary_ctxt_switches", 0)
                - facts0.get("nonvoluntary_ctxt_switches", 0)
            )
            targets, unknowns = _fd_census(proc.pid)
            if unknowns:
                led.fail_row(
                    "the daemon's held-fd surface stays inside its pinned categories",
                    "the held surface GREW: " + "; ".join(unknowns[:6]),
                )
            else:
                categories: dict[str, int] = {}
                for target in targets:
                    category = _categorize_fd(target)
                    categories[category] = categories.get(category, 0) + 1
                led.pass_row(
                    "the daemon's held-fd surface stays inside its pinned categories",
                    f"{len(targets)} held fds (the launcher's stdio triple "
                    "excluded by number, named): "
                    + ", ".join(f"{k} x{v}" for k, v in sorted(categories.items()))
                    + " — the artifact's held surface, named; an fd "
                    "outside the categories is red the push it lands",
                )
            led.info(
                "the daemon's idle CPU and wakeups (observed, never pinned)",
                f"{cpu_ms:.1f} ms CPU and {ctxt} context switches over "
                f"the {_WINDOW_S:.0f} s idle window — the seat's "
                "scheduler carries these, not the artifact's contract "
                "(the 'on' row's poll-cadence discipline; the witness's "
                "own loop blocks in recv(2) on its control socket, the "
                "source's own shape)",
            )
            _judge_census(led, line, facts1["rss_kb"], len(targets),
                          _DAEMON_TABLE)

            # The kernel's own table: the live socket census
            # (every /proc/PID/net/unix is the same table in
            # this namespace; the self view is the direct one).
            try:
                with open("/proc/net/unix", encoding="utf-8") as fh:
                    unix_text = fh.read()
            except OSError:
                unix_text = ""
            sockets = _unix_table_sockets(unix_text)
            live = sockets.get(_SOCKET_PATH, 0)
            if live == 1:
                led.pass_row(
                    "the daemon's control socket is live in the kernel's own table",
                    f"/proc/net/unix carries {_SOCKET_PATH} — the "
                    "control lane the daemon must hold to exist, "
                    "counted by the kernel, not by a file",
                )
            else:
                led.fail_row(
                    "the daemon's control socket is live in the kernel's own table",
                    f"/proc/net/unix carries {live} rows for the "
                    "socket path — the control lane is not the one "
                    "live socket the shape demands",
                )

            # The estate's census, the same window.
            rc, out = _run_ps()
            estate_procs = _estate_process_rows(out) if rc == 0 else -1
            estate_socks = sockets.get("zenictra", 0)
            if estate_procs == 0 and estate_socks == 0 and rc == 0:
                led.pass_row(
                    "the estate between sessions holds nothing in userspace, measured",
                    "0 estate verb processes in the table (the engine's "
                    "own row and the comparison's witness excluded by "
                    "shape, never by guess), 0 zenictra sockets in the "
                    "kernel's unix table — while attached, the estate's "
                    "residency is the pinned kernel objects (the Z9 "
                    "witness tax's own domain), never a userspace process",
                )
                led.pass_row(
                    "the shapes' difference, in numbers, on this seat",
                    f"the daemon-shape holds 1 process, 1 live socket, "
                    f"{len(targets)} held fds (beyond the launcher's "
                    f"stdio triple), {facts1['rss_kb']} kB RSS to exist "
                    "between keystrokes; the estate holds 0, 0, 0, 0 — "
                    f"both sides measured on kernel {line} this push, "
                    "the same window",
                )
            else:
                led.fail_row(
                    "the estate between sessions holds nothing in userspace, measured",
                    f"{estate_procs} estate verb processes, "
                    f"{estate_socks} sockets — the estate's law is zero "
                    "of each; the census names what should not exist",
                )
        finally:
            # The teardown: the battery reaps its own subject and
            # cleans its own artifacts; the estate's drain owns
            # only the pin plane. No verdict is emitted from
            # inside the finally — a teardown failure names
            # itself through the rows below.
            if proc.poll() is None:
                proc.terminate()
                try:
                    proc.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    proc.kill()
                    try:
                        proc.wait(timeout=5)
                    except subprocess.TimeoutExpired:
                        pass
            if proc.stdout is not None:
                try:
                    proc.stdout.close()
                except OSError:
                    pass
            leftover = os.path.exists(_SOCKET_PATH)
            try:
                os.unlink(_SOCKET_PATH)
            except OSError:
                pass
            try:
                os.rmdir(_SOCKET_DIR)
            except OSError:
                pass
            if leftover:
                led.info(
                    "the witness leaves its socket file behind (observed)",
                    "the daemon's own unlink discipline, published — "
                    "the battery removed the file itself",
                )
            if proc.poll() is None:
                led.fail_row(
                    "the daemon comparison's teardown reaps its subject",
                    "the witness survived SIGTERM and SIGKILL — still "
                    f"alive as pid {proc.pid}",
                )
            else:
                led.pass_row(
                    "the daemon comparison's teardown reaps its subject",
                    "the witness is gone and the socket home with it — "
                    "the battery's own artifacts leave nothing behind",
                )


# The estate's own verb shape: the binary named zenictra followed
# by one of its lifecycle verbs — the only userspace residency the
# estate's law ever permits.
_ESTATE_PROC_RE = re.compile(
    r"(?:^|\s|/)zenictra(?:\s+|/)(?:on|off|status|attach|detach|edit|setup)\b"
)


def _estate_process_rows(ps_text: str) -> int:
    """The estate's userspace residency from a ps table: the
    rows whose command is the estate's own VERB shape (a
    player, or any lifecycle verb the battery itself would
    have had to spawn). The engine's own row (a python process
    whose argv merely references the tree's paths) and the
    comparison's witness (a ydotoold under /opt/zenictra/ —
    the staging lane's home, not the estate's binary) are not
    the estate's residency, and the filter refuses to count
    them by shape, never by guess; a planted player row must
    count."""
    return sum(
        1 for row in ps_text.splitlines()
        if _ESTATE_PROC_RE.search(row)
    )


def _run_gid(user: str) -> tuple[int, str]:
    proc = subprocess.run(["id", "-g", user], capture_output=True,
                          text=True, timeout=15)
    return proc.returncode, proc.stdout + proc.stderr


def _run_id(user: str) -> tuple[int, str]:
    proc = subprocess.run(["id", "-u", user], capture_output=True,
                          text=True, timeout=15)
    return proc.returncode, proc.stdout + proc.stderr


def _run_ps() -> tuple[int, str]:
    proc = subprocess.run(
        ["ps", "-eo", "user,cmd", "--no-headers"],
        capture_output=True, text=True, timeout=15,
    )
    return proc.returncode, proc.stdout + proc.stderr
