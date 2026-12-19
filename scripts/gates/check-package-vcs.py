#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
#
# The packaged-provenance gate, rewritten by night-cyberblade-1 (the
# night-focus-1 shape demanded a SHA-1 checkout, which this repository
# can never offer — its git object format is sha256 — so the old gate
# would have refused every future publish).
#
# The physics this gate now encodes: cargo's VCS discovery rides
# libgit2, which cannot open sha256 repositories, so `cargo
# package`/`cargo publish` from this tree never embeds
# `.cargo_vcs_info.json` — the native lane a SHA-1 checkout gets, and
# the reason the published v1.0.0 tarball rode crates.io with no
# commit id at all (a `cargo install` build answered GIT_HASH
# "unknown"). The authored lane closes the gap: the publish lane
# writes the exact release commit id into `assets/release-commit.txt`
# (--write below) before packaging; the manifest's include allowlist
# carries the file into the tarball (verified live: cargo's
# git-blind sha256 walk packages an include-listed file even when
# gitignored, and it never applies a dirty refusal); build/vcs.rs's
# fourth chain step reads it on a registry extract.
#
# Modes:
#   --write       author assets/release-commit.txt from HEAD (the
#                 publish lane runs this right after checkout; a
#                 local pre-package run works the same way).
#   --check-repo  the checkout can carry provenance: report the object
#                 format and the lane that applies — native on a
#                 sha1 checkout, authored on this sha256 one — and
#                 refuse a checkout that can do neither.
#   (default)     verify the real package tarball names the
#                 checkout's HEAD commit: by the native carrier
#                 (.cargo_vcs_info.json), the authored carrier
#                 (assets/release-commit.txt), or both — and when
#                 both ride, they must agree.

import json
import subprocess
import sys
import tarfile
import tomllib
from pathlib import Path

AUTHORED_CARRIER = "assets/release-commit.txt"
NATIVE_CARRIER = ".cargo_vcs_info.json"


def head_id() -> str:
    return subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()


def object_format() -> str:
    return subprocess.check_output(
        ["git", "rev-parse", "--show-object-format"], text=True
    ).strip()


if "--write" in sys.argv:
    fmt = object_format()
    ident = head_id()
    Path(AUTHORED_CARRIER).write_text(ident + "\n")
    print(f"authored {AUTHORED_CARRIER} = {ident} (object format {fmt})")
    raise SystemExit(0)

if "--check-repo" in sys.argv:
    fmt = object_format()
    if fmt == "sha1":
        # The native lane: cargo embeds the vcs document itself, and
        # the authored carrier is redundant but must still agree
        # (the default mode below enforces that on the tarball).
        print(f"Publish checkout uses SHA-1 objects — cargo embeds {NATIVE_CARRIER} natively")
    elif fmt == "sha256":
        authored = (
            Path(AUTHORED_CARRIER).read_text().strip()
            if Path(AUTHORED_CARRIER).is_file()
            else ""
        )
        if not authored:
            raise SystemExit(
                f"sha256 checkout: the authored carrier {AUTHORED_CARRIER} is missing — "
                "run `python3 scripts/gates/check-package-vcs.py --write` first"
            )
        if authored != head_id():
            raise SystemExit(
                f"authored {AUTHORED_CARRIER} ({authored}) does not match HEAD — re-run --write"
            )
        print("Publish checkout uses SHA-256 objects — the authored lane carries the commit id")
    else:
        raise SystemExit(f"unknown object format {fmt} — no provenance lane applies")
    raise SystemExit(0)

manifest = tomllib.loads(Path("Cargo.toml").read_text())["package"]
name, version = manifest["name"], manifest["version"]
head = head_id()
archive = Path("target/package") / f"{name}-{version}.crate"
with tarfile.open(archive, "r:gz") as package:
    found: dict = {}

    try:
        member = package.extractfile(f"{name}-{version}/{NATIVE_CARRIER}")
    except KeyError:
        member = None
    if member is not None:
        vcs = json.load(member).get("git", {})
        if vcs.get("dirty", False):
            raise SystemExit("Packaged VCS metadata names a dirty publish")
        if vcs.get("sha1"):
            found[NATIVE_CARRIER] = vcs["sha1"]

    try:
        member = package.extractfile(f"{name}-{version}/{AUTHORED_CARRIER}")
    except KeyError:
        member = None
    if member is not None:
        authored = member.read().decode().strip()
        if authored:
            found[AUTHORED_CARRIER] = authored

if not found:
    raise SystemExit(
        "Missing packaged VCS metadata: neither the native nor the authored "
        "carrier rides the tarball — on this sha256-format repository, author "
        "it first: python3 scripts/gates/check-package-vcs.py --write"
    )
mismatched = {carrier: value for carrier, value in found.items() if value != head}
if mismatched:
    raise SystemExit(
        f"Packaged VCS metadata must name the checkout HEAD {head}: {mismatched}"
    )
carriers = " and ".join(sorted(found))
print(f"Package VCS metadata matches {head} (carrier: {carriers})")
