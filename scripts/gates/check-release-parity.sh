#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zenictra is a Linux input-tap tool; no other OS is supported.
#
# THE RELEASE PARITY CHECK (night-infra-1, the zylaxion
# night-improve-12c gate ported)
#
# The release pipeline builds the arch-baseline packages from
# .github/workflows/release.yml's matrix rustflags; the one-command
# installer (scripts/package/install-on-my-machine.sh) and the
# build-from-source law tell owners a local
# `cargo pro-linux-amd64-<platform>` reproduces the release
# artifact's optimization tier. Until now nothing compared the two
# flag sets: the aliases live in .cargo/config.toml, the matrix
# lives in release.yml, and a one-file edit would silently break
# the documented parity (a locally built "release shape" that is
# not the release shape — exactly the drift class a critical-infra
# release pipeline should not carry).
#
# This gate walks the platforms and asserts, per platform, that the
# -C codegen tokens of the alias's rustflags equal the -C tokens of
# the release matrix's rustflags. The -D warnings lint token is
# deliberately OUT of scope: the release build adds it via matrix
# env, the local alias deliberately does not (a local build has no
# business failing on warnings) — the parity contract is about the
# OPTIMIZATION tier, not the lint posture. The same law excludes
# the reproducibility remap prefixes: they ride the release
# recipe's RUSTFLAGS channel, never the alias, and the -C token
# set is the contract.
#
# The second assertion (night-cybermaster-7): the alias must STAMP
# its build label — an env.ZENICTRA_BUILD --config value spelled
# exactly "local-pro-<platform>" — because -V's `Build:` line reads
# that stamp (build.rs forwards it, src/info/build.rs resolves it).
# An alias without the stamp still compiles the right tier but
# REPORTS the plain-build fallback (local-linux-amd64-musl: no tier
# named), and the owner reads a v3 build as a plain one. The stamp
# is checked by its own verdict, per platform, beside the -C one.
#
# The estate-honest adaptation: zenictra's release.yml writes the
# matrix rustflags in the folded `rustflags: >-` style (a scalar
# continuation), not the zylaxion single-line `rustflags: "..."`
# form — the matrix-side extraction reads the folded line that
# follows the marker, the same tokens a bump will actually ship.
#
# The platform list covers the LIVE matrix leg — the single musl
# static-pie leg (the v3-only shipping contract, night-independent-4;
# the static shape, night-supercharger-musl). If a
# leg ever joins the matrix, its
# id joins PLATFORMS and its alias appears here — the gate grows
# with the matrix or it lies.
#
# Usage: bash scripts/gates/check-release-parity.sh
#
# Platform: UNIX-only (uses `awk`, python3 stdlib). Not for Windows cmd.exe.

set -euo pipefail

# The root-owned __pycache__ wall, shell layer (the zylaxion
# night-cafe-1 law): any interpreter this script spawns inherits
# dont-write-bytecode, so no repo-local bytecode lands beside the
# scripts at any privilege level.
export PYTHONDONTWRITEBYTECODE=1

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT"

FAILED=0

# The live release platforms (the matrix ids release.yml owns).
PLATFORMS="linux-amd64-v3-musl"

for platform in $PLATFORMS; do
        # ── Matrix side: the folded rustflags line inside release.yml's
        # matrix entry for this platform. awk grabs the first folded
        # content line after the `rustflags: >-` marker of the entry
        # carrying the platform id (the matrix include list is the only
        # such block in the workflow).
        MATRIX_FLAGS="$(awk -v p="$platform" '
                $0 ~ "- platform: "p { in_entry = 1 }
                in_entry && /rustflags: >-/ {
                        getline
                        print
                        exit
                }
        ' .github/workflows/release.yml)"
        if [ -z "$MATRIX_FLAGS" ]; then
                echo "FAIL: no matrix rustflags found for $platform in .github/workflows/release.yml"
                FAILED=$((FAILED + 1))
                continue
        fi

        # Extract the -C codegen tokens from the matrix flags (drop the
        # -D warnings lint token and the remap prefixes): "a b -C c" ->
        # "-C c", normalized.
        MATRIX_C="$(printf '%s\n' "$MATRIX_FLAGS" | tr ' ' '\n' | awk '/^-C$/ { getline tok; printf "%s,", tok }' | sed 's/,$//')"

        # ── Alias side: .cargo/config.toml's pro-<platform> alias. The
        # alias is a TOML array of cargo args carrying the rustflags via
        # a --config value; python3 + tomllib (the stdlib TOML parser)
        # reassembles the flag string.
        ALIAS_C="$(
                python3 - "$platform" <<'PYEOF'
import sys
import csv
import tomllib

platform = sys.argv[1]
alias_name = f"pro-{platform}"

with open(".cargo/config.toml", "rb") as f:
    cfg = tomllib.load(f)

alias = cfg.get("alias", {}).get(alias_name)
if alias is None:
    print("MISSING-ALIAS")
    sys.exit(0)

# Walk the alias args; the rustflags ride a --config value shaped
# build.rustflags=["-C","tok",...]. Strip the key, unbracket the
# value, split on the QUOTED field boundaries - not on bare commas.
# A codegen token may itself carry commas (e.g. -Wl,-z,now), so a
# naive .split(",") shreds it; csv.reader parses the quoted list
# exactly like TOML array-of-string semantics.
flags = []
i = 0
while i < len(alias):
    arg = alias[i]
    if arg == "--config" and i + 1 < len(alias):
        kv = alias[i + 1]
        if ".rustflags=" in kv or kv.startswith("build.rustflags="):
            raw = kv.split("=", 1)[1].strip()
            flags.extend(next(csv.reader([raw[1:-1]])))
            i += 2
            continue
    i += 1

# "-C","tok" pairs -> "-C tok" tokens.
tokens = []
i = 0
while i < len(flags):
    if flags[i] == "-C" and i + 1 < len(flags):
        tokens.append(flags[i + 1])
        i += 2
    else:
        i += 1
print(",".join(tokens))
PYEOF
        )"
        if [ "$ALIAS_C" = "MISSING-ALIAS" ]; then
                echo "FAIL: .cargo/config.toml has no pro-$platform alias"
                FAILED=$((FAILED + 1))
                continue
        fi

        # ── The label stamp: the env.ZENICTRA_BUILD --config value of
        # the same alias, verbatim (quotes included). Exactly one
        # stamp is the law; none or two is reported as such.
        ALIAS_LABEL="$(
                python3 - "$platform" <<'PYEOF'
import sys
import tomllib

platform = sys.argv[1]
with open(".cargo/config.toml", "rb") as f:
    cfg = tomllib.load(f)
alias = cfg.get("alias", {}).get(f"pro-{platform}")
if alias is None:
    print("MISSING-ALIAS")
    sys.exit(0)
prefix = "env.ZENICTRA_BUILD="
stamps = [a[len(prefix):] for a in alias if a.startswith(prefix)]
if len(stamps) == 1:
    print(stamps[0])
else:
    print("MISSING" if not stamps else f"DUPLICATE:{len(stamps)}")
PYEOF
        )"

        # ── The verdict: the -C tokens, then the label stamp.
        PLATFORM_OK=1
        if [ -z "$MATRIX_C" ]; then
                echo "FAIL: $platform matrix rustflags carry no -C tokens: '$MATRIX_FLAGS'"
                FAILED=$((FAILED + 1))
                PLATFORM_OK=0
        elif [ -z "$ALIAS_C" ]; then
                echo "FAIL: pro-$platform alias carries no -C tokens in its rustflags"
                FAILED=$((FAILED + 1))
                PLATFORM_OK=0
        elif [ "$MATRIX_C" != "$ALIAS_C" ]; then
                echo "FAIL: $platform -C token drift — release matrix: '$MATRIX_C' vs local alias: '$ALIAS_C'"
                echo "      a local pro-$platform build would NOT reproduce the release optimization tier"
                FAILED=$((FAILED + 1))
                PLATFORM_OK=0
        fi
        WANT_LABEL="\"local-pro-${platform}\""
        case "$ALIAS_LABEL" in
        "$WANT_LABEL") ;;
        MISSING)
                echo "FAIL: pro-$platform alias stamps no build label (no env.ZENICTRA_BUILD --config value)"
                echo "      -V would report the plain-build fallback on its Build: line, not local-pro-$platform"
                FAILED=$((FAILED + 1))
                PLATFORM_OK=0
                ;;
        *)
                echo "FAIL: pro-$platform build-label drift — want env.ZENICTRA_BUILD=${WANT_LABEL}, read '$ALIAS_LABEL'"
                echo "      exactly one env.ZENICTRA_BUILD --config value, spelled local-pro-$platform, is the law"
                FAILED=$((FAILED + 1))
                PLATFORM_OK=0
                ;;
        esac
        if [ "$PLATFORM_OK" -eq 1 ]; then
                echo "OK: $platform parity — matrix and pro-$platform alias share -C tokens: '$MATRIX_C'; label stamp local-pro-$platform"
        fi
done

echo ""
if [ "$FAILED" -gt 0 ]; then
        echo "FAIL: $FAILED platform(s) out of parity"
        exit 1
else
        echo "OK: all live release platforms in local-alias/matrix parity"
        exit 0
fi
