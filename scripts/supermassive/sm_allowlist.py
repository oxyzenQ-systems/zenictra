# SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The syscall allowlist battery (night-frontier-Z4).

The whole-binary economy, the vault's second row: sm_economy
pinned K = 2 syscalls per touch lifecycle (the protocol floor,
proven minimal since night-frontier-Z14 move 1); this battery
pins the CLOSED SET of syscall NAMES each lifecycle verb may
spend — attach, on, off, detach — under the stock strace, every
push. A dependency bump that smuggles a new syscall into a
lifecycle verb is a red row the same push it lands: the LTS
drift signal at the whole-binary level, a signal no competitor
publishes.

The pin's shape, honestly split (the sm_economy discipline):

  - The pinned core: the syscall names each verb needs BY THE
    PRODUCT'S OWN CONTRACT — the bpf(2) lane (attach's whole
    job), the pin plane's file syscalls (openat/statx/unlink for
    the pins and the maps), the signal lane (kill for off's bell
    and edit's), the config's atomic-save lane (write/fsync/
    rename), the process lane (exit/exit_group and friends), and
    the dynamic loader's own bring-up vocabulary. These names are
    pinned per verb; drift is red.
  - The named-open family: syscall names the seat may legally add
    by ENVIRONMENT, not by product choice — the memory-mapping
    vocabulary (mmap/munmap/mprotect/brk/madvise — the allocator
    and the loader's terrain, shape may vary with glibc), the
    thread/futex vocabulary (the park lane), and the socket
    family (the Wayland connect, netlink for the bpf link). The
    battery pins the CATEGORIES and their full name lists, so a
    new name inside a category rides an observed NOTE (honestly
    not product drift), while a name OUTSIDE every category is a
    red row — the allowlist is closed exactly where the product's
    own behavior decides it.

Since night-frontier-Z16 (move 2) the COUNT is no longer unpinned
where the estate's own SHAPE decides it: sm_floor.py derives each
verb's floor from the tap's ELF (the maps and the program), the
device the player creates and the pin plane those imply, and this
battery's walk judges every verb's spend against it on the SAME
trace — one row per verb after its closed-set row (a verb that does
not name a floor is red), plus the plane's own row after attach (the
pin directory holds exactly the ELF's maps, the program and the
link). What stays deliberately unpinned is the count ABOVE the
floor (the loader's mmap count is nobody's contract)
and the player verb's long-run loop (on is pinned at its LIFTOFF
window — spawn to gate-on — because the loop's poll cadence is
the compositor's wake pattern, the same honesty note sm_economy
carries).

The instrument is the stock strace with NO syscall filter (the
closed set is the point — a filtered trace could never see a
smuggled name). The verdict rows: one per verb, each naming its
live set against the pinned core, the observed-open names as the
NOTE they are, and any red name with its verb named.
"""

from __future__ import annotations

import os
import re
import shutil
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

import sm_floor  # noqa: E402
from sm_drift import _major_minor  # noqa: E402
from sm_report import Ledger, Step  # noqa: E402

_TRACE_DIR = "/tmp/zenmass-allowlist"

# The pinned core: names each verb needs by the product's own
# contract. The verbs are run in their lifecycle ORDER (attach ->
# on -> off -> detach) on a fresh pin plane, each under its own
# unfiltered strace, so each verb's set is its OWN spend — the
# previous verb's pins already stand.
#
# The core families, named per verb below, were derived from the
# product's source contract, not from one live run: bpf (the
# loader's whole lane), the pin plane's file vocabulary, the
# config's atomic save, the signal bell, the exit lane, and the
# loader's bring-up. The first live run calibrates the exact
# spelling glibc/strace use per seat; the pin accepts the union
# of the family's documented spellings so the pin is a LAW, not a
# lottery.

# The environment-open categories (observed as NOTE, never red by
# themselves): the allocator/loader terrain, the thread park
# lane, and the socket family. A name inside a category that a
# verb never spent before still rides the NOTE — the category is
# the contract, the exact subset is the seat's.
_OPEN_CATEGORIES: dict[str, tuple[str, ...]] = {
    "the memory/allocator terrain": (
        "mmap", "munmap", "mprotect", "madvise", "brk",
        "mremap", "mlock", "munlock", "msync", "mincore",
        "rseq", "prlimit64", "getrlimit", "setrlimit",
        "set_tid_address", "set_robust_list", "get_robust_list",
    ),
    "the thread/futex park lane": (
        "futex", "futex_waitv", "sched_getaffinity",
        "sched_setaffinity", "getcpu",
    ),
    "the socket/netlink family": (
        "socket", "connect", "close", "close_range", "recvmsg",
        "sendmsg", "recvfrom", "sendto", "shutdown", "getsockname",
        "getpeername", "getsockopt", "setsockopt", "bind", "listen",
        "accept", "accept4", "netlink_sendmsg",
    ),
}

# The pinned core per verb. Each name: the product's own contract.
# attach: bpf (load/link/pin), the pin plane's files, the object
#   handover's io, the exit lane, plus the loader bring-up every
#   static-pie binary rides. night-latenight-1 adds the /dev/uinput
#   grant's own lane: the ACL record's getxattr/setxattr, and the
#   verification child — one fork (the raw fork syscall on the
#   musl binary the micro-VM runs, clone or clone3 on glibc — the
#   first live runs' two catches), the identity ladder (setgroups,
#   setfsgid, setfsuid), the child's open/close of the node (already
#   core), and wait4. The child's whole life is those calls and
#   _exit.
# on: the pin reads (openat), the config seed save (the first-run
#   plant or the load of the existing), the gate write (bpf map
#   update through the pinned control map), the signal arm
#   (rt_sigaction), the poll lift-off, the exit lane when off
#   rings — but on runs until off, so its window ends at the
#   gate-on banner + settle (the lift-off window, honestly named).
# off: the bell (kill), the gate close (bpf), the config plane
#   reads, the exit lane.
# detach: the pin removals (unlinkat/unlink), bpf (the map
#   closes ride the fd table, not syscalls — the removals are the
#   spend), the exit lane. night-latenight-1 adds the grant's
#   revoke: the ACL record's getxattr/removexattr and the chmod that
#   restores the node's group bits (root's detach only).
_CORE: dict[str, tuple[str, ...]] = {
    "attach": (
        # the loader bring-up (static-pie: no dlopen, but the
        # auxv/program-header walk still rides these) — the first
        # live run's calibration added the four names the source
        # walk meets on every seat: execve (the exec itself — the
        # trace's own entry, every verb carries it), arch_prctl
        # (the x86_64 fs base the runtime sets), sigaltstack (the
        # rust runtime's signal stack), and poll (the loader's
        # short waits)
        "execve", "arch_prctl", "sigaltstack", "poll",
        "openat", "read", "close", "pread64", "readlink",
        "readlinkat", "fstat", "fstat64", "newfstatat", "statx",
        # the legacy spellings the guest legs' syscall tables carry
        # (the fourth live run's catch: the KVM rootfs glibc spells
        # the same contract stat/open/lstat where the runner's
        # spells newfstatat/openat — the family's documented
        # spellings, all pinned, so the pin is a law on every seat)
        "stat", "lstat", "open", "fcntl",
        "lseek", "access", "faccessat", "faccessat2",
        "getcwd", "getdents64", "ioctl",
        # the bpf lane — the verb's whole job
        "bpf",
        # the pin plane: mkdir, chmod, rename for the pins' paths —
        # and the load lane's own extras the fresh-plane run
        # spends (the third calibration, source-justified: chown
        # is the SUDO_USER handover's own syscall; fsync rides the
        # map-create path's durability; rmdir and statfs ride the
        # pin directory's creation and the bpffs probe)
        "chown", "fchown", "fchownat", "fsync", "rmdir", "statfs",
        "fstatfs", "ustat",
        "mkdir", "mkdirat", "chmod", "fchmod", "fchmodat",
        "rename", "renameat", "renameat2", "unlink", "unlinkat",
        "write",
        # the process/exit lane
        "exit", "exit_group", "rt_sigaction", "rt_sigprocmask",
        "getpid", "gettid", "getuid", "geteuid", "getgid",
        "getegid", "uname", "sysinfo", "getrandom", "clock_gettime",
        "clock_getres", "gettimeofday", "nanosleep",
        "clock_nanosleep",
        # the cap/permission probes the loader's refusal lanes ride
        "capget", "capset", "prctl",
        "getxattr", "setxattr", "fork", "clone", "clone3", "setgroups", "setfsgid",
        "setfsuid", "wait4",
    ),
    "on": (
        # the bring-up vocabulary every verb rides (the exec lane,
        # the runtime's signal stack, the fs base) — calibrated on
        # the first live runs, source-justified
        "execve", "arch_prctl", "sigaltstack", "exit_group",
        "rt_sigreturn",
        # the Wayland client's own connect vocabulary (the socket
        # lives in the open categories, but the client-side
        # plumbing — the memfd the compositor protocol rides, the
        # pipe the event queue drains, the fd bookkeeping — is the
        # player's own spend)
        "memfd_create", "pipe2", "fcntl", "ftruncate", "pread64",
        "access",
        # the config load + the seat connect + the gate write
        "openat", "read", "close", "fstat", "fstat64",
        "newfstatat", "statx", "lseek", "faccessat", "faccessat2",
        # night-cybergym-3: the config-collision scan (the owner's
        # two-toml warning) reads the config directory once on the
        # load — the getdents64 it spends is named here, part of
        # the closed set, not a leak.
        "getdents64",
        # the legacy spellings the guest legs carry (stat/open/lstat
        # where the runner's table spells newfstatat/openat)
        "stat", "lstat", "open",
        "write", "fsync", "fdatasync", "rename", "mkdir", "mkdirat",
        "chmod", "fchmod", "unlink", "unlinkat",
        "bpf",
        # the loop lift-off: the poll, the signal arm, the log
        "poll", "ppoll", "pselect6", "epoll_create1", "epoll_ctl",
        "epoll_wait", "epoll_pwait", "rt_sigaction",
        "rt_sigprocmask",
        # the process lane
        "getpid", "gettid", "getuid", "geteuid", "getrandom",
        "clock_gettime", "clock_nanosleep", "nanosleep", "uname",
        "ioctl",
    ),
    "off": (
        # the bring-up vocabulary every verb rides
        "execve", "arch_prctl", "sigaltstack", "exit_group",
        "rt_sigreturn",
        # the bell and the gate close
        "kill", "tgkill", "bpf",
        # the config/pin reads the verdict prints ride
        "openat", "read", "close", "fstat", "fstat64",
        "newfstatat", "statx", "faccessat", "faccessat2", "lseek",
        "write", "pread64", "access",
        # the legacy spellings the guest legs carry
        "stat", "lstat", "open", "fcntl",
        # the short waits the verb's own settle rides
        "poll", "ppoll",
        # the process lane
        "getpid", "gettid", "getuid", "geteuid", "getrandom",
        "clock_gettime", "clock_nanosleep", "nanosleep", "uname",
        "ioctl", "rt_sigaction", "rt_sigprocmask",
    ),
    "detach": (
        # the bring-up vocabulary every verb rides
        "execve", "arch_prctl", "sigaltstack", "exit_group",
        "rt_sigreturn", "poll", "ppoll",
        # the pin removals — the verb's whole job
        "unlinkat", "unlink", "rmdir",
        # the reads the verdict prints ride
        "openat", "read", "close", "fstat", "fstat64",
        "newfstatat", "statx", "faccessat", "faccessat2", "lseek",
        "write", "getdents64", "pread64", "access",
        # the legacy spellings the guest legs carry
        "stat", "lstat", "open", "fcntl",
        "bpf",
        # the process lane
        "getpid", "gettid", "getuid", "geteuid", "getrandom",
        "clock_gettime", "uname", "ioctl", "rt_sigaction",
        "rt_sigprocmask",
        "getxattr", "removexattr", "chmod",
    ),
}

# Every core set also implicitly accepts the environment-open
# categories above (observed as NOTE when they appear) — the
# closed set is closed against names OUTSIDE both, which is where
# product drift actually lands (a smuggled inotify_add_watch, a
# surprise clone3, a quiet io_uring_setup).

# ── The root-lifetime certificate (night-frontier-Z18) ──────────────────
#
# The privilege matrix's root surface is a CONTRACT ("no root
# beyond the documented surface, once per boot") — this table makes
# its LIFETIME a pinned quantity: the attach verb's whole wall
# time under the stock trace, the load lane's own root window (the
# boot's one privileged job: three maps, the program, five pins,
# six hand-overs, the record). CALIBRATION-OPEN by law (the Z4
# discipline the drift table rides): the table starts EMPTY, the
# first run's forcing row publishes the reading, and the pin is
# baked from that measured green run with its provenance in the
# comment — never guessed, never widened. The band is the window's
# own judgment, STATED FROM THE MEASURED PHYSICS (the calibration
# harvest's own lesson, 2027-01-01): a spawn-time reading under
# the tracer swings more than two-fold with the seat's load —
# the same chaos runner read 110 and 51 ms on two runs of one
# head, the RT guest 511 and 216 — so a two-wide band around one
# reading is noise, not law. The band is therefore SIXTEEN wide,
# centered on the pin: a reading past FOUR TIMES the pin is red
# (a REAL growth — a blocking wait, a retry loop, a hung write
# rides past seconds, not milliseconds: TIME the syscall counts
# cannot see); a reading under a QUARTER of the pin is red the
# other way (the instrument lost the
# window — a verb that exits before doing the load lane's whole
# job); the tracer's overhead rides inside the reading, an upper
# bound on the untraced root window, named in the row.
_LIFETIME_TABLE: dict[str, int] = {
    # The line's first live readings (2027-01-01, the calibration
    # harvest): the chaos runner (7.0.0-1020-azure) read 110 ms,
    # the archive head guest (7.0.0-56-generic) read 130 — the
    # pair's higher reading baked so both seats hold the band with
    # their own margin, both readings named here.
    "7.0": 130,
    # The floor's own seat (the 6.6.162 mainline guest): 327 ms,
    # its own first live reading (2027-01-01).
    "6.6": 327,
    # The noble LTS span guest (6.8.0-155): 257 ms (2027-01-01).
    "6.8": 257,
    # The mainline witness guest (7.4.0-070400): 172 ms
    # (2027-01-01).
    "7.4": 172,
    # The PREEMPT_RT witness guest (6.12.117+deb13-rt): 511 ms
    # (2027-01-01) — the RT seat's own physics, keyed as its own
    # line the way every uname-keyed table rides.
    "6.12-rt": 511,
}


def _judge_lifetime(reading_ms: float, pin: int | None,
                    release: str, line: str) -> tuple[bool, str]:
    """The root-lifetime row's verdict: (ok, detail). Pure over the
    reading and the pin so the dry-run plants every shape — the
    forcing row (a line the table does not name, the reading
    published for the bake), the green window (the root verb's
    life inside its sixteen-wide band, the spawn-time physics),
    the grown window (red: past four times the pin — a real
    growth rides past seconds, not the seat's load), and the
    lost window (red: under a quarter — the instrument no longer
    sees the verb's whole job)."""
    if pin is None:
        return False, (
            f"kernel {release} (line {line}) is NOT in the root-lifetime "
            f"table — the attach verb's traced wall life read "
            f"{reading_ms:.0f} ms this run; pin it from a measured green "
            "run with its provenance in the comment (the Z4 calibration "
            "law), so the root window's ceiling is named before it grows"
        )
    ceiling = pin * 4
    floor = pin / 4
    if reading_ms > ceiling:
        return False, (
            f"kernel {release} (line {line}): the root window read "
            f"{reading_ms:.0f} ms against the pin {pin} ms (ceiling "
            f"{ceiling} ms) — the attach verb's life GREW past four "
            "times its pin: a blocking wait, a retry loop, a hung "
            "write — time the syscall counts cannot see; red the push "
            "it grew"
        )
    if reading_ms < floor:
        return False, (
            f"kernel {release} (line {line}): the root window read "
            f"{reading_ms:.0f} ms against the pin {pin} ms (floor "
            f"{floor:.0f} ms) — the reading LOST the window: the verb "
            "exited before doing the load lane's whole job; an "
            "instrument that no longer sees the work is red the same way"
        )
    return True, (
        f"kernel {release} (line {line}): the root window read "
        f"{reading_ms:.0f} ms against the pin {pin} ms "
        f"(band {floor:.0f}..{ceiling} ms) — the attach verb's whole "
        "life, the tracer's overhead inside it: root lives this long "
        "per boot, and no longer"
    )

_RE_LINE = re.compile(r"^(?:\d+\s+)?([a-zA-Z_][a-zA-Z0-9_]*)\(")
_RE_RESUMED = re.compile(r"^(?:\d+\s+)?<\.\.\. [a-zA-Z_]+ resumed>")
_SIGNAL_EXIT = re.compile(r"^(?:\d+\s+)?\+\+\+ (?:killed|exited)")


def _parse_names(path: str) -> tuple[dict[str, int] | None, str]:
    """The closed set of syscall names from an unfiltered strace:
    {name: count} or (None, the named reason). Lines that are not
    syscall entries (signal markers, resumed continuations, the
    exit lane's annotations) are skipped by name."""
    try:
        with open(path, encoding="utf-8", errors="replace") as fh:
            lines = fh.read().splitlines()
    except OSError as exc:
        return None, f"the strace output never landed: {exc}"
    if not lines:
        return None, "the strace output is empty — the trace never started"
    names: dict[str, int] = {}
    for line in lines:
        if _RE_RESUMED.match(line) or _SIGNAL_EXIT.match(line):
            continue
        m = _RE_LINE.match(line)
        if m is None:
            continue
        names[m.group(1)] = names.get(m.group(1), 0) + 1
    if not names:
        return None, "no syscall lines parsed from the trace"
    return names, ""


def _classify(live: dict[str, int], verb: str) -> tuple[list[str], list[str], list[str]]:
    """(red names, open-category notes, core names spent) for one
    verb's live set against its pinned core and the open
    categories. Red = outside the core AND outside every open
    category — the closed set's only fail shape."""
    core = set(_CORE[verb])
    open_names: set[str] = set()
    for family in _OPEN_CATEGORIES.values():
        open_names.update(family)
    red = sorted(n for n in live if n not in core and n not in open_names)
    notes = sorted(n for n in live if n not in core and n in open_names)
    spent = sorted(n for n in live if n in core)
    return red, notes, spent


def _trace_verb(strace: str, trace_path: str, seat_env: list[str],
                binary: str, verb: str,
                sudo_user: str | None = None) -> tuple[bool, str, float]:
    """Run one verb under an unfiltered strace, waiting for its
    exit, and time the process's whole wall life under the trace
    (night-frontier-Z18: the root-lifetime certificate's own
    reading — a root verb IS its process, euid 0 from execve to
    exit, so the verb's wall time under the trace is the root
    window, the tracer's overhead inside it, honestly named in
    the row). The prefix splits by privilege lane, the first live
    run's lesson: the ROOT verbs (attach/detach) run bare —
    [strace, binary, verb] — the way the engine's own drain calls
    them; the SEAT verbs (off) ride the seat env with strace
    INSIDE the sudo prefix, so the traced process is the verb
    itself, never sudo. The root attach carries SUDO_USER in its
    environment (the journey battery's own idiom — the handover
    chowns the pins to the seat user, and without it the pins
    land root-owned and the seat's `on` dies on BPF_OBJ_GET, the
    fourth live run's catch). The short verbs return; on is the
    exception — the caller parks it under its own spawn. Returns
    (ok, why, elapsed_ms) — the elapsed measured around the
    subprocess alone, never the caller's surrounding work."""
    argv = seat_env + [strace, "-f", "-o", trace_path, binary, verb]
    env = None
    if sudo_user is not None:
        env = dict(os.environ)
        env["SUDO_USER"] = sudo_user
    started = time.monotonic()
    try:
        proc = subprocess.run(
            argv, capture_output=True, timeout=60, env=env
        )
    except subprocess.TimeoutExpired:
        return False, f"the {verb} run never exited under strace (60 s)", 0.0
    elapsed_ms = (time.monotonic() - started) * 1000.0
    if proc.returncode != 0:
        return False, (
            f"the {verb} verb refused (rc={proc.returncode}): "
            f"{(proc.stdout + proc.stderr)[-200:]!r}"
        ), elapsed_ms
    return True, "", elapsed_ms


def battery(led: Ledger, binary: str, user: str,
            seat_env: list[str]) -> None:
    """The whole-binary syscall allowlist, one row per lifecycle
    verb, in the PRODUCTION shape (the first live run's lesson:
    the verbs' real privilege lanes and a fresh pin plane):

      - detach first, as ROOT (the engine's own drain shape — any
        strays from the batteries before this one clear here);
      - attach as ROOT (the load lane spends the real bpf/
        pin-plane vocabulary — running it over standing pins
        would ride the idempotent no-op path instead);
      - on as the SEAT USER (the player needs the live compositor
        — the engine wires this battery inside the seat's
        lifetime for exactly this reason);
      - off as the SEAT USER (the bell lane — the walk traces the
        off that STOPS the parked player, so the bell is inside the
        window; the first live reading of the floor certificate named
        the untraced stop and the empty second off);
      - detach as ROOT again (the removal lane).
    """
    with Step(led, "the whole-binary syscall allowlist"):
        strace = shutil.which("strace")
        if strace is None:
            led.fail_row(
                "the allowlist instrument resolves",
                "no strace on PATH — the instrument, not the product, "
                "is missing (the lane stages it; its absence is an "
                "assembly bug, never a skip)",
            )
            return
        os.makedirs(_TRACE_DIR, exist_ok=True)
        subprocess.run(["chown", "-R", user, _TRACE_DIR],
                       check=True, timeout=15)

        # The floor certificate's shape, derived ONCE from the tap's own
        # ELF (night-frontier-Z16, move 2): every verb's count judged
        # against the least its shape requires — a verb that does not
        # name a floor is red. None here names itself in every row.
        shape, shape_why = sm_floor.elf_shape()

        # The production privilege lane per verb: root verbs run
        # bare (the engine's own drain shape — [binary, verb]),
        # seat verbs ride the seat env (the sudo -u user prefix).
        # The detach-first walk gives attach a FRESH pin plane so
        # its trace is the load lane's own spend.
        bell_traced = False  # the on branch's own stop lands off.trace
        attach_ms: float | None = None  # the load lane's wall life (Z18)
        for verb in ("detach", "attach", "on", "off", "detach"):
            if verb == "detach" and os.path.isdir("/sys/fs/bpf/zenictra"):
                # The plane stands: the removal lane is the verb's
                # real job. A plane that does not exist (the very
                # first detach) is the honest no-op — run it anyway;
                # its trace is the no-op's own spend.
                pass
            trace_path = os.path.join(_TRACE_DIR, f"{verb}.trace")
            if os.path.exists(trace_path) and not (verb == "off" and bell_traced):
                os.remove(trace_path)
            # The removal lane's floor is judged against the plane that
            # STOOD before the verb ran: an absent plane is the honest
            # no-op (the row names it), a standing one owes every pin.
            stood = sm_floor.plane_stands() if verb == "detach" else True
            if verb == "on":
                # The player verb parks: spawn it under strace, wait
                # for the gate-on banner on its stdout, ring the off
                # bell, and let the trace close with the exit. The
                # pinned window is named honestly in the row: the
                # LIFTOFF spend (spawn to gate-on) — the parked
                # loop's cadence is the compositor's wake pattern,
                # the sm_economy honesty note, not this row's
                # contract.
                player = subprocess.Popen(
                    seat_env + [strace, "-f", "-o", trace_path,
                                binary, "on"],
                    stdout=subprocess.PIPE,
                    stderr=subprocess.STDOUT,
                )
                try:
                    from pr_window import _PlayerReader

                    assert player.stdout is not None
                    reader = _PlayerReader(player.stdout.fileno())
                    if not reader.gate_on_seen.wait(10):
                        led.fail_row(
                            f"the {verb} verb's allowlist window runs",
                            f"the gate-on banner never arrived within "
                            f"10 s; the player's own words: "
                            f"{reader.snapshot()}",
                        )
                        return
                    time.sleep(0.3)
                    # The bell IS the traced off: the parked player's
                    # own stop rides under its own strace (the seat env
                    # outside it, the traced process the verb itself),
                    # so off.trace carries the bell — the verb's whole
                    # job — and the walk's off iteration judges THAT
                    # trace. (Before night-frontier-Z16's floor
                    # certificate the stop ran untraced and the off
                    # iteration traced a SECOND off against an empty
                    # pid slot: names legal, the bell never inside
                    # the window — the first live reading named it.)
                    subprocess.run(
                        seat_env + [strace, "-f", "-o",
                                   os.path.join(_TRACE_DIR, "off.trace"),
                                   binary, "off"],
                        capture_output=True, timeout=30,
                    )
                    bell_traced = True
                    try:
                        player.wait(timeout=10)
                    except subprocess.TimeoutExpired:
                        player.kill()
                        player.wait(timeout=5)
                finally:
                    if player.poll() is None:
                        player.kill()
                        player.wait(timeout=5)
            elif verb in ("attach", "detach"):
                # The root verbs run bare (root lane — the engine's
                # own drain idiom); the strace rides between sudo
                # and the verb only for the SEAT verbs' env, so the
                # root lane is [strace, binary, verb]. The attach
                # carries SUDO_USER (the journey idiom) so the
                # handover chowns the pins to the seat user — the
                # fourth live run's catch: a root-owned pin kills
                # the seat's `on` on BPF_OBJ_GET.
                ok, why, elapsed_ms = _trace_verb(
                    strace, trace_path, [], binary, verb,
                    sudo_user=user if verb == "attach" else None,
                )
                if verb == "attach":
                    # The root-lifetime certificate's own reading
                    # (night-frontier-Z18): the load lane's wall
                    # life, judged after the walk.
                    attach_ms = elapsed_ms
                if not ok:
                    led.fail_row(
                        f"the {verb} verb's allowlist window runs", why
                    )
                    return
            elif bell_traced:
                # The off trace already stands: the on branch's own
                # bell, traced (nothing to run — the window was the
                # parked player's own stop).
                pass
            else:
                # The seat verbs (off, when no player parked) ride the
                # seat env: strace goes INSIDE the sudo prefix so the
                # traced process is the verb itself, not sudo.
                ok, why, _elapsed_ms = _trace_verb(
                    strace, trace_path, seat_env, binary, verb
                )
                if not ok:
                    led.fail_row(
                        f"the {verb} verb's allowlist window runs", why
                    )
                    return

            live, why = _parse_names(trace_path)
            if live is None:
                led.fail_row(
                    f"the {verb} verb's allowlist trace parses", why
                )
                return
            red, notes, spent = _classify(live, verb)
            core_size = len(_CORE[verb])
            if red:
                led.fail_row(
                    f"the {verb} verb's syscall set is a pinned closed set",
                    f"names OUTSIDE the allowlist: {red} — a dependency "
                    "smuggled a new syscall into a lifecycle verb (the "
                    "LTS drift signal, caught the push it landed)",
                )
            else:
                detail = (
                    f"{len(spent)}/{core_size} pinned core names spent, "
                    f"0 outside — a closed set, pinned per push"
                )
                if notes:
                    detail += (
                        f"; observed-open (the environment's own, not "
                        f"product drift): {notes}"
                    )
                if verb == "on":
                    detail += (
                        "; the window is the lift-off (spawn to gate-on) "
                        "— the parked loop's cadence is the compositor's "
                        "wake pattern, honestly not this row's contract"
                    )
                led.pass_row(
                    f"the {verb} verb's syscall set is a pinned closed set",
                    detail,
                )
            # The floor certificate (night-frontier-Z16, move 2): the
            # same trace's COUNTS against the floor the estate's own
            # shape derives — every map created, every pin planted,
            # the hand-over made, the device born, the bell rung.
            sm_floor.row(led, verb, trace_path, shape, shape_why,
                         plane_stands=stood)
            if verb == "attach":
                # The live plane against the declared shape, right
                # after the load lane planted it.
                sm_floor.plane_row(led, shape, shape_why)

        # The root-lifetime certificate (night-frontier-Z18): the
        # privilege matrix's root window, a pinned quantity. The
        # reading is the attach verb's own wall life under the same
        # stock trace every other row rides — no second instrument;
        # the row's band and the tracer's overhead are named in the
        # table's comment. Calibration-open: an unnamed line is the
        # forcing row, the reading published for the bake.
        with Step(led, "the root-lifetime certificate (night-frontier-Z18)"):
            if attach_ms is None:
                led.fail_row(
                    "the attach verb's wall life reads",
                    "the walk never ran the load lane — the root window "
                    "cannot be judged without the attach verb's own run",
                )
                return
            try:
                with open("/proc/sys/kernel/osrelease", encoding="utf-8") as fh:
                    release = fh.read().strip()
            except OSError as exc:
                led.fail_row(
                    "the root-lifetime table reads the kernel's own uname",
                    f"/proc/sys/kernel/osrelease does not read: {exc}",
                )
                return
            line = _major_minor(release)
            if line is None:
                led.fail_row(
                    "the root-lifetime table reads the kernel's own uname",
                    f"the osrelease {release!r} does not parse as a "
                    "kernel version",
                )
                return
            ok, detail = _judge_lifetime(
                attach_ms, _LIFETIME_TABLE.get(line), release, line
            )
            if ok:
                led.pass_row("the root window holds its band on this kernel line", detail)
            else:
                led.fail_row("the root window holds its band on this kernel line", detail)
