// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The owner mark — ONE structured record embedded in the binary
//! (night-critical-estate-2, the oQs provenance standard's deep
//! embedded owner marker).
//!
//! The record lives in its own allocated ELF section,
//! `.oxyzenq.owner`, and is the binary's durable owner attribution:
//! a reader with standard tooling (`readelf -S`, `readelf -x
//! .oxyzenq.owner`, `objcopy --dump-section`) finds it without
//! running the binary, and the `sig` surface renders its fields.
//! It replaces the former masked-word layers: the owner's standard
//! asks for a structured binary representation, not an obfuscated
//! string, and for honesty about what the mark is — attribution,
//! never a proof of authenticity. A capable modifier can rebuild
//! the record; the published artifact's SHA-256 and its GitHub
//! attestation are what distinguish it from a modified binary.
//!
//! # Layout (little-endian throughout)
//!
//! ```text
//! offset  size  field
//! 0       4     magic          0x6D51734D  ("oQsM": the oQs Mark)
//! 4       1     version        1
//! 5       1     flags          0 (reserved)
//! 6       2     reserved       0
//! 8       4     body_len       bytes of the fields block that follows
//! 12      4     digest_algo    1 = SHA-256 (FIPS 180-4)
//! 16      body  fields         ten fields, fixed order, each a
//!                             u16 length prefix then UTF-8 bytes
//! 16+body 32   digest         SHA-256 over bytes [0, 16+body_len)
//! ```
//!
//! The trailing digest is the honest extent of the mark's
//! resistance to casual rebranding: a same-length in-place edit of
//! any field breaks it, and `sig` reports the disagreement. It is
//! not a signature and claims nothing about who built the binary.
//!
//! # Compiled twice
//!
//! Like `identity`, this file is included by the crate (`info::mark`)
//! and by the build script (through a `#[path]` module) so the
//! writer and the reader share one codec: the build script encodes
//! the record into `OUT_DIR`, the crate embeds those bytes and
//! decodes them. It depends only on `super::identity` and the
//! `sha2` crate, which is both a runtime and a build dependency.

use sha2::Digest as _;

use super::identity;

/// The section the record is placed in.
pub const SECTION: &str = ".oxyzenq.owner";

/// The record's magic: the bytes `oQsM` in memory (0x6F 0x51 0x73 0x4D),
/// read as a little-endian u32.
pub const MAGIC: u32 = 0x4D73_516F;

/// The record's format version.
pub const VERSION: u8 = 1;

/// The digest algorithm identifier: 1 is SHA-256.
pub const DIGEST_SHA256: u32 = 1;

/// The header's size in bytes: everything before the fields block.
pub const HEADER_LEN: usize = 16;

/// The trailing digest's size in bytes.
pub const DIGEST_LEN: usize = 32;

/// The field order — fixed, so a reader needs no schema.
pub const FIELDS: [&str; 10] = [
    "project",
    "version",
    "author",
    "publisher",
    "repository",
    "license",
    "copyright",
    "build",
    "commit",
    "target",
];

/// The identity fields of one build, in [`FIELDS`] order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarkFields {
    pub project: String,
    pub version: String,
    pub author: String,
    pub publisher: String,
    pub repository: String,
    pub license: String,
    pub copyright: String,
    pub build: String,
    pub commit: String,
    pub target: String,
}

impl MarkFields {
    /// The canonical identity fields for this build: the package
    /// facts and the two hand-maintained constants from `identity`.
    #[must_use]
    pub fn canonical(build: String, commit: String, target: String) -> Self {
        Self {
            project: identity::PROJECT.to_string(),
            version: identity::VERSION.to_string(),
            author: identity::author_display().to_string(),
            publisher: identity::PUBLISHER.to_string(),
            repository: identity::REPOSITORY.to_string(),
            license: identity::LICENSE_SPDX.to_string(),
            copyright: identity::COPYRIGHT_LINE.to_string(),
            build,
            commit,
            target,
        }
    }

    fn values(&self) -> [&str; 10] {
        [
            &self.project,
            &self.version,
            &self.author,
            &self.publisher,
            &self.repository,
            &self.license,
            &self.copyright,
            &self.build,
            &self.commit,
            &self.target,
        ]
    }
}

/// Encode the record: header, length-prefixed fields, trailing
/// SHA-256 over everything before it.
#[must_use]
pub fn encode(fields: &MarkFields) -> Vec<u8> {
    let mut body = Vec::new();
    for value in fields.values() {
        body.extend_from_slice(&(value.len() as u16).to_le_bytes());
        body.extend_from_slice(value.as_bytes());
    }
    let mut out = Vec::with_capacity(HEADER_LEN + body.len() + DIGEST_LEN);
    out.extend_from_slice(&MAGIC.to_le_bytes());
    out.push(VERSION);
    out.push(0);
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&(body.len() as u32).to_le_bytes());
    out.extend_from_slice(&DIGEST_SHA256.to_le_bytes());
    debug_assert_eq!(out.len(), HEADER_LEN);
    out.extend_from_slice(&body);
    let digest = sha2::Sha256::digest(&out);
    out.extend_from_slice(digest.as_slice());
    out
}

/// A decoded, structurally valid record (the digest is checked
/// separately by [`digest_matches`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mark {
    pub fields: MarkFields,
}

/// Decode the record's structure: magic, version, digest algorithm,
/// body length, and ten well-formed UTF-8 fields. `None` names
/// nothing — the caller reports the record as unreadable; the
/// `sig` surface's tests pin each refusal arm.
#[must_use]
pub fn decode(bytes: &[u8]) -> Option<Mark> {
    if bytes.len() < HEADER_LEN + DIGEST_LEN {
        return None;
    }
    let magic = u32::from_le_bytes(bytes[0..4].try_into().ok()?);
    if magic != MAGIC || bytes[4] != VERSION || bytes[5] != 0 || bytes[6..8] != [0, 0] {
        return None;
    }
    let body_len = u32::from_le_bytes(bytes[8..12].try_into().ok()?) as usize;
    let algo = u32::from_le_bytes(bytes[12..16].try_into().ok()?);
    if algo != DIGEST_SHA256 || bytes.len() != HEADER_LEN + body_len + DIGEST_LEN {
        return None;
    }
    let body = &bytes[HEADER_LEN..HEADER_LEN + body_len];
    let mut at = 0usize;
    let mut values: Vec<String> = Vec::with_capacity(FIELDS.len());
    for _ in &FIELDS {
        let len = u16::from_le_bytes(body.get(at..at + 2)?.try_into().ok()?) as usize;
        at += 2;
        let value = std::str::from_utf8(body.get(at..at + len)?).ok()?;
        at += len;
        values.push(value.to_string());
    }
    if at != body.len() {
        return None;
    }
    let [
        project,
        version,
        author,
        publisher,
        repository,
        license,
        copyright,
        build,
        commit,
        target,
    ] = <Vec<String> as TryInto<[String; 10]>>::try_into(values).ok()?;
    Some(Mark {
        fields: MarkFields {
            project,
            version,
            author,
            publisher,
            repository,
            license,
            copyright,
            build,
            commit,
            target,
        },
    })
}

/// The trailing digest's slice of a well-sized record.
fn digest_slice(bytes: &[u8]) -> Option<&[u8]> {
    let start = bytes.len().checked_sub(DIGEST_LEN)?;
    Some(&bytes[start..])
}

/// Recompute the trailing SHA-256 over the covered bytes and
/// compare it with the stored digest. `false` for a malformed
/// record too — the caller never has to order the two checks.
#[must_use]
pub fn digest_matches(bytes: &[u8]) -> bool {
    let Some(stored) = digest_slice(bytes) else {
        return false;
    };
    let covered = &bytes[..bytes.len() - DIGEST_LEN];
    sha2::Sha256::digest(covered).as_slice() == stored
}

/// Lowercase hex of a byte slice (the digest renderings).
#[must_use]
pub fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

#[cfg(test)]
#[path = "../../test/info/mark_tests.rs"]
mod tests;
