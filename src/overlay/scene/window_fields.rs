// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The backdrop's pure light FIELDS (night-cafe-7's split of
//! window_backdrop.rs at the 600-line cap): the per-pixel weight laws
//! that read a pixel's place in the stage — the horizon line
//! (night-cafe-6, moved here whole) and the night's two candidates for
//! the owner's pick, the still sky and the settling dust. Pure; the
//! painter's span walk and the stage cache read the names.

use crate::overlay::scene::window_roll::HorizonRoll;

// ── The long-horizon stars, ONE line (night-cafe-6, the owner's
// review of the night-cafe-5 family) ──────────────────────────────
//
// "Already implemented in night-cafe-5, but my review finds it
// still short: I want that ONE horizontal line, BIG, exactly at the
// center position, and not just a plain line but a glowing, shining
// effect — never too loud or high-contrast, why? because it could
// disturb the setup/tuning." The family of thin lines retires for
// ONE line, BIG, at the stage's exact vertical center, wearing a
// soft halo (the glow) that never reaches the machinery's
// brightness: a core of the live color's mid twin over a wide, faint
// Gaussian skirt. The line BOWS as before — the owner's words: "a
// simple line curving downward like planet Earth lit by the sun but
// seen from the side ... the line's far left and right ends curve
// downward" — flat at the center column, sagging at both wings, the
// planet's limb seen edge-on.

/// The horizon line's sag, px (night-cafe-5's 12, deepened to 18 for
/// ONE hero line at night-cafe-6): the line bows DOWNWARD by this
/// much at the stage's far left and right — the owner's words, "the
/// line's far left and right ends curve downward", the planet's
/// horizon seen from the side.
pub(crate) const HORIZON_SAG: f64 = 18.0;

/// The horizon core's half-width, px (night-cafe-6, the owner's "big
/// size"): the bright ridge runs flat to [`HORIZON_CORE_HALF`] minus
/// its anti-alias band and falls to nothing at the half-width itself
/// — a ~7 px band at the full extent, a ~5 px flat top, the furniture
/// bars' 4 px left behind.
pub(crate) const HORIZON_CORE_HALF: f64 = 3.5;

/// The core's anti-alias band, px each side of the flat top's end:
/// the edge falls over this reach with a raised cosine (zero slope
/// at both ends — the join with the flat top and with the halo is
/// smooth), so the ridge never steps and never aliases.
pub(crate) const HORIZON_CORE_AA: f64 = 1.25;

/// The halo's Gaussian sigma, px: the glow's reach — one e-fold of
/// its peak per sigma. The weight still reads past the dither at one
/// and a half sigmas; the oklab LUT walks it to BYTES by a near-cubic,
/// so the skirt reads to about thirty rows each side and dies to
/// black well inside the stage (measured: row 38 the first black on
/// the 281-row stage).
pub(crate) const HORIZON_GLOW_SIGMA: f64 = 28.0;

/// The halo's peak weight, at the core's shoulder: the glow's own
/// ceiling — well under the core's 1.0, so the line reads as a line
/// wearing light, never a band. The low ceiling is the owner's "never
/// too loud": the halo stays a whisper the labels read over.
pub(crate) const HORIZON_GLOW_PEAK: f64 = 0.45;

/// One horizon line's center row at a column, stage-local, PURE
/// (night-cafe-6): the line sits at the stage's VERTICAL CENTER —
/// `sh / 2`, so the center column's pixel row is exactly the
/// midline (an odd height lands the center pixel dead on it, an even
/// one splits it between the two middle rows) — and sags
/// [`HORIZON_SAG`] at the wings: `x_norm` is the column's normalized
/// distance from the stage's center, -1 at the far left, 1 at the
/// far right, and the parabola `x_norm^2` is the bow (flat at the
/// center by construction: its derivative is zero there).
#[must_use]
pub(crate) fn horizon_line_y(sh: i32, x_norm: f64) -> f64 {
    f64::from(sh) / 2.0 + HORIZON_SAG * x_norm * x_norm
}

/// The core's weight at a distance from the line's center, PURE:
/// the flat top to [`HORIZON_CORE_HALF`] - [`HORIZON_CORE_AA`], the
/// raised-cosine fall across the anti-alias band, nothing beyond the
/// half-width.
fn horizon_core(d: f64) -> f64 {
    let flat = HORIZON_CORE_HALF - HORIZON_CORE_AA;
    if d <= flat {
        return 1.0;
    }
    if d >= HORIZON_CORE_HALF {
        return 0.0;
    }
    0.5 + 0.5 * (std::f64::consts::PI * (d - flat) / HORIZON_CORE_AA).cos()
}

/// The halo's weight at a distance from the line's center, PURE: the
/// Gaussian skirt at its peak weight.
fn horizon_glow(d: f64) -> f64 {
    let n = d / HORIZON_GLOW_SIGMA;
    HORIZON_GLOW_PEAK * (-n * n).exp()
}

/// The horizon's weight at one stage pixel, PURE (night-cafe-6): the
/// core raised over the halo where they meet — `glow + (1 - glow) *
/// core` — so the weight is exactly 1.0 on the line's center, is the
/// halo alone beyond the core's half-width, and the join between
/// them is smooth (both shapes carry zero slope at the join). Never
/// negative, never above 1; the stage far from the line is black.
#[must_use]
pub(crate) fn horizon_weight(py: f64, x_norm: f64, sh: i32) -> f64 {
    let d = (py - horizon_line_y(sh, x_norm)).abs();
    let glow = horizon_glow(d);
    glow + (1.0 - glow) * horizon_core(d)
}

// ── The star fields (night-cafe-7, the owner's two options) ───────
//
// The owner's review of the horizon line ("ugly - a weird collision
// with the grey border line"): any BACKDROP that is a line fights the
// frame's own lines, and any backdrop that is LIT under a cell shows
// the cell's black-backed stage rect as a black box around the plate
// (the exclusion law keeps the crystal cut's pins over the scrim). So
// the field that collides with nothing is a field of POINTS on a black
// stage: the stars paint where no machinery stands, the cells' rects
// stay pure black, and no line exists to fight a separator. Two
// candidates, the owner picks one; both are a pure, deterministic
// function of the stage-local pixel — a hash of the coordinates and
// nothing else — so the field is still (never flickers), stable under
// a resize (the field extends, it never reshuffles), and costs the
// stage cache one build per key.

/// The fields' denominator: one star per DEN pixels at the even
/// density (a ~110-star sky on the shipped 554x281 stage — the eye's
/// pick between a ~60-star field that read empty and this one, which
/// reads as a sky and never as noise).
pub(crate) const SKY_DEN: u32 = 1250;

/// The faintest star's weight, a share of the ink: a star never fades
/// into the dither's whisper — it reads as a star or it is not there.
/// The ink is the live color's mid twin (50%), so the floor's own
/// pixels sit near the ambient twin's brightness and the full ones
/// twice above it.
pub(crate) const SKY_MAG_FLOOR: f64 = 0.40;

/// The luminosity law's power: a star's magnitude is the square (this
/// power) of its draw — many faint and a few full, the real sky's own
/// lean; an even draw read as noise.
pub(crate) const SKY_MAG_POWER: f64 = 2.0;

/// The settling dust's presence numerator at the ceiling over
/// [`SKY_DEN`]: the dust is as sparse as the sky at the top of the
/// stage.
pub(crate) const DUST_TOP: u32 = 1;

/// The settling dust's presence numerator at the floor over
/// [`SKY_DEN`]: ~18x the sky's density at the very bottom edge (one
/// mote per ~70 px), the dust "settling" toward the floor bar.
pub(crate) const DUST_FLOOR: u32 = 18;

/// The settling's grade: the density rises with the normalized depth
/// to this power — 2.0 keeps the upper half of the stage nearly the
/// sky and gathers the dust toward the floor.
pub(crate) const DUST_GRADE: f64 = 2.0;

/// The fields' hash: the splitmix64 finalizer over the pixel's
/// stage-local coordinates packed as one word — a well-mixed
/// 64-bit value with no visible lattice (two coordinate multipliers
/// would draw lines on the pixel grid), deterministic for the process's
/// whole life and across every run. Pure.
fn star_hash(x: i32, y: i32) -> u64 {
    let mut z = ((x as u64) << 32) | (y as u32 as u64);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// A present star's magnitude from the hash's TOP twenty bits — bits
/// the presence test (the low twelve, against a denominator under 4096)
/// never reads, so a star's presence and its brightness are
/// independent draws: a share of the ink in [`SKY_MAG_FLOOR`]..=1.0
/// under the luminosity law — a sky of many faint and a few full
/// stars, never two magnitudes and never even noise. (The first cut
/// read the magnitude through a second shift that left twelve of the
/// hash's bits: every star landed on the floor's own value, and the
/// spread pin caught it.)
fn star_magnitude(h: u64) -> f64 {
    let t = (h >> 44) as f64 / ((1u64 << 20) as f64);
    SKY_MAG_FLOOR + (1.0 - SKY_MAG_FLOOR) * t.powf(SKY_MAG_POWER)
}

/// The still sky's weight at a stage-local pixel, PURE (night-cafe-7,
/// the owner's named pick): zero everywhere except on a star — one pixel in
/// [`SKY_DEN`] — where the hash's own magnitude decides its share of
/// the ink. The void is EXACTLY black (no dither rides a star field:
/// there is no gradient to de-band, and a star is a star).
#[must_use]
pub(crate) fn sky_weight(x: i32, y: i32) -> f64 {
    let h = star_hash(x, y);
    if !h.is_multiple_of(u64::from(SKY_DEN)) {
        return 0.0;
    }
    star_magnitude(h)
}

/// The settling dust's weight at a stage-local pixel, PURE
/// (night-cafe-7's second candidate, not the pick): the still sky at
/// the ceiling, denser by
/// the [`DUST_FLOOR`]-fold at the floor — the density grades with the
/// square of the depth (a gradient made of POINTS rather than of
/// luminance: the stage stays black, the light never bands and never
/// lights a cell's rect). A present dust mote carries the sky's own
/// magnitudes.
#[must_use]
pub(crate) fn dust_weight(x: i32, y: i32, sh: i32) -> f64 {
    let h = star_hash(x, y);
    let depth = (f64::from(y) / f64::from(sh.max(1))).clamp(0.0, 1.0);
    let numerator = f64::from(DUST_TOP) + f64::from(DUST_FLOOR - DUST_TOP) * depth.powf(DUST_GRADE);
    if (h % u64::from(SKY_DEN)) as f64 >= numerator {
        return 0.0;
    }
    star_magnitude(h)
}

// ── The blackhole (night-cafe-8, the owner's named pick) ─────────────
//
// The owner's review of the still sky (rated 5/10): "replace it
// with a blackhole - the center circle, the hole, black matching the
// default black background; the circle/ring around it is dynamic,
// following the theme, and the event horizon likewise - this one is
// rare." A light that is a SHAPE: a black disk at the stage's center
// (the hole - the panel's own black, nothing painted), a thin bright
// RING hugging its edge (the photon ring, the live color's mid twin at
// its full weight), and the event horizon's glow falling outward from
// the ring - the light a real image shows bent around the shadow. The
// glow LEANS: the side of the horizon a disk's matter approaches
// from glows brighter (the beaming the first M87 image made famous),
// a share of the glow's own weight, never of the ring's. Still (a
// pure function of the pixel's place in the stage and, since
// night-cybermaster-4, of the frame's attitude - the see-saw), never
// a wash under a cell (the cells' rects yield as every field's
// do), and the hole is black on black - the shape reads by its ring,
// the ring's own ink the live color at [`super::RING_LUMINANCE`] (the
// blackhole is the one field that wears more than the mid twin: a
// thin ring has no area to compete with, and the hero wants its light).

/// The hole's radius, a share of the stage's SHORT side: a disk the
/// default 554x281 stage can hold whole - ~56 px - with the ring and
/// the glow fading to nothing well inside the header and footer bands.
pub(crate) const HOLE_SHARE: f64 = 0.20;

/// The ring's inner ramp, px: the hole's edge takes one pixel to rise
/// from black to the ring's full light (the edge never steps), and
/// [`RING_WIDTH`] to fall outward to the glow.
pub(crate) const RING_INNER: f64 = 1.0;
pub(crate) const RING_WIDTH: f64 = 4.5;

/// The event horizon's glow: its peak weight at the ring's outer
/// edge (a third of the ring's light, so the ring reads as a ring
/// and the glow as its atmosphere), its e-fold reach in px, and its
/// lean - the approaching side brighter by this share.
pub(crate) const HORIZON_PEAK: f64 = 0.35;
pub(crate) const HORIZON_REACH: f64 = 30.0;
pub(crate) const HORIZON_LEAN: f64 = 0.35;

/// The event horizon's LINE (night-cybermaster-4, the see-saw): the
/// glow's energy gathered onto one axis through the hole - the disk
/// seen edge-on, two arms leaning out of the ring and hidden by the
/// hole between them (the hole stays black; the ring's own radial
/// profile is untouched). Its peak weight at the ring's edge - the
/// core plus its halo may MEET the ring's light where an arm leaves
/// the ring (the disk's inner edge is its brightest), never rise
/// above it (the law clamps at 1) - its e-fold reach along the axis
/// as a share of the hole's radius (the arms fade out before the
/// frame), the core's half-width in px, the soft halo's half-width,
/// and the halo's peak as a share of the core's. The approaching
/// arm leans brighter by
/// [`HORIZON_LEAN`], the glow's own share. At the rest line the arms
/// are horizontal - the owner's "180 degrees" - and the whole line
/// pivots around the hole with the frame's [`HorizonRoll`].
pub(crate) const LINE_PEAK: f64 = 0.70;
pub(crate) const LINE_REACH_SHARE: f64 = 0.36;
pub(crate) const LINE_CORE_HALF: f64 = 1.8;
pub(crate) const LINE_HALO_HALF: f64 = 12.0;
pub(crate) const LINE_HALO_SHARE: f64 = 0.6;

/// The hole's radius for a stage, px.
#[must_use]
pub(crate) fn hole_radius(sw: i32, sh: i32) -> f64 {
    HOLE_SHARE * f64::from(sw.min(sh).max(0))
}

/// The pixel's place in the see-saw's frame, PURE (night-frontier-Z20,
/// the second estate): the offset from the stage's center read as the
/// SQUARED radius `d2` and as the attitude-carried pair - `u` along
/// the line's axis, `v` across it. At the rest line u is dx and v is
/// dy (the glow's law reads exactly as it did before the see-saw); a
/// tilted roll turns the pair with the field, the radius never
/// moving. The square root is the caller's single resolution point
/// (the field takes it once, beside the same line it always took
/// it): the root is correctly rounded - a function of its argument's
/// bits - so the Kani lane's whole-space laws ride the argument
/// level through these SAME expressions the painter reads, and a
/// re-derivation in the harness would be a second way for the proof
/// to disagree with the product (the kill-matrix law: an instrument
/// that naps on the real thing is theater).
#[must_use]
pub(crate) fn seesaw_args(
    px: i32,
    py: i32,
    sw: i32,
    sh: i32,
    roll: HorizonRoll,
) -> (f64, f64, f64) {
    let dx = f64::from(px) + 0.5 - f64::from(sw) / 2.0;
    let dy = f64::from(py) + 0.5 - f64::from(sh) / 2.0;
    let d2 = dx * dx + dy * dy;
    let u = dx * roll.cos + dy * roll.sin;
    let v = dy * roll.cos - dx * roll.sin;
    (d2, u, v)
}

/// The blackhole's weight at a stage-local pixel, PURE (night-cafe-8):
/// nothing inside the hole (the panel's black), the ring's raised
/// light at the hole's edge, the event horizon's glow outward - a
/// raised cosine up over [`RING_INNER`] and down over
/// [`RING_WIDTH`], the glow an exponential from the ring's outer
/// edge leaning toward its approaching side, and the event horizon's
/// LINE (night-cybermaster-4) on the frame's attitude `roll`: at the
/// rest line the glow leans toward the stage's RIGHT (the disk's
/// matter rising toward the viewer there) and the line is
/// horizontal; a tilted roll turns both with it, the ring never
/// moving (a circle has no attitude). Never above 1.
#[must_use]
pub(crate) fn blackhole_weight(px: i32, py: i32, sw: i32, sh: i32, roll: HorizonRoll) -> f64 {
    let hole = hole_radius(sw, sh);
    if hole <= 0.0 {
        return 0.0;
    }
    let (d2, u, v) = seesaw_args(px, py, sw, sh, roll);
    let d = d2.sqrt();
    if d <= hole - RING_INNER {
        return 0.0;
    }
    let ring = if d <= hole {
        0.5 + 0.5 * (std::f64::consts::PI * (d - hole) / RING_INNER).cos()
    } else if d < hole + RING_WIDTH {
        0.5 + 0.5 * (std::f64::consts::PI * (d - hole) / RING_WIDTH).cos()
    } else {
        0.0
    };
    // The glow begins OUTSIDE the hole: the hole's own edge is the
    // ring's ramp alone, crisp.
    // Five reaches out the glow lands on exactly nothing (the void
    // is black by law, as every field's is; the step is below the
    // byte's own resolution - the tail there reads 0.4% of the ink).
    // The frame's attitude: u and v are the pixel's offsets along
    // and across the line's axis, read once with the radius in
    // [`seesaw_args`]. At the rest line u is dx and v is dy - the
    // glow's law reads exactly as it did before the see-saw.
    let reach = d - hole - RING_WIDTH;
    let glow = if d <= hole || reach > 5.0 * HORIZON_REACH {
        0.0
    } else {
        HORIZON_PEAK * (-reach / HORIZON_REACH).exp() * (1.0 + HORIZON_LEAN * u / d)
    };
    ring.max(glow)
        .max(horizon_line(d, u, v, hole))
        .clamp(0.0, 1.0)
}

/// The event horizon's line at a pixel outside the hole: an
/// exponential along the axis from the ring's edge (an arm fading as
/// it leans out), a narrow Gaussian core across it with a soft halo
/// behind it, the approaching arm the brighter. Past five e-folds the
/// arm lands on exactly nothing - the void stays byte-black by law,
/// the cut eased over the fifth fold so the line never ends on a
/// step. Zero inside the hole, and zero far off the axis without an
/// exponential paid (the halo there is below the byte's resolution).
fn horizon_line(d: f64, u: f64, v: f64, hole: f64) -> f64 {
    if d <= hole || v.abs() > 6.0 * LINE_HALO_HALF {
        return 0.0;
    }
    let e_fold = LINE_REACH_SHARE * hole;
    let reach = (u.abs() - hole).max(0.0);
    let cut = if reach <= 4.0 * e_fold {
        1.0
    } else if reach < 5.0 * e_fold {
        let t = reach / e_fold - 4.0;
        1.0 - t * t * (3.0 - 2.0 * t)
    } else {
        return 0.0;
    };
    let across = {
        let core = v / LINE_CORE_HALF;
        let halo = v / LINE_HALO_HALF;
        (-(core * core)).exp() + LINE_HALO_SHARE * (-(halo * halo)).exp()
    };
    LINE_PEAK * cut * (-reach / e_fold).exp() * across * (1.0 + HORIZON_LEAN * u / d)
}

// The Kani lane's blackhole harness group (night-frontier-Z20, the
// second estate): the field's whole-space laws live in their own
// file under this module -
// overlay::scene::window_backdrop::fields::kani_blackhole::... -
// and kani.yml's scene-seesaw-laws family pins exactly that path.
// The group reads this module's own pure arithmetic (the field, its
// coordinate extraction and the shipped constants), so its imports
// exist for the VERIFIER alone, under --cfg kani like the tap's own
// proof seats.
#[cfg(kani)]
#[path = "kani_blackhole.rs"]
mod kani_blackhole;
