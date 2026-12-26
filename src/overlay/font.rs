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
//! console's oQs) rides **oxyzenQ-systems oQs** — the local face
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

// The glyph tables (night-cybercryo-3, the 600-LOC split): the
// font estate's data lives in its own file — the draw fns stay
// here and read the tables through this import (the names are
// unchanged at every call site).
#[path = "font_glyphs.rs"]
mod glyphs;

use self::glyphs::{
    DIGITS, GLYPHS, HASH, LOWERCASE, MARK_APOSTROPHE, MARK_BACKSLASH, MARK_COLON, MARK_COMMA,
    MARK_DOT, MARK_EQUAL, MARK_LEFT_BRACKET, MARK_LEFT_PAREN, MARK_MINUS, MARK_PLUS,
    MARK_RIGHT_BRACKET, MARK_RIGHT_PAREN, MARK_SEMICOLON, MARK_SLASH, MARK_UNDERSCORE, OQS,
};

// The arrow vocabulary rode beside the tables (night-cybercryo-3
// split): re-exported so every ArrowKind path through the font
// module stays true. (The comment spells the re-export without the
// module-qualified form: this file is path-included by the fuzz
// harness standalone, and the fuzz include law's precheck greps the
// raw text for crate-path tokens — a comment carrying one read as
// law on bedfca5's fuzz lane and failed all three targets honestly.)
pub use self::glyphs::{ArrowKind, arrow_glyph};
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

// ── the smooth twin (night-cybercryo-22, the owner's ask) ──────────
//
// The owner read the face at small sizes as "8bit hard": the curved
// letters broke into staircases of single pixels and `9` stood too
// close to `g`. The audit's answer is craft, not a new limit: the
// scene's buffer already carries per-pixel alpha (premultiplied
// ARGB8888 — the compositor blends it), so the boxes were the 5x7
// GRID's own law, never a rendering ceiling. The smooth twin
// derives a TWO-X table from the source face by a pinned, pure
// transformation — the source 5x7 tables stand untouched (the
// audits, the fuzz gate and the key-domain agreement keep reading
// them), and every painter that fits the twin paints it.

/// The smooth twin's width, in derived pixels (the source's 5, twice).
pub const SMOOTH_W: u32 = 10;

/// The smooth twin's height, in derived pixels (the source's 7, twice).
pub const SMOOTH_H: u32 = 14;

/// The source scale the smooth twin fits: the twin's cell is
/// `SMOOTH` pixels per source pixel, so a painter whose classic cell
/// is `scale` renders the twin at `scale / 2` — box-compatible at
/// every even scale, half-stepped and centered at odd ones. Below
/// this floor the twin does not fit the cell and the painter keeps
/// the classic face.
pub const SMOOTH_MIN_SCALE: i32 = 2;

/// One source diagonal pair's notch, derived coordinates: the two
/// pixels that connect the pair's 2x2 blocks across their shared
/// corner. `up` names the upper block's bottom edge row (the odd
/// derived row), the pair's own columns carry the rest. Pure.
const fn notch(up_row: usize, low_col: usize, high_col: usize) -> [(usize, usize); 2] {
    [(up_row, low_col), (up_row + 1, high_col)]
}

/// The smooth twin of one 5x7 glyph: the source's every pixel kept
/// (each bit a 2x2 block), the diagonal staircases CONNECTED (each
/// source diagonal pair — two set pixels sharing only a corner —
/// gains the two derived pixels that bridge its notch, so a curve
/// reads as one continuous stroke instead of dotted blocks), and
/// nothing else added. The no-removal law the source face's own
/// generation rides, pointed the other way: the twin is the source
/// PLUS bridges, never minus. Pure; the tests pin every law and the
/// samples byte-exact.
#[must_use]
pub fn smooth_rows(rows: [u8; 7]) -> [u16; 14] {
    let mut out = [0u16; 14];
    // The upsample: each source bit a 2x2 block.
    for (r, row) in rows.iter().enumerate() {
        let mut wide = 0u16;
        for c in 0..5 {
            if row & (1 << (4 - c)) != 0 {
                wide |= 0b11 << (8 - 2 * c);
            }
        }
        out[2 * r] = wide;
        out[2 * r + 1] = wide;
    }
    // The bridges: every source diagonal pair's notch fills. A pair
    // shares only a corner — the two anti-diagonal pixels clear.
    let set = |r: usize, c: usize| rows[r] & (1 << (4 - c)) != 0;
    for r in 0..6 {
        for c in 0..4 {
            let (a, b, ac, bc) = (set(r, c), set(r + 1, c + 1), set(r, c + 1), set(r + 1, c));
            if a && b && !ac && !bc {
                // The down-right pair: block (r,c) sits up-left of
                // block (r+1,c+1); the notch is the upper block's
                // bottom-right pixel and the lower block's top-left.
                let [(dr1, dc1), (dr2, dc2)] = notch(2 * r + 1, 2 * c + 2, 2 * c + 1);
                out[dr1] |= 1 << (9 - dc1);
                out[dr2] |= 1 << (9 - dc2);
            }
            if ac && bc && !a && !b {
                // The down-left pair: block (r,c+1) up-right, block
                // (r+1,c) down-left; the notch is the upper block's
                // bottom-left pixel and the lower block's top-right.
                let [(dr1, dc1), (dr2, dc2)] = notch(2 * r + 1, 2 * c + 1, 2 * c + 2);
                out[dr1] |= 1 << (9 - dc1);
                out[dr2] |= 1 << (9 - dc2);
            }
        }
    }
    out
}

/// The smooth twin of the overlay's face: `None` exactly where the
/// classic face answers `None` (the twin rides the same glyph
/// domain — the key-domain agreement keeps holding). Pure.
#[must_use]
pub fn smooth_glyph(c: char) -> Option<[u16; 14]> {
    oqs_glyph(c).map(smooth_rows)
}

/// The smooth ink law (night-cybercryo-22): a set derived pixel's
/// coverage is one more than its set orthogonal neighbors, over
/// five — an interior pixel 1.0, a straight edge 0.8, a rounded
/// corner 0.6, a stroke end 0.4. The blit multiplies the paint's
/// alpha by it, so the twin's curves read as strokes, not blocks.
/// Pure; the font tests pin the values on sample glyphs.
#[must_use]
pub fn smooth_coverage(rows: &[u16; 14], r: usize, c: usize) -> f64 {
    let set = |rr: usize, cc: usize| rows[rr] & (1 << (9 - cc)) != 0;
    let mut n = 0;
    if r > 0 && set(r - 1, c) {
        n += 1;
    }
    if r < 13 && set(r + 1, c) {
        n += 1;
    }
    if c > 0 && set(r, c - 1) {
        n += 1;
    }
    if c < 9 && set(r, c + 1) {
        n += 1;
    }
    (f64::from(n) + 1.0) / 5.0
}

#[cfg(test)]
#[path = "../../test/overlay/font_tests.rs"]
mod tests;

// The smooth twin's own seat (night-cybercryo-22, the 600-LOC law):
// the derived face's laws live beside the source face's pins.
#[cfg(test)]
#[path = "../../test/overlay/font_smooth_tests.rs"]
mod smooth_tests;
