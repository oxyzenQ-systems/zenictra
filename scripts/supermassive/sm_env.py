# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""Environment probes for the supermassive battery (night-independent-3).

Pure /proc and /sys reads plus a couple of guarded shell outs — the
facts every stage needs before it can honestly run or honestly skip.
Nothing here mutates state; the batteries do that. The floor this
module carries is the 6.6 LTS law (the night-independent-3 product
law): a runner or guest below it is a refusal witness, not a battery
seat.
"""

from __future__ import annotations

import os
import re
import shutil
import subprocess
import sys

sys.dont_write_bytecode = True


def run(cmd: list[str], timeout: int = 60) -> tuple[int, str]:
    """A guarded shell out: (rc, combined output). Never raises."""
    try:
        proc = subprocess.run(
            cmd,
            capture_output=True,
            text=True,
            timeout=timeout,
        )
        return proc.returncode, (proc.stdout + proc.stderr).strip()
    except (OSError, subprocess.TimeoutExpired) as exc:
        return 127, f"{type(exc).__name__}: {exc}"


def parse_kernel_release(release: str) -> tuple[int, int] | None:
    """The loader's own parse shape: (major, minor) or None."""
    match = re.match(r"^(\d+)\.(\d+)", release)
    if not match:
        return None
    return int(match.group(1)), int(match.group(2))


def kernel_floor_ok(release: str, floor: tuple[int, int] = (6, 6)) -> bool:
    """The estate's floor law: (major, minor) meets 6.6 LTS."""
    parsed = parse_kernel_release(release)
    if parsed is None:
        return False
    major, minor = parsed
    return major > floor[0] or (major == floor[0] and minor >= floor[1])


def is_root() -> bool:
    return os.geteuid() == 0


def bpffs_mounted() -> bool:
    try:
        with open("/proc/mounts", encoding="utf-8") as fh:
            for line in fh:
                parts = line.split()
                if len(parts) >= 3 and parts[1] == "/sys/fs/bpf" and parts[2] == "bpf":
                    return True
    except OSError:
        return False
    return False


def btf_present() -> bool:
    return os.path.exists("/sys/kernel/btf/vmlinux")


def lockdown_blocks_bpf() -> bool:
    """The confidentiality mode withdraws BPF entirely."""
    try:
        with open("/sys/kernel/security/lockdown", encoding="utf-8") as fh:
            content = fh.read()
    except OSError:
        return False
    return "[confidentiality]" in content


def uinput_present() -> bool:
    """The injector's device node: the crate's injection surface."""
    return os.path.exists("/dev/uinput")


def compositor_surface() -> bool:
    """sway and grim, the proof battery's own seat fixtures."""
    return bool(which("sway")) and bool(which("grim"))


def user_in_group(user: str, group: str) -> bool:
    rc, out = run(["id", "-nG", user])
    if rc != 0:
        return False
    return group in out.split()


def can_read(path: str, user: str) -> bool:
    """Can `user` read `path`? (sudo -u test, the honest polarity)."""
    rc, _ = run(["sudo", "-u", user, "test", "-r", path], timeout=15)
    return rc == 0


def which(binary: str) -> str | None:
    return shutil.which(binary)
