// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

// attest_log_tests.rs — the ebpf/attest/log.rs pins (the Pattern C
// test tree). The record and the summary are exercised through real
// files in the system temp dir: append, summarize, the seal lane
// (night-frontier-Z13), the legacy grammars a host may still carry,
// and the path-security law on the write side. The former hash-chain
// tests left with the chain (night-critical-estate-2).

use super::*;
use std::path::PathBuf;

/// One temp log HOME per test (the append/verify round-trips must
/// never share state through a fixed name), created 0755 by law: the
/// writer's fence judges the log's parent (a world-writable parent
/// such as the system temp dir itself is refused by name), so every
/// test gives its log the shape the shipped path has — a 0755 home
/// the effective user owns, never the umask's answer.
fn temp_log(tag: &str) -> PathBuf {
    use std::os::unix::fs::DirBuilderExt;
    let home = std::env::temp_dir().join(format!(
        "zenictra-attest-log-test-{tag}-{}-{}",
        std::process::id(),
        line!()
    ));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::DirBuilder::new()
        .mode(0o755)
        .create(&home)
        .expect("the test's log home");
    home.join("attestation.log")
}

/// The tests' own cleanup: the log and its home leave together (the
/// home is a per-test directory since the fence judges the parent;
/// remove_dir_all never follows a link inside it).
fn cleanup(path: &Path) {
    if let Some(home) = path.parent() {
        let _ = std::fs::remove_dir_all(home);
    }
}

/// The fixture seal: a stable tag and the three counts.
fn sample_seal() -> AdmissionSeal {
    AdmissionSeal {
        tag: 0x0123_4567_89ab_cdef,
        verified_insns: 114,
        xlated_len: 912,
        jited_len: 880,
    }
}

/// A sample record with stable fields.
fn sample_record(commit: &str, tap_sha256: &str) -> AttestRecord {
    AttestRecord {
        timestamp: "2026-11-23T16:30:00.000Z".to_string(),
        commit: commit.to_string(),
        tap_sha256: tap_sha256.to_string(),
        chain_step: "fentry:input_event".to_string(),
        seal: Some(sample_seal()),
    }
}

#[test]
fn the_seal_token_round_trips_and_refuses_malformed_shapes() {
    let seal = sample_seal();
    let token = seal_token(&Some(seal));
    assert_eq!(token, "0123456789abcdef:114:912:880");
    assert_eq!(seal_of(&record_line(&sample_record("a", "b"))), Some(seal));
    for malformed in [
        "0123456789abcdef:114:912",       // a field short
        "0123456789abcdef:114:912:880:9", // a field long
        "0123456789abcdeg:114:912:880",   // a non-hex tag digit
        "0123456789abcdef:x:912:880",     // a non-decimal count
        "",                               // empty
    ] {
        assert_eq!(
            AdmissionSeal::parse(malformed),
            None,
            "the malformed token {malformed:?} must not parse"
        );
    }
    assert_eq!(seal_token(&None), "none");
}

/// The record line is the documented v3 grammar: six space-free
/// fields, the seal token last, no chain fields.
#[test]
fn the_record_line_is_the_v3_grammar() {
    let line = record_line(&sample_record("089badd", &"a".repeat(64)));
    let tokens: Vec<&str> = line.split_whitespace().collect();
    assert_eq!(tokens.len(), 6, "{line}");
    assert_eq!(tokens[0], "v3");
    assert_eq!(tokens[1], "2026-11-23T16:30:00.000Z");
    assert_eq!(tokens[2], "089badd");
    assert_eq!(tokens[3], "a".repeat(64));
    assert_eq!(tokens[4], "fentry:input_event");
    assert_eq!(tokens[5], "0123456789abcdef:114:912:880");
    let none = record_line(&AttestRecord {
        seal: None,
        ..sample_record("c", "d")
    });
    assert!(none.ends_with(" none"), "{none}");
}

#[test]
#[cfg_attr(
    miri,
    ignore = "real file I/O in the system temp dir - the native CI lane owns it"
)]
fn append_then_summarize_answers_the_records_and_the_last_seal() {
    let path = temp_log("roundtrip");
    append(&path, &sample_record("089badd", &"a".repeat(64))).expect("the first append");
    append(&path, &sample_record("089badd", &"b".repeat(64))).expect("the second append");
    let summary = summarize(&path);
    assert_eq!(summary.records, 2);
    assert_eq!(summary.last_seal, Ok(Some(sample_seal())));
    let text = std::fs::read_to_string(&path).expect("the log reads");
    assert_eq!(text.lines().count(), 2);
    assert!(text.ends_with('\n'), "every record closes with a newline");
    cleanup(&path);
}

/// An absent log is the honest zero-record answer, never an error.
#[test]
fn an_absent_log_summarizes_to_zero_records() {
    let path = temp_log("absent");
    let summary = summarize(&path);
    assert_eq!(summary.records, 0);
    assert_eq!(summary.last_seal, Ok(None));
    cleanup(&path);
}

/// A `none` seal is read as the honest gap it is.
#[test]
#[cfg_attr(
    miri,
    ignore = "real file I/O in the system temp dir - the native CI lane owns it"
)]
fn a_none_seal_summarizes_as_no_seal() {
    let path = temp_log("none-seal");
    append(
        &path,
        &AttestRecord {
            seal: None,
            ..sample_record("089badd", &"a".repeat(64))
        },
    )
    .expect("the append");
    let summary = summarize(&path);
    assert_eq!(summary.records, 1);
    assert_eq!(summary.last_seal, Ok(None));
    cleanup(&path);
}

/// A last line that is not a record is named by its text, never
/// guessed at; blank trailing lines do not count as records.
#[test]
#[cfg_attr(
    miri,
    ignore = "real file I/O in the system temp dir - the native CI lane owns it"
)]
fn a_malformed_last_line_is_named() {
    let path = temp_log("malformed");
    append(&path, &sample_record("089badd", &"a".repeat(64))).expect("the append");
    std::fs::write(
        &path,
        format!(
            "{}garbage line\n\n",
            std::fs::read_to_string(&path).unwrap()
        ),
    )
    .expect("the garbage plants");
    let summary = summarize(&path);
    assert_eq!(summary.records, 2, "blank lines are not records");
    assert!(summary.last_seal.is_err());
    assert!(summary.last_seal.unwrap_err().contains("garbage line"));
    cleanup(&path);
}

/// A host that carries the chained v2 grammar from an earlier
/// binary still has its last seal read; a pre-seal v1 line is named
/// as unreadable for the seal.
#[test]
#[cfg_attr(
    miri,
    ignore = "real file I/O in the system temp dir - the native CI lane owns it"
)]
fn legacy_grammars_are_read_for_their_seal() {
    let path = temp_log("legacy");
    let v2 = format!(
        "v2 2026-11-23T16:30:00.000Z 089badd {} verified:42A3 fentry:input_event \
         0123456789abcdef:114:912:880 {} {}",
        "a".repeat(64),
        "0".repeat(64),
        "1".repeat(64)
    );
    std::fs::write(&path, format!("{v2}\n")).expect("the v2 line plants");
    let summary = summarize(&path);
    assert_eq!(summary.records, 1);
    assert_eq!(summary.last_seal, Ok(Some(sample_seal())));
    std::fs::write(
        &path,
        "v1 2026-11-23T16:30:00.000Z 089badd a 42A3 fentry 000 111\n",
    )
    .expect("the v1 line plants");
    assert!(
        summarize(&path).last_seal.is_err(),
        "a v1 line carries no seal"
    );
    cleanup(&path);
}

// ── night-oQs-1: the path-security law on the write side ──────────────────
//
// attach runs as root and the attestation log is the tree's one
// ROOT-privileged writer at a fixed path. The config plane's read and
// the cooldown stamp's write already ride this fence; these pins hold
// the writer to it: the kernel refuses a link at the path, the fence
// refuses a home or a file someone else could plant in, and a new log
// takes the unprivileged readers' mode by law.

#[test]
#[cfg_attr(
    miri,
    ignore = "real file I/O in the system temp dir - the native CI lane owns it"
)]
fn a_symlink_planted_at_the_log_path_is_refused_and_its_target_untouched() {
    let path = temp_log("symlink");
    let target = path.with_file_name("the-target");
    std::fs::write(&target, b"untouched\n").expect("the target plants");
    std::os::unix::fs::symlink(&target, &path).expect("the symlink plants");
    let rec = sample_record("089badd", &"a".repeat(64));
    let err = append(&path, &rec).expect_err("a symlink at the log path refuses");
    assert_eq!(
        err.raw_os_error(),
        Some(libc::ELOOP),
        "the kernel's own refusal names the link: {err}"
    );
    assert_eq!(
        std::fs::read_to_string(&target).expect("the target reads"),
        "untouched\n",
        "the target the link named is never written through it"
    );
    cleanup(&path);
}

#[test]
#[cfg_attr(
    miri,
    ignore = "real file I/O in the system temp dir - the native CI lane owns it"
)]
fn a_world_writable_log_home_is_refused_by_name() {
    use std::os::unix::fs::PermissionsExt;
    let path = temp_log("loose-home");
    std::fs::set_permissions(
        path.parent().expect("the home"),
        std::fs::Permissions::from_mode(0o777),
    )
    .expect("the home loosens");
    let rec = sample_record("089badd", &"a".repeat(64));
    let err = append(&path, &rec).expect_err("a loose home refuses");
    assert!(
        err.to_string().contains("world-writable"),
        "the refusal names the loose home: {err}"
    );
    assert!(!path.exists(), "nothing is written into a loose home");
    cleanup(&path);
}

#[test]
#[cfg_attr(
    miri,
    ignore = "real file I/O in the system temp dir - the native CI lane owns it"
)]
fn a_link_at_the_log_home_is_refused_by_name() {
    let path = temp_log("link-home");
    let home = path.parent().expect("the home").to_path_buf();
    let real = home.with_file_name("the-real-home");
    let _ = std::fs::remove_dir_all(&real);
    std::fs::create_dir(&real).expect("the real home plants");
    std::fs::remove_dir(&home).expect("the home clears");
    std::os::unix::fs::symlink(&real, &home).expect("the link plants");
    let rec = sample_record("089badd", &"a".repeat(64));
    let err = append(&path, &rec).expect_err("a linked home refuses");
    assert!(
        err.to_string().contains("not a directory"),
        "the refusal names the link: {err}"
    );
    assert!(
        !real.join("attestation.log").exists(),
        "nothing is written through a linked home"
    );
    let _ = std::fs::remove_file(&home);
    let _ = std::fs::remove_dir_all(&real);
}

#[test]
#[cfg_attr(
    miri,
    ignore = "real file I/O in the system temp dir - the native CI lane owns it"
)]
fn a_new_log_takes_the_readers_mode_by_law() {
    use std::os::unix::fs::PermissionsExt;
    let path = temp_log("mode");
    append(&path, &sample_record("089badd", &"a".repeat(64))).expect("append works");
    let mode = std::fs::metadata(&path)
        .expect("the log exists")
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(
        mode, 0o644,
        "the unprivileged readers' mode by law, never the umask's answer"
    );
    cleanup(&path);
}
