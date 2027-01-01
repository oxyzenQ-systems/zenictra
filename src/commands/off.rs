// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! `zenictra off` — close the gate, idempotently, and wake the player
//! so it exits on its own cleanup lane.

use aya::maps::{Array, Map, MapData};

use crate::ebpf::loader::control;
use crate::ebpf::pin;

/// Open the pinned control map (an owned handle; every verb that
/// needs the control plane opens its own).
pub(crate) fn open_control_array() -> Result<Array<MapData, u32>, String> {
    let data = MapData::from_pin(pin::PIN_MAP_CONTROL).map_err(|e| {
        format!(
            "cannot open the pinned control map (is the tap attached? `sudo zenictra \
             attach`): {e}"
        )
    })?;
    let owned = Map::Array(data);
    Array::try_from(owned).map_err(|e| format!("the pinned control map is not an array: {e}"))
}

/// Run the off verb. Returns the process exit code.
pub fn run() -> i32 {
    let mut control = match open_control_array() {
        Ok(map) => map,
        Err(e) => {
            crate::output::error(e);
            return 1;
        }
    };

    // Close the gate. Idempotent by construction: writing 0 over 0 is
    // the same write, and the kernel gate reads ONLY this slot.
    let zero: u32 = 0;
    if let Err(e) = control.set(control::ENABLED, &zero, 0) {
        crate::output::warning(format!(
            "closing the gate failed: {e} — the pins may not be writable \
                   (is this the user the pins were handed to?)"
        ));
        return 1;
    }

    // Wake the player: `off` is the player's shutdown signal. The pid
    // slot names the process; the signal tells it to look at the gate
    // (the map — still the only authority; the signal is only the
    // bell).
    match control.get(&control::PLAYER_PID, 0) {
        Ok(pid) if pid > 0 => {
            let pid = nix::unistd::Pid::from_raw(pid as i32);
            // kill(pid, SIGUSR1): the wake signal. A dead pid answers
            // ESRCH — the stale-slot case, already handled by the
            // zero write above; the message stays honest.
            match nix::sys::signal::kill(pid, Some(nix::sys::signal::SIGUSR1)) {
                Ok(()) => {
                    println!("gate: off (player {} woken — it exits on its own)", pid);
                }
                Err(nix::errno::Errno::ESRCH) => {
                    println!("gate: off (stale player pid {} — nothing to wake)", pid);
                }
                Err(e) => {
                    // The gate IS closed — the player just did not get
                    // the bell. Honest reporting, not a failure of
                    // the verb.
                    println!(
                        "gate: off (waking player {pid} failed: {e} — it still exits on \
                         Ctrl+C)"
                    );
                }
            }
        }
        Ok(_) => {
            println!("gate: off (no player running)");
        }
        Err(e) => {
            println!("gate: off (player pid unreadable: {e})");
        }
    }
    0
}
