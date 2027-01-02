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
//! - the tap-object stamp the loader refused on: the stamp was a
//!   plain hex string in the same binary, so the attacker the gate
//!   named patched the object and the stamp in one pass. The
//!   integrity that stands is external — the published `SHA256SUMS`
//!   and the artifact attestation over the whole binary — and the
//!   parity that the staged object equals the source build is
//!   proven in CI (`scripts/gates/check-prebuilt-parity.sh`);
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

#[cfg(test)]
#[path = "../../../test/ebpf/attest_tests.rs"]
mod tests;
