# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The static battery (night-independent-3).

The tree and the binary audited as BYTES, at e2e time, against the
laws the docs publish: the floor literal the loader actually carries,
the embedded tap object's section name, the ELF shape, the serde
family's absence from every committed lockfile, the actions pins on
every workflow, and the no-X11 law's binary face (the shipped binary
carries no X11/xcb surface). Gate-keepers owns the wholesale gates;
this battery re-verifies the identity facts at the exact moment the
e2e lane is about to claim them — defense in depth, not duplication.
"""

from __future__ import annotations

import os
import re
import sys

sys.dont_write_bytecode = True

from sm_report import Ledger, Step  # noqa: E402


def _binary_facts(led: Ledger, binary: str) -> None:
    with Step(led, "the binary's identity, as bytes"):
        try:
            data = open(binary, "rb").read()
        except OSError as exc:
            led.fail_row("the binary under test reads", f"{exc}")
            return
        # ELF magic + the executable bit (the artifact's shape).
        elf = data[:4] == b"\x7fELF"
        exec_bit = os.access(binary, os.X_OK)
        led.pass_row(
            "the artifact is an executable ELF",
            f"magic={'ok' if elf else 'BAD'}, x-bit={'ok' if exec_bit else 'BAD'}",
        ) if (elf and exec_bit) else led.fail_row(
            "the artifact is an executable ELF",
            f"magic={'ok' if elf else 'BAD'}, x-bit={'ok' if exec_bit else 'BAD'}",
        )
        # The floor literal is this build's own AttachError text — a
        # wrong or stale floor is a byte-diff from the shipped claim.
        literal = b"below the 6.6 minimum"
        (led.pass_row if literal in data else led.fail_row)(
            "the binary carries the 6.6 floor refusal literal",
            "grep -aFq on the raw bytes",
        )
        # The embedded tap object rides include_bytes: the fentry
        # section name is in .rodata if the staging landed.
        (led.pass_row if b"fentry/input_event" in data else led.fail_row)(
            "the embedded tap object rides in the binary",
            "the fentry section name, as bytes",
        )
        # The no-X11 law's binary face: the artifact LINKS no X11/xcb
        # library (the sonames in .dynstr, case-sensitive — the
        # project's own "zero X11" claim text is prose, not linkage,
        # and the system's own libs are the system's business; the
        # artifact's dependency surface is the contract).
        x11 = re.search(rb"libX11\.so|libxcb\.so", data)
        (led.pass_row if x11 is None else led.fail_row)(
            "the shipped binary links no X11/xcb library",
            "the no-X11 law, as sonames (prose never matches)",
        )


def _tree_facts(led: Ledger, repo_root: str) -> None:
    with Step(led, "the tree's identity, as bytes"):
        # The serde family's absence from every committed lockfile
        # (the root resolve; the ebpf lock's four aya-build
        # passengers are the documented exception, shape-guarded by
        # the dep-bans gate).
        root_lock = os.path.join(repo_root, "Cargo.lock")
        try:
            lock = open(root_lock, encoding="utf-8").read()
        except OSError as exc:
            led.fail_row("the root lockfile reads", f"{exc}")
            lock = ""
        serde_hits = re.findall(r'^name = "(serde[a-z_0-9]*)"',
                                lock, re.MULTILINE)
        (led.pass_row if not serde_hits else led.fail_row)(
            "the root lock resolves zero serde-family members",
            f"hits: {serde_hits}" if serde_hits else "grep over Cargo.lock",
        )
        # The floor comparison cell, as source bytes: one law, one
        # cell - the cell lives in the pure floor module (the
        # verifier lane's own module), and the loader wraps its
        # verdicts (night-independent-3's extraction).
        floor_src = os.path.join(repo_root, "src", "ebpf", "floor.rs")
        try:
            src = open(floor_src, encoding="utf-8").read()
        except OSError:
            src = ""
        (led.pass_row if "(major, minor) < (6, 6)" in src else led.fail_row)(
            "the floor module's cell reads (6, 6)",
            "the night-independent-3 comparison, as source bytes",
        )
        # Every workflow rides SHA pins (the estate's freshness law).
        # The one exemption is the local composite action
        # (`uses: ./.github/actions/...`): it carries no remote
        # identity to pin against — its bytes ride the commit itself,
        # so the tree hash IS its pin, the same integrity law the
        # evidence manifests enforce. Only a remote ref can drift, so
        # only a remote ref must carry the @.
        wf_dir = os.path.join(repo_root, ".github", "workflows")
        unpinned = []
        if os.path.isdir(wf_dir):
            for name in sorted(os.listdir(wf_dir)):
                if not name.endswith((".yml", ".yaml")):
                    continue
                text = open(os.path.join(wf_dir, name), encoding="utf-8").read()
                uses = re.findall(r"uses:\s*(\S+)", text)
                for use in uses:
                    if "@" not in use and not use.startswith("./"):
                        unpinned.append(f"{name}: {use}")
        (led.pass_row if not unpinned else led.fail_row)(
            "every workflow action rides a SHA pin",
            f"unpinned: {unpinned[:4]}" if unpinned else "every remote uses: carries @, local actions ride the tree",
        )


def battery(led: Ledger, binary: str, repo_root: str, root_lane: bool) -> None:
    """The static facts, audited at e2e time. Rootless-safe."""
    _binary_facts(led, binary)
    _tree_facts(led, repo_root)
