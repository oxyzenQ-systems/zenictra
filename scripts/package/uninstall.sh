#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only - zenictra is a Linux input-tap tool; no other OS is supported.
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
#
# Uninstall zenictra: binary + the tap's boot oneshot + the login
# hand-over units + the udev uaccess rule + a kernel-side sweep
# (night-infra-1, the zylaxion night-improve-23 uninstaller lineage
# ported; the udev rule arm is night-independent-4).
# Auto-detects and removes from all known locations:
#   binary:    /usr/bin/, ~/.local/bin/, ~/.cargo/bin/ (the cargo
#              install lane)
#   udev rule: /etc/udev/rules.d/60-zenictra-uinput.rules
#   oneshot:   /etc/systemd/system/zenictra-attach.service
#   hand-over: /etc/systemd/system/zenictra-handover.{path,service}
#   kernel:    the pinned tap (sudo zenictra detach)
# The LIVE config at ~/.config/zenictra/ is PRESERVED by default —
# it is the only persistent runtime state the player owns (the
# hand-edited bubbles), not install residue; pass --purge to remove
# it too. Sudo is used ONLY for system paths. Run WITHOUT sudo.
#
# The estate-honest note: zenictra never had a config-file era to
# retire (unlike the zylaxion installer's legacy lanes) — the user
# paths below cover the binary seats only, and every removal is
# best-effort per path, reported per artifact.

set -uo pipefail

PROJECT_NAME="zenictra"

usage() {
    cat <<EOF
Usage: $0 [--purge]

  (default)  Auto-detect: scan all known locations and remove every
             ${PROJECT_NAME} artifact found. Sudo only for system
             paths. The live config at ~/.config/${PROJECT_NAME}/ is
             preserved (it is yours, not the installer's).
  --purge    Also remove the live config at
             ~/.config/${PROJECT_NAME}/ (the bubbles).

Sudo is used only for system paths. Run WITHOUT sudo.
EOF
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

# Best-effort: disable the boot oneshot and the login hand-over
# BEFORE their unit files are removed. The units are SYSTEM units
# (/etc/systemd/system), not user units, so the disable escalates
# like every other system-path step (the zylaxion night-hunter-5
# lesson, carried: gating the disable on non-root made three lines
# that never did what they claimed).
if [[ "${MODE}" == "--all" ]]; then
    if systemctl is-enabled "${PROJECT_NAME}-handover.path" >/dev/null 2>&1; then
        echo ">> Disabling the login hand-over (system path unit)..."
        sudo systemctl disable --now "${PROJECT_NAME}-handover.path" 2>/dev/null ||
            echo "   (could not disable in this session — the unit file below is removed either way)"
    fi
    if systemctl is-enabled "${PROJECT_NAME}-attach" >/dev/null 2>&1; then
        echo ">> Disabling the boot oneshot (system unit)..."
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
# pinned tap outlives the binary otherwise — detach is the only clean
# unpinner. Best-effort: a host without the tap (or without sudo)
# skips this and bpftool remains the manual escape hatch.
if command -v "${PROJECT_NAME}" >/dev/null 2>&1; then
    echo ">> detaching the kernel-side tap (best effort)"
    sudo "${PROJECT_NAME}" detach 2>/dev/null ||         echo "   (detach skipped — no tap attached, or no sudo; manual: sudo bpftool path delete, or ignore: a reboot clears bpffs)"
fi

# Binary seats: the system install, the legacy user-local seat, and
# the cargo install lane (~/.cargo/bin).
remove_at "/usr/bin/${PROJECT_NAME}" yes
remove_at "${HOME}/.local/bin/${PROJECT_NAME}" no
if [[ -f "${HOME}/.cargo/bin/${PROJECT_NAME}" ]]; then
    remove_at "${HOME}/.cargo/bin/${PROJECT_NAME}" no
fi

# The units.
remove_at "/etc/systemd/system/${PROJECT_NAME}-attach.service" yes
remove_at "/etc/systemd/system/${PROJECT_NAME}-handover.service" yes
remove_at "/etc/systemd/system/${PROJECT_NAME}-handover.path" yes

# The udev rule: removing it revokes the grant lane for future
# sessions (an ACL already applied stays until logout - logind
# clears it with the session; a reboot clears it in every case).
remove_at "/etc/udev/rules.d/60-${PROJECT_NAME}-uinput.rules" yes
if [[ -e "/etc/udev/rules.d/60-${PROJECT_NAME}-uinput.rules" ]]; then
    echo "   (the rule file survived - check the sudo escalation above)"
else
    if command -v udevadm >/dev/null 2>&1; then
        sudo udevadm control --reload-rules 2>/dev/null &&
            echo "   udev rules reloaded (the grant lane is closed)" ||
            echo "   (udev reload skipped - no udevadm or no sudo; the rule file is gone either way)"
    fi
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
echo "   Reload systemd to reflect changes:"
echo "     systemctl daemon-reload"
