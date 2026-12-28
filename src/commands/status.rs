// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! `zenictra status` — report the kernel state: the kernel's support
//! verdict, the pin set, the gate, and the player. Read-only; every
//! fact names its source.
//!
//! The shape is the zylaxion status family shape (night-masterclass-
//! elegance-1, the second session): the kernel row first — the same
//! four surfaces the attach pre-flight probes, re-probed read-only so
//! the report carries the support verdict even when nothing is
//! attached — then the tap row with the pin inventory's size, then the
//! control-plane facts, closed by the introspection row that names the
//! stock bpftool command a reader can run to check the report against
//! the kernel itself. No stats surface: the M2 contract keeps the
//! control map and the ring buffer as the only kernel state, and this
//! report invents none.

use aya::maps::{Array, Map, MapData};

use crate::ebpf::floor::{FloorVerdict, kernel_ceiling_verdict, kernel_floor_verdict};
use crate::ebpf::loader;
use crate::ebpf::loader::control;
use crate::ebpf::pin;
use crate::output::print_stdout_line;

/// Run the status verb. Returns the process exit code (0: attached;
/// 1: not attached or partial).
pub fn run() -> i32 {
    // The kernel row first (the zylaxion shape): the support verdict
    // over the same four surfaces attach probes, re-probed read-only.
    // A below-floor or locked-down kernel answers here even when
    // nothing is attached — the report says WHY before the tap row
    // says WHAT.
    print_stdout_line(&kernel_support_line(
        loader::kernel_release().as_deref(),
        loader::lockdown_blocks_bpf(),
        loader::bpffs_mounted(),
        vmlinux_btf_readable(),
    ));

    let complete = pin::all_pins_present();
    let partial = pin::any_pin_present();

    if !partial {
        print_stdout_line("tap: not attached (no pins — `sudo zenictra attach`)");
        return 1;
    }
    if !complete {
        print_stdout_line(
            "tap: PARTIAL — some pins are missing (a crashed attach? `sudo \
                  zenictra attach` self-heals by replanting)",
        );
        return 1;
    }

    print_stdout_line(&tap_attached_line());

    // The control plane facts, when the map opens for this user.
    match MapData::from_pin(pin::PIN_MAP_CONTROL) {
        Ok(data) => match Array::<MapData, u32>::try_from(Map::Array(data)) {
            Ok(control_map) => {
                match (
                    control_map.get(&control::ENABLED, 0),
                    control_map.get(&control::PLAYER_PID, 0),
                ) {
                    (Ok(gate), Ok(pid)) => {
                        print_stdout_line(&format!(
                            "gate: {}",
                            if gate == 1 { "on" } else { "off" }
                        ));
                        if pid > 0 {
                            let alive = crate::commands::player::pid_is_alive(pid);
                            print_stdout_line(&format!(
                                "player: pid {pid} ({})",
                                if alive { "running" } else { "stale slot" }
                            ));
                        } else {
                            print_stdout_line("player: none");
                        }
                    }
                    (Err(e), _) | (_, Err(e)) => {
                        print_stdout_line(&format!("control plane: unreadable ({e})"));
                    }
                }
            }
            Err(e) => print_stdout_line(&format!("control plane: not an array map ({e})")),
        },
        Err(e) => print_stdout_line(&format!(
            "control plane: not openable by this user ({e}) — the pins may be root-owned"
        )),
    }

    // The closer (the zylaxion introspection row): the stock bpftool
    // command that dumps the control map at its pinned path. The gate
    // and player rows above are map reads — this row hands the reader
    // the independent cross-check, printed instead of assumed.
    print_stdout_line(&introspection_line());
    0
}

/// The kernel support row (the zylaxion `kernel:` row, zenictra's own
/// honesty): the release the kernel names, plus the verdict over the
/// SAME four surfaces the attach pre-flight probes — the 6.6 floor
/// ([`crate::ebpf::floor`], the verified pure parse lane, never a
/// second floor here), lockdown, the bpffs mount, readable vmlinux
/// BTF.
///
/// `verified supported` is printed only when ALL FOUR hold; every
/// refusal names the first failing probe in the attach order, so the
/// row's words are exactly as wide as the probes behind them. Pure:
/// the probes run in [`run`], this function only classifies and words,
/// so the unit suite pins every verdict text.
pub(crate) fn kernel_support_line(
    release: Option<&str>,
    lockdown_blocks: bool,
    bpffs_mounted: bool,
    vmlinux_btf_readable: bool,
) -> String {
    let Some(release) = release else {
        return "kernel: unreadable (/proc/sys/kernel/osrelease — the 6.6 \
                floor cannot be verified)"
            .to_string();
    };
    if let Some(verdict) = kernel_floor_verdict(Some(release)) {
        return match verdict {
            FloorVerdict::TooOld { release } => {
                // night-cafe-5, the owner's cold refusal: the row
                // names the minimum and the lane, professional and
                // clean.
                format!(
                    "kernel: {release} (below the 6.6 LTS minimum — zenictra \
                     refuses to run here)"
                )
            }
            FloorVerdict::Unverifiable { detail } => {
                format!("kernel: {release} (unverifiable: {detail})")
            }
        };
    }
    // night-cafe-5: beyond the newest tested line, the row carries
    // the honest caution — never a refusal.
    if let Some(crate::ebpf::floor::CeilingVerdict::BeyondTested { release: seen }) =
        kernel_ceiling_verdict(Some(release))
    {
        return format!(
            "kernel: {seen} (beyond the newest tested line 7.4 — too latest, no \
             smooth-run promise; running with care, as tuned)"
        );
    }
    if lockdown_blocks {
        return format!("kernel: {release} (floor holds; lockdown blocks BPF program load)");
    }
    if !bpffs_mounted {
        return format!("kernel: {release} (bpffs is not mounted at /sys/fs/bpf)");
    }
    if !vmlinux_btf_readable {
        return format!(
            "kernel: {release} (vmlinux BTF is not readable — the fentry lane needs it)"
        );
    }
    format!("kernel: {release} (verified supported)")
}

/// The attached tap row (the zylaxion shape): the attach point plus
/// the pin inventory's size under the pin directory. The count reads
/// [`pin::ALL_PINS`] — the inventory is the single source of truth,
/// so the printed number cannot drift from the pin set the loader
/// plants and the tests pin.
pub(crate) fn tap_attached_line() -> String {
    format!(
        "tap: attached via fentry:input_event ({} pins under {})",
        pin::ALL_PINS.len(),
        pin::PIN_DIR
    )
}

/// The introspection closer (the zylaxion row): the stock bpftool
/// command that dumps the control map at its pinned path — the same
/// instrument the docs name, aimed at the exact path the loader
/// plants.
pub(crate) fn introspection_line() -> String {
    format!(
        "introspection: bpftool map dump pinned {}",
        pin::PIN_MAP_CONTROL
    )
}

/// Readable vmlinux BTF probe (the loader's attach-time check, the
/// cheap read-only form): the fentry lane resolves its attach target
/// from `/sys/kernel/btf/vmlinux`, and the loader parses that file in
/// full at attach — status answers the same fact from the kernel's own
/// access check, no parse, no root. Unreadable reads as NOT verified:
/// the safe direction, the floor's own posture.
///
/// `pub(crate)`: the doctor reuses this SAME probe
/// (night-masterzen-1) so the two surfaces cannot drift on the fact.
pub(crate) fn vmlinux_btf_readable() -> bool {
    nix::unistd::access("/sys/kernel/btf/vmlinux", nix::unistd::AccessFlags::R_OK).is_ok()
}

#[cfg(test)]
#[path = "../../test/commands/status_tests.rs"]
mod tests;
