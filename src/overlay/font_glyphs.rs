// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The glyph tables (night-cybercryo-3, the 600-LOC split): the
//! font estate's DATA moved whole from font.rs — the five-bit-row
//! shapes for the marks, the digits, the upper and lower cases, the
//! oQs face, and the hash. One concern one file: font.rs draws,
//! this file stores. Pure data, no logic; the draw fns read these
//! through the `use self::glyphs::{..}` wiring.

/// The hash glyph, the same 5x7 domain (two uprights, two rails —
/// the classic shape, hand-checked row by row).
pub(super) const HASH: [u8; 8] = [
    0b01010, 0b01010, 0b11111, 0b01010, 0b11111, 0b01010, 0b01010, 0b00000,
];

/// The ten digits, the same 5x7 domain (night-masterzen-2: the
/// oxyzenQ-77ADC input strip paints hex colors and session names — the
/// digits are ink now, not a refusal).
pub(super) const DIGITS: [[u8; 8]; 10] = [
    // 0
    [
        0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110, 0b00000,
    ],
    // 1
    [
        0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110, 0b00000,
    ],
    // 2
    [
        0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b11111, 0b00000,
    ],
    // 3
    [
        0b11111, 0b00010, 0b00100, 0b00010, 0b00001, 0b10001, 0b01110, 0b00000,
    ],
    // 4
    [
        0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010, 0b00000,
    ],
    // 5
    [
        0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110, 0b00000,
    ],
    // 6
    [
        0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110, 0b00000,
    ],
    // 7
    [
        0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000, 0b00000,
    ],
    // 8
    [
        0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110, 0b00000,
    ],
    // 9 — night-cybercryo-11, the owner's pair: the tail's left curl
    // (00001, 00010, 01100) read as g's under-sweep at label scale —
    // the two glyphs were bowl-plus-left-curl, one row apart. The
    // rebuilt figure stands the tail STRAIGHT (the bowl's right rim
    // runs to the baseline): the straight descender a hook cannot
    // wear, g's wide left sweep and q's x-height bowl stay the
    // neighbours they were, and the crown row keeps 9 off q the way
    // the 1's crown keeps it off l. Still a bona fide classic 5x7
    // shape, hand-checked row by row.
    // 9
    [
        0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001, 0b00001, 0b00000,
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
pub(super) const MARK_LEFT_BRACKET: [u8; 8] = [
    0b01111, 0b01000, 0b01000, 0b01000, 0b01000, 0b01000, 0b01111, 0b00000,
];
pub(super) const MARK_RIGHT_BRACKET: [u8; 8] = [
    0b11110, 0b00010, 0b00010, 0b00010, 0b00010, 0b00010, 0b11110, 0b00000,
];
pub(super) const MARK_PLUS: [u8; 8] = [
    0b00000, 0b00100, 0b00100, 0b11111, 0b00100, 0b00100, 0b00000, 0b00000,
];
pub(super) const MARK_MINUS: [u8; 8] = [
    0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000, 0b00000,
];
pub(super) const MARK_COLON: [u8; 8] = [
    0b00000, 0b00100, 0b00100, 0b00000, 0b00100, 0b00100, 0b00000, 0b00000,
];
pub(super) const MARK_DOT: [u8; 8] = [
    0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00110, 0b00110, 0b00000,
];
/// The six symbol glyphs the 50-key domain added (the no-shift row
/// the owner's key law names), plus the banner's comma and paren
/// pair — the classic public-domain 5x7 shapes, hand-checked row by
/// row, MSB left, low 5 bits per row.
pub(super) const MARK_EQUAL: [u8; 8] = [
    0b00000, 0b00000, 0b11111, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000,
];
pub(super) const MARK_BACKSLASH: [u8; 8] = [
    0b10000, 0b10000, 0b01000, 0b00100, 0b00010, 0b00001, 0b00001, 0b00000,
];
pub(super) const MARK_SEMICOLON: [u8; 8] = [
    0b00000, 0b00110, 0b00110, 0b00000, 0b00110, 0b00110, 0b00100, 0b00000,
];
pub(super) const MARK_APOSTROPHE: [u8; 8] = [
    0b00100, 0b00100, 0b00100, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000,
];
pub(super) const MARK_COMMA: [u8; 8] = [
    0b00000, 0b00000, 0b00000, 0b00000, 0b00110, 0b00110, 0b00100, 0b00000,
];
pub(super) const MARK_SLASH: [u8; 8] = [
    0b00001, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b10000, 0b00000,
];
pub(super) const MARK_LEFT_PAREN: [u8; 8] = [
    0b00010, 0b00100, 0b01000, 0b01000, 0b01000, 0b00100, 0b00010, 0b00000,
];
pub(super) const MARK_RIGHT_PAREN: [u8; 8] = [
    0b01000, 0b00100, 0b00010, 0b00010, 0b00010, 0b00100, 0b01000, 0b00000,
];
pub(super) const MARK_UNDERSCORE: [u8; 8] = [
    0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b11111, 0b00000,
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

pub fn arrow_glyph(kind: ArrowKind) -> [u8; 8] {
    match kind {
        ArrowKind::Up => [
            0b00100, 0b01110, 0b10101, 0b00100, 0b00100, 0b00100, 0b00100, 0b00000,
        ],
        ArrowKind::Down => [
            0b00100, 0b00100, 0b00100, 0b00100, 0b10101, 0b01110, 0b00100, 0b00000,
        ],
        ArrowKind::Left => [
            0b00100, 0b01000, 0b10000, 0b11111, 0b10000, 0b01000, 0b00100, 0b00000,
        ],
        ArrowKind::Right => [
            0b00100, 0b00010, 0b00001, 0b11111, 0b00001, 0b00010, 0b00100, 0b00000,
        ],
    }
}

/// The 26 UPPERCASE glyphs, row-major, MSB left, low 5 bits per row.
pub(super) const GLYPHS: [[u8; 8]; 26] = [
    // A
    [
        0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001, 0b00000,
    ],
    // B
    [
        0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110, 0b00000,
    ],
    // C
    [
        0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110, 0b00000,
    ],
    // D
    [
        0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110, 0b00000,
    ],
    // E
    [
        0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111, 0b00000,
    ],
    // F
    [
        0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000, 0b00000,
    ],
    // G
    [
        0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110, 0b00000,
    ],
    // H
    [
        0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001, 0b00000,
    ],
    // I
    [
        0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110, 0b00000,
    ],
    // J
    [
        0b00111, 0b00010, 0b00010, 0b00010, 0b00010, 0b10010, 0b01100, 0b00000,
    ],
    // K
    [
        0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001, 0b00000,
    ],
    // L
    [
        0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111, 0b00000,
    ],
    // M
    [
        0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001, 0b00000,
    ],
    // N
    [
        0b10001, 0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b00000,
    ],
    // O
    [
        0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110, 0b00000,
    ],
    // P
    [
        0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000, 0b00000,
    ],
    // Q — night-cybergym-6, oQs DEEP: the tail BREAKS the ring
    // (the audit's vision model read the old 1-px hugging diagonal
    // as 0 at label scale). A 2-px stroke crosses a 2-px notch at
    // the bottom-right corner — the rim pixels the break removes
    // and the tail that rides through them, a structure the closed
    // 0 cannot wear.
    // Q
    [
        0b01110, 0b10001, 0b10001, 0b10001, 0b10011, 0b10110, 0b01101, 0b00000,
    ],
    // R
    [
        0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001, 0b00000,
    ],
    // S
    [
        0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110, 0b00000,
    ],
    // T
    [
        0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00000,
    ],
    // U
    [
        0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110, 0b00000,
    ],
    // V
    [
        0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100, 0b00000,
    ],
    // W
    [
        0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001, 0b00000,
    ],
    // X
    [
        0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001, 0b00000,
    ],
    // Y
    [
        0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100, 0b00000,
    ],
    // Z
    [
        0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111, 0b00000,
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
pub(super) const LOWERCASE: [[u8; 8]; 26] = [
    // a
    [
        0b00000, 0b00000, 0b01110, 0b00001, 0b01111, 0b10001, 0b01111, 0b00000,
    ],
    // b
    [
        0b10000, 0b10000, 0b11100, 0b10010, 0b10010, 0b10010, 0b11100, 0b00000,
    ],
    // c
    [
        0b00000, 0b00000, 0b01110, 0b10001, 0b10000, 0b10001, 0b01110, 0b00000,
    ],
    // d
    [
        0b00001, 0b00001, 0b01111, 0b10001, 0b10001, 0b10001, 0b01111, 0b00000,
    ],
    // e
    [
        0b00000, 0b00000, 0b01110, 0b10001, 0b11111, 0b10000, 0b01110, 0b00000,
    ],
    // f
    [
        0b00110, 0b01001, 0b01000, 0b11100, 0b01000, 0b01000, 0b01000, 0b00000,
    ],
    // g — night-cybergym-6, oQs DEEP: the descender tail the
    // audit's vision model read as 9's closed bottom retired; the
    // hook now sweeps the wide left under-swing the y's own bottom
    // wears (the descender family's language). Since
    // night-cybercryo-1 the painted face wears this very glyph (the
    // first face kept the old 9-like tail).
    // g
    [
        0b00000, 0b00000, 0b01110, 0b10001, 0b10001, 0b01111, 0b00011, 0b11110,
    ],
    // h
    [
        0b10000, 0b10000, 0b11100, 0b10010, 0b10010, 0b10010, 0b10010, 0b00000,
    ],
    // i
    [
        0b00100, 0b00000, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00000,
    ],
    // j
    [
        0b00000, 0b00010, 0b00000, 0b00010, 0b00010, 0b00010, 0b10010, 0b01100,
    ],
    // k
    [
        0b10000, 0b10000, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b00000,
    ],
    // l
    [
        0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00000,
    ],
    // m
    [
        0b00000, 0b00000, 0b11110, 0b10101, 0b10101, 0b10101, 0b10101, 0b00000,
    ],
    // n
    [
        0b00000, 0b00000, 0b11100, 0b10010, 0b10010, 0b10010, 0b10010, 0b00000,
    ],
    // o
    [
        0b00000, 0b00000, 0b01110, 0b10001, 0b10001, 0b10001, 0b01110, 0b00000,
    ],
    // p
    [
        0b00000, 0b10000, 0b10000, 0b11100, 0b10010, 0b10010, 0b11100, 0b10000,
    ],
    // q
    [
        0b00000, 0b00000, 0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001,
    ],
    // r
    [
        0b00000, 0b00000, 0b10110, 0b11001, 0b10000, 0b10000, 0b10000, 0b00000,
    ],
    // s
    [
        0b00000, 0b00000, 0b01111, 0b10000, 0b01110, 0b00001, 0b11110, 0b00000,
    ],
    // t
    [
        0b01000, 0b01000, 0b11100, 0b01000, 0b01000, 0b01001, 0b00110, 0b00000,
    ],
    // u
    [
        0b00000, 0b00000, 0b10010, 0b10010, 0b10010, 0b10011, 0b01101, 0b00000,
    ],
    // v
    [
        0b00000, 0b00000, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100, 0b00000,
    ],
    // w
    [
        0b00000, 0b00000, 0b10001, 0b10101, 0b10101, 0b10101, 0b01010, 0b00000,
    ],
    // x
    [
        0b00000, 0b00000, 0b10010, 0b10010, 0b01100, 0b10010, 0b10010, 0b00000,
    ],
    // y
    [
        0b00000, 0b10001, 0b10001, 0b10001, 0b10001, 0b01111, 0b00001, 0b11110,
    ],
    // z
    [
        0b00000, 0b00000, 0b11111, 0b00010, 0b00100, 0b01000, 0b11111, 0b00000,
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
pub(super) const OQS: [[u8; 8]; 26] = [
    // a
    [
        0b00000, 0b00000, 0b01110, 0b00001, 0b01111, 0b10001, 0b01111, 0b00000,
    ],
    // b
    [
        0b10000, 0b10000, 0b11100, 0b10010, 0b10010, 0b10010, 0b11100, 0b00000,
    ],
    // c
    [
        0b00000, 0b00000, 0b01110, 0b10001, 0b10000, 0b10000, 0b01110, 0b00000,
    ],
    // d
    [
        0b00001, 0b00001, 0b01111, 0b10001, 0b10001, 0b10001, 0b01111, 0b00000,
    ],
    // e
    [
        0b00000, 0b00000, 0b01110, 0b10001, 0b11111, 0b10000, 0b01110, 0b00000,
    ],
    // f
    [
        0b00110, 0b01001, 0b01000, 0b11100, 0b01000, 0b01000, 0b01000, 0b00000,
    ],
    // g
    [
        0b00000, 0b00000, 0b01110, 0b10001, 0b10001, 0b01111, 0b00011, 0b11110,
    ],
    // h
    [
        0b10000, 0b10000, 0b11100, 0b10010, 0b10010, 0b10010, 0b10010, 0b00000,
    ],
    // i
    [
        0b00100, 0b00000, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00000,
    ],
    // j
    [
        0b00000, 0b00010, 0b00000, 0b00010, 0b00010, 0b00010, 0b10010, 0b01100,
    ],
    // k
    [
        0b10000, 0b10000, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b00000,
    ],
    // l
    [
        0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00000,
    ],
    // m
    [
        0b00000, 0b00000, 0b01110, 0b10101, 0b10101, 0b10101, 0b10101, 0b00000,
    ],
    // n
    [
        0b00000, 0b00000, 0b01100, 0b10010, 0b10010, 0b10010, 0b10010, 0b00000,
    ],
    // o
    [
        0b00000, 0b00000, 0b01110, 0b10001, 0b10001, 0b10001, 0b01110, 0b00000,
    ],
    // p
    [
        0b00000, 0b10000, 0b10000, 0b11100, 0b10010, 0b10010, 0b11100, 0b10000,
    ],
    // q
    [
        0b00000, 0b00000, 0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001,
    ],
    // r
    [
        0b00000, 0b00000, 0b10110, 0b11001, 0b10000, 0b10000, 0b10000, 0b00000,
    ],
    // s
    [
        0b00000, 0b00000, 0b01111, 0b10000, 0b01110, 0b00001, 0b11110, 0b00000,
    ],
    // t
    [
        0b01000, 0b01000, 0b11100, 0b01000, 0b01000, 0b01001, 0b00110, 0b00000,
    ],
    // u
    [
        0b00000, 0b00000, 0b10010, 0b10010, 0b10010, 0b10011, 0b01101, 0b00000,
    ],
    // v
    [
        0b00000, 0b00000, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100, 0b00000,
    ],
    // w
    [
        0b00000, 0b00000, 0b10001, 0b10101, 0b10101, 0b10101, 0b01010, 0b00000,
    ],
    // x
    [
        0b00000, 0b00000, 0b10010, 0b10010, 0b01100, 0b10010, 0b10010, 0b00000,
    ],
    // y
    [
        0b00000, 0b10001, 0b10001, 0b10001, 0b10001, 0b01111, 0b00001, 0b11110,
    ],
    // z
    [
        0b00000, 0b00000, 0b01110, 0b00010, 0b00100, 0b01000, 0b01110, 0b00000,
    ],
];
