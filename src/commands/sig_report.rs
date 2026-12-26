// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The sig report's RENDER half (night-cybercryo-3, the 600-LOC
//! split): the row ids, the ladder's verdict and error texts, the
//! full report render, and the print lane — moved verbatim from
//! sig.rs, which keeps the depth TYPES and the collection. One
//! concern per file: sig.rs collects the facts, this file speaks
//! them.

use super::{SigLadder, SigVerdict, attest_log_line, collect_ladder};

/// The row's depth id from its name (D0..D5 by position contract —
/// the names are unique and row-ordered).
pub(crate) fn row_depth_id(name: &str) -> &'static str {
    match name {
        "runtime-identity" => "D0",
        "embedded-marker" => "D1",
        "anchor-integrity" => "D2",
        "binary-self-hash" => "D3",
        "tap-object" => "D4",
        _ => "D5",
    }
}

impl SigLadder {
    /// The verdict line's body: AUTHENTIC with the verified count
    /// (naming the unavailable depths when a lane cannot run here),
    /// UNSIGNED for the lone-unsigned-D5 shape, or TAMPERED naming
    /// the first refusing depth and its reason (the zejtron shapes).
    pub(super) fn verdict_text(&self) -> String {
        match self.verdict {
            SigVerdict::Authentic => {
                let mut line = format!("SIGNATURE: AUTHENTIC ({}/6 depths verified", self.verified);
                if !self.unavailable.is_empty() {
                    line.push_str(&format!(
                        "; {} unavailable on this host",
                        self.unavailable.join(", ")
                    ));
                }
                line.push(')');
                line
            }
            SigVerdict::Unsigned => {
                format!("SIGNATURE: UNSIGNED ({}/6 depths verified)", self.verified)
            }
            SigVerdict::Tampered => match &self.refused_first {
                Some((id, name, reason)) => {
                    format!("SIGNATURE: TAMPERED ({id} {name} — {reason})")
                }
                None => "SIGNATURE: TAMPERED (no depth named - report the shape)".to_owned(),
            },
        }
    }

    /// The error lane's body (the zejtron run() match): the unsigned
    /// class names the missing link; the tamper class names the first
    /// refusing depth and its reason. Both ride the labeled error
    /// lane before the exit — the verdict IS the error surface.
    pub(super) fn error_line(&self) -> String {
        match self.verdict {
            SigVerdict::Authentic => "SIGNATURE: AUTHENTIC reached the error surface".to_owned(),
            SigVerdict::Unsigned => format!(
                "SIGNATURE: UNSIGNED ({}/6 depths verified) - a missing provenance link, \
                 not a modification; releases still bind to signed commits/tags",
                self.verified
            ),
            SigVerdict::Tampered => match &self.refused_first {
                Some((id, _, reason)) => format!("SIGNATURE: TAMPERED ({id}: {reason})"),
                None => "SIGNATURE: TAMPERED (no depth named - report the shape)".to_owned(),
            },
        }
    }
}

/// Run the six-depth ladder and render the full report block.
///
/// The text is stable by contract (tests pin its shape, like the `-V`
/// report): the purple banner header, six depth rows, an identity
/// field block, then the verdict. Exit code is the dispatcher's job
/// (`print_sig_report` exits 1 on both non-authentic classes — the
/// family's any-failed-depth contract), so the report itself stays
/// side-effect free.
fn render_report(ladder: &SigLadder) -> String {
    let mut text = String::new();
    text.push_str(&crate::output::section("zenictra signature — depth matrix"));
    text.push('\n');
    // The family's row frame (the zejtron byte shape, column-aligned
    // with the zyntralium sibling — night-cybergym-13): the depth id
    // and name pad to column 22, the status word follows, then the
    // em-dash and the detail — `D5 commit-signature  refused — ...`.
    // The sibling renders `D{i} {name:<18} {status}` (3 + 18 + 1 =
    // 22); padding the joined `D{i} name` to 22 lands the status word
    // on the same column in both, so the two depth matrices read as
    // one family column-for-column.
    for (i, row) in ladder.rows.iter().enumerate() {
        text.push_str(&format!("{:<22}", format!("D{i} {}", row.name)));
        text.push_str(&format!("{} — {}\n", row.status.word(), row.detail));
    }
    text.push('\n');
    // night-ux-orion-2: the field block carries the holder (the year-
    // free claim above) and the contact line extracted from the
    // materialized authors layer's bracketed address. The extraction
    // fails soft and honestly: a tampered authors layer renders
    // "unknown" or omits the contact line, and the depth rows above
    // already name the failure. The address exists at rest only as
    // masked u64 words (night-remake-1), so the artifact's strings(1)
    // sweep still finds no claim to strip. Every fact here rode the
    // SAME provenance pass the rows verified (the single-pass
    // invariant — no second unmask in the render path).
    text.push_str(&format!("identity    {}\n", ladder.identity_display));
    if !ladder.contact.is_empty() {
        text.push_str(&format!("contact     {}\n", ladder.contact));
    }
    text.push_str(&format!(
        "fingerprint fp={:016x} (fnv1a64, dual-layer)\n",
        crate::info::signature::manifest_fingerprint()
    ));
    text.push_str(&format!("anchor      b3:{}\n", ladder.anchor_hex));
    let commit = crate::info::build::build_hash();
    if commit == "unknown" {
        text.push_str("commit      unknown\n");
    } else {
        text.push_str(&format!("commit      {commit}\n"));
    }
    text.push_str(&format!(
        "build-time  {}\n",
        crate::info::build::build_time()
    ));
    // night-netrunner-Z1: the transparency log's replay verdict —
    // HOST state, not artifact integrity, so it rides the field
    // block instead of the ladder (an absent log is the honest
    // "attach has not run on this host", never a failed depth; a
    // BROKEN chain is named by line — someone edited the history).
    let chain = crate::ebpf::attest::log::verify_chain(std::path::Path::new(
        crate::ebpf::attest::log::ATTEST_LOG_PATH,
    ));
    text.push_str(&attest_log_line(&chain));
    text.push('\n');
    text.push_str(&format!("verdict: {}\n", ladder.verdict_text()));
    // night-dragon-fly-1: the unsigned class carries its own note —
    // the verdict names the missing link honestly, and the self-hash
    // note below stays the closing line for every verdict.
    if ladder.verdict == SigVerdict::Unsigned {
        text.push_str(
            "note: an unsigned commit is a missing provenance link, not a\n\
             modification — every integrity depth above verifies; releases\n\
             still bind to signed commits/tags.\n",
        );
    }
    // The tail carries NO trailing newline (night-sig-tail-1): the
    // terminator is print_stdout_line's to own, the same convention
    // the -V report rides — sig_report's text ending in '\n' made the
    // printer add a second one, and the report closed with two blank
    // lines where -V closes with none.
    text.push_str("note: the self-hash is a fingerprint to compare against a\n");
    text.push_str("published release hash; it cannot embed its own digest.");

    text
}

/// The stable test seam: the report text and the verdict, rendered
/// from one collected ladder — the printer and the seam share the
/// same pass (the printer collects, the seam renders), so the seam
/// never re-collects and the printer never orphans it.
#[must_use]
pub(crate) fn sig_report(ladder: &SigLadder) -> (String, SigVerdict) {
    (render_report(ladder), ladder.verdict)
}

/// Print the report and gate the exit code on the verdict (scripts
/// and release lanes read the code, not the prose): only AUTHENTIC
/// exits 0 — UNSIGNED and TAMPERED both exit 1 as a runtime failure
/// with the labeled error line (night-independent-9, the zejtron
/// night-hit-2 family law; usage errors keep this tree's exit 2, so
/// a fleet script reads "signature failure" as 1 from every
/// sibling).
pub(crate) fn print_sig_report() {
    let ladder = collect_ladder();
    let (text, verdict) = sig_report(&ladder);
    crate::output::print_stdout_line(&text);
    if verdict != SigVerdict::Authentic {
        // Flush the report before the hard exit: the verdict IS the
        // error surface, and a swallowed buffer would hide it.
        use std::io::Write;
        let _ = std::io::stdout().flush();
        crate::output::error(ladder.error_line());
        std::process::exit(1);
    }
}
