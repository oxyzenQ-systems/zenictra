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
fn the_full_scope_letters_ride_the_rebind_lane() {
    // While editing in the FULL scope (the desktop cadence's dual
    // door, night-cybergym-4's separation law), a letter's down
    // half is the rebind lane (the owner's law: press `b` while a
    // bubble is selected and that bubble becomes `b`); the up half
    // and autorepeat stay silent — no injection, no held mutation,
    // no phantom release.
    assert_eq!(lane_for(false, true, true, true, 1, false), KeyLane::Rebind);
    assert_eq!(lane_for(false, true, true, true, 0, false), KeyLane::Silent);
    assert_eq!(
        lane_for(false, true, true, true, 2, false),
        KeyLane::Silent,
        "autorepeat never rebinds — one press, one rebind"
    );
}

#[test]
fn the_float_scope_keeps_the_keyboard_silent() {
    // night-cybergym-4, the separation law's own half: the FLOAT
    // scope (the setup-float-position door, the desktop gesture)
    // never arms the rebind lane — a game key pressed while the
    // owner positions bubbles is SILENCE, never a rebind, never an
    // injection (the edit mode's old crossfire, closed by the two
    // doors).
    assert_eq!(
        lane_for(false, true, false, true, 1, false),
        KeyLane::Silent,
        "the float door's down half never rebinds"
    );
    assert_eq!(
        lane_for(false, true, false, true, 0, false),
        KeyLane::Silent,
        "the float door's up half stays silent"
    );
    assert_eq!(
        lane_for(false, true, false, true, 2, false),
        KeyLane::Silent,
        "autorepeat stays the silence it always was"
    );
    // The edit mode's silence is the EDIT fact, not the domain's:
    // a non-domain key stays the drift mark wherever the mode
    // stands.
    assert_eq!(
        lane_for(false, true, false, false, 1, false),
        KeyLane::Drift
    );
}

#[test]
fn the_play_mode_keeps_the_injection_lane() {
    assert_eq!(
        lane_for(false, false, false, true, 0, false),
        KeyLane::Inject
    );
    assert_eq!(
        lane_for(false, false, false, true, 1, false),
        KeyLane::Inject
    );
    assert_eq!(
        lane_for(false, false, false, true, 2, false),
        KeyLane::Silent,
        "autorepeat dies in the classifier, as it dies in the filter"
    );
}

#[test]
fn the_edit_toggle_rides_the_overlay_lanes_not_a_signal() {
    // night-masterzen-1: the terminal verb is retired with its bell —
    // the wake lane's only content is the termination family and
    // off's SIGUSR1 bell, and the edit mode's entries are the
    // overlay's own lanes (the console's settings window, the ring
    // gesture). SIGUSR2 rides the wake pipe no more: a SIGUSR2 byte
    // is neither a termination nor a toggle — the loop falls through
    // to the control-map verdict, which is the honest reading of a
    // signal the player no longer owns.
    assert!(
        !wake_is_termination(&[libc::SIGUSR2 as u8]),
        "the retired edit bell never terminates the player"
    );
    assert!(
        wake_is_termination(&[libc::SIGINT as u8]),
        "the termination family stays untouched"
    );
}

#[test]
fn an_observed_domain_stranger_is_the_drift_mark() {
    assert_eq!(
        lane_for(false, false, false, false, 1, false),
        KeyLane::Drift
    );
    assert_eq!(
        lane_for(false, true, false, false, 0, false),
        KeyLane::Drift
    );
}

#[test]
fn the_armed_edit_key_row_owns_the_keyboard() {
    // night-cybergym-5: while an edit-key row stands armed (the
    // window open), a domain key's DOWN half is the typed-input
    // lane in either mode — the typing owns the keyboard; the up
    // half and autorepeat stay silent (one stroke, one key). The
    // armed fact outranks the inject lane (play mode) and the
    // rebind lane (the edit mode's armed scopes) alike.
    assert_eq!(
        lane_for(true, false, false, true, 1, false),
        KeyLane::EditInput,
        "an armed row in play mode takes the typing over the injection"
    );
    assert_eq!(
        lane_for(true, true, true, true, 1, false),
        KeyLane::EditInput,
        "an armed row in the edit mode takes the typing over the rebind"
    );
    assert_eq!(
        lane_for(true, false, false, true, 0, false),
        KeyLane::Silent,
        "the typed stroke's up half stays silent"
    );
    assert_eq!(
        lane_for(true, false, false, true, 2, false),
        KeyLane::Silent,
        "autorepeat never types — one stroke, one key"
    );
    // A non-domain key stays the drift mark even mid-typing (the
    // filter never admits it, the classifier never lies about it).
    assert_eq!(
        lane_for(true, false, false, false, 1, false),
        KeyLane::Drift
    );
}

#[test]
fn the_held_release_rides_the_injection_lane_whatever_owns_the_keyboard() {
    // night-cybergym-8, the anti-tornado class's key half: the UP
    // half of a key whose finger is still down (a held touch on its
    // slot, or a held arrow) ALWAYS lifts — the lane that owns the
    // keyboard (the armed edit row, the edit mode's silence, the
    // rebind) may own every NEW stroke, but it never inherits a
    // held finger. The owner's live report traced to this swallow:
    // a gate key held while the set-master form armed, its release
    // eaten by the typed-input lane, the ghost contact pinning the
    // compositor's cursor at the bubble's position and fighting the
    // physical mouse — the tornado.
    // The typing lane's own up-half stays silent for an UNHELD
    // stroke (a typed press is one stroke):
    assert_eq!(
        lane_for(true, false, false, true, 0, false),
        KeyLane::Silent,
        "an unheld stroke's up half stays the typing lane's silence"
    );
    // But a HELD key's release lifts, through every lane that could
    // own the keyboard:
    assert_eq!(
        lane_for(true, false, false, true, 0, true),
        KeyLane::Inject,
        "the armed row never inherits a held finger"
    );
    assert_eq!(
        lane_for(false, true, true, true, 0, true),
        KeyLane::Inject,
        "the rebind scope never inherits a held finger"
    );
    assert_eq!(
        lane_for(false, true, false, true, 0, true),
        KeyLane::Inject,
        "the FLOAT scope's silence never inherits a held finger"
    );
    // The down half never rides the held fact (it is the inject
    // lane's own press; the typing lane still owns a fresh stroke):
    assert_eq!(
        lane_for(true, false, false, true, 1, true),
        KeyLane::EditInput,
        "a held touch does not steal the armed row's down half"
    );
    assert_eq!(
        lane_for(false, true, true, true, 1, true),
        KeyLane::Rebind,
        "a held touch does not steal the rebind's down half"
    );
}

#[test]
fn the_setting_ledger_names_every_change_old_to_new() {
    // night-cybergym-12, the honest ledger: the owner changed the
    // oxyzenQ-77ADC profile from the sheet and the terminal said nothing
    // ("verbose bohong"). The pure diff names every field that moved —
    // the engine above all, with both spin tails — and nothing when
    // nothing moved.
    use crate::settings::{AdcEngine, AdcOpening, AdcStyle, Settings};
    // The engine line's spin-tail words read the LIVE tail since
    // night-frontier-Z14 (the adaptive side rides the boot
    // calibration cache) — the whole window holds the test-wide
    // guard, the same law every tail-value assertion carries.
    let _guard = crate::inject::spin_tail_guard().lock().unwrap();
    let old = Settings::default();
    assert!(
        setting_changes(&old, &old).is_empty(),
        "an unchanged snapshot prints nothing"
    );
    let mut new = old.clone();
    new.engine = AdcEngine::LowLatency;
    new.style = AdcStyle::Hexagon;
    new.opening = AdcOpening::BlackholeBirth;
    new.size_px = 56;
    new.opacity = 0.9;
    let lines = setting_changes(&old, &new);
    assert_eq!(lines.len(), 5, "one line a changed field: {lines:?}");
    assert!(
        lines
            .iter()
            .any(|l| l.contains("engine adaptive -> low-latency")),
        "the engine change is named: {lines:?}"
    );
    assert!(
        lines.iter().any(|l| l.contains("200 us -> 600 us")),
        "both spin tails ride the engine line: {lines:?}"
    );
    assert!(
        lines.iter().any(|l| l.contains("style oQs -> hexagon")),
        "the style change is named: {lines:?}"
    );
    assert!(
        lines
            .iter()
            .any(|l| l.contains("opening oQs -> blackhole-birth")),
        "the opening change is named: {lines:?}"
    );
    assert!(
        lines.iter().any(|l| l.contains("size 48 px -> 56 px")),
        "the size change is named: {lines:?}"
    );
    assert!(
        lines.iter().any(|l| l.contains("fade 1.0 -> 0.9")),
        "the fade change is named: {lines:?}"
    );
}
