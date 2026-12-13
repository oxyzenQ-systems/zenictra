// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR Commercial

//! `zenictra on` — open the gate and run the player in the foreground
//! (the M0 shape: the player lives only while `on` runs).
//!
//! The start order is the contract: the control map, the foreign-
//! player check, the Wayland bubble, and the ring buffer all open
//! BEFORE the gate flips — a player that fails to start never leaves
//! the gate open (the exit path always cleans the gate, the task's
//! own acceptance criterion). The bubble is a hard requirement here:
//! the bubble IS the M0 product renderer, and a session without a
//! Wayland compositor cannot host it — the honest refusal names that.
//!
//! A foreign live player refuses the verb (one player at a time; the
//! replacement lane is `off` first). A stale pid slot (a crashed
//! player) is taken over.

use aya::maps::{Map, MapData, RingBuf};

use super::off::open_control_array;
use super::player;
use crate::ebpf::loader::control;
use crate::ebpf::pin;
use crate::overlay::bubble::Bubble;

/// Open the pinned events ring buffer (the player's event stream).
fn open_events_ring() -> Result<RingBuf<MapData>, String> {
    let data = MapData::from_pin(pin::PIN_MAP_EVENTS)
        .map_err(|e| format!("cannot open the pinned events ring buffer: {e}"))?;
    let owned = Map::RingBuf(data);
    RingBuf::try_from(owned).map_err(|e| format!("the pinned events map is not a ring buffer: {e}"))
}

/// Run the on verb. Returns the process exit code.
pub fn run() -> i32 {
    // 1. The control plane: refuse honestly when the tap is not
    //    attached, before anything else happens.
    let mut control = match open_control_array() {
        Ok(map) => map,
        Err(e) => {
            eprintln!("zenictra: {e}");
            return 1;
        }
    };

    // 2. One player at a time. A live foreign pid refuses the verb; a
    //    stale one (a crashed player) is taken over.
    let my_pid = nix::unistd::getpid();
    let my_pid_u32 = u32::try_from(my_pid.as_raw()).unwrap_or(0);
    match control.get(&control::PLAYER_PID, 0) {
        Ok(pid) if pid > 0 => {
            if pid == my_pid_u32 {
                // Impossible (we did not write it yet) — but the
                // honest branch names it rather than unwrapping.
                eprintln!("zenictra: the pid slot already holds this process");
                return 1;
            }
            if player::pid_is_alive(pid) {
                eprintln!(
                    "zenictra: a player is already running (pid {pid}) — run `zenictra off` \
                     first"
                );
                return 1;
            }
            eprintln!("zenictra: taking over a stale player slot (pid {pid} is gone)");
        }
        Ok(_) => {}
        Err(e) => {
            eprintln!("zenictra: the player pid slot is unreadable: {e}");
            return 1;
        }
    }

    // 3. The bubble: the M0 renderer, opened BEFORE the gate flips
    //    (a player that cannot render never opens the gate).
    let mut bubble = match Bubble::connect() {
        Ok(bubble) => bubble,
        Err(e) => {
            eprintln!("zenictra: the Wayland bubble cannot start: {e}");
            return 1;
        }
    };

    // 4. The ring opens BEFORE the gate flips too (fail-before-start:
    //    a player that cannot read events never opens the gate).
    let mut events = match open_events_ring() {
        Ok(ring) => ring,
        Err(e) => {
            eprintln!("zenictra: {e}");
            return 1;
        }
    };

    // 5. Open the gate and register this process. The writes are
    //    ordered: the pid first, then the gate — a window where the
    //    gate is open but the pid slot is empty would leave `off`
    //    without a bell. From this point on, EVERY exit path cleans
    //    the gate.
    if let Err(e) = control.set(control::PLAYER_PID, &my_pid_u32, 0) {
        eprintln!("zenictra: registering the player pid failed: {e} — the gate stays closed");
        return 1;
    }
    let one: u32 = 1;
    if let Err(e) = control.set(control::ENABLED, &one, 0) {
        eprintln!("zenictra: opening the gate failed: {e}");
        // The pid write is ours — undo it.
        let zero: u32 = 0;
        let _ = control.set(control::PLAYER_PID, &zero, 0);
        return 1;
    }

    println!(
        "gate: on — the bubble renders observed letters (F8 hides it; Ctrl+C or `off` \
         stops the player)"
    );
    let reason = player::run(&mut control, &mut events, &mut bubble, my_pid_u32);

    // 6. The cleanup lane: the gate closes and the pid slot clears on
    //    EVERY exit path — signal, `off` from another terminal, a
    //    player failure, or the display server going away. Idempotent
    //    writes: another verb may have written the same zeros already.
    let zero: u32 = 0;
    if let Err(e) = control.set(control::ENABLED, &zero, 0) {
        eprintln!(
            "zenictra: WARNING: closing the gate on exit failed: {e} — run `zenictra off` \
             by hand"
        );
    }
    if let Ok(pid) = control.get(&control::PLAYER_PID, 0)
        && pid == my_pid_u32
        && control.set(control::PLAYER_PID, &zero, 0).is_err()
    {
        eprintln!(
            "zenictra: WARNING: clearing the player pid slot failed — the next `on` \
             handles the stale slot"
        );
    }

    println!("\nzenictra: player stopped ({reason}) — gate off");
    0
}
