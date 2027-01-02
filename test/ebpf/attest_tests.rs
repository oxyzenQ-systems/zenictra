// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

// attest_tests.rs — the ebpf/attest core's pins (the Pattern C test
// tree), re-cut at night-critical-estate-2: the tap object's SHA-256
// is the one value the module answers, and it is pinned against the
// sha2 crate over the very bytes the loader embeds.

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
