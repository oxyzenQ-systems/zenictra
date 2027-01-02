// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

// owner_tests.rs — the embedded owner mark of the test binary
// (night-critical-estate-2), wired via #[path] from
// src/info/owner.rs. The build script wrote the record this test
// binary carries, so these pins run against a REAL embedded mark,
// not a fixture.

use super::*;

/// The mark embedded in this binary is intact: it decodes and its
/// trailing digest agrees.
#[test]
fn the_embedded_owner_mark_is_intact() {
    assert!(
        matches!(owner_mark(), OwnerMarkState::Intact(_)),
        "state: {}",
        owner_mark().word()
    );
    assert_eq!(owner_mark().word(), "EMBEDDED");
    assert!(intact_mark().is_some());
}

/// The embedded record carries the canonical identity: the package
/// facts, the author display name, the publisher, the repository,
/// the license, the copyright line — each exactly once, from the
/// single source.
#[test]
fn the_embedded_mark_carries_the_canonical_identity() {
    let mark = intact_mark().expect("intact");
    let f = &mark.fields;
    assert_eq!(f.project, crate::info::identity::PROJECT);
    assert_eq!(f.version, crate::info::identity::VERSION);
    assert_eq!(f.author, "rezky_nightky (oxyzenQ)");
    assert_eq!(f.publisher, "oxyzenQ-systems");
    assert_eq!(f.repository, "https://github.com/oxyzenQ-systems/zenictra");
    assert_eq!(f.license, "AGPL-3.0-only OR LicenseRef-Commercial");
    assert_eq!(
        f.copyright,
        "Copyright (c) 2025-2027 rezky_nightky (oxyzenQ)"
    );
    assert_eq!(f.target, env!("ZENICTRA_TARGET"));
}

/// The build facts in the record equal the build facts the crate
/// reports from its own stamps: the commit and the label are the
/// same values `-V` renders, so the mark and the report cannot
/// disagree.
#[test]
fn the_embedded_mark_agrees_with_the_build_stamps() {
    let mark = intact_mark().expect("intact");
    assert_eq!(mark.fields.commit, crate::info::build::build_hash());
    assert_eq!(mark.fields.build, crate::info::build::build_label());
}

/// The record's bytes begin with the documented magic and carry
/// the section's name through the codec constant.
#[test]
fn the_embedded_bytes_begin_with_the_magic() {
    assert_eq!(&OWNER_MARK[0..4], b"oQsM");
    assert_eq!(super::mark::SECTION, ".oxyzenq.owner");
}

/// The non-intact states render their words.
#[test]
fn state_words() {
    assert_eq!(OwnerMarkState::Unreadable.word(), "UNREADABLE");
    assert_eq!(OwnerMarkState::DigestMismatch.word(), "DIGEST MISMATCH");
}
