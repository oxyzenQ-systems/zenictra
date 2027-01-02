// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The grant codec's pure pins (night-latenight-1): the kernel's
//! validator mirrored entry for entry, the byte layout of the
//! record, the exactness law, and the revoke's collapse to a mode.
//! Miri-safe — nothing here touches a filesystem.

use crate::inject::grant::{
    ACL_GROUP_OBJ, ACL_MASK, ACL_OTHER, ACL_USER, ACL_USER_OBJ, Entry, RW, effective, encode,
    equiv_mode, from_mode, parse, remove, upsert, validate,
};

fn base(tag: u16, perm: u16) -> Entry {
    Entry {
        tag,
        perm,
        id: u32::MAX,
    }
}

fn named(tag: u16, perm: u16, id: u32) -> Entry {
    Entry { tag, perm, id }
}

#[test]
fn the_record_is_little_endian_eight_byte_entries_after_a_version_word() {
    // A 0o660 node armed for uid 1000: five entries, 44 bytes.
    let armed = upsert(&from_mode(0o660), 1000, RW);
    let blob = encode(&armed);
    assert_eq!(blob.len(), 4 + 8 * 5);
    // The version word (0x0002), little-endian.
    assert_eq!(&blob[..4], &[0x02, 0x00, 0x00, 0x00]);
    // The first entry: USER_OBJ, rw, the undefined id.
    assert_eq!(
        &blob[4..12],
        &[0x01, 0x00, 0x06, 0x00, 0xff, 0xff, 0xff, 0xff]
    );
    // The second entry: USER, rw, id 1000 = 0x3e8.
    assert_eq!(
        &blob[12..20],
        &[0x02, 0x00, 0x06, 0x00, 0xe8, 0x03, 0x00, 0x00]
    );
    // The round trip is exact.
    assert_eq!(parse(&blob).unwrap(), armed);
}

#[test]
fn a_plain_mode_is_three_base_entries() {
    assert_eq!(
        from_mode(0o640),
        vec![
            base(ACL_USER_OBJ, 0o6),
            base(ACL_GROUP_OBJ, 0o4),
            base(ACL_OTHER, 0o0)
        ]
    );
    // The setuid-styled bits never leak into a permission byte.
    assert_eq!(from_mode(0o4755), from_mode(0o755));
}

#[test]
fn the_validator_mirrors_the_kernel_state_machine() {
    let good = upsert(&from_mode(0o600), 7, RW);
    assert!(validate(&good).is_ok());
    // The no-mask shape is legal only without a named entry.
    assert!(validate(&from_mode(0o660)).is_ok());
    // A named entry without a mask: OTHER refuses.
    let named_no_mask = vec![
        base(ACL_USER_OBJ, 0o6),
        named(ACL_USER, 0o6, 7),
        base(ACL_GROUP_OBJ, 0o6),
        base(ACL_OTHER, 0o0),
    ];
    assert!(validate(&named_no_mask).is_err());
    // The tag order is the walk order.
    let swapped = vec![
        base(ACL_USER_OBJ, 0o6),
        base(ACL_GROUP_OBJ, 0o6),
        named(ACL_USER, 0o6, 7),
        base(ACL_MASK, 0o6),
        base(ACL_OTHER, 0o0),
    ];
    assert!(validate(&swapped).is_err());
    // The record must end with OTHER.
    let open_ended = vec![base(ACL_USER_OBJ, 0o6), base(ACL_GROUP_OBJ, 0o6)];
    assert!(validate(&open_ended).is_err());
    // Only rwx bits, only known tags, ids on named entries.
    assert!(validate(&[base(ACL_USER_OBJ, 0o10)]).is_err());
    assert!(validate(&[base(0x40, 0o6), base(ACL_OTHER, 0o0)]).is_err());
    assert!(validate(&[named(ACL_USER, 0o6, u32::MAX), base(ACL_OTHER, 0o0)]).is_err());
    // A second entry after OTHER is refused.
    let mut doubled = good.clone();
    doubled.push(base(ACL_OTHER, 0o0));
    assert!(validate(&doubled).is_err());
}

#[test]
fn the_decoder_refuses_what_the_kernel_refuses() {
    let armed = upsert(&from_mode(0o660), 1000, RW);
    let blob = encode(&armed);
    // The version word.
    let mut bad_version = blob.clone();
    bad_version[0] = 0x01;
    assert!(parse(&bad_version).is_err());
    // A partial entry.
    assert!(parse(&blob[..blob.len() - 1]).is_err());
    // A truncated header.
    assert!(parse(&[0x02, 0x00]).is_err());
    // An out-of-order record the bytes alone would let through.
    let mut bad_order = blob.clone();
    bad_order[12] = ACL_GROUP_OBJ as u8;
    assert!(parse(&bad_order).is_err());
    // The good record parses.
    assert_eq!(parse(&blob).unwrap(), armed);
}

#[test]
fn arming_a_660_node_adds_one_named_user_and_a_mask() {
    let armed = upsert(&from_mode(0o660), 1000, RW);
    assert_eq!(
        armed,
        vec![
            base(ACL_USER_OBJ, 0o6),
            named(ACL_USER, 0o6, 1000),
            base(ACL_GROUP_OBJ, 0o6),
            base(ACL_MASK, 0o6),
            base(ACL_OTHER, 0o0),
        ]
    );
    assert_eq!(effective(&armed, 1000), RW);
    assert_eq!(effective(&armed, 1001), 0);
    assert!(validate(&armed).is_ok());
}

#[test]
fn arming_a_600_node_widens_the_mask_to_the_grant_alone() {
    let armed = upsert(&from_mode(0o600), 1000, RW);
    assert_eq!(
        armed,
        vec![
            base(ACL_USER_OBJ, 0o6),
            named(ACL_USER, 0o6, 1000),
            base(ACL_GROUP_OBJ, 0o0),
            base(ACL_MASK, 0o6),
            base(ACL_OTHER, 0o0),
        ]
    );
    // The group entry stays blind: the mask is the union, the group
    // entry's OWN bits are the cap on its effective rights.
    let group_effective = armed
        .iter()
        .find(|e| e.tag == ACL_GROUP_OBJ)
        .map(|e| e.perm)
        .unwrap_or(0o7)
        & armed
            .iter()
            .find(|e| e.tag == ACL_MASK)
            .map(|e| e.perm)
            .unwrap_or(0);
    assert_eq!(group_effective, 0);
}

#[test]
fn the_exactness_law_keeps_every_other_effective_right() {
    // A node an admin already shaped: uid 42 holds rwx on paper, the
    // mask withholds everything but r; the group holds rwx on paper.
    let admin = vec![
        base(ACL_USER_OBJ, 0o6),
        named(ACL_USER, 0o7, 42),
        base(ACL_GROUP_OBJ, 0o7),
        base(ACL_MASK, 0o4),
        base(ACL_OTHER, 0o0),
    ];
    assert_eq!(effective(&admin, 42), 0o4);
    let armed = upsert(&admin, 1000, RW);
    // Our entry lands with rw; uid 42 keeps exactly r — a wider
    // mask never revives the bits it never had.
    assert_eq!(effective(&armed, 42), 0o4);
    assert_eq!(effective(&armed, 1000), RW);
    // The group entry keeps its effective r too.
    let group = armed.iter().find(|e| e.tag == ACL_GROUP_OBJ).unwrap();
    let mask = armed.iter().find(|e| e.tag == ACL_MASK).unwrap();
    assert_eq!(group.perm & mask.perm, 0o4);
    assert!(validate(&armed).is_ok());
}

#[test]
fn arming_is_idempotent_and_keeps_the_named_users_sorted() {
    let once = upsert(&from_mode(0o660), 1000, RW);
    let twice = upsert(&once, 1000, RW);
    assert_eq!(once, twice);
    // A lower uid joins ahead of the standing one.
    let with_five = upsert(&once, 5, RW);
    let ids: Vec<u32> = with_five
        .iter()
        .filter(|e| e.tag == ACL_USER)
        .map(|e| e.id)
        .collect();
    assert_eq!(ids, vec![5, 1000]);
    assert!(validate(&with_five).is_ok());
}

#[test]
fn revoking_drops_the_entry_and_the_mask_when_nothing_named_remains() {
    let armed = upsert(&from_mode(0o660), 1000, RW);
    let revoked = remove(&armed, 1000).expect("the entry stood");
    assert_eq!(
        revoked,
        vec![
            base(ACL_USER_OBJ, 0o6),
            base(ACL_GROUP_OBJ, 0o6),
            base(ACL_OTHER, 0o0),
        ]
    );
    // The collapsed ACL IS the mode it came from.
    assert_eq!(equiv_mode(&revoked), Some(0o660));
    assert!(validate(&revoked).is_ok());
    // An absent uid has nothing to revoke.
    assert!(remove(&revoked, 1000).is_none());
    assert!(remove(&armed, 1001).is_none());
}

#[test]
fn revoking_keeps_the_acl_when_another_named_entry_remains() {
    let two = upsert(&upsert(&from_mode(0o660), 1000, RW), 2000, 0o4);
    let one = remove(&two, 1000).expect("uid 1000 held an entry");
    assert_eq!(
        one,
        vec![
            base(ACL_USER_OBJ, 0o6),
            named(ACL_USER, 0o4, 2000),
            base(ACL_GROUP_OBJ, 0o6),
            base(ACL_MASK, 0o6),
            base(ACL_OTHER, 0o0),
        ]
    );
    assert_eq!(effective(&one, 2000), 0o4);
    // Not a mode: a named entry still stands.
    assert_eq!(equiv_mode(&one), None);
    assert!(validate(&one).is_ok());
}

#[test]
fn the_group_entry_alone_is_the_mask_when_none_is_stored() {
    // No stored mask, no named entry: the group entry's own bits
    // ARE the group class, and normalization changes nothing.
    let plain = from_mode(0o640);
    assert_eq!(
        upsert(&plain, 3, 0o2)
            .iter()
            .find(|e| e.tag == ACL_MASK)
            .map(|e| e.perm),
        Some(0o6)
    );
}
