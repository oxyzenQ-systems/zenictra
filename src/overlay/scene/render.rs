// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
//! The frame renderer and the press-motion paint — the scene's one paint entry and its clocks.

use super::*;

/// One frame's worth of scene state, flat and pure: what
/// [`render_scene`] paints. The Wayland half builds this and hands
/// it over; the function never touches a proxy.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SceneStyle {
    /// The bubble shape (night-masterzen-2, oxyzenQ-77ADC): one of the
    /// seven shapes the set-master's style row offers — the paint's own
    /// law, the hit region's box-band law below stays
    /// shape-agnostic.
    pub shape: crate::settings::AdcStyle,
    /// The gradient's top color (the brand purple).
    pub gradient_start: Rgb,
    /// The gradient's bottom color (the grey).
    pub gradient_end: Rgb,
    /// The BUBBLES' alpha, 0.3..=1.0 (the 30% floor,
    /// night-cybergym-4; the bubble-only scope since
    /// night-cybercryo-21 — the owner's new rule: the fade row
    /// fades the bubbles alone; the set-master console, the
    /// floating window and the opening paint at full opacity
    /// whatever the row stands at, so a 0.3 fade dims the world
    /// and never the controls that tune it).
    pub opacity: f64,
    /// The bubble edge length, 12..=64 pixels.
    pub size: i32,
    /// True while the edit mode is up (the ring brightens).
    pub edit_mode: bool,
}

/// Paint the whole scene into one ARGB8888 (premultiplied) buffer:
/// every bubble at its pixel coordinates, transparent everywhere
/// else. Pure — the scene tests pin the pixels.
///
/// The bubbles are the config's own type: key, place, mode. `pressed`
/// names the keys currently held down (the visual feedback), `carried`
/// names the key mid-carry (the white ring), and `selected` names the
/// rebind lane's target (the green ring — it stays until another
/// bubble is selected, the empty scene is pressed, or the mode ends).
///
/// night-cybergym-8, the black-hole birth: while `chrome.birth`
/// carries a live elapsed, the world does not stand yet — the seed,
/// the growth, the blink, and the collapse paint the dot alone
/// (nothing else exists), and the emergence drifts every bubble from
/// the canvas's center to its home, fading in, the console with it.
/// The interaction law is untouched: the input region and the gate's
/// touch centers ride the HOME positions from the very first frame
/// (the birth is paint-only — a click or a gate key mid-sequence
/// SKIPS to the end; the muscle memory never waits).
// The frame is one flat value: eight fields of one scene, not a design
// smell (the paint twin below carries the same allowance).
#[allow(clippy::too_many_arguments)]
pub fn render_scene(
    pixels: &mut [u32],
    width: i32,
    height: i32,
    bubbles: &[crate::config::Bubble],
    pressed: &[crate::keys::Key],
    grabbed: Option<crate::keys::Key>,
    selected: Option<crate::keys::Key>,
    chrome: &Chrome,
    style: &SceneStyle,
) {
    // night-cybercryo-21, the fade's bubble-only scope: the chrome
    // (the console, the window, the opening's own ink) paints at
    // FULL opacity — the fade row is a bubble property, never a
    // scene property. One style value, built once per frame; the
    // bubbles keep reading `style` itself.
    let chrome_style = SceneStyle {
        opacity: 1.0,
        ..*style
    };
    if let Some(elapsed) = chrome.birth {
        match birth_phase(elapsed, bubbles.len()) {
            BirthPhase::Seed | BirthPhase::Grow | BirthPhase::Blink | BirthPhase::Collapse => {
                // The world does not exist yet: the dot alone.
                paint_birth(pixels, width, height, elapsed, &chrome_style);
                return;
            }
            BirthPhase::Emerge => {
                // The shock ring keeps expanding; the bubbles drift
                // home, fading in (the bubbles ride the fade row),
                // the console with them (at full opacity).
                paint_birth(pixels, width, height, elapsed, &chrome_style);
                for (index, bubble) in bubbles.iter().enumerate() {
                    let (travel, alpha) = birth_emerge(elapsed, index);
                    paint_bubble(
                        pixels,
                        width,
                        height,
                        bubble,
                        pressed,
                        grabbed,
                        selected,
                        style,
                        Some(birth_warp(width, height, bubble, style.size, travel, alpha)),
                        MotionPaint::STILL,
                    );
                }
                let (_, alpha) = birth_emerge(elapsed, bubbles.len());
                paint_console(pixels, width, height, chrome.console, &chrome_style, alpha);
                return;
            }
            BirthPhase::Done => {}
        }
    }
    // The brand flash (night-cybergym-13): the word alone owns the
    // canvas while it lives — nothing else paints, the bubbles arrive
    // on the very next frame after the fade lands.
    if let Some(elapsed) = chrome.brand {
        // The oQs laser (night-cybercryo-21): the beam leads the word
        // — it drops the canvas's center column first, and the word's
        // own clock starts only once the beam has landed (the owner's
        // "laser turun dari atas sampai bawah, lalu munculah nama").
        if chrome.brand_laser {
            paint_laser(pixels, width, height, elapsed);
            paint_brand(
                pixels,
                width,
                height,
                elapsed.saturating_sub(LASER_DROP_MS),
                &chrome_style,
            );
            return;
        }
        paint_brand(pixels, width, height, elapsed, &chrome_style);
        return;
    }
    // The farewell (night-cafe-3, the owner's ask: the opening
    // cinematic shows twice, start to turn-off): the oQs word alone
    // owns the canvas while the goodbye runs — nothing else paints,
    // the scene closes at the word's own bound (the tick's lane).
    // PAINT-ONLY like the openings before it: the input region is
    // the goodbye's own inertness (empty — the region law), never
    // the painted world.
    if let Some(elapsed) = chrome.farewell {
        paint_brand(pixels, width, height, elapsed, &chrome_style);
        return;
    }
    // The press motion (night-cybergym-13): every pressed bubble —
    // and every pressed window cell, through the window's own paint —
    // rides the ONE motion law the sheet names, synchronized on the
    // same clock. The home box never moves; only the paint does.
    let motion = MotionPaint::resolve(chrome.motion, chrome.motion_ms);
    for bubble in bubbles.iter() {
        paint_bubble(
            pixels, width, height, bubble, pressed, grabbed, selected, style, None, motion,
        );
        // The rings and the pool paint after the ink so the standing
        // pixels win the never-overwrite law. The counter ring and
        // the pool ride their own slots (night-cybergym-16): a
        // motion carries what it names, nothing paints what is None.
        if pressed.contains(&bubble.key) {
            if let Some(halo) = motion.halo {
                paint_motion_halo(pixels, width, height, bubble, style, halo);
            }
            if let Some(halo) = motion.halo2 {
                paint_motion_halo(pixels, width, height, bubble, style, halo);
            }
            if let Some(pool) = motion.pool {
                paint_motion_pool(pixels, width, height, bubble, style, pool);
            }
        }
    }
    // The chrome: the set-master console at its live parked place
    // (night-masterzen-3: wherever the owner dragged it) and the
    // oxyzenQ-77ADC window while it stands open (night-masterzen-3 —
    // ONE complete panel, centered, its own surface; since
    // night-cybercryo-2 the window's own keyboard rides INSIDE the
    // panel — the typed-entry strips retired whole).
    paint_console(pixels, width, height, chrome.console, &chrome_style, 1.0);
    if chrome.window.is_some() {
        // The window fade (night-cybergym-12): the close row's own
        // ramp — the panel's ink eases out to nothing before the menu
        // folds, the same elegant close the layer rides on turn-off.
        let window_alpha = chrome
            .window_closing_ms
            .map(window_fade_alpha)
            .unwrap_or(1.0);
        paint_window(pixels, width, height, chrome, &chrome_style, window_alpha);
    }
}

/// The emergence's warp for one bubble (night-cybergym-8): the
/// paint offset that lands the bubble `travel` (0..=1, eased) of
/// the way from the canvas's CENTER — the collapse's point — to
/// its home, with the fade-in multiplier. Pure.
#[must_use]
pub(super) fn birth_warp(
    width: i32,
    height: i32,
    bubble: &crate::config::Bubble,
    size: i32,
    travel: f64,
    alpha: f64,
) -> (i32, i32, f64) {
    // The centers: the home box's middle and the canvas's middle.
    let (home_cx, home_cy) = (bubble.x + size / 2, bubble.y + size / 2);
    let (mid_cx, mid_cy) = (width / 2, height / 2);
    let dx = ((mid_cx - home_cx) as f64 * (1.0 - travel)).round() as i32;
    let dy = ((mid_cy - home_cy) as f64 * (1.0 - travel)).round() as i32;
    (dx, dy, alpha)
}

/// The press motion's one resolved frame (night-cybergym-13): what a
/// pressed bubble and a pressed window cell paint at the sheet's
/// named motion and the clock's phase. Pure — the scene tests pin
/// each lane's numbers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MotionPaint {
    /// The vertical lift of the ink, px (negative = up). The home
    /// box never moves; only the paint does.
    pub lift: i32,
    /// The radius walk, px (the pulse's own lane).
    pub radius_delta: f64,
    /// The fill's brighten toward white, 0..=1.
    pub brighten: f64,
    /// The comet's orbiting highlight angle, radians (None while the
    /// motion has no orbit).
    pub orbit: Option<f64>,
    /// The ripple/aura ring: (radius delta from the bubble's half
    /// size, alpha 0..=1). None while the motion has no ring.
    pub halo: Option<(f64, f64)>,
    /// The counter-phase ring (night-cybergym-16, the doc's own
    /// promise made true): the SECOND ring the shimmer breathes —
    /// the halo swells while this one retracts, then they trade.
    /// None while the motion carries one ring only. The night-
    /// cybergym-14 doc promised "two thin aura rings in counter-
    /// phase" but the struct carried ONE slot — the owner's
    /// "nothing i see" was the gap between the words and the wire.
    pub halo2: Option<(f64, f64)>,
    /// The glow pool beneath the ink (night-cybergym-16, the
    /// liquid's own promise made true): (rows below the bubble's
    /// bottom edge, alpha 0..=1) — a soft horizontal glow that
    /// follows the sinking ink and thins as it sinks. None while
    /// the motion pools nothing.
    pub pool: Option<(f64, f64)>,
}

impl MotionPaint {
    /// The still frame — no lift, no ring, no orbit: what the birth's
    /// emergence and any unpressed paint ride.
    pub const STILL: Self = Self {
        lift: 0,
        radius_delta: 0.0,
        brighten: 0.0,
        orbit: None,
        halo: None,
        halo2: None,
        pool: None,
    };

    /// Resolve the named motion at the clock's `motion_ms`. Every
    /// lane loops on its own period, so a held key animates forever
    /// and the release lands home on the next frame.
    #[must_use]
    pub fn resolve(motion: crate::settings::AdcMotion, motion_ms: u64) -> Self {
        match motion {
            // The default — the scarce one: the bubble rises on a
            // slow cosine arc and settles ("rise and fall
            // when pressed"), wearing a soft aura that breathes with the
            // lift.
            crate::settings::AdcMotion::AuroraLift => {
                let t = (motion_ms % 900) as f64 / 900.0;
                let wave = 0.5 - 0.5 * (t * std::f64::consts::TAU).cos();
                Self {
                    lift: -(wave * 5.0).round() as i32,
                    radius_delta: 0.0,
                    brighten: 0.10 + 0.10 * wave,
                    orbit: None,
                    halo: Some((2.0 + 8.0 * wave, 0.30 * wave)),
                    halo2: None,
                    pool: None,
                }
            }
            // A thin ring expands from the pressed bubble and fades,
            // over and over while the key holds.
            crate::settings::AdcMotion::Ripple => {
                let t = (motion_ms % 700) as f64 / 700.0;
                Self {
                    lift: 0,
                    radius_delta: 0.0,
                    brighten: 0.12,
                    orbit: None,
                    halo: Some((3.0 + 26.0 * ease_out_cubic(t), 0.55 * (1.0 - t))),
                    halo2: None,
                    pool: None,
                }
            }
            // The heartbeat: the rim and the fill pulse on a
            // two-beat cycle.
            crate::settings::AdcMotion::Pulse => {
                let beat = (motion_ms % 800) as f64 / 800.0;
                let pulse = (beat * std::f64::consts::TAU).sin().abs().powi(3);
                Self {
                    lift: 0,
                    radius_delta: pulse,
                    brighten: 0.22 * pulse,
                    orbit: None,
                    halo: None,
                    halo2: None,
                    pool: None,
                }
            }
            // The comet: a bright highlight orbits the rim.
            crate::settings::AdcMotion::Comet => {
                let angle = (motion_ms % 1200) as f64 / 1200.0 * std::f64::consts::TAU;
                Self {
                    lift: 0,
                    radius_delta: 0.0,
                    brighten: 0.10,
                    orbit: Some(angle),
                    halo: None,
                    halo2: None,
                    pool: None,
                }
            }
            // The halo shimmer (night-cybergym-14): two aura rings
            // breathe around the pressed bubble in COUNTER-phase —
            // the halo swells while the inner ring retracts, then
            // they trade places, a slow double breath that never
            // rests. The pressed ink itself stays still and quietly
            // brightened: the rings ARE the motion.
            crate::settings::AdcMotion::OQs => {
                // night-cybergym-16, the promise made true: TWO rings
                // in counter-phase — the outer swells while the inner
                // retracts, then they trade places, a double breath
                // that never rests. The alphas live in the VISIBLE
                // band (0.26..0.58): the night-cybergym-14 single
                // ring rode 0.18..0.48 on a 1.5 px band and the
                // owner's eye read nothing.
                let t = (motion_ms % 1100) as f64 / 1100.0;
                let breath = 0.5 - 0.5 * (t * std::f64::consts::TAU).cos();
                Self {
                    lift: 0,
                    radius_delta: 0.0,
                    brighten: 0.10 + 0.10 * breath,
                    orbit: None,
                    halo: Some((1.5 + 10.5 * breath, 0.26 + 0.32 * breath)),
                    halo2: Some((12.0 - 10.5 * breath, 0.26 + 0.32 * (1.0 - breath))),
                    pool: None,
                }
            }
            // The liquid sink (night-cybergym-14): the pressed ink
            // eases DOWN and rises back — the mirrored arc of the
            // aurora lift, the owner's "naik turun" run in reverse —
            // while the aura pools beneath it and follows the sink
            // in counter-breath (the pool thins as the ink sinks,
            // thickens as it rises).
            crate::settings::AdcMotion::LiquidSink => {
                // night-cybergym-16, the promise made true: the ink
                // sinks DEEPER than the aurora's crest (7 px against
                // the lift's 5 — the mirror reads as a mirror), and
                // a real glow POOL rides beneath the box — it follows
                // the sinking ink down and thins as the ink lands on
                // it (the liquid law the night-cybergym-14 doc named
                // and the faint single ring never painted).
                let t = (motion_ms % 900) as f64 / 900.0;
                let wave = 0.5 - 0.5 * (t * std::f64::consts::TAU).cos();
                Self {
                    lift: (wave * 7.0).round() as i32,
                    radius_delta: 0.0,
                    brighten: 0.08 + 0.08 * wave,
                    orbit: None,
                    halo: Some((2.0 + 6.0 * (1.0 - wave), 0.20 * (1.0 - wave) + 0.06)),
                    halo2: None,
                    pool: Some((2.0 + 4.0 * wave, 0.18 + 0.30 * (1.0 - wave))),
                }
            }
        }
    }
}

/// The ripple/aura ring a motion paints around a pressed bubble
/// (night-cybergym-13): the ring's radius is the bubble's own half
/// size plus the resolved delta, so it always starts just outside the
/// standing ink whatever the bubble's size. PAINT-ONLY: the halo
/// never moves the hit box, and a pixel the bubble's own ink already
/// owns is never overwritten (the never-overwrite law every overlay
/// layer rides).
pub(super) fn paint_motion_halo(
    pixels: &mut [u32],
    width: i32,
    height: i32,
    bubble: &crate::config::Bubble,
    style: &SceneStyle,
    halo: (f64, f64),
) {
    let (delta, alpha) = halo;
    let radius = f64::from(style.size) / 2.0 + delta;
    if alpha <= 0.01 || radius <= 0.0 {
        return;
    }
    let center = (
        f64::from(bubble.x + style.size / 2),
        f64::from(bubble.y + style.size / 2),
    );
    let reach = radius + 2.0;
    let x0 = (center.0 - reach).floor().max(0.0) as i32;
    let x1 = (center.0 + reach).ceil().min(f64::from(width)) as i32;
    let y0 = (center.1 - reach).floor().max(0.0) as i32;
    let y1 = (center.1 + reach).ceil().min(f64::from(height)) as i32;
    let ink = oklab::mix(style.gradient_start, WHITE, 0.25);
    for py in y0..y1 {
        for px in x0..x1 {
            let dx = f64::from(px) + 0.5 - center.0;
            let dy = f64::from(py) + 0.5 - center.1;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist > radius || dist < radius - 1.5 {
                continue;
            }
            let index = (py * width + px) as usize;
            if index < pixels.len() && pixels[index] == 0 {
                pixels[index] = premultiplied(ink, style.opacity * alpha);
            }
        }
    }
}

/// The glow pool a motion paints BENEATH a pressed bubble
/// (night-cybergym-16, the liquid's own promise made true):
/// `pool` is (rows below the bubble's bottom edge, alpha 0..=1).
/// A soft horizontal glow — its top rides the given depth below
/// the box, its height a fifth of the bubble (never under 4 px),
/// its width the bubble's own reach — fading to nothing down its
/// own rows and toward its own ends. PAINT-ONLY: the pool never
/// moves the hit box, and a pixel any ink already owns is never
/// overwritten (the never-overwrite law). Pure.
pub(super) fn paint_motion_pool(
    pixels: &mut [u32],
    width: i32,
    height: i32,
    bubble: &crate::config::Bubble,
    style: &SceneStyle,
    pool: (f64, f64),
) {
    let (depth, alpha) = pool;
    if alpha <= 0.01 {
        return;
    }
    let size = style.size;
    let pool_h = (size / 5).max(4);
    let reach = (size / 2 + 2).max(1);
    let center_x = bubble.x + size / 2;
    let top = bubble.y + size + depth.round() as i32;
    let ink = oklab::mix(style.gradient_start, WHITE, 0.25);
    for py in top..(top + pool_h).min(height) {
        let row_t = (py - top) as f64 / f64::from(pool_h);
        let row_alpha = alpha * (1.0 - row_t);
        for px in (center_x - reach).max(0)..(center_x + reach).min(width) {
            let dx = (px - center_x).abs() as f64 / f64::from(reach);
            let px_alpha = row_alpha * (1.0 - dx * dx);
            if px_alpha <= 0.01 {
                continue;
            }
            let index = (py * width + px) as usize;
            if index < pixels.len() && pixels[index] == 0 {
                pixels[index] = premultiplied(ink, style.opacity * px_alpha);
            }
        }
    }
}
