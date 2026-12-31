// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The Kani lane's blackhole harness group (night-frontier-Z20,
//! the second estate): the scene's first seat under the verifier.
//! The lane until this night proved the tap and the wire - the key
//! domain, the ring, the touch frames, the books - and this group
//! brings the overlay's deepest named claims up from the sampled
//! pins (whole grids on a handful of stages and four rolls) to
//! whole-space: EVERY stage, EVERY grid pixel and EVERY attitude
//! pair the f64 square holds, the garbage and NaN pairs no
//! scheduler ever produces included (the field owes its laws to
//! the whole square, and the bounds law below proves it).
//!
//! What rides here, and what deliberately does not:
//!
//! - The five laws are the field's STRUCTURAL claims - the regions
//!   where the shipped guards answer an exact 0.0, the bounds the
//!   clamp holds, and the rest line's coordinate mirror. Their
//!   proofs ride pure IEEE arithmetic and the shipped guard
//!   structure alone: the hole, the void, the fifth fold and the
//!   mirror never evaluate cos or exp on their proven paths.
//! - The RADIUS half rides the ARGUMENT level: the harnesses read
//!   the squared radius out of the shared `seesaw_args` and the
//!   root is named as the mathematical step it is (correctly
//!   rounded - a function of its argument's bits - so equal
//!   arguments give equal radii). The first CI run MEASURED the
//!   alternative - asserting through the root itself - past ten
//!   minutes on one harness without a verdict: the verifier's
//!   float model pins the root with fma constraints around a
//!   nondeterministic candidate, and proving two instances of
//!   that pin agree is the cost the argument level does not pay.
//! - The region cuts carry a HALF-PIXEL margin (the squared bound
//!   a full bound-term generous): a knife-edge selection could
//!   name a pixel the field's own rounded guard does not, and the
//!   margin makes that impossible by arithmetic slack rather than
//!   by luck. The exact boundary pixel stays with the whole-grid
//!   pins, which sweep every pixel of the shipped stages.
//! - What the verifier CANNOT prove here is named, not hidden: the
//!   ring's ramp values, the glow's curve and the line's arms
//!   cross cos and exp, and the verifier's own float models treat
//!   those as ranged over-approximations (a fresh value per call),
//!   so a byte-equality through them is not a thing this solver
//!   can state. The byte-exact layer stays where it lives: the
//!   whole-grid pins of backdrop_tests_5.rs (the replica sweeps,
//!   the mirror, the rendered bytes) on the host's deterministic
//!   libm. Two instruments, two scopes, both named.
//! - The shared-predicate law: every harness reads the field's OWN
//!   arithmetic - blackhole_weight, seesaw_args, hole_radius and
//!   the shipped constants - never a re-derivation. A change to
//!   the painter's guards or its center arithmetic moves the
//!   proof's own inputs and reds the leg it broke; an instrument
//!   that salutes fixtures while napping on the product is theater
//!   (the night-frontier-Z19 law).
//!
//! One concern one file: this group proves the blackhole field's
//! laws; the tap's laws stay in their own seats under
//! ebpf::kani_proofs. The harnesses run under cargo kani
//! (.github/workflows/kani.yml, the scene legs - one harness per
//! leg, the floor corpus's own medicine for a family the first
//! run measured past a shared cap); cfg(kani) keeps them
//! invisible to every build, test and lint lane.

use super::{
    HORIZON_REACH, LINE_HALO_HALF, LINE_REACH_SHARE, RING_INNER, RING_WIDTH, blackhole_weight,
    hole_radius, seesaw_args,
};
use crate::overlay::scene::window_roll::HorizonRoll;

/// One grid pixel and its stage, whole-space: any sizes, any pixel
/// ON the grid (the painter is only ever called on the grid).
fn any_grid_pixel() -> (i32, i32, i32, i32) {
    let sw: i32 = kani::any();
    let sh: i32 = kani::any();
    let px: i32 = kani::any();
    let py: i32 = kani::any();
    kani::assume(sw > 0);
    kani::assume(sh > 0);
    kani::assume(px >= 0 && px < sw);
    kani::assume(py >= 0 && py < sh);
    (px, py, sw, sh)
}

/// Any attitude pair the types hold - the whole f64 square, NaN
/// and the infinities included. The scheduler produces unit pairs
/// only; the field's laws are owed to the whole square.
fn any_roll() -> HorizonRoll {
    HorizonRoll {
        sin: kani::any(),
        cos: kani::any(),
    }
}

/// The hole is black at every attitude: any pixel whose center
/// sits at least half a pixel deeper than the ramp's start
/// answers EXACTLY nothing - the field returns before it ever
/// reads the attitude, so no pair (garbage and NaN included) can
/// light the hole. The squared cut is one bound-term generous of
/// the field's own edge (the rounding-sliver margin); whole-space
/// over every stage and every grid pixel, while the exact
/// boundary pixel stays with the whole-grid pins.
#[kani::proof]
fn the_hole_is_black_at_every_attitude() {
    let (px, py, sw, sh) = any_grid_pixel();
    let roll = any_roll();
    let hole = hole_radius(sw, sh);
    let (d2, _, _) = seesaw_args(px, py, sw, sh, roll);
    let inner = hole - RING_INNER;
    if inner >= 1.0 && d2 <= inner * inner - inner {
        assert_eq!(
            blackhole_weight(px, py, sw, sh, roll),
            0.0,
            "the hole paints exactly nothing at every attitude"
        );
    }
}

/// The void is exactly black beyond every field: past the ring's
/// band and the glow's five reaches by at least half a pixel, and
/// off the line's halo band, the field answers 0.0 - not a tail
/// below the byte's resolution, exactly nothing - whatever the
/// attitude (the off-axis test rides the negated comparison, so a
/// NaN attitude's pixel walks this leg too: the max law drops its
/// arms and the void holds). The pins sample the shipped stages'
/// corners; this leg walks the whole void of every stage.
#[kani::proof]
fn the_void_is_black_beyond_every_field() {
    let (px, py, sw, sh) = any_grid_pixel();
    let roll = any_roll();
    let hole = hole_radius(sw, sh);
    let (d2, _, v) = seesaw_args(px, py, sw, sh, roll);
    let rim = hole + RING_WIDTH + 5.0 * HORIZON_REACH;
    if d2 >= rim * rim + rim && !(v.abs() <= 6.0 * LINE_HALO_HALF) {
        assert_eq!(
            blackhole_weight(px, py, sw, sh, roll),
            0.0,
            "the void past every field paints exactly nothing"
        );
    }
}

/// The arms are exactly nothing past their fifth fold: ON the
/// axis, inside the halo band, past the eased cut's fifth e-fold -
/// with the ring and the glow half a pixel dead beyond their own
/// edges - the field answers 0.0, whatever the attitude. The line
/// cut rides the axis arithmetic exactly (u and v carry no root);
/// the pins sampled one wide stage's axis at rest, this leg walks
/// every stage's fold.
#[kani::proof]
fn the_arms_end_past_the_fifth_fold() {
    let (px, py, sw, sh) = any_grid_pixel();
    let roll = any_roll();
    let hole = hole_radius(sw, sh);
    let (d2, u, v) = seesaw_args(px, py, sw, sh, roll);
    let rim = hole + RING_WIDTH + 5.0 * HORIZON_REACH;
    let e_fold = LINE_REACH_SHARE * hole;
    let line_reach = (u.abs() - hole).max(0.0);
    if d2 >= rim * rim + rim
        && v.abs() <= 6.0 * LINE_HALO_HALF
        && line_reach >= 5.0 * e_fold
    {
        assert_eq!(
            blackhole_weight(px, py, sw, sh, roll),
            0.0,
            "past the fifth fold the arms are exactly nothing"
        );
    }
}

/// The weight is bounded everywhere: for every stage, every grid
/// pixel and EVERY attitude pair - the whole f64 square, NaN and
/// the infinities included, pairs no scheduler can produce - the
/// field answers a finite weight inside [0, 1]: the guards cut the
/// dead regions, f64::max drops a NaN arm or glow, and the clamp
/// holds both edges. The pins swept the shipped stage at rest;
/// this leg owns the whole space. (The bounds ride the clamp by
/// construction; the law's real content is the never-NaN half -
/// and that is the guards' and the max law's own.)
#[kani::proof]
fn the_weight_is_bounded_everywhere() {
    let (px, py, sw, sh) = any_grid_pixel();
    let roll = any_roll();
    let w = blackhole_weight(px, py, sw, sh, roll);
    assert!(
        !w.is_nan(),
        "the weight is never NaN, whatever the attitude"
    );
    assert!(w >= 0.0, "the weight is never negative");
    assert!(w <= 1.0, "the weight is never above one");
}

/// The rest line mirrors the field's arguments: at the rest
/// attitude, the pixel mirrored about the stage's middle row reads
/// the SAME squared radius and the SAME along-axis offset, with
/// the across-axis offset exactly negated - the coordinate half of
/// "the rest line is level", proven whole-space through the
/// field's own shared arithmetic. The radius's root is correctly
/// rounded - a function of its argument's bits - so the radii
/// mirror with the arguments (the step named here, not paid in the
/// solver: the first run measured the root-level shape past the
/// cap). The byte half (the rendered field mirrors with it) stays
/// with the pins: the verifier's cos and exp models are ranged
/// over-approximations, so a byte-equality through them is the
/// pins' own instrument, not this lane's.
#[kani::proof]
fn the_rest_line_mirrors_the_coordinates() {
    let (px, py, sw, sh) = any_grid_pixel();
    let (d2, u, v) = seesaw_args(px, py, sw, sh, HorizonRoll::FLAT);
    let (mirror_d2, mirror_u, mirror_v) = seesaw_args(px, sh - 1 - py, sw, sh, HorizonRoll::FLAT);
    assert_eq!(mirror_d2, d2, "the radius argument mirrors exactly");
    assert_eq!(mirror_u, u, "and the same along-axis offset");
    assert_eq!(mirror_v, -v, "with the across-axis offset exactly negated");
}
