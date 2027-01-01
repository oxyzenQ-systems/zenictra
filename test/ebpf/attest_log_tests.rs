// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

// attest_log_tests.rs — the ebpf/attest/log.rs pins (the Pattern C
// test tree). The chain is exercised through real files in the
// system temp dir: append, replay, tamper, truncate — every arm the
// honest-limits doc names, plus the v2 grammar's seal lane
// (night-frontier-Z13) and the v1 replay the grammar change must
// never break.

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

/// The fixture seal: a stable tag and the three counts. The digests
/// in the pinned expectations below derive from exactly these values —
/// changing the fixture changes every expectation, on purpose: the
/// chain is byte-exact or it is nothing.
fn sample_seal() -> AdmissionSeal {
    AdmissionSeal {
        tag: 0x0123_4567_89ab_cdef,
        verified_insns: 114,
        xlated_len: 912,
        jited_len: 880,
    }
}

/// A sample record with stable fields.
fn sample_record(commit: &str, tap_b3: &str) -> AttestRecord {
    AttestRecord {
        timestamp: "2026-11-23T16:30:00.000Z".to_string(),
        commit: commit.to_string(),
        tap_b3: tap_b3.to_string(),
        sig_state: "verified:42A3798A67CAA831A6B3A9269877FF11433117A3".to_string(),
        chain_step: "fentry:input_event".to_string(),
        seal: Some(sample_seal()),
    }
}

/// A literal v1 line over the six fields, digested with the frozen
/// v1 payload — the pre-seal hosts' shape, written verbatim the way
/// night-netrunner-Z1 shipped it.
fn v1_line(prev_b3: &str, rec: &AttestRecord) -> String {
    let digest = record_digest(prev_b3, rec);
    format!(
        "v1 {} {} {} {} {} {prev_b3} {digest}",
        rec.timestamp, rec.commit, rec.tap_b3, rec.sig_state, rec.chain_step
    )
}

#[test]
#[cfg_attr(
    miri,
    ignore = "real file I/O in the system temp dir - the native CI lane owns it"
)]
fn the_genesis_log_verifies_as_empty_and_honest() {
    let path = temp_log("genesis");
    cleanup(&path);
    let verdict = verify_chain(&path);
    assert!(verdict.intact, "{}", verdict.reason);
    assert_eq!(verdict.records, 0);
    assert_eq!(verdict.head, "0".repeat(64));
    assert!(
        verdict.reason.contains("no attestation log"),
        "the empty verdict states the absence:\n{}",
        verdict.reason
    );
    cleanup(&path);
}

#[test]
#[cfg_attr(
    miri,
    ignore = "real file I/O in the system temp dir - the native CI lane owns it"
)]
fn append_then_replay_answers_one_intact_record() {
    let path = temp_log("one");
    cleanup(&path);
    let rec = sample_record("089badd", &"a".repeat(64));
    append(&path, &rec).expect("append works in a writable temp dir");
    let verdict = verify_chain(&path);
    assert!(verdict.intact, "{}", verdict.reason);
    assert_eq!(verdict.records, 1);
    assert_eq!(verdict.break_line, None);
    // The head is the record's digest — recomputed independently by
    // the verifier, so the append and the replay agree by construction
    // only when both sides serialize identically.
    let expected = record_digest_v2(&"0".repeat(64), &sample_record("089badd", &"a".repeat(64)));
    assert_eq!(verdict.head, expected);
    // The line itself carries the v2 grammar and the seal token — the
    // wire shape, read straight off the file.
    let text = std::fs::read_to_string(&path).expect("the log exists");
    assert!(text.starts_with("v2 "), "the writer's grammar:\n{text}");
    let tokens: Vec<&str> = text.split_whitespace().collect();
    assert_eq!(
        tokens.len(),
        9,
        "six fields + seal + prev + digest:\n{text}"
    );
    assert_eq!(
        tokens[6], "0123456789abcdef:114:912:880",
        "the seal token is the kernel's verdict:\n{text}"
    );
    cleanup(&path);
}

#[test]
#[cfg_attr(
    miri,
    ignore = "real file I/O in the system temp dir - the native CI lane owns it"
)]
fn the_second_record_chains_onto_the_firsts_digest() {
    let path = temp_log("chain");
    cleanup(&path);
    append(&path, &sample_record("089badd", &"a".repeat(64))).expect("first append");
    let first_head = verify_chain(&path).head;
    append(&path, &sample_record("81f24b6", &"b".repeat(64))).expect("second append");
    let verdict = verify_chain(&path);
    assert!(verdict.intact, "{}", verdict.reason);
    assert_eq!(verdict.records, 2);
    // The second record's line names the first record's digest as its
    // prev link — the chain property, read straight off the file.
    let text = std::fs::read_to_string(&path).expect("the log exists");
    let second = text.lines().nth(1).expect("two records");
    assert!(
        second.contains(&first_head),
        "the second line links the first head:\n{text}"
    );
    cleanup(&path);
}

#[test]
#[cfg_attr(
    miri,
    ignore = "real file I/O in the system temp dir - the native CI lane owns it"
)]
fn an_edited_field_breaks_the_chain_by_line_number() {
    let path = temp_log("tamper");
    cleanup(&path);
    append(&path, &sample_record("089badd", &"a".repeat(64))).expect("first append");
    append(&path, &sample_record("81f24b6", &"b".repeat(64))).expect("second append");
    // The tamper: rewrite the FIRST record's commit (a splice that
    // tries to make history say a different commit loaded).
    let text = std::fs::read_to_string(&path).expect("the log exists");
    let tampered = text.replace("089badd", "deadbee");
    assert_ne!(tampered, text, "the tamper must change something");
    std::fs::write(&path, tampered).expect("write the tampered copy");
    let verdict = verify_chain(&path);
    assert!(!verdict.intact, "an edited field must break the chain");
    assert_eq!(verdict.break_line, Some(1), "the break names line 1");
    assert!(
        verdict.reason.contains("does not recompute"),
        "the reason names the drift:\n{}",
        verdict.reason
    );
    cleanup(&path);
}

/// The seal is INSIDE the digest: an edited tag is a broken line the
/// same as an edited commit — the kernel's verdict cannot be swapped
/// without the chain saying so.
#[test]
#[cfg_attr(
    miri,
    ignore = "real file I/O in the system temp dir - the native CI lane owns it"
)]
fn an_edited_seal_breaks_the_chain_by_line_number() {
    let path = temp_log("seal-tamper");
    cleanup(&path);
    append(&path, &sample_record("089badd", &"a".repeat(64))).expect("append");
    let text = std::fs::read_to_string(&path).expect("the log exists");
    let tampered = text.replace("0123456789abcdef", "fedcba9876543210");
    assert_ne!(tampered, text, "the tamper must change something");
    std::fs::write(&path, tampered).expect("write the tampered copy");
    let verdict = verify_chain(&path);
    assert!(!verdict.intact, "an edited seal must break the chain");
    assert_eq!(verdict.break_line, Some(1));
    cleanup(&path);
}

#[test]
#[cfg_attr(
    miri,
    ignore = "real file I/O in the system temp dir - the native CI lane owns it"
)]
fn a_spliced_record_breaks_the_prev_linkage() {
    let path = temp_log("splice");
    cleanup(&path);
    append(&path, &sample_record("089badd", &"a".repeat(64))).expect("first append");
    // The splice: a second line whose prev link is NOT the first
    // record's digest (a record lifted from another host's log).
    let forged = format!(
        "v2 2026-11-23T17:00:00.000Z deadbee {} unsigned kprobe:input_event \
         0123456789abcdef:114:912:880 {} {}\n",
        "c".repeat(64),
        "0".repeat(64),
        "d".repeat(64)
    );
    let mut text = std::fs::read_to_string(&path).expect("the log exists");
    text.push_str(&forged);
    std::fs::write(&path, text).expect("write the spliced log");
    let verdict = verify_chain(&path);
    assert!(!verdict.intact, "a spliced record must break the chain");
    assert_eq!(verdict.break_line, Some(2));
    assert!(
        verdict.reason.contains("prev link"),
        "the reason names the linkage break:\n{}",
        verdict.reason
    );
    cleanup(&path);
}

#[test]
#[cfg_attr(
    miri,
    ignore = "real file I/O in the system temp dir - the native CI lane owns it"
)]
fn a_torn_tail_line_is_named_not_swallowed() {
    let path = temp_log("torn");
    cleanup(&path);
    append(&path, &sample_record("089badd", &"a".repeat(64))).expect("append");
    // The torn tail: a partial line, the shape a lost race or a full
    // disk leaves behind. The verifier names it by line number — the
    // surviving prefix's facts stay readable.
    let mut text = std::fs::read_to_string(&path).expect("the log exists");
    text.push_str("v2 2026-11-23T18:00:00.000Z half");
    std::fs::write(&path, text).expect("write the torn log");
    let verdict = verify_chain(&path);
    assert!(!verdict.intact, "a torn line must not verify");
    assert_eq!(verdict.break_line, Some(2));
    assert_eq!(verdict.records, 1, "the surviving prefix still counts");
    assert!(
        verdict.reason.contains("not a v1 or v2 record"),
        "the reason names the shape:\n{}",
        verdict.reason
    );
    cleanup(&path);
}

/// The v1 grammar replays byte-exact after the seal landed: the hosts
/// whose logs predate night-frontier-Z13 keep their history whole —
/// the replay contract the grammar change must never break.
#[test]
#[cfg_attr(
    miri,
    ignore = "real file I/O in the system temp dir - the native CI lane owns it"
)]
fn a_v1_line_replays_byte_exact_after_the_grammar_change() {
    let path = temp_log("v1-replay");
    cleanup(&path);
    let rec = sample_record("089badd", &"a".repeat(64));
    let line = v1_line(&"0".repeat(64), &rec);
    std::fs::write(&path, format!("{line}\n")).expect("write the v1 log");
    let verdict = verify_chain(&path);
    assert!(verdict.intact, "{}", verdict.reason);
    assert_eq!(verdict.records, 1);
    assert_eq!(
        verdict.head,
        record_digest(&"0".repeat(64), &rec),
        "the v1 head recomputes with the frozen v1 payload"
    );
    cleanup(&path);
}

/// One log carries both eras: a v2 record and a v1 record chain onto
/// each other by digest, the seam invisible to the replay.
#[test]
#[cfg_attr(
    miri,
    ignore = "real file I/O in the system temp dir - the native CI lane owns it"
)]
fn a_mixed_chain_links_the_grammar_change() {
    let path = temp_log("mixed");
    cleanup(&path);
    append(&path, &sample_record("089badd", &"a".repeat(64))).expect("the v2 append");
    let head = verify_chain(&path).head;
    let old = sample_record("81f24b6", &"b".repeat(64));
    let old_line = v1_line(&head, &old);
    let mut text = std::fs::read_to_string(&path).expect("the log exists");
    text.push_str(&old_line);
    text.push('\n');
    std::fs::write(&path, text).expect("append the v1 line");
    let verdict = verify_chain(&path);
    assert!(verdict.intact, "{}", verdict.reason);
    assert_eq!(verdict.records, 2);
    assert_eq!(
        verdict.head,
        record_digest(&head, &old),
        "the mixed head is the v1 line's digest"
    );
    cleanup(&path);
}

/// A malformed seal token is a named break, never a silent pass: the
/// verifier refuses to guess what a corrupt verdict said.
#[test]
#[cfg_attr(
    miri,
    ignore = "real file I/O in the system temp dir - the native CI lane owns it"
)]
fn a_malformed_seal_token_is_a_named_break() {
    let path = temp_log("seal-malformed");
    cleanup(&path);
    let mut rec = sample_record("089badd", &"a".repeat(64));
    rec.seal = Some(AdmissionSeal {
        tag: 0,
        verified_insns: 0,
        xlated_len: 0,
        jited_len: 0,
    });
    append(&path, &rec).expect("append");
    let mut text = std::fs::read_to_string(&path).expect("the log exists");
    let token = "0000000000000000:0:0:0";
    assert!(text.contains(token), "the zero seal token is on the wire");
    text = text.replace(token, "bogus-token");
    std::fs::write(&path, text).expect("write the malformed seal");
    let verdict = verify_chain(&path);
    assert!(!verdict.intact, "a malformed seal must break the chain");
    assert_eq!(verdict.break_line, Some(1));
    assert!(
        verdict.reason.contains("admission seal does not parse"),
        "the reason names the parse:\n{}",
        verdict.reason
    );
    cleanup(&path);
}

/// The digest is domain-separated and byte-exact: the same fields
/// under a different previous head answer a different digest (the
/// chain property's pure core, no file needed).
#[test]
fn the_digest_folds_the_previous_head() {
    let rec = sample_record("089badd", &"a".repeat(64));
    let genesis = record_digest(&"0".repeat(64), &rec);
    let linked = record_digest(&genesis, &rec);
    assert_ne!(genesis, linked, "the prev head must change the digest");
    assert_eq!(genesis.len(), 64);
    assert!(
        genesis
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    );
}

/// The v2 digest folds the seal: two records differing ONLY in the
/// kernel's verdict answer different digests — the chain binds the
/// seal exactly as it binds the commit.
#[test]
fn the_v2_digest_folds_the_seal() {
    let mut sealed = sample_record("089badd", &"a".repeat(64));
    let unsealed = AttestRecord {
        seal: None,
        ..sample_record("089badd", &"a".repeat(64))
    };
    sealed.seal = Some(sample_seal());
    let a = record_digest_v2(&"0".repeat(64), &sealed);
    let b = record_digest_v2(&"0".repeat(64), &unsealed);
    assert_ne!(a, b, "the seal must change the v2 digest");
    // And the two grammars never collide: the same fields answer
    // different digests under the two payloads.
    let v1 = record_digest(&"0".repeat(64), &sealed);
    assert_ne!(a, v1, "the grammar token keeps the payloads disjoint");
}

/// The seal's token round-trips exactly and refuses malformed shapes
/// (the writer and the verifier's one serializer, pinned both ways).
#[test]
fn the_seal_token_round_trips_and_refuses_malformed_shapes() {
    let seal = sample_seal();
    let token = AdmissionSeal::token(seal);
    assert_eq!(token, "0123456789abcdef:114:912:880");
    assert_eq!(AdmissionSeal::parse(&token), Some(seal));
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
