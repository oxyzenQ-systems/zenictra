// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The curated reference's integration pins (night-masterzen-1, the
//! zylaxion discipline): every subcommand the CLI exposes must
//! appear, the usage grammar must hold clap's own spelling, and the
//! description lines must be the Cargo.toml description itself — a
//! verb added without updating the reference fails here, and a
//! hand-edited second copy of the description fails here.

use super::render_reference;

#[test]
fn every_exposed_verb_appears_in_the_reference() {
    let text = render_reference(false);
    for verb in [
        "attach", "on", "off", "detach", "status", "setup", "sig", "doctor",
    ] {
        assert!(
            text.contains(&format!("zenictra {verb}")),
            "the reference must name every verb — '{verb}' is missing:\n{text}"
        );
    }
}

#[test]
fn the_usage_line_is_claps_own_grammar() {
    let text = render_reference(false);
    assert!(
        text.contains("zenictra [OPTIONS] [COMMAND]"),
        "the usage grammar mirrors clap's error footer, never a second spelling:\n{text}"
    );
}

#[test]
fn the_subtitle_is_the_manifest_description() {
    // The description rides CARGO_PKG_DESCRIPTION through the
    // compile-time env — the wrap is greedy at 72 columns, but the
    // words joined back are byte-identical to the manifest
    // description itself: a hand-edited second copy in the reference
    // fails here, whatever the wrap chooses.
    let text = render_reference(false);
    let lines: Vec<&str> = text.lines().collect();
    let start = lines
        .iter()
        .position(|l| l.starts_with("Kernel-level"))
        .expect("the description opens the reference");
    let mut joined = String::new();
    for line in &lines[start..] {
        if line.is_empty() {
            break;
        }
        if !joined.is_empty() {
            joined.push(' ');
        }
        joined.push_str(line);
    }
    assert_eq!(joined, crate::cli::ABOUT, "the subtitle IS the description");
}

#[test]
fn the_reference_carries_the_shared_license_line() {
    let text = render_reference(false);
    assert!(
        text.contains("License: AGPL-3.0-only OR LicenseRef-Commercial"),
        "both license doors ride the shared const:\n{text}"
    );
}

#[test]
fn the_plain_render_carries_no_ansi() {
    // The pure function of the color decision: color=false is
    // byte-exact plain text — no escape byte anywhere.
    let text = render_reference(false);
    assert!(
        !text.contains('\x1b'),
        "the plain render must carry zero escape bytes"
    );
}
