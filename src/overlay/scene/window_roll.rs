// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The event horizon's see-saw (night-cybermaster-4, the owner's
//! ask): the blackhole's ring never moves (a circle reads the same
//! at every attitude) - the event horizon's LINE does, the energy
//! leaning out of the ring. It pivots around the hole like a lever:
//! the flat horizontal rest line (the owner's "180 degrees") holds
//! the longest, then eased excursions tilt it - the left end up or
//! the right end up, the sign alternating every excursion - and hold
//! there, occasionally chaining through the rest line into the next
//! tilt without parking. The choreography is the cosmostrix black
//! hole's own (`sorgonemous_intrascals`, the scene the owner named as
//! the reference), carried whole: the same holds, the same rate, the
//! same excursion menu, hash-driven picks from the estate's own
//! splitmix64 finalizer (the reference's Knuth golden-ratio multiply
//! retired at night-cybermaster-4: CodeQL reads that constant family
//! as a hard-coded cryptographic value, and it never was one) - no
//! RNG, every run plays the same choreography and the tests pin it.
//!
//! The whole 70-110 degree near-vertical band stays excluded, as the
//! reference's own owner mandate rules it (those attitudes read
//! ugly): the menu tops out at 60 degrees and the "90 degrees" the
//! owner's ask names is the direction the lever swings toward, never
//! a pose it parks in.
//!
//! The cost, stated: the scheduler advances on the window's open
//! clock beside the rim's crests (one floating-point step per tick,
//! the sweep a smoothstep) and the angle is read ONCE per frame into
//! a [`HorizonRoll`] - the paint and the stage cache read the pair,
//! never the scheduler. A frozen drag (adaptive-oQs-v7) stands the
//! whole lane down with the rim's clock: the lever holds mid-swing
//! for the drag's life and resumes where it stood.

/// Hold at the flat rest line, seconds: the single longest pose - the
/// horizontal line is the blackhole's identity, every tilted pose a
/// vista (the reference's own number).
pub(crate) const FLAT_HOLD_S: f64 = 36.0;

/// Hold at a tilted excursion, seconds (the reference's own number).
pub(crate) const TILT_HOLD_S: f64 = 30.0;

/// The sweep's angular rate, radians per second: 0.42 carries an
/// 85-degree sweep in about 3.5 seconds - deliberate, never a snap.
pub(crate) const RATE_RAD_S: f64 = 0.42;

/// The shortest and the longest a sweep may take, seconds: a small
/// correction still reads as motion, and the widest chained swing
/// (120 degrees through the rest line) still resolves inside 5.5.
pub(crate) const TURN_MIN_S: f64 = 1.2;
pub(crate) const TURN_MAX_S: f64 = 5.5;

/// The excursion menu, degrees of tilt from the rest line: the pick
/// is hash-driven, the sign alternates. Sorted descending; the first
/// rung is the ceiling and the compile-time tie below keeps it under
/// the excluded band's 70-degree edge.
pub(crate) const TILT_DEGS: [f64; 5] = [60.0, 50.0, 45.0, 30.0, 15.0];

/// The chance, in percent, that a tilted excursion chains into the
/// next one instead of returning to the rest line first.
pub(crate) const CHAIN_PCT: u64 = 35;

// The menu's ceiling never reaches the excluded near-vertical band.
const _: () = assert!(TILT_DEGS[0] < 70.0);
const _: () = assert!(TILT_DEGS[TILT_DEGS.len() - 1] >= 15.0);

/// One frame's attitude: the sine and the cosine of the line's angle
/// from the rest line, evaluated once per frame and threaded through
/// the paint (the angle is rigid across the whole field within a
/// frame - one transcendental pair, never one per pixel). Positive
/// lifts the line's LEFT end and drops its right end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct HorizonRoll {
    pub(crate) sin: f64,
    pub(crate) cos: f64,
}

impl Default for HorizonRoll {
    /// The rest line: the horizontal attitude is the default look.
    fn default() -> Self {
        Self::FLAT
    }
}

impl HorizonRoll {
    /// The flat rest line: the horizontal attitude, the default look.
    pub(crate) const FLAT: Self = Self { sin: 0.0, cos: 1.0 };

    /// Snapshot an angle in radians.
    #[must_use]
    pub(crate) fn from_angle(rad: f64) -> Self {
        Self {
            sin: rad.sin(),
            cos: rad.cos(),
        }
    }

    /// True at the flat rest line.
    #[must_use]
    pub(crate) fn is_flat(self) -> bool {
        self.sin == 0.0 && self.cos == 1.0
    }
}

/// The see-saw scheduler: a deterministic state machine owning the
/// line's attitude. Zero is the rest line; a sweep eases between its
/// endpoints (slow departure, fast middle, soft arrival), a hold
/// counts down at an attitude, and the schedule's choices come from
/// a hash of the step counter so every run plays alike.
pub(crate) struct HorizonSeesaw {
    angle: f64,
    from: f64,
    target: f64,
    remaining: f64,
    segment_dur: f64,
    turning: bool,
    sign: f64,
    seq: u32,
}

impl Default for HorizonSeesaw {
    fn default() -> Self {
        Self::new()
    }
}

impl HorizonSeesaw {
    /// A fresh schedule: flat at the rest line, holding the flat
    /// hold - the line introduces itself horizontally before the
    /// first tilt.
    pub(crate) const fn new() -> Self {
        Self {
            angle: 0.0,
            from: 0.0,
            target: 0.0,
            remaining: FLAT_HOLD_S,
            segment_dur: FLAT_HOLD_S,
            turning: false,
            sign: 1.0,
            seq: 0,
        }
    }

    /// The live attitude, radians from the rest line.
    #[must_use]
    pub(crate) fn angle(&self) -> f64 {
        self.angle
    }

    /// This frame's attitude snapshot - the paint's only input.
    #[must_use]
    pub(crate) fn frame(&self) -> HorizonRoll {
        HorizonRoll::from_angle(self.angle)
    }

    /// Advance the schedule by `dt` wall seconds. A step that
    /// outlives its segment rolls the leftover into the next one, so
    /// a slow frame lands where many small ones would. A frozen lane
    /// never calls this: the lever holds mid-swing and resumes where
    /// it stood.
    pub(crate) fn tick(&mut self, dt_s: f64) {
        let mut leftover = dt_s;
        while leftover > 0.0 {
            if self.turning {
                let take = leftover.min(self.remaining.max(0.0));
                self.remaining -= take;
                leftover -= take;
                if self.remaining <= 0.0 {
                    // The sweep landed: hold at the target attitude.
                    self.angle = self.target;
                    self.turning = false;
                    self.remaining = self.hold_for(self.target);
                    self.segment_dur = self.remaining;
                } else {
                    // The eased sweep (smoothstep: a gravitational
                    // pivot, not a linear slide).
                    let p = (1.0 - self.remaining / self.segment_dur).clamp(0.0, 1.0);
                    let e = p * p * (3.0 - 2.0 * p);
                    self.angle = self.from + (self.target - self.from) * e;
                }
            } else {
                let take = leftover.min(self.remaining.max(0.0));
                self.remaining -= take;
                leftover -= take;
                if self.remaining <= 0.0 {
                    self.begin_turn();
                }
            }
        }
    }

    /// The hold at an attitude: the flat hold at the rest line, the
    /// tilt hold everywhere else.
    fn hold_for(&self, target: f64) -> f64 {
        if target.abs() < 1.0e-4 {
            FLAT_HOLD_S
        } else {
            TILT_HOLD_S
        }
    }

    /// Choose and arm the next sweep. From the rest line always an
    /// excursion; from an excursion usually back to the rest line,
    /// sometimes (the chain chance) straight into the next excursion
    /// with the sign flipped - the lever wave that sweeps through
    /// horizontal without parking.
    fn begin_turn(&mut self) {
        let at_rest = self.target.abs() < 1.0e-4;
        let chain = !at_rest && (schedule_pick(self.seq, 1) % 100) < CHAIN_PCT;
        let target = if at_rest || chain {
            self.sign = -self.sign;
            let degs = TILT_DEGS[(schedule_pick(self.seq, 2) % TILT_DEGS.len() as u64) as usize];
            self.sign * degs.to_radians()
        } else {
            0.0
        };
        let delta = (target - self.angle).abs();
        self.from = self.angle;
        self.target = target;
        self.segment_dur = (delta / RATE_RAD_S).clamp(TURN_MIN_S, TURN_MAX_S).max(0.05);
        self.remaining = self.segment_dur;
        self.turning = true;
        self.seq = self.seq.wrapping_add(1);
    }
}

/// The deterministic schedule pick: the estate's own splitmix64
/// finalizer over the step counter and the pick's lane packed as one
/// word - the same mixer the still-sky field reads (one hash family
/// across the estate), a well-mixed 64-bit value, deterministic for
/// every run, no RNG. Two lanes spread the magnitude pick and the
/// chain decision. (The reference's own trick was a Knuth
/// golden-ratio multiply; CodeQL reads that constant family as a
/// hard-coded cryptographic value, and it never was one - the
/// estate's mixer took its place, the choreography's shape
/// unchanged.)
fn schedule_pick(seq: u32, lane: u32) -> u64 {
    let mut z = ((seq as u64) << 32) | (lane as u64);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[cfg(test)]
#[path = "../../../test/overlay/window_roll_tests.rs"]
mod roll_tests;
