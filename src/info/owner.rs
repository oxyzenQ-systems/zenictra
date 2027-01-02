// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The embedded owner mark of THIS binary (night-critical-estate-2).
//!
//! `build.rs` encodes the record ([`super::mark`]) from the canonical
//! identity and the build stamps and writes it to `OUT_DIR`; the
//! crate embeds those exact bytes as [`OWNER_MARK`], placed in the
//! allocated ELF section `.oxyzenQ.owner`. The section is program
//! data the linker maps into the read-only load segment, so LTO,
//! `strip`, and release packaging cannot drop it, and the runtime
//! reads it as an ordinary static — no self-parsing of the
//! executable, no runtime file discovery.
//!
//! What the mark establishes, and what it does not: it attributes
//! the binary to its owner and resists a casual in-place edit (the
//! trailing digest disagrees). It cannot prove who built the file:
//! a reader who wants authenticity verifies the artifact's SHA-256
//! against the published `SHA256SUMS` and the GitHub attestation.

use std::sync::OnceLock;

use super::mark::{self, Mark};

/// The record's bytes, in their own section. `include_bytes!` gives
/// the array its exact length at compile time; the build script
/// writes one record per build, so the bytes always describe the
/// binary they sit inside.
#[used]
#[unsafe(link_section = ".oxyzenQ.owner")]
pub static OWNER_MARK: [u8; MARK_LEN] =
    *include_bytes!(concat!(env!("OUT_DIR"), "/owner-mark.bin"));

/// The record's length, read from the build script's own output.
const MARK_LEN: usize = include_bytes!(concat!(env!("OUT_DIR"), "/owner-mark.bin")).len();

/// What `sig` reports about the mark.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OwnerMarkState {
    /// The record decoded and its trailing digest agrees.
    Intact(Box<Mark>),
    /// The bytes in the section do not decode as a record.
    Unreadable,
    /// The record decoded but the trailing digest disagrees with
    /// the bytes — a field was edited after the build.
    DigestMismatch,
}

impl OwnerMarkState {
    /// The word the `sig` report renders.
    #[must_use]
    pub fn word(&self) -> &'static str {
        match self {
            Self::Intact(_) => "EMBEDDED",
            Self::Unreadable => "UNREADABLE",
            Self::DigestMismatch => "DIGEST MISMATCH",
        }
    }
}

/// Inspect the embedded mark once per process and remember the
/// verdict: the decode and the digest are pure functions of the
/// section's bytes, and `-V` and `sig` both read the same answer.
#[must_use]
pub fn owner_mark() -> &'static OwnerMarkState {
    static STATE: OnceLock<OwnerMarkState> = OnceLock::new();
    STATE.get_or_init(|| {
        let bytes: &[u8] = &OWNER_MARK;
        match mark::decode(bytes) {
            Some(mark) if mark::digest_matches(bytes) => OwnerMarkState::Intact(Box::new(mark)),
            Some(_) => OwnerMarkState::DigestMismatch,
            None => OwnerMarkState::Unreadable,
        }
    })
}

/// The decoded mark when it is intact, else `None`.
#[must_use]
pub fn intact_mark() -> Option<&'static Mark> {
    match owner_mark() {
        OwnerMarkState::Intact(mark) => Some(mark),
        _ => None,
    }
}

#[cfg(test)]
#[path = "../../test/info/owner_tests.rs"]
mod tests;
