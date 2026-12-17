// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

// Tests for the pin discipline (src/ebpf/pin.rs). The classification
// logic runs over FIXTURE directories (std::temp_dir-shaped); the
// real bpffs paths are constants only — the real-path lanes NEVER run
// inside a test.

use std::fs;
use std::path::PathBuf;

use super::{ALL_PINS, PIN_DIR, PinDirRemoval, remove_dir_classified, remove_entries_and_dir};

/// A fresh fixture directory holding one file per `names`.
fn fixture(names: &[&str]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "zenictra-pin-tests-{}-{:x}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).expect("the fixture directory");
    for name in names {
        fs::write(dir.join(name), b"fixture").expect("the fixture file");
    }
    dir
}

#[test]
fn the_pin_inventory_names_the_m0_control_plane() {
    // The M0 contract plus the night-masterzen-4 ledger: the link,
    // the program, the control map, the events ring, the dropped
    // ledger — five pins, link first (the removal order).
    assert_eq!(ALL_PINS.len(), 5);
    assert_eq!(ALL_PINS[0], "/sys/fs/bpf/zenictra/tap_link");
    assert_eq!(ALL_PINS[1], "/sys/fs/bpf/zenictra/tap");
    assert_eq!(ALL_PINS[2], "/sys/fs/bpf/zenictra/control");
    assert_eq!(ALL_PINS[3], "/sys/fs/bpf/zenictra/events");
    assert_eq!(ALL_PINS[4], "/sys/fs/bpf/zenictra/dropped");
    assert_eq!(PIN_DIR, "/sys/fs/bpf/zenictra");
}

#[test]
fn remove_clears_every_entry_then_the_directory() {
    let dir = fixture(&["tap_link", "tap", "control", "events"]);
    // The real lane passes absolute pin paths — the fixture mirrors
    // that shape.
    let entries: Vec<String> = ["tap_link", "tap", "control", "events"]
        .iter()
        .map(|n| dir.join(n).to_string_lossy().into_owned())
        .collect();
    let refs: Vec<&str> = entries.iter().map(std::string::String::as_str).collect();
    let (removed, outcome) = remove_entries_and_dir(&refs, &dir);
    assert_eq!(removed.len(), 4);
    assert!(matches!(outcome, PinDirRemoval::Removed));
    assert!(!dir.exists());
}

#[test]
fn remove_over_an_absent_directory_is_already_absent() {
    let gone = std::env::temp_dir().join("zenictra-pin-tests-gone-never-existed");
    let outcome = remove_dir_classified(&gone);
    assert!(matches!(outcome, PinDirRemoval::AlreadyAbsent));
}

#[test]
fn remove_leaves_foreign_entries_and_names_them() {
    let dir = fixture(&["foreign-entry"]);
    let outcome = remove_dir_classified(&dir);
    assert!(matches!(outcome, PinDirRemoval::LeftForeignEntries));
    assert!(dir.exists(), "foreign entries are not ours to remove");
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn remove_of_a_file_is_unexpected_not_a_silent_pass() {
    let dir = fixture(&[]);
    let file = dir.join("plain-file");
    fs::write(&file, b"not a directory").expect("the plain file");
    let outcome = remove_dir_classified(&file);
    assert!(matches!(outcome, PinDirRemoval::Unexpected(_)));
    fs::remove_dir_all(&dir).ok();
}
