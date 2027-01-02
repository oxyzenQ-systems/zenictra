// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The `sig` command — the compact integrity report
//! (night-critical-estate-2; the presentation re-cut at
//! night-critical-estate-23 to the owner's D0-D3 numbering; the
//! underlying integrity checks are untouched).
//!
//! `zenictra sig` states facts about THIS binary and never issues an
//! authenticity verdict from them — four rows, one fact each:
//!
//! - [D0] the embedded owner mark's state (`EMBEDDED` when the
//!   record in `.oxyzenQ.owner` decodes and its trailing SHA-256
//!   agrees);
//! - [D1] the owner identity the record carries;
//! - [D2] the running executable's SHA-256, computed here and now
//!   from `/proc/self/exe`;
//! - [D3] the embedded eBPF object's integrity: the embedded bytes
//!   re-hashed in-process and compared with the digest the build
//!   stamped over them. A non-eBPF project carries the estate's
//!   skip row instead of a verdict it cannot make.
//!
//! followed by the exact external verification commands for this
//! repository — the archive's GPG signature, its checksum sidecar,
//! and the GitHub CLI attestation check — because a binary reading
//! its own metadata proves attribution, never authenticity; then
//! the host's attestation log summary (how many attaches this host
//! recorded, and the kernel seal of the last one) — host state, not
//! artifact integrity. The build facts live on `-V`, the build
//! identity card; nothing is stated twice.
//!
//! Exit code: 0 when the owner mark is intact AND the [D3] row
//! passes (or carries the non-eBPF skip); 1 otherwise (an unreadable
//! record, a digest disagreement, or an embedded object that does
//! not hash to its build stamp — the binary was not produced intact
//! by this tree's build, or was edited after it). A registry or
//! local build is not penalized: its mark is as intact as a release
//! build's, and the report never calls a build TAMPERED for lacking
//! a signature it was never given.

use crate::ebpf::attest::TapObjectVerdict;
use crate::ebpf::attest::log::{self, LogSummary};
use crate::info::digest;
use crate::info::owner::{self, OwnerMarkState};

/// Everything the report renders, collected in one pass.
pub(crate) struct SigFacts {
    /// The owner mark's state word.
    pub mark_word: &'static str,
    /// [D1] the owner's display name from the record; `None` when
    /// the record cannot be read.
    pub owner: Option<String>,
    /// [D2] the running executable's SHA-256, or the named failure.
    pub binary_sha256: Result<String, String>,
    /// [D3] the embedded tap object's integrity verdict; `None` for
    /// a non-eBPF project (the estate template's skip row).
    pub tap_object: Option<TapObjectVerdict>,
    /// The host's attestation log summary.
    pub log: LogSummary,
    /// Whether the mark is intact (the exit law's input).
    pub intact: bool,
}

/// Collect the facts: the embedded mark, the owner it names, the
/// executable's digest, the embedded object's [D3] verdict, and the
/// host's attestation log.
pub(crate) fn collect_facts() -> SigFacts {
    let mark = owner::owner_mark();
    let (mark_word, owner, intact) = match mark {
        OwnerMarkState::Intact(mark) => ("EMBEDDED", Some(mark.fields.author.clone()), true),
        other => (other.word(), None, false),
    };
    let binary_sha256 = digest::executable_sha256();
    let log_path = std::path::Path::new(log::ATTEST_LOG_PATH);
    SigFacts {
        mark_word,
        owner,
        binary_sha256,
        // zenictra embeds its eBPF object in every build; a project
        // without one would carry `None` and render the skip row.
        tap_object: Some(crate::ebpf::attest::tap_object_verdict()),
        log: log::summarize(log_path),
        intact,
    }
}

/// The `zenictra sig` verb: render the compact integrity report and
/// exit 1 when the embedded owner mark is not intact or the [D3] row
/// does not pass.
pub fn cmd_sig() {
    let facts = collect_facts();
    let text = sig_report::render(&facts);
    crate::output::print_stdout_line(text.trim_end_matches('\n'));
    let d3_refused = facts
        .tap_object
        .as_ref()
        .is_some_and(crate::ebpf::attest::TapObjectVerdict::passes);
    let d3_refused = !d3_refused && facts.tap_object.is_some();
    if !facts.intact || d3_refused {
        use std::io::Write;
        let _ = std::io::stdout().flush();
        crate::output::error(if !facts.intact {
            format!(
                "the embedded owner mark is {} — this binary's identity record was not produced \
                 intact by this tree's build; the bytes in section {} are unreadable or disagree \
                 with their trailing digest",
                facts.mark_word,
                crate::info::mark::SECTION,
            )
        } else {
            format!(
                "[D3] eBPF-object-integrity FAIL — the embedded {} does not hash to the digest the \
                 build stamped; the binary was edited after it was built, or built outside this \
                 tree's build script",
                crate::ebpf::attest::TAP_OBJECT_NAME,
            )
        });
        std::process::exit(1);
    }
}

// The render half (night-cybercryo-3, the 600-LOC split): the report
// text lives in its own file — the facts and the exit law stay here.
#[path = "sig_report.rs"]
mod sig_report;

#[cfg(test)]
#[path = "../../test/commands/sig_tests.rs"]
mod tests;
