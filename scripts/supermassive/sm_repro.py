# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The repro pointer battery (night-independent-3).

The reproducible chain's instruments, present and executable, with
the theorem owned by its own lane: the committed recipe, the two-host
CI chain, the lockfile discipline. This battery does not rebuild (the
reproducible lane owns the cmp); it proves the chain's surfaces exist
and refuses nothing silently — the pointer, not a duplicated theorem.
"""

from __future__ import annotations

import os
import sys

sys.dont_write_bytecode = True

from sm_report import Ledger, Step  # noqa: E402


def battery(led: Ledger, repo_root: str) -> None:
    with Step(led, "the reproducible chain's surfaces"):
        surfaces = [
            ("the committed recipe",
             os.path.join("scripts", "release", "repro-build.sh")),
            ("the two-host CI chain",
             os.path.join(".github", "workflows", "reproducible.yml")),
            ("the verification record",
             os.path.join("docs", "VERIFY_RELEASE.md")),
        ]
        for name, rel in surfaces:
            path = os.path.join(repo_root, rel)
            if os.path.exists(path):
                led.pass_row(f"{name} exists", rel)
            else:
                led.fail_row(f"{name} exists", f"{rel} is missing")

        recipe = os.path.join(repo_root, "scripts", "release", "repro-build.sh")
        if os.access(recipe, os.X_OK):
            led.pass_row("the recipe is executable", "chmod 755 holds")
        else:
            led.fail_row("the recipe is executable",
                         f"{recipe} lost its executable bit")

        lock = os.path.join(repo_root, "Cargo.lock")
        if os.path.exists(lock):
            led.pass_row(
                "the lockfile discipline holds",
                "Cargo.lock is committed (the --locked lane has its input)",
            )
        else:
            led.fail_row(
                "the lockfile discipline holds",
                "Cargo.lock missing - --locked has no input",
            )
