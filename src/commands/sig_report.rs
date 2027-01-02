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

/// Render the full report. The text is stable by contract (the tests
/// pin its shape, like the `-V` report): the section header, the
/// owner mark's state, the identity rows and the toolchain rows in
/// the shared fifteen-column geometry, the running image's SHA-256,
/// the D4 row, the external verification commands, the closing
/// honesty note, then the host's attestation log summary.
pub(crate) fn render(facts: &SigFacts) -> String {
    use crate::output::row;
    let mut text = String::new();
    text.push_str(&crate::output::section("zenictra — identity and integrity"));
    text.push('\n');
    text.push_str(&format!(
        "{:<15} {}  ({}, record v{}, trailing SHA-256 {})\n",
        "Owner Mark:",
        facts.mark_word,
        crate::info::mark::SECTION,
        crate::info::mark::VERSION,
        if facts.intact {
            "agrees"
        } else {
            "disagrees or unreadable"
        }
    ));
    if let Some(f) = &facts.fields {
        let [[compiler, ebpf_rustc, bpf_linker]] = [facts.toolchain.values()];
        for (label, value) in [
            ("Project:", format!("{} {}", f.project, f.version)),
            ("Commit:", f.commit.clone()),
            ("Build:", f.build.clone()),
            ("Compiler:", compiler.to_string()),
            ("eBPF rustc:", ebpf_rustc.to_string()),
            ("bpf-linker:", bpf_linker.to_string()),
            ("Owner:", f.author.clone()),
            ("Publisher:", f.publisher.clone()),
            ("License:", f.license.clone()),
            ("Source:", f.repository.clone()),
        ] {
            text.push_str(&row(label, &value));
        }
    } else {
        text.push_str(&format!(
            "{:<15} the record's fields cannot be read — see the state above\n",
            ""
        ));
    }
    let digest = match &facts.binary_sha256 {
        Ok(hex) => hex.clone(),
        Err(why) => format!("unavailable: {why}"),
    };
    text.push_str(&row("Binary SHA-256:", &digest));
    text.push_str(&tap_object_line(
        crate::ebpf::attest::TAP_OBJECT_NAME,
        &facts.tap_object,
    ));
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

/// D4 — one row per embedded object: the object's name and the
/// SHA-256 of its embedded bytes, PASS only when that digest equals
/// the build's stamp. A mismatch names both digests; a binary built
/// without a stamp names that. The row states a fact about the
/// bytes in this binary and nothing about who built them.
pub(crate) fn tap_object_line(name: &str, verdict: &TapObjectVerdict) -> String {
    match verdict {
        TapObjectVerdict::Intact { sha256 } => {
            format!("D4 eBPF-object-integrity  PASS — {name} SHA-256 {sha256}\n")
        }
        TapObjectVerdict::Mismatch { embedded, stamped } => format!(
            "D4 eBPF-object-integrity  FAIL — {name} SHA-256 {embedded}, the build stamped \
             {stamped}\n"
        ),
        TapObjectVerdict::Unstamped { embedded } => format!(
            "D4 eBPF-object-integrity  FAIL — {name} SHA-256 {embedded}, the build stamped no \
             digest\n"
        ),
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
