// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The version report (night-improve-13, the zelynic reference
//! contract; re-cut at night-critical-estate-2 to the oQs provenance
//! standard): brand header (`zenictra: v<ver>` + the one-line
//! tagline, each line its own brand-purple wrap on a TTY), then the
//! plain identity body — `Build:`, `Commit:`, `Build-time:`,
//! `Author:`, `Publisher:`, `License:`, the `Copyright` line,
//! `Source:`, and the running executable's `Binary SHA-256`.
//!
//! Every identity fact comes from the canonical identity module
//! ([`crate::info::identity`], the package facts read from
//! `Cargo.toml` through cargo's own environment) and the build
//! facts from [`crate::info::build`]. No line reads "Official
//! Build" or issues a verdict: the report attributes the binary to
//! its owner and names its build; a reader who wants authenticity
//! verifies the artifact's digest against the published
//! `SHA256SUMS` and the GitHub attestation (`zenictra sig` prints
//! those commands).
//!
//! The executable's SHA-256 is computed when the report renders and
//! never otherwise: `main` intercepts a standalone `-V` / `--version`
//! anywhere in the arguments before clap builds its command, so the
//! digest never runs on a normal invocation (a macro firing `run`
//! must not pay for a hash of its own image). Clap's own `version`
//! attribute carries the header alone — it exists for the flag's
//! place in the help grammar and is never rendered, because the
//! interception precedes every parse.

use clap::{Parser, Subcommand};

/// The one-line tagline under the version header — the Cargo.toml
/// `description` itself, pulled through the compile-time environment
/// (night-hunter-2, the zelynic family contract: `about =
/// env!("CARGO_PKG_DESCRIPTION")`). One string, two consumers — the
/// version report and the help banner — and neither can drift from
/// the registry-facing description a `cargo search` shows.
pub(crate) const ABOUT: &str = env!("CARGO_PKG_DESCRIPTION");

/// The `Copyright` line, re-exported from the canonical identity
/// module: the `on` banner and the version report render the same
/// string (night-engrave-1, the second read).
pub(crate) use crate::info::identity::COPYRIGHT_LINE;

/// The `License:` line as ONE contiguous string (night-ux-orion-2,
/// the masterclass disclosure): release lanes verify artifacts by
/// grepping the rendered report, so the line is assembled once here
/// from the manifest's own SPDX expression — the exact string every
/// source header carries, both doors in the same bytes.
/// The License row, in the identity surfaces' geometry: the label,
/// whitespace, the manifest's own SPDX expression — nothing else
/// between (the release probe greps exactly that shape).
pub(crate) fn license_line() -> String {
    crate::output::row("License:", crate::info::identity::LICENSE_SPDX)
}

/// The header clap's `version` attribute carries: the brand line
/// alone, never rendered (see the module doc). A compile-time
/// constant, so building the command costs nothing.
const SHORT_VERSION: &str = concat!("zenictra: v", env!("CARGO_PKG_VERSION"));

/// The plain-text body of the version report (everything after the
/// brand header). Separated from [`print_version_report`] so tests
/// assert the full line set without capturing output.
///
/// `Build-time:` is stamped by `build.rs` via Howard Hinnant's
/// civil_from_days algorithm — `YYYY-MM-DD HH:MMZ` (ISO 8601, UTC;
/// night-pro-1, the estate-wide format) — so no time crate is needed
/// anywhere in the dependency tree. The script-friendly line labels
/// (`Build:`, `Build-time:`, `License:`, `Source:`) are unchanged;
/// the former `Signature:` and `Depth-matrix:` lines are retired
/// with the masked layers they rendered.
fn version_body() -> String {
    version_body_with(crate::info::digest::executable_sha256())
}

/// The pure half of the report: the same identity lines over a digest
/// the caller supplies. Every line but the digest is a compile-time
/// or build-time fact, so the tests pin this half without reading a
/// file; the digest cross-check against the real image is the one
/// file-backed pin.
fn version_body_with(executable_digest: Result<String, String>) -> String {
    use crate::info::{build, identity};
    let toolchain = build::Toolchain::current();
    let [[compiler, ebpf_rustc, bpf_linker]] = [toolchain.values()];
    let digest = match executable_digest {
        Ok(hex) => hex,
        Err(why) => format!("unavailable: {why}"),
    };
    // The blank line under the tagline: the identity card's header
    // block and its field block are two distinct blocks (the owner's
    // final UX spec).
    let mut body = String::from("\n");
    for (label, value) in [
        ("Build:", build::build_label()),
        ("Commit:", build::build_hash().to_string()),
        ("Build-time:", build::build_time().to_string()),
        ("Compiler:", compiler.to_string()),
        ("eBPF rustc:", ebpf_rustc.to_string()),
        ("bpf-linker:", bpf_linker.to_string()),
        ("Owner:", identity::author_display().to_string()),
        ("Publisher:", identity::PUBLISHER.to_string()),
    ] {
        body.push_str(&crate::output::row(label, &value));
    }
    body.push_str(&license_line());
    body.push_str(&crate::output::row("Source:", identity::REPOSITORY));
    body.push_str(&crate::output::row("Binary SHA-256:", &digest));
    // The copyright is the ABSOLUTE bottom of the report (the owner's
    // final UX spec): the `Copyright:` row, the value derived from the
    // canonical masterclass constant, and nothing may follow it.
    body.push_str(&crate::output::row(
        "Copyright:",
        identity::copyright_value(),
    ));
    body
}

/// Print the full version report for `-V` / `--version`: the brand
/// header (name + version, then the one-line tagline), each header
/// line in its own brand-purple wrap on a TTY, then the plain body.
/// When piped (non-TTY) everything is plain text so ANSI codes never
/// leak into scripts or log files, and every body line is easy to
/// grep (`zenictra -V | grep Build-time`, `| grep Author`).
pub fn print_version_report() {
    let (header, body) = version_report_payload();
    crate::output::print_stdout_line(&header);
    crate::output::print_stdout_line(body.trim_end_matches('\n'));
}

/// The `-V` payload in its two terminal shapes, separated so the color
/// law is testable without capturing stdout: the brand-wrapped header
/// lines and the PLAIN identity body. Each header line carries its
/// own brand wrap — the single-line law — and the body carries no
/// color wrap by construction.
fn version_report_payload() -> (String, String) {
    version_report_payload_with(crate::info::digest::executable_sha256())
}

/// The payload over a supplied digest (the pure half, for the tests).
fn version_report_payload_with(executable_digest: Result<String, String>) -> (String, String) {
    (
        format!(
            "{}\n{}",
            crate::output::brand(&format!("zenictra: v{}", crate::info::identity::VERSION)),
            crate::output::brand(ABOUT),
        ),
        version_body_with(executable_digest),
    )
}

#[cfg(test)]
#[path = "../../test/cli/version_report_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "../../test/cli/verbose_tests.rs"]
mod verbose_tests;

// The CLI definitions (night-masterzen-1, the zylaxion shell shape
// ported): argument parsing, the version report above, the brand
// styles, the UX bridge, and the suggestion engine — one module, the
// surface's whole shell.
pub mod styles;
pub mod suggestion;
pub mod ux;

/// zenictra — Kernel-level Wayland-only macro engine. Pure eBPF
/// input tap, synthetic input injection. Zero daemon. Boring and
/// serious.
///
/// The single-tier help law (night-masterzen-1, the zylaxion
/// lineage): clap's auto help and its `help` subcommand are disabled
/// — the only help surface is the curated reference in
/// [`crate::commands::help`], dispatched from the [`Cli::help`]
/// field. Subcommand-level `--help` is an unknown-argument error,
/// never a second help wall. The `styles` attribute wires the brand
/// palette (purple headings, grey grammar) into every surface clap
/// renders — see [`styles`] for the contract. Fatal parse errors
/// render through [`ux`] (the UX bridge): brand-styled, one
/// canonical footer, the case-insensitive typo rescue behind clap's
/// own engine.
#[derive(Parser)]
#[command(
    name = "zenictra",
    version = SHORT_VERSION,
    about = ABOUT,
    long_about = None,
    disable_help_flag = true,
    disable_help_subcommand = true,
    styles = crate::cli::styles::styles()
)]
pub struct Cli {
    /// Print the end-to-end reference (commands, examples, flags)
    ///
    /// Single-tier help surface (night-masterzen-1): the former clap
    /// auto-help and its `help` subcommand are disabled; this field
    /// is the only help surface, intercepted in `main` to print the
    /// curated reference from `commands::help`. At subcommand level
    /// (`zenictra on --help`) there is no help flag at all — clap
    /// answers unknown-argument with a suggestion, exit 2.
    #[arg(short = 'h', long = "help", global = false)]
    pub help: bool,

    /// Without a subcommand: the same curated reference (the bare
    /// invocation is a question — answer it, never an error dump).
    /// With a subcommand: run that subcommand.
    #[command(subcommand)]
    pub command: Option<Commands>,

    /// Check the latest upstream GitHub release.
    ///
    /// night-cybergym-8 (the zyntralium reference contract): a
    /// plain curl round-trip to the GitHub releases API — 15 s cap,
    /// an hourly per-user cooldown (the agent-swarm bound), and a
    /// root refusal (a privileged network fetch buys nothing).
    /// The release tag is sanitized before it reaches the terminal
    /// (the terminal-injection contract). Exit 0 for every verdict
    /// INCLUDING the disclosed throttle; exit 1 only for the
    /// honest failures (no curl, DNS, timeout, a bad response).
    #[arg(long = "check-update", global = false)]
    pub check_update: bool,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Load the kernel tap and pin the control plane (root, once
    /// per boot).
    ///
    /// The one privileged surface; the pins are handed to your user
    /// afterwards. The attach chain probes the kernel's own surfaces
    /// (the 6.6 floor, lockdown, bpffs, vmlinux BTF) and refuses
    /// honestly, naming the first failing probe, when anything is
    /// missing.
    Attach,

    /// Open the gate and run the terminal player (regular user).
    ///
    /// Loads the config, raises the layer-shell scene, creates the
    /// virtual pointer and the virtual touchscreen, opens the gate,
    /// and runs the player in the foreground. Needs the Wayland
    /// session and the `/dev/uinput` grant `sudo zenictra attach`
    /// arms for your user — no udev rule, no systemd unit.
    ///
    /// night-cybergym-12, the two-modes law (the owner's ask: "separate
    /// the 'zenictra on' clean non-debug mode from 'zenictra on
    /// -v/--verbose' full depth debug"): bare `on` is the CLEAN lane —
    /// the brand, the scene, the gate, and nothing else — while `-v`
    /// opens the DEPTH lane: every build, kernel, Wayland, and live
    /// setting fact (the honest ledger the debugging depth needs).
    On {
        /// Fully depth debug: every build and kernel fact, the
        /// Wayland seat and the pinned tap, and the live
        /// setting-change ledger (engine, style, theme, opening,
        /// size, fade, canvas — each change named old to new).
        #[arg(short = 'v', long = "verbose")]
        verbose: bool,
    },

    /// Close the gate, idempotent; wakes the player (regular user).
    ///
    /// SIGUSR1 is the bell; the player exits through its own
    /// cleanup lane (the gate close and the pid clear are the
    /// caller's writes).
    Off,

    /// Detach the kernel tap: remove every pin (root or pin owner).
    Detach,

    /// Report the tap, the gate, and the player (read-only).
    Status,

    /// Render the identity and integrity report.
    ///
    /// The embedded owner mark's state, the identity fields, the
    /// toolchain, the running executable's SHA-256, the embedded
    /// eBPF object's integrity row (D4), and the external
    /// verification commands. Exit 0 when the mark is intact and
    /// D4 passes, 1 otherwise — facts about the binary, never an
    /// authenticity verdict.
    Sig,

    /// Plant a fresh config file (the one sealed zenictra.toml).
    ///
    /// The fix the tamper refusal names: a tampered, corrupt, or
    /// missing settings file is replaced by fresh defaults,
    /// hash-verified on the disk. A HEALTHY file refuses — an
    /// accidental overwrite is the mistake the refusal prevents.
    ConfigSetupNew,

    /// Print the system health diagnostic.
    ///
    /// The doctor's own report: the build facts (which exact
    /// artifact am I?), the kernel station (the attach chain's four
    /// probes, re-run read-only), the session station (what `on`
    /// needs: the Wayland session, the uinput grant), the tap's
    /// live state, and any retired udev/systemd plumbing a previous
    /// install left behind. Exit 1 when any verdict fails, so
    /// scripts gate on it.
    Doctor,
}
