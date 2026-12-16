#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zenictra is a Linux input-tap tool; no other OS is supported.
#
# supermassive-test.sh — the shell surface of the engine: one
# implementation, two doors (the CI lane and a local root lane run
# the same command, the miri lane's law).

set -euo pipefail

# The root-owned __pycache__ wall, shell layer: any interpreter this
# script spawns inherits dont-write-bytecode, so no repo-local
# bytecode lands beside the scripts at any privilege level.
export PYTHONDONTWRITEBYTECODE=1

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

exec python3 "$HERE/supermassive-test.py" "$@"
