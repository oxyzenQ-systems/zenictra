// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The two-modes law's parse pins (night-cybergym-12, the owner's
//! ask): `zenictra on` is the clean lane and `-v`/`--verbose` opens
//! the depth lane — the flag rides the `on` verb alone, and the
//! short and long spellings answer the same bool.

use crate::cli::{Cli, Commands};
use clap::Parser as _;

#[test]
fn bare_on_is_the_clean_lane() {
    let cli = Cli::try_parse_from(["zenictra", "on"]).expect("bare on parses");
    match cli.command {
        Some(Commands::On { verbose }) => assert!(!verbose, "bare `on` is the clean lane"),
        _ => panic!("`on` must parse into the On verb"),
    }
}

#[test]
fn the_short_verbose_flag_opens_the_depth_lane() {
    let cli = Cli::try_parse_from(["zenictra", "on", "-v"]).expect("on -v parses");
    match cli.command {
        Some(Commands::On { verbose }) => assert!(verbose, "-v is the depth lane"),
        _ => panic!("`on -v` must parse into the On verb"),
    }
}

#[test]
fn the_long_verbose_flag_opens_the_depth_lane() {
    let cli = Cli::try_parse_from(["zenictra", "on", "--verbose"]).expect("on --verbose parses");
    match cli.command {
        Some(Commands::On { verbose }) => assert!(verbose, "--verbose is the depth lane"),
        _ => panic!("`on --verbose` must parse into the On verb"),
    }
}

#[test]
fn the_verbose_flag_is_the_on_verb_s_own() {
    // The flag is not global: another verb answers an unknown-argument
    // error (the owner's one-flag-one-verb law, the same shape the
    // subcommand help refusal carries).
    assert!(
        Cli::try_parse_from(["zenictra", "off", "-v"]).is_err(),
        "`off -v` must refuse — the depth lane belongs to `on`"
    );
}
