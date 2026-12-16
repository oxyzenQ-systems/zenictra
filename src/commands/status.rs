// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! `zenictra status` — report the kernel state: the pin set, the
//! gate, and the player. Read-only; every fact names its source.

use aya::maps::{Array, Map, MapData};

use crate::ebpf::loader::control;
use crate::ebpf::pin;

/// Run the status verb. Returns the process exit code (0: attached;
/// 1: not attached or partial).
pub fn run() -> i32 {
    let complete = pin::all_pins_present();
    let partial = pin::any_pin_present();

    if !partial {
        println!("tap: not attached (no pins — `sudo zenictra attach`)");
        return 1;
    }
    if !complete {
        println!(
            "tap: PARTIAL — some pins are missing (a crashed attach? `sudo \
                  zenictra attach` self-heals by replanting)"
        );
        return 1;
    }

    println!("tap: attached (fentry:input_event; pins: {})", pin::PIN_DIR);

    // The control plane facts, when the map opens for this user.
    match MapData::from_pin(pin::PIN_MAP_CONTROL) {
        Ok(data) => match Array::<MapData, u32>::try_from(Map::Array(data)) {
            Ok(control_map) => {
                match (
                    control_map.get(&control::ENABLED, 0),
                    control_map.get(&control::PLAYER_PID, 0),
                ) {
                    (Ok(gate), Ok(pid)) => {
                        println!("gate: {}", if gate == 1 { "on" } else { "off" });
                        if pid > 0 {
                            let alive = crate::commands::player::pid_is_alive(pid);
                            println!(
                                "player: pid {pid} ({})",
                                if alive { "running" } else { "stale slot" }
                            );
                        } else {
                            println!("player: none");
                        }
                    }
                    (Err(e), _) | (_, Err(e)) => {
                        println!("control plane: unreadable ({e})");
                    }
                }
            }
            Err(e) => println!("control plane: not an array map ({e})"),
        },
        Err(e) => {
            println!("control plane: not openable by this user ({e}) — the pins may be root-owned")
        }
    }
    0
}
