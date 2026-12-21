// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The zenictra CLI — a thin dispatch over the verbs.
//!
//! The `-V` / `--version` surface (night-improve-13, the zelynic
//! reference contract): intercepted when it is the FIRST argument —
//! the documented invocation shape (`zenictra -V`) — so the version
//! report renders through the brand lane (purple TTY header; the clap
//! path shares one body via [`zenictra::cli`]), instead of clap's
//! plain dump. Any other position falls through to clap, whose own
//! version rendering carries the same report body — the two surfaces
//! cannot drift on facts.

use clap::{Parser, Subcommand};
use zenictra::cli;

fn main() {
    // -V / --version (night-improve-13): intercepted when it is the
    // FIRST argument — the documented invocation shape (`zenictra -V`)
    // — so the version report renders through the brand lane (purple
    // TTY header; the clap path shares one body), instead of clap's
    // plain dump. Any other position falls through to clap, whose own
    // version rendering carries the same report body (the two
    // surfaces share one body via cli::version_body, they cannot
    // drift on facts).
    if std::env::args()
        .nth(1)
        .is_some_and(|a| a == "-V" || a == "--version")
    {
        cli::print_version_report();
        std::process::exit(0);
    }

    let cli = Cli::parse();
    let code = match cli.command {
        Commands::Attach => zenictra::commands::attach::run(),
        Commands::On => zenictra::commands::on::run(),
        Commands::Off => zenictra::commands::off::run(),
        Commands::Edit => zenictra::commands::edit::run(),
        Commands::Detach => zenictra::commands::detach::run(),
        Commands::Status => zenictra::commands::status::run(),
        Commands::Setup { check, emit, json } => {
            zenictra::commands::setup::run(check, emit, json)
        }
        Commands::Sig => {
            zenictra::commands::sig::cmd_sig();
            0
        }
    };
    std::process::exit(code);
}

/// zenictra — Kernel-level macro engine for Wayland, tapped by pure
/// eBPF, clicked by one virtual pointer. Zero daemon. Boring and
/// serious.
///
/// The `version` attribute carries the full version report (the brand
/// header plus the build-facts body) through clap's own rendering —
/// one body with the intercepted `-V` surface, zero drift.
#[derive(Parser)]
#[command(
    name = "zenictra",
    about = "Kernel-level macro engine for Wayland, tapped by pure eBPF, clicked by one virtual pointer. Zero daemon. Boring and serious.",
    version = cli::long_version()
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
    /// Toggle the live player's edit mode from the terminal
    /// (night-masterclass-5: the edit mode left the keyboard — F1
    /// collided with every app that owns it, browsers first). One
    /// call enters the edit mode (the green selection rings); the
    /// next call saves the session and returns to play. The player
    /// stays live the whole time (regular user, same binary as the
    /// running player).
    Edit,
    /// Detach the kernel tap: remove every pin (root or pin owner).
    Detach,
    /// Report the tap, the gate, and the player (read-only).
    Status,
    /// Print the setup LEDGER (night-frontier-Z8): the canonical
    /// udev rule and systemd units — embedded in this very binary,
    /// each with its blake3 — the copy-paste commands, and the
    /// read-only contract. The binary never writes system files:
    /// setup prints the recipe; you or your packager apply it.
    /// `--check` probes this machine honestly (exit 0 only when
    /// every row is OK); `--emit <section>` prints one canonical
    /// file verbatim for redirection; `--json` is the
    /// machine-readable verdict surface.
    Setup {
        /// Verify this machine against the ledger (read-only probes;
        /// exit 0 when every verdict is OK, 1 otherwise).
        #[arg(long)]
        check: bool,
        /// Print one canonical section verbatim (pipe it into
        /// place): udev | attach | handover-path | handover-service |
        /// systemd | all.
        #[arg(long, value_name = "SECTION")]
        emit: Option<String>,
        /// The machine-readable verdict surface (one JSON object).
        #[arg(long)]
        json: bool,
    },
    /// Render the provenance depth-matrix report
    /// (night-signature-advanced-1): the six verification depths over
    /// the masked signature layers — runtime identity, layer binding,
    /// the blake3 anchor recompute, the running image's own self-hash
    /// fingerprint, the embedded tap object, and the commit-signature
    /// binding. Only AUTHENTIC exits 0; UNSIGNED and TAMPERED exit 1,
    /// so release lanes and scripts gate on the verdict's exit code.
    Sig,
}
