// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Pin path constants + presence/cleanup helpers.
//!
//! Single source of truth for every bpffs path the tap's control
//! plane owns (the zylaxion pin discipline, trimmed to zenictra's M0
//! inventory): one directory, one program pin, one link pin, one pin
//! per map — every path constant here is the exact string `bpftool`
//! prints and the loader opens.

use std::path::Path;

/// Root pin directory on bpffs. Everything zenictra leaves in the
/// kernel lives under this one directory — `detach` removes it whole.
pub const PIN_DIR: &str = "/sys/fs/bpf/zenictra";

/// Program pin (the tap program itself, for introspection and reload).
pub const PIN_PROG: &str = "/sys/fs/bpf/zenictra/tap";

/// Link pin (the attachment — this is what keeps the tap alive after
/// the attach process exits; unlinking it detaches the tap).
pub const PIN_LINK: &str = "/sys/fs/bpf/zenictra/tap_link";

/// Map pins — the control plane. The kernel reads `control` (the
/// gate); the player opens `events` and `dropped` (the overflow
/// ledger, night-masterzen-4); every surface is introspectable
/// with stock bpftool.
pub const PIN_MAP_CONTROL: &str = "/sys/fs/bpf/zenictra/control";
pub const PIN_MAP_EVENTS: &str = "/sys/fs/bpf/zenictra/events";
/// The overflow ledger's pin (night-masterzen-4): the dropped-event
/// counter the player polls to resync held state after a ring-full
/// drop.
pub const PIN_MAP_DROPPED: &str = "/sys/fs/bpf/zenictra/dropped";

/// Every pin the attach lane plants, in removal order (link first —
/// unlinking the link detaches the tap; maps and program last).
pub const ALL_PINS: [&str; 5] = [
    PIN_LINK,
    PIN_PROG,
    PIN_MAP_CONTROL,
    PIN_MAP_EVENTS,
    PIN_MAP_DROPPED,
];

/// True when every pin of a complete attach exists. A partial pin set
/// (a crashed attach, a manual rm) reads as NOT attached — `attach`
/// cleans and replants, the same self-heal posture the zylaxion
/// lineage carried, minus the forensics (the kernel owns the state).
pub fn all_pins_present() -> bool {
    ALL_PINS.iter().all(|p| Path::new(p).exists())
}

/// True when at least one pin exists — the "zenictra left something in
/// the kernel" signal `attach` uses to clean and replant and `detach`
/// uses to report idempotence.
pub fn any_pin_present() -> bool {
    ALL_PINS.iter().any(|p| Path::new(p).exists())
}

/// Whether the current user could actually unlink the pins: the
/// kernel's own access(2) answer for write permission on the pin
/// directory. Unlink permission lives on the CONTAINING DIRECTORY, not
/// the file — a hand-over that owns the pin files but not the
/// directory lets the user open every map yet never detach. Root
/// bypasses DAC entirely, so callers combine this pure fact with
/// `geteuid().is_root()` and let the privilege gate own the negation
/// discipline.
///
/// Every error path reads as NOT removable (EACCES on a foreign
/// directory, the bpffs mount remounted read-only, a vanished
/// directory): the safe direction — the pre-flight refuses and
/// nothing is touched.
pub fn pins_removable_by_current_user() -> bool {
    nix::unistd::access(PIN_DIR, nix::unistd::AccessFlags::W_OK).is_ok()
}

/// Whether the current user could also rmdir the pin directory
/// itself: the kernel's own access(2) answer for write-and-execute
/// permission on the pin directory's PARENT. rmdir permission lives
/// on the parent — on a stock systemd bpffs mount that parent is the
/// root-owned 0700 mount root (/sys/fs/bpf), which no unprivileged
/// user will ever hold, so this fact is what separates "the pins can
/// be unlinked" from "the teardown can complete". Root bypasses DAC
/// entirely.
pub fn pin_dir_removable_by_current_user() -> bool {
    let parent = match Path::new(PIN_DIR).parent() {
        Some(p) => p,
        None => return false,
    };
    nix::unistd::access(
        parent,
        nix::unistd::AccessFlags::W_OK | nix::unistd::AccessFlags::X_OK,
    )
    .is_ok()
}

/// Unpin everything (best-effort, idempotent). Returns the names that
/// were actually removed so `detach` can report honestly, plus the
/// classified outcome of the pin-directory removal. The removal order
/// is [`ALL_PINS`] (link first), and the directory goes last of all.
pub fn clear_pins() -> (Vec<String>, PinDirRemoval) {
    remove_entries_and_dir(ALL_PINS.as_ref(), Path::new(PIN_DIR))
}

/// The cleanup core, shaped for both the real bpffs lane and the test
/// fixtures: remove every file in `entries` (in the given order — the
/// link pin must stay first so an interrupted cleanup leaves a
/// DETACHED tap), then classify the rmdir of `dir`. Returns the
/// removed entry paths (in the same order) and the classified
/// directory outcome. The real lane passes the pinned constants; the
/// fixture tests pass temp-directory contents — the classification
/// logic is identical, while the bpffs unlink itself never runs inside
/// a test.
pub fn remove_entries_and_dir(entries: &[&str], dir: &Path) -> (Vec<String>, PinDirRemoval) {
    let mut removed = Vec::new();
    for entry in entries {
        // A pin file is bpffs — a plain unlink. Removing the LINK pin
        // detaches the tap; the rest free their kernel objects once
        // the last reference (player fds) drops.
        if std::fs::remove_file(entry).is_ok() {
            removed.push((*entry).to_string());
        }
    }
    let outcome = remove_dir_classified(dir);
    (removed, outcome)
}

/// The classified outcome of the pin-directory removal: every outcome
/// is named, and only the two benign ones pass quietly. ENOTEMPTY maps
/// to [`PinDirRemoval::LeftForeignEntries`] (handled, not fatal — the
/// caller reports it honestly); ENOENT to
/// [`PinDirRemoval::AlreadyAbsent`]; every other error rides
/// [`PinDirRemoval::Unexpected`] for the caller to surface.
#[derive(Debug)]
pub enum PinDirRemoval {
    /// The directory was removed — the cleanup is complete.
    Removed,
    /// The directory was not there — already gone, equally fine.
    AlreadyAbsent,
    /// The directory holds entries zenictra did not create. Left in
    /// place: foreign entries are not ours to remove.
    LeftForeignEntries,
    /// Something else went wrong — the caller surfaces it.
    Unexpected(std::io::Error),
}

/// Classified rmdir over an arbitrary directory (the fixture-testable
/// core; the real lane is [`clear_pins`]).
pub fn remove_dir_classified(dir: &Path) -> PinDirRemoval {
    match std::fs::remove_dir(dir) {
        Ok(()) => PinDirRemoval::Removed,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => PinDirRemoval::AlreadyAbsent,
        Err(e) if e.kind() == std::io::ErrorKind::DirectoryNotEmpty => {
            PinDirRemoval::LeftForeignEntries
        }
        Err(e) => PinDirRemoval::Unexpected(e),
    }
}

#[cfg(test)]
#[path = "../../test/ebpf/pin_tests.rs"]
mod tests;
