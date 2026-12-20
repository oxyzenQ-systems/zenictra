#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zenictra is a Linux input-tap tool; no other OS is supported.
#
# The zenictra guest init (night-independent-3, the zelynic lineage's
# shape): PID 1 inside the KVM micro-VM booted by
# .github/workflows/supermassive-e2e.yml. The bring-up half runs on
# the runner (the pinned toolchain, the eBPF prerequisites, the exact
# release-shape build — a guest cannot host a Rust toolchain); THIS
# script is the other half — the zero-to-hero E2E inside the guest:
# the kernel surfaces, the staged input module chain, the install
# step (the payload lands at /usr/bin/zenictra the way a release
# tarball lands it), then the battery — the FULL supermassive chaos
# on an above-floor kernel, or the refusal witness walk on a
# below-floor one (the 6.6 floor law, witnessed live).
#
# Contract: one MASS-RESULT line per probe plus a final MASS-VERDICT
# line, all on the serial console (the workflow's Verdict step greps
# these sentinels; the VM cannot relay exit codes through qemu, the
# sentinel lines ARE the relay — the zelynic kernel-floor contract,
# kept verbatim). The engine (scripts/supermassive/supermassive-
# test.py) prints its own MASS rows under the same contract; this
# init owns the surfaces the engine cannot see: the mounts, the
# module chain, the install step, and the below-floor witness walk.
#
# PID-1 rules (the zelynic kernel-floor lessons, kept): no systemd
# here — this script owns every mount; it must NEVER exit without
# ending the VM, and the exit rides qemu's isa-debug-exit port device
# (reboot(2) poweroff silently no-ops in a direct-boot guest) — see
# guest_exit.

set -u
export PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin

# The root-owned __pycache__ wall, shell layer: any interpreter this
# script spawns inherits dont-write-bytecode, so no repo-local
# bytecode lands beside the scripts at any privilege level.
export PYTHONDONTWRITEBYTECODE=1

FAILURES=0

note() {
        echo "MASS-RESULT: $1 — $2"
        if [ "$2" != "PASS" ]; then
                FAILURES=$((FAILURES + 1))
        fi
}

guest_exit() {
        # The deterministic VM exit (the zelynic run-4 lesson): qemu's
        # isa-debug-exit device ends the VM the moment one byte lands
        # on port 0xf4; /dev/port is the root-writable port-I/O
        # window (seek = the port number), and the written value 0
        # makes qemu exit with status 1 — the rc the workflow's boot
        # step accepts as the guest's deliberate exit, the MASS-*
        # sentinel lines being the verdict that matters.
        # The serial console's drain window (the live finding: the
        # final MASS-VERDICT line races the kernel's own panic output
        # once the exit port fires, and the interleaved line fails the
        # verdict step's grep - the relay must land cleanly before the
        # trigger, on every leg, every boot).
        sync
        sleep 2
        if [ -w /dev/port ]; then
                echo -ne '\x00' > /dev/port 2>/dev/null \
                        && return 0
        fi
        # The fallback lane (the honest shape): poweroff -f, which in
        # a direct-boot guest ends the VM with the serial console
        # already carrying every sentinel.
        poweroff -f
        sleep 30
}

mount_surfaces() {
        mount -t proc proc /proc 2>/dev/null || true
        mount -t sysfs sys /sys 2>/dev/null || true
        mount -t devtmpfs dev /dev 2>/dev/null || true
        # The shm mountpoint: devtmpfs creates device nodes only, and
        # the docker-exported rootfs's /dev is masked by it at boot -
        # the directory must exist before the tmpfs lands on it (the
        # live finding: the seat's wl_shm allocator died with it).
        mkdir -p /dev/shm 2>/dev/null || true
        mount -t tmpfs -o mode=1777 shm /dev/shm 2>/dev/null || true
        mount -t tmpfs run /run 2>/dev/null || true
        mount -t tmpfs tmp /tmp 2>/dev/null || true
        # The loopback (the engine's user lanes need a resolver-free
        # localhost at most; bring it up, fail soft).
        ip link set lo up 2>/dev/null || true
        # The guest's name, so sudo's own resolution never drowns a
        # probe's verdict in hostname noise (the live finding: every
        # diagnostic's first line was "unable to resolve host (none)").
        hostname zenictra-guest 2>/dev/null || true
        printf '127.0.0.1\tlocalhost\tzenictra-guest\n' > /etc/hosts 2>/dev/null || true
}

kernel_release() {
        uname -r
}

meets_floor() {
        # The 6.6 floor law, the shell edition of kernel_floor_ok:
        # major > 6, or major == 6 and minor >= 6.
        local release="$1" major minor
        major="$(printf '%s' "${release}" | sed 's/^\([0-9]*\)\..*/\1/')"
        minor="$(printf '%s' "${release}" | sed 's/^[0-9]*\.\([0-9]*\).*/\1/')"
        case "$major" in
                ''|*[!0-9]*) return 1 ;;
        esac
        case "$minor" in
                ''|*[!0-9]*) return 1 ;;
        esac
        if [ "$major" -gt 6 ]; then return 0; fi
        if [ "$major" -eq 6 ] && [ "$minor" -ge 6 ]; then return 0; fi
        return 1
}

stage_modules() {
        # The staged module chain (the guest's staged /opt/zenictra/
        # modules): uinput and its dependencies, insmod'd in order,
        # skipped honestly when the kernel builds the input chain in
        # (the mainline 6.6 pin's modules.builtin carries it).
        local mods_dir="/opt/zenictra/modules"
        if [ ! -d "$mods_dir" ] || ! ls "$mods_dir"/*.ko* >/dev/null 2>&1; then
                note "the staged module chain is absent (builtin kernel)" "PASS"
                return 0
        fi
        local ko
        for ko in "$mods_dir"/*.ko*; do
                case "$ko" in
                        *.zst) zstd -d -c "$ko" > "/tmp/$(basename "$ko" .zst)" 2>/dev/null \
                                && insmod "/tmp/$(basename "$ko" .zst)" 2>/dev/null || true ;;
                        *) insmod "$ko" 2>/dev/null || true ;;
                esac
        done
        note "the staged module chain insmod'd (failures soft - builtin coverage)" "PASS"
}

make_uinput_node() {
        # udev does not exist here: the cdev is created by hand
        # (char 10:1, the uinput major:minor since 4.18).
        if [ -e /dev/uinput ]; then
                note "/dev/uinput exists" "PASS"
        elif [ -e /sys/class/uinput ]; then
                mknod /dev/uinput c 10 1 2>/dev/null \
                        && chmod 600 /dev/uinput \
                        && note "/dev/uinput mknod'd (c 10:1)" "PASS" \
                        || note "/dev/uinput mknod" "FAIL"
        else
                note "/dev/uinput exists" "FAIL (no uinput class - the kernel lacks the input chain)"
        fi
}

mount_bpffs() {
        if grep -q ' /sys/fs/bpf ' /proc/mounts 2>/dev/null; then
                note "bpffs is mounted" "PASS"
        elif mount -t bpf bpf /sys/fs/bpf 2>/dev/null; then
                note "bpffs is mounted" "PASS"
        else
                note "bpffs is mounted" "FAIL (the pin surface cannot live)"
        fi
}

arm_suspend_row() {
        # The survival battery's S3 gate (night-frontier-Z3): the
        # freeze/thaw row runs ONLY where the guest owns its own
        # power plane — the micro-VM legs, never a CI hypervisor
        # nobody controls. The init is the gate's authority: it
        # arms ZENMASS_SUSPEND only when the kernel's own power
        # surface carries a real S3 (the mem state listed AND an
        # RTC wake alarm — the battery's own wake source). A leg
        # without the surface stays unarmed and the row rides the
        # named note instead; the gate probing BEFORE the battery
        # is what makes the row's post-freeze probe a verdict: an
        # armed leg whose surface then vanishes is a red
        # contradiction, never a quiet skip.
        local state="/sys/power/state" wakealarm="/sys/class/rtc/rtc0/wakealarm"
        if grep -qw mem "$state" 2>/dev/null \
                && [ -w "$wakealarm" ]; then
                export ZENMASS_SUSPEND=1
                note "the S3 surface arms the suspend row" "PASS"
        else
                note "the S3 surface arms the suspend row" \
                        "FAIL (no mem state or no RTC wake alarm on this leg — the row rides the named note)"
        fi
}

install_payload() {
        # The install step: the payload lands at /usr/bin/zenictra the
        # way a release tarball lands it, the guest's own disk owning
        # the bytes.
        install -m 755 /opt/zenictra/zenictra /usr/bin/zenictra 2>/dev/null \
                && note "the payload installed at /usr/bin/zenictra" "PASS" \
                || note "the payload installed at /usr/bin/zenictra" "FAIL"
}

ensure_user() {
        if id -u zed >/dev/null 2>&1; then
                note "the real user (zed) exists" "PASS"
        else
                useradd -m -s /bin/bash zed 2>/dev/null \
                        && note "the real user (zed) exists" "PASS" \
                        || note "the real user (zed) exists" "FAIL"
        fi
        if id -nG zed 2>/dev/null | grep -qw input; then
                note "zed holds the no-input-group law" "FAIL (the `input` group is banned by contract)"
        else
                note "zed holds the no-input-group law" "PASS"
        fi
}

refusal_witness() {
        # The BELOW-FLOOR walk (the 6.6 floor law, witnessed live):
        # every verb refuses with the floor named, and the kernel
        # holds no pins afterwards. This is the leg the unit tests
        # cover with strings; here the REAL kernel of the leg carries
        # the verdict.
        local release; release="$(kernel_release)"
        note "the below-floor witness rides kernel ${release}" "PASS"
        local out rc
        out="$(/usr/bin/zenictra attach 2>&1)"; rc=$?
        if [ "$rc" != 0 ] && printf '%s' "$out" | grep -q "below the 6.6 minimum"; then
                note "attach refuses with the floor named" "PASS"
        else
                note "attach refuses with the floor named" \
                        "FAIL (rc=${rc}: $(printf '%s' "$out" | head -c 120))"
        fi
        for verb in on off status; do
                out="$(sudo -u zed /usr/bin/zenictra "$verb" 2>&1)"; rc=$?
                if [ "$rc" != 0 ]; then
                        note "$verb refuses on a below-floor kernel" "PASS"
                else
                        note "$verb refuses on a below-floor kernel" \
                                "FAIL (rc=0: $(printf '%s' "$out" | head -c 80))"
                fi
        done
        /usr/bin/zenictra detach >/dev/null 2>&1 || true
        if [ -d /sys/fs/bpf/zenictra ]; then
                note "the kernel holds no zenictra residue" "FAIL"
        else
                note "the kernel holds no zenictra residue" "PASS"
        fi
}

main() {
        mount_surfaces
        stage_modules
        make_uinput_node
        mount_bpffs
        install_payload
        ensure_user

        if [ ! -x /usr/bin/zenictra ]; then
                note "the battery can run" "FAIL (no payload - the walk below is assembly-dead)"
                echo "MASS-VERDICT: FAIL (the payload never landed)"
                guest_exit
                return
        fi

        local release; release="$(kernel_release)"
        if meets_floor "$release"; then
                note "kernel ${release} rides the FULL battery" "PASS"
                # The S3 gate rides the FULL lane only: the
                # below-floor refusal walk never spawns a player,
                # so the suspend row has nothing to survive.
                arm_suspend_row
                # The full chaos: the engine's own MASS rows ride the
                # serial console under the same contract. The battery
                # owns the seat, the metrics, the storm, and the
                # drain; its rc is the init's rc. ZENMASS_SUSPEND
                # rides the environment through the .sh door (the
                # export above is this shell's own; supermassive-
                # test.sh execs python3 with it inherited).
                /opt/zenictra/scripts/supermassive/supermassive-test.sh \
                        --full --binary /usr/bin/zenictra --user zed
                local engine_rc=$?
                if [ "$engine_rc" -eq 0 ] && [ "$FAILURES" -eq 0 ]; then
                        echo "MASS-VERDICT: PASS"
                        guest_exit
                        return 0
                fi
                echo "MASS-VERDICT: FAIL (engine rc=${engine_rc}, init failures=${FAILURES})"
                guest_exit
                return 1
        else
                note "kernel ${release} is below the 6.6 floor: the refusal witness walk" "PASS"
                refusal_witness
                if [ "$FAILURES" -eq 0 ]; then
                        echo "MASS-VERDICT: PASS (the below-floor refusal witness)"
                        guest_exit
                        return 0
                fi
                echo "MASS-VERDICT: FAIL (the refusal witness failed - the floor law broke)"
                guest_exit
                return 1
        fi
}

main
