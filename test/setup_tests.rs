// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The setup ledger's pure laws (night-frontier-Z8): the verdict
//! vocabulary, the content judgement (MISSING / OK / STALE — the
//! drift named, never assumed fine), the blake3 fingerprint's
//! shape, the JSON escaping, the --emit vocabulary, and the
//! read-only contract's own lines — the surface cannot quietly
//! grow a write path without breaking these.

use super::*;

#[test]
fn content_verdict_names_every_shape() {
    let canonical = "KERNEL==\"uinput\", TAG+=\"uaccess\"\n";
    assert_eq!(content_verdict(None, canonical), Verdict::Missing);
    assert_eq!(content_verdict(Some(canonical), canonical), Verdict::Ok);
    // The drift is named, never assumed fine: an edited file (even
    // one extra byte) is STALE, and the user decides.
    assert_eq!(
        content_verdict(Some("KERNEL==\"uinput\"\n"), canonical),
        Verdict::Stale
    );
    assert_eq!(
        content_verdict(Some(&format!("{canonical}# edited\n")), canonical),
        Verdict::Stale
    );
}

#[test]
fn the_verdict_vocabulary_is_stable_for_scripts() {
    assert_eq!(Verdict::Ok.as_str(), "OK");
    assert_eq!(Verdict::Missing.as_str(), "MISSING");
    assert_eq!(Verdict::Stale.as_str(), "STALE");
    assert_eq!(Verdict::Denied.as_str(), "DENIED");
    assert_eq!(Verdict::Inconclusive.as_str(), "INCONCLUSIVE");
    // Only OK is green — every other verdict fails the --check exit.
    assert!(Verdict::Ok.is_ok());
    assert!(!Verdict::Missing.is_ok());
    assert!(!Verdict::Stale.is_ok());
    assert!(!Verdict::Denied.is_ok());
    assert!(!Verdict::Inconclusive.is_ok());
}

#[test]
fn blake3_hex_is_a_stable_sixtyfour_char_fingerprint() {
    let a = blake3_hex("KERNEL==\"uinput\", TAG+=\"uaccess\"\n");
    assert_eq!(a.len(), 64);
    assert!(a.chars().all(|c| c.is_ascii_hexdigit()));
    // Deterministic, input-sensitive, and the canonical bytes differ
    // from their edit by more than a prefix.
    assert_eq!(a, blake3_hex("KERNEL==\"uinput\", TAG+=\"uaccess\"\n"));
    assert_ne!(a, blake3_hex("KERNEL==\"uinput\"\n"));
    // The four embedded files are non-empty and pairwise distinct.
    let prints = [
        blake3_hex(UDEV_RULE),
        blake3_hex(ATTACH_UNIT),
        blake3_hex(HANDOVER_PATH_UNIT),
        blake3_hex(HANDOVER_SERVICE_UNIT),
    ];
    assert!(prints.iter().all(|h| h.len() == 64));
    for i in 0..prints.len() {
        for j in (i + 1)..prints.len() {
            assert_ne!(prints[i], prints[j], "two canonical files share a blake3");
        }
    }
}

#[test]
fn json_escape_carries_the_dangerous_bytes() {
    assert_eq!(json_escape("plain"), "plain");
    assert_eq!(json_escape("a\"b"), "a\\\"b");
    assert_eq!(json_escape("a\\b"), "a\\\\b");
    assert_eq!(json_escape("a\nb"), "a\\nb");
    assert_eq!(json_escape("a\tb"), "a\\tb");
    assert_eq!(json_escape("\u{1}"), "\\u0001");
}

#[test]
fn the_emit_vocabulary_is_the_refusal() {
    assert_eq!(Section::from_flag("udev"), Some(Section::Udev));
    assert_eq!(Section::from_flag("attach"), Some(Section::Attach));
    assert_eq!(
        Section::from_flag("handover-path"),
        Some(Section::HandoverPath)
    );
    assert_eq!(
        Section::from_flag("handover-service"),
        Some(Section::HandoverService)
    );
    assert_eq!(Section::from_flag("systemd"), Some(Section::Systemd));
    assert_eq!(Section::from_flag("all"), Some(Section::All));
    for bad in ["", "UDEV", "udev ", "install", "service"] {
        assert_eq!(
            Section::from_flag(bad),
            None,
            "the flag {bad:?} must refuse"
        );
    }
    // The refusal names the whole vocabulary.
    for name in [
        "udev",
        "attach",
        "handover-path",
        "handover-service",
        "systemd",
        "all",
    ] {
        assert!(Section::NAMES.contains(name), "NAMES must name {name}");
    }
}

#[test]
fn the_read_only_contract_names_every_refusal() {
    // The never-does lines are the contract: each names a system
    // mutation the binary refuses to make. A setup command that
    // ever grows a write path breaks this list FIRST.
    assert_eq!(NEVER_DOES.len(), 5);
    let joined = NEVER_DOES.join("\n");
    assert!(joined.contains("It will not write /etc"));
    assert!(joined.contains("It will not run sudo"));
    assert!(joined.contains("systemd"));
    assert!(joined.contains("/dev/uinput"));
    assert!(joined.contains("udev"));
    // The banner's contract line is one contiguous literal.
    assert_eq!(
        CONTRACT_LINE,
        "This binary never writes system files. It prints the recipe; you apply it."
    );
}

#[test]
fn the_canonical_targets_are_the_documented_paths() {
    // The four paths the ledger prints, the installer plants, and
    // the --check probes are ONE vocabulary.
    assert_eq!(UDEV_RULE_PATH, "/etc/udev/rules.d/60-zenictra-uinput.rules");
    assert_eq!(
        ATTACH_UNIT_PATH,
        "/etc/systemd/system/zenictra-attach.service"
    );
    assert_eq!(
        HANDOVER_PATH_UNIT_PATH,
        "/etc/systemd/system/zenictra-handover.path"
    );
    assert_eq!(
        HANDOVER_SERVICE_UNIT_PATH,
        "/etc/systemd/system/zenictra-handover.service"
    );
    // The embedded bytes carry the canonical names' own headers.
    assert!(UDEV_RULE.contains("TAG+=\"uaccess\""));
    assert!(ATTACH_UNIT.contains("ExecStart=/usr/bin/zenictra attach"));
    assert!(HANDOVER_PATH_UNIT.contains("PathExistsGlob=/run/user/[1-9][0-9][0-9][0-9]*"));
    assert!(HANDOVER_SERVICE_UNIT.contains("RemainAfterExit=yes"));
}
