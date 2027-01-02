#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only - zenictra is a Linux eBPF tool; no other OS is supported.
"""inspect-owner-mark.py - read the embedded owner mark off a binary.

The owner mark (src/info/mark.rs, night-critical-estate-2) is ONE
structured record in the allocated ELF section `.oxyzenQ.owner`. This
is the independent reader: it knows nothing about the crate, decodes
the documented layout with the standard library alone, recomputes the
trailing SHA-256 with hashlib, and prints every field. The release
lane runs it against the FINAL stripped artifact, so the bytes that
ship are proven to carry the identity they claim - not merely a
source constant or an intermediate object.

Two ways to feed it a record:

  - a dumped section:  objcopy --dump-section .oxyzenQ.owner=mark.bin zenictra
                       inspect-owner-mark.py mark.bin
  - the executable itself (the tool shells out to objcopy on Linux):
                       inspect-owner-mark.py --exe zenictra

Layout (little-endian): u32 magic 'oQsM' | u8 version | u8 flags |
u16 reserved | u32 body_len | u32 digest_algo (=1, SHA-256) | body |
sha256 over everything before it. The body is ten fields in fixed
order, each a u16 length prefix then UTF-8 bytes: project, version,
author, publisher, repository, license, copyright, build, commit,
target.

Exit codes: 0 the record decodes and its digest agrees; 1 the record
is malformed, the digest disagrees, or a --expect field differs;
2 usage error.
"""

from __future__ import annotations

import argparse
import hashlib
import struct
import subprocess
import sys
import tempfile
from pathlib import Path

SECTION = ".oxyzenQ.owner"
MAGIC = 0x4D73516F  # the bytes o Q s M in memory
VERSION = 1
DIGEST_SHA256 = 1
HEADER_LEN = 16
DIGEST_LEN = 32
FIELDS = (
    "project",
    "version",
    "author",
    "publisher",
    "repository",
    "license",
    "copyright",
    "build",
    "commit",
    "target",
)


def decode(data: bytes) -> tuple[list[str], bool]:
    """Decode a record: (the ten field values, digest agreement).

    Raises ValueError on any structural fault, naming the fault.
    """
    if len(data) < HEADER_LEN + DIGEST_LEN:
        raise ValueError(f"record is {len(data)} bytes, shorter than header plus digest")
    (magic,) = struct.unpack_from("<I", data, 0)
    if magic != MAGIC:
        raise ValueError(f"magic is {magic:#010x}, not {MAGIC:#010x} (oQsM)")
    version, flags = struct.unpack_from("<BB", data, 4)
    if version != VERSION or flags != 0:
        raise ValueError(f"version {version} flags {flags}, not {VERSION} and 0")
    (reserved,) = struct.unpack_from("<H", data, 6)
    if reserved != 0:
        raise ValueError(f"reserved bytes are {reserved}, not 0")
    body_len, algo = struct.unpack_from("<II", data, 8)
    if algo != DIGEST_SHA256:
        raise ValueError(f"digest algorithm id is {algo}, not {DIGEST_SHA256} (SHA-256)")
    if len(data) != HEADER_LEN + body_len + DIGEST_LEN:
        raise ValueError(f"body_len {body_len} disagrees with the record size {len(data)}")
    body = data[HEADER_LEN : HEADER_LEN + body_len]
    values: list[str] = []
    at = 0
    for name in FIELDS:
        if at + 2 > len(body):
            raise ValueError(f"field {name}: length prefix runs past the body")
        (size,) = struct.unpack_from("<H", body, at)
        at += 2
        if at + size > len(body):
            raise ValueError(f"field {name}: value runs past the body")
        try:
            values.append(body[at : at + size].decode("utf-8"))
        except UnicodeDecodeError as exc:
            raise ValueError(f"field {name}: not UTF-8 ({exc})") from exc
        at += size
    if at != len(body):
        raise ValueError(f"{len(body) - at} trailing bytes after the last field")
    covered = data[: HEADER_LEN + body_len]
    stored = data[HEADER_LEN + body_len :]
    return values, hashlib.sha256(covered).digest() == stored


def dump_section(exe: Path) -> bytes:
    """Extract the section from an ELF executable with objcopy."""
    with tempfile.TemporaryDirectory() as tmp:
        out = Path(tmp) / "mark.bin"
        proc = subprocess.run(
            [
                "objcopy",
                "--dump-section",
                f"{SECTION}={out}",
                str(exe),
                str(Path(tmp) / "null.elf"),
            ],
            capture_output=True,
            text=True,
            check=False,
        )
        if proc.returncode != 0 or not out.exists():
            raise ValueError(
                f"objcopy could not dump {SECTION} from {exe}: {proc.stderr.strip() or 'no output'}"
            )
        return out.read_bytes()


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    src = parser.add_mutually_exclusive_group(required=True)
    src.add_argument("record", nargs="?", type=Path, help="a dumped .oxyzenQ.owner section")
    src.add_argument("--exe", type=Path, help="an ELF executable to dump the section from")
    parser.add_argument(
        "--expect",
        action="append",
        default=[],
        metavar="FIELD=VALUE",
        help="a field the record must carry exactly (repeatable)",
    )
    args = parser.parse_args(argv)
    try:
        data = dump_section(args.exe) if args.exe else args.record.read_bytes()
        values, digest_ok = decode(data)
    except (ValueError, OSError) as exc:
        print(f"FAIL: {exc}", file=sys.stderr)
        return 1
    fields = dict(zip(FIELDS, values, strict=True))
    for name, value in fields.items():
        print(f"{name:<11} {value}")
    print(f"digest      {'OK' if digest_ok else 'MISMATCH - a field was edited after the build'}")
    for expectation in args.expect:
        name, sep, wanted = expectation.partition("=")
        if not sep or name not in fields:
            print(
                f"FAIL: --expect {expectation!r} is not FIELD=VALUE with a known field",
                file=sys.stderr,
            )
            return 2
        if fields[name] != wanted:
            print(f"FAIL: {name} is {fields[name]!r}, expected {wanted!r}", file=sys.stderr)
            return 1
    if not digest_ok:
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
