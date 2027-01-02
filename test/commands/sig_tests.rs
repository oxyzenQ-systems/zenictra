// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

// sig_tests.rs — the `sig` command's pins (the Pattern C test tree),
// re-cut at night-critical-estate-2 for the identity and integrity
// display. The facts are collected from the REAL test binary and the
// REAL host log path (absent on a build seat), so these pins run
// against the shipped surfaces, never a fixture ladder.

use super::*;

/// The facts of this test binary: the owner mark is intact, its
/// fields are the canonical identity, and the executable digest is a
/// 64-hex SHA-256.
#[test]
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
    assert!(
        hex.bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    );
}

/// The report's shape: the section banner, the owner mark's state,
/// the identity fields, the build facts, the digest block, the
/// external verification commands naming THIS repository and the
/// real release workflow, the honesty note, and the log line — and
/// no verdict wording from the retired ladder.
#[test]
fn report_shape_is_stable() {
    let facts = collect_facts();
    let text = sig_report::render(&facts);
    for line in [
        "Owner Mark:  EMBEDDED",
        ".oxyzenq.owner",
        "Author:      rezky_nightky (oxyzenQ)",
        "Publisher:   oxyzenQ-systems",
        "License:     AGPL-3.0-only OR LicenseRef-Commercial",
        "Binary SHA-256:",
        "gh attestation verify ./zenictra-v",
        "--repo oxyzenQ-systems/zenictra",
        "--signer-workflow .github/workflows/release.yml",
        "sha256sum -c SHA256SUMS",
        "Embedded identity is attribution, not proof of authenticity.",
        "attest-log  ",
    ] {
        assert!(text.contains(line), "the report carries {line:?}:\n{text}");
    }
    for retired in ["AUTHENTIC", "TAMPERED", "Depth-matrix", "Official Build"] {
        assert!(
            !text.contains(retired),
            "no verdict wording may return: {retired}"
        );
    }
    assert!(
        !text.contains('\x1b') || text.contains("[0;"),
        "color only through the banner lane"
    );
}

/// The external verification command names the exact published
/// artifact name this release lane ships (one musl leg).
#[test]
fn the_attestation_command_names_the_shipped_archive() {
    let text = sig_report::render(&collect_facts());
    assert!(text.contains(&format!(
        "./zenictra-v{}-linux-amd64-v3-musl.tar.gz",
        crate::info::identity::VERSION
    )));
}

/// The log line's honest shapes: absent, a record with a seal, a
/// `none` seal named as the gap, and a malformed last record named by
/// its text.
#[test]
fn attest_log_line_renders_its_honest_shapes() {
    let base = collect_facts();
    let with = |records, last_seal| SigFacts {
        log: crate::ebpf::attest::log::LogSummary { records, last_seal },
        ..collect_facts()
    };
    let absent = sig_report::attest_log_line(&with(0, Ok(None)));
    assert_eq!(
        absent,
        "attest-log  absent — attach has not run on this host\n"
    );

    let seal = crate::ebpf::attest::log::AdmissionSeal {
        tag: 0x0123_4567_89ab_cdef,
        verified_insns: 114,
        xlated_len: 912,
        jited_len: 880,
    };
    let one = sig_report::attest_log_line(&with(1, Ok(Some(seal))));
    assert_eq!(
        one,
        "attest-log  1 record on this host, last seal 0123456789abcdef:114:912:880\n"
    );
    let many = sig_report::attest_log_line(&with(3, Ok(Some(seal))));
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
    let _ = base;
}
