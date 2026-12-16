// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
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
/// moves when a release lands in a new calendar year (2025-2027 for a
/// 2027 release) and freezes the day the claim changes hands — the
/// range never loses its first year. The owner's name rides plain
/// here by the sibling's precedent: every source header already
/// carries it, and the masking law (night-signature-advanced-1)
/// protects the Signature manifest's claim wording, not the owner
/// credit.
const COPYRIGHT_LINE: &str = "Copyright (c) 2025-2026 rezky_nightky (oxyzenQ)";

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
#[path = "../test/cli/version_report_tests.rs"]
mod tests;
