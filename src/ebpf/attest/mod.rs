// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The eBPF supply-chain attestation core (night-netrunner-Z1;
//! re-cut at night-critical-estate-2 to the owner's standard).
//!
//! What remains here is the one thing a runtime can honestly attest
//! about the object it loads: the digest of the bytes it hands the
//! kernel, and the kernel's own admission seal over them — both
//! recorded per attach by the [`log`] and read back by the proof
//! seat. The former machinery is retired by the oQs provenance
//! standard, each piece for a named reason:
//!
//! - the build-time GPG engine (`build/gpg.rs`) that verified HEAD's
//!   commit signature and stamped a verdict the loader and the
//!   report consumed: the owner's signature belongs to the release
//!   TAG, verified in the trusted release pipeline against the
//!   pinned public key — never an engine inside the product reading
//!   a commit it cannot bind to the binary it sits in;
//! - the tap-object gate the LOADER refused on: the stamp was a
//!   plain hex string in the same binary, so the attacker the gate
//!   named patched the object and the stamp in one pass. D4 lives
//!   on as an integrity ROW of `sig` (restored at
//!   night-critical-estate-13, SHA-256): the embedded bytes are
//!   re-hashed in-process and compared with the digest the build
//!   stamped over the bytes it staged — a fact the report states
//!   and the exit law enforces, never an attach-time gate. The
//!   integrity that stands against a capable editor is external —
//!   the published signature and the artifact attestation over the
//!   whole binary — and the parity that the staged object equals
//!   the source build is proven in CI
//!   (`scripts/gates/check-prebuilt-parity.sh`);
//! - the BLAKE3 hash chain over the log: a custom chain a privileged
//!   editor rebuilds whole, detecting nothing the kernel's live
//!   seal does not already contradict.
//!
//! The verification that is real stays: the harness reads the seal
//! the record carries and the tag the kernel publishes for the
//! pinned program, and requires them to agree.

pub(crate) mod log;

use sha2::Digest as _;

/// The embedded tap object's SHA-256, bare lowercase hex — the
/// value the attestation record names for the bytes that loaded.
/// It is a fingerprint for the record (the same digest the prebuilt
/// manifest and the release record carry), never a gate.
#[must_use]
pub(crate) fn tap_object_sha256_hex() -> String {
    let digest = sha2::Sha256::digest(crate::ebpf::loader::TAP_ELF);
    let mut out = String::with_capacity(64);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

/// The embedded object's name, as the D4 row reports it.
pub(crate) const TAP_OBJECT_NAME: &str = "zenictra-tap";

/// D4 — the embedded eBPF object's integrity verdict
/// (night-critical-estate-13): the SHA-256 of the embedded bytes,
/// hashed here and now with the standard implementation, against
/// the digest the build stamped over exactly the bytes it staged.
/// PASS on a match and nothing else; the row claims no authorship —
/// who built the object is the published signature's business.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum TapObjectVerdict {
    /// The embedded bytes hash to the stamped digest.
    Intact {
        /// The embedded bytes' SHA-256.
        sha256: String,
    },
    /// The embedded bytes hash to something other than the stamp.
    Mismatch {
        /// The embedded bytes' SHA-256.
        embedded: String,
        /// The digest the build stamped.
        stamped: String,
    },
    /// The build stamped no digest — nothing to agree with, so no
    /// pass: a binary built outside this tree's build script never
    /// reports D4 PASS.
    Unstamped {
        /// The embedded bytes' SHA-256.
        embedded: String,
    },
}

impl TapObjectVerdict {
    /// Whether the row passes (the exit law's input).
    #[must_use]
    pub(crate) fn passes(&self) -> bool {
        matches!(self, Self::Intact { .. })
    }
}

/// The pure judge: the embedded bytes' digest against the stamped
/// expectation.
#[must_use]
pub(crate) fn judge_tap_object(embedded: &str, stamped: Option<&str>) -> TapObjectVerdict {
    match stamped {
        Some(stamped) if stamped == embedded => TapObjectVerdict::Intact {
            sha256: embedded.to_string(),
        },
        Some(stamped) => TapObjectVerdict::Mismatch {
            embedded: embedded.to_string(),
            stamped: stamped.to_string(),
        },
        None => TapObjectVerdict::Unstamped {
            embedded: embedded.to_string(),
        },
    }
}

/// D4 for the embedded tap object: the digest computed in-process
/// over the embedded bytes (no shell, no child process), judged
/// against the build's stamp.
#[must_use]
pub(crate) fn tap_object_verdict() -> TapObjectVerdict {
    judge_tap_object(
        &tap_object_sha256_hex(),
        option_env!("ZENICTRA_TAP_OBJECT_SHA256"),
    )
}

#[cfg(test)]
#[path = "../../../test/ebpf/attest_tests.rs"]
mod tests;
