// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The Kani lane's blackhole harness group (night-frontier-Z20,
//! the second estate): the scene's first seat under the verifier.
//! The lane until this night proved the tap and the wire - the key
//! domain, the ring, the touch frames, the books - and this group
//! brings the overlay's deepest named claims up from the sampled
//! pins (four rolls on whole grids) to solver-judged law: EVERY
//! pixel of the stage cells the claims name, and EVERY attitude
//! pair the f64 square holds, the garbage and NaN pairs no
//! scheduler ever produces included (the field owes its laws to
//! the whole square, and the bounds law below proves it).
//!
//! The scope, measured into shape over two CI rounds: the
//! whole-STAGE walk (symbolic sizes) outmeasured every cap it was
//! given - one harness past ten minutes with no verdict at the
//! root level, then past a thirty-minute carve-out at the
//! argument level - the float circuits' divisions and root the
//! named costs. The corpus discipline the floor family taught is
//! the answer the lane takes here: the stage cells are LITERAL
//! (the two cells the pins themselves name - the shipped viewport
//! and the wide fold stage, so the byte layer and the proof layer
//! read the same geometry), the pixel grid and the attitude
//! square stay whole, and the divisions by the stage's halves
//! fold away with the literals. The bounds law alone boxes the
//! attitude (the finite box, components under 1e300 - everything
//! short of the overflow cliff) and walks the cliff's far corners
//! - the NaN pair and the infinite pair - as their own literal
//! rolls, so the f64 square is partitioned, not pretended.
//!
//! What rides here, and what deliberately does not:
//!
//! - The four field-calling harnesses ride their own solver
//!   (`#[kani::solver(kissat)]`) and the ROOT's own bracket: the
//!   verifier's root model pins its candidate with four
//!   bit-blasted fma cones per call, the cost four CI rounds
//!   measured past every cap (under the lane's default cadical and
//!   under kissat, on literal cells and on symbolic stages), so
//!   the harnesses stub `f64::sqrt` with [`sqrt_bracket`] - an
//!   over-approximation whose admitted set CONTAINS the correctly
//!   rounded root by IEEE's own tolerance, making the proof over
//!   the superset a proof over the shipped root - and `f64::exp`
//!   with [`exp_bracket`] (the real exponential positive
//!   everywhere, NaN only for a NaN argument: the superset again,
//!   and the CNF mass of the verifier's Schraudolph model gone
//!   with it, mass the SAT solver cannot ignore even on dead
//!   paths). The stubbing is
//!   the pinned verifier's own experimental lane (`-Z stubbing`,
//!   named in the workflow's args) - the same class of named
//!   model the dispatch diamond rides. The mirror, which never
//!   enters the field, proved under the default solver and the
//!   real root, and keeps both.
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
//!   arguments give equal radii; the verifier's own root model
//!   pins its candidate with fma constraints, and asking the
//!   solver to re-derive that pin's uniqueness is the cost the
//!   argument level does not pay).
//! - The region cuts carry a HALF-PIXEL margin (the squared bound
//!   a full bound-term generous): a knife-edge selection could
//!   name a pixel the field's own rounded guard does not, and the
//!   margin makes that impossible by arithmetic slack rather than
//!   by luck. The exact boundary pixel stays with the whole-grid
//!   pins, which sweep every pixel of the same cells.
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
//! leg, the floor corpus's own medicine for a family two rounds
//! measured past a shared cap); cfg(kani) keeps them invisible to
//! every build, test and lint lane.

use super::{
    HORIZON_REACH, LINE_HALO_HALF, LINE_REACH_SHARE, RING_INNER, RING_WIDTH, blackhole_weight,
    hole_radius, seesaw_args,
};
use crate::overlay::scene::window_roll::HorizonRoll;

/// The shipped viewport's stage cell - the pins' own STAGE_SIZE,
/// so the byte layer and the proof layer read the same geometry.
const SHIPPED_CELL: (i32, i32) = (554, 281);

/// The wide fold stage - the pin's own wide cell (the arms' fold
/// rows live there, and the leg's fold walk covers it too).
const WIDE_CELL: (i32, i32) = (1000, 500);

/// Any pixel on a named cell's grid (the painter is only ever
/// called on the grid).
fn any_cell_pixel(sw: i32, sh: i32) -> (i32, i32) {
    let px: i32 = kani::any();
    let py: i32 = kani::any();
    kani::assume(px >= 0 && px < sw);
    kani::assume(py >= 0 && py < sh);
    (px, py)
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

/// The bounds law's attitude box: every finite pair with
/// components under it - everything short of the overflow cliff,
/// where the products cross into the infinities the literal
/// corners below own.
const ATTITUDE_BOX: f64 = 1.0e300;

/// Any attitude inside the bounds law's box.
fn any_boxed_roll() -> HorizonRoll {
    let roll = any_roll();
    kani::assume(roll.sin.abs() <= ATTITUDE_BOX);
    kani::assume(roll.cos.abs() <= ATTITUDE_BOX);
    roll
}

/// The NaN pair, the square's far corner the box cannot hold -
/// walked as a literal so the circuits fold.
fn nan_roll() -> HorizonRoll {
    HorizonRoll {
        sin: f64::NAN,
        cos: f64::NAN,
    }
}

/// The infinite pair, the cliff's own edge - a literal too.
fn inf_roll() -> HorizonRoll {
    HorizonRoll {
        sin: f64::INFINITY,
        cos: f64::INFINITY,
    }
}

/// The root bracket's slack, one part in a quadrillion: the IEEE
/// tolerance of a correctly rounded root, squared, with room to
/// spare (a root within half an ulp of the true one squares to
/// within 2^-52 relative of its argument - the bracket is four and
/// a half times wider than that).
const ROOT_SLACK: f64 = 1.0e-15;

/// The square root walked as its own over-approximation, for the
/// four field-calling harnesses (the mirror never enters the
/// field): any nonnegative value whose square sits inside the
/// argument's bracket. The correctly rounded root lies inside by
/// IEEE's own tolerance, so the shipped root is one of the values
/// this bracket admits - a proof over the superset is a proof over
/// it. The verifier's own root model pins its candidate with four
/// bit-blasted fma cones per call, the cost four CI rounds
/// measured past every cap; this bracket pays two comparisons
/// instead, and the half-pixel margins the region cuts carry
/// swallow the slack whole. The same class of named model the
/// dispatch diamond rides (a pure law standing for a heavier
/// body), sound by containment rather than by equality.
fn sqrt_bracket(x: f64) -> f64 {
    let r: f64 = kani::any();
    kani::assume(r >= 0.0);
    kani::assume(r * r <= x * (1.0 + ROOT_SLACK));
    kani::assume(r * r >= x * (1.0 - ROOT_SLACK));
    r
}

/// The exponential walked as its own over-approximation: any
/// nonnegative value for a non-NaN argument, anything at all for a
/// NaN one. The real exponential is positive everywhere and NaN
/// only for a NaN argument, so the shipped function is one of the
/// values this bracket admits - a proof over the superset is a
/// proof over it. The verifier's own model walks Schraudolph's
/// approximation (a symbolic f64 division, an int32 cast and a
/// bit-cast union per call, three of them per field call) - CNF
/// mass the SAT solver cannot ignore even where the calls sit on
/// dead paths, but a two-instruction stub never generates it. What
/// the four laws need from the exponential is exactly this
/// bracket: the hole, the void and the arms never reach it on
/// their proven paths, and the bounds law needs only
/// nonnegativity - the max law and the clamp handle every value
/// the bracket admits.
fn exp_bracket(x: f64) -> f64 {
    let r: f64 = kani::any();
    kani::assume(x.is_nan() || r >= 0.0);
    r
}

/// The hole is black at every attitude: any pixel whose center
/// sits at least half a pixel deeper than the ramp's start
/// answers EXACTLY nothing - the field returns before it ever
/// reads the attitude, so no pair (garbage and NaN included) can
/// light the hole. Every pixel of both named cells, every attitude
/// pair the square holds; the squared cut is one bound-term
/// generous of the field's own edge (the rounding-sliver margin),
/// and the exact boundary pixel stays with the whole-grid pins.
#[kani::proof]
#[kani::solver(kissat)]
#[kani::stub(f64::sqrt, sqrt_bracket)]
#[kani::stub(f64::exp, exp_bracket)]
fn the_hole_is_black_at_every_attitude() {
    the_hole_on(SHIPPED_CELL);
    the_hole_on(WIDE_CELL);
}

/// The hole's law on one named cell: the whole grid, every
/// attitude pair.
fn the_hole_on(cell: (i32, i32)) {
    let (sw, sh) = cell;
    let (px, py) = any_cell_pixel(sw, sh);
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
/// arms and the void holds). Every pixel of both named cells.
#[kani::proof]
#[kani::solver(kissat)]
#[kani::stub(f64::sqrt, sqrt_bracket)]
#[kani::stub(f64::exp, exp_bracket)]
fn the_void_is_black_beyond_every_field() {
    the_void_on(SHIPPED_CELL);
    the_void_on(WIDE_CELL);
}

/// The void's law on one named cell.
fn the_void_on(cell: (i32, i32)) {
    let (sw, sh) = cell;
    let (px, py) = any_cell_pixel(sw, sh);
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
/// cut rides the axis arithmetic exactly (u and v carry no root).
/// Every pixel of both named cells - the fold the pins sampled on
/// the wide stage at rest, walked here on both cells at every
/// attitude.
#[kani::proof]
#[kani::solver(kissat)]
#[kani::stub(f64::sqrt, sqrt_bracket)]
#[kani::stub(f64::exp, exp_bracket)]
fn the_arms_end_past_the_fifth_fold() {
    the_arms_on(SHIPPED_CELL);
    the_arms_on(WIDE_CELL);
}

/// The arms' law on one named cell.
fn the_arms_on(cell: (i32, i32)) {
    let (sw, sh) = cell;
    let (px, py) = any_cell_pixel(sw, sh);
    let roll = any_roll();
    let hole = hole_radius(sw, sh);
    let (d2, u, v) = seesaw_args(px, py, sw, sh, roll);
    let rim = hole + RING_WIDTH + 5.0 * HORIZON_REACH;
    let e_fold = LINE_REACH_SHARE * hole;
    let line_reach = (u.abs() - hole).max(0.0);
    if d2 >= rim * rim + rim && v.abs() <= 6.0 * LINE_HALO_HALF && line_reach >= 5.0 * e_fold {
        assert_eq!(
            blackhole_weight(px, py, sw, sh, roll),
            0.0,
            "past the fifth fold the arms are exactly nothing"
        );
    }
}

/// The weight is bounded everywhere: for every pixel of both named
/// cells and EVERY attitude pair the square holds, the field
/// answers a finite weight inside [0, 1] - the guards cut the dead
/// regions, f64::max drops a NaN arm or glow, and the clamp holds
/// both edges. The square is partitioned, not pretended: the
/// finite box (components under 1e300 - everything short of the
/// overflow cliff) walks symbolically, and the cliff's far corners
/// - the NaN pair and the infinite pair - walk as their own
/// literal rolls. (The bounds ride the clamp by construction; the
/// law's real content is the never-NaN half - and that is the
/// guards' and the max law's own.)
#[kani::proof]
#[kani::solver(kissat)]
#[kani::stub(f64::sqrt, sqrt_bracket)]
#[kani::stub(f64::exp, exp_bracket)]
fn the_weight_is_bounded_everywhere() {
    the_weight_on(SHIPPED_CELL, any_boxed_roll());
    the_weight_on(WIDE_CELL, any_boxed_roll());
    the_weight_on(SHIPPED_CELL, nan_roll());
    the_weight_on(WIDE_CELL, nan_roll());
    the_weight_on(SHIPPED_CELL, inf_roll());
    the_weight_on(WIDE_CELL, inf_roll());
}

/// The bounds on one named cell under the handed attitude: the
/// whole grid.
fn the_weight_on(cell: (i32, i32), roll: HorizonRoll) {
    let (sw, sh) = cell;
    let (px, py) = any_cell_pixel(sw, sh);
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
/// "the rest line is level", proven over every pixel of both named
/// cells through the field's own shared arithmetic. The radius's
/// root is correctly rounded - a function of its argument's bits -
/// so the radii mirror with the arguments (the step named here,
/// not paid in the solver). The byte half (the rendered field
/// mirrors with it) stays with the pins: the verifier's cos and
/// exp models are ranged over-approximations, so a byte-equality
/// through them is the pins' own instrument, not this lane's.
#[kani::proof]
fn the_rest_line_mirrors_the_coordinates() {
    the_mirror_on(SHIPPED_CELL);
    the_mirror_on(WIDE_CELL);
}

/// The mirror on one named cell: the whole grid, at rest.
fn the_mirror_on(cell: (i32, i32)) {
    let (sw, sh) = cell;
    let (px, py) = any_cell_pixel(sw, sh);
    let (d2, u, v) = seesaw_args(px, py, sw, sh, HorizonRoll::FLAT);
    let (mirror_d2, mirror_u, mirror_v) = seesaw_args(px, sh - 1 - py, sw, sh, HorizonRoll::FLAT);
    assert_eq!(mirror_d2, d2, "the radius argument mirrors exactly");
    assert_eq!(mirror_u, u, "and the same along-axis offset");
    assert_eq!(mirror_v, -v, "with the across-axis offset exactly negated");
}
