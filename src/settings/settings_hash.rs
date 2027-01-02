// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The settings hash estate (night-cybercryo-3, the 600-LOC split,
//! re-cut at night-critical-estate-2): the SHA-256 seal with its hex
//! helpers. One concern one file. (The SHA-512 half is RETIRED —
//! night-cybermaster-6, the LTS close: `hash-sha256` is the only
//! seal, and the retired bare-`hash` lane refuses rather than
//! verifies.)
//!
//! The digest core is the `sha2` crate (RustCrypto), the standard
//! Rust implementation of FIPS 180-4 — the same implementation the
//! release identity lane hashes the running executable with, so the
//! tree carries ONE SHA-256. The hand-rolled compression function
//! that lived here was correct (the unit pins below held it against
//! coreutils' own answers) and is retired by the owner's standard:
//! no digest is implemented by hand where a standard library
//! provides it. The coreutils pins stay: they now prove the
//! delegation is byte-exact.

/// 64 lowercase hex chars into 32 bytes (the sha256 seal's own
/// width — a wrong-length digest is not a digest at all).
pub(crate) fn hex64(text: &str) -> Option<[u8; 32]> {
    if text.len() != 64 || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, byte) in out.iter_mut().enumerate() {
        let hi = (text.as_bytes()[i * 2] as char).to_digit(16)? as u8;
        let lo = (text.as_bytes()[i * 2 + 1] as char).to_digit(16)? as u8;
        *byte = (hi << 4) | lo;
    }
    Some(out)
}

/// 32 bytes into 64 lowercase hex chars.
pub(crate) fn to_hex64(bytes: &[u8; 32]) -> String {
    let mut out = String::with_capacity(64);
    for b in bytes {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

/// SHA-256 of the bytes (the 32-byte digest), through the standard
/// `sha2` implementation. The seal's own contract is unchanged:
/// `hash-sha256 = "<64 hex>"` over the file body above that line,
/// byte-identical to `sha256sum`.
pub(crate) fn sha256(data: &[u8]) -> [u8; 32] {
    use sha2::Digest as _;
    sha2::Sha256::digest(data).into()
}
