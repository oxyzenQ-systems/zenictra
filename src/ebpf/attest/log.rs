// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The attestation transparency log (night-netrunner-Z1): the
//! append-only, hash-chained record of what the loader actually put
//! in the kernel.
//!
//! The sig ladder proves the artifact (D0-D2 the claim, D3 the image,
//! D4 the ring-0 object, D5 the source channel) — but every one of
//! those verdicts is computed fresh from the binary's own bytes and
//! leaves no trace of WHAT RAN, WHEN, on WHICH host. The transparency
//! log is that trace: every successful attach appends one record —
//! the loaded object's digest, the commit, the commit-signature
//! state, the chain step that won, the runtime timestamp — sealed
//! into a BLAKE3 hash chain (each record's digest folds the previous
//! record's digest, certificate-transparency style). Afterward,
//! anyone with read access can replay the file and answer:
//!
//!   - which object bytes actually ran (the digest the GATE verified,
//!     not a claim), from which commit, under whose signature;
//!   - whether the history has been edited afterwards — a rewritten
//!     or deleted interior line breaks the chain BY LINE NUMBER;
//!   - how many attaches this host has seen (the record count).
//!
//! # Honest limits, stated plainly
//!
//! This is a LOCAL audit trail, not a public witness network: a
//! sufficiently privileged attacker can truncate the whole file or
//! rewrite it from scratch (rebuilding a coherent chain from the
//! genesis), because nothing external countersigns the head. The
//! chain detects IN-BAND tampering (edit, splice, truncate-from-the-
//! middle) exactly; wholesale replacement is invisible to it. The
//! log is evidence, not a gate: a failed append NEVER blocks attach
//! (the kernel state is the tap's truth, the log is its history) —
//! it warns and the attach proceeds. Single-writer by construction:
//! attach is the one-shot privileged path and the boot unit is
//! serialized; concurrent attaches on one host are not a supported
//! shape (the append rides O_APPEND so a lost race costs a torn line,
//! which the verifier names honestly, never a silent pass).
//!
//! # Record format (one line, grep-friendly, zero dependencies)
//!
//! ```text
//! v1 <timestamp> <commit> <tap-b3> <sig-state> <chain-step> <prev-b3> <record-b3>
//! v2 <timestamp> <commit> <tap-b3> <sig-state> <chain-step> <seal> <prev-b3> <record-b3>
//! ```
//!
//! `v1` is the grammar the log shipped with (night-netrunner-Z1);
//! `v2` is the grammar every attach writes since night-frontier-Z13,
//! the same six fields plus the ADMISSION SEAL — the kernel's own
//! verdict over the object it just admitted (the program tag the
//! kernel computes over the admitted image, the processed
//! instruction count, and the two image lengths), or `none` when
//! the seat could not answer (an honest gap, never a blocked
//! attach). The verifier replays BOTH grammars: a v1 line is
//! recomputed with the v1 payload (byte-exact, the hosts that
//! predate the seal keep their history whole), a v2 line with its
//! own; the chain links across the grammar change by digest, so one
//! log carries both eras without a seam.
//!
//! `v1`/`v2` is the grammar token; the timestamp is the runtime UTC
//! clock's ISO shape (`2026-10-11T07:41:44.284Z`, the zero-time-
//! crates lane in info::clock); `tap-b3` is the digest the anchor
//! gate verified over the bytes that actually loaded; `sig-state`
//! is the build's commit-signature stamp verbatim (evidence rides
//! the log); `chain-step` is the attach chain step that won;
//! `seal` is `tag:verified:xlated:jited` in hex and decimal, or
//! `none`; `prev-b3` is the previous record's digest (64 zero hex
//! for the genesis line); `record-b3` is the BLAKE3 over the domain
//! tag and the record's own fields plus `prev-b3`. No field ever
//! contains a space, so `split_whitespace` is the whole parser.

use std::io::Write;
use std::path::Path;

/// The log's home: the persistent system state directory. attach runs
/// as root (the boot unit or sudo), so the write side has the
/// privilege; the read side (sig, the doctor) runs unprivileged
/// against the 0644 file the 0755 directory holds.
pub(crate) const ATTEST_LOG_PATH: &str = "/var/lib/zenictra/attestation.log";

/// Domain separation for the chain's hash material — the same law the
/// depth-matrix anchor rides: this payload is distinct from every
/// other blake3 use in the tree.
const DOMAIN: &str = "zenictra/attest-log/v1";

/// The genesis link: the `prev-b3` of the first record. All-zero hex
/// — a value no blake3 digest can collide with by construction of
/// the format (it is not a hash output, it is the declared absence
/// of one).
const GENESIS: &str = "0000000000000000000000000000000000000000000000000000000000000000";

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

/// One attestation record's fields (the line's first six fields; the
/// chain fields are derived by the writer).
pub(crate) struct AttestRecord {
    /// Runtime UTC timestamp, the info::clock ISO shape.
    pub timestamp: String,
    /// The commit the binary was built from (`build_hash`, possibly
    /// "unknown" — recorded verbatim, the log never guesses).
    pub commit: String,
    /// The blake3 (hex, no prefix) the anchor gate verified over the
    /// tap object bytes that actually loaded.
    pub tap_b3: String,
    /// The build's commit-signature stamp verbatim
    /// (`verified:<fpr>`, `unsigned`, ... — the D5 row's own input).
    pub sig_state: String,
    /// The attach chain step that won (the TapKind label).
    pub chain_step: String,
    /// The admission seal (night-frontier-Z13): the kernel's own
    /// verdict over the admitted object, or None when the seat
    /// could not answer (the record then carries `none` — an
    /// honest gap, never a blocked attach: the log is evidence).
    pub seal: Option<AdmissionSeal>,
}

/// The v1 record's digest (night-netrunner-Z1's payload, byte-exact
/// and untouched): BLAKE3 over the domain tag and the record's six
/// own fields plus the previous record's digest. Changing this
/// function breaks every pre-seal log on every host — it is frozen
/// exactly as it shipped, the replay's whole point.
fn record_digest(prev_b3: &str, rec: &AttestRecord) -> String {
    let payload = format!(
        "{DOMAIN} {} {} {} {} {} {prev_b3}",
        rec.timestamp, rec.commit, rec.tap_b3, rec.sig_state, rec.chain_step
    );
    blake3::hash(payload.as_bytes()).to_hex().to_string()
}

/// The v2 record's digest: the same domain tag, the grammar token,
/// the six fields, the seal token, and the previous digest. The
/// grammar token in the payload makes a v1 and a v2 payload
/// disjoint by construction (no v1 payload begins with `v2`).
fn record_digest_v2(prev_b3: &str, rec: &AttestRecord) -> String {
    let seal = seal_token(&rec.seal);
    let payload = format!(
        "{DOMAIN} v2 {} {} {} {} {} {seal} {prev_b3}",
        rec.timestamp, rec.commit, rec.tap_b3, rec.sig_state, rec.chain_step
    );
    blake3::hash(payload.as_bytes()).to_hex().to_string()
}

/// The seal's wire token (the writer and the verifier's one
/// serializer — `none` when the seat could not answer).
fn seal_token(seal: &Option<AdmissionSeal>) -> String {
    seal.map(AdmissionSeal::token)
        .unwrap_or_else(|| "none".to_string())
}

/// The full log line for one record (the append format AND the
/// verifier's recomputation source — one serializer, no drift).
fn record_line(prev_b3: &str, rec: &AttestRecord) -> String {
    let digest = record_digest_v2(prev_b3, rec);
    format!(
        "v2 {} {} {} {} {} {} {prev_b3} {digest}",
        rec.timestamp,
        rec.commit,
        rec.tap_b3,
        rec.sig_state,
        rec.chain_step,
        seal_token(&rec.seal)
    )
}

/// Append one record to the log, chaining onto the current head.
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
    let prev = current_head(path).unwrap_or_else(|| GENESIS.to_string());
    let line = record_line(&prev, rec);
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
    {
        if e.kind() != std::io::ErrorKind::AlreadyExists {
            return Err(e);
        }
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

/// The current head digest (the last record's `record-b3`), `None`
/// when the file is absent or empty. `None` also answers a final
/// line that does not parse — the append then chains from the
/// genesis, and the verifier below names the torn tail honestly
/// instead of the writer guessing at it.
fn current_head(path: &Path) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    let last = text.lines().rev().find(|l| !l.trim().is_empty())?;
    let tokens: Vec<&str> = last.split_whitespace().collect();
    let well_shaped = match tokens.first() {
        Some(&"v1") => tokens.len() == 8,
        Some(&"v2") => tokens.len() == 9,
        _ => false,
    };
    if well_shaped {
        tokens.last().map(|t| t.to_string())
    } else {
        None
    }
}

/// The replay verdict over a log file: record count, head digest,
/// chain integrity, and the first break's line number plus its
/// reason (both named, the estate's fails-by-name law).
pub(crate) struct ChainVerdict {
    /// How many records the file carries (parsed or not — a torn tail
    /// counts, and names itself in `reason`).
    pub records: usize,
    /// The last VALID record's digest, or the genesis when the file
    /// is empty/absent. On a broken chain this is the digest of the
    /// last record BEFORE the break — the honest head the surviving
    /// prefix proves.
    pub head: String,
    /// Whether every record verified and linked.
    pub intact: bool,
    /// The 1-based line number of the first break, when one exists.
    pub break_line: Option<usize>,
    /// The human sentence: why the chain broke, or "chain intact".
    pub reason: String,
}

/// Replay the whole log and verify the hash chain.
///
/// A missing file is the empty log — `records: 0`, the genesis head,
/// intact, and a reason that says so plainly (a host where attach
/// never ran has nothing to hide and nothing to show). Every
/// mismatch is named by line: a rewritten field (digest drift), a
/// spliced record (prev linkage), a truncated or torn line (shape).
pub(crate) fn verify_chain(path: &Path) -> ChainVerdict {
    let Ok(text) = std::fs::read_to_string(path) else {
        return ChainVerdict {
            records: 0,
            head: GENESIS.to_string(),
            intact: true,
            break_line: None,
            reason: "no attestation log on this host (attach has not run)".to_string(),
        };
    };
    let mut prev = GENESIS.to_string();
    let mut records = 0usize;
    for (index, line) in text.lines().enumerate() {
        let number = index + 1;
        if line.trim().is_empty() {
            continue;
        }
        let tokens: Vec<&str> = line.split_whitespace().collect();
        let (seal, prev_at, digest_at) = match tokens.first() {
            Some(&"v1") if tokens.len() == 8 => (None, &tokens[6], &tokens[7]),
            Some(&"v2") if tokens.len() == 9 => {
                // The seal token: `none` when the seat could not
                // answer, else the exact `tag:verified:xlated:jited`
                // shape the writer serialized — a malformed token is
                // a broken line, named by the parse.
                let seal = if tokens[6] == "none" {
                    None
                } else {
                    match AdmissionSeal::parse(tokens[6]) {
                        Some(seal) => Some(seal),
                        None => {
                            return broken(
                                records,
                                prev,
                                number,
                                "the record's admission seal does not parse (the token is malformed)",
                            );
                        }
                    }
                };
                (seal, &tokens[7], &tokens[8])
            }
            _ => {
                return broken(records, prev, number, "the line is not a v1 or v2 record");
            }
        };
        let rec = AttestRecord {
            timestamp: tokens[1].to_string(),
            commit: tokens[2].to_string(),
            tap_b3: tokens[3].to_string(),
            sig_state: tokens[4].to_string(),
            chain_step: tokens[5].to_string(),
            seal,
        };
        let recomputed = if tokens[0] == "v1" {
            record_digest(&prev, &rec)
        } else {
            record_digest_v2(&prev, &rec)
        };
        if *prev_at != prev {
            return broken(
                records,
                prev,
                number,
                "the record's prev link does not match the chain head",
            );
        }
        if *digest_at != recomputed {
            return broken(
                records,
                prev,
                number,
                "the record's digest does not recompute (a field was edited)",
            );
        }
        prev = recomputed;
        records += 1;
    }
    ChainVerdict {
        records,
        head: prev,
        intact: true,
        break_line: None,
        reason: "chain intact".to_string(),
    }
}

/// The broken-chain verdict constructor (the surviving prefix's
/// facts plus the break's coordinates).
fn broken(records: usize, head: String, line: usize, why: &str) -> ChainVerdict {
    ChainVerdict {
        records,
        head,
        intact: false,
        break_line: Some(line),
        reason: format!("chain broken at line {line}: {why}"),
    }
}

#[cfg(test)]
#[path = "../../../test/ebpf/attest_log_tests.rs"]
mod tests;
