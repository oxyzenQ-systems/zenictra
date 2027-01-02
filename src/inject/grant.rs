// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The /dev/uinput grant — the ONE permission `zenictra on` needs,
//! armed by `sudo zenictra attach` and revoked by `sudo zenictra
//! detach` (night-latenight-1, the owner's two-command contract:
//! `sudo zenictra attach`, then `zenictra on` — nothing else).
//!
//! The retired design asked the MACHINE for this grant: a udev rule
//! tagged the node for logind, logind's uaccess landed an ACL for the
//! active seat user, a boot oneshot and a login hand-over unit closed
//! the reboot gap — four system files, three units, and a grant that
//! hinged on a seat no headless runner has. The owner's desktop was
//! the proof, and it refused after every reboot.
//!
//! This lane asks nobody. `attach` already runs as root and already
//! knows the desktop user it hands the pins to; it writes the same
//! grant logind would have written — one POSIX ACL entry
//! (`ACL_USER <uid>`, read-write) on the node — through the xattr the
//! kernel stores ACLs in, reads it back, and then opens the node AS
//! that user in a forked child: the kernel's own permission
//! arithmetic, never a file-format guess. Synchronous, verified,
//! gone at `detach` or at the next boot (devtmpfs rebuilds the node).
//!
//! ## The exactness law
//!
//! Arming changes exactly one capability: the named uid gains
//! read-write on the node. Every other entry keeps its EFFECTIVE
//! rights bit for bit — the mask is recomputed from the entries, and
//! an entry's dead bits (permission the old mask already withheld)
//! are dropped rather than silently revived by the wider mask.
//!
//! ## The codec
//!
//! `system.posix_acl_access` is a little-endian record the kernel
//! validates on write (`posix_acl_valid`, fs/posix_acl.c): a version
//! word, then eight-byte entries ordered USER_OBJ, USER…, GROUP_OBJ,
//! GROUP…, MASK, OTHER — a named entry requires a mask. [`parse`]
//! runs the same state machine, so a blob the kernel would refuse
//! never earns a verdict here, and [`encode`] emits the canonical
//! order. Every function in this file is pure; the node's syscalls
//! live in the sibling `grant_node`.

/// The xattr the kernel stores a POSIX access ACL in
/// (include/uapi/linux/posix_acl_xattr.h), as the C string the
/// xattr(2) family takes — the str view is derived, never retyped.
pub(crate) const XATTR_C: &core::ffi::CStr = c"system.posix_acl_access";
pub(crate) const XATTR: &str = match XATTR_C.to_str() {
    Ok(name) => name,
    Err(_) => panic!("an ASCII xattr name"),
};

/// `POSIX_ACL_XATTR_VERSION`.
const ACL_VERSION: u32 = 0x0002;
/// `ACL_UNDEFINED_ID` — the id of every entry that carries none.
const UNDEFINED_ID: u32 = u32::MAX;

// The tag table (linux/posix_acl.h).
pub(crate) const ACL_USER_OBJ: u16 = 0x01;
pub(crate) const ACL_USER: u16 = 0x02;
pub(crate) const ACL_GROUP_OBJ: u16 = 0x04;
pub(crate) const ACL_GROUP: u16 = 0x08;
pub(crate) const ACL_MASK: u16 = 0x10;
pub(crate) const ACL_OTHER: u16 = 0x20;

// The permission bits (the rwx trio, the only bits a tag admits).
const READ: u16 = 4;
const WRITE: u16 = 2;
const EXECUTE: u16 = 1;
/// The grant's permission: read-write, never execute.
pub(crate) const RW: u16 = READ | WRITE;

/// One ACL entry, the kernel's own record shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Entry {
    pub tag: u16,
    pub perm: u16,
    pub id: u32,
}

impl Entry {
    /// An entry that carries no id (USER_OBJ, GROUP_OBJ, MASK,
    /// OTHER).
    const fn base(tag: u16, perm: u16) -> Self {
        Self {
            tag,
            perm,
            id: UNDEFINED_ID,
        }
    }

    /// A named entry (USER, GROUP) bound to one id.
    const fn named(tag: u16, perm: u16, id: u32) -> Self {
        Self { tag, perm, id }
    }
}

/// True for the entries that name an id (USER, GROUP) — the entries
/// that make a mask mandatory.
const fn is_named(tag: u16) -> bool {
    tag == ACL_USER || tag == ACL_GROUP
}

/// True for the whole group class: the entries the mask caps.
const fn in_group_class(tag: u16) -> bool {
    is_named(tag) || tag == ACL_GROUP_OBJ
}

/// The validator's states, in walk order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    UserObj,
    User,
    Group,
    Other,
    Done,
}

/// Run the kernel's own state machine (`posix_acl_valid`): the tag
/// order, the rwx-only permission law, the id law, the mask a named
/// entry demands. A blob that fails here is one `setxattr(2) would
/// answer EINVAL — refused before it can mislead a verdict.
pub(crate) fn validate(entries: &[Entry]) -> Result<(), &'static str> {
    let mut state = State::UserObj;
    let mut needs_mask = false;
    for entry in entries {
        if entry.perm & !(READ | WRITE | EXECUTE) != 0 {
            return Err("a permission bit outside rwx");
        }
        state = match entry.tag {
            ACL_USER_OBJ if state == State::UserObj => State::User,
            ACL_USER if state == State::User => {
                if entry.id == UNDEFINED_ID {
                    return Err("an ACL_USER entry without an id");
                }
                needs_mask = true;
                State::User
            }
            ACL_GROUP_OBJ if state == State::User => State::Group,
            ACL_GROUP if state == State::Group => {
                if entry.id == UNDEFINED_ID {
                    return Err("an ACL_GROUP entry without an id");
                }
                needs_mask = true;
                State::Group
            }
            ACL_MASK if state == State::Group => State::Other,
            ACL_OTHER if state == State::Other || (state == State::Group && !needs_mask) => {
                State::Done
            }
            ACL_USER_OBJ => return Err("ACL_USER_OBJ stands out of order"),
            ACL_USER => return Err("an ACL_USER entry stands past the named-user block"),
            ACL_GROUP_OBJ => return Err("ACL_GROUP_OBJ stands out of order"),
            ACL_GROUP => return Err("an ACL_GROUP entry stands before GROUP_OBJ"),
            ACL_MASK => return Err("ACL_MASK stands out of order or twice"),
            ACL_OTHER => return Err("ACL_OTHER needs a mask when a named entry exists"),
            _ => return Err("an entry with a tag the kernel does not know"),
        };
    }
    if state == State::Done {
        Ok(())
    } else {
        Err("the ACL must end with ACL_OTHER")
    }
}

/// Decode the on-disk record: the version word, then eight-byte
/// entries, then the kernel's own validator.
pub(crate) fn parse(blob: &[u8]) -> Result<Vec<Entry>, &'static str> {
    let Some(header) = blob.first_chunk::<4>() else {
        return Err("truncated before the version word");
    };
    if u32::from_le_bytes(*header) != ACL_VERSION {
        return Err("not a version 2 ACL");
    }
    let (records, tail) = blob[4..].as_chunks::<8>();
    if !tail.is_empty() {
        return Err("a partial entry");
    }
    let entries: Vec<Entry> = records
        .iter()
        .map(|c| Entry {
            tag: u16::from_le_bytes([c[0], c[1]]),
            perm: u16::from_le_bytes([c[2], c[3]]),
            id: u32::from_le_bytes([c[4], c[5], c[6], c[7]]),
        })
        .collect();
    validate(&entries)?;
    Ok(entries)
}

/// Encode the on-disk record — the inverse of [`parse`].
pub(crate) fn encode(entries: &[Entry]) -> Vec<u8> {
    let mut out = Vec::with_capacity(4 + 8 * entries.len());
    out.extend_from_slice(&ACL_VERSION.to_le_bytes());
    for entry in entries {
        out.extend_from_slice(&entry.tag.to_le_bytes());
        out.extend_from_slice(&entry.perm.to_le_bytes());
        out.extend_from_slice(&entry.id.to_le_bytes());
    }
    out
}

/// The ACL a plain mode carries: the three base entries, no xattr on
/// disk. `mode` is the permission bits only (0o777 and below).
pub(crate) fn from_mode(mode: u32) -> Vec<Entry> {
    let bits = |shift: u32| ((mode >> shift) & 0o7) as u16;
    vec![
        Entry::base(ACL_USER_OBJ, bits(6)),
        Entry::base(ACL_GROUP_OBJ, bits(3)),
        Entry::base(ACL_OTHER, bits(0)),
    ]
}

/// The mask an ACL carries: the explicit one, or — in the no-mask
/// shape, which by law has no named entry — the group entry's own
/// permission, which then IS the whole group class.
fn mask_of(entries: &[Entry]) -> u16 {
    entries
        .iter()
        .find(|e| e.tag == ACL_MASK)
        .or_else(|| entries.iter().find(|e| e.tag == ACL_GROUP_OBJ))
        .map_or(0, |e| e.perm)
}

/// The EFFECTIVE permission the ACL hands one uid: the entry's own
/// bits cut to the mask; 0 when the uid has no entry.
pub(crate) fn effective(entries: &[Entry], uid: u32) -> u16 {
    let mask = mask_of(entries);
    entries
        .iter()
        .find(|e| e.tag == ACL_USER && e.id == uid)
        .map_or(0, |e| e.perm & mask)
}

/// Every group-class entry with its dead bits dropped: the bits the
/// CURRENT mask already withheld were never effective, and keeping
/// them would let a wider mask revive them. The walk itself changes
/// no effective right.
fn normalized(entries: &[Entry]) -> Vec<Entry> {
    let mask = mask_of(entries);
    entries
        .iter()
        .map(|e| {
            if in_group_class(e.tag) {
                Entry {
                    perm: e.perm & mask,
                    ..*e
                }
            } else {
                *e
            }
        })
        .collect()
}

/// Recompute the mask as the union of the group class and place it
/// ahead of OTHER — the kernel's own rule for a valid mask.
fn set_mask(entries: &mut Vec<Entry>) {
    let mask = entries
        .iter()
        .filter(|e| in_group_class(e.tag))
        .fold(0, |acc, e| acc | e.perm);
    if let Some(slot) = entries.iter_mut().find(|e| e.tag == ACL_MASK) {
        slot.perm = mask;
        return;
    }
    let at = entries
        .iter()
        .position(|e| e.tag == ACL_OTHER)
        .unwrap_or(entries.len());
    entries.insert(at, Entry::base(ACL_MASK, mask));
}

/// Arm — the pure core: the uid's entry carries `perm`, every other
/// entry keeps its effective rights exactly, the mask follows. The
/// result equals the input when the entry already holds `perm`
/// (idempotent — the re-attach lane reads the same answer).
pub(crate) fn upsert(entries: &[Entry], uid: u32, perm: u16) -> Vec<Entry> {
    let mut out: Vec<Entry> = normalized(entries)
        .into_iter()
        .filter(|e| !(e.tag == ACL_USER && e.id == uid))
        .collect();
    let at = out
        .iter()
        .position(|e| matches!(e.tag, ACL_GROUP_OBJ | ACL_GROUP | ACL_MASK | ACL_OTHER))
        .unwrap_or(out.len());
    out.insert(at, Entry::named(ACL_USER, perm, uid));
    // The named users stand sorted by id (the canonical order libacl
    // emits; the kernel accepts any order inside the block).
    let first = out.iter().position(|e| e.tag == ACL_USER).unwrap_or(0);
    let last = out
        .iter()
        .rposition(|e| e.tag == ACL_USER)
        .map_or(0, |i| i + 1);
    out[first..last].sort_by_key(|e| e.id);
    set_mask(&mut out);
    out
}

/// Revoke — the pure core: drop the uid's entry. `None` when the uid
/// holds no entry (nothing to revoke). When no named entry remains
/// the mask goes too (the kernel accepts OTHER right behind the
/// group class only when nothing is named) and the caller collapses
/// the ACL to its mode ([`equiv_mode`]).
pub(crate) fn remove(entries: &[Entry], uid: u32) -> Option<Vec<Entry>> {
    if !entries.iter().any(|e| e.tag == ACL_USER && e.id == uid) {
        return None;
    }
    let mut out: Vec<Entry> = normalized(entries)
        .into_iter()
        .filter(|e| !(e.tag == ACL_USER && e.id == uid))
        .collect();
    if out.iter().any(|e| is_named(e.tag)) {
        set_mask(&mut out);
    } else {
        out.retain(|e| e.tag != ACL_MASK);
    }
    Some(out)
}

/// The mode an entry-free ACL is equivalent to — the bits to restore
/// once the xattr is removed (the inode's group bits showed the
/// mask while the ACL lived). `None` while any named entry or mask
/// remains: that ACL is not a mode.
pub(crate) fn equiv_mode(entries: &[Entry]) -> Option<u32> {
    if entries.iter().any(|e| is_named(e.tag) || e.tag == ACL_MASK) {
        return None;
    }
    let get = |tag: u16| {
        entries
            .iter()
            .find(|e| e.tag == tag)
            .map_or(0, |e| u32::from(e.perm))
    };
    Some(get(ACL_USER_OBJ) << 6 | get(ACL_GROUP_OBJ) << 3 | get(ACL_OTHER))
}

#[cfg(test)]
#[path = "../../test/inject/grant_tests.rs"]
mod tests;
