// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

// mark_tests.rs — the owner-mark codec's pins (night-critical-
// estate-2), wired via #[path] from src/info/mark.rs: the layout,
// the round trip, and every refusal arm of the decoder, plus the
// trailing digest's behavior under mutation.

use super::*;

fn fixture() -> MarkFields {
    let mut fields = MarkFields::canonical(
        "local-linux-amd64-gnu".into(),
        "0123456".into(),
        "x86_64-unknown-linux-gnu".into(),
    );
    fields.commit = "89abcde-dirty".into();
    fields
}

/// The layout the module doc states: magic bytes, version, flags,
/// reserved zeros, body length, algorithm — then the fields block
/// and the 32-byte trailing digest.
#[test]
fn record_layout_matches_the_documented_shape() {
    let bytes = encode(&fixture());
    assert_eq!(&bytes[0..4], b"oQsM");
    assert_eq!(bytes[4], VERSION);
    assert_eq!(bytes[5], 0);
    assert_eq!(&bytes[6..8], &[0, 0]);
    let body_len = u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize;
    assert_eq!(
        u32::from_le_bytes(bytes[12..16].try_into().unwrap()),
        DIGEST_SHA256
    );
    assert_eq!(bytes.len(), HEADER_LEN + body_len + DIGEST_LEN);
    // The first field is the project name, length-prefixed.
    let first_len = u16::from_le_bytes(bytes[16..18].try_into().unwrap()) as usize;
    assert_eq!(&bytes[18..18 + first_len], identity::PROJECT.as_bytes());
}

/// Round trip: what the writer encodes, the reader decodes, field
/// for field, in the fixed order.
#[test]
fn encode_then_decode_round_trips_every_field() {
    let fields = fixture();
    let bytes = encode(&fields);
    let decoded = decode(&bytes).expect("a well-formed record decodes");
    assert_eq!(decoded.fields, fields);
    assert_eq!(decoded.fields.commit, "89abcde-dirty");
    assert!(digest_matches(&bytes));
}

/// Empty and non-ASCII values are length-prefixed bytes like any
/// other: both round trip.
#[test]
fn empty_and_utf8_values_round_trip() {
    let mut fields = fixture();
    fields.build = String::new();
    fields.copyright = "Copyright (c) 2025-2027 — rezky_nightky (oxyzenQ)".into();
    let bytes = encode(&fields);
    assert_eq!(decode(&bytes).unwrap().fields, fields);
}

/// A same-length in-place edit of a field byte: the structure still
/// decodes (lengths are untouched) but the trailing digest
/// disagrees — the `sig` surface reports DIGEST MISMATCH.
#[test]
fn an_in_place_field_edit_breaks_the_digest_only() {
    let bytes = encode(&fixture());
    let at = bytes.len() - DIGEST_LEN - 1;
    let mut edited = bytes.clone();
    edited[at] ^= 0x01;
    assert!(
        decode(&edited).is_some(),
        "lengths untouched, structure intact"
    );
    assert!(!digest_matches(&edited));
}

/// A rebuilt record (re-encoded after an edit) carries a matching
/// digest: the mark resists a casual edit, never a capable rebuild
/// — the honest limit the module doc states.
#[test]
fn a_rebuilt_record_carries_a_matching_digest() {
    let mut fields = fixture();
    fields.author = "someone else".into();
    let bytes = encode(&fields);
    assert!(digest_matches(&bytes));
    assert_eq!(decode(&bytes).unwrap().fields.author, "someone else");
}

/// Every structural refusal arm decodes to None.
#[test]
fn malformed_records_decode_to_none() {
    let bytes = encode(&fixture());
    let mut m;

    m = bytes.clone();
    m[0] = b'X';
    assert!(decode(&m).is_none(), "wrong magic");

    m = bytes.clone();
    m[4] = 2;
    assert!(decode(&m).is_none(), "unknown version");

    m = bytes.clone();
    m[5] = 1;
    assert!(decode(&m).is_none(), "unknown flags");

    m = bytes.clone();
    m[15] = 2;
    assert!(decode(&m).is_none(), "unknown digest algorithm");

    m = bytes.clone();
    m[8] = m[8].wrapping_add(1);
    assert!(
        decode(&m).is_none(),
        "body length disagrees with the record size"
    );

    m = bytes.clone();
    m[16] = 0xff;
    m[17] = 0xff;
    assert!(decode(&m).is_none(), "a field length runs past the body");

    assert!(
        decode(&bytes[..HEADER_LEN + DIGEST_LEN - 1]).is_none(),
        "shorter than header plus digest"
    );
    m = bytes.clone();
    m.push(0);
    assert!(decode(&m).is_none(), "a trailing byte past the digest");
}

/// The digest check fails closed on malformed input too.
#[test]
fn digest_check_fails_closed_on_short_input() {
    assert!(!digest_matches(&[]));
    assert!(!digest_matches(&[0u8; DIGEST_LEN]));
}

/// Hex is lowercase and two characters per byte.
#[test]
fn hex_is_lowercase_pairs() {
    assert_eq!(hex(&[0x00, 0x0a, 0xff]), "000aff");
}
