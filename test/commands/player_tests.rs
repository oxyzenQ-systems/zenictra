// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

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

#[test]
fn the_termination_signals_exit_outright() {
    // Ctrl+C's lane (night-masterclass-4): SIGINT and SIGTERM exit
    // regardless of the control map — the terminal's own stop must
    // never depend on it. The old anonymous byte read the map alone
    // after every wake; for SIGINT the map still held gate=1 and our
    // own pid, the verdict answered None, and Ctrl+C exited nothing.
    assert!(
        wake_is_termination(&[libc::SIGINT as u8]),
        "SIGINT terminates outright"
    );
    assert!(
        wake_is_termination(&[libc::SIGTERM as u8]),
        "SIGTERM terminates outright"
    );
    assert!(
        wake_is_termination(&[libc::SIGUSR1 as u8, libc::SIGINT as u8]),
        "a SIGINT queued behind off's bell still terminates"
    );
    assert!(
        !wake_is_termination(&[libc::SIGUSR1 as u8]),
        "off's bell alone is only a bell — the map is the authority"
    );
    assert!(!wake_is_termination(&[]), "an empty wake is spurious");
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

// The lane classifier (night-edit-lane-1, then night-masterclass-1):
// one pure decision the handler routes through — pinned here so the
// crossfire laws cannot regress.

#[test]
fn the_edit_mode_letters_ride_the_rebind_lane() {
    // While editing, a letter's down half is the rebind lane (the
    // owner's law: press `b` while a bubble is selected and that
    // bubble becomes `b`); the up half and autorepeat stay silent —
    // no injection, no held mutation, no phantom release.
    assert_eq!(lane_for(true, true, 1), KeyLane::Rebind);
    assert_eq!(lane_for(true, true, 0), KeyLane::Silent);
    assert_eq!(
        lane_for(true, true, 2),
        KeyLane::Silent,
        "autorepeat never rebinds — one press, one rebind"
    );
}

#[test]
fn the_play_mode_keeps_the_injection_lane() {
    assert_eq!(lane_for(false, true, 0), KeyLane::Inject);
    assert_eq!(lane_for(false, true, 1), KeyLane::Inject);
    assert_eq!(
        lane_for(false, true, 2),
        KeyLane::Silent,
        "autorepeat dies in the classifier, as it dies in the filter"
    );
}

#[test]
fn the_edit_toggle_rides_the_terminal_lane_not_a_key() {
    // night-masterclass-5: F1 left the tap's domain (it collided
    // with every app that owns it — browsers open their help first),
    // so `zenictra edit` rings SIGUSR2 and the player toggles the
    // mode itself. The classifier no longer carries a toggle lane;
    // the wake byte is the bell, pinned here beside its family.
    assert!(
        wake_is_edit_toggle(&[libc::SIGUSR2 as u8]),
        "the SIGUSR2 bell toggles the edit mode"
    );
    assert!(
        !wake_is_edit_toggle(&[libc::SIGUSR1 as u8]),
        "off's bell never toggles the edit mode"
    );
    assert!(!wake_is_edit_toggle(&[]), "an empty wake toggles nothing");
    // The termination family stays untouched: a SIGINT queued with
    // the edit bell still terminates (the terminal's own stop wins).
    assert!(wake_is_termination(&[
        libc::SIGUSR2 as u8,
        libc::SIGINT as u8
    ]));
}

#[test]
fn an_observed_domain_stranger_is_the_drift_mark() {
    assert_eq!(lane_for(false, false, 1), KeyLane::Drift);
    assert_eq!(lane_for(true, false, 0), KeyLane::Drift);
}
