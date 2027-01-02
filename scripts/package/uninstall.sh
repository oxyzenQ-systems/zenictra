#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only - zenictra is a Linux input-tap tool; no other OS is supported.
# SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
#
# Uninstall zenictra: the binary + the kernel-side sweep (the tap AND
# the /dev/uinput grant leave together through `sudo zenictra
# detach`) + the retired udev/systemd plumbing a pre-v81 install may
# still carry (night-infra-1, the zylaxion night-improve-23
# uninstaller lineage ported; the retire sweep is night-latenight-1).
# Auto-detects and removes from all known locations:
#   binary:    /usr/bin/, ~/.local/bin/, ~/.cargo/bin/ (the cargo
#              install lane)
#   kernel:    the pinned tap + the grant (sudo zenictra detach)
#   retired:   /etc/udev/rules.d/60-zenictra-uinput.rules,
#              /etc/systemd/system/zenictra-attach.service,
#              /etc/systemd/system/zenictra-handover.{path,service}
# The LIVE config at ~/.config/zenictra/ is PRESERVED by default —
# it is the only persistent runtime state the player owns (the
# hand-edited bubbles), not install residue; pass --purge to remove
# it too. Sudo is used ONLY for system paths. Run WITHOUT sudo.
#
# The estate-honest note: zenictra installs no config file and no
# unit any more — the user paths below cover the binary seats only,
# and every removal is best-effort per path, reported per artifact.

set -uo pipefail

PROJECT_NAME="zenictra"

usage() {
    cat <<USAGE
Usage: $0 [--purge]

  (default)  Auto-detect: scan all known locations and remove every
             ${PROJECT_NAME} artifact found — the binary, the kernel
             tap and its /dev/uinput grant (sudo ${PROJECT_NAME}
             detach), and the retired udev/systemd plumbing a
             pre-v81 install left. Sudo only for system paths. The
             live config at ~/.config/${PROJECT_NAME}/ is preserved
             (it is yours, not the installer's).
  --purge    Also remove the live config at
             ~/.config/${PROJECT_NAME}/ (the bubbles).

Sudo is used only for system paths. Run WITHOUT sudo.
USAGE
}

MODE="--all"
PURGE=0
while [[ $# -gt 0 ]]; do
    case "$1" in
        --purge) PURGE=1;         shift ;;
        -h|--help) usage; exit 0 ;;
        *) echo "error: unknown argument: $1" >&2; usage; exit 2 ;;
    esac
done

# Best-effort: disable the retired units BEFORE their files are
# removed (a machine that still carries them). The units are SYSTEM
# units (/etc/systemd/system), not user units, so the disable
# escalates like every other system-path step (the zylaxion
# night-hunter-5 lesson, carried: gating the disable on non-root
# made three lines that never did what they claimed).
if [[ "${MODE}" == "--all" ]]; then
    if systemctl is-enabled "${PROJECT_NAME}-handover.path" >/dev/null 2>&1; then
        echo ">> Disabling the retired login hand-over (system path unit)..."
        sudo systemctl disable --now "${PROJECT_NAME}-handover.path" 2>/dev/null ||
            echo "   (could not disable in this session — the unit file below is removed either way)"
    fi
    if systemctl is-enabled "${PROJECT_NAME}-attach" >/dev/null 2>&1; then
        echo ">> Disabling the retired boot oneshot (system unit)..."
        sudo systemctl disable --now "${PROJECT_NAME}-attach" 2>/dev/null ||
            echo "   (could not disable in this session — the unit file below is removed either way)"
    fi
fi

removed=0

remove_at() {
    local target="$1"
    local need_sudo="$2"
    if [[ -e "${target}" ]]; then
        if [[ "${need_sudo}" == "yes" ]]; then
            sudo rm -rf "${target}"
        else
            rm -rf "${target}"
        fi
        echo "   removed: ${target}"
        removed=$((removed+1))
    fi
}

echo ">> Uninstalling ${PROJECT_NAME}"

# Kernel-side sweep FIRST (the binary must still exist to run it): the
# pinned tap and the /dev/uinput grant outlive the binary otherwise —
# detach is the only clean unpinner, and root's detach revokes the
# grant in the same run. Best-effort: a host without the tap (or
# without sudo) skips this and bpftool remains the manual escape
# hatch.
if command -v "${PROJECT_NAME}" >/dev/null 2>&1; then
    echo ">> detaching the kernel-side tap and revoking the grant (best effort)"
    sudo "${PROJECT_NAME}" detach 2>/dev/null ||
        echo "   (detach skipped — no tap attached, or no sudo; manual: sudo bpftool path de"
fi

# Binary seats: the system install, the legacy user-local seat, and
# the cargo install lane (~/.cargo/bin).
remove_at "/usr/bin/${PROJECT_NAME}" yes
remove_at "${HOME}/.local/bin/${PROJECT_NAME}" no
if [[ -f "${HOME}/.cargo/bin/${PROJECT_NAME}" ]]; then
    remove_at "${HOME}/.cargo/bin/${PROJECT_NAME}" no
fi

# The retired plumbing (night-latenight-1): a pre-v81 install left
# these behind; a current install never places them. Removed when
# present, skipped when not.
rule_present=0
for f in \
    "/etc/systemd/system/${PROJECT_NAME}-attach.service" \
    "/etc/systemd/system/${PROJECT_NAME}-handover.service" \
    "/etc/systemd/system/${PROJECT_NAME}-handover.path" \
    "/etc/udev/rules.d/60-${PROJECT_NAME}-uinput.rules"; do
    if [[ -e "${f}" ]]; then
        [[ "${f}" == *udev* ]] && rule_present=1
        remove_at "${f}" yes
    fi
done
if [[ ${rule_present} -eq 1 ]]; then
    if command -v udevadm >/dev/null 2>&1; then
        sudo udevadm control --reload-rules 2>/dev/null &&
            echo "   udev rules reloaded (the retired rule is gone)" ||
            echo "   (udev reload skipped - no sudo; the rule file is gone either way)"
    fi
fi
if command -v systemctl >/dev/null 2>&1; then
    sudo systemctl daemon-reload 2>/dev/null || true
fi

# The live config: preserved by default (the bubbles are yours);
# --purge removes them.
if [[ ${PURGE} -eq 1 ]]; then
    remove_at "${HOME}/.config/${PROJECT_NAME}" no
elif [[ -d "${HOME}/.config/${PROJECT_NAME}" ]]; then
    echo "   NOTE: the live config stays at ~/.config/${PROJECT_NAME}/"
    echo "         (the hand-edited bubbles; remove with: ./scripts/package/uninstall.sh --purge)"
fi

if [[ ${removed} -eq 0 ]]; then
    echo "   (nothing found to remove)"
    exit 0
fi

echo
echo ">> Done. Removed ${removed} artifact(s)."
