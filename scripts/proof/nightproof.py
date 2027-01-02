# SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The nightproof entry — zenictra's proof battery (night-independent-1).

The owner asked for proof, not claims: before the binary ever meets
the owner's desktop, CI runs it against a REAL kernel (the runner's
own, above the 6.1 floor), a REAL eBPF tap (fentry on input_event,
planted by the same `attach` the owner runs), a REAL injected
keyboard (uinput), and a REAL Wayland compositor (headless sway, the
layer-shell seat). The M2 lane adds the click battery: key ->
tap -> player -> virtual devices — the multitouch touchscreen every
bubble presses with (oQs-ZADC) and the pointer (the replay and
arrow-key lane), read back from both devices' evdev nodes. Every row
lands on the ledger; PROOF-VERDICT is the rollup the CI lane relays.

Run lane (root, the same shape CI runs):

    sudo python3 scripts/proof/nightproof.py \\
        --binary target/release/zenictra --user runner

Strict by default: the CI lane accepts no skips. Local manual runs
may pass --no-strict to let environmental skips ride.
"""

from __future__ import annotations

import argparse
import os
import shutil
import sys
import time

sys.dont_write_bytecode = True

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from pr_click import battery as click_battery  # noqa: E402
from pr_edit import battery as edit_battery  # noqa: E402
from pr_pristine import battery as pristine_battery  # noqa: E402
from pr_report import Ledger, Step  # noqa: E402
from pr_tap import _run  # noqa: E402
from pr_tap import battery as tap_battery  # noqa: E402
from pr_window import battery as window_battery  # noqa: E402


def _kernel_floor_ok(release: str) -> bool:
    try:
        major, minor = (int(part) for part in release.split(".")[:2])
    except ValueError:
        return False
    return (major, minor) >= (6, 1)


def main() -> int:
    parser = argparse.ArgumentParser(
        prog="nightproof",
        description="zenictra proof battery: tap lifecycle, floating window, latency.",
    )
    parser.add_argument(
        "--binary",
        default="target/release/zenictra",
        help="path to the built zenictra binary",
    )
    parser.add_argument(
        "--user",
        default=os.environ.get("SUDO_USER", "runner"),
        help="the desktop user the pins hand over to (the runner default)",
    )
    parser.add_argument(
        "--no-strict",
        action="store_true",
        help="accept environmental skips (the CI lane never does)",
    )
    args = parser.parse_args()

    binary = os.path.abspath(args.binary)
    if not os.access(binary, os.X_OK):
        print(f"nightproof: {binary} is not executable — build it first", file=sys.stderr)
        return 2
    if os.geteuid() != 0:
        print(
            "nightproof: the battery runs on the root lane (attach, uinput);"
            " run it through sudo",
            file=sys.stderr,
        )
        return 2

    ledger = Ledger("zenictra proof battery")
    ledger.strict_skips = not args.no_strict

    started = time.monotonic()
    print(f"── environment: binary {binary}, handover user {args.user}", flush=True)

    with Step(ledger, "the environment facts (provenance, not verdicts)"):
        release = open("/proc/sys/kernel/osrelease").read().strip()
        ledger.info("kernel release", release)
        if _kernel_floor_ok(release):
            ledger.info("the floor law", "6.1 floor satisfied by this host")
        else:
            ledger.fail_row(
                "the kernel sits above the 6.1 floor",
                f"{release} is below the floor — the tap refuses this host by design",
            )
            return ledger.finish()
        ledger.info(
            "vmlinux BTF present",
            "yes" if os.path.exists("/sys/kernel/btf/vmlinux") else "no",
        )
        ledger.info(
            "/dev/uinput present",
            "yes" if os.path.exists("/dev/uinput") else "no",
        )
        # The proof seat's stage: sway (headless) and grim (the pixel
        # rows' screenshot tool) — environment facts, so the seat
        # batteries' named refusals are never a surprise.
        ledger.info(
            "sway present (the proof seat)",
            "yes" if shutil.which("sway") else "no (the seat batteries refuse: pacman -S sway)",
        )
        ledger.info(
            "grim present (the pixel rows)",
            "yes" if shutil.which("grim") else "no (the pixel rows refuse: pacman -S grim)",
        )

    sway_conf = os.path.join(os.path.dirname(os.path.abspath(__file__)), "sway.conf")
    # The battery family's own contract: it starts from a CLEAR plane
    # (a left-over tap from an interrupted run would turn the first
    # row — the fresh plant — into the idempotent answer). The detach
    # is idempotent and root runs it by contract.
    rc, out = _run(binary, ["detach"])
    ledger.info(
        "the plane starts clear",
        "the battery's own detach ran first" if rc == 0 else f"detach rc={rc}: {out[:120]}",
    )
    tap_battery(ledger, binary, args.user)
    window_battery(ledger, binary, args.user, sway_conf)
    click_battery(ledger, binary, args.user, sway_conf)
    edit_battery(ledger, binary, args.user, sway_conf)
    # night-cybermaster-5: the adaptive canvas read back from the
    # sealed file, the seat's own screenshot and a second boot.
    pristine_battery(ledger, binary, args.user, sway_conf)

    ledger.info("wall clock", f"{time.monotonic() - started:.1f} s")
    return ledger.finish()


if __name__ == "__main__":
    sys.exit(main())
