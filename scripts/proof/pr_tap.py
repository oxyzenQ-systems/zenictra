# SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The tap lifecycle battery (night-independent-1).

The kernel-side control plane, walked end to end on the root lane:
attach (the one privileged surface), the pin layout and its
ownership handover, the idempotency and foreign-entry
classifications, the unprivileged read-back, and the detach
contract (after this, nothing of zenictra remains in the kernel).
The battery ends detached — the floating-window battery replants
what it needs.

The battery drives the SAME canonical invocations the owner runs:
`sudo zenictra attach` / `zenictra detach`, never a bespoke syscall
side door. The handover is the sudo contract itself (SUDO_USER set,
the exact environment `sudo zenictra attach` produces for a real
user).
"""

from __future__ import annotations

import errno
import os
import pwd
import shutil
import tempfile
import subprocess
import sys
import time

sys.dont_write_bytecode = True

from pr_report import Ledger, Step  # noqa: E402

PIN_DIR = "/sys/fs/bpf/zenictra"
# night-masterzen-4: the dropped ledger rides the control plane —
# the overflow counter the player polls for the anti-tornado resync.
PIN_NAMES = ("tap", "tap_link", "control", "events", "dropped")


def _run(binary: str, args: list[str], sudo_user: str | None = None) -> tuple[int, str]:
    """The canonical invocation lane: the binary with the verb, the
    SUDO_USER handover riding the environment exactly as sudo sets
    it for the real user."""
    env = dict(os.environ)
    if sudo_user:
        env["SUDO_USER"] = sudo_user
    try:
        proc = subprocess.run(
            [binary, *args],
            capture_output=True,
            text=True,
            env=env,
            timeout=90,
        )
        return proc.returncode, (proc.stdout + proc.stderr).strip()
    except (OSError, subprocess.TimeoutExpired) as exc:
        return 127, f"{type(exc).__name__}: {exc}"


def _run_as_user(binary: str, args: list[str], user: str) -> tuple[int, str]:
    """The unprivileged lane: the verb as the desktop user runs it."""
    try:
        proc = subprocess.run(
            ["sudo", "-u", user, "--", binary, *args],
            capture_output=True,
            text=True,
            timeout=90,
        )
        return proc.returncode, (proc.stdout + proc.stderr).strip()
    except (OSError, subprocess.TimeoutExpired) as exc:
        return 127, f"{type(exc).__name__}: {exc}"


def _probe_as_user(user: str, *flags: str) -> int:
    """The kernel's permission arithmetic for `user` on /dev/uinput:
    `test` as that user (access(2) with the user's own ids — an ACL
    entry is exactly what it answers). Several flags join through
    -a (a bare `test -r -w FILE` is a syntax error, exit 2 — the
    first live run's catch). Returns the exit code, 127 when the
    probe itself could not run."""
    terms: list[str] = []
    for flag in flags:
        if terms:
            terms.append("-a")
        terms.extend([flag, "/dev/uinput"])
    if not terms:
        terms = ["-e", "/dev/uinput"]
    try:
        proc = subprocess.run(
            ["sudo", "-u", user, "--", "test", *terms],
            capture_output=True,
            text=True,
            timeout=30,
        )
        return proc.returncode
    except (OSError, subprocess.TimeoutExpired):
        return 127


def _alter_acl_as_user(user: str, remove: bool = False) -> int:
    """The owner law, as the granted user: a setxattr (or, with
    `remove`, a removexattr) of the ACL record on /dev/uinput. The
    node is root's, so the kernel answers EPERM for a well-formed
    record (set_posix_acl: the inode's owner or CAP_FOWNER). Returns
    the errno, 127 when the probe could not run."""
    # A VALID record (a grant for some other uid): the kernel parses
    # the bytes before the owner check (do_set_acl -> vfs_set_acl ->
    # set_posix_acl), so a malformed blob would answer EINVAL and
    # prove nothing about ownership.
    record = (
        "import os, errno, struct\n"
        "entries = [(1, 6, 0xFFFFFFFF), (2, 6, %d), (4, 6, 0xFFFFFFFF),\n"
        "           (0x10, 6, 0xFFFFFFFF), (0x20, 0, 0xFFFFFFFF)]\n"
        "blob = struct.pack('<I', 2) + b''.join(struct.pack('<HHI', *e) for e in entries)\n"
        "try:\n"
        "    os.%s('/dev/uinput', 'system.posix_acl_access'%s)\n"
        "    print('ACCEPTED')\n"
        "except OSError as exc:\n"
        "    print(exc.errno)\n"
    ) % (os.getuid() + 1000, "removexattr" if remove else "setxattr",
         "" if remove else ", blob")
    try:
        proc = subprocess.run(
            ["sudo", "-u", user, "--", "python3", "-c", record],
            capture_output=True,
            text=True,
            timeout=30,
        )
    except (OSError, subprocess.TimeoutExpired):
        return 127
    answer = proc.stdout.strip().splitlines()[-1] if proc.stdout.strip() else ""
    return 0 if answer == "ACCEPTED" else (int(answer) if answer.isdigit() else 127)


def _pins_present() -> list[str]:
    try:
        return sorted(os.listdir(PIN_DIR))
    except OSError:
        return []


def battery(ledger: Ledger, binary: str, handover_user: str) -> None:
    """The whole tap family; rows land on the ledger."""
    with Step(ledger, "tap attach — the one privileged surface"):
        rc, out = _run(binary, ["attach"], sudo_user=handover_user)
        if rc == 0 and "tap attached" in out:
            ledger.pass_row("attach plants the tap", out.splitlines()[1][:70])
        else:
            ledger.fail_row(
                "attach plants the tap",
                f"rc={rc}: {out[:300]}",
            )
            # Nothing after this can pass honestly — the whole stage
            # family is downstream of a planted tap. Bail out of
            # this module.
            return

        present = _pins_present()
        missing = [name for name in PIN_NAMES if name not in present]
        if not missing and len(present) == len(PIN_NAMES):
            ledger.pass_row(
                "the pinned control plane layout is complete",
                f"{len(present)} pins at {PIN_DIR}",
            )
        else:
            ledger.fail_row(
                "the pinned control plane layout is complete",
                f"missing={missing} present={present}",
            )

        uid_probe = subprocess.run(
            ["id", "-u", handover_user], capture_output=True, text=True, timeout=15
        )
        expected_uid = int(uid_probe.stdout.strip()) if uid_probe.returncode == 0 else -1
        handed = expected_uid > 0
        for name in PIN_NAMES:
            try:
                stat = os.stat(f"{PIN_DIR}/{name}")
            except OSError:
                handed = False
                break
            if stat.st_uid != expected_uid:
                handed = False
                break
        if handed:
            ledger.pass_row(
                "the pins are handed to the invoking user",
                f"owner={handover_user}",
            )
        else:
            ledger.fail_row(
                "the pins are handed to the invoking user",
                "a pin kept root ownership — unprivileged verbs would fail",
            )

    with Step(ledger, "tap idempotency and classifications"):
        # The shipped contract: a COMPLETE pin set IS attached — the
        # second attach is a classified success shape, nothing to do.
        rc, out = _run(binary, ["attach"], sudo_user=handover_user)
        if rc == 0 and "tap is already attached" in out:
            ledger.pass_row(
                "re-attach over a live tap is an idempotent success",
                out.splitlines()[0][:70],
            )
        else:
            ledger.fail_row(
                "re-attach over a live tap is an idempotent success",
                f"rc={rc}: {out[:200]}",
            )

        # The foreign entry is a DIRECTORY: bpffs refuses to create
        # regular files (objects arrive via the pin syscall only)
        # but accepts mkdir — the same operation the loader itself
        # uses for the pin directory. zenictra's detach law: the pins
        # are removed, the foreign entries stay, and the exit names
        # the residue honestly (rc 1, the refusal lane).
        foreign = f"{PIN_DIR}/foreign-probe"
        planted = False
        try:
            os.mkdir(foreign)
            planted = True
        except OSError:
            pass
        if planted:
            rc, out = _run(binary, ["detach"])
            still_there = os.path.exists(foreign)
            pins_gone = not _pins_present() or not any(
                name in _pins_present() for name in PIN_NAMES
            )
            if rc == 1 and still_there and pins_gone:
                ledger.pass_row(
                    "detach keeps foreign entries and names them honestly",
                    "pins removed, foreign probe survived, rc=1 refusal",
                )
            else:
                ledger.fail_row(
                    "detach keeps foreign entries and names them honestly",
                    f"rc={rc}, foreign-survives={still_there} {out[:160]}",
                )
            try:
                os.rmdir(foreign)
            except OSError:
                pass
            # The detach above is real: the pins are gone. The
            # read-back below needs the live tap, so replant it
            # through the same SUDO_USER handover before the lane
            # moves on.
            rc, out = _run(binary, ["attach"], sudo_user=handover_user)
            if rc == 0 and "tap attached" in out:
                ledger.pass_row(
                    "the lane replants the tap after the foreign probe",
                    out.splitlines()[1][:70],
                )
            else:
                ledger.fail_row(
                    "the lane replants the tap after the foreign probe",
                    f"rc={rc}: {out[:200]}",
                )
                return
        else:
            ledger.skip_row(
                "detach keeps foreign entries and names them honestly",
                "the foreign probe could not be planted (bpffs permission shape)",
            )

    with Step(ledger, "the grant lane — sudo attach arms /dev/uinput, detach revokes"):
        # night-latenight-1, the owner's two-command contract walked
        # on the REAL node: `sudo zenictra attach` (SUDO_USER = the
        # handover user) writes that user's ACL entry on /dev/uinput,
        # reads it back, and proves it with a real open AS that user
        # — before the verb returns. No udev rule, no logind seat, no
        # systemd unit: the node's own permission arithmetic is the
        # whole proof, and the retired chmod 666 never rides here.
        # A clean plane first, so the row below walks the FRESH arm
        # (the early-return lane's "already armed" has its own row).
        _run(binary, ["detach"], sudo_user=handover_user)
        rc, out = _run(binary, ["attach"], sudo_user=handover_user)
        armed = "uinput grant:" in out and "holds rw on /dev/uinput" in out
        if rc == 0 and armed:
            grant_line = next(
                line for line in out.splitlines() if "uinput grant:" in line
            )
            ledger.pass_row(
                "attach arms the /dev/uinput grant for the sudo user",
                grant_line[:120],
            )
        else:
            ledger.fail_row(
                "attach arms the /dev/uinput grant for the sudo user",
                f"rc={rc}, armed={armed}: {out[:240]}",
            )
        # The kernel's own verdict for that identity: the node opens
        # read-write AS the user — no mode bit, no group, no root.
        opened = _probe_as_user(handover_user, "-r", "-w")
        if opened == 0:
            ledger.pass_row(
                "the granted user opens /dev/uinput (the kernel's arithmetic)",
                "test -r -w as the user: exit 0",
            )
        else:
            ledger.fail_row(
                "the granted user opens /dev/uinput (the kernel's arithmetic)",
                f"test -r -w as the user exited {opened}",
            )
        # The stored entry, read through the system's own tool when
        # the runner carries one: user:<name>:rw-.
        getfacl = shutil.which("getfacl")
        if getfacl:
            shown = subprocess.run(
                [getfacl, "/dev/uinput"],
                capture_output=True,
                text=True,
                timeout=30,
            )
            uid = pwd.getpwnam(handover_user).pw_uid
            if f"user:{handover_user}:rw-" in shown.stdout \
                    or f"user:{uid}:rw-" in shown.stdout:
                ledger.pass_row(
                    "the stored ACL names the user",
                    "getfacl /dev/uinput carries the rw entry",
                )
            else:
                ledger.fail_row(
                    "the stored ACL names the user",
                    shown.stdout[:200],
                )
        else:
            ledger.skip_row(
                "the stored ACL names the user",
                "getfacl is not installed on this runner",
            )
        # Idempotence: the second attach finds the entry standing and
        # re-verifies it — the after-reboot command is the same one.
        rc, out = _run(binary, ["attach"], sudo_user=handover_user)
        if rc == 0 and "already armed" in out and "re-verified" in out:
            ledger.pass_row(
                "the idempotent attach re-verifies the standing grant",
                "already armed — re-verified by a real open as that user",
            )
        else:
            ledger.fail_row(
                "the idempotent attach re-verifies the standing grant",
                f"rc={rc}: {out[:240]}",
            )
        # The owner law: the granted user opens the node and can
        # never alter the grant — a setxattr or a removexattr of the
        # ACL record as that user is EPERM (set_posix_acl: the
        # inode's owner or CAP_FOWNER; the node is root's).
        altered = _alter_acl_as_user(handover_user)
        if altered == errno.EPERM:
            ledger.pass_row(
                "the granted user cannot alter the node's ACL",
                "setxattr as the user: EPERM (the owner law)",
            )
        else:
            ledger.fail_row(
                "the granted user cannot alter the node's ACL",
                f"setxattr as the user answered {altered}, not EPERM",
            )
        stripped = _alter_acl_as_user(handover_user, remove=True)
        if stripped == errno.EPERM:
            ledger.pass_row(
                "the granted user cannot strip the node's ACL",
                "removexattr as the user: EPERM (the owner law)",
            )
        else:
            ledger.fail_row(
                "the granted user cannot strip the node's ACL",
                f"removexattr as the user answered {stripped}, not EPERM",
            )
        # Revoke: root's detach takes the entry away again.
        rc, out = _run(binary, ["detach"], sudo_user=handover_user)
        if rc == 0 and "uinput grant: revoked for" in out:
            ledger.pass_row(
                "detach revokes the grant",
                "the pins and the grant retire by one command",
            )
        else:
            ledger.fail_row(
                "detach revokes the grant",
                f"rc={rc}: {out[:240]}",
            )
        denied = _probe_as_user(handover_user, "-w")
        if denied != 0:
            ledger.pass_row(
                "the revoked user can no longer write the node",
                "test -w as the user: refused",
            )
        else:
            ledger.fail_row(
                "the revoked user can no longer write the node",
                "test -w as the user still exits 0",
            )
        # The tap again, for the read-back step that follows (the
        # battery's own invariant: this lane hands the next step a
        # live tap, the way the retired heal lane did): one command
        # re-arms both.
        rc, out = _run(binary, ["attach"], sudo_user=handover_user)
        if rc == 0 and "holds rw on /dev/uinput" in out:
            ledger.pass_row(
                "attach re-arms the tap and the grant together",
                "tap attached + the grant verified",
            )
        else:
            ledger.fail_row(
                "attach re-arms the tap and the grant together",
                f"rc={rc}: {out[:240]}",
            )

    with Step(ledger, "unprivileged read-back — the handover's whole point"):
        rc, out = _run_as_user(binary, ["status"], handover_user)
        if rc == 0 and "tap: attached" in out and "gate: off" in out:
            ledger.pass_row(
                "the handover user reads the full status",
                f"'{handover_user}' reads the pin plane and the control map",
            )
        else:
            ledger.fail_row(
                "the handover user reads the full status",
                f"rc={rc}: {out[:200]}",
            )

        probe = subprocess.run(
            ["sudo", "-u", handover_user, "test", "-r", f"{PIN_DIR}/control"],
            capture_output=True,
            text=True,
            timeout=15,
        )
        if probe.returncode == 0:
            ledger.pass_row(
                "the handover user can open the control map",
                f"{handover_user} reads {PIN_DIR}/control",
            )
        else:
            ledger.fail_row(
                "the handover user can open the control map",
                f"{handover_user} cannot read {PIN_DIR}/control",
            )

    with Step(ledger, "detach — nothing of zenictra remains"):
        rc, out = _run(binary, ["detach"])
        if rc == 0 and "pin(s) removed" in out:
            ledger.pass_row("detach unpins everything", out.splitlines()[0][:70])
        else:
            ledger.fail_row("detach unpins everything", f"rc={rc}: {out[:200]}")

        residue = _pins_present()
        if not residue:
            ledger.pass_row("the kernel holds no zenictra residue", f"{PIN_DIR} absent")
        else:
            ledger.fail_row(
                "the kernel holds no zenictra residue",
                f"residue={residue}",
            )

        rc, out = _run(binary, ["detach"])
        if rc == 0 and "nothing to detach" in out:
            ledger.pass_row("second detach is idempotent honest", out.splitlines()[0][:70])
        else:
            ledger.fail_row(
                "second detach is idempotent honest",
                f"rc={rc}: {out[:200]}",
            )

        cycles_ok = True
        for index in range(5):
            rc_a, out_a = _run(binary, ["attach"], sudo_user=handover_user)
            rc_d, out_d = _run(binary, ["detach"])
            if rc_a != 0 or rc_d != 0:
                cycles_ok = False
                ledger.fail_row(
                    "rapid attach/detach cycles stay clean",
                    f"cycle {index}: attach rc={rc_a} ({out_a[:60]}), detach rc={rc_d}",
                )
                break
            time.sleep(0.2)
        if cycles_ok:
            ledger.pass_row("rapid attach/detach cycles stay clean", "5 cycles, all clean")


def safe_workdir(prefix: str, for_user: str | None = None) -> str:
    """A battery workdir OUTSIDE the danger lanes (night-masterzen-2,
    the oQs-ZADC OPSEC law): the product refuses a config root under
    /tmp and its kin, so the battery's own XDG_CONFIG_HOME must obey
    the same law -- planted under the EFFECTIVE user's home (the
    handover user's when named, the process's HOME otherwise, root's
    /root as the last resort -- never a shared scratch lane).
    The caller owns the cleanup exactly as it owned mkdtemp's."""
    import pwd
    try:
        home = (
            pwd.getpwnam(for_user).pw_dir
            if for_user
            else (os.environ.get("HOME") or "/root")
        )
    except KeyError:
        home = os.environ.get("HOME") or "/root"
    base = os.path.join(home, ".zt-battery")
    os.makedirs(base, exist_ok=True)
    return tempfile.mkdtemp(prefix=prefix, dir=base)


def plant_settings(config_dir: str, bubble_config: str, style: str = "circle",
                   opacity: str = "0.9") -> None:
    """Plant the battery's own settings: the caller's bubble half
    (its [[bubbles]] rows; the [global] look mirror is retired -
    night-cybermaster-6, the LTS close) sealed
    together with the battery's pinned [zxq] block under the CURRENT
    seal (night-depth-cleanup, the legacy fixture retired): the file
    is the unified zenictra.toml, and the seal is `hash-sha256` —
    SHA-256 over every byte above the seal line, the exact lane the
    product verifies on every read. No legacy fixture, no migration:
    the first load IS the unified lane. The fixtures' pixel rows
    were calibrated on one silhouette apiece, so every battery
    pins its style explicitly the way it pins bubble coordinates —
    the product's default shape (the oQs since night-cybercryo-1,
    the hexagon before) stays the product's law, proven by the unit
    pins; a fixture chooses the shape its own pixels were calibrated
    against. The opacity rides the same law (night-cybermaster-6):
    the default keeps the proof fleet's calibrated 0.9, and the
    supermassive rows that ride the product's own defaults plant
    1.0 — the oQs silhouette at full alpha, the exact state the
    retired migration lane once wrote for them."""
    import hashlib
    planted = os.path.join(config_dir, "zenictra")
    os.makedirs(planted, exist_ok=True)
    bubble_half = bubble_config.rstrip("\n") + "\n"
    zxq = (
        "\n"
        "[zxq]\n"
        f'style = "{style}"\n'
        "size_px = 48\n"
        f"opacity = {opacity}\n"
        'engine = "adaptive"\n'
        'color = "#a855f7"\n'
    )
    body = bubble_half + zxq
    digest = hashlib.sha256(body.encode()).hexdigest()
    text = body + f'hash-sha256 = "{digest}"\n'
    path = os.path.join(planted, "zenictra.toml")
    with open(path, "w", encoding="utf-8") as fh:
        fh.write(text)
    os.chmod(path, 0o600)
