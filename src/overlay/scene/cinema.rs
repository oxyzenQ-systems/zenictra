// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
//! The opening cinema's pure clocks — the black-hole birth's phases and the brand flash's ramp.

use super::*;

/// The seed: the dot fades in, the smallest point (120 ms).
pub const BIRTH_SEED_MS: u64 = 120;
/// The growth: the dot swells to its full radius (300 ms).
pub const BIRTH_GROW_MS: u64 = 300;
/// The blink: three pulses at full size (390 ms — three 130 ms
/// breaths).
pub const BIRTH_BLINK_MS: u64 = 390;
/// The collapse: the implosion-fade and the expanding shock ring
/// (250 ms — an implosion is fast, that is its language).
pub const BIRTH_COLLAPSE_MS: u64 = 250;
/// The emergence: every bubble drifts from the collapse's center
/// to its home, eased out, fading in (750 ms per bubble — the
/// slow settle the owner asked for).
pub const BIRTH_EMERGE_MS: u64 = 750;
/// One bubble's cascade delay — the index times this stagger.
pub const BIRTH_STAGGER_MS: u64 = 25;
// The whole welcome's budget: the CI resource contract's idle
// window opens ~2.6 s after the spawn (its sampler settles 2 s
// after the cold lane); the DEFAULT estate (the four a/b/c/d
// bubbles, night-cybermaster-7)
// must finish its welcome before that window opens, or the
// one-shot animation's frames bill into the idle CPU budget that
// is not theirs (the first CI run measured exactly that: 1.10%
// against the 1.0% contract). The default total lands at
// 120+300+390+250+750+25*4 = 1910 ms — the welcome ends before
// the measuring begins. A 50-bubble custom estate rides past it;
// the contract measures the default shape, and an owner who
// plants fifty reborn bubbles buys their own animation.
/// The birth's frame pace: 30 fps — the sequence is slow and
/// elegant by design, and the whole-scene repaint stays calm. The
/// adaptive law keeps this as the CAP (night-caffeine-3): the live
/// pace is max(this, the display's own interval), so a 60 Hz screen
/// rides the display's slower grid and the cinema never speeds past
/// its designed look on fast displays.
pub const BIRTH_FRAME_MS: u64 = 33;
/// The full sequence for `count` bubbles, ms — the Done boundary.
#[must_use]
pub fn birth_total_ms(count: usize) -> u64 {
    BIRTH_SEED_MS
        + BIRTH_GROW_MS
        + BIRTH_BLINK_MS
        + BIRTH_COLLAPSE_MS
        + BIRTH_EMERGE_MS
        + BIRTH_STAGGER_MS * count as u64
}

/// One phase of the birth sequence. Pure over the elapsed ms; the
/// paint and the tests read the same clock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BirthPhase {
    /// The dot fades in at the center — the smallest point.
    Seed,
    /// The dot grows to its full radius.
    Grow,
    /// Three pulses at full size.
    Blink,
    /// The implosion-fade: the dot collapses and the shock ring
    /// expands — "the burst is a collapse fade, not a destruction".
    Collapse,
    /// The bubbles drift from the center to their homes.
    Emerge,
    /// The sequence is over (or was skipped): the world stands.
    Done,
}

/// The phase at `elapsed` ms for a scene of `bubble_count` bubbles —
/// pure, the boundary belongs to the NEXT phase (Seed at 0, Grow at
/// exactly SEED, ..., Done at [`birth_total_ms`] — the last
/// bubble's stagger included).
#[must_use]
pub fn birth_phase(elapsed_ms: u64, bubble_count: usize) -> BirthPhase {
    if elapsed_ms < BIRTH_SEED_MS {
        BirthPhase::Seed
    } else if elapsed_ms < BIRTH_SEED_MS + BIRTH_GROW_MS {
        BirthPhase::Grow
    } else if elapsed_ms < BIRTH_SEED_MS + BIRTH_GROW_MS + BIRTH_BLINK_MS {
        BirthPhase::Blink
    } else if elapsed_ms < BIRTH_SEED_MS + BIRTH_GROW_MS + BIRTH_BLINK_MS + BIRTH_COLLAPSE_MS {
        BirthPhase::Collapse
    } else if elapsed_ms < birth_total_ms(bubble_count) {
        BirthPhase::Emerge
    } else {
        BirthPhase::Done
    }
}

/// The eased cubic-out (the "smooth slow settle" curve): fast away
/// from the start, gentle at the arrival — the drift's own law.
///
/// The polynomial rides explicit multiplications, never `powi`:
/// the endpoints must be EXACT BY CONSTRUCTION (0.0 at the start,
/// 1.0 at the arrival — the dot, the ring, the warp and the fade
/// all pin them), and `powi`'s evaluation is not a contract across
/// engines. The Miri paint lane caught the gap (night-cybergym-8):
/// the interpreter's `powi(1.0, 3)` reads 1.0000000000000004 — two
/// ulps high, because its exponent path rides `pow`, while the
/// host's lowering happens to multiply it out exactly — so the
/// eased ends were exact only by the codegen's luck. Horner's
/// `t * (3 - t * (3 - t))` is the same cubic, and every operation
/// in it is an exactly-defined IEEE product or difference: 0.0 and
/// 1.0 land bit-exact under every engine, and the collapse-to-
/// emergence handoff inherits the same guarantee (the ring's
/// radius at the boundary is `full_r + ease(0.0) * full_r * 3.0`).
#[must_use]
pub fn ease_out_cubic(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * (3.0 - t * (3.0 - t))
}

/// The symmetric ease-in-out cubic, 0..=1 — the brand flash's slow
/// half (a fade that starts gently and lands gently). Pure.
#[must_use]
pub fn ease_in_out_cubic(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        let u = 2.0 - 2.0 * t;
        1.0 - u * u * u / 2.0
    }
}

/// The dot's radius as a fraction of its full size, 0..=1 across
/// the seed and grow phases (eased); 1 from the blink onward. Pure.
#[must_use]
pub fn birth_dot_growth(elapsed_ms: u64) -> f64 {
    if elapsed_ms < BIRTH_SEED_MS {
        // The seed eases the dot in — from nothing to a fifth of
        // its size, so the first thing the eye meets is a POINT.
        let t = elapsed_ms as f64 / BIRTH_SEED_MS as f64;
        ease_out_cubic(t) * 0.2
    } else if elapsed_ms < BIRTH_SEED_MS + BIRTH_GROW_MS {
        let t = (elapsed_ms - BIRTH_SEED_MS) as f64 / BIRTH_GROW_MS as f64;
        0.2 + 0.8 * ease_out_cubic(t)
    } else {
        1.0
    }
}

/// The blink's brightness multiplier, 0..=1: three smooth pulses
/// across the blink phase (a full breath each — the dot "blinks"
/// as it reaches its peak, the owner's word). 1 outside the phase.
#[must_use]
pub fn birth_blink_alpha(elapsed_ms: u64) -> f64 {
    let start = BIRTH_SEED_MS + BIRTH_GROW_MS;
    if elapsed_ms < start || elapsed_ms >= start + BIRTH_BLINK_MS {
        return 1.0;
    }
    let t = (elapsed_ms - start) as f64 / BIRTH_BLINK_MS as f64;
    // Three cosine breaths, 0.15 deep at the trough — a pulse the
    // eye reads as a blink without ever losing the dot.
    0.85 + 0.15 * (t * std::f64::consts::TAU * 3.0).cos()
}

/// The collapse's shape at the phase's own `t` (0..=1 into the
/// collapse): the dot's remaining radius fraction, the dot's
/// remaining alpha, and the shock ring's radius fraction (0 at
/// the collapse's start, 1 at its end — the ring keeps expanding
/// through the emergence below). Pure.
#[must_use]
pub fn birth_collapse_shape(t: f64) -> (f64, f64, f64) {
    let t = t.clamp(0.0, 1.0);
    // The dot implodes fast and fades — the collapse, not a burst.
    // The radius is an explicit product for the same endpoint law
    // as the ease above: `(1 - t) * (1 - t)` is exactly 1.0 at the
    // phase's start and exactly 0.0 at its arrival under every
    // engine, where `powi`'s ends were only the codegen's luck.
    let radius = (1.0 - t) * (1.0 - t);
    let alpha = 1.0 - t;
    // The ring expands with its own ease — the shockwave the
    // collapse sends out, the only thing that GROWS here.
    let ring = ease_out_cubic(t);
    (radius, alpha, ring)
}

/// One bubble's emergence at `elapsed`, given its list index: the
/// eased 0..=1 travel from the collapse's center to its home (the
/// drift), and its 0..=1 fade-in multiplier. The stagger is the
/// cascade — index times [`BIRTH_STAGGER_MS`] — so the bubbles
/// arrive as a procession, never one wall. Pure.
#[must_use]
pub fn birth_emerge(elapsed_ms: u64, index: usize) -> (f64, f64) {
    let base = BIRTH_SEED_MS + BIRTH_GROW_MS + BIRTH_BLINK_MS + BIRTH_COLLAPSE_MS;
    let start = base + BIRTH_STAGGER_MS * index as u64;
    let t = (elapsed_ms.saturating_sub(start) as f64 / BIRTH_EMERGE_MS as f64).clamp(0.0, 1.0);
    let travel = ease_out_cubic(t);
    // The fade-in rides the first 40% of the travel — the bubble
    // is fully opaque while it still settles its last distance
    // (the slow move the owner asked for reads, not a ghost).
    let alpha = (t / 0.4).clamp(0.0, 1.0);
    (travel, alpha)
}

// ── the opening (night-cybergym-13, the owner's verdict) ──────────
//
// The four premium ambient modes the cybergym-11 ask engraved are
// retired: the owner's own reading was that they painted nothing
// ("no effect at all"), and the masterclass opening is the brand
// flash — `oxyzenQ-systems` at the canvas's center, only the Q in
// the brand purple, then the bubbles. The black-hole birth stays as
// the heritage door. Both are PAINT-ONLY: the input region, the
// hit-test, and every interaction lane read the HOME geometry
// whatever the paint does.

/// The brand flash's FALLBACK frame pace, ms (night-caffeine-3: the
/// live pace is the display's own frame interval — 120 Hz rides 8,
/// 240 Hz rides 4 — and this 60 Hz-grid value rides only when the
/// compositor's mode stays silent; the tests and the headless
/// seats).
pub const BRAND_FRAME_MS: u64 = 16;
/// The press motion's FALLBACK frame pace, ms (the adaptive law's
/// fallback, same shape as [`BRAND_FRAME_MS`] — while a key holds).
pub const MOTION_FRAME_MS: u64 = 16;

/// The floating window's close fade, ms (night-cybergym-12, the
/// consistency law): the close row folds the window with the same
/// elegant ramp the layer's own close rides on turn-off — the old
/// close was an instant fold while turn-off faded, and the owner
/// called the split out. PAINT-ONLY: the input region stays the
/// modal's whole output until the ramp lands.
pub const WINDOW_FADE_MS: u64 = 180;
/// The window fade's FALLBACK frame pace, ms (the adaptive law's
/// fallback, same shape as [`BRAND_FRAME_MS`] — a short smooth ramp).
pub const WINDOW_FADE_FRAME_MS: u64 = 16;

/// The window fade's alpha at `elapsed_ms` — 1.0 at the start, 0.0
/// at [`WINDOW_FADE_MS`] and beyond, an ease-out cubic between
/// (the same easing family the birth's emergence rides). Pure.
#[must_use]
pub fn window_fade_alpha(elapsed_ms: u64) -> f64 {
    if elapsed_ms >= WINDOW_FADE_MS {
        0.0
    } else {
        1.0 - ease_out_cubic(elapsed_ms as f64 / WINDOW_FADE_MS as f64)
    }
}

/// The hover lift, px (night-cafe-5, the owner's Option B pick):
/// the cell under the finger rises one pixel — the press law's
/// quiet sibling, the same vocabulary the press sink rides (the
/// sink is the press's TWO; the hover is the approach's ONE).
pub const HOVER_LIFT_PX: i32 = 1;

/// The hover's bevel brighten (night-cafe-5): the machined edge
/// catches a little more light under the finger — the plate reads
/// touched before it is pressed, the crystal cut's own answer.
pub const HOVER_BEVEL_LIFT: f64 = 0.12;

/// The touch lane's adoption law, pure (night-cybergym-12): the
/// FIRST finger on the overlay is adopted and drives its lanes; a
/// second finger while the adopted one stands changes nothing (one
/// overlay, one live pointer — the secondary fingers stay the apps'
/// own business); the adopted finger's lift frees the lane for the
/// next. The answer is the adopted id after the event.
#[must_use]
pub fn touch_adopt(current: Option<i32>, id: i32, down: bool) -> Option<i32> {
    if down {
        current.or(Some(id))
    } else if current == Some(id) {
        None
    } else {
        current
    }
}

/// The touch wire's lane rule, pure (night-frontier-Z15): one touch
/// event against the adoption book answers `(the book after, whether
/// the event reaches the shared button lane)`. A Down reaches the
/// lane exactly when it is the adopted finger's AFTER the adoption
/// — the first finger (the empty book) or the adopted finger's own
/// re-down; a second finger's Down changes nothing and reaches
/// nothing. An Up reaches the lane exactly when it was the adopted
/// finger's BEFORE the lift, and that lift frees the book; any other
/// Up leaves the book whole. The dispatch rides this one rule, so
/// the Kani lane quantifies over the product's own law (the reach
/// verdict over the whole id space), never over a copy of it.
#[must_use]
pub fn touch_lane(book: Option<i32>, id: i32, down: bool) -> (Option<i32>, bool) {
    if down {
        let after = touch_adopt(book, id, true);
        (after, after == Some(id))
    } else {
        (touch_adopt(book, id, false), book == Some(id))
    }
}

/// The echo law's verdict, pure (night-cybergym-17, the owner's
/// frozen-desktop report): while the pass-through window lives the
/// overlay's input region is EMPTY, so a LEFT Button(down) arriving
/// in the window is the scene's OWN synthetic press echoing home
/// (the compositor delivers the held button to its grab holder —
/// this surface armed the grab by replaying; the replay lane
/// injects the LEFT button only, so only a LEFT down can be the
/// echo). The verdict says DROP for exactly that shape; everything
/// else — the RIGHT button (the edit gesture's own wire, a real
/// hand mid-window), the window's Release, any event outside the
/// window — rides its own lane. Pinned pure so the suite names the
/// law without a seat (the first cut dropped EVERY down in the
/// window and the proof battery's three-right-click toggle died —
/// Row 2b caught it live).
#[must_use]
pub fn echo_verdict(pass_through: bool, is_left: bool, is_down: bool) -> bool {
    pass_through && is_left && is_down
}

/// The two echo nets in one verdict, pure (night-frontier-Z17): the
/// stamp net — the kernel's own reading of our write, matched
/// against the window the player recorded around its injection
/// ([`pass_through::echo_identity`], night-cybergym-18) — and the
/// flag net ([`echo_verdict`]) OR'ed exactly as the dispatch rides
/// them. A LEFT Button(down) is dropped when its stamp lies inside
/// the echo window OR the pass-through flag stands; the RIGHT button
/// and every release are never the echo's, whatever the books hold.
/// The dispatch rides this one law and the Kani lane
/// (kani_dispatch.rs, the whole-dispatch family) quantifies over it
/// whole-space, the wrap included.
#[must_use]
pub fn echo_drop(
    pass_through: bool,
    echo_window: Option<(u32, u32)>,
    is_left: bool,
    is_down: bool,
    stamp_ms: u32,
) -> bool {
    (is_left && is_down && pass_through::echo_identity(echo_window, stamp_ms))
        || echo_verdict(pass_through, is_left, is_down)
}

/// The modal's consume law, pure (night-frontier-Z17): the open
/// window consumes a button event exactly when the event lands
/// inside the window's own rects — an outside press falls through
/// to the lanes below (night-cybercryo-2's independence law) and the
/// window stays open where it is. The dispatch rides this one law
/// and the Kani lane quantifies over it whole-space: the reach of
/// every press to the bubble lanes reads the modal's door.
#[must_use]
pub fn modal_consumes(menu_open: bool, inside: bool) -> bool {
    menu_open && inside
}

/// The deferral law's hand-off, pure (night-cybergym-17's second
/// report, the kwin wedge): a real gesture that landed on a ring is
/// RECORDED, and the recording hands to the player's queue ONLY
/// when the real release closes it — never while the real button is
/// still held. The first cut injected the synthetic press the
/// moment the real press armed the replay: two button-downs on one
/// seat's pointer at once (the physical finger's own down plus the
/// virtual one) — a wire shape a human never produces, and kwin
/// wedged its seat's button accounting on exactly that shape (the
/// cursor froze mid-gesture, every click on the desktop stopped
/// answering; sway, the proof seat, tolerated it, so the batteries
/// read green while the owner's desktop read dead). The deferral
/// rides the synthetic gesture ONLY after the real release closed
/// it — the compositor sees two sequential clicks, never an
/// overlap. Pinned pure: the closed gesture hands its whole shape
/// (press, motions, the closing release); an open gesture hands
/// NOTHING (a swallowed gesture is discarded, never half-riding).
#[must_use]
pub fn deferred_handoff(buffer: &[PointerReplay], release_closed: bool) -> Vec<PointerReplay> {
    if release_closed {
        buffer.to_vec()
    } else {
        Vec::new()
    }
}

/// The cursor lane's shape verdict, pure (night-cybergym-15): the
/// law the Enter handler rides — record the enter's own serial, and
/// the finger shape request rides ONLY where the compositor bound
/// the manager (an honest non-holder keeps its own default cursor;
/// the serial book stays honest either way). The compositor
/// delivers Enter only where the input region covers — the bubbles'
/// rings, the console, the modal window — so entering IS hovering a
/// zenictra control, and the shape answer is the theme's own
/// pointing hand. Pure, so the suite pins the law without a seat.
#[must_use]
pub fn cursor_shape_verdict(device_bound: bool, enter_serial: u32) -> (u32, bool) {
    (enter_serial, device_bound)
}

/// The dynamic cursor law, pure (night-cafe-1, the owner's ask: the
/// hand is for a control under the pointer, the plain arrow for the
/// empty black). The window CLOSED, the input region IS the controls
/// (the rings, the console), so every Enter hovers one and the hand
/// is always right. The window OPEN, the whole output is the region
/// (the modal consumes every press), so the shape follows the
/// pointer: the hand only while it rests over one of the window's own
/// controls, the arrow everywhere else. Pinned pure so the suite
/// names the law without a seat.
#[must_use]
pub fn cursor_is_finger(window_open: bool, over_control: bool) -> bool {
    !window_open || over_control
}

/// The brand flash's timeline, pure (night-cybergym-13): the owner's
/// words — "it starts with a flash fade, then fades slowly until
/// gone, and the bubbles appear". A fast ease-in flash reaches full
/// presence at
/// [`BRAND_FLASH_MS`], holds until [`BRAND_HOLD_UNTIL_MS`], then eases
/// away slowly to nothing at [`BRAND_TOTAL_MS`] (the bubbles paint
/// from the very next frame). The alpha answer is 0.0 past the end.
#[must_use]
pub fn brand_alpha(elapsed_ms: u64) -> f64 {
    if elapsed_ms >= BRAND_TOTAL_MS {
        0.0
    } else if elapsed_ms < BRAND_FLASH_MS {
        ease_out_cubic(elapsed_ms as f64 / BRAND_FLASH_MS as f64)
    } else if elapsed_ms <= BRAND_HOLD_UNTIL_MS {
        1.0
    } else {
        let t = (elapsed_ms - BRAND_HOLD_UNTIL_MS) as f64
            / (BRAND_TOTAL_MS - BRAND_HOLD_UNTIL_MS) as f64;
        1.0 - ease_in_out_cubic(t.clamp(0.0, 1.0))
    }
}

/// The brand flash's flash-in, ms — the fast rise to full presence.
pub const BRAND_FLASH_MS: u64 = 180;
/// The brand flash's hold end, ms — the full-presence hold's bound.
pub const BRAND_HOLD_UNTIL_MS: u64 = 700;
/// The brand flash's whole sequence, ms — the slow fade's own bound.
pub const BRAND_TOTAL_MS: u64 = 2200;
/// The brand word's cap height, px — the owner's own figure ("it can
/// go up to 112px"): the glyph is 7 rows, so the scale is 16 at the
/// cap, less on a narrow canvas so the word always fits.
pub const BRAND_CAP_PX: i32 = 112;
/// The brand word itself — only the `Q` wears the brand purple.
pub const BRAND_WORD: &str = "oxyzenQ-systems";
/// The brand purple — the one accent the flash paints (the family's
/// own #A855F7, the same value the CLI styles ride).
pub const BRAND_PURPLE: Rgb = Rgb {
    r: 0xA8,
    g: 0x55,
    b: 0xF7,
};

// ── the oQs laser (night-cybercryo-21, the owner's new opening) ──────
//
// The oQs opening's laser-led twin: before the word's own ramp a
// dim violet neon beam drops from the canvas's top-center to its
// bottom, and only once it has landed does `oxyzenQ-systems`
// flash in exactly as the oQs opening paints it. The word's clock
// starts at the landing, so the whole sequence is the drop plus the
// brand flash's own timeline — nothing of the word's law changes.

/// The laser's drop, ms — the beam's head travels the canvas's
/// whole height over this window, accelerating under its own
/// weight (the ease-in quadratic: a slow leave, a fast landing).
pub const LASER_DROP_MS: u64 = 500;
/// The landed beam's afterglow, ms — the full-height line dims to
/// nothing over this window while the word flashes in beside it.
pub const LASER_AFTERGLOW_MS: u64 = 220;
/// The laser's violet neon — the brand purple's own hue, dimmed
/// (the owner's word: "violet neon purple, somewhat dim"): the beam's
/// body rides this color at a reduced alpha, the head brighter.
pub const LASER_PURPLE: Rgb = Rgb {
    r: 0x7C,
    g: 0x3A,
    b: 0xED,
};

/// The brand clock's whole length, ms — the plain oQs opening rides
/// [`BRAND_TOTAL_MS`] alone; the laser-led one prepends the drop.
/// Pure; the tick's end boundary reads this one answer.
#[must_use]
pub fn brand_total_ms(laser: bool) -> u64 {
    if laser {
        LASER_DROP_MS + BRAND_TOTAL_MS
    } else {
        BRAND_TOTAL_MS
    }
}

/// The laser's shape at `elapsed_ms` since the opening began, pure:
/// the beam head's row (0..=`height`, the top at the start, the
/// bottom at the landing and after it), the body's alpha, and the
/// head's alpha. The head parks on the bottom row once landed; the
/// body fades over the afterglow while the word flashes in; both
/// answers are 0.0 once the afterglow is spent.
#[must_use]
pub fn laser_shape(elapsed_ms: u64, height: i32) -> (i32, f64, f64) {
    let h = f64::from(height.max(1));
    if elapsed_ms < LASER_DROP_MS {
        // The ease-in quadratic: t * t, the beam's own weight.
        let t = elapsed_ms as f64 / LASER_DROP_MS as f64;
        return (((t * t * h).round() as i32).min(height), 0.55, 0.85);
    }
    let since = elapsed_ms - LASER_DROP_MS;
    if since < LASER_AFTERGLOW_MS {
        let t = since as f64 / LASER_AFTERGLOW_MS as f64;
        let fade = 1.0 - t * t;
        (height, 0.55 * fade, 0.85 * fade)
    } else {
        (height, 0.0, 0.0)
    }
}
