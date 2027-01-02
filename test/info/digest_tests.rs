// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

// digest_tests.rs — the executable digest helper's pins
// (night-critical-estate-2), wired via #[path] from
// src/info/digest.rs: the streaming read answers the standard
// vectors, and the running image's digest matches a one-shot read.

use super::*;

/// A temp file with known bytes hashes to the FIPS 180-4 answer
/// (coreutils' own `sha256sum` vector for "abc").
#[test]
#[cfg_attr(
    miri,
    ignore = "real file I/O in the system temp dir - the native CI lane owns it"
)]
fn file_sha256_matches_the_standard_vector() {
    let path = std::env::temp_dir().join(format!("zenictra-digest-test-{}", std::process::id()));
    std::fs::write(&path, b"abc").expect("the fixture writes");
    let hex = file_sha256(&path).expect("the file hashes");
    assert_eq!(
        hex,
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    std::fs::remove_file(&path).ok();
}

/// The streaming read equals a one-shot digest over the same bytes,
/// and the running image's digest is a 64-hex fingerprint.
#[test]
#[cfg_attr(
    miri,
    ignore = "real file I/O in the system temp dir - the native CI lane owns it"
)]
fn the_running_image_hashes_in_one_pass() {
    use sha2::Digest as _;
    let hex = executable_sha256().expect("the running image hashes");
    assert_eq!(hex.len(), 64, "{hex}");
    let image = std::fs::read("/proc/self/exe").expect("the image reads");
    let one_shot: String = sha2::Sha256::digest(&image)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(
        hex, one_shot,
        "streaming and one-shot agree over the same bytes"
    );
}

/// An empty file and a missing path are named failures, never a
/// digest of nothing.
#[test]
#[cfg_attr(
    miri,
    ignore = "real file I/O in the system temp dir - the native CI lane owns it"
)]
fn empty_and_missing_files_fail_by_name() {
    let dir = std::env::temp_dir().join(format!("zenictra-digest-empty-{}", std::process::id()));
    std::fs::create_dir_all(&dir).ok();
    let empty = dir.join("empty");
    std::fs::write(&empty, b"").expect("the empty fixture writes");
    assert!(
        file_sha256(&empty)
            .unwrap_err()
            .to_string()
            .contains("empty")
    );
    assert!(file_sha256(&dir.join("missing")).is_err());
    std::fs::remove_dir_all(&dir).ok();
}
