#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

import json
import subprocess
import sys
import tarfile
import tomllib
from pathlib import Path

object_format = subprocess.check_output(
    ["git", "rev-parse", "--show-object-format"], text=True
).strip()
if object_format != "sha1":
    raise SystemExit(
        f"Cargo VCS discovery requires a SHA-1 checkout for this publish lane; found {object_format}"
    )
if "--check-repo" in sys.argv:
    print("Publish checkout uses SHA-1 Git objects")
    raise SystemExit(0)

manifest = tomllib.loads(Path("Cargo.toml").read_text())["package"]
name, version = manifest["name"], manifest["version"]
head = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
archive = Path("target/package") / f"{name}-{version}.crate"
with tarfile.open(archive, "r:gz") as package:
    try:
        member = package.extractfile(f"{name}-{version}/.cargo_vcs_info.json")
    except KeyError:
        raise SystemExit("Missing packaged VCS metadata") from None
    if member is None:
        raise SystemExit("Missing packaged VCS metadata")
    vcs = json.load(member).get("git", {})
if vcs.get("sha1") != head or vcs.get("dirty", False):
    raise SystemExit("Packaged VCS metadata must match the clean checkout HEAD")
print(f"Package VCS metadata matches {head}")
