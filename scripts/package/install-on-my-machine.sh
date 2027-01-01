#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only - zenictra is a Linux input-tap tool; no other OS is supported.
# SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
#
# Fast one-command machine setup (night-infra-1, the zylaxion
# night-master-2 installer lineage ported): detect the CPU's x86-64
# microarchitecture level, build the matching parity-checked
# release shape through the cargo aliases, install the binary to
# /usr/bin/, the udev uaccess rule for /dev/uinput to
# /etc/udev/rules.d/, and the boot oneshot + the login hand-over to
# /etc/systemd/system/.
#
# The udev rule is the ONE permission the daily verbs need
# (night-independent-4): logind grants the active seat user a write
# ACL on /dev/uinput (TAG+="uaccess"), scoped to the session - no
# permanent group membership, no sudo afterward, no /dev/input
# read access anywhere.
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
# there, and the systemd units come from assets/).
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
ATTACH_UNIT_SRC="${REPO_ROOT}/assets/${PROJECT_NAME}-attach.service"
HANDOVER_PATH_SRC="${REPO_ROOT}/assets/${PROJECT_NAME}-handover.path"
HANDOVER_SERVICE_SRC="${REPO_ROOT}/assets/${PROJECT_NAME}-handover.service"
UDEV_RULE_SRC="${REPO_ROOT}/scripts/package/60-${PROJECT_NAME}-uinput.rules"
BOOTSTRAP="${REPO_ROOT}/scripts/dev/bootstrap-ebpf.sh"

usage() {
    cat <<EOF
Usage: $0

One command, no flags: verify the CPU meets the x86-64-v3 floor,
ready the eBPF source-build prerequisites when missing, build the
release shape, and install:
  binary    -> /usr/bin/${PROJECT_NAME}
  udev rule -> /etc/udev/rules.d/60-${PROJECT_NAME}-uinput.rules
               (TAG+="uaccess": logind grants the active seat user
               write ACL on /dev/uinput - no group membership,
               no sudo for the daily verbs)
  oneshot   -> /etc/systemd/system/${PROJECT_NAME}-attach.service
               (enabled: plants the kernel-side tap at every boot)
  hand-over -> /etc/systemd/system/${PROJECT_NAME}-handover.{path,service}
               (enabled: re-runs the attach at the first desktop login
               so the boot pins land owned by your user)

The build runs as the current user; sudo escalates only the install
steps. The eBPF prerequisites (the dated nightly pin + bpf-linker
0.11.1) install through scripts/dev/bootstrap-ebpf.sh when missing.
After the install, \`on\` additionally needs the ONE permission:
the udev uaccess rule on /dev/uinput, planted by this script.
EOF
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
if [[ ! -f "${ATTACH_UNIT_SRC}" ]]; then
    echo "error: required file not found: ${ATTACH_UNIT_SRC}" >&2
    exit 1
fi
if [[ ! -f "${HANDOVER_PATH_SRC}" || ! -f "${HANDOVER_SERVICE_SRC}" ]]; then
    echo "error: required files not found: ${HANDOVER_PATH_SRC} / ${HANDOVER_SERVICE_SRC}" >&2
    exit 1
fi
if [[ ! -f "${UDEV_RULE_SRC}" ]]; then
    echo "error: required file not found: ${UDEV_RULE_SRC}" >&2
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

echo ">> [1/5] eBPF source-build prerequisites (the tap object is built from source)"
if "${BOOTSTRAP}" --check >/dev/null 2>&1; then
    echo "   prerequisites already satisfied (dated nightly pin + bpf-linker 0.11.1)"
else
    echo "   missing — running the one-command bootstrap (installs the dated"
    echo "   nightly pin and the checksum-pinned bpf-linker into ~/.local/bin, no sudo)"
    "${BOOTSTRAP}"
fi

echo ">> [2/6] CPU: ${ARCH}, x86-64 level: ${LEVEL}"
BIN=""
case "${ARCH}:${LEVEL}" in
    x86_64:v4|x86_64:v3)
        # v4 hardware runs the v3 shape (v3 is a capability subset
        # of v4) — and the v3 shape is the ONLY shipping tier.
        echo ">> [3/6] Building the x86-64-v3 static-musl release shape (cargo pro-linux-amd64-v3-musl --locked)"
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

echo ">> [4/6] Installing the binary to /usr/bin/"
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

echo ">> [5/6] Installing the udev uaccess rule for /dev/uinput"
# The one permission the daily verbs need: logind grants the active
# seat user a write ACL on the node (TAG+="uaccess"). No group
# membership, no sudo afterward - the rule IS the grant. Reload
# applies the new rules without a reboot; the trigger wakes only
# the uinput device so the ACL lands in place, nothing else on the
# system is re-triggered.
"${SUDO}" install -Dm644 "${UDEV_RULE_SRC}" \
    "/etc/udev/rules.d/60-${PROJECT_NAME}-uinput.rules"
if "${SUDO}" modprobe uinput 2>/dev/null; then
    echo "   kernel module: uinput loaded"
else
    echo "   (modprobe skipped - the module may be built in; \`on\` refuses loud if the node never appears)"
fi
if [[ -e /sys/class/misc/uinput ]]; then
    if "${SUDO}" udevadm trigger /sys/class/misc/uinput >/dev/null 2>&1; then
        echo "   installed: /etc/udev/rules.d/60-${PROJECT_NAME}-uinput.rules (applied - verify: getfacl /dev/uinput)"
    else
        echo "   installed: /etc/udev/rules.d/60-${PROJECT_NAME}-uinput.rules (the trigger failed - log out and back in for logind to apply the ACL)"
    fi
else
    echo "   installed: /etc/udev/rules.d/60-${PROJECT_NAME}-uinput.rules (the ACL lands the moment /dev/uinput appears)"
fi

echo ">> [6/6] Installing the boot oneshot + the login hand-over to /etc/systemd/system/"
# The system oneshot plants the kernel-side tap at every boot (bpffs
# pins do not survive a reboot). A oneshot, not a daemon: it runs
# `zenictra attach`, exits, and stays dead.
"${SUDO}" install -Dm644 "${ATTACH_UNIT_SRC}" \
    "/etc/systemd/system/${PROJECT_NAME}-attach.service"
# The login hand-over: the boot oneshot runs before anyone logs in,
# so its pins are root-owned; the path unit watches /run/user and
# re-runs `zenictra attach` at the first desktop login, handing the
# pins to that user.
"${SUDO}" install -Dm644 "${HANDOVER_SERVICE_SRC}" \
    "/etc/systemd/system/${PROJECT_NAME}-handover.service"
"${SUDO}" install -Dm644 "${HANDOVER_PATH_SRC}" \
    "/etc/systemd/system/${PROJECT_NAME}-handover.path"
if command -v systemctl >/dev/null 2>&1; then
    "${SUDO}" systemctl daemon-reload
    if "${SUDO}" systemctl enable "${PROJECT_NAME}-attach" >/dev/null 2>&1; then
        echo "   enabled: ${PROJECT_NAME}-attach (plants the tap at every boot)"
    else
        echo "   (enable manually: sudo systemctl enable ${PROJECT_NAME}-attach)"
    fi
    # --now: the watch fires immediately on a desktop host (a
    # /run/user entry already exists), so the just-planted or
    # already-planted pins land owned by this user without a reboot.
    if "${SUDO}" systemctl enable --now "${PROJECT_NAME}-handover.path" >/dev/null 2>&1; then
        echo "   enabled: ${PROJECT_NAME}-handover.path (hands the pins over at the first login, and lands the /dev/uinput ACL the reboot leaves pending - night-cafe-2)"
    else
        echo "   (enable manually: sudo systemctl enable --now ${PROJECT_NAME}-handover.path)"
    fi
else
    echo "   (systemd not present; the unit files are installed but not enabled)"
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
echo "  - Plant the tap now (the oneshot is enabled for future boots):"
echo "      sudo systemctl start ${PROJECT_NAME}-attach"
echo "  - Then, as your user — the ONE permission \`on\` asks (planted above):"
echo "      getfacl /dev/uinput   # the active seat user must show rw-"
echo "      ${PROJECT_NAME} on"
echo "  - The bubbles live in ~/.config/zenictra/zenictra.toml"
echo "    (hand-editable; the shape ships in assets/zenictra.toml.example)"
echo "  - The verdict surface:"
echo "      ${PROJECT_NAME} status"
echo "  - Turn it off:"
echo "      ${PROJECT_NAME} off"
echo "  - Uninstall:"
echo "      sudo ./scripts/package/uninstall.sh"
