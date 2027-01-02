// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The zenictra CLI entry — the module tree and the thin dispatch
//! over the verbs.
//!
//! The root single-file law (night-compact-2, the zyntralium and
//! cosmostrix convention): `src/` root holds exactly ONE `.rs` file —
//! this one. It stays bootstrap/wiring only: parse, dispatch, exit.
//! Every module lives in its subsystem directory as `dir/mod.rs`
//! (the colocated discipline lives in src/RULES.md), and the tree
//! rides here as the declarations below:
//!
//! - [`cli`] — the CLI shell: the clap definitions and brand
//!   styles, the UX bridge (the typo rescue, the canonical footer),
//!   the suggestion engine, and the version report: the brand header
//!   plus the build-facts body the `-V` surface leads with.
//! - [`commands`] — the CLI verbs, each printing its own summary.
//! - [`config`] — the bubble configuration file: the hand-written
//!   TOML subset (the serde law), the validation bands, and the
//!   drag-save write-back.
//! - [`ebpf`] — the loader lane: the embedded tap, the pin
//!   discipline, and the wire contracts shared with the kernel side.
//! - [`info`] — the binary's self-knowledge: the build facts, the
//!   canonical owner identity, the embedded owner mark, and the
//!   executable's digest (night-critical-estate-2).
//! - [`inject`] — the virtual pointer: the uinput device the
//!   ring replays and the arrow keys ride (tap and hold, absolute
//!   axes).
//! - [`keys`] — the evdev keycode table: the 50-key domain (the
//!   letters, the digits, the no-shift symbols, the four arrows)
//!   the player renders.
//! - [`mtouch`] — the virtual touchscreen: the uinput multitouch
//!   device every bubble presses with (oQs-ZADC — one touch
//!   slot per bubble, Linux MT protocol B).
//! - [`output`] — the color/lane system (errors, warnings, brand
//!   tiers), one palette, one gate per stream.
//! - [`overlay`] — the layer-shell scene: the bubbles on the
//!   desktop, the compositor protocol, the shm rendering.
//! - [`settings`] — the oQs-ZADC (Zenlysium Adaptive Dynamic Curiosity)
//!   settings store (the [zxq] sections of
//!   the one zenictra.toml): the
//!   realtime settings the oQs-control drives, hash-verified
//!   (night-masterzen-2). Since night-cybergym-8 the architecture
//!   and the eBPF-supercharger engine answer ONE name:
//!   oQs-ZADC — the file grammar stays `[zxq]` (frozen, the
//!   seal's own byte-compatibility law).
//! - [`update`] — the `--check-update` lane (night-cybergym-8, the
//!   zyntralium reference contract): the one network surface — a
//!   curl round-trip to the GitHub releases API with the hourly
//!   per-user cooldown, the root refusal, and the sanitized tag.
//!
//! The eBPF crate under ebpf/ compiles two of these modules
//! (`ebpf::args`, `ebpf::filter`) via `#[path]` — the single-source
//! discipline; those files stay pure core Rust for exactly that
//! reason.
//!
//! The `-V` / `--version` surface (night-improve-13, the zelynic
//! reference contract; re-cut at night-critical-estate-2):
//! intercepted when a standalone `-V` or `--version` appears
//! anywhere in the arguments, so the version report renders through
//! the brand lane (purple TTY header) with the executable's
//! SHA-256 computed only for this request — clap's command is never
//! built for a version request, so no other invocation pays for the
//! digest. The interception is sound because no argument of this
//! CLI accepts a hyphen-prefixed value (no `allow_hyphen_values`
//! anywhere): a standalone `-V` can only mean the version flag.
//!
//! The shell law (night-masterzen-1, the zylaxion shape): fatal
//! parse errors render through the UX bridge ([`cli::ux`]) —
//! brand-styled, the case-insensitive typo rescue behind clap's own
//! engine, exactly one canonical footer, exit 2 — and the only help
//! surface is the curated reference ([`commands::help`]), printed
//! for `-h`/`--help` AND for the bare invocation (a bare call is a
//! question — answer it, never an error dump).

// The tree's declarations (night-compact-2, the root single-file
// law): the subsystems live as dir/mod.rs under src/, and this
// bootstrap owns the tree. The dead-code allows ride HERE — never
// the shipped sources — because the tree's contract surfaces serve
// consumers across the crate boundaries (the eBPF crate and the
// fuzz harness compile them via #[path], the overlay spike bin
// proves the scene, and the test families pin them), so reachability
// from main() is not the reachability that matters.
#[allow(dead_code)]
mod cli;
#[allow(dead_code)]
mod commands;
#[allow(dead_code)]
mod config;
#[allow(dead_code)]
mod ebpf;
#[allow(dead_code)]
mod info;
#[allow(dead_code)]
mod inject;
#[allow(dead_code)]
mod keys;
#[allow(dead_code)]
mod mtouch;
#[allow(dead_code)]
mod output;
#[allow(dead_code)]
mod overlay;
#[allow(dead_code)]
mod settings;
#[allow(dead_code)]
mod update;

use crate::cli::Commands;
use clap::Parser as _;

fn main() {
    // -V / --version (night-improve-13; night-critical-estate-2):
    // intercepted as a standalone token ANYWHERE in the arguments,
    // before clap builds its command — the version report renders
    // through the brand lane with the executable's SHA-256 computed
    // for this request alone, and every other invocation never
    // reaches the digest. No argument of this CLI takes a
    // hyphen-prefixed value, so a standalone -V is unambiguous.
    // night-cafe-2: the fast path reads the OS strings - `args()`
    // panics on a non-UTF-8 argv, and clap (which owns the real parse)
    // would have refused it quietly instead.
    if std::env::args_os()
        .skip(1)
        .any(|a| a == "-V" || a == "--version")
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
    // help authority, no clap auto-dump, no second help wall. Help
    // outranks the update check (a question outranks a fetch).
    if cli.help {
        crate::commands::help::print_reference();
        std::process::exit(0);
    }

    // --check-update (night-cybergym-8, the zyntralium reference
    // contract): the one network surface the CLI carries. Exit 0 for
    // every verdict including the disclosed throttle; the honest
    // failures (no curl, DNS, timeout, a bad response) exit 1 through
    // the error lane.
    if cli.check_update {
        match update::check_update(crate::info::build::VERSION) {
            Ok(()) => std::process::exit(0),
            Err(e) => {
                crate::output::error(&e);
                std::process::exit(1);
            }
        }
    }

    let code = match cli.command {
        Some(Commands::Attach) => crate::commands::attach::run(),
        Some(Commands::On { verbose }) => crate::commands::on::run(verbose),
        Some(Commands::Off) => crate::commands::off::run(),
        Some(Commands::Detach) => crate::commands::detach::run(),
        Some(Commands::Status) => crate::commands::status::run(),
        Some(Commands::Sig) => {
            crate::commands::sig::cmd_sig();
            0
        }
        Some(Commands::ConfigSetupNew) => crate::commands::config_setup::run(),
        Some(Commands::Doctor) => crate::commands::doctor::run(),
        // The bare invocation answers with the reference (the same
        // surface `--help` prints) — never a clap error dump.
        None => {
            crate::commands::help::print_reference();
            0
        }
    };
    std::process::exit(code);
}
