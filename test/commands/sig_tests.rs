// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

// sig_tests.rs — the `sig` command's pins (the Pattern C test tree),
// re-cut at night-critical-estate-2 for the identity and integrity
// display. The render tests build their facts directly — the render
// half is pure, so no test of it touches a file (the `commands::`
// family runs under Miri, where file access is refused). One test
// collects the REAL facts of the test binary and is ignored under
// Miri by name, the way every file-backed pin in this tree is.

use super::*;

/// A fixture seal: a stable tag and the three counts.
fn fixture_seal() -> crate::ebpf::attest::log::AdmissionSeal {
    crate::ebpf::attest::log::AdmissionSeal {
        tag: 0x0123_4567_89ab_cdef,
        verified_insns: 114,
        xlated_len: 912,
        jited_len: 880,
    }
}

/// Fixture facts: an intact mark carrying the canonical identity, a
/// fixed digest, and a log with one sealed record.
fn fixture_facts() -> SigFacts {
    SigFacts {
        toolchain: crate::info::build::Toolchain {
            rustc: "rustc 1.101.0 (4fe83d837 2026-12-22)",
            ebpf_rustc: Some("nightly-2026-09-18"),
            bpf_linker: Some("0.11.1"),
        },
        mark_word: "EMBEDDED",
        fields: Some(crate::info::mark::MarkFields::canonical(
            "local-linux-amd64-musl".into(),
            "0123456".into(),
            "x86_64-unknown-linux-musl".into(),
        )),
        binary_sha256: Ok("ab".repeat(32)),
        tap_object: crate::ebpf::attest::TapObjectVerdict::Intact {
            sha256: "cd".repeat(32),
        },
        log: crate::ebpf::attest::log::LogSummary {
            records: 1,
            last_seal: Ok(Some(fixture_seal())),
        },
        intact: true,
    }
}

/// The report's shape: the section banner, the owner mark's state,
/// the identity fields, the build facts, the digest block, the
/// external verification commands naming THIS repository and the
/// real release workflow, the honesty note, and the log line — and
/// no verdict wording from the retired ladder.
#[test]
fn report_shape_is_stable() {
    let text = sig_report::render(&fixture_facts());
    let digest = "ab".repeat(32);
    for line in [
        "Owner Mark:     EMBEDDED  (.oxyzenq.owner, record v1, trailing SHA-256 agrees)\n",
        "Project:        zenictra 80.0.0\n",
        "Commit:         0123456\n",
        "Build:          local-linux-amd64-musl\n",
        "Owner:          rezky_nightky (oxyzenQ)\n",
        "Publisher:      oxyzenQ-systems\n",
        "License:        AGPL-3.0-only OR LicenseRef-Commercial\n",
        "Compiler:       rustc 1.101.0 (4fe83d837 2026-12-22)\n",
        "eBPF rustc:     nightly-2026-09-18\n",
        "bpf-linker:     0.11.1\n",
        "Binary SHA-256: ",
        digest.as_str(),
        &format!(
            "D4 eBPF-object-integrity  PASS — zenictra-tap SHA-256 {}\n",
            "cd".repeat(32)
        ),
        "gpg --verify zenictra-v80.0.0-linux-amd64-v3-musl.tar.gz.asc \\\n",
        "sha256sum --check zenictra-v80.0.0-linux-amd64-v3-musl.tar.gz.sha256sum\n",
        "gh attestation verify ./zenictra-v",
        "--repo oxyzenQ-systems/zenictra",
        "--signer-workflow .github/workflows/release.yml",
        "Embedded identity is attribution, not proof of authenticity.\n",
        "attest-log  1 record on this host, last seal 0123456789abcdef:114:912:880",
    ] {
        assert!(text.contains(line), "the report carries {line:?}:\n{text}");
    }
    for retired in ["AUTHENTIC", "TAMPERED", "Depth-matrix", "Official Build"] {
        assert!(
            !text.contains(retired),
            "no verdict wording may return: {retired}"
        );
    }
}

/// The external verification command names the exact published
/// artifact this release lane ships (one musl leg).
#[test]
fn the_attestation_command_names_the_shipped_archive() {
    let text = sig_report::render(&fixture_facts());
    assert!(text.contains(&format!(
        "./zenictra-v{}-linux-amd64-v3-musl.tar.gz",
        crate::info::identity::VERSION
    )));
}

/// A digest that cannot be computed renders as a named absence, never
/// as a digest; a mark that is not intact renders its state word and
/// no fields.
#[test]
fn unavailable_facts_render_as_named_absences() {
    let mut facts = fixture_facts();
    facts.binary_sha256 = Err("cannot open the image".into());
    assert!(sig_report::render(&facts).contains("unavailable: cannot open the image"));
    facts.mark_word = "UNREADABLE";
    facts.fields = None;
    facts.intact = false;
    let text = sig_report::render(&facts);
    assert!(text.contains("Owner Mark:     UNREADABLE"));
    assert!(text.contains("the record's fields cannot be read"));
    assert!(!text.contains("Owner:          "));
}

/// The D4 row's failing shapes: a mismatch names the embedded digest
/// and the build's stamp; an unstamped build names the gap. Neither
/// carries the PASS word.
#[test]
fn the_d4_row_names_a_mismatch_and_a_missing_stamp() {
    let with = |tap_object| SigFacts {
        tap_object,
        ..fixture_facts()
    };
    let mismatch = sig_report::render(&with(crate::ebpf::attest::TapObjectVerdict::Mismatch {
        embedded: "ab".repeat(32),
        stamped: "cd".repeat(32),
    }));
    assert!(mismatch.contains(&format!(
        "D4 eBPF-object-integrity  FAIL — zenictra-tap SHA-256 {}, the build stamped {}",
        "ab".repeat(32),
        "cd".repeat(32)
    )));
    assert!(!mismatch.contains("D4 eBPF-object-integrity  PASS"));

    let unstamped = sig_report::render(&with(crate::ebpf::attest::TapObjectVerdict::Unstamped {
        embedded: "ab".repeat(32),
    }));
    assert!(unstamped.contains("the build stamped no digest"));
    assert!(!unstamped.contains("D4 eBPF-object-integrity  PASS"));
}

/// The log line's honest shapes: absent, a record with a seal, a
/// `none` seal named as the gap, and a malformed last record named by
/// its text.
#[test]
fn attest_log_line_renders_its_honest_shapes() {
    let with = |records, last_seal| SigFacts {
        log: crate::ebpf::attest::log::LogSummary { records, last_seal },
        ..fixture_facts()
    };
    let absent = sig_report::attest_log_line(&with(0, Ok(None)));
    assert_eq!(
        absent,
        "attest-log  absent — attach has not run on this host\n"
    );

    let one = sig_report::attest_log_line(&with(1, Ok(Some(fixture_seal()))));
    assert_eq!(
        one,
        "attest-log  1 record on this host, last seal 0123456789abcdef:114:912:880\n"
    );
    let many = sig_report::attest_log_line(&with(3, Ok(Some(fixture_seal()))));
    assert!(
        many.starts_with("attest-log  3 records on this host, last seal "),
        "{many}"
    );

    let none = sig_report::attest_log_line(&with(2, Ok(None)));
    assert!(
        none.contains("last seal none — the seat did not answer"),
        "{none}"
    );

    let torn = sig_report::attest_log_line(&with(
        2,
        Err("the last record is not a well-shaped v2 or v3 line: garbled".into()),
    ));
    assert!(
        torn.contains("2 records on this host, the last record is not a well-shaped"),
        "{torn}"
    );
}

/// The facts of this test binary, collected for real: the owner mark
/// is intact, its fields are the canonical identity, the commit is
/// the build stamp, and the executable digest is a 64-hex SHA-256.
/// File-backed (the digest reads the running image), so Miri skips
/// it by name.
#[test]
#[cfg_attr(
    miri,
    ignore = "real file I/O - the executable digest reads the running image"
)]
fn the_facts_of_this_binary_are_intact() {
    let facts = collect_facts();
    assert!(facts.intact, "state: {}", facts.mark_word);
    assert_eq!(facts.mark_word, "EMBEDDED");
    let f = facts.fields.expect("an intact mark carries its fields");
    assert_eq!(f.author, "rezky_nightky (oxyzenQ)");
    assert_eq!(f.publisher, "oxyzenQ-systems");
    assert_eq!(f.commit, crate::info::build::build_hash());
    let hex = facts.binary_sha256.expect("the test image hashes");
    assert_eq!(hex.len(), 64);
    assert!(facts.tap_object.passes(), "{:?}", facts.tap_object);
    assert!(
        hex.bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    );
}
