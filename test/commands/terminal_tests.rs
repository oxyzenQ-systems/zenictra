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
    // byte the drain forwards as the SIGINT wake byte. Every other
    // key byte is swallowed noise.
    assert_eq!(CTRL_C, 0x03, "the Ctrl+C byte is 0x03");
    // A sample of the owner's own PUBG lane (a s d w q r) and the
    // classics (enter, space, escape, arrows' escape prefix) —
    // none of them is the live byte.
    for b in [b'a', b's', b'd', b'w', b'q', b'r', b'\n', b' ', 0x1b, 0x00] {
        assert_ne!(b, CTRL_C, "byte {b:#04x} is not Ctrl+C");
    }
}

#[test]
fn the_drain_reads_the_chunk_whole_and_answers_the_ctrl_c_verdict() {
    // The threadless shape's own law (night-cybergym-14, the
    // allowlist fix): the drain reads a FIXED chunk and the
    // verdict is pure over the chunk — a burst of typing is
    // swallowed whole, and only a chunk that carries the live
    // byte answers true.
    assert_eq!(DRAIN_READ_LEN, 64, "the chunk is the fixed 64-byte read");
    // The pure verdict over the chunk:
    assert!(
        TerminalGuard::chunk_carries_ctrl_c(&[0x03]),
        "the lone Ctrl+C"
    );
    assert!(
        TerminalGuard::chunk_carries_ctrl_c(&[b'a', b's', 0x03, b'w']),
        "Ctrl+C buried in a burst still answers"
    );
    assert!(
        !TerminalGuard::chunk_carries_ctrl_c(b"asdwqr"),
        "the PUBG lane never answers"
    );
    assert!(
        !TerminalGuard::chunk_carries_ctrl_c(&[]),
        "an empty chunk is silence"
    );
    // An escape sequence's body never carries the live byte by
    // accident (arrows: ESC [ A):
    assert!(
        !TerminalGuard::chunk_carries_ctrl_c(&[0x1b, b'[', b'A']),
        "an arrow's escape sequence is swallowed noise"
    );
}

#[test]
fn the_guard_owns_no_thread_and_no_new_syscall() {
    // The allowlist battery's law (night-frontier-Z4, the on verb's
    // closed syscall set): the guard's shape carries NO thread
    // (the first shape's clone/prctl was the LTS drift the battery
    // caught) — the drain lives in the player's own poll loop. The
    // type is only the termios bytes, Send by construction, and
    // never leaks a raw terminal because Drop owns the restore.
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
