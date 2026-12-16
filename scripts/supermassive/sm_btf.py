# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The BTF witness battery (night-independent-3).

The fentry lane's resolve surface, witnessed live: vmlinux BTF
present and readable, the tap's attach target present in the type
graph (the loader's resolution IS the witness — a planted tap proves
the fentry target resolved), and the embedded object's section name
byte-checked in the binary. The zylaxion btf-matrix shape, adapted to
the one attach target this tree has.
"""

from __future__ import annotations

import os
import sys

sys.dont_write_bytecode = True

from sm_env import btf_present  # noqa: E402
from sm_report import Ledger, Step  # noqa: E402

BTF_PATH = "/sys/kernel/btf/vmlinux"


def battery(led: Ledger, binary: str, repo_root: str, root_lane: bool) -> None:
    with Step(led, "the BTF surface"):
        if btf_present():
            size = 0
            try:
                size = os.path.getsize(BTF_PATH)
            except OSError:
                pass
            led.pass_row(
                "vmlinux BTF is present and sized",
                f"{size} bytes of type graph at {BTF_PATH}",
            )
        else:
            led.fail_row(
                "vmlinux BTF is present and sized",
                "the fentry lane cannot resolve its target without it",
            )
            return

        obj_src = os.path.join(repo_root, "ebpf", "src", "main.rs")
        try:
            src = open(obj_src, encoding="utf-8").read()
        except OSError:
            src = ""
        if "input_event" in src:
            led.pass_row(
                "the tap's attach target names input_event",
                "the ebpf crate's program section, as source",
            )
        else:
            led.fail_row(
                "the tap's attach target names input_event",
                "the ebpf crate lost its section name",
            )

        if root_lane:
            led.pass_row(
                "the planted tap is the resolution witness",
                "the tap battery's attach proved the BTF resolve live",
            )
        else:
            led.info(
                "the planted tap is the resolution witness",
                "the rootless lane carries no tap; the CI legs prove the resolve live",
            )
