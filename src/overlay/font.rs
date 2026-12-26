// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The embedded 5x7 letter glyphs — the whole font dependency this
//! tree carries (26 letters, 7 bytes each: one byte per row, the low
//! 5 bits the row's pixels, MSB left).
//!
//! The glyphs are the classic public-domain 5x7 letter shapes,
//! hand-checked row by row; the test tree pins that every letter is
//! present, non-empty, uses only the 5-bit row domain, and that the
//! LOWERCASE table is what the lowercase letters answer — the
//! bubbles print lowercase (the masterclass UX law: the config's
//! keys are lowercase, the glyph is lowercase, nothing shouts).
//!
//! night-cybergym-8, the oQs face: the overlay's whole text
//! estate (the bubbles, the set-master window, the entry strips, the
//! console's [Q]) rides **oxyzenQ-systems oQs** — the local face
//! that exists nowhere on the internet, cut for zenictra alone
//! (born at night-cybergym-8 under the working name oQs, named oQs
//! at night-cybercryo-1 by the owner's rebrand), with the chamfered
//! terminals of a crystal-cut face. The brand line's first face
//! (lowercase only) grew into the full face: the same cut vocabulary
//! extended to the figures (the digits and the marks) the overlay
//! paints.
//!
//! # The legibility law (night-cybercryo-1)
//!
//! The owner read the first face as hard to read at small sizes —
//! "8bit hard", the curved letters, and `9` against `g` as one
//! glyph. The audit of the table agreed: the cut had removed
//! ascender crowns (b d f h k l topped out one row low), baseline
//! feet (h n r u x stood a row short), and in e f u p q whole
//! stroke pixels, so letters floated, broke, and collided (b against
//! h differed by two pixels, c against o by one). The rebuilt face
//! keeps the classic LINE of every letter — the crown, the baseline,
//! every stem — and lands a chamfer only where no stroke loses a
//! pixel of its own: the shoulders of m and n, the ends of z's bars,
//! the mouth of c. The generation law holds whole: every oQs glyph
//! is the classic glyph MINUS cut pixels, never plus, and the tests
//! pin the line (ascenders ink row 0, every letter inks the baseline
//! row, no lone pixel) on top of the subset law.

/// The glyph width of the embedded font, in pixels.
pub const GLYPH_W: u32 = 5;

/// The glyph height of the embedded font, in pixels.
pub const GLYPH_H: u32 = 7;

/// The letter `c` as 7 row bytes (the low 5 bits of each byte are
/// the row, MSB left). LOWERCASE letters answer the lowercase glyph
/// table (night-masterclass-1: the owner's UX law — a bubble bound
/// to `b` shows `b`, not `B`); uppercase letters still answer the
/// classic shapes so the table stays reachable, but nothing in the
/// product renders uppercase anymore. Everything else answers
/// `None`.
pub fn glyph(c: char) -> Option<[u8; 7]> {
    let index = match c {
        'a'..='z' => return Some(LOWERCASE[c as usize - 'a' as usize]),
        'A'..='Z' => c as usize - 'A' as usize,
        '0'..='9' => return Some(DIGITS[c as usize - '0' as usize]),
        // The hash (night-masterzen-2's deferred lanes, gone live):
        // the one symbol the hex entry strip paints — the color
        // format's own prefix (#rrggbb is the contract, the store
        // refuses a bare hex string, so the strip types the hash
        // the same way the owner writes it).
        '#' => return Some(HASH),
        // The compact sheet's marks (night-compact-1): the
        // brackets carry the [x] active mark and the [+]/[-]
        // steppers, the colon separates a row's label from its
        // live value, the dot writes the fade decimal.
        '[' => return Some(MARK_LEFT_BRACKET),
        ']' => return Some(MARK_RIGHT_BRACKET),
        '+' => return Some(MARK_PLUS),
        '-' => return Some(MARK_MINUS),
        ':' => return Some(MARK_COLON),
        '.' => return Some(MARK_DOT),
        // night-cybergym-3, the 50-key domain: the ten no-shift
        // symbols -=[]\;',./ a bubble may bind — the six the table
        // did not carry yet (= \ ; ' , /) are ink now, the same 5x7
        // domain, so a symbol-keyed bubble prints its own glyph
        // (the owner's PUBG lane: "=" reloads, "-" mutes the mic,
        // and the bubble shows the key the finger knows).
        '=' => return Some(MARK_EQUAL),
        '\\' => return Some(MARK_BACKSLASH),
        ';' => return Some(MARK_SEMICOLON),
        '\'' => return Some(MARK_APOSTROPHE),
        ',' => return Some(MARK_COMMA),
        '/' => return Some(MARK_SLASH),
        // The banner's own punctuation (night-cybergym-3, the
        // owner's header): "zenictra, A realtime setup." and
        // "Copyright (c) 2026 rezky_nightky (oxyzenQ)" carry the
        // comma and the paren pair — the glyphs the window's header
        // rows paint with, the same ink every word rides.
        '(' => return Some(MARK_LEFT_PAREN),
        ')' => return Some(MARK_RIGHT_PAREN),
        // The owner's own name carries an underscore
        // (rezky_nightky) — the banner's word must not lose it.
        '_' => return Some(MARK_UNDERSCORE),
        _ => return None,
    };
    Some(GLYPHS[index])
}

/// The hash glyph, the same 5x7 domain (two uprights, two rails —
/// the classic shape, hand-checked row by row).
const HASH: [u8; 7] = [
    0b01010, 0b01010, 0b11111, 0b01010, 0b11111, 0b01010, 0b01010,
];

/// The ten digits, the same 5x7 domain (night-masterzen-2: the
/// oxyzenQ-77ADC input strip paints hex colors and session names — the
/// digits are ink now, not a refusal).
const DIGITS: [[u8; 7]; 10] = [
    // 0
    [
        0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110,
    ],
    // 1
    [
        0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
    ],
    // 2
    [
        0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b11111,
    ],
    // 3
    [
        0b11111, 0b00010, 0b00100, 0b00010, 0b00001, 0b10001, 0b01110,
    ],
    // 4
    [
        0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010,
    ],
    // 5
    [
        0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110,
    ],
    // 6
    [
        0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110,
    ],
    // 7
    [
        0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000,
    ],
    // 8
    [
        0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110,
    ],
    // 9
    [
        0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100,
    ],
];

/// The compact sheet's own marks (night-compact-1): the six
/// symbols the settings tree paints — the bracket pair, the two
/// steppers, the label separator, and the decimal point. The
/// sheet's first shape wrote "size-" and "size+" as pill words
/// and the marks rendered as NOTHING (the glyph table had no
/// answer for them), so both pills painted the identical word
/// "size" — the owner read it as a duplicated button. The marks
/// are ink now, the same 5x7 domain, MSB left.
const MARK_LEFT_BRACKET: [u8; 7] = [
    0b01111, 0b01000, 0b01000, 0b01000, 0b01000, 0b01000, 0b01111,
];
const MARK_RIGHT_BRACKET: [u8; 7] = [
    0b11110, 0b00010, 0b00010, 0b00010, 0b00010, 0b00010, 0b11110,
];
const MARK_PLUS: [u8; 7] = [
    0b00000, 0b00100, 0b00100, 0b11111, 0b00100, 0b00100, 0b00000,
];
const MARK_MINUS: [u8; 7] = [
    0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000,
];
const MARK_COLON: [u8; 7] = [
    0b00000, 0b00100, 0b00100, 0b00000, 0b00100, 0b00100, 0b00000,
];
const MARK_DOT: [u8; 7] = [
    0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00110, 0b00110,
];
/// The six symbol glyphs the 50-key domain added (the no-shift row
/// the owner's key law names), plus the banner's comma and paren
/// pair — the classic public-domain 5x7 shapes, hand-checked row by
/// row, MSB left, low 5 bits per row.
const MARK_EQUAL: [u8; 7] = [
    0b00000, 0b00000, 0b11111, 0b00000, 0b11111, 0b00000, 0b00000,
];
const MARK_BACKSLASH: [u8; 7] = [
    0b10000, 0b10000, 0b01000, 0b00100, 0b00010, 0b00001, 0b00001,
];
const MARK_SEMICOLON: [u8; 7] = [
    0b00000, 0b00110, 0b00110, 0b00000, 0b00110, 0b00110, 0b00100,
];
const MARK_APOSTROPHE: [u8; 7] = [
    0b00100, 0b00100, 0b00100, 0b00000, 0b00000, 0b00000, 0b00000,
];
const MARK_COMMA: [u8; 7] = [
    0b00000, 0b00000, 0b00000, 0b00000, 0b00110, 0b00110, 0b00100,
];
const MARK_SLASH: [u8; 7] = [
    0b00001, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b10000,
];
const MARK_LEFT_PAREN: [u8; 7] = [
    0b00010, 0b00100, 0b01000, 0b01000, 0b01000, 0b00100, 0b00010,
];
const MARK_RIGHT_PAREN: [u8; 7] = [
    0b01000, 0b00100, 0b00010, 0b00010, 0b00010, 0b00100, 0b01000,
];
const MARK_UNDERSCORE: [u8; 7] = [
    0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b11111,
];

/// The arrow bubbles' own ink (night-masterzen-1): the four
/// directions, the same 5x7 domain the letter glyphs live in
/// (MSB left, low 5 bits per row). A separate table — the letter
/// laws (the Kani glyph proofs, the case tables) stay untouched.
/// The kind is font-local on purpose: the fuzz include law keeps
/// this file crate-import-free (the fuzz harnesses compile it
/// standalone), so the config-to-kind bridge lives in the scene.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArrowKind {
    Up,
    Down,
    Left,
    Right,
}

pub fn arrow_glyph(kind: ArrowKind) -> [u8; 7] {
    match kind {
        ArrowKind::Up => [
            0b00100, 0b01110, 0b10101, 0b00100, 0b00100, 0b00100, 0b00100,
        ],
        ArrowKind::Down => [
            0b00100, 0b00100, 0b00100, 0b00100, 0b10101, 0b01110, 0b00100,
        ],
        ArrowKind::Left => [
            0b00100, 0b01000, 0b10000, 0b11111, 0b10000, 0b01000, 0b00100,
        ],
        ArrowKind::Right => [
            0b00100, 0b00010, 0b00001, 0b11111, 0b00001, 0b00010, 0b00100,
        ],
    }
}

/// The 26 UPPERCASE glyphs, row-major, MSB left, low 5 bits per row.
const GLYPHS: [[u8; 7]; 26] = [
    // A
    [
        0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
    ],
    // B
    [
        0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110,
    ],
    // C
    [
        0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110,
    ],
    // D
    [
        0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110,
    ],
    // E
    [
        0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111,
    ],
    // F
    [
        0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000,
    ],
    // G
    [
        0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110,
    ],
    // H
    [
        0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
    ],
    // I
    [
        0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
    ],
    // J
    [
        0b00111, 0b00010, 0b00010, 0b00010, 0b00010, 0b10010, 0b01100,
    ],
    // K
    [
        0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001,
    ],
    // L
    [
        0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111,
    ],
    // M
    [
        0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001,
    ],
    // N
    [
        0b10001, 0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001,
    ],
    // O
    [
        0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
    ],
    // P
    [
        0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000,
    ],
    // Q — night-cybergym-6, oQs DEEP: the tail BREAKS the ring
    // (the audit's vision model read the old 1-px hugging diagonal
    // as 0 at label scale). A 2-px stroke crosses a 2-px notch at
    // the bottom-right corner — the rim pixels the break removes
    // and the tail that rides through them, a structure the closed
    // 0 cannot wear.
    // Q
    [
        0b01110, 0b10001, 0b10001, 0b10001, 0b10011, 0b10110, 0b01101,
    ],
    // R
    [
        0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001,
    ],
    // S
    [
        0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110,
    ],
    // T
    [
        0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100,
    ],
    // U
    [
        0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
    ],
    // V
    [
        0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100,
    ],
    // W
    [
        0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001,
    ],
    // X
    [
        0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001,
    ],
    // Y
    [
        0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100,
    ],
    // Z
    [
        0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111,
    ],
];

/// The 26 LOWERCASE glyphs, row-major, MSB left, low 5 bits per row
/// (night-masterclass-1). The classic public-domain 5x7 lowercase
/// shapes, hand-checked row by row: descenders (g, j, p, q, y) ride
/// the full 7 rows, ascenders (b, d, f, h, k, l) top out at row 0,
/// and the x-height letters leave rows 0-1 blank so the visual
/// baseline reads. The test tree pins presence, non-emptiness, the
/// 5-bit domain, pairwise distinctness, and that lowercase answers
/// THIS table (not the uppercase one).
const LOWERCASE: [[u8; 7]; 26] = [
    // a
    [
        0b00000, 0b00000, 0b01110, 0b00001, 0b01111, 0b10001, 0b01111,
    ],
    // b
    [
        0b10000, 0b10000, 0b11100, 0b10010, 0b10010, 0b10010, 0b11100,
    ],
    // c
    [
        0b00000, 0b00000, 0b01110, 0b10001, 0b10000, 0b10001, 0b01110,
    ],
    // d
    [
        0b00001, 0b00001, 0b01111, 0b10001, 0b10001, 0b10001, 0b01111,
    ],
    // e
    [
        0b00000, 0b00000, 0b01110, 0b10001, 0b11111, 0b10000, 0b01110,
    ],
    // f
    [
        0b00110, 0b01001, 0b01000, 0b11100, 0b01000, 0b01000, 0b01000,
    ],
    // g — night-cybergym-6, oQs DEEP: the descender tail the
    // audit's vision model read as 9's closed bottom retired; the
    // hook now sweeps the wide left under-swing the y's own bottom
    // wears (the descender family's language). Since
    // night-cybercryo-1 the painted face wears this very glyph (the
    // first face kept the old 9-like tail).
    // g
    [
        0b00000, 0b01111, 0b10001, 0b10001, 0b01111, 0b00001, 0b11110,
    ],
    // h
    [
        0b10000, 0b10000, 0b11100, 0b10010, 0b10010, 0b10010, 0b10010,
    ],
    // i
    [
        0b00100, 0b00000, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100,
    ],
    // j
    [
        0b00010, 0b00000, 0b00010, 0b00010, 0b00010, 0b10010, 0b01100,
    ],
    // k
    [
        0b10000, 0b10000, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010,
    ],
    // l
    [
        0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100,
    ],
    // m
    [
        0b00000, 0b00000, 0b11110, 0b10101, 0b10101, 0b10101, 0b10101,
    ],
    // n
    [
        0b00000, 0b00000, 0b11100, 0b10010, 0b10010, 0b10010, 0b10010,
    ],
    // o
    [
        0b00000, 0b00000, 0b01110, 0b10001, 0b10001, 0b10001, 0b01110,
    ],
    // p
    [
        0b00000, 0b11100, 0b10010, 0b10010, 0b11100, 0b10000, 0b10000,
    ],
    // q
    [
        0b00000, 0b01111, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001,
    ],
    // r
    [
        0b00000, 0b00000, 0b10110, 0b11001, 0b10000, 0b10000, 0b10000,
    ],
    // s
    [
        0b00000, 0b00000, 0b01111, 0b10000, 0b01110, 0b00001, 0b11110,
    ],
    // t
    [
        0b01000, 0b01000, 0b11100, 0b01000, 0b01000, 0b01001, 0b00110,
    ],
    // u
    [
        0b00000, 0b00000, 0b10010, 0b10010, 0b10010, 0b10011, 0b01101,
    ],
    // v
    [
        0b00000, 0b00000, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100,
    ],
    // w
    [
        0b00000, 0b00000, 0b10001, 0b10101, 0b10101, 0b10101, 0b01010,
    ],
    // x
    [
        0b00000, 0b00000, 0b10010, 0b10010, 0b01100, 0b10010, 0b10010,
    ],
    // y
    [
        0b00000, 0b10010, 0b10010, 0b10010, 0b01110, 0b00010, 0b11100,
    ],
    // z
    [
        0b00000, 0b00000, 0b11111, 0b00010, 0b00100, 0b01000, 0b11111,
    ],
];

/// The 26 oQs letter glyphs — **oxyzenQ-systems oQs**, the
/// owner's local face, the whole overlay's text estate. The rebuilt
/// table (night-cybercryo-1, the legibility law the module doc
/// carries): every letter keeps the classic line — the ascender's
/// crown at row 0, the baseline foot at row 6, every stem whole —
/// and only four letters wear a chamfer: c's mouth opens a pixel
/// wider (it read as o at label scale, one pixel apart), m and n
/// carry the chamfered shoulder, z keeps the first face's chamfered
/// bars (the banner's brand line pins that cut). The rest ride the
/// classic glyphs as they are: a cut that costs a stem, a crown or a
/// foot is a cut that breaks the letter.
///
/// The generation law (pinned by the font tests): every glyph is
/// the classic glyph minus cut pixels, never plus — the face is a
/// SUBSET of the classic ink, so the two tables can never drift
/// apart in shape, only in their corners.
const OQS: [[u8; 7]; 26] = [
    // a
    [
        0b00000, 0b00000, 0b01110, 0b00001, 0b01111, 0b10001, 0b01111,
    ],
    // b
    [
        0b10000, 0b10000, 0b11100, 0b10010, 0b10010, 0b10010, 0b11100,
    ],
    // c
    [
        0b00000, 0b00000, 0b01110, 0b10001, 0b10000, 0b10000, 0b01110,
    ],
    // d
    [
        0b00001, 0b00001, 0b01111, 0b10001, 0b10001, 0b10001, 0b01111,
    ],
    // e
    [
        0b00000, 0b00000, 0b01110, 0b10001, 0b11111, 0b10000, 0b01110,
    ],
    // f
    [
        0b00110, 0b01001, 0b01000, 0b11100, 0b01000, 0b01000, 0b01000,
    ],
    // g
    [
        0b00000, 0b01111, 0b10001, 0b10001, 0b01111, 0b00001, 0b11110,
    ],
    // h
    [
        0b10000, 0b10000, 0b11100, 0b10010, 0b10010, 0b10010, 0b10010,
    ],
    // i
    [
        0b00100, 0b00000, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100,
    ],
    // j
    [
        0b00010, 0b00000, 0b00010, 0b00010, 0b00010, 0b10010, 0b01100,
    ],
    // k
    [
        0b10000, 0b10000, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010,
    ],
    // l
    [
        0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100,
    ],
    // m
    [
        0b00000, 0b00000, 0b01110, 0b10101, 0b10101, 0b10101, 0b10101,
    ],
    // n
    [
        0b00000, 0b00000, 0b01100, 0b10010, 0b10010, 0b10010, 0b10010,
    ],
    // o
    [
        0b00000, 0b00000, 0b01110, 0b10001, 0b10001, 0b10001, 0b01110,
    ],
    // p
    [
        0b00000, 0b11100, 0b10010, 0b10010, 0b11100, 0b10000, 0b10000,
    ],
    // q
    [
        0b00000, 0b01111, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001,
    ],
    // r
    [
        0b00000, 0b00000, 0b10110, 0b11001, 0b10000, 0b10000, 0b10000,
    ],
    // s
    [
        0b00000, 0b00000, 0b01111, 0b10000, 0b01110, 0b00001, 0b11110,
    ],
    // t
    [
        0b01000, 0b01000, 0b11100, 0b01000, 0b01000, 0b01001, 0b00110,
    ],
    // u
    [
        0b00000, 0b00000, 0b10010, 0b10010, 0b10010, 0b10011, 0b01101,
    ],
    // v
    [
        0b00000, 0b00000, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100,
    ],
    // w
    [
        0b00000, 0b00000, 0b10001, 0b10101, 0b10101, 0b10101, 0b01010,
    ],
    // x
    [
        0b00000, 0b00000, 0b10010, 0b10010, 0b01100, 0b10010, 0b10010,
    ],
    // y
    [
        0b00000, 0b10010, 0b10010, 0b10010, 0b01110, 0b00010, 0b11100,
    ],
    // z
    [
        0b00000, 0b00000, 0b01110, 0b00010, 0b00100, 0b01000, 0b01110,
    ],
];

/// The oQs face's FIGURES — the chamfered digits and marks (night-
/// cybergym-8, the oxyzenQ-systems face): the crystal cut extended
/// from the letters to the figures the overlay paints. Pure,
/// table-local, the same 5x7 law; every cut glyph stays a subset
/// of the classic ink (pinned by the font tests).
///
/// The figures' cut law — the same vocabulary the letters wear,
/// applied where it reads on figures: every FIVE-WIDE BAR
/// chamfered at both ends (the digits' crossbars and top bars, the
/// hash's rails, the minus, the equals' pair, the underscore —
/// exactly what the oQs z's own bars carry). The round figures —
/// 0, 6, 8, 9, the parens, the diagonals — keep their classic
/// shapes (crystal cuts land where crystal cuts read), and since
/// night-cybercryo-1 so does the 1's base: a foot the digit needs
/// to stand apart from l and i.
fn oqs_figure(c: char) -> Option<[u8; 7]> {
    Some(match c {
        // 1 — the base rides whole (night-cybercryo-1: the first
        // face's tapered base took the foot off the one and it read
        // as l and i at label scale, three pixels apart); the cut
        // lands on the flag instead, its free end chamfered.
        '1' => [
            0b00100, 0b01000, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
        // 2 — the five-wide baseline bar chamfered at both ends.
        '2' => [
            0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b01110,
        ],
        // 3 — the five-wide top bar chamfered at both ends.
        '3' => [
            0b01110, 0b00010, 0b00100, 0b00010, 0b00001, 0b10001, 0b01110,
        ],
        // 4 — the crossbar chamfered at both ends (the bar between
        // the stem and the wall, tapered like the z's bars).
        '4' => [
            0b00010, 0b00110, 0b01010, 0b10010, 0b01110, 0b00010, 0b00010,
        ],
        // 5 — the five-wide top bar chamfered at both ends.
        '5' => [
            0b01110, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110,
        ],
        // 7 — the five-wide top bar chamfered at both ends.
        '7' => [
            0b01110, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000,
        ],
        // # — both rails chamfered at both ends (the rails now span
        // exactly the two uprights, the grid reading tighter).
        '#' => [
            0b01010, 0b01010, 0b01110, 0b01010, 0b01110, 0b01010, 0b01010,
        ],
        // + — the five-wide bar chamfered at both ends.
        '+' => [
            0b00000, 0b00100, 0b00100, 0b01110, 0b00100, 0b00100, 0b00000,
        ],
        // - — the same single bar, chamfered.
        '-' => [
            0b00000, 0b00000, 0b00000, 0b01110, 0b00000, 0b00000, 0b00000,
        ],
        // = — both bars chamfered (the two tapers).
        '=' => [
            0b00000, 0b00000, 0b01110, 0b00000, 0b01110, 0b00000, 0b00000,
        ],
        // _ — the baseline bar chamfered at both ends.
        '_' => [
            0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b01110,
        ],
        _ => return None,
    })
}

/// The oQs face's glyph, the whole overlay's table (night-
/// cybergym-8): the OQS cut for the lowercase letters, the cut
/// figures for the chamfered digits and marks, the classic glyphs
/// for everything else — the digits, the marks, the punctuation,
/// the uppercase — the shapes a brand face reshapes are the
/// LETTERS and the FIGURES a cut reads on; nothing else moves.
/// Pure, table-local, the same 5x7 law.
pub fn oqs_glyph(c: char) -> Option<[u8; 7]> {
    match c {
        'a'..='z' => Some(OQS[c as usize - 'a' as usize]),
        _ => oqs_figure(c).or_else(|| glyph(c)),
    }
}

#[cfg(test)]
#[path = "../../test/overlay/font_tests.rs"]
mod tests;
