// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The overlay spike — the layer-shell SCENE, standalone, on the
//! owner's KDE Wayland desktop (night-init-engine-2, task 3; the M2
//! switch keeps the lane, the single bubble grew into the scene).
//!
//! Deliberately separate from the eBPF lane: this binary proves the
//! compositor-protocol problem (layer-shell, shm rendering, the
//! click-through region) with no kernel side anywhere. Run it on the
//! desktop:
//!
//!     zenictra-overlay-spike
//!
//! The sequence it walks (timed, self-reporting), on the DEFAULT
//! layout (no config file is read or planted — the spike proves the
//! protocol, not the configuration):
//!
//!   1. connect, surface up (Top layer, anchored to the whole
//!      output, exclusive_zone(-1), no keyboard interactivity, EMPTY
//!      input region — clicks land on whatever is below), every
//!      default bubble visible;
//!   2. visible for 3 seconds;
//!   3. hidden for 2 seconds (the buffer detaches, the surface
//!      stays);
//!   4. visible again for 3 seconds;
//!   5. a clean destroy + flush, then exit 0.
//!
//! On any display-server break (compositor gone, protocol error) the
//! spike reports the classified reason and exits 1. SIGINT (Ctrl+C)
//! keeps its default kill action — the process death destroys the
//! surface, which is exactly what a spike needs.

// The spike's own wiring (night-compact-2, the root single-file
// law): the spike is a separate bin crate, so the subsystems it
// proves ride in via #[path] — the same include shape the eBPF
// crate and the fuzz harness use. The allows ride HERE (never the
// shipped sources): the spike walks the default layout only, so most
// of each subsystem's surface is legitimately dead in this binary.
#[allow(dead_code)]
#[path = "../config/mod.rs"]
mod config;
#[allow(dead_code)]
#[path = "../inject/mod.rs"]
mod inject;
#[allow(dead_code)]
#[path = "../keys/mod.rs"]
mod keys;
#[allow(dead_code)]
#[path = "../mtouch/mod.rs"]
mod mtouch;
#[allow(dead_code)]
// The scene's re-exports for the player (a module the spike does
// not carry) read as unused imports here — allowed the same way.
#[allow(unused_imports)]
#[path = "../overlay/mod.rs"]
mod overlay;
#[allow(dead_code)]
#[path = "../settings/mod.rs"]
mod settings;

use std::time::{Duration, Instant};

use crate::config::Config;
use crate::overlay::scene::{BubbleError, Scene};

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
    // The default layout, never the config file: the spike's side
    // effects end at its own surface.
    let config = Config::default_config();
    let mut scene = Scene::connect(&config, &crate::settings::Settings::default())?;
    println!(
        "overlay spike: connected, layer surface up (Top, whole-output anchor, \
              click-through, exclusive_zone -1), {} bubbles live on a {}x{} canvas",
        scene.bubble_count(),
        scene.width(),
        scene.height()
    );

    // Phase 1: visible for 3 seconds.
    println!("overlay spike: the scene shows for 3 s — check the desktop");
    dispatch_for(&mut scene, Duration::from_secs(3))?;

    // Phase 2: hidden for 2 seconds.
    scene.set_hidden(true)?;
    println!("overlay spike: the scene is hidden for 2 s — it should be gone");
    dispatch_for(&mut scene, Duration::from_secs(2))?;

    // Phase 3: visible again for 3 seconds.
    scene.set_hidden(false)?;
    println!("overlay spike: the scene shows again for 3 s");
    dispatch_for(&mut scene, Duration::from_secs(3))?;

    Ok(())
}

/// Dispatch compositor events until `span` has elapsed (the spike's
/// clock; also the lane that observes `closed` and disconnects).
fn dispatch_for(scene: &mut Scene, span: Duration) -> Result<(), BubbleError> {
    let deadline = Instant::now() + span;
    loop {
        scene.flush()?;
        if scene.is_closed() {
            return Err(BubbleError::Closed);
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Ok(());
        }
        let ms = i32::try_from(remaining.as_millis().min(i32::MAX as u128)).unwrap_or(i32::MAX);
        // One poll over the compositor socket with the remaining time:
        // readable events dispatch now, the timeout walks the clock.
        let mut fds = [nix_poll_fd(scene.socket_fd())];
        match nix::poll::poll(&mut fds, nix::poll::PollTimeout::from(ms_max(ms))) {
            Ok(_) => {
                if fds[0]
                    .revents()
                    .is_some_and(|f| f.intersects(nix::poll::PollFlags::POLLIN))
                {
                    scene.read_socket()?;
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
