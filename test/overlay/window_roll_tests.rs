// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The see-saw scheduler's pins (night-cybermaster-4): the choreography
//! the cosmostrix reference plays, carried whole - the rest line held
//! the longest, the eased sweeps at a fixed rate, the alternating sign,
//! the excursion menu inside its window, the hash-driven chain, the
//! step-size independence and the freeze's own half (a lane that never
//! ticks never moves).

use super::*;

/// Near-equality on an angle, radians.
fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-9
}

/// Drive a scheduler at 30 Hz for `seconds`, recording every attitude
/// it PARKS at (the moment a hold begins) with the hold's length.
fn parks(seesaw: &mut HorizonSeesaw, seconds: f64) -> Vec<(f64, f64)> {
    let mut out = Vec::new();
    let steps = (seconds * 30.0).round() as usize;
    let mut was_turning = seesaw.turning;
    for _ in 0..steps {
        seesaw.tick(1.0 / 30.0);
        if was_turning && !seesaw.turning {
            // The hold the landing armed, whole (the step's own
            // leftover is already spent out of `remaining`).
            out.push((seesaw.target, seesaw.segment_dur));
        }
        was_turning = seesaw.turning;
    }
    out
}

#[test]
fn a_fresh_schedule_introduces_the_rest_line() {
    let seesaw = HorizonSeesaw::new();
    assert_eq!(
        seesaw.angle(),
        0.0,
        "a fresh schedule stands at the rest line"
    );
    assert!(
        seesaw.frame().is_flat(),
        "the first frame is the flat rest line"
    );
    assert_eq!(
        seesaw.frame(),
        HorizonRoll::FLAT,
        "the flat snapshot is the rest line"
    );
    assert_eq!(
        HorizonRoll::default(),
        HorizonRoll::FLAT,
        "the default attitude is the rest line"
    );
    assert_eq!(HorizonSeesaw::default().angle(), 0.0);
    let quarter = HorizonRoll::from_angle(std::f64::consts::FRAC_PI_2);
    assert!((quarter.sin - 1.0).abs() < 1.0e-12 && quarter.cos.abs() < 1.0e-12);
    assert!(!quarter.is_flat(), "a tilted snapshot is not the rest line");
    // A lane that never ticks never moves: the frozen drag's half (the
    // tick is the schedule's only clock, and the frozen lane withholds it).
    let mut held = HorizonSeesaw::new();
    held.tick(FLAT_HOLD_S + 1.0);
    let mid_swing = held.angle();
    assert!(held.turning, "the first excursion is sweeping");
    held.tick(0.0);
    held.tick(-1.0);
    assert_eq!(held.angle(), mid_swing, "no time, no motion");
}

#[test]
fn the_rest_line_holds_its_flat_hold_then_sweeps_eased() {
    let mut seesaw = HorizonSeesaw::new();
    seesaw.tick(FLAT_HOLD_S - 0.001);
    assert_eq!(
        seesaw.angle(),
        0.0,
        "inside the flat hold the line stands still"
    );
    assert!(!seesaw.turning, "and no sweep has begun");
    seesaw.tick(0.001);
    assert!(
        seesaw.angle().abs() < 1.0e-9,
        "the sweep departs from the rest line: {}",
        seesaw.angle()
    );
    assert!(
        seesaw.turning,
        "the flat hold's end arms the first excursion"
    );
    // The first excursion is the schedule's own: seq 0's rung pick
    // lands on the menu's ceiling (60 degrees) and the first sign
    // lifts the RIGHT end (a negative angle - the left end drops).
    // The sweep runs at the fixed rate: 60 degrees in 60/180*pi /
    // 0.42 seconds.
    let rung = 60.0_f64.to_radians();
    assert!(
        near(seesaw.target, -rung),
        "the first excursion: {}",
        seesaw.target
    );
    let dur = rung / RATE_RAD_S;
    assert!(
        near(seesaw.segment_dur, dur),
        "the sweep's duration is the rate's own"
    );
    // The smoothstep: a quarter of the time moves a 0.15625 share of
    // the way (slow departure), half the time half the way, the whole
    // the whole (soft arrival) - never a linear slide.
    seesaw.tick(dur / 4.0);
    assert!(
        near(seesaw.angle(), -rung * 0.15625),
        "a quarter in: {}",
        seesaw.angle()
    );
    seesaw.tick(dur / 4.0);
    assert!(near(seesaw.angle(), -rung * 0.5), "half in: half the way");
    seesaw.tick(dur / 2.0);
    assert!(near(seesaw.angle(), -rung), "the sweep lands on its target");
    assert!(!seesaw.turning, "and holds there");
    assert!(near(seesaw.remaining, TILT_HOLD_S), "the tilted hold");
    seesaw.tick(TILT_HOLD_S - 0.5);
    assert!(
        near(seesaw.angle(), -rung),
        "the tilt holds its whole dwell"
    );
    seesaw.tick(0.5);
    assert!(seesaw.turning, "the dwell's end arms the next sweep");
}

#[test]
fn one_long_step_lands_where_many_small_ones_do() {
    let mut one = HorizonSeesaw::new();
    let mut many = HorizonSeesaw::new();
    one.tick(600.0);
    for _ in 0..60_000 {
        many.tick(0.01);
    }
    assert!(
        near(one.angle(), many.angle()),
        "ten minutes in one step and in sixty thousand: {} vs {}",
        one.angle(),
        many.angle()
    );
    assert_eq!(one.seq, many.seq, "the same decisions were made");
}

#[test]
fn the_schedule_alternates_signs_and_stays_inside_its_window() {
    let mut seesaw = HorizonSeesaw::new();
    let mut max_abs = 0.0_f64;
    for _ in 0..30 * 3_600 {
        seesaw.tick(1.0 / 30.0);
        max_abs = max_abs.max(seesaw.angle().abs());
        assert!(
            seesaw.angle().abs() < 70.0_f64.to_radians(),
            "no attitude inside the excluded near-vertical band: {}",
            seesaw.angle()
        );
    }
    let rungs: Vec<f64> = TILT_DEGS.iter().map(|d| d.to_radians()).collect();
    assert!(
        max_abs > 45.0_f64.to_radians(),
        "an hour reaches the steep rungs: {max_abs}"
    );
    assert!(
        max_abs <= 60.0_f64.to_radians() + 1.0e-9,
        "and never past the menu's ceiling"
    );

    let mut seesaw = HorizonSeesaw::new();
    let parked = parks(&mut seesaw, 3_600.0);
    assert!(
        parked.len() > 40,
        "an hour parks many times: {}",
        parked.len()
    );
    // Every parked attitude is the rest line or a menu rung, held for
    // its own dwell: the flat hold at rest (the longest single pose),
    // the tilt hold everywhere else.
    let mut last_sign = 0_i32;
    let mut flat_time = 0.0;
    let mut tilt_time = 0.0;
    let mut excursions = 0_usize;
    for &(angle, hold) in &parked {
        if angle.abs() < 1.0e-4 {
            assert!(
                near(hold, FLAT_HOLD_S),
                "the rest line holds the flat hold: {hold}"
            );
            flat_time += hold;
            continue;
        }
        assert!(
            rungs.iter().any(|r| near(*r, angle.abs())),
            "a parked tilt is a menu rung: {}",
            angle.to_degrees()
        );
        assert!(
            near(hold, TILT_HOLD_S),
            "a tilt holds the tilt hold: {hold}"
        );
        tilt_time += hold;
        excursions += 1;
        let sign = if angle > 0.0 { 1 } else { -1 };
        if last_sign != 0 {
            assert_ne!(sign, last_sign, "the sign alternates every excursion");
        }
        last_sign = sign;
    }
    assert!(
        flat_time > tilt_time / 2.0,
        "the rest line is the schedule's identity"
    );
    // The chain is real and the minority: of the excursions in an
    // hour, some chain straight into the next tilt (two excursions of
    // opposite sign with no rest line parked between them) and most
    // return to the rest line first.
    let mut chained = 0_usize;
    for pair in parked.windows(2) {
        let (a, b) = (pair[0].0, pair[1].0);
        if a.abs() >= 1.0e-4 && b.abs() >= 1.0e-4 {
            chained += 1;
        }
    }
    assert!(chained >= 1, "the lever wave chains through the rest line");
    let share = f64::from(chained as u32) / f64::from(excursions as u32);
    assert!(
        (0.15..=0.60).contains(&share),
        "the chain is the minority of the excursions: {chained}/{excursions}"
    );
}

#[test]
fn the_small_return_sweep_still_reads_as_motion() {
    // The rate alone would carry a 15-degree return to the rest line
    // in 0.62 s; the floor holds it to TURN_MIN_S so a small
    // correction never teleports. The widest swing the menu can
    // chain (60 degrees to -60 degrees through the rest line) stays
    // under the ceiling.
    assert!(
        15.0_f64.to_radians() / RATE_RAD_S < TURN_MIN_S,
        "the floor has work to do"
    );
    assert!(
        120.0_f64.to_radians() / RATE_RAD_S < TURN_MAX_S,
        "the widest chained swing resolves inside the ceiling"
    );
    assert!(
        (85.0_f64.to_radians() / RATE_RAD_S - 3.5).abs() < 0.1,
        "85 degrees in about 3.5 s"
    );
    let mut seesaw = HorizonSeesaw::new();
    // Walk until the shallow rung parks (the hash decides when).
    let mut guard = 0;
    while seesaw.turning || !near(seesaw.target.abs(), 15.0_f64.to_radians()) {
        seesaw.tick(1.0 / 30.0);
        guard += 1;
        assert!(
            guard < 30 * 3_600,
            "the 15-degree rung parks within the hour"
        );
    }
    seesaw.tick(TILT_HOLD_S);
    assert!(seesaw.turning, "the dwell's end arms the return");
    assert!(near(seesaw.target, 0.0), "the return targets the rest line");
    assert!(
        near(seesaw.segment_dur, TURN_MIN_S),
        "the return is floored at the minimum sweep"
    );
    // Ten milliseconds before the sweep's own end (read from the
    // schedule, so the step that armed it spends no hidden time).
    seesaw.tick(seesaw.remaining - 0.01);
    assert!(
        seesaw.turning && !near(seesaw.angle(), 0.0),
        "still sweeping just before the floor"
    );
    seesaw.tick(0.02);
    assert!(
        !seesaw.turning && near(seesaw.angle(), 0.0),
        "landed on the rest line"
    );
    assert!(
        near(seesaw.segment_dur, FLAT_HOLD_S),
        "the rest line holds the flat hold again"
    );
}

#[test]
fn the_schedule_is_the_same_on_every_run() {
    let mut a = HorizonSeesaw::new();
    let mut b = HorizonSeesaw::new();
    for step in 0..30 * 600 {
        a.tick(1.0 / 30.0);
        b.tick(1.0 / 30.0);
        assert_eq!(
            a.angle(),
            b.angle(),
            "step {step}: the hash drives the schedule, not a coin"
        );
    }
}
