// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The zenictra CLI entry — a thin dispatch over the verbs.
//!
//! The `-V` / `--version` surface (night-improve-13, the zelynic
//! reference contract): intercepted when it is the FIRST argument —
//! the documented invocation shape (`zenictra -V`) — so the version
//! report renders through the brand lane (purple TTY header; the
//! clap path shares one body via [`zenictra::cli`]), instead of
//! clap's plain dump. Any other position falls through to clap,
//! whose own version rendering carries the same report body — the
//! two surfaces cannot drift on facts.
//!
//! The shell law (night-masterzen-1, the zylaxion shape): fatal
//! parse errors render through the UX bridge ([`zenictra::cli::ux`])
//! — brand-styled, the case-insensitive typo rescue behind clap's
//! own engine, exactly one canonical footer, exit 2 — and the only
//! help surface is the curated reference
//! ([`zenictra::commands::help`]), printed for `-h`/`--help` AND for
//! the bare invocation (a bare call is a question — answer it, never
//! an error dump).

use clap::Parser as _;
use zenictra::cli::{self, Commands};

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

    // Fatal parse errors render through the UX bridge
    // (night-masterzen-1, the zylaxion lineage): brand-styled render,
    // the case-insensitive typo rescue behind clap's own engine,
    // exactly one canonical footer, exit 2. The version surface keeps
    // clap's exit 0.
    let cli = match cli::Cli::try_parse() {
        Ok(cli) => cli,
        Err(e) => cli::ux::exit_clap_error(e),
    };

    // The single-tier help surface (night-masterzen-1): `-h`/`--help`
    // and the bare invocation print the SAME curated reference — one
    // help authority, no clap auto-dump, no second help wall.
    if cli.help {
        zenictra::commands::help::print_reference();
        std::process::exit(0);
    }

    let code = match cli.command {
        Some(Commands::Attach) => zenictra::commands::attach::run(),
        Some(Commands::On) => zenictra::commands::on::run(),
        Some(Commands::Off) => zenictra::commands::off::run(),
        Some(Commands::Detach) => zenictra::commands::detach::run(),
        Some(Commands::Status) => zenictra::commands::status::run(),
        Some(Commands::Setup { check, emit, json }) => {
            zenictra::commands::setup::run(check, emit, json)
        }
        Some(Commands::Sig) => {
            zenictra::commands::sig::cmd_sig();
            0
        }
        Some(Commands::ConfigSetupNew) => zenictra::commands::config_setup::run(),
        Some(Commands::Doctor) => zenictra::commands::doctor::run(),
        // The bare invocation answers with the reference (the same
        // surface `--help` prints) — never a clap error dump.
        None => {
            zenictra::commands::help::print_reference();
            0
        }
    };
    std::process::exit(code);
}
