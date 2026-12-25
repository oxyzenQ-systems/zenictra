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
fn the_reference_ends_on_its_last_content_line() {
    // night-cybergym-13 (the sibling's end law): the reference
    // carries NO license footer and no "Without a subcommand" note —
    // the version report owns BOTH license doors (LICENSE_LINE), and
    // the reference ends on its last content line, exactly the way
    // the zyntralium reference ends.
    let text = render_reference(false);
    assert!(
        !text.contains("License: AGPL"),
        "the version report owns the license doors, never the reference:\n{text}"
    );
    assert!(
        !text.contains("Without a subcommand"),
        "the sibling's reference carries no bare-invocation note:\n{text}"
    );
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(
        lines.last(),
        Some(&"  --check-update   Check the latest upstream GitHub release"),
        "the reference ends on its last content line — the final flag row:\n{text}"
    );
}

#[test]
fn the_usage_and_examples_headers_touch_their_first_line() {
    // The sibling's blank law: "Usage:" and "Examples:" carry NO blank
    // line between the header and the first content line — only the
    // verb sections (Run:/Read:/Set up:) open with one.
    let text = render_reference(false);
    let lines: Vec<&str> = text.lines().collect();
    let usage = lines
        .iter()
        .position(|l| *l == "Usage:")
        .expect("the Usage: header exists");
    assert_eq!(
        lines[usage + 1],
        "  zenictra [OPTIONS] [COMMAND]",
        "the synopsis touches the Usage: header:\n{text}"
    );
    let examples = lines
        .iter()
        .position(|l| *l == "Examples:")
        .expect("the Examples: header exists");
    assert_eq!(
        lines[examples + 1],
        "  zenictra status",
        "the first bare example touches the Examples: header:\n{text}"
    );
}

#[test]
fn the_verb_blocks_ride_the_four_space_description_column() {
    // The sibling's verb-block law: the synopsis sits at the
    // two-space indent, every description line at FOUR spaces, and
    // the annotated example pair (`# note` above, the command below)
    // rides the same four-space column inside the block.
    let text = render_reference(false);
    for needle in [
        "    Plant the kernel tap + the pinned control plane (once per boot).",
        "    # the privileged plant, once per boot",
        "    sudo zenictra attach",
        "    # probe this machine's rows",
        "    zenictra setup --check",
    ] {
        assert!(text.contains(needle), "the four-space column law:\n{text}");
    }
    assert!(
        !text.contains("      Plant the kernel tap"),
        "the old six-space description column is retired:\n{text}"
    );
}

#[test]
fn the_global_options_column_lands_at_nineteen() {
    // The sibling's flag_row law: the header and the rows touch (no
    // blank after "Global options:"), and every row lands its
    // description column at 19 — the spelling in the grey grammar
    // tier, the description in default prose.
    let text = render_reference(false);
    let lines: Vec<&str> = text.lines().collect();
    let header = lines
        .iter()
        .position(|l| *l == "Global options:")
        .expect("the Global options: header exists");
    assert_eq!(
        lines[header + 1],
        "  -V, --version    Print complete version and build information",
        "the first flag row touches the header and lands at column 19:\n{text}"
    );
    for row in [
        "  -h, --help       Print this reference",
        "  --check-update   Check the latest upstream GitHub release",
    ] {
        assert!(text.contains(row), "the flag_row column law:\n{text}");
    }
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
