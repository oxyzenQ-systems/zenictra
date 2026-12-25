// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

// Tests for the foreground terminal guard (src/commands/terminal.rs).

use super::*;
use std::io::IsTerminal as _;

#[test]
fn only_a_tty_stdin_gets_the_guard() {
    // The decision's own law: a piped or redirected stdin (the
    // proof batteries, the CI runners) is a no-op lane — the guard
    // never changes a terminal it does not own; a real TTY stdin
    // (the owner's foreground run) engages.
    assert!(guard_engages(true), "a TTY stdin engages the guard");
    assert!(!guard_engages(false), "a non-TTY stdin is a no-op");
}

#[test]
fn ctrl_c_is_the_one_live_byte() {
    // The raw-mode law: 0x03 is Ctrl+C with ISIG off — the one
    // byte the drain forwards as SIGINT. Every other key byte is
    // swallowed noise.
    assert_eq!(CTRL_C, 0x03, "the Ctrl+C byte is 0x03");
    // A sample of the owner's own PUBG lane (a s d w q r) and the
    // classics (enter, space, escape, arrows' escape prefix) —
    // none of them is the live byte.
    for b in [b'a', b's', b'd', b'w', b'q', b'r', b'\n', b' ', 0x1b, 0x00] {
        assert_ne!(b, CTRL_C, "byte {b:#04x} is not Ctrl+C");
    }
}

#[test]
fn the_guard_is_the_only_owner_of_the_raw_switch() {
    // The guard's shape is a drop-restored session: the unit law
    // pins the design (engage on a TTY, restore on drop, no-op
    // otherwise) without touching a real terminal — the real TTY
    // lane is the proof battery's job (pr_window's SIGINT rows
    // exercise the foreground path).
    // The type exists, is Send by construction (the thread handle
    // and the termios bytes), and never leaks a raw terminal
    // because Drop owns the restore.
    fn assert_send<T: Send>() {}
    assert_send::<TerminalGuard>();
}

// The miri admission law (scripts/lib/miri.sh): the engage lane
// calls tcgetattr/tcsetattr on real terminals — foreign libc the
// interpreter cannot run. The pure decision pins above stay
// interpreted; the real-device lane runs natively (ci.yml).
#[test]
#[cfg_attr(
    miri,
    ignore = "calls foreign libc termios - not interpretable under miri"
)]
fn engage_on_a_pipe_is_a_noop() {
    // A non-TTY stdin must answer None — this test's own stdin
    // under cargo test is the harness' pipe, not a terminal.
    // (Under `cargo test` directly the stdin is whatever the
    // harness inherited; the assertion only holds on a pipe, so
    // the test probes the decision through the same gate the
    // guard reads.)
    let engaged = TerminalGuard::engage();
    if std::io::stdin().is_terminal() {
        // A human ran cargo test in a terminal — the guard engaged
        // for real; drop it and the terminal is restored.
        assert!(engaged.is_some(), "a TTY stdin engages");
    } else {
        assert!(engaged.is_none(), "a piped stdin is a no-op");
    }
}
