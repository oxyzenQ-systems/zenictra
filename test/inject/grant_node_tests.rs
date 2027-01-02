// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The grant's node lane, pinned (night-latenight-1): the refusal
//! sentence, the retired-plumbing recipe and the /etc/group parser
//! are pure pins; the codec round trip runs against the REAL kernel
//! xattr store on a tmpfs file (the kernel's `posix_acl_valid` is
//! the judge — a blob it refuses is refused here with EINVAL). The
//! round trip reads a filesystem, so it rides only the native lanes,
//! never miri (the admission law) — and its imports ride with it,
//! so the miri build carries no unused name; the identity-switching
//! verification child needs root and is proven by the CI proof
//! battery's `sudo zenictra attach` + unprivileged `on`.

use super::{GrantReport, NODE, groups_in, refusal, retired_remedy};

#[cfg(not(miri))]
use std::os::unix::fs::PermissionsExt as _;

#[cfg(not(miri))]
use crate::inject::grant::{self as acl, ACL_GROUP_OBJ, RW, from_mode, upsert};
#[cfg(not(miri))]
use crate::inject::grant_node::{read_stored, remove_stored, write_acl};

#[test]
fn a_denied_open_names_the_one_command_that_fixes_it() {
    let denied = std::io::Error::from_raw_os_error(libc::EACCES);
    let line = refusal(&denied);
    assert!(line.contains("Permission denied"), "{line}");
    assert!(
        line.contains("`sudo zenictra attach` plants the tap and hands this user the grant"),
        "{line}"
    );
    // The retired recipes are gone from the sentence.
    assert!(!line.contains("udev"), "{line}");
    assert!(!line.contains("uaccess"), "{line}");
    assert!(!line.contains("systemd"), "{line}");
}

#[test]
fn a_missing_node_names_the_module() {
    let missing = std::io::Error::from_raw_os_error(libc::ENOENT);
    let line = refusal(&missing);
    assert!(line.contains("sudo modprobe uinput"), "{line}");
    // Any other shape passes through untouched.
    let other = std::io::Error::from_raw_os_error(libc::EIO);
    assert_eq!(refusal(&other), other.to_string());
}

#[test]
fn the_report_names_the_user_and_the_node() {
    let armed = GrantReport::Armed {
        name: "rezky".into(),
        uid: 1000,
        changed: true,
    };
    let text = armed.to_string();
    assert!(
        text.contains("rezky (uid 1000) holds rw on /dev/uinput"),
        "{text}"
    );
    assert!(
        text.contains("verified by a real open as that user"),
        "{text}"
    );
    let again = GrantReport::Armed {
        name: "rezky".into(),
        uid: 1000,
        changed: false,
    };
    assert!(again.to_string().contains("already armed"), "{again}");
    let revoked = GrantReport::Revoked {
        name: "rezky".into(),
        uid: 1000,
    };
    assert!(
        revoked.to_string().contains("revoked for rezky"),
        "{revoked}"
    );
    let none = GrantReport::NothingToRevoke {
        name: "rezky".into(),
        uid: 1000,
    };
    assert!(none.to_string().contains("nothing to revoke"), "{none}");
    assert!(
        GrantReport::RootNeedsNone
            .to_string()
            .contains("root opens /dev/uinput")
    );
}

#[test]
fn the_retired_plumbing_recipe_removes_exactly_what_it_names() {
    let all = [
        "/etc/udev/rules.d/60-zenictra-uinput.rules",
        "/etc/systemd/system/zenictra-attach.service",
        "/etc/systemd/system/zenictra-handover.path",
        "/etc/systemd/system/zenictra-handover.service",
    ];
    let recipe = retired_remedy(&all, true);
    assert!(
        recipe.contains(
            "sudo systemctl disable --now zenictra-handover.path zenictra-attach.service"
        ),
        "{recipe}"
    );
    assert!(
        recipe.contains(&format!("sudo rm -f {}", all.join(" "))),
        "{recipe}"
    );
    assert!(
        recipe.contains("sudo udevadm control --reload-rules"),
        "{recipe}"
    );
    assert!(
        recipe.contains("`sudo zenictra attach` arms the grant itself"),
        "{recipe}"
    );
    // A non-systemd host drops the unit step; a rule alone drops
    // nothing else.
    let rule_only = ["usr/lib/udev/rules.d/60-zenictra-uinput.rules"];
    let recipe = retired_remedy(&rule_only, false);
    assert!(!recipe.contains("systemctl"), "{recipe}");
    assert!(
        recipe.contains("sudo rm -f usr/lib/udev/rules.d/60-zenictra-uinput.rules"),
        "{recipe}"
    );
    // Units alone never touch udev.
    let units_only = ["/etc/systemd/system/zenictra-handover.path"];
    let recipe = retired_remedy(&units_only, true);
    assert!(!recipe.contains("udevadm"), "{recipe}");
    assert!(recipe.contains("systemctl disable"), "{recipe}");
}

/// A scratch file on a filesystem that stores ACLs: tmpfs when the
/// host offers one, the temp dir otherwise. The guard removes the
/// file when the test ends, pass or panic. The entry's uid is the
/// test user's own: the test runs unprivileged, and the kernel lets
/// a file OWNER arm, alter, and revoke ACL entries (set_posix_acl,
/// fs/posix_acl.c: the inode's owner or CAP_FOWNER) — the same
/// record shape and the same kernel judge the root lane meets on the
/// root-owned node. The owner law itself (a non-owner cannot touch
/// the ACL) is proven by the CI proof battery on the real
/// /dev/uinput as the granted user.
#[cfg(not(miri))]
struct Scratch(std::path::PathBuf, std::ffi::CString);

#[cfg(not(miri))]
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

#[cfg(not(miri))]
fn scratch() -> Scratch {
    use std::os::unix::fs::OpenOptionsExt as _;
    let base = if std::path::Path::new("/dev/shm").is_dir() {
        std::path::PathBuf::from("/dev/shm")
    } else {
        std::env::temp_dir()
    };
    let path = base.join(format!(
        "zenictra-grant-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.subsec_nanos())
    ));
    let file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o660)
        .open(&path)
        .expect("the scratch file");
    drop(file);
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o660))
        .expect("the scratch mode rides no umask");
    let cpath =
        std::ffi::CString::new(path.as_os_str().as_encoded_bytes()).expect("a UTF-8 scratch path");
    Scratch(path, cpath)
}

#[cfg(not(miri))]
fn mode_of(path: &std::path::Path) -> u32 {
    std::fs::metadata(path)
        .expect("the scratch metadata")
        .permissions()
        .mode()
        & 0o777
}

#[cfg(not(miri))]
#[test]
fn the_kernel_accepts_the_grant_it_rejects_a_malformed_one_and_the_revoke_collapses() {
    let scratch = scratch();
    let (path, cpath) = (&scratch.0, &scratch.1);
    // A plain 0o660 file carries no stored ACL.
    assert_eq!(mode_of(path), 0o660);
    assert!(matches!(read_stored(cpath), Ok(None)));
    let me = unsafe { libc::getuid() };
    // The grant: the kernel validates the record on arrival.
    let armed = upsert(&from_mode(0o660), me, RW);
    write_acl(cpath, &armed).expect("the kernel accepts a valid ACL record");
    // The read-back is byte-exact, and the inode's group bits now
    // show the mask (rw) — the mode reads unchanged.
    assert_eq!(read_stored(cpath).unwrap().unwrap(), acl::encode(&armed));
    assert_eq!(mode_of(path), 0o660);
    // A record the kernel refuses: the group entry ahead of the
    // named user. EINVAL proves the judge is live — the codec's own
    // validator is not the only thing standing between a bad blob
    // and the node.
    let mut malformed = armed.clone();
    malformed.swap(1, 2);
    match write_acl(cpath, &malformed) {
        Err(super::GrantError::WriteFailed(detail)) => {
            assert!(detail.contains("22"), "EINVAL named: {detail}");
        }
        other => panic!("a malformed record must be refused, got {other:?}"),
    }
    // The refused write left the stored record untouched.
    assert_eq!(read_stored(cpath).unwrap().unwrap(), acl::encode(&armed));
    // The revoke: the record goes, the mode stands as it was.
    remove_stored(cpath).expect("the record is removed");
    assert!(matches!(read_stored(cpath), Ok(None)));
    assert_eq!(mode_of(path), 0o660);
}

#[cfg(not(miri))]
#[test]
fn the_kernel_keeps_the_group_entry_blind_on_a_600_node() {
    let scratch = scratch();
    let (path, cpath) = (&scratch.0, &scratch.1);
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600)).expect("chmod 600");
    let me = unsafe { libc::getuid() };
    let armed = upsert(&from_mode(0o600), me, RW);
    write_acl(cpath, &armed).expect("the kernel accepts the record");
    // The mask (rw) becomes the mode's group bits; the group entry
    // itself stays at 0 — the stored record carries both facts.
    assert_eq!(mode_of(path), 0o660);
    let stored = acl::parse(&read_stored(cpath).unwrap().unwrap()).unwrap();
    assert_eq!(stored, armed);
    assert_eq!(
        stored
            .iter()
            .find(|e| e.tag == ACL_GROUP_OBJ)
            .map(|e| e.perm),
        Some(0)
    );
    remove_stored(cpath).expect("the record is removed");
}

#[test]
fn the_group_file_names_the_users_groups_and_skips_noise() {
    let file = concat!(
        "root:x:0:\n",
        "wheel:x:985:rezky,alice\n",
        "# a comment, not a group\n",
        "input:x:971:\n",
        "video:x:986:rezky\n",
        "broken\n",
        "rezky:x:1000:\n",
        "users:x:100: alice ,bob\n",
        "ghost:x:not-a-number:rezky\n",
    );
    assert_eq!(groups_in(file, "rezky"), vec![985, 986]);
    assert_eq!(groups_in(file, "alice"), vec![985, 100]);
    assert!(groups_in(file, "nobody").is_empty());
    assert!(groups_in("", "rezky").is_empty());
}

#[test]
fn the_node_is_the_uinput_node() {
    assert_eq!(NODE, "/dev/uinput");
}
