// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The version report (night-improve-13, the zelynic reference
//! contract, ported to zenictra's surface): brand header
//! (`zenictra: v<ver>` + the one-line tagline, each line its own
//! brand-purple wrap on a TTY), then the plain build-facts body —
//! `Build:`, `Build-time:`, `Signature:`, `Depth-matrix:`,
//! `Copyright`, `License:`, `Source:`. The build facts come from
//! [`crate::info::build`] (the Hinnant clock stamps them, no time
//! crate) and the Signature/Depth-matrix identity lines materialize
//! from [`crate::info::signature`], the masked provenance depth
//! matrix (night-signature-advanced-1); the Copyright and License
//! lines are the masterclass literals [`COPYRIGHT_LINE`] and
//! [`LICENSE_LINE`] (night-ux-orion-2). Two surfaces share ONE body
//! so they cannot drift: `-V` / `--version` intercepted in `main.rs`
//! renders the brand header in purple on a TTY via
//! [`print_version_report`], and clap's own version rendering (every
//! other path) carries the same lines through [`long_version`].

use clap::{Parser, Subcommand};

/// The one-line tagline under the version header — the Cargo.toml
/// `description` itself, pulled through the compile-time environment
/// (night-hunter-2, the zelynic family contract: `about =
/// env!("CARGO_PKG_DESCRIPTION")`). One string, two consumers — the
/// version report and the help banner — and neither can drift from
/// the registry-facing description a `cargo search` shows.
pub(crate) const ABOUT: &str = env!("CARGO_PKG_DESCRIPTION");

/// The `License:` line as ONE contiguous literal (night-ux-orion-2,
/// the masterclass disclosure). Release lanes verify artifacts WITHOUT
/// executing them by grepping `strings` output, so a line the
/// pipeline greps must never ride a format! inline capture — the
/// template would keep the prefix and the bare id would land
/// elsewhere in rodata. This const IS the whole line, so the bytes
/// stay contiguous by construction. The dual-license SPDX OR
/// expression names both doors in the same bytes: AGPL-3.0-only, or
/// the Commercial License for closed-source use — the exact string
/// the manifest's license field and every file header carry.
pub(crate) const LICENSE_LINE: &str = "License: AGPL-3.0-only OR LicenseRef-Commercial";

/// The `Copyright` line as ONE contiguous literal (night-ux-orion-2,
/// the owner's masterclass form): no colon after the Copyright word
/// (the Linux kernel and Rust compiler convention — the universal
/// shape every auditor recognizes), the year range naming the first
/// and the current year of the holder's claim, and the holder the
/// Signature manifest names. One place to update: the trailing year
/// moves when a release lands in a new calendar year (2025-2028 for a
/// 2028 release) and freezes the day the claim changes hands — the
/// range never loses its first year. The owner's name rides plain
/// here by the sibling's precedent: every source header already
/// carries it, and the masking law (night-signature-advanced-1)
/// protects the Signature manifest's claim wording, not the owner
/// credit. The `on` banner prints this same literal (night-engrave-1,
/// the second read: its own year once drifted from this one place).
pub(crate) const COPYRIGHT_LINE: &str = "Copyright (c) 2025-2027 rezky_nightky (oxyzenQ)";

/// The plain-text body of the version report (everything after the
/// brand header). Separated from [`long_version`] /
/// [`print_version_report`] so tests can assert the full line set
/// without capturing output.
///
/// `Build-time:` is stamped by `build.rs` via Howard Hinnant's
/// civil_from_days algorithm — `YYYY-MM-DD HH:MMZ` (ISO 8601, UTC;
/// night-pro-1, the estate-wide format) — so no time crate is needed
/// anywhere in the dependency tree.
///
/// The `Signature:` line and the `Depth-matrix:` line come from
/// [`crate::info::signature`] — the masked provenance depth matrix
/// (night-signature-advanced-1). The ownership claim does NOT exist
/// as plaintext in the binary: it rides masked u64 words and
/// materializes at runtime, so a thief's `strings(1)`/`rg` sweep over
/// the artifact finds no claim wording to strip (the public Copyright
/// and Source credit lines ride plain by the sibling's precedent).
/// The line label `Signature:`
/// stays a static prefix so scripts keep their grep handle
/// (`zenictra -V | grep Signature`); the release verification legs
/// grep the materialized `-V` output, not the artifact bytes (see
/// release.yml). The `Copyright` and `License:` lines are the
/// masterclass literals above (night-ux-orion-2).
fn version_body() -> String {
    let provenance = crate::info::signature::provenance_view();
    format!(
        "Build: {} ({})\n\
         Build-time: {}\n\
         Signature: {}\n\
         {}\n\
         {COPYRIGHT_LINE}\n\
         {LICENSE_LINE}\n\
         Source: https://github.com/oxyzenQ-systems/zenictra",
        crate::info::build::build_label(),
        crate::info::build::build_hash(),
        crate::info::build::build_time(),
        provenance.manifest,
        provenance.depth_line,
    )
}

/// The full multi-line version string clap renders for its own version
/// path (e.g. a `--verbose -V` fallthrough): the brand header plus the
/// shared body. Plain text — clap paints it through its own engine.
///
/// Built lazily at first access because clap's `version` attribute wants
/// a `&'static str` (clap's `Str` type optimizes for static strings and
/// does not take an owned `String` here), while the body needs runtime
/// `format!`.
static LONG_VERSION_CELL: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// The clap-surface version string — the brand header plus the shared
/// body (see [`version_body`]). One body, two surfaces, zero drift.
pub fn long_version() -> &'static str {
    LONG_VERSION_CELL
        .get_or_init(|| {
            format!(
                "zenictra: v{}\n{}\n{}",
                crate::info::build::VERSION,
                ABOUT,
                version_body()
            )
        })
        .as_str()
}

/// Print the full version report for `-V` / `--version`.
///
/// zelynic masterclass layout: brand header (name + version, then the
/// one-line tagline), followed by the plain build-facts body. Each
/// header line carries its OWN brand-purple `#A855F7` regular-weight
/// wrap on a TTY — the single-line law ([`crate::output::brand`]; the
/// former one-wrap-around-two-lines shape painted both lines with one
/// span and rode the bold section-banner weight). The one body-line
/// exception (night-signature-advanced-1): the `Depth-matrix:` line
/// rides the status-green tier on a color-capable stdout — it is the
/// affirmative verdict of the embedded provenance, not a build fact.
/// When piped (non-TTY) everything is plain text so ANSI codes never
/// leak into scripts or log files. The remaining body stays on plain
/// lines so it is easy to grep from scripts
/// (`zenictra -V | grep Build-time`, `| grep Signature`).
pub fn print_version_report() {
    let (header, body) = version_report_payload();
    crate::output::print_stdout_line(&header);
    for line in body.lines() {
        if line.starts_with("Depth-matrix: ") {
            crate::output::print_stdout_line(&crate::output::ok_line(line));
        } else {
            crate::output::print_stdout_line(line);
        }
    }
}

/// The `-V` payload in its two terminal shapes, separated so the color
/// law is testable without capturing stdout (the zelynic precedent):
/// the brand-wrapped header lines and the PLAIN build-facts body. Each
/// header line carries its own brand wrap — the single-line law — and
/// the body carries no color wrap by construction, so the
/// estate-parity law (default terminal color below the description)
/// cannot regress at the print site.
fn version_report_payload() -> (String, String) {
    (
        format!(
            "{}\n{}",
            crate::output::brand(&format!("zenictra: v{}", crate::info::build::VERSION)),
            crate::output::brand(ABOUT),
        ),
        version_body(),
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
    version = long_version(),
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
    /// session and the `/dev/uinput` write grant (the udev uaccess
    /// rule — `zenictra setup` prints the recipe).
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

    /// Print the setup LEDGER: the canonical udev rule and systemd
    /// units, embedded with their blake3, the copy-paste commands,
    /// the read-only contract.
    ///
    /// The binary never writes system files: setup prints the
    /// recipe; you or your packager apply it. `--check` probes this
    /// machine honestly (exit 0 only when every row is OK);
    /// `--emit <section>` prints one canonical file verbatim for
    /// redirection; `--json` is the machine-readable verdict
    /// surface.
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

    /// Render the provenance depth-matrix report.
    ///
    /// The six verification depths over the masked signature
    /// layers. Only AUTHENTIC exits 0; UNSIGNED and TAMPERED exit 1,
    /// so release lanes and scripts gate on the verdict's exit code.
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
    /// needs: the Wayland session, the uinput grant), and the tap's
    /// live state. Exit 1 when any verdict fails, so scripts gate
    /// on it.
    Doctor,
}
