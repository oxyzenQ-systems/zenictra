// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The foreground terminal guard (night-cybergym-14, the owner's
//! ask: "fix bro agar zenictra on/verbose itu di foreground
//! terminal ngak dirty ... gue mau enable hardening protection
//! cleaning bro jadi hanya ctrl+c yang bisa input lainnya ngak
//! bisa").
//!
//! The player runs in the FOREGROUND terminal, and the game keys
//! that drive the bubbles are also the terminal's own input: every
//! `a s d w q r` the owner pressed in PUBG was echoed back as
//! words into the terminal that runs zenictra — the "dirty" screen
//! full of stray letters. The guard closes that lane:
//!
//! - When stdin is a TTY, the terminal is switched to RAW MODE for
//!   the session: the kernel stops echoing typed keys and stops
//!   line-editing them (`ECHO`/`ICANON` off, `ISIG` off with it) —
//!   the terminal stays clean and the keys keep driving the bubbles
//!   through the eBPF tap exactly as before (the tap reads the
//!   kernel's own event stream, not this terminal's).
//! - A small drain thread swallows every byte that arrives on
//!   stdin — no key queues up, nothing is ever delivered to a
//!   reader.
//! - **Ctrl+C stays the one live key.** With `ISIG` off, Ctrl+C no
//!   longer raises SIGINT itself — it arrives as the byte `0x03` on
//!   stdin — so the drain thread forwards it as a real SIGINT to
//!   the player's own process (the wake lane's termination family
//!   answers it, and the exit resync runs the same as ever).
//! - When stdin is NOT a TTY (a piped or redirected stdin — the
//!   proof batteries and CI runners), the guard is a NO-OP: the
//!   letter-echo instruments read the player's stdout lane and the
//!   terminal discipline is not ours to change.
//!
//! The restore is symmetric and idempotent: the guard puts the
//! terminal back exactly as it found it on drop, whatever the exit
//! reason — a `tcsetattr` refusal or a closed stdin degrades to
//! "no guard" and the player still runs (the hardening is a
//! courtesy lane, never a shutdown lane).

use std::os::fd::AsRawFd as _;

/// The Ctrl+C byte in raw mode (`^C` with `ISIG` off is just a
/// byte on the wire) — the one byte the drain forwards as SIGINT.
pub const CTRL_C: u8 = 0x03;

/// Whether the guard would engage for this stdin (a TTY check,
/// pure enough for the tests to name the decision's shape: a
/// non-tty stdin is a no-op lane).
fn stdin_is_tty() -> bool {
    // SAFETY: isatty(3) on the shared std handle — a read-only
    // libc probe with no failure mode beyond the answer false.
    unsafe { libc::isatty(std::io::stdin().as_raw_fd()) == 1 }
}

/// Decide whether the guard engages: only a real TTY stdin gets
/// the raw-mode treatment. Pure over the boolean so the decision
/// is pinnable without a terminal.
#[must_use]
pub fn guard_engages(stdin_tty: bool) -> bool {
    stdin_tty
}

/// The foreground terminal guard: owns the raw-mode session.
///
/// Created through [`TerminalGuard::engage`] (a no-op `None` when
/// stdin is not a TTY); the DROP restores the terminal's original
/// termios — the one shape that can never leave the owner's
/// terminal raw behind.
pub struct TerminalGuard {
    /// The termios the terminal carried BEFORE the raw switch —
    /// the bytes the drop restores.
    original: libc::termios,
    /// The drain thread's handle — joined on drop (the reader
    /// exits when the process' stdin closes or the read refuses).
    drain: Option<std::thread::JoinHandle<()>>,
}

impl TerminalGuard {
    /// Engage the guard when stdin is a TTY: switch the terminal to
    /// the guarded raw profile and start the drain. Any refusal
    /// (tcgetattr/tcsetattr, a read error) answers `None` — the
    /// player runs unguarded, never down.
    pub fn engage() -> Option<Self> {
        if !guard_engages(stdin_is_tty()) {
            return None;
        }
        // SAFETY: the tc* calls take and set the calling process'
        // own terminal — the plain libc lane, one fd, no aliases.
        unsafe {
            let mut original = std::mem::zeroed();
            if libc::tcgetattr(std::io::stdin().as_raw_fd(), &mut original) != 0 {
                return None;
            }
            // The guarded profile: the original with the echo and
            // the line disciplines turned off — a MINIMAL raw mode
            // (the shape `cfmakeraw` builds, kept explicit so the
            // restored bytes are exactly the original's).
            let mut guarded = original;
            guarded.c_lflag &= !(libc::ECHO | libc::ICANON | libc::ISIG);
            guarded.c_iflag &= !(libc::IXON | libc::ICRNL | libc::BRKINT);
            guarded.c_oflag &= !libc::OPOST;
            if libc::tcsetattr(std::io::stdin().as_raw_fd(), libc::TCSANOW, &guarded) != 0 {
                return None;
            }
            let drain = std::thread::Builder::new()
                .name("terminal-drain".into())
                .spawn(Self::drain_loop)
                .ok();
            Some(Self { original, drain })
        }
    }

    /// The drain loop: read stdin forever, byte by byte, forwarding
    /// ONLY the Ctrl+C byte as a SIGINT to this process and eating
    /// every other byte. The read blocks — the thread sleeps in the
    /// kernel, zero CPU, and exits when stdin closes (a read of 0)
    /// or refuses (an error — the reader died).
    fn drain_loop() {
        let mut byte = [0u8; 1];
        loop {
            // SAFETY: a plain read(2) on the process' own stdin —
            // the one reader the guard owns.
            let n = unsafe {
                libc::read(
                    std::io::stdin().as_raw_fd(),
                    byte.as_mut_ptr().cast(),
                    byte.len(),
                )
            };
            if n <= 0 {
                // EOF or an error — the drain's own honest exit.
                break;
            }
            if byte[0] == CTRL_C {
                // The one live key: Ctrl+C forwards as a real
                // SIGINT (raw mode's ISIG is off, so the terminal
                // no longer raises it — the guard carries it).
                // SAFETY: kill(2) on the calling process with the
                // classic Ctrl+C signal — the same delivery the
                // terminal kernel would have made.
                unsafe {
                    let me = libc::getpid();
                    libc::kill(me, libc::SIGINT);
                }
            }
            // Every other byte is swallowed — the terminal stays
            // clean, the game keys keep driving the tap.
        }
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        // The restore FIRST (the terminal is the owner's — the
        // thread's join must never delay it), then the drain
        // joins: the reader exits at the latest when this process'
        // stdin closes at exit.
        // SAFETY: tcsetattr with the exact bytes tcgetattr handed
        // back — the symmetric restore, idempotent by the kernel's
        // own law.
        unsafe {
            libc::tcsetattr(std::io::stdin().as_raw_fd(), libc::TCSANOW, &self.original);
        }
        if let Some(handle) = self.drain.take() {
            // The drain thread is blocked in read(2) on stdin; the
            // join would hang until stdin closes. Detach instead:
            // the thread is daemonic by design (it exits on the
            // process' own exit) — but a detach leaves no join, so
            // we take the handle and let the process teardown reap
            // it (the read's fd closes with the process).
            drop(handle);
        }
    }
}

#[cfg(test)]
#[path = "../../test/commands/terminal_tests.rs"]
mod tests;
