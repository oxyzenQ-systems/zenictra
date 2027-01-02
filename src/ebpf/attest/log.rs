// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The attestation log: the append-only local record of what the
//! loader actually put in the kernel (night-netrunner-Z1; re-cut at
//! night-critical-estate-2).
//!
//! Every successful attach appends one line — the loaded object's
//! SHA-256, the commit, the attach chain step that won, the runtime
//! timestamp, and the kernel's own admission seal over the image it
//! admitted. The record is the proof seat's evidence: the drift
//! battery reads the last record's seal and compares it with the
//! tag the kernel publishes live for the pinned program, so "what
//! the log says loaded" and "what the kernel says it admitted" must
//! agree.
//!
//! # What this log is, and what it is not
//!
//! It is a LOCAL audit trail. It is not tamper evidence: a
//! privileged attacker can truncate or rewrite the file, and the
//! record carries no external countersignature — the former BLAKE3
//! hash chain detected only in-band edits, which is why the owner's
//! standard retired it (no custom hash chains). The verification
//! that matters is the one the harness performs: the seal in the
//! record against the kernel's live answer. The log is evidence,
//! not a gate: a failed append NEVER blocks attach (the kernel state
//! is the tap's truth, the log is its history) — it warns and the
//! attach proceeds.
//!
//! # Record format (one line, grep-friendly, zero dependencies)
//!
//! ```text
//! v3 <timestamp> <commit> <tap-sha256> <chain-step> <seal>
//! ```
//!
//! The timestamp is the runtime UTC clock's ISO shape
//! (`2026-10-11T07:41:44.284Z`, the zero-time-crates lane in
//! info::clock); `tap-sha256` is the SHA-256 of the tap object
//! bytes that actually loaded; `chain-step` is the attach chain step
//! that won; `seal` is `tag:verified:xlated:jited` in hex and
//! decimal, or `none`. No field ever contains a space, so
//! `split_whitespace` is the whole parser. Older lines on a host
//! (`v1`, `v2`, the chained grammars) stay in the file as history;
//! the summary below reads the seal from either grammar.

use std::io::Write;
use std::path::Path;

/// The log's home: the persistent system state directory. attach runs
/// as root (the boot unit or sudo), so the write side has the
/// privilege; the read side (sig, the doctor) runs unprivileged
/// against the 0644 file the 0755 directory holds.
pub(crate) const ATTEST_LOG_PATH: &str = "/var/lib/zenictra/attestation.log";

/// The admission seal (night-frontier-Z13): the kernel's own verdict
/// over the object it just admitted — read through aya's typed
/// ProgramInfo the moment the program loads, sealed into the
/// transparency record, and pinned per kernel line by the drift
/// battery. The honest limits, stated plainly:
///
/// - `tag` is the kernel's own digest over the admitted instruction
///   stream (bpf_prog_info's tag, the same value the pin's fdinfo
///   publishes as `prog_tags`); it is a fingerprint, not the
///   verifier's prose — aya's typed surface keeps the successful
///   verifier log internal, so the admitted image's own hash is the
///   seal an honest implementation can carry.
/// - `verified_insns` is the processed-instruction count (v5.16's
///   field); `xlated_len`/`jited_len` are the translated and JIT
///   image sizes in bytes (0 on an interpreted seat).
/// - The per-load values that are history, not verdict (the program
///   id, the load time), stay out of the record on purpose: the
///   record carries what a kernel line ANSWERS, not which instance
///   answered it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct AdmissionSeal {
    /// bpf_prog_info's tag — the kernel's own digest over the
    /// admitted instruction stream, load-stable on a kernel line.
    pub tag: u64,
    /// The processed instruction count the verifier walked.
    pub verified_insns: u32,
    /// The translated (xlated) image's size in bytes.
    pub xlated_len: u32,
    /// The JIT image's size in bytes (0 on an interpreted seat).
    pub jited_len: u32,
}

impl AdmissionSeal {
    /// The wire token: `tag:verified:xlated:jited` — the tag in 16
    /// hex digits (the kernel's own byte order, big-endian, the way
    /// fdinfo prints it), the three counts in decimal. No spaces.
    fn token(self) -> String {
        format!(
            "{:016x}:{}:{}:{}",
            self.tag, self.verified_insns, self.xlated_len, self.jited_len
        )
    }

    /// The token's exact inverse (the verifier's recompute source):
    /// None on any malformed shape — the caller names the line.
    fn parse(token: &str) -> Option<Self> {
        let mut parts = token.split(':');
        let tag = u64::from_str_radix(parts.next()?, 16).ok()?;
        let verified_insns = parts.next()?.parse::<u32>().ok()?;
        let xlated_len = parts.next()?.parse::<u32>().ok()?;
        let jited_len = parts.next()?.parse::<u32>().ok()?;
        if parts.next().is_some() {
            return None;
        }
        Some(Self {
            tag,
            verified_insns,
            xlated_len,
            jited_len,
        })
    }
}

/// One attestation record's fields — the whole line (no derived
/// fields: the record is what it says).
pub(crate) struct AttestRecord {
    /// Runtime UTC timestamp, the info::clock ISO shape.
    pub timestamp: String,
    /// The commit the binary was built from (`build_hash`, possibly
    /// "unknown" — recorded verbatim, the log never guesses).
    pub commit: String,
    /// The SHA-256 (hex, no prefix) over the tap object bytes that
    /// actually loaded — the same digest the prebuilt manifest and
    /// the release record name.
    pub tap_sha256: String,
    /// The attach chain step that won (the TapKind label).
    pub chain_step: String,
    /// The admission seal (night-frontier-Z13): the kernel's own
    /// verdict over the admitted object, or None when the seat
    /// could not answer (the record then carries `none` — an
    /// honest gap, never a blocked attach: the log is evidence).
    pub seal: Option<AdmissionSeal>,
}

/// The seal's wire token (the writer and the reader's one
/// serializer — `none` when the seat could not answer).
pub(crate) fn seal_token(seal: &Option<AdmissionSeal>) -> String {
    seal.map(AdmissionSeal::token)
        .unwrap_or_else(|| "none".to_string())
}

/// The grammar token every new record carries.
pub(crate) const GRAMMAR: &str = "v3";

/// The full log line for one record (the append format AND the
/// reader's parse source — one serializer, no drift).
pub(crate) fn record_line(rec: &AttestRecord) -> String {
    format!(
        "{GRAMMAR} {} {} {} {} {}",
        rec.timestamp,
        rec.commit,
        rec.tap_sha256,
        rec.chain_step,
        seal_token(&rec.seal)
    )
}

/// Append one record to the log.
///
/// Fail-OPEN by design (the honest-limits note above): the log is
/// evidence, not a gate — an unwritable state directory (a read-only
/// host, a stripped container) must never block a legitimate attach.
/// The caller warns on `Err`; the attach proceeds.
///
/// The path-security law (night-oQs-1): attach runs as root, and this
/// is the tree's one ROOT-privileged writer at a fixed path — the
/// fence the config plane's read and the cooldown stamp's write
/// already ride, on the write side. The parent is created 0755 when
/// absent and judged whenever it stands (a real directory, never a
/// link; owned by the effective user; writable by no one else) — a
/// directory someone else can plant in is a door, not a home. The
/// open carries O_NOFOLLOW: a symlink planted at the log path is
/// refused by the kernel and the target it names is never touched;
/// the handle's own inode must be a regular file the effective user
/// owns, writable by no one else; and a NEW log takes the 0644 the
/// unprivileged readers (sig, the doctor) depend on by law — never
/// the umask's answer, which a stricter mask would turn into a lockout.
pub(crate) fn append(path: &Path, rec: &AttestRecord) -> std::io::Result<()> {
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};
    let line = record_line(rec);
    if let Some(parent) = path.parent() {
        ensure_state_dir(parent)?;
    }
    let euid = nix::unistd::geteuid().as_raw();
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .mode(0o644)
        .custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC)
        .open(path)?;
    let md = file.metadata()?;
    if !md.is_file() {
        return Err(std::io::Error::other(
            "not a regular file — the attestation log is a file; remove the entry and \
             attach again",
        ));
    }
    if md.uid() != euid {
        return Err(std::io::Error::other(format!(
            "owned by uid {} — this process runs as {euid}; a file someone else \
             owns is a planted file",
            md.uid()
        )));
    }
    if md.mode() & 0o022 != 0 {
        return Err(std::io::Error::other(
            "group- or world-writable — the attestation log is evidence, not a \
             shared notepad; chmod the file down (go-w)",
        ));
    }
    if md.len() == 0 {
        // A new (or still empty) log takes the readers' 0644 by law:
        // the mode above still meets the umask at creation, and a
        // stricter one would lock sig and the doctor out of the evidence.
        file.set_permissions(std::fs::Permissions::from_mode(0o644))?;
    }
    file.write_all(line.as_bytes())?;
    file.write_all(b"\n")?;
    file.sync_all()
}

/// The state directory's own fence: created 0755 when absent (the
/// unprivileged readers must traverse it), judged whenever it stands
/// — a real directory (never a link), owned by the effective user,
/// writable by no one else.
fn ensure_state_dir(parent: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::{DirBuilderExt, MetadataExt};
    if let Err(e) = std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o755)
        .create(parent)
        && e.kind() != std::io::ErrorKind::AlreadyExists
    {
        return Err(e);
    }
    let md = std::fs::symlink_metadata(parent)?;
    if !md.is_dir() {
        return Err(std::io::Error::other(
            "not a directory — the attestation log's home is a directory, never a \
             link; remove the entry and attach again",
        ));
    }
    let euid = nix::unistd::geteuid().as_raw();
    if md.uid() != euid {
        return Err(std::io::Error::other(format!(
            "owned by uid {} — this process runs as {euid}; a directory someone \
             else owns is a door, not a home",
            md.uid()
        )));
    }
    if md.mode() & 0o022 != 0 {
        return Err(std::io::Error::other(
            "group- or world-writable — a directory anyone can plant in is a door; \
             chmod it down (go-w)",
        ));
    }
    Ok(())
}

/// What the reader answers about a log file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LogSummary {
    /// The records the file carries (every non-empty line).
    pub records: usize,
    /// The last record's seal: `Ok(None)` when the last record
    /// carries `none`, `Err` with the named reason when the last
    /// line does not parse as a record that carries a seal.
    pub last_seal: Result<Option<AdmissionSeal>, String>,
}

/// Read the log and summarize it for the `sig` report: the record
/// count and the last record's seal. An absent or empty file is the
/// honest "attach has not run on this host" (zero records), never
/// an error; a `none` seal is the honest gap (`Ok(None)`); a last
/// line that is not a well-shaped record is named, never guessed.
#[must_use]
pub(crate) fn summarize(path: &Path) -> LogSummary {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    let records = lines.len();
    let last_seal = match lines.last() {
        None => Ok(None),
        Some(last) => match seal_token_of(last) {
            None => Err(format!(
                "the last record is not a well-shaped v2 or v3 line: {last}"
            )),
            Some("none") => Ok(None),
            Some(token) => AdmissionSeal::parse(token)
                .map(Some)
                .ok_or_else(|| format!("the last record's seal token is malformed: {token}")),
        },
    };
    LogSummary { records, last_seal }
}

/// The seal TOKEN of one record line, by grammar: `v2` carries it at
/// the seventh field, `v3` at the sixth. `None` for any line that is
/// not a well-shaped record of either grammar.
#[must_use]
pub(crate) fn seal_token_of(line: &str) -> Option<&str> {
    let tokens: Vec<&str> = line.split_whitespace().collect();
    match tokens.first() {
        Some(&"v2") if tokens.len() == 9 => tokens.get(6).copied(),
        Some(&"v3") if tokens.len() == 6 => tokens.get(5).copied(),
        _ => None,
    }
}

/// The seal of one record line: `Some` for a parsed seal, `None` for
/// the `none` seal, a pre-seal `v1` line, or any malformed shape.
#[must_use]
pub(crate) fn seal_of(line: &str) -> Option<AdmissionSeal> {
    AdmissionSeal::parse(seal_token_of(line)?)
}

#[cfg(test)]
#[path = "../../../test/ebpf/attest_log_tests.rs"]
mod tests;
