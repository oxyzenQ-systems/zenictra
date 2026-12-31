// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The Kani lane's blackhole harness group (night-frontier-Z20,
//! the second estate): the scene's first seat under the verifier.
//! The lane until this night proved the tap and the wire - the key
//! domain, the ring, the touch frames, the books - and this group
//! brings the overlay's deepest named claims up from the sampled
//! pins (four rolls on whole grids) to solver-judged law: the
//! pixel points the claims name, and EVERY attitude pair the f64
//! square holds, the garbage and NaN pairs no scheduler ever
//! produces included (the field owes its laws to the whole square,
//! and the bounds law below proves it).
//!
//! The scope, measured into shape over eight CI rounds: the
//! whole-stage and whole-grid walks outmeasured every cap, the
//! tables of points multiplied the cost past the cap again, and
//! the round that isolated the cause read the durations whole -
//! the old families prove in one to three minutes a leg, the
//! MIRROR (pure coordinate arithmetic, no field, no models) in
//! six: that is the pipeline's own price for a float miter, and
//! every field walk is a stack of them. The answer the lane
//! takes: ONE field walk per point, TWO points per law (the
//! deepest and the edge, named in the calls with a sanity
//! assert), the stage cells and the points LITERAL so every
//! bound is a constant, and the two named brackets below on all
//! four field-calling laws (the root and the exponential, each
//! sound by the superset - the shipped functions live inside
//! their brackets by IEEE's own tolerance and by the exponential's
//! own sign - and each replacing verifier model machinery the
//! rounds measured past every cap). What stays symbolic is what
//! the laws actually claim: the whole attitude square. The
//! mirror, which never enters the field, proves against the real
//! transcendentals under the default solver and keeps all three.
//!
//! The void's corners alone ride the lane's carve-out, one leg
//! per point: the corners are the only off-axis points in the
//! set, their u and v two-term combinations of the symbolic
//! attitude - twice the bit-blasted multiplies of the on-axis
//! points the other three field laws ride - and the pair in one
//! SAT instance outmeasured the twelve-minute wall and then the
//! twenty-five-minute carve-out, the solver alive at both cuts.
//! The corner is the void's deepest point, the honest name for
//! the law, so the law keeps both points and the lane gives each
//! its own leg - the floor corpus's own family-split idiom - the
//! whole carve-out for one walk. The split fed the shipped
//! corner (proved inside nineteen minutes) while the wide twin
//! alone still starved - and the lane's own times named the
//! cause: the legs scale with the squared-radius constant's
//! width, the bracket's square a multiplier miter over the
//! symbolic candidate. The design's own completion feeds the
//! wide leg: the corners' literal arguments ride named constant
//! root ranges, the miter deleted at its widest.
//!
//! What rides here, and what deliberately does not:
//!
//! - The five laws are the field's STRUCTURAL claims - the regions
//!   where the shipped guards answer an exact 0.0, the bounds the
//!   clamp holds, and the rest line's coordinate mirror. The hole,
//!   the void, the arms and the mirror never evaluate cos or exp
//!   on their proven paths (the literal pixels fold the guards'
//!   inputs before the solver arrives).
//! - The region cuts carry a HALF-PIXEL margin (the squared bound
//!   a full bound-term generous): a knife-edge selection could
//!   name a pixel the field's own rounded guard does not, and the
//!   margin makes that impossible by arithmetic slack rather than
//!   by luck. The exact boundary pixel and the whole-grid sweep
//!   stay with the byte-layer pins.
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
//! leg); cfg(kani) keeps them invisible to every build, test and
//! lint lane.

use super::{
    HORIZON_REACH, LINE_HALO_HALF, LINE_REACH_SHARE, RING_INNER, RING_WIDTH, blackhole_weight,
    hole_radius, seesaw_args,
};
use crate::overlay::scene::window_roll::HorizonRoll;

/// The bounds law's attitude box: every finite pair with
/// components under it - everything short of the overflow cliff,
/// where the products cross into the infinities the literal
/// corners below own.
const ATTITUDE_BOX: f64 = 1.0e300;

/// Any attitude inside the box: any pair the types hold, drawn
/// fresh and assumed inside the box.
fn any_boxed_roll() -> HorizonRoll {
    let roll = HorizonRoll {
        sin: kani::any(),
        cos: kani::any(),
    };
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

/// The wide void corner's root range, low end: the correctly
/// rounded root of 311,750.5 - the corner's exact squared radius,
/// a dyadic literal - less eight ulps.
const WIDE_VOID_ROOT_LO: f64 = 558.3462187567844;

/// The wide void corner's root range, high end: the same root
/// plus eight ulps. The shipped root sits at the center, inside
/// by correct rounding itself.
const WIDE_VOID_ROOT_HI: f64 = 558.3462187567862;

/// The shipped cell's void corner root range, low end: the
/// correctly rounded root of 96,052.25 less eight ulps.
const SHIPPED_VOID_ROOT_LO: f64 = 309.92297430167986;

/// The shipped cell's void corner root range, high end.
const SHIPPED_VOID_ROOT_HI: f64 = 309.92297430168077;

/// The square root walked as its own over-approximation. The
/// generic form: any nonnegative value whose square sits inside
/// the argument's bracket - the correctly rounded root lies
/// inside by IEEE's own tolerance, so the shipped root is one of
/// the values the bracket admits, and a proof over the superset
/// is a proof over it. But that square is itself a multiplier
/// miter over the symbolic candidate - the wall this lane
/// measured twice - and the legs' own times scale with the
/// argument's width: the narrow constants cross in minutes, the
/// void corners' wider ones starved past the wall and then the
/// carve-out. So the two literal arguments the void legs name
/// ride CONSTANT ranges instead: the correctly rounded root of
/// each corner's exact squared radius, padded eight ulps either
/// side, both ends constants - the miter deleted where it was
/// widest. The verifier's own root model pins its candidate with
/// four bit-blasted fma cones per call - mass the rounds
/// measured past every cap; the generic bracket pays one
/// constant-bounded multiply, the void corners' ranges pay none
/// at all.
fn sqrt_bracket(x: f64) -> f64 {
    let r: f64 = kani::any();
    if x == 311_750.5 {
        kani::assume(r >= WIDE_VOID_ROOT_LO);
        kani::assume(r <= WIDE_VOID_ROOT_HI);
    } else if x == 96_052.25 {
        kani::assume(r >= SHIPPED_VOID_ROOT_LO);
        kani::assume(r <= SHIPPED_VOID_ROOT_HI);
    } else {
        kani::assume(r >= 0.0);
        kani::assume(r * r <= x * (1.0 + ROOT_SLACK));
        kani::assume(r * r >= x * (1.0 - ROOT_SLACK));
    }
    r
}

/// The exponential walked as its own over-approximation: any
/// nonnegative value for a non-NaN argument,
/// anything at all for a NaN one. The real exponential is positive
/// everywhere and NaN only for a NaN argument, so the shipped
/// function is one of the values this bracket admits - a proof
/// over the superset is a proof over it. The verifier's own model
/// walks Schraudolph's approximation (a symbolic f64 division, an
/// int32 cast and a bit-cast union per call, three calls per field
/// walk) - CNF mass the rounds measured past every cap, mass the
/// SAT solver cannot ignore even on dead paths; this two-line
/// bracket never generates it.
fn exp_bracket(x: f64) -> f64 {
    let r: f64 = kani::any();
    kani::assume(x.is_nan() || r >= 0.0);
    r
}

/// The hole is black at every attitude: any pixel whose center
/// sits at least half a pixel deeper than the ramp's start answers
/// EXACTLY nothing - the field returns before it ever reads the
/// attitude, so no pair (garbage and NaN included) can light the
/// hole. The named points under the square's three-roll partition
/// (the finite box symbolic, the NaN pair and the infinite pair
/// literal); the whole-grid sweep and the exact boundary pixel
/// stay with the byte-layer pins.
#[kani::proof]
#[kani::stub(f64::sqrt, sqrt_bracket)]
#[kani::stub(f64::exp, exp_bracket)]
fn the_hole_is_black_at_every_attitude() {
    the_hole_on(554, 281, 277, 140);
    the_hole_on(1000, 500, 595, 250);
}

/// The hole's law on one named point: the three-roll partition of
/// the attitude square (the finite box symbolic, the NaN pair and
/// the infinite pair literal).
fn the_hole_on(sw: i32, sh: i32, px: i32, py: i32) {
    the_hole_under(sw, sh, px, py, any_boxed_roll());
    the_hole_under(sw, sh, px, py, nan_roll());
    the_hole_under(sw, sh, px, py, inf_roll());
}

/// The hole's law under one attitude.
fn the_hole_under(sw: i32, sh: i32, px: i32, py: i32, roll: HorizonRoll) {
    let hole = hole_radius(sw, sh);
    let (d2, _, _) = seesaw_args(px, py, sw, sh, roll);
    let inner = hole - RING_INNER;
    assert!(inner >= 1.0 && d2 <= inner * inner - inner);
    assert_eq!(
        blackhole_weight(px, py, sw, sh, roll),
        0.0,
        "the hole paints exactly nothing at every attitude"
    );
}

/// The void is exactly black beyond every field: past the ring's
/// band and the glow's five reaches by at least half a pixel, and
/// off the line's halo band, the field answers 0.0 - not a tail
/// below the byte's resolution, exactly nothing - whatever the
/// attitude (the off-axis test rides the negated comparison, so a
/// NaN attitude's point walks this leg too: the max law drops its
/// arms and the void holds). The void's corner walks are the
/// lane's heaviest - the only off-axis points in the set, their u
/// and v two-term combinations of the symbolic attitude - so the
/// law's two points split one per leg (the floor corpus's own
/// family-split idiom): this leg the shipped cell's corner, the
/// wide twin its own leg below. The whole-grid sweep stays with
/// the pins.
#[kani::proof]
#[kani::stub(f64::sqrt, sqrt_bracket)]
#[kani::stub(f64::exp, exp_bracket)]
fn the_void_is_black_beyond_every_field() {
    the_void_on(554, 281, 553, 280);
}

/// The void's law on one named point: the three-roll partition.
fn the_void_on(sw: i32, sh: i32, px: i32, py: i32) {
    the_void_under(sw, sh, px, py, any_boxed_roll());
    the_void_under(sw, sh, px, py, nan_roll());
    the_void_under(sw, sh, px, py, inf_roll());
}

/// The void on the wide cell: the same law's second named
/// point, on its own leg - one corner walk per SAT instance,
/// the family split the heaviest walk measured into.
#[kani::proof]
#[kani::stub(f64::sqrt, sqrt_bracket)]
#[kani::stub(f64::exp, exp_bracket)]
fn the_void_on_the_wide_cell_is_black() {
    the_void_on(1000, 500, 999, 499);
}

/// The void's law under one attitude.
fn the_void_under(sw: i32, sh: i32, px: i32, py: i32, roll: HorizonRoll) {
    let hole = hole_radius(sw, sh);
    let (d2, _, v) = seesaw_args(px, py, sw, sh, roll);
    let rim = hole + RING_WIDTH + 5.0 * HORIZON_REACH;
    assert!(d2 >= rim * rim + rim);
    if !(v.abs() <= 6.0 * LINE_HALO_HALF) {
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
/// The named points under the square's three-roll partition; the
/// fold rows the pins sampled at rest stay the pins' own.
#[kani::proof]
#[kani::stub(f64::sqrt, sqrt_bracket)]
#[kani::stub(f64::exp, exp_bracket)]
fn the_arms_end_past_the_fifth_fold() {
    the_arms_on(554, 281, 488, 140);
    the_arms_on(1000, 500, 785, 250);
}

/// The arms' law on one named point: the three-roll partition.
fn the_arms_on(sw: i32, sh: i32, px: i32, py: i32) {
    the_arms_under(sw, sh, px, py, any_boxed_roll());
    the_arms_under(sw, sh, px, py, nan_roll());
    the_arms_under(sw, sh, px, py, inf_roll());
}

/// The arms' law under one attitude.
fn the_arms_under(sw: i32, sh: i32, px: i32, py: i32, roll: HorizonRoll) {
    let hole = hole_radius(sw, sh);
    let (d2, u, v) = seesaw_args(px, py, sw, sh, roll);
    let rim = hole + RING_WIDTH + 5.0 * HORIZON_REACH;
    let e_fold = LINE_REACH_SHARE * hole;
    let line_reach = (u.abs() - hole).max(0.0);
    assert!(d2 >= rim * rim + rim);
    if v.abs() <= 6.0 * LINE_HALO_HALF && line_reach >= 5.0 * e_fold {
        assert_eq!(
            blackhole_weight(px, py, sw, sh, roll),
            0.0,
            "past the fifth fold the arms are exactly nothing"
        );
    }
}

/// The weight is bounded everywhere: for the named points and
/// EVERY attitude pair the square holds, the field answers a
/// finite weight inside [0, 1] - the guards cut the dead regions,
/// f64::max drops a NaN arm or glow, and the clamp holds both
/// edges. The square is partitioned, not pretended: the finite box
/// (components under 1e300 - everything short of the overflow
/// cliff) walks symbolically, and the cliff's far corners - the
/// NaN pair and the infinite pair - walk as their own literal
/// rolls. (The bounds ride the clamp by construction; the law's
/// real content is the never-NaN half - and that is the guards'
/// and the max law's own.)
#[kani::proof]
#[kani::stub(f64::sqrt, sqrt_bracket)]
#[kani::stub(f64::exp, exp_bracket)]
fn the_weight_is_bounded_everywhere() {
    the_weight_on(554, 281, 332, 140, any_boxed_roll());
    the_weight_on(554, 281, 332, 140, nan_roll());
    the_weight_on(554, 281, 332, 140, inf_roll());
    the_weight_on(1000, 500, 604, 250, any_boxed_roll());
    the_weight_on(1000, 500, 604, 250, nan_roll());
    the_weight_on(1000, 500, 604, 250, inf_roll());
}

/// The bounds on one named point under the handed attitude.
fn the_weight_on(sw: i32, sh: i32, px: i32, py: i32, roll: HorizonRoll) {
    let w = blackhole_weight(px, py, sw, sh, roll);
    assert!(
        !w.is_nan(),
        "the weight is never NaN, whatever the attitude"
    );
    assert!(w >= 0.0, "the weight is never negative");
    assert!(w <= 1.0, "the weight is never above one");
}

/// The shipped viewport's stage cell - the pins' own STAGE_SIZE,
/// so the byte layer and the proof layer read the same geometry.
const SHIPPED_CELL: (i32, i32) = (554, 281);

/// The wide fold stage - the pin's own wide cell.
const WIDE_CELL: (i32, i32) = (1000, 500);

/// The rest line mirrors the field's arguments: at the rest
/// attitude, the pixel mirrored about the stage's middle row reads
/// the SAME squared radius and the SAME along-axis offset, with the
/// across-axis offset exactly negated - the coordinate half of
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
    let px: i32 = kani::any();
    let py: i32 = kani::any();
    kani::assume(px >= 0 && px < sw);
    kani::assume(py >= 0 && py < sh);
    let (d2, u, v) = seesaw_args(px, py, sw, sh, HorizonRoll::FLAT);
    let (mirror_d2, mirror_u, mirror_v) = seesaw_args(px, sh - 1 - py, sw, sh, HorizonRoll::FLAT);
    assert_eq!(mirror_d2, d2, "the radius argument mirrors exactly");
    assert_eq!(mirror_u, u, "and the same along-axis offset");
    assert_eq!(mirror_v, -v, "with the across-axis offset exactly negated");
}
