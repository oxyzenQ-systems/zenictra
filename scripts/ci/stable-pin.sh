#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zenictra is a Linux eBPF tool; no other OS is supported.
#
# The root crate's stable pin, printed from the file that owns it
# (night-cybermaster-3).
#
# rust-toolchain.toml is the one home of the stable pin and
# Cargo.toml's rust-version is its MSRV twin (the pairing law,
# gate-keepers section 4 and the commit gate). Before this script
# fourteen workflow steps carried the version as a literal, so a
# bump was a sixteen-file sweep and a lane left behind installed
# the previous toolchain - a musl target added to the wrong
# toolchain is a red release build. Every lane now reads the pin
# through this one line:
#
#   STABLE="$(bash scripts/ci/stable-pin.sh)"
#   rustup toolchain install "${STABLE}" --profile minimal --component rustfmt --component clippy
#   rustup target add x86_64-unknown-linux-musl --toolchain "${STABLE}"
#
# and a bump is the two-file change the pairing law always named.
# The read is the same expression gate-keepers section 1 uses; a
# file that names no channel is a red, never a silent default.
#
# Usage:
#   bash scripts/ci/stable-pin.sh          # prints the channel, e.g. 1.101.0
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"

PIN="$(sed -n 's/^[[:space:]]*channel[[:space:]]*=[[:space:]]*"\([^"]*\)".*/\1/p' "${REPO_ROOT}/rust-toolchain.toml" | head -n 1)"

if [ -z "${PIN}" ]; then
    echo "stable-pin: rust-toolchain.toml names no channel" >&2
    exit 1
fi

printf '%s\n' "${PIN}"
