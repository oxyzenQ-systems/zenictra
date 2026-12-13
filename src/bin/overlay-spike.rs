// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR Commercial

//! The overlay spike — the layer-shell bubble, standalone, on the
//! owner's KDE Wayland desktop (night-init-engine-2, task 3).
//!
//! Deliberately separate from the eBPF lane: this binary proves the
//! compositor-protocol problem (layer-shell, shm rendering, the
//! click-through region) with no kernel side anywhere. Run it on the
//! desktop:
//!
//!     zenictra-overlay-spike
//!
//! The sequence it walks (timed, self-reporting):
//!
//!   1. connect, surface up (Top layer, anchored top-left, margin,
//!      exclusive_zone(-1), no keyboard interactivity, EMPTY input
//!      region — clicks land on whatever is below);
//!   2. show the bubble with "A" for 3 seconds;
//!   3. hide it for 2 seconds (the bubble vanishes, the surface
//!      stays);
//!   4. show it again for 3 seconds;
//!   5. a clean destroy + flush, then exit 0.
//!
//! On any display-server break (compositor gone, protocol error) the
//! spike reports the classified reason and exits 1. SIGINT (Ctrl+C)
//! keeps its default kill action — the process death destroys the
//! surface, which is exactly what a spike needs.

use std::time::{Duration, Instant};

use zenictra::overlay::bubble::{Bubble, BubbleError};

fn main() {
    match run() {
        Ok(()) => {
            println!("overlay spike: the sequence completed — exit");
            std::process::exit(0);
        }
        Err(e) => {
            eprintln!("overlay spike: {e}");
            std::process::exit(1);
        }
    }
}

fn run() -> Result<(), BubbleError> {
    let mut bubble = Bubble::connect()?;
    println!(
        "overlay spike: connected, layer surface up (Top, top-left anchor, \
              click-through, exclusive_zone -1)"
    );

    // Phase 1: show "A" for 3 seconds.
    bubble.show('A')?;
    println!("overlay spike: the bubble shows 'A' for 3 s — check the desktop");
    dispatch_for(&mut bubble, Duration::from_secs(3))?;

    // Phase 2: hide for 2 seconds.
    bubble.hide()?;
    println!("overlay spike: the bubble is hidden for 2 s — it should be gone");
    dispatch_for(&mut bubble, Duration::from_secs(2))?;

    // Phase 3: show again for 3 seconds.
    bubble.show('A')?;
    println!("overlay spike: the bubble shows 'A' again for 3 s");
    dispatch_for(&mut bubble, Duration::from_secs(3))?;

    Ok(())
}

/// Dispatch compositor events until `span` has elapsed (the spike's
/// clock; also the lane that observes `closed` and disconnects).
fn dispatch_for(bubble: &mut Bubble, span: Duration) -> Result<(), BubbleError> {
    let deadline = Instant::now() + span;
    loop {
        bubble.flush()?;
        if bubble.is_closed() {
            return Err(BubbleError::Closed);
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Ok(());
        }
        let ms = i32::try_from(remaining.as_millis().min(i32::MAX as u128)).unwrap_or(i32::MAX);
        // One poll over the compositor socket with the remaining time:
        // readable events dispatch now, the timeout walks the clock.
        let mut fds = [nix_poll_fd(bubble.socket_fd())];
        match nix::poll::poll(&mut fds, nix::poll::PollTimeout::from(ms_max(ms))) {
            Ok(_) => {
                if fds[0]
                    .revents()
                    .is_some_and(|f| f.intersects(nix::poll::PollFlags::POLLIN))
                {
                    bubble.read_socket()?;
                }
            }
            Err(nix::errno::Errno::EINTR) => {}
            Err(e) => return Err(BubbleError::Disconnected(e.to_string())),
        }
    }
}

fn nix_poll_fd(fd: std::os::fd::BorrowedFd<'_>) -> nix::poll::PollFd<'_> {
    nix::poll::PollFd::new(fd, nix::poll::PollFlags::POLLIN)
}

fn ms_max(ms: i32) -> u16 {
    u16::try_from(ms).unwrap_or(u16::MAX)
}
