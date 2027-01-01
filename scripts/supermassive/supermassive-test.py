#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""supermassive — the whole E2E battery (night-independent-3).

The zenictra supermassive engine, the zelynic lineage's shape: one
Python engine, two lanes.

  --self-test [--binary PATH]   the rootless lane: the static battery
                                (the binary's identity as bytes, the
                                tree's laws as bytes), the repro
                                chain's surfaces, the BTF surface —
                                everything honest without a tap, a
                                seat, or root. Runs anywhere,
                                including a sandbox.
  --full     --binary PATH      the root lane (the runner job and the
                                micro-VM's init both call this): the
                                whole chaos — env probes, the
                                clocksource witness (the seat's ruler
                                named and floored before any nanosecond
                                pin rides it, night-frontier-Z10 row
                                C), the lifecycle journey with every
                                refusal shape named, one shared headless
                                sway seat, the tap metrics (26 letters,
                                latency percentiles), the syscall
                                economy of one touch lifecycle (the
                                strace instrument, night-frontier-Z2),
                                the bubble render metrics (dirty cells,
                                density, entropy, cadence), the 500-key
                                storm with the lifecycle churn and the
                                drain knee — the consumer's sustained
                                drain floor measured live and pinned
                                per kernel line, the paced ladder
                                holding the delivery whole
                                (night-frontier-Z7), the
                                input churn around the tap and — on
                                the guest legs only — the ACPI S3
                                freeze/thaw under the tap (the
                                environment survival,
                                night-frontier-Z3), the torn-save
                                impossibility under SIGKILL storms
                                and the whole-binary syscall
                                allowlist per lifecycle verb
                                (night-frontier-Z4), the latency
                                physics of one press — the
                                propagation chain kernel-stamped at
                                both ends, decomposed hop by hop and
                                pinned per kernel line
                                (night-frontier-Z6), the idle
                                witness, and the no-residue drain.

Every probe lands on one ledger; the ledger prints a human row and
the MASS-RESULT sentinel per probe plus one final MASS-VERDICT line
(the CI relay — the serial console carries them, the e2e lane's
Verdict step greps them; the VM cannot pass exit codes through
qemu).

Exit: 0 only when every row passed. The --full lane is strict: a SKIP
there means an environment the battery demanded is absent, which the
guest contract does not accept (the init stages everything the engine
needs; a missing piece is an assembly bug, never a skip).

The named skip (the honesty law): the zylaxion engine's sm_ux battery
has NO zenictra analog — zenictra's CLI is five verbs with no palette
or spinner layer to audit, and inventing a UX surface to audit would
be theater. The M2 polish pass is that battery's future home.
"""

from __future__ import annotations

import argparse
import os
import subprocess
import sys
import threading
import time

# The root-owned pycache guard: a supermassive run under sudo makes
# CPython drop __pycache__/<module>.cpython-*.pyc files owned by root
# beside these scripts, and the later plain-user `rm -rf` of the tree
# then dies with "Permission denied". Suppress the bytecode caches at
# the source — this process and every python child it spawns.
sys.dont_write_bytecode = True
os.environ["PYTHONDONTWRITEBYTECODE"] = "1"

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from sm_allowlist import battery as allowlist_battery  # noqa: E402
from sm_btf import battery as btf_battery  # noqa: E402
from sm_bubble import battery as bubble_battery  # noqa: E402
from sm_clocksource import battery as clocksource_battery  # noqa: E402
from sm_crash import battery as crash_battery  # noqa: E402
from sm_daemoncompare import battery as daemoncompare_battery  # noqa: E402
from sm_drift import battery as drift_battery  # noqa: E402
from sm_economy import battery as economy_battery  # noqa: E402
from sm_env import (  # noqa: E402
    bpffs_mounted,
    btf_present,
    compositor_surface,
    is_root,
    kernel_floor_ok,
    lockdown_blocks_bpf,
    run,
    uinput_present,
)
from sm_idle import battery as idle_battery  # noqa: E402
from sm_journey import battery as journey_battery  # noqa: E402
from sm_kill import battery as kill_battery  # noqa: E402
from sm_latency import battery as latency_battery  # noqa: E402
from pr_tap import plant_settings  # noqa: E402
from sm_minimal import battery as minimal_battery  # noqa: E402
from sm_multitouch import battery as multitouch_battery  # noqa: E402
from sm_repro import battery as repro_battery  # noqa: E402
from sm_report import Ledger, Step  # noqa: E402
from sm_seat import Seat  # noqa: E402
from sm_static import battery as static_battery  # noqa: E402
from sm_storm import battery as storm_battery  # noqa: E402
from sm_tornado import battery as tornado_battery  # noqa: E402
from sm_survival import hotplug_battery, suspend_battery  # noqa: E402
from sm_tap import battery as tap_battery  # noqa: E402
from sm_witness import battery as witness_battery  # noqa: E402

GUEST_USER = "zed"
REPO_ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

# The mass engine's planted config (night-catch-1): the bubble
# render metrics battery samples the window (80, 500)..(400, 660)
# over this exact row - five tap bubbles, q..t, along y = 560,
# sixty pixels apart. The layout and sm_bubble's SAMPLE_* constants
# are one contract; change them together.
MASS_CONFIG = "".join(
    f'[[bubbles]]\nkey = "{ch}"\nx = {100 + 60 * i}\ny = 560\n\n'
    for i, ch in enumerate("qwert")
)






class PinWatchdog(threading.Thread):
    """Samples the pin directory every 50 ms and records every vanish
    with the concurrent process snapshot: an unlink nobody ran names
    itself by its timestamp and its neighbours."""

    def __init__(self) -> None:
        super().__init__(daemon=True)
        self.stop_event = threading.Event()
        self.events: list[str] = []

    def _mount_ids(self) -> str:
        """The bpffs mount ids this process's namespace sees, at the
        moment of the transition: a changed id is a remount nobody
        ran, the same id with vanished pins is an unlink nobody ran.
        The raw error rides the verdict (a transient mountinfo failure
        during mount-table churn is itself evidence)."""
        ids = []
        err = ""
        for attempt in range(3):
            try:
                ids = [
                    line.split(" - ")[0].strip()
                    for line in open("/proc/self/mountinfo", encoding="utf-8")
                    if "/sys/fs/bpf" in line
                ]
                err = ""
                break
            except OSError as exc:
                err = f"{type(exc).__name__}: {exc}"
                time.sleep(0.05)
        if err:
            return f"(mountinfo error: {err})"
        return "; ".join(ids) or "(no bpffs mount in this namespace)"

    def run(self) -> None:
        import time as _t

        existed = os.path.isdir("/sys/fs/bpf/zenictra")
        while not self.stop_event.is_set():
            now = os.path.isdir("/sys/fs/bpf/zenictra")
            if now != existed:
                rc, out = run(["ps", "-eo", "pid,user,etimes,cmd", "--no-headers"],
                              timeout=10)
                recent = [l for l in out.splitlines() if "zenictra" in l or "sway" in l]
                self.events.append(
                    f"{'VANISHED' if existed else 'APPEARED'} at +{_t.monotonic():.2f} "
                    f"mounts[{self._mount_ids()}]: "
                    f"{'; '.join(recent[-6:])[:200]}"
                )
                existed = now
            self.stop_event.wait(0.05)

    def halt(self) -> None:
        self.stop_event.set()
        self.join(timeout=2)

def _pin_plane_row(ledger: Ledger, when: str) -> None:
    """The pin plane's survival bracket: root lists the pins and the
    bpffs mount IDs at one timestamp, so a vanished pin directory is
    named between two brackets instead of guessed at."""
    rc, out = run(["ls", "-la", "/sys/fs/bpf/zenictra"], timeout=15)
    mounts = ""
    try:
        for line in open("/proc/mountinfo", encoding="utf-8"):
            if "/sys/fs/bpf" in line:
                mounts += line.split(" - ")[0].strip() + " | "
    except OSError:
        pass
    detail = f"pins[{out[:150] if rc == 0 else f'ls rc={rc}: {out[:100]}'}] mounts[{mounts[:150]}]"
    ledger.info(f"the pin plane {when}", detail)

def _env_probes(ledger: Ledger) -> None:
    with Step(ledger, "environment probes"):
        release = ""
        try:
            with open("/proc/sys/kernel/osrelease", encoding="utf-8") as fh:
                release = fh.read().strip()
        except OSError:
            pass
        if release and kernel_floor_ok(release):
            ledger.pass_row(
                f"kernel {release} meets the 6.6 LTS floor",
                f"parsed {release.split('-')[0]}",
            )
        else:
            ledger.fail_row(
                "kernel meets the 6.6 LTS floor",
                f"uname={release or 'unreadable'} (below-floor hosts ride the "
                "refusal witness path, never this battery)",
            )

        if bpffs_mounted():
            ledger.pass_row("bpffs is mounted at /sys/fs/bpf", "the pin surface lives")
        else:
            ledger.fail_row(
                "bpffs is mounted at /sys/fs/bpf",
                "attach cannot pin — mount -t bpf bpf /sys/fs/bpf",
            )

        if btf_present():
            ledger.pass_row("vmlinux BTF is present", "the fentry chain resolves")
        else:
            ledger.fail_row(
                "vmlinux BTF is present",
                "the fentry lane has no type graph to resolve from",
            )

        if lockdown_blocks_bpf():
            ledger.fail_row(
                "kernel lockdown does not withdraw BPF",
                "confidentiality mode blocks every bpf(2) surface",
            )
        else:
            ledger.pass_row("kernel lockdown does not withdraw BPF", "")

        if uinput_present():
            ledger.pass_row("/dev/uinput exists", "the injection surface lives")
        else:
            ledger.fail_row(
                "/dev/uinput exists",
                "the injector has no virtual device to type on",
            )

        if compositor_surface():
            ledger.pass_row("sway and grim are installed", "the seat fixtures live")
        else:
            ledger.fail_row(
                "sway and grim are installed",
                "the seat cannot come up (the full lane's assembly bug, never a skip)",
            )

        rc, out = run(["which", "sudo"])
        if rc == 0:
            ledger.pass_row("sudo is available for the user lanes", "")
        else:
            ledger.fail_row("sudo is available for the user lanes",
                            "the handover lanes need it")


def _ensure_user(ledger: Ledger, user: str) -> None:
    with Step(ledger, f"the real user ({user})"):
        rc, out = run(["id", "-u", user])
        if rc != 0:
            rc, out = run(["useradd", "-m", "-s", "/bin/bash", user], timeout=30)
            if rc != 0:
                ledger.fail_row(
                    f"the real user {user} exists",
                    f"useradd rc={rc}: {out[:100]}",
                )
                return
        ledger.pass_row(f"the real user {user} exists", "")

        # The no-input-group law rides here as a fact: the tap is the
        # only keyboard path, and the user stays OUT of `input`.
        rc, groups = run(["id", "-nG", user])
        if rc == 0 and "input" not in groups.split():
            ledger.pass_row(
                f"{user} holds the no-input-group law",
                f"groups: {groups[:80]}",
            )
        else:
            ledger.fail_row(
                f"{user} holds the no-input-group law",
                f"groups={groups[:80]} (the `input` group is banned by contract)",
            )


def self_test(binary: str) -> int:
    """The rootless lane: everything honest without a tap or root."""
    ledger = Ledger("supermassive self-test (rootless)")
    if is_root():
        print(
            "the self-test lane refuses root — it proves the unprivileged "
            "surface; use --full on the root lane"
        )
        return 2
    static_battery(ledger, binary, REPO_ROOT, root_lane=False)
    repro_battery(ledger, REPO_ROOT)
    btf_battery(ledger, binary, REPO_ROOT, root_lane=False)
    return ledger.finish()


def full(binary: str, user: str) -> int:
    """The root lane: the whole chaos, in order."""
    ledger = Ledger("supermassive full battery (the whole chaos)")
    ledger.strict_skips = True
    if not is_root():
        print("the full battery requires root — the guest init runs it as PID 1's child")
        return 2

    _env_probes(ledger)
    _ensure_user(ledger, user)

    # The clocksource witness (night-frontier-Z10 row C): the seat's
    # ruler named and floored BEFORE any measurement rides it — every
    # nanosecond pin below (Z6's propagation chain, Z7's drain floor,
    # Z9's witness tax) publishes on this clock, and a seat that
    # changed it silently keeps every row green while every reading
    # changes meaning. Two /sys reads and a bounded userspace sample
    # loop; no product line moves.
    clocksource_battery(ledger)

    # The uinput grant (the M2 injection lane's one permission): on
    # the owner's desktop this is the documented `uinput` group
    # membership; on the CI seats the same access rides the mode bit
    # - the proof fleet's own grant shape, named in the ledger. The
    # runner's workflow step makes the node writable; the micro-VM's
    # hand-made node is root-only (the init's chmod 600), and every
    # player spawn died at the injector door (the named refusal)
    # before the gate banner ever arrived - the first M2 E2E legs'
    # five red rows.
    try:
        os.chmod("/dev/uinput", 0o666)
        ledger.info(
            "the uinput grant",
            "/dev/uinput opened to the session user (the CI shape of the "
            "desktop's udev uaccess rule)",
        )
    except OSError as exc:
        ledger.fail_row(
            "the uinput grant",
            f"the grant failed: {exc} — the injector has no virtual device "
            "to type on",
        )

    seat = Seat(user)
    seat_up = seat.start()
    if seat_up is None:
        ledger.fail_row("the shared compositor seat comes up",
                        "no wayland socket after 20 s")
        ledger.finish()
        return 1
    runtime_dir, display = seat_up
    ledger.pass_row(
        "the shared compositor seat comes up",
        f"headless sway on '{display}' for the whole battery",
    )
    # The seat rides the environment: the journey's seat-bound verbs
    # and every Popen below inherit it.
    os.environ["XDG_RUNTIME_DIR"] = runtime_dir
    os.environ["WAYLAND_DISPLAY"] = display
    # The session's config home rides the environment too (the M2
    # config law): the sudo -E spawns below inherit it, so the
    # players' seeded configs and drag-saves land in the seat's own
    # dir — never in the engine's HOME (the micro-VM init runs with
    # HOME="/", the live E2E catch the first M2 push named).
    os.environ["XDG_CONFIG_HOME"] = seat.config_dir

    # The journey walks every refusal shape and LEAVES THE TAP
    # PLANTED (the orchestration law: the seat-bound batteries after
    # it ride the pins it planted; the drain owns the detach). The
    # bracket rows below timestamp the pin plane's survival: a pin
    # directory that vanishes between them is an unlink nobody ran,
    # and the mount IDs name the mount each view rode.
    watchdog = PinWatchdog()
    watchdog.start()
    journey_battery(ledger, binary, user)
    _pin_plane_row(ledger, "after the journey")

    # The render battery's planted layout: the journey above just
    # exercised the live seed path (its players planted the default
    # movement square into the seat's config home on their first
    # spawn); the seat batteries from here on LOAD this known row
    # instead - the same battery-owned-config discipline the proof
    # fleet's own window lane rides, and the window the bubble
    # render metrics sample.
    # night-cybermaster-6, the LTS close: the product REFUSES a
    # seal-less file now (the one-file law — the old migration lane
    # that once sealed this row is gone), so the row plants the way
    # the product's own writer would: the bubble half sealed
    # together with the [zxq] look the retired migration planted
    # (the product's defaults — the oQs silhouette at opacity 1.0,
    # the render rows' calibrated shape) under the current
    # hash-sha256 seal, mode 0600 (the path-security law the
    # battery obeys).
    plant_settings(seat.config_dir, MASS_CONFIG, style="oQs", opacity="1.0")
    subprocess.run(["chown", "-R", user, seat.config_dir], check=True, timeout=15)

    from pr_inject import UinputKeyboard  # the proof estate's injector

    os.makedirs("/tmp/zenmass-shots", exist_ok=True)
    try:
        # Clear the journey's leftover player (off is idempotent by
        # contract): the seat batteries spawn their own players.
        run(seat.env_for() + [binary, "off"])

        with UinputKeyboard() as injector:
            tap_battery(ledger, binary, seat.env_for(), injector)
            # The mutation-minimality certificate
            # (night-frontier-Z14, move 3): the counted straight
            # line becomes the proven-minimal straight line — the
            # static dataflow law over the binary image, then the
            # per-instruction NOP drill through the kernel's own
            # load/attach/probe. Rides right after the tap
            # battery: the plane stands (the journey's law) and
            # the tap's gate is OFF (the tap battery's player is
            # drained) — the estate's own maps are never touched
            # by the drill's fresh ones.
            minimal_battery(ledger, binary, seat.env_for(), injector)
            # The multitouch ceiling witness (night-caffeine-4, the
            # owner's ask): the verbose lane's own truth lines, read
            # from a live player on THIS kernel — the declared band,
            # the support line's agreement, and the device's own
            # registry entry. One bounded spawn, drained by `off`.
            multitouch_battery(ledger, binary, seat.env_for())
            # The verifier-admission drift table (night-frontier-Z5):
            # the Z2 signal made FAIL-able — a uname-keyed pin table
            # with a tight per-line band, an unpinned kernel line red
            # as its own forcing row, so an LTS bump is named in the
            # ledger before a user meets it.
            drift_battery(ledger, binary, user)
            # The syscall economy (night-frontier-Z2, the vault's D):
            # its own player spawn under the stock strace — the exact
            # syscall count per touch lifecycle, typed over the same
            # planted row, pinned from the trace itself.
            economy_battery(ledger, binary, user, seat.env_for(), injector)
            # The latency physics (night-frontier-Z6): the press and
            # release propagation kernel-stamped at both ends (the
            # keyboard's KEY event to the touchscreen's frames, the
            # input core's own clock, no tracer in the pinned window),
            # the decomposition under the straced twin (the wake, the
            # decision, the write cost, the deliver slice — each an
            # independently measured difference, pinned per kernel
            # line), the domain witness, and the two-bridge closure
            # row. Plants its own layout (the hold bubble's release
            # half) and restores the engine's contract row on the way
            # out — the render batteries after it ride MASS_CONFIG.
            latency_battery(ledger, binary, user, seat.env_for(), injector)
            # The witness tax (night-frontier-Z9): the price the
            # host's own input path pays for the tap being
            # attached — the fentry dispatch and the in-kernel
            # filter the host's write(2) on /dev/uinput now
            # carries — measured as the pair-spanning w_r interval
            # attached against detached through the product's own
            # verbs in one ABBA window (the level contrast kills a
            # linear envelope exactly, the far pairing the pure
            # drift meter), ending attached per the leave-standing
            # law: the batteries after it ride the pins it
            # re-planted.
            witness_battery(ledger, binary, user, seat.env_for(), injector)
            bubble_battery(ledger, binary, user, runtime_dir, display,
                           "/tmp/zenmass-shots", injector)
            storm_battery(ledger, binary, user, runtime_dir, display, injector)
            # night-frontier-Z12: the dirty half of the zero-drop law,
            # drilled with intent right after the clean half's storm —
            # the stopped consumer, the counted overflow, the resync.
            tornado_battery(ledger, binary, seat.env_for())
            # The environment survival (night-frontier-Z3): input
            # devices churn around the tap (a second keyboard's
            # plug/unplug rounds, and one destroyed mid-press), and
            # — on the guest legs, where the init arms
            # ZENMASS_SUSPEND — one REAL ACPI S3 freeze/thaw with a
            # hold carried across it. The runner lane carries the
            # hotplug rows live and the suspend row's named note.
            hotplug_battery(ledger, binary, seat.env_for(), injector)
            suspend_battery(ledger, binary, user, seat.env_for(), injector)
            # The torn-save impossibility (night-frontier-Z4): the
            # drag-save lane stormed by randomized SIGKILLs — the
            # config must land old-or-new every cycle, never torn,
            # never missing. Rides the seat's virtual pointer and
            # the ring gesture's entry lane.
            crash_battery(ledger, binary, user, seat.env_for())

        # The idle witness on a fresh player: spawn, park, sample, drain.
        # night-cybergym-8: the player's stdout feeds the landing
        # reader — the black-hole birth's welcome is a bounded one-
        # shot startup (~2-3 s of 30 fps frames), and this lane
        # measures the PARKED (landed, quiet) player.
        # night-cybergym-11: the marker is "the world stands" —
        # every opening's line ends in it. night-cybermaster-5: the
        # oQs-control window stands open from the boot now, and the
        # idle witness measures the ENGINE's floor (the zero-timer
        # law: the poll loop wakes on events, never on timers) — so
        # the standing window folds on the console's own click
        # first: its living backdrop repaints at the rim's own pace
        # BY DESIGN, and that liveliness is UI, never the idle floor.
        player = subprocess.Popen(
            seat.env_for() + [binary, "on"],
            stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
        )
        _idle_reader = None
        if player.stdout is not None:
            from pr_window import _PlayerReader as _IdleReader
            _idle_reader = _IdleReader(player.stdout.fileno())
        deadline = time.monotonic() + 10
        pid = None
        while time.monotonic() < deadline:
            rc, out = run(["ps", "-eo", "pid,user,cmd", "--no-headers"])
            pid = None
            for line in out.splitlines():
                parts = line.split(None, 2)
                if len(parts) == 3 and parts[1] == user \
                        and parts[2].strip().endswith("zenictra on"):
                    pid = int(parts[0])
                    break
            if pid:
                break
            time.sleep(0.05)
        if pid:
            if _idle_reader is not None:
                _idle_reader.landed_seen.wait(12)
            from pr_pointer import fold_boot_window  # the proof estate's pointer
            ledger.info(
                "the idle witness folds the standing window",
                fold_boot_window(seat.runtime_dir, seat.display, 1280, 720),
            )
            idle_battery(ledger, pid)
            run(seat.env_for() + [binary, "off"])
            player.wait(timeout=15)
        else:
            ledger.fail_row("the idle witness player spawns", "no player process")
            player.kill()
        # The whole-binary syscall allowlist (night-frontier-Z4):
        # each lifecycle verb's syscall set pinned as a CLOSED SET
        # under an unfiltered strace — a dependency smuggling a new
        # syscall into attach/on/off/detach is red the push it
        # lands. Rides its own lifecycle (attach -> on -> off ->
        # detach) INSIDE the seat's lifetime (the 'on' verb needs
        # the live compositor — the first live run caught it
        # spawning against a torn-down seat) and leaves the pin
        # plane clear, so the drain below still judges its own
        # no-residue law on an honest surface.
        allowlist_battery(ledger, binary, user, seat.env_for())
        # The daemon comparison (night-frontier-Z10 row A): the
        # EBPF_ONLY_VS_DAEMON doc's comparative half, measured —
        # the pinned ydotoold witness spawned as the session
        # user, its idle residency censused (process, live
        # socket, held fds, RSS — the shape's cost of EXISTING
        # between keystrokes), the estate censused in the same
        # window (zero processes, zero sockets — measured, not
        # argued), and both restated as the quotable contrast.
        # Rides the guest legs that stage the witness; the
        # runner lane carries the named note. After the
        # allowlist so the estate's lifecycle is fully down
        # (the honest off-state: nothing at all) and before the
        # drain so the teardown's cleanliness is the row's own.
        daemoncompare_battery(ledger, user)
    finally:
        watchdog.halt()
        for event in watchdog.events:
            ledger.info("the pin-plane watchdog", event)
        # The compositor's own words on any red battery: a seat that
        # died mid-chaos names itself here (the guest legs have no
        # other window into sway).
        if ledger.failures and seat.sway_log_path:
            tail = seat.log_tail()
            if tail.strip():
                print(f"── the seat's own words (the sway log tail) ──────", flush=True)
                print(tail, flush=True)
        seat.stop()

    _pin_plane_row(ledger, "after the seat batteries")
    static_battery(ledger, binary, REPO_ROOT, root_lane=True)
    repro_battery(ledger, REPO_ROOT)
    btf_battery(ledger, binary, REPO_ROOT, root_lane=True)

    # The kill-matrix (night-frontier-Z19): the fleet's guard dogs
    # drilled live on the product's own state — a tampered seal
    # record, a foreign pin on the real plane, a one-instruction
    # mutant of the real object — each refused by the shipping
    # instrument that owns the law. The battery builds and
    # dismantles its own estate (the drain row below judges the
    # residue after it).
    kill_battery(ledger, binary, user)

    with Step(ledger, "the drain leaves no residue"):
        # off once more (idempotent), then the two-detach walk: the
        # first reaps, the second is the honest no-op, the kernel
        # keeps nothing.
        run(seat.env_for() + [binary, "off"])
        rc, out = run([binary, "detach"])
        rc2, out2 = run([binary, "detach"])
        residue = os.path.isdir("/sys/fs/bpf/zenictra") and os.listdir(
            "/sys/fs/bpf/zenictra"
        )
        if rc == 0 and rc2 == 0 and not residue:
            ledger.pass_row(
                "the whole chaos leaves no kernel residue",
                "two detaches honest (the second the no-op), "
                "/sys/fs/bpf/zenictra absent after the full walk",
            )
        else:
            ledger.fail_row(
                "the whole chaos leaves no kernel residue",
                f"rc={rc}/{rc2} surviving pins: {residue}",
            )
    return ledger.finish()


def main() -> int:
    parser = argparse.ArgumentParser(
        prog="supermassive-test.py",
        description="the zenictra supermassive E2E engine (night-independent-3)",
    )
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument(
        "--self-test",
        action="store_true",
        help="the rootless lane: the static battery + the repro surfaces + the BTF surface",
    )
    mode.add_argument(
        "--full",
        action="store_true",
        help="the root lane: the whole chaos (the runner job and the micro-VM init call this)",
    )
    parser.add_argument(
        "--binary",
        default=None,
        help="the zenictra binary under test (default: target/release/zenictra)",
    )
    parser.add_argument(
        "--user",
        default=None,
        help="the session user (default: the guest's zed)",
    )
    args = parser.parse_args()

    binary = args.binary
    if not binary:
        binary = os.path.join(REPO_ROOT, "target", "release", "zenictra")
    binary = os.path.abspath(binary)
    if not os.path.isfile(binary) or not os.access(binary, os.X_OK):
        print(f"the binary under test is missing or not executable: {binary}")
        print("build it first (cargo build --release) or pass --binary PATH")
        return 2

    user = args.user or GUEST_USER
    print(f"supermassive — binary under test: {binary}")
    print(f"supermassive — repo root: {REPO_ROOT}")
    if args.self_test:
        return self_test(binary)
    return full(binary, user)


if __name__ == "__main__":
    sys.exit(main())
