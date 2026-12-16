#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zenictra is a Linux input-tap tool; no other OS is supported.
#
# resource-contract.sh — the session driver (night-independent-3).
# Two lanes, one gate:
#
#   selftest  — the pure-parser tier, rootless, runs anywhere: the
#               instrument proves itself before the instrument proves
#               the player.
#   session   — the full measurement (root): the release binary
#               against the live kernel and the headless sway seat,
#               the RRC sentinels on stdout, the JSON report at the
#               path the --report flag names.
#
# Usage:
#   scripts/resource-contract/resource-contract.sh selftest
#   sudo scripts/resource-contract/resource-contract.sh session \
#        --binary target/release/zenictra --user "$(id -un)"

set -euo pipefail

# The root-owned __pycache__ wall, shell layer: any interpreter this
# script spawns inherits dont-write-bytecode, so no repo-local
# bytecode lands beside the scripts at any privilege level.
export PYTHONDONTWRITEBYTECODE=1

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

LANE="${1:-}"
shift || true

case "$LANE" in
    selftest)
        exec python3 "$HERE/resource_contract_selftest.py"
        ;;
    session)
        exec python3 "$HERE/resource_contract.py" "$@"
        ;;
    *)
        echo "usage: resource-contract.sh selftest | session [engine flags]"
        echo "  selftest  - the rootless parser tier (runs anywhere)"
        echo "  session   - the full root measurement (see resource_contract.py -h)"
        exit 2
        ;;
esac
