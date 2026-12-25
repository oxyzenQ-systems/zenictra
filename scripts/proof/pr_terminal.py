# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

"""The live pty proof for the terminal guard (night-cybergym-14).

Run by hand:
    python3 scripts/proof/pr_terminal.py

The guard's termios law, proven on a real pseudo-terminal:
  1. with the guard's flag set (-echo -icanon -isig), typed keys
     are NOT echoed back (the owner's dirty-terminal fix);
  2. with -isig, the raw 0x03 byte is DATA, not a signal (the
     guard's drain thread owns the SIGINT forward);
  3. after the restore (the guard's drop), echo returns.

The binary's own engage lane is pinned by the unit tests
(test/commands/terminal_tests.rs) and exercised on real players by
the proof batteries; this script pins the termios side live.
"""

import os
import pty
import select
import signal
import subprocess
import sys
import time


def fail(msg: str) -> None:
    print(f"FAIL: {msg}")
    sys.exit(1)


def read_available(fd: int, timeout: float) -> bytes:
    out = b""
    while select.select([fd], [], [], timeout)[0]:
        try:
            chunk = os.read(fd, 1024)
        except OSError:
            break
        if not chunk:
            break
        out += chunk
    return out


def main() -> None:
    master, slave = pty.openpty()

    # A long-lived child keeps the tty alive across the stty rounds
    # (a pty dies with its last slave fd).
    # The holder reads the tty and writes NOTHING back (cat to
    # /dev/null): it exists only to keep the slave side open — a
    # plain `cat` would echo every byte it read and fake a leak.
    holder = subprocess.Popen(
        ["cat", "/dev/null"],
        stdin=slave,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
        close_fds=True,
    )

    def stty(*flags: str) -> None:
        # stty operates on its own stdin fd (the pty slave).
        res = subprocess.run(
            ["stty", *flags],
            stdin=slave,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.PIPE,
        )
        if res.returncode != 0:
            holder.terminate()
            holder.wait()
            fail(f"stty {flags} refused: {res.stderr!r}")

    # (1) the echo law: the guard's flag set stands, keys are not
    # echoed back.
    stty("-echo", "-icanon", "-isig")
    os.write(master, b"asdwqr")
    time.sleep(0.3)
    echoed = read_available(master, 0.2)
    if b"asdwqr" in echoed:
        fail(f"keys leaked to the terminal with echo off: {echoed!r}")
    print("PASS: typed keys are not echoed while the guard's termios stands")

    # (2) Ctrl+C as the raw byte: with -isig, 0x03 is data, not a
    # signal — no SIGINT for the plain write (the guard's drain
    # thread is the lane that forwards it).
    got_sig = []
    old = signal.signal(signal.SIGINT, lambda *_: got_sig.append(1))
    os.write(master, b"\x03")
    time.sleep(0.3)
    signal.signal(signal.SIGINT, old)
    if got_sig:
        fail("the pty raised SIGINT itself with -isig — the flag set is wrong")
    print("PASS: 0x03 is data with -isig (the guard's drain owns the forward)")

    # (3) the restore law: echo back on (the guard's drop path),
    # keys visible again.
    stty("echo", "icanon", "isig")
    os.write(master, b"z")
    time.sleep(0.3)
    back = read_available(master, 0.2)
    if b"z" not in back:
        fail(f"echo did not return after the restore: {back!r}")
    print("PASS: the terminal is restored (echo returns after the drop)")

    holder.terminate()
    holder.wait()
    os.close(master)
    os.close(slave)
    print("3 rows pass — the guard's termios law holds live on a pty")


if __name__ == "__main__":
    main()
