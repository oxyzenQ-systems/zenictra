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

/// The glyph TABLE's row count (night-cafe-2, the owner's "9 vs g"):
/// the classic seven rows plus ONE descender row under the baseline,
/// the row a 5x7 cell never had and the reason a g could only be a 9
/// shifted down one row. g, j, p, q and y wear it; every other glyph
/// leaves it blank, so the LINE keeps `GLYPH_H` rows (the boxes, the
/// scales and every line's seat are the classic cell's) and a
/// descender hangs below the line into the box's own padding.
pub const GLYPH_ROWS: u32 = 8;

/// The letter `c` as 7 row bytes (the low 5 bits of each byte are
/// the row, MSB left). LOWERCASE letters answer the lowercase glyph
/// table (night-masterclass-1: the owner's UX law — a bubble bound
/// to `b` shows `b`, not `B`); uppercase letters still answer the
/// classic shapes so the table stays reachable, but nothing in the
/// product renders uppercase anymore. Everything else answers
/// `None`.
pub fn glyph(c: char) -> Option<[u8; 8]> {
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
        // owner's header; night-cafe-3 renamed the window's title
        // to "zenictra set-master control"): the paren pair and the
        // underscore are the glyphs the window's header rows and
        // the footer's author line paint with, the same ink every
        // word rides.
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
fn oqs_figure(c: char) -> Option<[u8; 8]> {
    Some(match c {
        // 1 — the base rides whole (night-cybercryo-1: the first
        // face's tapered base took the foot off the one and it read
        // as l and i at label scale, three pixels apart); the cut
        // lands on the flag instead, its free end chamfered.
        '1' => [
            0b00100, 0b01000, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110, 0b00000,
        ],
        // 2 — the five-wide baseline bar chamfered at both ends.
        '2' => [
            0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b01110, 0b00000,
        ],
        // 3 — the five-wide top bar chamfered at both ends.
        '3' => [
            0b01110, 0b00010, 0b00100, 0b00010, 0b00001, 0b10001, 0b01110, 0b00000,
        ],
        // 4 — the crossbar chamfered at both ends (the bar between
        // the stem and the wall, tapered like the z's bars).
        '4' => [
            0b00010, 0b00110, 0b01010, 0b10010, 0b01110, 0b00010, 0b00010, 0b00000,
        ],
        // 5 — the five-wide top bar chamfered at both ends.
        '5' => [
            0b01110, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110, 0b00000,
        ],
        // 7 — the five-wide top bar chamfered at both ends.
        '7' => [
            0b01110, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000, 0b00000,
        ],
        // # — both rails chamfered at both ends (the rails now span
        // exactly the two uprights, the grid reading tighter).
        '#' => [
            0b01010, 0b01010, 0b01110, 0b01010, 0b01110, 0b01010, 0b01010, 0b00000,
        ],
        // + — the five-wide bar chamfered at both ends.
        '+' => [
            0b00000, 0b00100, 0b00100, 0b01110, 0b00100, 0b00100, 0b00000, 0b00000,
        ],
        // - — the same single bar, chamfered.
        '-' => [
            0b00000, 0b00000, 0b00000, 0b01110, 0b00000, 0b00000, 0b00000, 0b00000,
        ],
        // = — both bars chamfered (the two tapers).
        '=' => [
            0b00000, 0b00000, 0b01110, 0b00000, 0b01110, 0b00000, 0b00000, 0b00000,
        ],
        // _ — the baseline bar chamfered at both ends.
        '_' => [
            0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b01110, 0b00000,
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
pub fn oqs_glyph(c: char) -> Option<[u8; 8]> {
    match c {
        'a'..='z' => Some(OQS[c as usize - 'a' as usize]),
        _ => oqs_figure(c).or_else(|| glyph(c)),
    }
}

// ── the krypton coverage (night-caffeine-2, the owner's ask) ──────
//
// The owner read the smooth twin (night-cybercryo-22) as still not
// peak: the coverages rode five rungs on a doubled grid, the odd
// scales shrank a half step, and — the audit's own find — the
// boundary pixels OVERWROTE the fill they rode (a premultiplied
// blit that stored its own half-alpha and threw the fill's away, so
// every soft edge was also a soft HOLE: the compositor showed the
// desktop through the letter's rim; the "kotak kotak" the eye read
// as blocks was partly ink and partly the world behind it).
//
// The masterclass answer is the estate's own reference read honest
// (Monaspace Krypton — crisp terminals, nothing soft where the grid
// aligns, everything smooth where it turns): the glyph's ink is
// drawn as STROKES, the way the face was cut —
//
// - a DISK of radius 0.5 at every ink cell's center (an isolated
//   cell is a dot), a CAPSULE of radius 0.5 between every pair of
//   4-adjacent ink centers (the stems, the bars, the walls: their
//   sides land EXACTLY on the source grid, sharp at every scale —
//   the capsule's straight side is the classic edge, and the
//   terminals round like a stroke's end), and a THIN capsule of
//   radius 0.35 between every pair of diagonal-adjacent ink centers
//   (the bridges: the shoulder of an o, the slash's slope, the
//   curve corners that read as dotted staircases connect as one
//   continuous hairline).
// - the ink law `clamp(0.5 - d * scale, 0, 1)` over the exact
//   signed distance to that union: a one-device-pixel band centered
//   on the stroke's edge, paying CONTINUOUS fractions — no twin
//   table, no rungs, no parity law, no scale floor. A stem's
//   aligned sides render pixel-exact at every scale (the edge is a
//   device boundary, both neighbors saturate); only the arcs and
//   the bridges earn fractional coverage — sharp where the grid
//   aligns, smooth where it turns.
// - the ink stays inside the classic cell: the disks and capsules
//   span exactly the ink cells' extent (the bridges' lens reaches
//   only into the two cells that share the bridged corner), so a
//   pixel center a half-pixel or more outside the cell paints
//   nothing — the footprint is the classic footprint.
//
// The field is computed once per glyph on a quarter-cell sample
// grid and cached (a build is ~600 exact evaluations); every later
// frame answers with a bilinear lookup — the pixel centers of every
// integer scale land on or between the samples, the straight runs
// interpolate exactly, and only the arcs ride the interpolation's
// own smoothness.

/// The krypton field's sample density: samples per source cell
/// edge. 4 puts a sample on every quarter-cell position — the
/// scale-1 and scale-2 pixel centers land exactly on samples.
pub const KRYPTON_SS: usize = 4;

/// The diagonal bridge's radius: the hairline that connects a
/// diagonal-adjacent ink pair — thinner than a stroke on purpose
/// (a bridge reads as a curve's joint, never as a second stroke).
const KRYPTON_BRIDGE: f64 = 0.35;

/// The sample grid's halo, in samples: the grid reaches half a
/// source pixel past the cell on every side, so the edge clamp a
/// query beyond the cell reads the TRUE field (still growing), never
/// a stale boundary sample.
const KRYPTON_HALO: usize = 2;

/// One glyph's stroke field: the exact signed distance to the
/// capsule union, sampled on the quarter-cell grid (with the
/// halo). `field[i * cols + j]` is the distance at source
/// `((j - halo) / 4, (i - halo) / 4)`.
struct KryptonGlyph {
    cols: usize,
    rows: usize,
    field: Vec<f32>,
}

impl KryptonGlyph {
    fn build(glyph: &[u8; 8]) -> Self {
        let ss = KRYPTON_SS;
        let cols = 5 * ss + 1 + 2 * KRYPTON_HALO;
        let rows = glyph.len() * ss + 1 + 2 * KRYPTON_HALO;
        let mut field = vec![0f32; cols * rows];
        for i in 0..rows {
            for j in 0..cols {
                let x = (f64::from(j as u32) - KRYPTON_HALO as f64) / ss as f64;
                let y = (f64::from(i as u32) - KRYPTON_HALO as f64) / ss as f64;
                field[i * cols + j] = glyph_field(glyph, x, y) as f32;
            }
        }
        Self { cols, rows, field }
    }

    /// The stroke field at a point, bilinear over the samples,
    /// clamped at the grid's edges (the halo keeps the clamp honest
    /// for the half-pixel beyond the cell). Pure over the built
    /// glyph.
    fn at(&self, x: f64, y: f64) -> f64 {
        let ss = KRYPTON_SS as f64;
        let fx = (x * ss + KRYPTON_HALO as f64).clamp(0.0, (self.cols - 1) as f64);
        let fy = (y * ss + KRYPTON_HALO as f64).clamp(0.0, (self.rows - 1) as f64);
        let (j0, i0) = (fx.floor() as usize, fy.floor() as usize);
        let (j1, i1) = ((j0 + 1).min(self.cols - 1), (i0 + 1).min(self.rows - 1));
        let (tx, ty) = (fx - j0 as f64, fy - i0 as f64);
        let sample = |i: usize, j: usize| f64::from(self.field[i * self.cols + j]);
        let top = sample(i0, j0) * (1.0 - tx) + sample(i0, j1) * tx;
        let bottom = sample(i1, j0) * (1.0 - tx) + sample(i1, j1) * tx;
        top * (1.0 - ty) + bottom * ty
    }
}

/// The stroke-field cache: one build per glyph, keyed by the
/// glyph's own rows (every face and the arrows ride the same
/// table). The mutex keeps the law sound wherever a future lane
/// paints from; the uncontended lock is nanoseconds against a
/// bilinear lookup.
fn krypton_glyph(rows: &[u8; 8]) -> std::sync::Arc<KryptonGlyph> {
    static CACHE: std::sync::OnceLock<
        std::sync::Mutex<std::collections::HashMap<[u8; 8], std::sync::Arc<KryptonGlyph>>>,
    > = std::sync::OnceLock::new();
    let cache = CACHE.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()));
    let mut guard = cache.lock().unwrap_or_else(|poison| poison.into_inner());
    std::sync::Arc::clone(guard.entry(*rows).or_insert_with(|| {
        let built = KryptonGlyph::build(rows);
        std::sync::Arc::new(built)
    }))
}

/// The exact signed distance from a point to the glyph's STROKE
/// union, in source pixels: the min over the disks at the ink
/// cells' centers, the capsules along the 4-adjacent pairs, and the
/// thin bridges along the diagonal pairs — negative inside ink.
/// Only the cells within Chebyshev 2 of the point's own cell can
/// contribute a distance under 1 (anything farther sits past every
/// band the ink law reads), so the walk stays local and exact.
/// Pure; the sampled field's own sampler.
fn glyph_field(rows: &[u8; 8], x: f64, y: f64) -> f64 {
    let col = x.floor() as i64;
    let row = y.floor() as i64;
    let ink = |r: i64, c: i64| -> bool {
        (0..rows.len() as i64).contains(&r)
            && (0..5).contains(&c)
            && rows[r as usize] & (1 << (4 - c as usize)) != 0
    };
    // One capsule's distance: the segment a..b at `radius`.
    let capsule = |ax: f64, ay: f64, bx: f64, by: f64, radius: f64| -> f64 {
        let (pax, pay) = (x - ax, y - ay);
        let (bax, bay) = (bx - ax, by - ay);
        let length = bax * bax + bay * bay;
        let h = if length <= 0.0 {
            0.0
        } else {
            ((pax * bax + pay * bay) / length).clamp(0.0, 1.0)
        };
        let (dx, dy) = (pax - h * bax, pay - h * bay);
        (dx * dx + dy * dy).sqrt() - radius
    };
    let mut best = f64::INFINITY;
    for r in (row - 2)..=(row + 2) {
        for c in (col - 2)..=(col + 2) {
            if !ink(r, c) {
                continue;
            }
            let (cx, cy) = (f64::from(c as u32) + 0.5, f64::from(r as u32) + 0.5);
            // The cell's own disk.
            let (dx, dy) = (x - cx, y - cy);
            best = best.min((dx * dx + dy * dy).sqrt() - 0.5);
            // The strokes and the bridges: each pair visited once
            // from its up-left member (right, down, and the two
            // diagonals).
            for (dr, dc, radius) in [
                (0i64, 1i64, 0.5),
                (1, 0, 0.5),
                (1, 1, KRYPTON_BRIDGE),
                (1, -1, KRYPTON_BRIDGE),
            ] {
                if ink(r + dr, c + dc) {
                    best = best.min(capsule(
                        cx,
                        cy,
                        f64::from((c + dc) as u32) + 0.5,
                        f64::from((r + dr) as u32) + 0.5,
                        radius,
                    ));
                }
            }
        }
    }
    // No ink in reach: the band saturates bare far sooner than 1.0,
    // and a saturated constant keeps the bilinear free of infinities.
    best.min(1.0)
}

/// The krypton ink law (night-caffeine-2): the alpha one device
/// pixel earns, from its center in the glyph's source space — the
/// stroke field's distance scaled into device pixels, clamped to a
/// one-pixel band centered on the stroke's edge. An edge crossing a
/// pixel at a fraction pays exactly that fraction; an edge on the
/// pixel boundary pays nothing. (A smoothstep contrast curve was
/// A/B'd against this on the rendered sheets and RETIRED: it
/// steepened the fringe at 32-48 px but read as closing the small
/// o's counter at 20 px — the linear band is the honest law.)
/// Pure.
#[must_use]
pub fn krypton_pixel_alpha(rows: &[u8; 8], x: f64, y: f64, scale: i32) -> f64 {
    let d = krypton_glyph(rows).at(x, y);
    (0.5 - d * f64::from(scale)).clamp(0.0, 1.0)
}

/// One glyph's pre-rendered alpha mask at one scale (the
/// performance law, night-caffeine-2): the ink law evaluated once
/// over the glyph's ink extent plus the band's one-pixel halo,
/// stored as bytes — the blit's per-frame cost is a lookup and a
/// blend, the field walk paid once per (glyph, scale) for the
/// process's life (the supermassive lanes' write-cost pins ride
/// this cache; the first draft walked the field per pixel per
/// frame and moved the floor past their bands).
pub struct KryptonMask {
    /// The mask's origin, device px inside the classic glyph cell.
    pub x0: i32,
    /// The mask's origin, Y.
    pub y0: i32,
    /// The mask's width, device px.
    pub w: i32,
    /// The mask's height, device px.
    pub h: i32,
    /// The per-pixel alpha scaled to 0..=255, row-major from (x0, y0).
    pub alpha: Vec<u8>,
}

/// The mask cache's own map type (the clippy law's own ask).
type KryptonMaskCache = std::collections::HashMap<([u8; 8], i32), std::sync::Arc<KryptonMask>>;

/// The mask cache: one build per (glyph rows, scale). The mutex
/// keeps the law sound wherever a future lane paints from.
fn krypton_mask_cached(rows: &[u8; 8], scale: i32) -> std::sync::Arc<KryptonMask> {
    static CACHE: std::sync::OnceLock<std::sync::Mutex<KryptonMaskCache>> =
        std::sync::OnceLock::new();
    let cache = CACHE.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()));
    let mut guard = cache.lock().unwrap_or_else(|poison| poison.into_inner());
    std::sync::Arc::clone(
        guard
            .entry((*rows, scale))
            .or_insert_with(|| std::sync::Arc::new(build_krypton_mask(rows, scale))),
    )
}

/// Build one glyph's mask: the ink law walked over the ink extent's
/// device rectangle plus the halo, each pixel's alpha rounded to its
/// byte (the same rounding the premultiplied blit rides, so a full
/// pixel's byte is exactly 255 and the pins' arithmetic holds).
fn build_krypton_mask(rows: &[u8; 8], scale: i32) -> KryptonMask {
    if scale < 1 {
        return KryptonMask {
            x0: 0,
            y0: 0,
            w: 0,
            h: 0,
            alpha: Vec::new(),
        };
    }
    // The ink's own bounds (the strokes reach exactly the inked
    // cells' extent; the bridges stay inside their pair's bbox).
    let col_ink = |c: usize| rows.iter().any(|r| r & (1 << (4 - c)) != 0);
    let Some(fc) = (0..5).find(|c| col_ink(*c)) else {
        return KryptonMask {
            x0: 0,
            y0: 0,
            w: 0,
            h: 0,
            alpha: Vec::new(),
        };
    };
    let lc = (0..5).rfind(|c| col_ink(*c)).unwrap_or(fc);
    let fr = (0..rows.len()).find(|r| rows[*r] != 0).unwrap_or(0);
    let lr = (0..rows.len()).rfind(|r| rows[*r] != 0).unwrap_or(fr);
    let s = scale;
    let x0 = fc as i32 * s - 1;
    let y0 = fr as i32 * s - 1;
    let w = (lc as i32 - fc as i32 + 1) * s + 2;
    let h = (lr as i32 - fr as i32 + 1) * s + 2;
    let sf = f64::from(scale);
    let mut alpha = vec![0u8; (w * h) as usize];
    for dy in 0..h {
        for dx in 0..w {
            let sx = (f64::from(x0 + dx) + 0.5) / sf;
            let sy = (f64::from(y0 + dy) + 0.5) / sf;
            let a = krypton_pixel_alpha(rows, sx, sy, scale);
            alpha[(dy * w + dx) as usize] = (a * 255.0).round() as u8;
        }
    }
    KryptonMask {
        x0,
        y0,
        w,
        h,
        alpha,
    }
}

/// The glyph's mask at one scale, from the cache. Pure over the
/// cached build; an impossible scale answers an empty mask.
#[must_use]
pub fn krypton_mask(rows: &[u8; 8], scale: i32) -> std::sync::Arc<KryptonMask> {
    krypton_mask_cached(rows, scale)
}

#[cfg(test)]
#[path = "../../test/overlay/font_tests.rs"]
mod tests;

// The krypton field's own seat (night-caffeine-2, the 600-LOC law):
// the field's laws live beside the source face's pins.
#[cfg(test)]
#[path = "../../test/overlay/font_field_tests.rs"]
mod field_tests;
