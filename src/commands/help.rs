// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The single help authority for `zenictra -h` / `--help` and the
//! bare invocation (night-masterzen-1, the zylaxion single-tier
//! lineage: clap's auto help and its `help` subcommand are disabled
//! — this curated reference is the only help surface, and
//! subcommand-level `--help` is an unknown-argument error, never a
//! second help wall).
//!
//! The owner's law is in the shape: SIMPLE DESCRIPTIONS, NOT BLOAT.
//! Every verb gets one sharp line and, where it earns one, one
//! runnable example — never a paragraph dump, never a wall of flags.
//! The integration-pin discipline is the zylaxion one: every
//! subcommand the CLI exposes must appear in the reference, so
//! adding a command without updating this module fails the suite
//! (the tests below).
//!
//! Grammar (night-cybergym-13, the zyntralium sibling's byte law —
//! the owner's "identical end to end" mandate): the banner, blank,
//! subtitle, blank; `Usage:` and its synopsis TOUCH (no blank line
//! between header and content); `Examples:` carries bare runnable
//! commands; the verb sections (Run:/Read:/Set up:) open with a
//! blank after the header, every verb renders a synopsis at the
//! two-space indent in the grey grammar tier, descriptions ride the
//! FOUR-space column, annotated example pairs (`# note` above, the
//! command in status green below) live inside the blocks at the
//! same four-space column, and `Global options:` rows render
//! through the sibling's flag_row law — header and rows touch, the
//! description column lands at 19. The reference ENDS on its last
//! content line: no "Without a subcommand" note, no license footer
//! — the version report owns both license doors, and the sibling's
//! reference carries neither tail line either.
//!
//! Tier law (the zylaxion help contract, one palette — see
//! [`crate::cli::styles`]): the banner and every section heading ride
//! brand purple bold; every verb synopsis and every flag spelling
//! rides calm grey (grammar, not content); every runnable example
//! rides status green (the "this is what you type" tier); prose
//! stays default. Under a pipe or `NO_COLOR` everything degrades to
//! byte-exact plain text (the stdout capability gate).

use crate::cli::ABOUT;
use crate::output::{BRAND_OPEN, GREY_OPEN, OK_OPEN, RESET};

/// Greedy word-wrap at `width` columns: the banner's subtitle IS the
/// Cargo.toml description, wrapped at render time — the prose cannot
/// drift from the registry-facing description because there is no
/// second copy of it anywhere in the tree.
fn wrap_prose(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        if !current.is_empty() && current.chars().count() + 1 + word.chars().count() > width {
            lines.push(std::mem::take(&mut current));
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

/// Render the end-to-end reference: usage, examples, the verbs
/// grouped by role, the global options, and the no-subcommand
/// contract.
///
/// Pure function of the color decision so tests can pin the plain
/// text byte-for-byte ([`print_reference`] computes the gate from
/// the real stdout capability).
pub(crate) fn render_reference(color: bool) -> String {
    let mut out = String::new();
    let mut push = |line: String| {
        out.push_str(&line);
        out.push('\n');
    };

    // One span painter so a tier can never drift per line.
    fn span(open: &str, text: &str, on: bool) -> String {
        if on {
            format!("{open}{text}{RESET}")
        } else {
            text.to_string()
        }
    }
    let brand = |t: &str| span(BRAND_OPEN, t, color);
    let grey = |t: &str| span(GREY_OPEN, t, color);
    let ok = |t: &str| span(OK_OPEN, t, color);

    push(brand(
        "━━━ zenictra — keys click bubbles, decided in the kernel ━━━",
    ));
    push(String::new());
    // The subtitle is the Cargo.toml description, word-wrapped — the
    // drift pin in the test tree holds it against any hand-edited
    // second copy.
    for line in wrap_prose(ABOUT, 72) {
        push(line);
    }
    push(String::new());

    // Usage grammar (the sibling's byte law): the header and the
    // synopsis touch — no blank line after "Usage:" — and the
    // usage line itself is clap's own error-footer grammar, one
    // spelling on every surface.
    push(brand("Usage:"));
    push(grey("  zenictra [OPTIONS] [COMMAND]"));
    push(String::new());

    // The quick-start examples (the sibling's byte law): the header
    // and the first command touch, and the top-level examples ride
    // BARE — the `#` annotated pairs belong to the verb blocks
    // below, where each pair teaches one verb.
    push(brand("Examples:"));
    push(ok("  zenictra status"));
    push(ok("  zenictra doctor"));
    push(ok("  zenictra on"));
    push(String::new());

    // Commands: — the one verb estate, the sibling's grouping law:
    // the header opens the whole estate, every verb block follows in
    // its lane order (kernel, player, read, setup).
    push(brand("Commands:"));
    push(String::new());
    push(grey("  sudo zenictra attach"));
    push("    Plant the kernel tap + the pinned control plane (once per boot).".into());
    push("    The ONE privileged surface; every other verb stays unprivileged.".into());
    push("    # the privileged plant, once per boot".into());
    push(ok("    sudo zenictra attach"));
    push(String::new());
    push(grey("  zenictra on [-v|--verbose]"));
    push("    Raise the bubbles and run the player in the foreground.".into());
    push("    Bare `on` is the clean lane; -v is the depth lane (every".into());
    push("    build, kernel, Wayland fact and the live setting ledger).".into());
    push(String::new());
    push(grey("  zenictra off"));
    push("    Close the gate — the player exits clean, idempotent.".into());
    push(String::new());
    push(grey("  sudo zenictra detach"));
    push("    Remove every pin — nothing of zenictra remains in the kernel.".into());
    push(String::new());

    push(grey("  zenictra status"));
    push("    The one-screen truth: kernel verdict, pins, gate, player.".into());
    push(String::new());
    push(grey("  zenictra sig"));
    push("    Provenance depth-matrix report: the embedded masked".into());
    push("    signature, verified layer by layer (exit 1 on tamper".into());
    push("    or an unsigned commit).".into());
    push(String::new());
    push(grey("  zenictra --check-update"));
    push("    Check the latest upstream GitHub release (15 s fetch,".into());
    push("    one per hour; never sudo — exit 0 on every verdict,".into());
    push("    including the throttle).".into());
    push(String::new());

    push(grey(
        "  zenictra setup [--check] [--emit <SECTION>] [--json]",
    ));
    push("    The ledger: the canonical udev rule and units, printed".into());
    push("    with their blake3 — never applied. `--check` probes this".into());
    push("    machine (exit 0 only when every row is OK).".into());
    push("    # probe this machine's rows".into());
    push(ok("    zenictra setup --check"));
    push(String::new());
    push(grey("  zenictra doctor"));
    push("    System health report: build facts, kernel verdict,".into());
    push("    session, tap. Exit 1 when any check fails.".into());
    push(String::new());
    push(grey("  zenictra config-setup-new"));
    push("    Plant a fresh config file (the one sealed zenictra.toml)".into());
    push("    when it is tampered or missing; a healthy one refuses.".into());
    push(String::new());

    // Global options (the sibling's flag_row law): the header and
    // the rows touch — no blank line between them — and every row
    // lands its description column at 19, the spelling in the grey
    // grammar tier, the description in default prose. One computed
    // column so the geometry cannot drift per row.
    push(brand("Global options:"));
    for (spelling, desc) in [
        (
            "-V, --version",
            "Print complete version and build information",
        ),
        ("-h, --help", "Print this reference"),
        ("--check-update", "Check the latest upstream GitHub release"),
    ] {
        let pad = 19usize.saturating_sub(spelling.len() + 2).max(1);
        push(format!("  {}{}{}", grey(spelling), " ".repeat(pad), desc));
    }
    // The sibling's end law: the reference ends on its last content
    // line — no "Without a subcommand" note, no license footer. The
    // version report owns BOTH license doors (LICENSE_LINE), and the
    // file headers own the rest; the reference carries neither tail
    // line in the sibling's grammar either.
    out
}

/// Print the reference broken-pipe-safe (`zenictra -h | head` must
/// truncate, never panic). `pub`: the bin's thin dispatch calls it —
/// the reference is a public surface of the lib.
pub fn print_reference() {
    let text = render_reference(crate::output::stdout_color_enabled());
    for line in text.lines() {
        crate::output::print_stdout_line(line);
    }
}

#[cfg(test)]
#[path = "../../test/commands/help_tests.rs"]
mod tests;
