// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

// identity_tests.rs — the canonical identity's drift guards
// (night-critical-estate-2), wired via #[path] from
// src/info/identity.rs. The module position is unchanged, so
// super::* resolves to the identity module.

use super::*;

/// The publisher is the owner segment of the canonical repository
/// URL: the two facts are maintained in different places (the
/// manifest and this module) and must agree.
#[test]
fn publisher_is_the_repository_owner() {
    assert_eq!(repository_owner(REPOSITORY), Some(PUBLISHER));
}

/// The author display name is the first manifest author without
/// the bracketed address — the exact string the `-V` Author line
/// and the owner mark carry.
#[test]
fn author_display_strips_the_address() {
    assert_eq!(author_display(), "rezky_nightky (oxyzenQ)");
    assert_eq!(
        author_display_of("Ada Lovelace <ada@example.org>: Bob <bob@example.org>"),
        "Ada Lovelace"
    );
    assert_eq!(author_display_of("No Address"), "No Address");
}

/// The owner segment parser: the second path component, `None`
/// when the URL carries none.
#[test]
fn repository_owner_reads_the_second_path_component() {
    assert_eq!(
        repository_owner("https://github.com/oxyzenQ-systems/zenictra"),
        Some("oxyzenQ-systems")
    );
    assert_eq!(
        repository_owner("https://www.github.com/oxyzenQ-systems/zenictra"),
        Some("oxyzenQ-systems")
    );
    assert_eq!(repository_owner("https://github.com"), None);
    assert_eq!(repository_owner(""), None);
}

/// The copyright line is the masterclass form and names the author
/// display name — the same hand-maintained string the `-V` report
/// and the owner mark render.
#[test]
fn copyright_line_names_the_author() {
    assert!(COPYRIGHT_LINE.starts_with("Copyright (c) 2025-"));
    assert!(COPYRIGHT_LINE.ends_with(author_display()));
    assert!(!COPYRIGHT_LINE.starts_with("Copyright:"));
}

/// The label grammar: a stamp is the label verbatim, an empty stamp
/// counts as none, and the fallback derives from the target triple.
#[test]
fn build_label_grammar() {
    assert_eq!(
        build_label_from("x86_64-unknown-linux-musl", Some("pro-linux-amd64-v3-musl")),
        "pro-linux-amd64-v3-musl"
    );
    assert_eq!(
        build_label_from("x86_64-unknown-linux-musl", Some("")),
        "local-linux-amd64-musl"
    );
    assert_eq!(
        build_label_from("x86_64-unknown-linux-musl", None),
        "local-linux-amd64-musl"
    );
    assert_eq!(
        build_label_from("x86_64-unknown-linux-gnu", None),
        "local-linux-amd64-gnu"
    );
    assert_eq!(
        build_label_from("aarch64-unknown-linux-musl", None),
        "local-linux-aarch64-musl"
    );
}

/// The two implementations of the fallback label — the crate's
/// cfg-based `build_string` and the target-triple parser the build
/// script uses — must answer the same for the host this test runs
/// on. The owner mark is written by the build script and read by
/// the crate; a silent drift would put two different labels in one
/// binary.
#[test]
fn fallback_label_agrees_with_the_crate_cfg_derivation() {
    assert_eq!(
        crate::info::build::build_string(),
        build_label_from(env!("ZENICTRA_TARGET"), None),
        "the build script's label derivation and the crate's must agree for the host target"
    );
}
