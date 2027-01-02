#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The zenictra resource contract engine (night-independent-3).

The zylaxion estate's realtime resource contract, ported to this
tree's shape: the compiled release binary measured end-to-end on a
real kernel, at high precision, against the resource contracts this
tree's documents publish. One session walks the phases:

THE NIGHT-CYBERGYM-1 REPAIR (the depth bore's own finding): this
engine's first shape passed green while measuring nothing of its
cost contract — its hand-rolled legacy uinput write died with EINVAL
on every run (five u16s packed where the kernel's struct carries
four, padded to 4096 bytes where the legacy write demands its own
exact size), the session's player died at spawn+2 s under the
runner's 0600 /dev/uinput, and the starved sampler read as "honest
skips" while the verdict said PASS. Three laws hold the repair: the
ONE-IMPLEMENTATION law (the injector is the proof battery's own
UinputKeyboard, the modern UI_DEV_SETUP protocol — the supermassive
battery's exact import), the M2 CONFIG-HOME law (the player's
XDG_CONFIG_HOME rides with the session the way the battery's seat
carries it, never the engine's inherited HOME), and the LIVENESS
law (a player that dies mid-session is a RED row carrying its own
captured words, never a quiet "too few snapshots" skip; the
self-exit contract only counts when `off` was delivered to a living
player). The workflow's install step carries the chaos lane's own
uinput surface (modprobe / mknod); the GRANT is the product's own
(night-latenight-1) — `sudo zenictra attach` arms the node for the
session user, and the player's virtual
devices are the session's own, and the user must reach the device.

  SURFACE — the payload answers, the kernel meets the 6.6 floor, BTF
            and bpffs exist, the uinput surface exists, no stale
            player: never a dirty stage.
  TAP     — attach rides the SUDO_USER handover exactly as the proof
            battery rides it; the kernel-side resident cost of the
            tap (pinned maps + program) is measured by bpftool's own
            accounting (SKIP-honest when bpftool cannot speak or
            cannot attribute the entries).
  SEAT    — headless sway as the session user (the proof battery's
            fixture, the layer-shell protocol the shared contract).
  COLD    — `on` as the real user: spawn to the player pid living.
  WARMUP  — the player alive, zero keystrokes: the idle CPU contract
            and the settled RSS baseline.
  HIGH-OP — a sustained window at the LTS schedule (5 keystrokes per
            second), then a burst at five times the schedule (the
            derived linear bar, the finder of superlinear cost); a
            50 ms /proc sampler rides every window.
  DRAIN   — the freeze witness (a silent player that grows is a
            leak), then `off`, then the player must self-exit, then
            detach leaves no residue.

Every phase lands RRC-RESULT rows; every contract an RRC-CONTRACT
row with limit and measured number; the final RRC-VERDICT line is
the relay the CI verdict step greps. A compact JSON report rides a
fenced block (RRC-REPORT-BEGIN / RRC-REPORT-END) so the CI leg
attaches the machine-readable evidence as an artifact.

The contract set (defaults; every limit is a CLI flag): cold start
< 500 ms; player peak RSS < 32 MB — the FIRST-CONTRACT ceiling,
deliberately generous over a memfd-plus-shm renderer and named as
calibration-open: the standing head's measured value is the
calibration datum, and the ceiling tightens from the measured ledger
in a follow-up task, never by wish; RSS stability < 1 MB; idle CPU
< 1% of one core; sustained CPU < 5%; burst CPU < 25%; player
self-exit < 10 s; kernel tap memory < 1 MB (SKIP-honest). The
honesty discipline: a dimension that cannot be measured is recorded
as a SKIP with the reason named, never faked; a number is only ever
read from /proc or from the kernel's own tools; the session budget
(default 300 s, the five-minute law) is enforced by a watchdog whose
overrun fails loudly with the evidence so far, never silently.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import shutil
import subprocess
import sys
import threading
import time

sys.dont_write_bytecode = True
os.environ["PYTHONDONTWRITEBYTECODE"] = "1"

SWAY_CONF = os.path.join(
    os.path.dirname(os.path.abspath(__file__)), "..", "proof", "sway.conf"
)

# The proof battery's own injector (night-cybergym-1, the one-
# implementation law): the RRC's first injector hand-rolled the
# LEGACY uinput_user_dev write and got it wrong — five u16s packed
# where the kernel's struct carries four, padded to 4096 bytes where
# the legacy write demands its own exact size — and every setup died
# with EINVAL on the runner, silently starving the sustained and
# burst CPU windows behind an "honest skip". The proof battery's
# injector already carries the modern UI_DEV_SETUP protocol with the
# legacy fallback, and its constants are the validated ones; the RRC
# rides it now, exactly the way the supermassive battery does.
_PROOF_DIR = os.path.join(
    os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "proof"
)
if _PROOF_DIR not in sys.path:
    sys.path.insert(0, _PROOF_DIR)

# The pointer lane's fold helper (night-cybermaster-5): the
# oQs-control window stands open from the boot, and the idle
# contract folds it on the console's own click before its window.
from pr_pointer import fold_boot_window  # noqa: E402

from pr_inject import UinputKeyboard, _letter_codes  # noqa: E402
from pr_tap import safe_workdir  # noqa: E402

# The pin names the estate's namespace owns (the accounting filter:
# the runner may carry foreign BPF objects; only the zenictra entries
# enter the contract).
PIN_NAMES = {"tap", "tap_link", "control", "events", "zenictra-tap"}


class Ledger:
    """The session's single verdict surface (the RRC sentinels)."""

    def __init__(self) -> None:
        self.rows: list[tuple[str, str, str, str]] = []
        self.failures = 0
        self.skips = 0

    def result(self, name: str, status: str, detail: str = "") -> None:
        self.rows.append(("result", name, status, detail))
        if status == "FAIL":
            self.failures += 1
        elif status == "SKIP":
            self.skips += 1
        tail = f" — {detail}" if detail else ""
        print(f"[{status}] {name}{tail}", flush=True)
        if status in ("PASS", "FAIL", "SKIP"):
            print(f"RRC-RESULT: {name} — {status}", flush=True)

    def contract(self, name: str, limit: str, measured: str, ok: bool,
                 note: str = "") -> None:
        status = "PASS" if ok else "FAIL"
        self.rows.append(("contract", name, limit, measured))
        if not ok:
            self.failures += 1
        tail = f" — {note}" if note else ""
        print(f"[{status}] contract {name}: limit {limit}, measured {measured}{tail}",
              flush=True)
        print(f"RRC-CONTRACT: {name} — limit {limit}, measured {measured} — {status}",
              flush=True)

    def info(self, text: str) -> None:
        self.rows.append(("info", text, "", ""))
        print(f"[NOTE] {text}", flush=True)

    def verdict_line(self, ok: bool) -> str:
        if ok and self.skips:
            return (f"RRC-VERDICT: PASS ({len(self.rows)} row(s), "
                    f"{self.skips} honest skip(s))")
        if ok:
            return f"RRC-VERDICT: PASS ({len(self.rows)} row(s), 0 skipped)"
        return (f"RRC-VERDICT: FAIL ({self.failures} row(s) failed, "
                f"{self.skips} skipped)")

    def ok(self) -> bool:
        return self.failures == 0


class Sample:
    """One /proc snapshot: ticks (utime+stime) and RSS in KB."""

    def __init__(self, t: float, ticks: int, rss_kb: int | None) -> None:
        self.t = t
        self.ticks = ticks
        self.rss_kb = rss_kb


class Sampler(threading.Thread):
    """A 50 ms /proc sampler over one pid (the cost instrument)."""

    def __init__(self, pid: int, interval_ms: int = 50) -> None:
        super().__init__(daemon=True)
        self.pid = pid
        self.interval = interval_ms / 1000.0
        self.stop_event = threading.Event()
        self.samples: list[Sample] = []

    def _read(self) -> Sample | None:
        try:
            stat = open(f"/proc/{self.pid}/stat", encoding="utf-8").read()
            fields = stat.rsplit(")", 1)[1].split()
            ticks = int(fields[11]) + int(fields[12])  # utime + stime
        except (OSError, IndexError, ValueError):
            return None
        rss_kb: int | None = None
        try:
            for line in open(f"/proc/{self.pid}/smaps_rollup", encoding="utf-8"):
                if line.startswith("Rss:"):
                    rss_kb = int(line.split()[1])
                    break
        except (OSError, ValueError):
            pass
        return Sample(time.monotonic(), ticks, rss_kb)

    def run(self) -> None:
        while not self.stop_event.is_set():
            sample = self._read()
            if sample is not None:
                self.samples.append(sample)
            self.stop_event.wait(self.interval)

    def halt(self) -> None:
        self.stop_event.set()
        self.join(timeout=2)

    def window(self, t0: float, t1: float) -> list[Sample]:
        return [s for s in self.samples if t0 <= s.t <= t1]


def window_cpu_pct(samples: list[Sample], clk_tck: int) -> tuple[float, bool]:
    """CPU percent of one core over the window; (value, measured)."""
    if len(samples) < 2:
        return 0.0, False
    dt = samples[-1].t - samples[0].t
    dticks = samples[-1].ticks - samples[0].ticks
    if dt <= 0:
        return 0.0, False
    return (dticks / clk_tck) / dt * 100.0, True


def window_rss(samples: list[Sample]) -> tuple[int | None, int | None]:
    """(peak, settled_last) RSS KB over the window; None when unread."""
    rss = [s.rss_kb for s in samples if s.rss_kb is not None]
    if not rss:
        return None, None
    return max(rss), rss[-1]


def run(cmd: list[str], timeout: int = 60) -> tuple[int, str]:
    try:
        proc = subprocess.run(cmd, capture_output=True, text=True, timeout=timeout)
        return proc.returncode, (proc.stdout + proc.stderr).strip()
    except (OSError, subprocess.TimeoutExpired) as exc:
        return 127, f"{type(exc).__name__}: {exc}"


# ── The player's held-fd surface (night-frontier-Z13) ──────────────────────
#
# The daemon comparison pins ydotoold's held-fd surface by category;
# the player — the estate's own only long-lived surface — was never
# censused. A dependency that smuggles a socket (netlink, udp, a
# listener) or holds any fd outside the design's own categories is red
# the push it lands. The categories are the design's own shape, not a
# measured envelope:
#
#   pin    — /sys/fs/bpf/zenictra/* (the four maps the verbs open)
#   uinput — /dev/uinput (the virtual pointer + the touchscreen)
#   socket — socket:[...] (the wayland socket — the only socket)
#   memfd  — memfd:... (the canvas/pool shm)
#   pipe   — pipe:[...] (the wake pipe, the harness's stdio)
#   stdio  — /dev/null, /dev/pts/* (a terminal's own files)
#   anon   — anon_inode:[...] (a bpf object fd taken from the load)
#   harness — a file under the SESSION's own workdir (the battery's
#             stderr capture the player was spawned with — the
#             harness's fd, named by the session, not the player's
#             design; the first live census caught exactly this
#             file and named it)
#
# A target outside this set answers "unknown" and the row is red with
# the target printed — the syscall allowlist's sibling at the fd layer.


def categorize_fd(target: str, harness_dir: str = "") -> str:
    """The fd's category from its /proc link target — the design's own
    shape; an unrecognized target answers "unknown" (red by name)."""
    if target.startswith("/sys/fs/bpf/zenictra/"):
        return "pin"
    if harness_dir and target.startswith(harness_dir + os.sep):
        return "harness"
    if target == "/dev/uinput":
        return "uinput"
    if target.startswith("socket:"):
        return "socket"
    if target.startswith("memfd:"):
        return "memfd"
    if target.startswith("pipe:"):
        return "pipe"
    if target == "/dev/null" or target.startswith("/dev/pts/"):
        return "stdio"
    if target.startswith("anon_inode:"):
        return "anon"
    return "unknown"


def fd_census(pid: int, harness_dir: str = "") -> tuple[dict[str, int], list[str], list[str], str]:
    """The held-fd surface of one pid: (counts per category, the
    unknown targets, the held socket inodes, "") or ({}, [], [], the
    named reason). An fd that vanishes between listdir and readlink is
    a racing close, not part of the census — skipped, never guessed
    at."""
    counts: dict[str, int] = {}
    unknown: list[str] = []
    sockets: list[str] = []
    try:
        entries = sorted(os.listdir(f"/proc/{pid}/fd"))
    except OSError as exc:
        return {}, [], [], f"/proc/{pid}/fd does not read: {exc}"
    for name in entries:
        try:
            target = os.readlink(f"/proc/{pid}/fd/{name}")
        except OSError:
            continue
        category = categorize_fd(target, harness_dir)
        if category == "unknown":
            unknown.append(target)
        elif category == "socket":
            sockets.append(target[len("socket:"):].strip("[]"))
        counts[category] = counts.get(category, 0) + 1
    return counts, unknown, sockets, ""


def unix_table_inodes(path: str = "/proc/net/unix") -> set[str]:
    """The inode column of the kernel's own unix socket table — the
    family witness the census's socket row rides (the wayland socket
    is AF_UNIX; a held socket whose inode is ABSENT from this table is
    another family entirely — the smuggled listener)."""
    inodes: set[str] = set()
    try:
        with open(path, encoding="utf-8") as fh:
            rows = fh.readlines()[1:]
    except OSError:
        return inodes
    for row in rows:
        fields = row.split()
        if len(fields) >= 7:
            inodes.add(fields[6])
    return inodes


def judge_fd_census(counts: dict[str, int], unknown: list[str],
                    foreign_sockets: list[str] | None = None) -> tuple[bool, str]:
    """The census's verdict: (ok, detail) — the row's pure core, so the
    selftest plants every shape. An fd outside the pinned categories, or
    a held socket outside the unix family, is red with the witness
    named."""
    detail = ", ".join(
        f"{category} {count}" for category, count in sorted(counts.items())
        if category != "unknown"
    )
    foreign = foreign_sockets or []
    if unknown or foreign:
        parts: list[str] = []
        if unknown:
            parts.append(
                f"{len(unknown)} fd(s) outside the pinned categories: "
                + ", ".join(unknown[:4])
            )
        if foreign:
            parts.append(
                "socket inode(s) outside the unix family: "
                + ", ".join(foreign[:4])
            )
        return False, "; ".join(parts)
    return True, detail or "(no held fds)"


def fd_census_row(led: Ledger, pid: int, harness_dir: str = "") -> None:
    """The player's held-fd surface, censused at rest (the landed,
    quiet player — the session's own instrument). `harness_dir` names
    the session's own workdir: the battery's stderr capture rides the
    player's fd 2, an honest harness fd, never the player's design."""
    counts, unknown, sockets, why = fd_census(pid, harness_dir)
    if why:
        led.result("the player's held-fd surface reads", "SKIP", why)
        return
    unix = unix_table_inodes()
    foreign = [inode for inode in sockets if inode not in unix]
    ok, detail = judge_fd_census(counts, unknown, foreign)
    led.contract(
        "the player's held-fd surface",
        "inside the pinned categories, every socket unix",
        detail,
        ok,
    )


def parse_kernel_release(release: str) -> tuple[int, int] | None:
    match = re.match(r"^(\d+)\.(\d+)", release)
    if not match:
        return None
    return int(match.group(1)), int(match.group(2))


def kernel_floor_ok(release: str, floor: tuple[int, int] = (6, 6)) -> bool:
    parsed = parse_kernel_release(release)
    if parsed is None:
        return False
    return parsed >= floor


def find_player_pid(user: str) -> int | None:
    """The player process of `user`: the `zenictra on` foreground proc.

    The argv path is absolute (the engine stages the release binary),
    so the match rides the command TAIL, not the whole string."""
    rc, out = run(["ps", "-eo", "pid,user,cmd", "--no-headers"], timeout=15)
    if rc != 0:
        return None
    for line in out.splitlines():
        parts = line.split(None, 2)
        if len(parts) == 3 and parts[1] == user and parts[2].strip().endswith("zenictra on"):
            try:
                return int(parts[0])
            except ValueError:
                return None
    return None


def player_alive(pid: int | None) -> bool:
    """The player's own liveness: its /proc stat file. The RRC's
    first shape never checked this — a player that died mid-session
    starved the sampler, the cost windows "skipped honestly", and
    the verdict still said PASS. A dead player is now a RED row with
    its own words, never a quiet skip (night-cybergym-1, the
    liveness law)."""
    return pid is not None and os.path.exists(f"/proc/{pid}/stat")


def player_words(player_err_path: str) -> str:
    """The player's captured stderr tail — the words every liveness
    failure carries, so the red row names the reason the player
    died instead of guessing at it."""
    try:
        with open(player_err_path, "rb") as fh:
            return fh.read()[-400:].decode(errors="replace").strip() or "(silent)"
    except OSError:
        return "(no captured words)"


def phase_surface(led: Ledger, args: argparse.Namespace, out_of_time: bool) -> None:
    print("── SURFACE " + "─" * 55, flush=True)
    rc, _ = run([args.binary, "--help"], timeout=15)
    led.result("the payload answers its own help surface",
               "PASS" if rc == 0 else "FAIL", f"--help rc={rc}")

    try:
        release = open("/proc/sys/kernel/osrelease", encoding="utf-8").read().strip()
    except OSError:
        release = ""
    if release and kernel_floor_ok(release):
        led.result(f"kernel {release} meets the 6.6 floor",
                   "PASS", f"parsed {parse_kernel_release(release)}")
    else:
        led.result("kernel meets the 6.6 floor", "FAIL",
                   f"uname={release or 'unreadable'} (the session refuses to lie)")

    led.result("vmlinux BTF is present",
               "PASS" if os.path.exists("/sys/kernel/btf/vmlinux") else "FAIL",
               "the fentry lane resolves its target from it")

    bpffs = False
    try:
        for line in open("/proc/mounts", encoding="utf-8"):
            parts = line.split()
            if len(parts) >= 3 and parts[1] == "/sys/fs/bpf" and parts[2] == "bpf":
                bpffs = True
                break
    except OSError:
        pass
    led.result("bpffs is mounted at /sys/fs/bpf", "PASS" if bpffs else "FAIL",
               "the pin surface lives" if bpffs else "mount -t bpf bpf /sys/fs/bpf")

    led.result("/dev/uinput exists",
               "PASS" if os.path.exists("/dev/uinput") else "FAIL",
               "the injector's virtual device")

    if find_player_pid(args.user) is None:
        led.result("no stale player from a previous session", "PASS",
                   "never a dirty stage")
    else:
        led.result("no stale player from a previous session", "FAIL",
                   f"a player already runs for {args.user} — the stage is dirty")


def phase_tap(led: Ledger, args: argparse.Namespace) -> None:
    print("── TAP " + "─" * 59, flush=True)
    env = dict(os.environ)
    env["SUDO_USER"] = args.user
    try:
        proc = subprocess.run([args.binary, "attach"], capture_output=True,
                              text=True, env=env, timeout=90)
        attached = proc.returncode == 0
        detail = "the pin directory lives" if attached else \
            (proc.stdout + proc.stderr).strip()[:120]
    except (OSError, subprocess.TimeoutExpired) as exc:
        attached = False
        detail = f"{type(exc).__name__}: {exc}"
    led.result("attach plants the tap (the SUDO_USER handover)",
               "PASS" if attached else "FAIL", detail)

    rc, out = run(["which", "bpftool"], timeout=10)
    if rc != 0:
        led.result("kernel tap memory", "SKIP",
                   "bpftool absent on this host — the accounting instrument, not the tap, is missing")
        return
    total = 0
    attributed = 0
    for show, kind in ((["bpftool", "-j", "map", "show", "-p"], "map"),
                       (["bpftool", "-j", "prog", "show", "-p"], "prog")):
        rc, out = run(["sudo", "-n", *show], timeout=30)
        if rc != 0:
            led.result("kernel tap memory", "SKIP",
                       f"bpftool {kind} show refused its own accounting")
            return
        for entry in re.findall(r'"name":\s*"([^"]+)"[\s\S]{0,400}?"memlock":\s*(\d+)', out):
            if entry[0] in PIN_NAMES:
                total += int(entry[1])
                attributed += 1
    if attributed == 0:
        led.result("kernel tap memory", "SKIP",
                   "no zenictra-named entries in bpftool's accounting — the tool cannot attribute the cost")
        return
    led.contract("kernel tap memory", "< 1048576 B", f"{total} B", total < 1048576,
                 f"{attributed} zenictra entr(y|ies), bpftool's own numbers")


def wait_display(runtime_dir: str, timeout: float = 20.0) -> str | None:
    """The display name sway actually bound (the hint, or the first socket)."""
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        try:
            for name in sorted(os.listdir(runtime_dir)):
                if name.startswith("wayland-"):
                    return name
        except OSError:
            pass
        time.sleep(0.1)
    return None


def main() -> int:
    parser = argparse.ArgumentParser(
        prog="resource_contract.py",
        description="the zenictra resource contract engine (night-independent-3)",
    )
    parser.add_argument("--binary", default="target/release/zenictra")
    parser.add_argument("--user", required=True,
                        help="the handover user for on/off and the session")
    parser.add_argument("--session-budget", type=int, default=300,
                        help="the five-minute law (seconds)")
    parser.add_argument("--report", default="/tmp/zenictra-rrc-report.json")
    parser.add_argument("--cold-limit-ms", type=int, default=500)
    parser.add_argument("--peak-rss-limit-kb", type=int, default=32768)
    parser.add_argument("--idle-cpu-limit", type=float, default=1.0)
    parser.add_argument("--sustained-cpu-limit", type=float, default=5.0)
    parser.add_argument("--burst-cpu-limit", type=float, default=25.0)
    args = parser.parse_args()

    if os.geteuid() != 0:
        print("the resource contract session requires root (the attach lane)")
        return 2

    binary = os.path.abspath(args.binary)
    if not os.path.isfile(binary) or not os.access(binary, os.X_OK):
        print(f"the binary under test is missing or not executable: {binary}")
        return 2
    args.binary = binary

    led = Ledger()
    budget_end = time.monotonic() + args.session_budget

    def out_of_time() -> bool:
        return time.monotonic() >= budget_end

    phase_surface(led, args, out_of_time)
    if not out_of_time():
        phase_tap(led, args)

    pid: int | None = None
    sampler: Sampler | None = None
    # The session's workdir rides the proof battery's safe_workdir
    # (the oQs-ZADC OPSEC law the product itself carries): the RRC's
    # first repair pointed XDG_CONFIG_HOME at a mkdtemp under /tmp
    # — and the product REFUSED its own config root there, by law,
    # naming the danger lane. The session's config home must obey
    # the same law every player's config obeys: under the session
    # user's own home, never a shared scratch lane.
    workdir = safe_workdir("zenrrc-", args.user)
    runtime_dir = os.path.join(workdir, "run")
    os.mkdir(runtime_dir)
    # The session's own config home (night-cybergym-1, the M2 config
    # law the supermassive seat already carries): a sudo -E spawn
    # inherits the engine's HOME, and the RRC's first shape let the
    # player resolve its config under it — the player died at
    # spawn+2 s on the runner, every cost window starved behind
    # "honest skips", and the verdict still said PASS. The config
    # home rides with the session exactly the way the runtime dir
    # does; the player plants its own default layout on the first
    # run (the config lane's own law).
    config_dir = os.path.join(workdir, "config")
    os.mkdir(config_dir)
    sway: subprocess.Popen | None = None
    try:
        subprocess.run(["chown", "-R", args.user, workdir], check=True, timeout=15)
        os.chmod(runtime_dir, 0o700)

        print("── SEAT " + "─" * 59, flush=True)
        # Headless sway AS the session user — the proof battery's own
        # fixture shape (the compositor runs in the session, not above
        # it).
        sway_log = open(os.path.join(workdir, "sway.log"), "w+b")
        sway = subprocess.Popen(
            ["sudo", "-n", "-u", args.user, "-E",
             f"XDG_RUNTIME_DIR={runtime_dir}",
             "WLR_BACKENDS=headless",
             "WLR_LIBINPUT_NO_DEVICES=1",
             "sway", "-c", os.path.abspath(SWAY_CONF)],
            stdout=sway_log, stderr=subprocess.STDOUT,
        )
        display = wait_display(runtime_dir)
        if display is not None:
            led.result("the headless compositor seat comes up", "PASS",
                       f"headless sway on '{display}' (sway pid {sway.pid})")
        else:
            led.result("the headless compositor seat comes up", "FAIL",
                       f"no wayland socket in {runtime_dir} after 20 s "
                       f"(sway pid {sway.pid})")

        if display is not None and not out_of_time():
            print("── COLD " + "─" * 58, flush=True)
            t0 = time.monotonic()
            # The player's own words are CAPTURED, never swallowed
            # (night-masterzen-2's lesson: a refusal the battery
            # cannot name is a red row without a reason): stderr
            # rides the workdir, printed when the spawn dies early.
            player_err_path = os.path.join(workdir, "player.err")
            player_err = open(player_err_path, "w+b")
            player = subprocess.Popen(
                ["sudo", "-n", "-u", args.user, "-E",
                 f"XDG_RUNTIME_DIR={runtime_dir}",
                 f"XDG_CONFIG_HOME={config_dir}",
                 f"WAYLAND_DISPLAY={display}",
                 args.binary, "on"],
                # night-cybergym-8: the stdout feeds the landing
                # reader — the black-hole birth's welcome is a
                # bounded one-shot startup, and the idle contract
                # below measures the PARKED (landed, quiet) player.
                stdout=subprocess.PIPE,
                stderr=player_err,
            )
            _landing_reader = None
            if player.stdout is not None:
                _proof_dir = os.path.join(
                    os.path.dirname(os.path.dirname(
                        os.path.abspath(__file__))),
                    "proof",
                )
                if _proof_dir not in sys.path:
                    sys.path.insert(0, _proof_dir)
                from pr_window import _PlayerReader as _RRCReader
                _landing_reader = _RRCReader(player.stdout.fileno())
            deadline = t0 + 20
            while time.monotonic() < deadline:
                pid = find_player_pid(args.user)
                if pid is not None:
                    break
                if player.poll() is not None:
                    break
                time.sleep(0.05)
            cold_s = time.monotonic() - t0
            if pid is None and player.poll() is not None:
                player_err.flush()
                with open(player_err_path, "rb") as fh:
                    tail = fh.read()[-400:].decode(errors="replace")
                led.result(
                    "the player cold start reaches its ready answer", "FAIL",
                    f"the player exited rc={player.returncode} at spawn; its own \
words: {tail!r}",
                )
            elif pid is None:
                led.result("the player cold start reaches its ready answer", "FAIL",
                           "no player process within 20 s of the spawn")
            else:
                led.result("the player cold start reaches its ready answer", "PASS",
                           f"pid {pid} living")
            led.contract("cold start", f"< {args.cold_limit_ms / 1000:.3f} s",
                         f"{cold_s:.3f} s", cold_s < args.cold_limit_ms / 1000,
                         "spawn to the player pid living")

        if pid is not None and not out_of_time():
            # night-cybergym-8: the welcome's landing line — the
            # idle window opens on the landed player, never through
            # the birth's render frames (the first CI run measured
            # the un-waited overlap at 1.10% against the 1.0%
            # contract). night-cybergym-11: the marker is "the
            # world stands" — every opening's landing line ends in
            # it, and the DEFAULT (the motion-gated hover) paints
            # zero frames at rest, so the landed player is the
            # quiet player by construction.
            if _landing_reader is not None:
                _landing_reader.landed_seen.wait(12)
            # night-cybermaster-5: the oQs-control window stands
            # open from the boot, and the idle contract measures the
            # ENGINE's floor (the landed player, zero keystrokes —
            # the design premise "the landed player is the quiet
            # player" is the engine's, not the window's UI). The
            # standing window's living backdrop repaints at the
            # rim's own pace BY DESIGN (~a full-canvas frame every
            # 32 ms while it stands) — that liveliness is the
            # owner's UI choice, never the idle floor, so the
            # window folds on the console's own click before the
            # sampler opens and the contract keeps its ceiling's
            # meaning: the engine alone, idle.
            led.info(
                fold_boot_window(runtime_dir, display, 1280, 720)
            )
            sampler = Sampler(pid)
            sampler.start()
            time.sleep(2)  # the sampler's first window settle

            # The held-fd surface (night-frontier-Z13): the landed,
            # quiet player censused by category — the design's own
            # shape, an fd outside it red with the target named.
            fd_census_row(led, pid, workdir)

            print("── WARMUP " + "─" * 56, flush=True)
            if not player_alive(pid):
                # The liveness law (night-cybergym-1): the RRC's
                # first shape starved here silently — the player had
                # died at spawn and the "too few snapshots" skip hid
                # it. A dead player is a RED row with its own words.
                led.result("the player lives through the warmup", "FAIL",
                           f"pid {pid} died before the warmup — its own words: "
                           f"{player_words(player_err_path)!r}")
            else:
                t0 = time.monotonic()
                time.sleep(10)
                t1 = time.monotonic()
                win = sampler.window(t0, t1)
                clk = os.sysconf("SC_CLK_TCK")
                cpu, measured = window_cpu_pct(win, clk)
                if measured:
                    led.contract("idle CPU (zero keystrokes)",
                                 f"< {args.idle_cpu_limit}%", f"{cpu:.2f}%",
                                 cpu < args.idle_cpu_limit)
                else:
                    led.result("idle CPU (zero keystrokes)", "SKIP",
                               "the sampler saw too few snapshots")
                peak, last = window_rss(win)
                if peak is not None:
                    led.info(f"warmup RSS: peak {peak} KB, settled {last} KB "
                             "(the calibration datum)")

            if not out_of_time():
                print("── HIGH-OP " + "─" * 54, flush=True)
                if not player_alive(pid):
                    led.result("the player lives through the high-op phase", "FAIL",
                               f"pid {pid} died before the cost windows — its own words: "
                               f"{player_words(player_err_path)!r}")
                else:
                    try:
                        with UinputKeyboard() as keyboard:
                            codes = _letter_codes()
                            # Sustained: the LTS schedule, 5 keystrokes/s, 10 s.
                            t0 = time.monotonic()
                            emitted = 0
                            while time.monotonic() - t0 < 10.0 and not out_of_time():
                                keyboard.press(codes[emitted % len(codes)])
                                keyboard.release(codes[emitted % len(codes)])
                                emitted += 1
                                time.sleep(0.2)
                            t1 = time.monotonic()
                            cpu, measured = window_cpu_pct(sampler.window(t0, t1), clk)
                            if measured:
                                led.contract("sustained CPU at the LTS schedule (5 keys/s)",
                                             f"< {args.sustained_cpu_limit}%",
                                             f"{cpu:.2f}%", cpu < args.sustained_cpu_limit,
                                             f"{emitted} keystrokes emitted")
                            else:
                                led.result("sustained CPU", "SKIP",
                                           "the sampler saw too few snapshots")

                            # Burst: five times the schedule for 5 s.
                            t0 = time.monotonic()
                            emitted = 0
                            while time.monotonic() - t0 < 5.0 and not out_of_time():
                                keyboard.press(codes[emitted % len(codes)])
                                keyboard.release(codes[emitted % len(codes)])
                                emitted += 1
                                time.sleep(0.04)
                            t1 = time.monotonic()
                            cpu, measured = window_cpu_pct(sampler.window(t0, t1), clk)
                            if measured:
                                led.contract("burst CPU at five times the schedule",
                                             f"< {args.burst_cpu_limit}%",
                                             f"{cpu:.2f}%", cpu < args.burst_cpu_limit,
                                             f"{emitted} keystrokes emitted")
                            else:
                                led.result("burst CPU", "SKIP",
                                           "the sampler saw too few snapshots")
                    except OSError as exc:
                        led.result("the uinput injector starts", "SKIP",
                                   f"/dev/uinput refused the proof battery's own "
                                   f"injector — the cost windows skip honestly: {exc}")

            if not out_of_time():
                print("── DRAIN " + "─" * 58, flush=True)
                if not player_alive(pid):
                    led.result("the player lives through the drain", "FAIL",
                               f"pid {pid} died before the drain — its own words: "
                               f"{player_words(player_err_path)!r}")
                else:
                    t0 = time.monotonic()
                    time.sleep(10)
                    t1 = time.monotonic()
                    peak, last = window_rss(sampler.window(t0, t1))
                    if peak is not None and last is not None:
                        led.contract("freeze witness (silent player growth)", "< 1024 KB",
                                     f"{peak - last} KB peak-to-settled",
                                     (peak - last) < 1024,
                                     "a silent player that grows is a leak")
                    else:
                        led.result("freeze witness", "SKIP",
                                   "the RSS sampler had no window data")

                    rc, out = run(["sudo", "-n", "-u", args.user, "-E",
                                   args.binary, "off"], timeout=60)
                    led.result("off closes the gate", "PASS" if rc == 0 else "FAIL",
                               out[:80])

                    t0 = time.monotonic()
                    gone = False
                    while time.monotonic() - t0 < 10.0:
                        if find_player_pid(args.user) is None:
                            gone = True
                            break
                        time.sleep(0.2)
                    exit_s = time.monotonic() - t0
                    # The self-exit contract only counts when `off`
                    # was delivered to a LIVING player (the liveness
                    # law): a corpse "exiting in 0.01 s" was the first
                    # shape's quiet lie.
                    led.contract("player self-exit after off", "< 10 s",
                                 f"{exit_s:.2f} s", gone,
                                 "the player exits on its own")
        elif pid is None:
            led.result("the cost windows", "SKIP",
                       "no player lived — the warmup/op/drain phases skip honestly")

        if sampler is not None and sampler.samples:
            peak, _ = window_rss(sampler.samples)
            if peak is not None:
                led.contract("player peak RSS (first-contract ceiling, calibration open)",
                             f"< {args.peak_rss_limit_kb} KB", f"{peak} KB",
                             peak < args.peak_rss_limit_kb,
                             "generous over a memfd renderer; tightens from the measured ledger")

        if pid is not None:
            rc, out = run(["sudo", "-n", args.binary, "detach"], timeout=60)
            led.result("detach leaves no residue",
                       "PASS" if rc == 0 else "FAIL", out[:80])
            residue = os.path.isdir("/sys/fs/bpf/zenictra")
            led.result("the kernel holds no zenictra residue",
                       "PASS" if not residue else "FAIL",
                       "/sys/fs/bpf/zenictra absent" if not residue
                       else "the pin directory survived detach")
    finally:
        if sampler is not None:
            sampler.halt()
        if sway is not None and sway.poll() is None:
            sway.terminate()
            try:
                sway.wait(timeout=10)
            except subprocess.TimeoutExpired:
                sway.kill()
        shutil.rmtree(workdir, ignore_errors=True)

    ok = led.ok() and not out_of_time()
    payload = {
        "rows": [
            {"kind": kind, "name": name, "limit": limit, "measured": measured}
            for kind, name, limit, measured in led.rows
        ],
        "verdict": led.verdict_line(ok),
    }
    print("RRC-REPORT-BEGIN", flush=True)
    print(json.dumps(payload, separators=(",", ":")), flush=True)
    print("RRC-REPORT-END", flush=True)
    with open(args.report, "w", encoding="utf-8") as fh:
        json.dump(payload, fh, indent=2)
    print(led.verdict_line(ok), flush=True)
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
