// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR Commercial

//! The zenictra CLI — a thin dispatch over the verbs.

use clap::{Parser, Subcommand};

fn main() {
    let cli = Cli::parse();
    let code = match cli.command {
        Commands::Attach => zenictra::commands::attach::run(),
        Commands::On => zenictra::commands::on::run(),
        Commands::Off => zenictra::commands::off::run(),
        Commands::Detach => zenictra::commands::detach::run(),
        Commands::Status => zenictra::commands::status::run(),
    };
    std::process::exit(code);
}

/// zenictra — pure kernel-level eBPF input tap, floating Wayland
/// overlay.
#[derive(Parser)]
#[command(
    name = "zenictra",
    about = "Pure kernel-level eBPF input tap with a floating Wayland overlay. Zero daemon, zero X11.",
    version
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Load the kernel tap and pin the control plane (root, once per
    /// boot).
    Attach,
    /// Open the gate and run the terminal player (regular user).
    On,
    /// Close the gate, idempotent; wakes the player (regular user).
    Off,
    /// Detach the kernel tap: remove every pin (root or pin owner).
    Detach,
    /// Report the tap, the gate, and the player (read-only).
    Status,
}
