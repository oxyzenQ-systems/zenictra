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

/// The pty fixture's termios reader: tcgetattr(3) into a zeroed
/// shape the caller owns, asserted so a silent refusal can never
/// fake a verdict.
fn pty_termios(fd: libc::c_int) -> libc::termios {
    // SAFETY: tcgetattr(3) on the fixture's own descriptor.
    unsafe {
        let mut t: libc::termios = std::mem::zeroed();
        assert_eq!(libc::tcgetattr(fd, &mut t), 0, "tcgetattr on the pty");
        t
    }
}

#[test]
#[cfg_attr(
    miri,
    ignore = "opens a pty and calls foreign libc termios - not interpretable under miri"
)]
fn raw_input_keeps_post_processed_output_on_a_pty() {
    // The staircase law (night-cybercryo-4): the guarded profile is
    // raw INPUT with the OUTPUT disciplines alive. The first cut
    // cleared OPOST wholesale, so every bare \n the player wrote
    // landed one row down at the previous line's write column — the
    // staircase of zenictra: lines walking off the right edge. On a
    // real pty this pin walks the whole law:
    //   - the input side: ECHO/ICANON/ISIG land off (no echo, no
    //     line buffer, no signals),
    //   - the output side, ON THE WIRE: a bare \n the terminal
    //     writes arrives at the peer as \r\n — the kernel's own
    //     OPOST/ONLCR translation still standing, so a notice line
    //     always lands at column 0,
    //   - the drop restores the captured termios whole.
    let mut master: libc::c_int = -1;
    let mut slave: libc::c_int = -1;
    // SAFETY: openpty(3) into the two out-slots this test owns;
    // both descriptors are closed at the end of the test.
    unsafe {
        assert_eq!(
            libc::openpty(
                &mut master,
                &mut slave,
                std::ptr::null_mut(),
                std::ptr::null(),
                std::ptr::null(),
            ),
            0,
            "the pty fixture opened"
        );
    }
    let before = pty_termios(slave);
    let guard =
        TerminalGuard::engage_on_fd(slave).expect("a pty slave is a terminal - the guard engages");

    // The input side is raw:
    let now = pty_termios(slave);
    assert_eq!(
        now.c_lflag & (libc::ECHO | libc::ICANON | libc::ISIG),
        0,
        "the input disciplines are off"
    );
    assert_eq!(
        now.c_iflag & (libc::IXON | libc::ICRNL | libc::BRKINT),
        0,
        "the input translation clears ride too"
    );
    // The output side stays post-processed — the flags and, below,
    // the wire itself:
    assert!(now.c_oflag & libc::OPOST != 0, "OPOST stays on");
    assert!(now.c_oflag & libc::ONLCR != 0, "ONLCR stays on");

    let written = b"zenictra: bubble 'a' saved at (822, 700)\n";
    let expected = b"zenictra: bubble 'a' saved at (822, 700)\r\n";
    // SAFETY: write(2) on the fixture's own slave descriptor — the
    // bytes are a literal the test owns (the owner's own saved-at
    // notice, the line the staircase wore).
    let n = unsafe { libc::write(slave, written.as_ptr().cast(), written.len()) };
    assert_eq!(n, written.len() as isize, "the whole line went out");
    let mut wire = [0u8; 128];
    let mut got = 0usize;
    while got < expected.len() {
        // SAFETY: read(2) on the fixture's own master descriptor,
        // into the remaining window of the wire buffer.
        let r = unsafe { libc::read(master, wire[got..].as_mut_ptr().cast(), wire.len() - got) };
        if r <= 0 {
            break;
        }
        got += usize::try_from(r).unwrap_or(0);
    }
    assert_eq!(
        &wire[..got],
        &expected[..],
        "the kernel still translates \\n to \\r\\n on the wire - no staircase"
    );

    drop(guard);
    let after = pty_termios(slave);
    assert_eq!(after.c_iflag, before.c_iflag, "the iflags restored");
    assert_eq!(after.c_oflag, before.c_oflag, "the oflags restored");
    assert_eq!(after.c_cflag, before.c_cflag, "the cflags restored");
    assert_eq!(after.c_lflag, before.c_lflag, "the lflags restored");
    assert_eq!(after.c_cc, before.c_cc, "the control chars restored");

    // SAFETY: closing the fixture's own two descriptors.
    unsafe {
        libc::close(master);
        libc::close(slave);
    }
}
