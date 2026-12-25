// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Centralised error/warning formatting and the semantic color tiers
//! (the zylaxion lane, trimmed to zenictra's surfaces).
//!
//! All user-facing error and warning messages go through these helpers
//! to guarantee a consistent prefix and one palette:
//!
//!   - errors:   `zenictra: error: <message>` — bold red label, red body
//!   - warnings: `zenictra: warning: <message>` — bold yellow label,
//!     yellow body
//!
//! This matches the GNU coding-standard convention used by `gcc`,
//! `clang`, `make`, etc., and makes it trivial for users to `grep`
//! zenictra's output for errors.
//!
//! # The palette (night-improve-6, the family contract)
//!
//! The zelynic owner color contract, shared across the toolchain so
//! application-rendered output looks like one tool:
//!
//!   - brand purple `#A855F7` — section headers and the version-report
//!     header lines
//!   - error red `#FF5A5A` — the labeled error lane (softer than pure
//!     alarm red, kept readable on black)
//!   - warning yellow `#FFEB3C` — the warning lane
//!   - calm grey `#8B8B8B` — the subordinate tier: passive suggestions
//!     inside an error block explain instead of alarming
//!   - status green `#50FA7B` — affirmative verdicts (the
//!     `Depth-matrix:` line's status=verified shape is the one -V body
//!     line that rides this tier)
//!
//! # The tail law (night-sig-tail-1, night-sig-tail-2)
//!
//! Every report and every stream closes with exactly ONE newline, on
//! the last content line: the emitters own the terminator, caller
//! texts never carry a trailing `\n` of their own (a caller that does
//! double-spaces the tail — the sig bug class). Blank lines separate
//! sections inside a report (the `{}\n` section-header idiom); they
//! never CLOSE a report.
//!
//! # Capability gate
//!
//! One gate per stream, no depth ladder: color renders only when THAT
//! stream is a terminal, `NO_COLOR` is unset and `CLICOLOR != 0`.
//! Truecolor escapes ride the same approximation rule as clap's probe
//! — a 16-color terminal approximates the RGB triplets itself. Every
//! emitter is broken-pipe-safe: a failed write is dropped, never a
//! panic (the zelynic `println_safe` semantic — `zenictra -V | head`
//! must not die on SIGPIPE-by-panic).

use std::io::{IsTerminal, Write};

/// Error red `#FF5A5A` — bold label prefix, red body.
pub(crate) const ERROR_OPEN: &str = "\x1b[38;2;255;90;90m";
/// Error red, bold — the label token itself.
pub(crate) const ERROR_BOLD_OPEN: &str = "\x1b[1;38;2;255;90;90m";
/// Warning yellow `#FFEB3C` — bold label prefix, yellow body.
const WARN_OPEN: &str = "\x1b[38;2;255;235;60m";
/// Warning yellow, bold — the label token itself.
pub(crate) const WARN_BOLD_OPEN: &str = "\x1b[1;38;2;255;235;60m";
/// Brand purple `#A855F7`, bold — section headers.
pub(crate) const BRAND_OPEN: &str = "\x1b[1;38;2;168;85;247m";
/// Calm grey `#8B8B8B` — the passive-suggestion tier.
pub(crate) const GREY_OPEN: &str = "\x1b[38;2;139;139;139m";
/// Status green `#50FA7B` — affirmative verdicts and runnable tips.
pub(crate) const OK_OPEN: &str = "\x1b[38;2;80;250;123m";
/// Status green `#50FA7B`, bold — the verdict TOKEN tier
/// (night-cybergym-13, the sibling's ok_bold shape: the doctor's
/// YES / SUPPORTED / FULL-LIFE class).
pub(crate) const OK_BOLD_OPEN: &str = "\x1b[1;38;2;80;250;123m";
/// Brand purple `#A855F7`, regular weight — the version-report header
/// weight (the cosmostrix `version_report()` parity; the bold variant
/// above stays the section-banner weight).
const BRAND_REGULAR_OPEN: &str = "\x1b[38;2;168;85;247m";
pub(crate) const RESET: &str = "\x1b[0m";

/// Whether stderr may carry color: a TTY, `NO_COLOR` unset, and
/// `CLICOLOR != 0` (checked once per call — these paths are cold).
pub(crate) fn color_enabled() -> bool {
    if !std::io::stderr().is_terminal() {
        return false;
    }
    if std::env::var_os("NO_COLOR").is_some() {
        return false;
    }
    match std::env::var("CLICOLOR") {
        Ok(v) => v != "0",
        Err(_) => true,
    }
}

/// Whether stdout may carry color: a TTY, `NO_COLOR` unset, and
/// `CLICOLOR != 0` (the exact stderr rule, stdout-scoped). The report
/// surfaces gate their spans on THIS probe, never the stderr one —
/// the two gates disagree exactly when one stream is a terminal and
/// the other is not (`zenictra sig | grep verdict` on an interactive
/// shell must not leak ANSI into the pipe).
pub(crate) fn stdout_color_enabled() -> bool {
    if !std::io::stdout().is_terminal() {
        return false;
    }
    if std::env::var_os("NO_COLOR").is_some() {
        return false;
    }
    match std::env::var("CLICOLOR") {
        Ok(v) => v != "0",
        Err(_) => true,
    }
}

/// Broken-pipe-safe stderr write: a failed write is dropped, never a
/// panic (the zelynic `eprintln_safe` semantic).
pub(crate) fn emit(text: &str) {
    let mut err = std::io::stderr().lock();
    let _ = err.write_all(text.as_bytes());
    let _ = err.write_all(b"\n");
}

/// Print an error message to stderr in the standard format.
///
/// Format: `zenictra: error: <message>\n` — bold red label, red body.
/// Suggestion lines inside a multi-line body (`tip:`, `hint:`, `fix:`)
/// ride the calm-grey tier; a tip quoting a runnable command rides the
/// status-green tier.
#[inline]
pub fn error(msg: impl AsRef<str>) {
    emit_labeled("error", ERROR_BOLD_OPEN, ERROR_OPEN, msg.as_ref());
}

/// Print a warning message to stderr in the standard format.
///
/// Format: `zenictra: warning: <message>\n` — bold yellow label,
/// yellow body, the same suggestion-line classification as errors.
#[inline]
pub fn warning(msg: impl AsRef<str>) {
    emit_labeled("warning", WARN_BOLD_OPEN, WARN_OPEN, msg.as_ref());
}

/// The labeled lane renderer. Line 0 carries the GNU label; the body
/// is wrapped per line — suggestion lines demote to the calm tier,
/// runnable tips promote to green, everything else rides the lane
/// color. Mono mode reproduces the exact plain prefix byte-for-byte.
fn emit_labeled(label: &str, label_open: &str, body_open: &str, msg: &str) {
    if !color_enabled() {
        emit(&format!("zenictra: {label}: {msg}"));
        return;
    }
    let mut out = String::with_capacity(msg.len() + 64);
    for (i, line) in msg.lines().enumerate() {
        if i == 0 {
            out.push_str(&format!(
                "{label_open}zenictra: {label}:{RESET} {body_open}{line}{RESET}"
            ));
        } else {
            out.push_str(&wrap_body_line(line, body_open));
        }
        out.push('\n');
    }
    out.pop(); // no trailing newline — emit adds it
    emit(&out);
}

/// Classify and color one continuation line of a labeled block.
fn wrap_body_line(line: &str, body_open: &str) -> String {
    let t = line.trim_start();
    let is_suggestion = t.starts_with("tip:")
        || t.starts_with("hint:")
        || t.starts_with("fix:")
        || t.starts_with("did you mean");
    let is_runnable = (t.contains("'zenictra ") || t.contains("'cargo ")) && is_suggestion;
    if is_runnable {
        format!("{OK_OPEN}{line}{RESET}")
    } else if is_suggestion {
        format!("{GREY_OPEN}{line}{RESET}")
    } else {
        format!("{body_open}{line}{RESET}")
    }
}

// ── verdict and tier helpers (the stdout report lane) ───────────────
//
// These helpers decorate STDOUT report lines — the sig ladder's rows
// and the version report's Depth-matrix verdict — so they gate on the
// STDOUT capability probe, not the stderr one. The two gates disagree
// exactly when one stream is a terminal and the other is not; the
// stdout gate keeps pipes byte-identical plain.

/// An affirmative verdict line — status green. The Depth-matrix line
/// rides this tier on a color-capable stdout (night-signature-
/// advanced-1: it is the affirmative verdict of the embedded
/// provenance, not a build fact).
pub fn ok_line(text: &str) -> String {
    if !stdout_color_enabled() {
        return text.to_string();
    }
    format!("{OK_OPEN}{text}{RESET}")
}

/// A failed verdict line — error red.
pub fn fail_line(text: &str) -> String {
    if !stdout_color_enabled() {
        return text.to_string();
    }
    format!("{ERROR_OPEN}{text}{RESET}")
}

/// A caution verdict line — warning yellow.
pub fn warn_line(text: &str) -> String {
    if !stdout_color_enabled() {
        return text.to_string();
    }
    format!("{WARN_OPEN}{text}{RESET}")
}

/// The report banner: the family's one title-line shape, the sibling
/// zejtron's banner law — `━━━ <title> ━━━` in brand purple bold.
/// Every report surface opens with this exact frame, so the family
/// reads as one family — one line, one purple, one frame.
pub fn section(text: &str) -> String {
    if !stdout_color_enabled() {
        return format!("━━━ {text} ━━━");
    }
    format!("{BRAND_OPEN}━━━ {text} ━━━{RESET}")
}

/// A passive suggestion line (`fix: ...`) — calm grey.
pub fn tip_line(text: &str) -> String {
    if !stdout_color_enabled() {
        return text.to_string();
    }
    format!("{GREY_OPEN}{text}{RESET}")
}

/// The report row law (night-cybergym-13, the zyntralium family
/// shape): a two-space indent, the label left-padded to eleven
/// columns, one space, the value — `  Kernel:     5.10.134-...`.
/// The doctor's every fact row renders through this one helper, so
/// the geometry cannot drift per row, and the sibling's own
/// `field()` renders the identical bytes.
pub fn field(label: &str, value: &str) -> String {
    format!("  {:<11} {}", label, value)
}

/// A verdict TOKEN in status green, bold (night-cybergym-13, the
/// sibling's ok_bold shape): the doctor's YES / SUPPORTED /
/// FULL-LIFE class. Tokens, never whole lines — the fact row's
/// label and prose stay default, exactly the way the sibling
/// tiers its categorical rows. Plain text when stdout cannot
/// carry color.
pub fn ok_bold(text: &str) -> String {
    if !stdout_color_enabled() {
        return text.to_string();
    }
    format!("{OK_BOLD_OPEN}{text}{RESET}")
}

/// A verdict TOKEN in error red, bold (night-cybergym-13, the
/// sibling's error_bold shape): the doctor's NO / NOT SUPPORTED
/// class. Plain text under a pipe or `NO_COLOR`.
pub fn error_bold(text: &str) -> String {
    if !stdout_color_enabled() {
        return text.to_string();
    }
    format!("{ERROR_BOLD_OPEN}{text}{RESET}")
}

/// A verdict TOKEN in warning yellow, bold (night-cybergym-13, the
/// sibling's warn_bold shape): the doctor's caution class (Root's
/// NO, the Warnings header and bullets). Plain text under a pipe
/// or `NO_COLOR`.
pub fn warn_bold(text: &str) -> String {
    if !stdout_color_enabled() {
        return text.to_string();
    }
    format!("{WARN_BOLD_OPEN}{text}{RESET}")
}

/// Broken-pipe-safe stdout write + newline: a failed write is dropped,
/// never a panic (the zelynic `println_safe` semantic — `zenictra -V |
/// head -1` must not kill the process with SIGPIPE-by-panic).
pub fn print_stdout_line(text: &str) {
    let mut out = std::io::stdout().lock();
    let _ = out.write_all(text.as_bytes());
    let _ = out.write_all(b"\n");
}

/// Broken-pipe-safe stdout write WITHOUT a trailing newline: for the
/// buffers that carry their own newlines. A failed write is dropped,
/// never a panic — the same semantic as [`print_stdout_line`],
/// byte-for-byte what the caller passes.
pub fn print_stdout_raw(text: &str) {
    let mut out = std::io::stdout().lock();
    let _ = out.write_all(text.as_bytes());
}

/// A single-line brand span — brand purple `#A855F7`, regular weight
/// (the cosmostrix `version_report()` parity): the version report's
/// header lines each ride their OWN wrap, never one wrap around a
/// joined multi-line header — a multi-line span paints every line
/// after the first with it (the zelynic night-dragon-maintenance-8
/// field report), so the helper refuses one in debug builds. Plain
/// text when stdout is not a color-capable terminal.
pub fn brand(text: &str) -> String {
    debug_assert!(
        !text.contains('\n'),
        "color helpers wrap single lines only — a multi-line msg paints \
         every line after the first with it; split the lines and wrap each"
    );
    if !stdout_color_enabled() {
        return text.to_string();
    }
    format!("{BRAND_REGULAR_OPEN}{text}{RESET}")
}

/// The clap render's one gate: the styled blob paints ANSI only when
/// the stderr gate is on — the same probe every other stderr surface
/// uses, so the clap error lanes cannot disagree with the
/// application's own lanes (one color law). Broken-pipe-safe: a
/// failed write is dropped, never a panic (night-masterzen-1, the
/// zylaxion UX-bridge port).
pub(crate) fn print_stderr_render(rendered: &clap::builder::StyledStr) {
    let text = if color_enabled() {
        rendered.ansi().to_string()
    } else {
        rendered.to_string()
    };
    let mut err = std::io::stderr().lock();
    let _ = err.write_all(text.as_bytes());
}
