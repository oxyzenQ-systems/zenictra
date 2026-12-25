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
//! - When stdin is a TTY, the terminal is switched to a guarded raw
//!   profile for the session: the kernel stops echoing typed keys
//!   and stops line-editing them (`ECHO`/`ICANON`/`ISIG` off) —
//!   the terminal stays clean and the keys keep driving the bubbles
//!   through the eBPF tap exactly as before (the tap reads the
//!   kernel's own event stream, not this terminal's).
//! - **No thread, no new syscall.** The drain is the PLAYER'S OWN
//!   poll loop: stdin joins the polled fd set (the loop already
//!   polls with `poll(2)`, `read(2)` already rides the allowlist),
//!   and every byte the terminal delivers is drained and eaten
//!   there — the allowlist battery (night-frontier-Z4) caught the
//!   first shape's `clone`/`prctl`: a spawned drain thread was a
//!   syscall the `on` verb's closed set never carried, and the
//!   closed set is the LTS drift signal, not a formality. The
//!   threadless shape keeps the verb's syscall set exactly what it
//!   was.
//! - **Ctrl+C stays the one live key.** With `ISIG` off, Ctrl+C no
//!   longer raises SIGINT itself — it arrives as the byte `0x03`
//!   on stdin — so the drain forwards it as the SIGINT byte into
//!   the player's own WAKE PIPE (the self-pipe lane the signal
//!   handler already writes; `write(2)` rides the allowlist), and
//!   the poll loop's termination verdict answers it exactly as it
//!   answers the kernel's own SIGINT.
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
/// byte on the wire) — the one byte the drain forwards as the SIGINT
/// wake byte.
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

/// The bytes the drain reads off stdin when it POLLS ready: a
/// fixed small buffer — a burst of typing never fragments the
/// read loop (the bytes are swallowed whole).
pub const DRAIN_READ_LEN: usize = 64;

/// The foreground terminal guard: owns the raw-mode session.
///
/// Created through [`TerminalGuard::engage`] (a no-op `None` when
/// stdin is not a TTY); the DROP restores the terminal's original
/// termios — the one shape that can never leave the owner's
/// terminal raw behind. The DRAIN itself lives in the player's
/// poll loop: [`drain_bytes`] is the one reader, called when the
/// loop's stdin fd polls ready.
pub struct TerminalGuard {
    /// The termios the terminal carried BEFORE the raw switch —
    /// the bytes the drop restores.
    original: libc::termios,
}

impl TerminalGuard {
    /// Engage the guard when stdin is a TTY: switch the terminal to
    /// the guarded raw profile. Any refusal (tcgetattr/tcsetattr)
    /// answers `None` — the player runs unguarded, never down.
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
            Some(Self { original })
        }
    }

    /// The drain's verdict for one read chunk: the SIGINT forward
    /// answer — true when the chunk carried the Ctrl+C byte (the
    /// caller writes the SIGINT byte into the wake pipe and the
    /// poll loop's termination family answers it). Pure over the
    /// chunk so the law is pinnable without a terminal.
    #[must_use]
    pub fn chunk_carries_ctrl_c(chunk: &[u8]) -> bool {
        chunk.contains(&CTRL_C)
    }

    /// The raw stdin fd the loop polls (published for the poll
    /// loop's fd set — the loop owns the polling, the guard owns
    /// the discipline).
    pub fn stdin_fd() -> std::os::fd::RawFd {
        std::io::stdin().as_raw_fd()
    }
}

/// Drain the bytes that arrived on stdin: one `read(2)` into a
/// fixed buffer, the bytes swallowed (the terminal stays clean),
/// and the Ctrl+C verdict answered for the caller's wake-pipe
/// forward. The player's poll loop calls this when its stdin fd
/// polls ready — the ONE reader the guard owns, zero threads, zero
/// new syscalls (`read(2)` already rides the `on` verb's closed
/// set).
///
/// Returns the number of bytes drained, and whether the chunk
/// carried the Ctrl+C byte. A read of 0 (EOF — stdin closed) or an
/// error answers `(0, false)` and the caller may stop polling the
/// fd (the lane is dead, never a shutdown lane).
pub fn drain_bytes() -> (usize, bool) {
    let mut buf = [0u8; DRAIN_READ_LEN];
    // SAFETY: a plain read(2) on the process' own stdin — the one
    // reader the guard owns, called from the player's poll loop
    // only when the fd polls ready (never a blocking surprise).
    let n = unsafe {
        libc::read(
            std::io::stdin().as_raw_fd(),
            buf.as_mut_ptr().cast(),
            buf.len(),
        )
    };
    let n = usize::try_from(n).unwrap_or(0).min(buf.len());
    (n, TerminalGuard::chunk_carries_ctrl_c(&buf[..n]))
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        // The restore: tcsetattr with the exact bytes tcgetattr
        // handed back — the symmetric restore, idempotent by the
        // kernel's own law, on every exit path.
        // SAFETY: the calling process' own terminal, the original
        // bytes the engage lane captured.
        unsafe {
            libc::tcsetattr(std::io::stdin().as_raw_fd(), libc::TCSANOW, &self.original);
        }
    }
}

#[cfg(test)]
#[path = "../../test/commands/terminal_tests.rs"]
mod tests;
