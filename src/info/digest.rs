// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The running executable's SHA-256 (night-critical-estate-2): the
//! one runtime digest the identity surfaces compute.
//!
//! The standard's digest rule: SHA-256 from the standard library
//! (`sha2`), computed over the running image only when the user asks
//! for the version or the signature report — never on a normal
//! invocation — and read through `/proc/self/exe` on Linux, the
//! kernel's own answer to "which file is this process", with the
//! executable path as the fallback. The value is a FINGERPRINT to
//! compare against a published digest: a binary cannot embed the
//! hash of itself, and nothing here claims otherwise.

use std::io::Read;

use sha2::Digest as _;

/// The chunk size the streaming read uses: keeps the allocation flat
/// for a multi-megabyte release artifact.
const CHUNK: usize = 64 * 1024;

/// SHA-256 of a file, streamed in chunks. `Err` names the failure
/// (an unreadable path, a mid-read error) — the caller renders the
/// absence instead of guessing.
pub(crate) fn file_sha256(path: &std::path::Path) -> std::io::Result<String> {
    let mut file = std::fs::File::open(path)?;
    let mut hasher = sha2::Sha256::new();
    let mut buf = [0u8; CHUNK];
    let mut total = 0usize;
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        total += n;
    }
    if total == 0 {
        return Err(std::io::Error::other("the image is empty"));
    }
    Ok(crate::info::mark::hex(&hasher.finalize()))
}

/// The running executable's SHA-256: `/proc/self/exe` on Linux, the
/// executable path cargo's runtime reports elsewhere.
pub(crate) fn executable_sha256() -> Result<String, String> {
    #[cfg(target_os = "linux")]
    let path = std::path::PathBuf::from("/proc/self/exe");
    #[cfg(not(target_os = "linux"))]
    let path =
        std::env::current_exe().map_err(|e| format!("cannot locate the running image: {e}"))?;
    file_sha256(&path).map_err(|e| format!("cannot hash {}: {e}", path.display()))
}

#[cfg(test)]
#[path = "../../test/info/digest_tests.rs"]
mod tests;
