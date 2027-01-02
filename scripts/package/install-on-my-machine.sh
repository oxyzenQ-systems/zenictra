#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only - zenictra is a Linux input-tap tool; no other OS is supported.
# SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
#
# Fast one-command machine setup (night-infra-1, the zylaxion
# night-master-2 installer lineage ported; night-latenight-1, the
# owner's two-command contract): detect the CPU's x86-64
# microarchitecture level, build the matching parity-checked
# release shape through the cargo aliases, install the binary to
# /usr/bin/, plant the tap, and arm the installer's own user for
# /dev/uinput — by running `sudo zenictra attach`, the one privileged
# command the product has. That is the whole install.
#
# There is NO udev rule and NO systemd unit any more. The retired
# design (a uaccess rule for logind, a boot oneshot, a login
# hand-over pair) depended on a seat and a timing no headless runner
# — and, after every reboot, the owner's own desktop — could
# guarantee; `sudo zenictra attach` writes the same grant itself,
# verifies it, and re-arms it in one command after every boot. This
# installer sweeps the retired files off a machine that still
# carries them (a pre-v81 install).
#
# There are no mode flags on purpose. One machine, one posture: the
# system-wide install. This is the installer (the family keeps one —
# the zejtron shape: install-on-my-machine + uninstall, no install.sh
# sibling); the portable lanes are the GitHub release tarballs.
#
# The estate-honest difference from the zylaxion installer: the
# checkout this script runs from ALWAYS source-builds the tap (the
# source-build law for the checkout lane — build.rs drives the
# nested nightly cross-compile and stages the object into the
# binary; there is no bare-object shortcut here). The committed
# ebpf-prebuilt/ lane serves the REGISTRY lane only — cargo's
# package walk cannot carry the nested ebpf/ package, so the crates
# tarball carries the manifest-pinned object instead — and this
# installer never reads it. The one-command promise therefore
# includes the prerequisites: when the eBPF lane is not
# bootstrapped, this script runs scripts/dev/bootstrap-ebpf.sh
# itself (idempotent — installs the dated nightly pin, the
# checksum-pinned bpf-linker, and the pinned b3sum into the user's
# bin dirs, no sudo) before the build, so the same command that
# installs the binary also readies the machine that builds it.
#
# Build shape (the build-from-source law — no bare
# `cargo build --release` anywhere in the script lanes; the
# v3-only shipping contract of night-independent-4, the static
# musl shape of night-supercharger-musl):
#   x86-64-v3 or v4               -> cargo pro-linux-amd64-v3-musl
#                                    (v4 hardware runs the v3 shape:
#                                    v3 is a capability subset of v4;
#                                    the binary is static-pie musl —
#                                    no glibc floor on any distro)
#   x86-64 below v3, non-amd64    -> refused loud: the release
#                                    matrix ships the v3 tier only
#
# The v3 lane reuses the exact alias .cargo/config.toml defines,
# so a locally installed binary is the same optimization tier
# release.yml ships - no ad-hoc RUSTFLAGS here, the alias is the
# contract-checked shape (scripts/gates/check-release-parity.sh
# holds the cross-file equality).
#
# Run WITHOUT sudo: the build always runs as the current user; sudo is
# invoked only for the install steps. Running the whole script as root
# works too (container posture) - the build then runs as root, which
# leaves root-owned files in target/.

set -euo pipefail

PROJECT_NAME="zenictra"
# Two levels up: this script lives at scripts/package/, the checkout
# root it operates on is the repo root (cargo must find Cargo.toml
# there).
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
BOOTSTRAP="${REPO_ROOT}/scripts/dev/bootstrap-ebpf.sh"

# The retired plumbing a pre-v81 install may still carry
# (night-latenight-1): swept off by this installer, the same list
# `zenictra doctor` names.
RETIRED_FILES=(
    "/etc/udev/rules.d/60-${PROJECT_NAME}-uinput.rules"
    "/etc/systemd/system/${PROJECT_NAME}-attach.service"
    "/etc/systemd/system/${PROJECT_NAME}-handover.path"
    "/etc/systemd/system/${PROJECT_NAME}-handover.service"
)

usage() {
    cat <<USAGE
Usage: $0

One command, no flags: verify the CPU meets the x86-64-v3 floor,
ready the eBPF source-build prerequisites when missing, build the
release shape, and install:
  binary -> /usr/bin/${PROJECT_NAME}
  tap    -> planted now (sudo ${PROJECT_NAME} attach), and the same
            command re-plants it after every reboot
  grant  -> armed now for YOUR user on /dev/uinput (the attach's own
            job, verified by a real open as you); no udev rule, no
            systemd unit, no group membership, no re-login

The build runs as the current user; sudo escalates only the install
steps. The eBPF prerequisites (the dated nightly pin + bpf-linker
0.11.1) install through scripts/dev/bootstrap-ebpf.sh when missing.
After the install: ${PROJECT_NAME} on
USAGE
}

case "${1:-}" in
    "") ;;
    -h|--help) usage; exit 0 ;;
    *) echo "error: unknown argument: $1 (this script takes no options)" >&2; usage; exit 2 ;;
esac

if [[ "$(uname -s)" != "Linux" ]]; then
    echo "error: ${PROJECT_NAME} is a Linux input-tap tool; this host is not Linux." >&2
    exit 1
fi

ARCH="$(uname -m)"

# Exact-token membership in the space-separated cpuinfo flag list.
has_flag() {
    [[ " $1 " == *" $2 "* ]]
}

# x86-64 microarchitecture level from /proc/cpuinfo:
#   v3 requires avx, avx2, bmi1, bmi2, f16c, fma, lzcnt, movbe, sse4_2
#     (AMD reports lzcnt as abm - either token counts),
#   v4 additionally requires avx512f, avx512bw, avx512cd, avx512dq, avx512vl.
# The first "flags" line is one logical CPU; the levels are uniform
# across a socket, so one line is the honest read.
detect_amd64_level() {
    local flags
    # Read the FIRST flags line. The address must be the /pattern/
    # guard (print on the first line matching ^flags, then quit): the
    # line-number address `1s/.../p` reads the FILE's line 1 — the
    # "processor : 0" line — which never matches, left `flags` empty,
    # and made every machine classify as "base" (the zylaxion
    # night-hunter-5 lesson, carried).
    flags="$(sed -n '/^flags[[:space:]]*:/{s/^flags[[:space:]]*:[[:space:]]*//p;q;}' /proc/cpuinfo)"
    if [[ -z "${flags}" ]]; then
        echo "base"
        return
    fi
    local f
    for f in avx avx2 bmi1 bmi2 f16c fma movbe sse4_2; do
        has_flag "${flags}" "${f}" || { echo "base"; return; }
    done
    if ! has_flag "${flags}" lzcnt && ! has_flag "${flags}" abm; then
        echo "base"
        return
    fi
    for f in avx512f avx512bw avx512cd avx512dq avx512vl; do
        has_flag "${flags}" "${f}" || { echo "v3"; return; }
    done
    echo "v4"
}

LEVEL="$(detect_amd64_level)"

if [[ $EUID -eq 0 ]]; then
    SUDO=""
else
    SUDO="sudo"
fi

cd "${REPO_ROOT}"

if [[ ! -f Cargo.toml ]]; then
    echo "error: Cargo.toml not found. Run this script from the repo root." >&2
    exit 1
fi
if ! command -v cargo >/dev/null 2>&1; then
    echo "error: cargo not found on PATH." >&2
    echo "  install the Rust toolchain first (download, inspect, then run):" >&2
    echo "    curl https://sh.rustup.rs -sSf -o /tmp/rustup-init.sh && sh /tmp/rustup-init.sh" >&2
    exit 1
fi
if [[ ! -x "${BOOTSTRAP}" ]]; then
    echo "error: the eBPF bootstrap is missing or not executable: ${BOOTSTRAP}" >&2
    exit 1
fi

echo ">> [1/4] eBPF source-build prerequisites (the tap object is built from source)"
if "${BOOTSTRAP}" --check >/dev/null 2>&1; then
    echo "   prerequisites already satisfied (dated nightly pin + bpf-linker 0.11.1)"
else
    echo "   missing — running the one-command bootstrap (installs the dated"
    echo "   nightly pin and the checksum-pinned bpf-linker into ~/.local/bin, no sudo)"
    "${BOOTSTRAP}"
fi

echo ">> [2/4] CPU: ${ARCH}, x86-64 level: ${LEVEL}"
BIN=""
case "${ARCH}:${LEVEL}" in
    x86_64:v4|x86_64:v3)
        # v4 hardware runs the v3 shape (v3 is a capability subset
        # of v4) — and the v3 shape is the ONLY shipping tier.
        echo ">> [3/4] Building the x86-64-v3 static-musl release shape (cargo pro-linux-amd64-v3-musl --locked)"
        # The musl std for the shipping target (idempotent — rustup
        # exits 0 when present; the toolchain pin governs the
        # rust-toolchain.toml override). No musl-gcc anywhere: the
        # tree is pure Rust, rustc's self-contained linking supplies
        # the whole musl runtime from the rust-std component.
        if command -v rustup >/dev/null 2>&1; then
            rustup target add x86_64-unknown-linux-musl --toolchain "$(bash scripts/ci/stable-pin.sh)"
        else
            echo "error: rustup not found — the shipping target's musl std installs through rustup." >&2
            exit 1
        fi
        cargo pro-linux-amd64-v3-musl --locked
        BIN="target/x86_64-unknown-linux-musl/pro-linux-amd64-v3-musl/${PROJECT_NAME}"
        ;;
    x86_64:base)
        echo "error: this host is x86-64 below v3 — zenictra supports the x86-64-v3 baseline and above only." >&2
        echo "  the release matrix ships no below-v3 tier and the installer builds no quiet fallback." >&2
        exit 1
        ;;
    *)
        echo "error: no shipping shape exists for ${ARCH} — zenictra ships the amd64 (x86_64) static-musl shape only." >&2
        echo "  build the host dev tier manually if you must: cargo build --release --locked" >&2
        exit 1
        ;;
esac

if [[ ! -f "${BIN}" ]]; then
    echo "error: build produced no binary at ${BIN}" >&2
    exit 1
fi

echo ">> [4/4] Installing the binary to /usr/bin/, planting the tap, arming the grant"
# Clean any stale user-local binary first so nothing shadows /usr/bin
# (the cargo install lane lands in ~/.cargo/bin — swept by the
# uninstaller, never produced here).
user_bin="${HOME}/.local/bin/${PROJECT_NAME}"
if [[ -f "${user_bin}" ]]; then
    rm -f "${user_bin}"
    echo "   cleaned stale user-local binary: ${user_bin}"
fi
"${SUDO}" install -Dm755 "${BIN}" "/usr/bin/${PROJECT_NAME}"
echo "   installed: /usr/bin/${PROJECT_NAME}"

# The retired plumbing, swept (night-latenight-1): a pre-v81 install
# left a uaccess rule and three units behind, and the hand-over unit
# loops in the journal on a live desktop. Disable what systemd
# knows, remove the files, reload udev when a rule left.
retired_found=0
for f in "${RETIRED_FILES[@]}"; do
    [[ -e "${f}" ]] && retired_found=1
done
if [[ ${retired_found} -eq 1 ]]; then
    echo "   sweeping the retired udev/systemd plumbing (a pre-v81 install left it):"
    if command -v systemctl >/dev/null 2>&1; then
        "${SUDO}" systemctl disable --now "${PROJECT_NAME}-handover.path" "${PROJECT_NAME}-attach.service" >/dev/null 2>&1 || true
    fi
    for f in "${RETIRED_FILES[@]}"; do
        if [[ -e "${f}" ]]; then
            "${SUDO}" rm -f "${f}"
            echo "   removed: ${f}"
        fi
    done
    if command -v systemctl >/dev/null 2>&1; then
        "${SUDO}" systemctl daemon-reload || true
    fi
    if command -v udevadm >/dev/null 2>&1; then
        "${SUDO}" udevadm control --reload-rules 2>/dev/null || true
    fi
fi

# The tap and the grant, by the product's own one privileged command:
# run through sudo from THIS user's session, so the attach hands the
# pins and the /dev/uinput grant to the installer's user (sudo sets
# SUDO_USER). The attach verifies the grant before it returns; a
# non-zero exit is printed in full and fails the install honestly.
if "${SUDO}" "${PROJECT_NAME}" attach; then
    echo "   tap planted, grant armed for $(id -un) — verified by a real open as that user"
else
    echo "error: \`sudo ${PROJECT_NAME} attach\` failed — the binary is installed; see the lines above." >&2
    exit 1
fi

echo ">> Done."
echo
# An upgrade swaps the binary on disk, but a player that is already
# running keeps the previous build's engine in memory (the pins and
# the maps are shared, so live bubble moves still land — only the
# code waits). Name the skew instead of leaving it to be discovered
# by surprise; a bare `on` answers "already on" for a live player.
if "${PROJECT_NAME}" status 2>/dev/null | grep -q "player: pid.*running"; then
    echo "  Note: a player is already running from the previous build:"
    echo "      ${PROJECT_NAME} off && ${PROJECT_NAME} on   # load this build's engine"
    echo
fi
echo "Next steps:"
echo "  - As your user — no sudo, no group, no re-login:"
echo "      ${PROJECT_NAME} on"
echo "  - After every reboot, the one privileged command again:"
echo "      sudo ${PROJECT_NAME} attach"
echo "  - The bubbles live in ~/.config/zenictra/zenictra.toml"
echo "    (hand-editable; the shape ships in assets/zenictra.toml.example)"
echo "  - The verdict surface:"
echo "      ${PROJECT_NAME} status"
echo "      ${PROJECT_NAME} doctor"
echo "  - Turn it off:"
echo "      ${PROJECT_NAME} off"
echo "  - Uninstall:"
echo "      sudo ./scripts/package/uninstall.sh"
