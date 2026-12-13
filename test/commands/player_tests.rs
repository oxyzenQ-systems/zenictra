// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR Commercial

// Tests for the player's pure decision core (src/commands/player.rs).

use super::*;

#[test]
fn a_closed_gate_ends_the_player() {
    assert_eq!(exit_verdict(0, 42, 42), Some(ExitReason::GateClosed));
    assert_eq!(
        exit_verdict(2, 42, 42),
        Some(ExitReason::GateClosed),
        "anything but 1 is off"
    );
}

#[test]
fn a_replaced_player_exits() {
    assert_eq!(exit_verdict(1, 4711, 42), Some(ExitReason::Replaced));
}

#[test]
fn an_open_gate_with_our_own_pid_keeps_playing() {
    assert_eq!(exit_verdict(1, 42, 42), None);
}

// The miri admission law (scripts/lib/miri.sh): this test probes the
// process table through kill(2) - a foreign libc function the
// interpreter cannot run. It keeps running natively in every other
// lane (ci.yml's cargo test owns the verdict there).
#[test]
#[cfg_attr(
    miri,
    ignore = "calls the foreign libc kill(2) - not interpretable under miri"
)]
fn this_process_is_alive_and_pid_zero_is_not() {
    let me = std::process::id();
    assert!(pid_is_alive(me));
    assert!(!pid_is_alive(0), "pid 0 (the scheduler) is not a player");
    // A pid far above the process table's ceiling is not alive; if it
    // somehow is, it is definitely not ours — the probe answers the
    // process-table question either way.
    assert!(!pid_is_alive(4_000_000_000));
}
