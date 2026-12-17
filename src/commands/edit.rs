// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! `zenictra edit` — toggle the live player's edit mode from the
//! terminal.
//!
//! The owner's night-masterclass-5 law: the edit mode left the
//! keyboard. F1 collided with every app that owns it — browsers open
//! their help on it first — so the lane moved to a terminal verb:
//! `zenictra edit` once enters the edit mode (the green selection
//! rings, the bubbles' own boxes take the input), `zenictra edit`
//! again saves the session (drops and rebinds persist) and returns
//! to play. The verb never touches the gate — the player stays live
//! the whole time; SIGUSR2 is the bell and the PLAYER owns the
//! toggle, exactly the shape `off` rides with SIGUSR1.
//!
//! Same-binary contract (like `off`): the verb and the player come
//! from one build, so the player always holds the SIGUSR2 handler.

use crate::commands::off::open_control_array;
use crate::ebpf::loader::control;

/// Run the edit verb. Returns the process exit code.
pub fn run() -> i32 {
    let control = match open_control_array() {
        Ok(map) => map,
        Err(e) => {
            eprintln!("zenictra: {e}");
            return 1;
        }
    };

    // The honest preconditions: the gate must be open and the pid
    // slot must name a live player — the verb rings the player's
    // bell, and with no player there is nothing to toggle.
    let gate = match control.get(&control::ENABLED, 0) {
        Ok(gate) => gate,
        Err(e) => {
            eprintln!("zenictra: the gate slot is unreadable: {e}");
            return 1;
        }
    };
    if gate != 1 {
        println!("edit: no live player — `zenictra on` first (the gate is off)");
        return 0;
    }
    let pid = match control.get(&control::PLAYER_PID, 0) {
        Ok(pid) if pid > 0 => pid,
        Ok(_) => {
            println!("edit: no live player — `zenictra on` first (the pid slot is empty)");
            return 0;
        }
        Err(e) => {
            eprintln!("edit: the player pid is unreadable: {e}");
            return 1;
        }
    };

    // kill(pid, SIGUSR2): the edit bell. The player toggles its own
    // mode and prints its own banner (the mode marker rides the
    // player's stdout, where the proof battery's marker reader
    // already waits).
    let pid = nix::unistd::Pid::from_raw(pid as i32);
    match nix::sys::signal::kill(pid, Some(nix::sys::signal::SIGUSR2)) {
        Ok(()) => {
            println!(
                "edit: the live player toggles its edit mode — `zenictra edit` again \
                 saves and returns to play"
            );
            0
        }
        Err(nix::errno::Errno::ESRCH) => {
            println!("edit: stale player pid {pid} — nothing to toggle");
            0
        }
        Err(e) => {
            eprintln!("edit: waking player {pid} failed: {e}");
            1
        }
    }
}
