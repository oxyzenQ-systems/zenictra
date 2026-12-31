// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The labeled lane's shape, pinned byte for byte (night-cybermaster-6,
//! the third read): `error: <message>` and `! <message>` lead the
//! line with nothing before them — the reference's grammar, the GNU
//! program-name prefix retired.

use super::*;

#[test]
fn mono_error_is_the_bare_label() {
    let out = render_labeled("error:", ERROR_BOLD_OPEN, ERROR_OPEN, "boom", false);
    assert_eq!(out, "error: boom");
}

#[test]
fn mono_warning_is_the_bang() {
    let out = render_labeled("!", WARN_BOLD_OPEN, WARN_OPEN, "careful", false);
    assert_eq!(out, "! careful");
}

#[test]
fn no_line_carries_the_retired_program_name_prefix() {
    for label in ["error:", "!"] {
        let out = render_labeled(label, ERROR_BOLD_OPEN, ERROR_OPEN, "a\nb", false);
        for line in out.lines() {
            assert!(!line.starts_with("zenictra: "), "{line}");
        }
    }
}

#[test]
fn mono_multiline_body_stays_plain() {
    let out = render_labeled(
        "error:",
        ERROR_BOLD_OPEN,
        ERROR_OPEN,
        "first\nsecond",
        false,
    );
    assert_eq!(out, "error: first\nsecond");
}

#[test]
fn colored_error_is_a_bold_label_and_a_red_body() {
    let out = render_labeled("error:", ERROR_BOLD_OPEN, ERROR_OPEN, "boom", true);
    assert_eq!(
        out,
        format!("{ERROR_BOLD_OPEN}error:{RESET} {ERROR_OPEN}boom{RESET}")
    );
}

#[test]
fn colored_warning_is_a_bold_bang_and_a_yellow_body() {
    let out = render_labeled("!", WARN_BOLD_OPEN, WARN_OPEN, "careful", true);
    assert_eq!(
        out,
        format!("{WARN_BOLD_OPEN}!{RESET} {WARN_OPEN}careful{RESET}")
    );
}

#[test]
fn colored_suggestion_lines_ride_the_calm_tier() {
    let out = render_labeled(
        "error:",
        ERROR_BOLD_OPEN,
        ERROR_OPEN,
        "broken\ntip: run it again",
        true,
    );
    let mut lines = out.split('\n');
    let _ = lines.next();
    assert_eq!(
        lines.next(),
        Some(format!("{GREY_OPEN}tip: run it again{RESET}").as_str())
    );
}

#[test]
fn colored_runnable_tip_rides_the_green_tier() {
    let msg = "no tap\ntip: run 'zenictra attach' first";
    let out = render_labeled("error:", ERROR_BOLD_OPEN, ERROR_OPEN, msg, true);
    assert!(out.contains(&format!("{OK_OPEN}tip: run 'zenictra attach' first{RESET}")));
}
