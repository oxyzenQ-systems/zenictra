// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The `sig` report's RENDER half (night-cybercryo-3, the 600-LOC
//! split; re-cut at night-critical-estate-2): the identity report's
//! text. One concern per file: sig.rs collects the facts and owns the
//! exit law, this file speaks them.

use super::SigFacts;
use crate::ebpf::attest::TapObjectVerdict;

/// The repository the external verification commands name — the
/// canonical source from the identity module, with the scheme and
/// host removed (`oxyzenQ-systems/zenictra`), the form the GitHub
/// CLI's `--repo` takes.
fn repo_slug() -> &'static str {
    let repository = crate::info::identity::REPOSITORY;
    let path = repository.split("://").nth(1).unwrap_or(repository);
    path.strip_prefix("github.com/")
        .or_else(|| path.strip_prefix("www.github.com/"))
        .unwrap_or(path)
}

/// Render the compact integrity report. The text is stable by
/// contract (the tests pin its shape, like the `-V` identity card):
/// the section header, the four presentation rows [D0]-[D3], the
/// external verification commands, the closing honesty note, then
/// the host's attestation log summary. One row, one fact; nothing
/// `-V` already states is repeated.
pub(crate) fn render(facts: &SigFacts) -> String {
    let mut text = String::new();
    text.push_str(&crate::output::section("zenictra — identity and integrity"));
    text.push('\n');
    text.push('\n');
    text.push_str(&owner_mark_row(facts));
    text.push_str(&owner_row(facts));
    text.push_str(&binary_row(facts));
    text.push_str(&object_integrity_row(facts.tap_object.as_ref()));
    text.push('\n');
    let archive = format!(
        "zenictra-v{}-linux-amd64-v3-musl.tar.gz",
        crate::info::identity::VERSION
    );
    text.push_str(
        "Verify a downloaded release against the published record (docs/VERIFY_RELEASE.md):\n",
    );
    text.push_str(&format!(
        "  gpg --verify {archive}.asc \\\n\x20     {archive}\n"
    ));
    text.push_str(&format!("  sha256sum --check {archive}.sha256sum\n"));
    text.push_str(&format!(
        "  gh attestation verify ./{archive} \\\n\
         \x20     --repo {} \\\n\
         \x20     --signer-workflow .github/workflows/release.yml\n",
        repo_slug()
    ));
    text.push_str("Embedded identity is attribution, not proof of authenticity.\n");
    text.push_str(&attest_log_line(facts));
    text
}

/// [D0] — the embedded owner mark's state: `EMBEDDED` when the
/// record in `.oxyzenQ.owner` decodes and its trailing SHA-256
/// agrees; the named state word otherwise.
pub(crate) fn owner_mark_row(facts: &SigFacts) -> String {
    format!(
        "[D0] {}",
        crate::output::row(
            "Owner Mark:",
            &format!(
                "{}  ({}, record v{}, trailing SHA-256 {})",
                facts.mark_word,
                crate::info::mark::SECTION,
                crate::info::mark::VERSION,
                if facts.intact {
                    "agrees"
                } else {
                    "disagrees or unreadable"
                }
            ),
        )
    )
}

/// [D1] — the owner identity the record carries; an unreadable
/// record names the gap, never a guess.
pub(crate) fn owner_row(facts: &SigFacts) -> String {
    format!(
        "[D1] {}",
        crate::output::row(
            "Owner:",
            facts
                .owner
                .as_deref()
                .unwrap_or("unavailable — the record's fields cannot be read"),
        )
    )
}

/// [D2] — the running executable's SHA-256, computed on request; a
/// digest that cannot be computed renders as a named absence.
pub(crate) fn binary_row(facts: &SigFacts) -> String {
    format!(
        "[D2] {}",
        crate::output::row(
            "Binary SHA-256:",
            &match &facts.binary_sha256 {
                Ok(hex) => hex.clone(),
                Err(why) => format!("unavailable: {why}"),
            },
        )
    )
}

/// [D3] — the embedded eBPF object's integrity, one row per
/// embedded object: the object's name and the SHA-256 of its
/// embedded bytes, PASS only when that digest equals the build's
/// stamp. A mismatch names both digests; a binary built without a
/// stamp names that; a NON-eBPF PROJECT renders the estate's exact
/// skip row — a verdict the project cannot make is never faked.
/// The row states a fact about the bytes in this binary and nothing
/// about who built them.
pub(crate) fn object_integrity_row(verdict: Option<&TapObjectVerdict>) -> String {
    match verdict {
        Some(TapObjectVerdict::Intact { sha256 }) => format!(
            "[D3] eBPF-object-integrity  PASS — {} SHA-256 {sha256}\n",
            crate::ebpf::attest::TAP_OBJECT_NAME
        ),
        Some(TapObjectVerdict::Mismatch { embedded, stamped }) => format!(
            "[D3] eBPF-object-integrity  FAIL — {} SHA-256 {embedded}, the build stamped \
             {stamped}\n",
            crate::ebpf::attest::TAP_OBJECT_NAME
        ),
        Some(TapObjectVerdict::Unstamped { embedded }) => format!(
            "[D3] eBPF-object-integrity  FAIL — {} SHA-256 {embedded}, the build stamped no \
             digest\n",
            crate::ebpf::attest::TAP_OBJECT_NAME
        ),
        None => "[D3] skip non-ebpf-project from estate oQs\n".to_string(),
    }
}

/// The host's attestation log summary line — HOST state, not
/// artifact integrity: an absent log is the honest "attach has not
/// run on this host"; a `none` seal is named as the gap it is; a
/// last line that does not parse is named, never guessed.
pub(crate) fn attest_log_line(facts: &SigFacts) -> String {
    let summary = &facts.log;
    if summary.records == 0 {
        return "attest-log  absent — attach has not run on this host\n".to_string();
    }
    let head = format!(
        "attest-log  {} record{} on this host",
        summary.records,
        if summary.records == 1 { "" } else { "s" }
    );
    match &summary.last_seal {
        Ok(Some(seal)) => format!(
            "{head}, last seal {}\n",
            crate::ebpf::attest::log::seal_token(&Some(*seal))
        ),
        Ok(None) => {
            format!("{head}, last seal none — the seat did not answer the admission query\n")
        }
        Err(why) => format!("{head}, {why}\n"),
    }
}
