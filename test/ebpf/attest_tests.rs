// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

// attest_tests.rs — the ebpf/attest core's pins (the Pattern C test
// tree), re-cut at night-critical-estate-2 and extended at -13: the
// tap object's SHA-256 is pinned against the sha2 crate over the
// very bytes the loader embeds, and D4 — the embedded object against
// its build stamp — passes only on a match.

use super::*;

/// The digest is 64 lowercase hex characters — the same shape the
/// prebuilt manifest and the release record carry.
#[test]
fn the_tap_object_digest_is_a_sha256_shaped_fingerprint() {
    let hex = tap_object_sha256_hex();
    assert_eq!(hex.len(), 64, "{hex}");
    assert!(
        hex.bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()),
        "lowercase hex only: {hex}"
    );
}

/// The value equals SHA-256 over the embedded object, computed
/// independently here through the same standard primitive — and it
/// is stable across calls (a fingerprint, never a moving answer).
#[test]
fn the_tap_object_digest_hashes_the_embedded_bytes() {
    use sha2::Digest as _;
    let expected: String = sha2::Sha256::digest(crate::ebpf::loader::TAP_ELF)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(tap_object_sha256_hex(), expected);
    assert_eq!(tap_object_sha256_hex(), tap_object_sha256_hex());
}

/// The D4 judge passes on a match and on nothing else: a mismatch
/// names both digests, and a missing stamp is a failure that names
/// the gap — never a pass.
#[test]
fn the_d4_judge_passes_only_on_a_match() {
    let digest = "ab".repeat(32);
    assert_eq!(
        judge_tap_object(&digest, Some(&digest)),
        TapObjectVerdict::Intact {
            sha256: digest.clone()
        }
    );
    let other = "cd".repeat(32);
    assert_eq!(
        judge_tap_object(&digest, Some(&other)),
        TapObjectVerdict::Mismatch {
            embedded: digest.clone(),
            stamped: other.clone()
        }
    );
    assert_eq!(
        judge_tap_object(&digest, None),
        TapObjectVerdict::Unstamped {
            embedded: digest.clone()
        }
    );
    assert!(judge_tap_object(&digest, Some(&digest)).passes());
    assert!(!judge_tap_object(&digest, Some(&other)).passes());
    assert!(!judge_tap_object(&digest, None).passes());
}

/// D4 of THIS binary, collected for real: the embedded tap object
/// hashes to the digest the build stamped over the bytes it staged
/// — the same digest the fingerprint function answers. Pure (the
/// bytes are in memory), so it runs under Miri too.
#[test]
fn the_embedded_tap_object_matches_its_build_stamp() {
    let verdict = tap_object_verdict();
    assert!(verdict.passes(), "{verdict:?}");
    let TapObjectVerdict::Intact { sha256 } = verdict else {
        unreachable!("checked above")
    };
    assert_eq!(sha256, tap_object_sha256_hex());
    assert_eq!(sha256.len(), 64);
}
