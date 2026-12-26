// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The overlay scene — every configured bubble on ONE layer-shell
//! surface: the product renderer the M2 player drives.
//!
//! The protocol flow (the layer-shell law, the [`super::bubble`]
//! shape grown to the owner's spec):
//!
//! 1. bind `wl_compositor`, `wl_shm`, `zwlr_layer_shell_v1` (and
//!    `wl_seat` when the session advertises one — the edit mode's
//!    pointer lane rides it);
//! 2. create the surface, give it an EMPTY input region — play mode
//!    is click-through by construction (the owner's first law: the
//!    bubbles must never steal a game click);
//! 3. `get_layer_surface` on the Top layer, anchored to ALL four
//!    edges with `set_size(0, 0)` — the compositor answers with the
//!    output's full size, which is both the scene's canvas and the
//!    virtual pointer's aim domain;
//! 4. render every configured bubble from the config at its pixel
//!    coordinates — the purple gradient (the brand), the shared
//!    opacity, the letter in the middle;
//! 5. repaint on state changes (presses, carries, edit flips); the
//!    idle frame costs nothing (the buffer only rewrites on change,
//!    and the player's poll loop is the only driver).
//!
//! This module knows nothing about eBPF, persistence, or the
//! injection lane. The edit-mode pointer lane hands completed carries
//! out as drops — `(key, x, y)` tuples the caller persists.

use std::collections::BTreeSet;
use std::os::fd::{AsFd as _, AsRawFd as _, BorrowedFd, FromRawFd as _, OwnedFd};

use wayland_client::globals::{GlobalList, GlobalListContents, registry_queue_init};
use wayland_client::protocol::{
    wl_buffer, wl_compositor, wl_pointer, wl_region, wl_registry, wl_seat, wl_shm, wl_shm_pool,
    wl_surface, wl_touch,
};
use wayland_client::{Connection, Dispatch, EventQueue, Proxy, QueueHandle};

/// Every classified failure of the overlay lane. `Disconnected` is
/// the display-server-gone verdict the player treats as a shutdown
/// signal; the rest are setup failures.
#[derive(Debug)]
pub enum BubbleError {
    /// No Wayland compositor on the other end of WAYLAND_DISPLAY.
    NoCompositor(String),
    /// The compositor does not advertise a required global.
    MissingGlobal {
        /// The interface name, exactly as the registry prints it.
        name: &'static str,
    },
    /// The compositor closed the layer surface.
    Closed,
    /// The display-server connection broke (or a protocol error).
    Disconnected(String),
}

impl core::fmt::Display for BubbleError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            BubbleError::NoCompositor(detail) => write!(
                f,
                "no Wayland compositor is reachable ({detail}) — is this a Wayland session \
                 (WAYLAND_DISPLAY set, KDE Plasma)?"
            ),
            BubbleError::MissingGlobal { name } => write!(
                f,
                "the compositor does not advertise {name} — the bubbles cannot live there"
            ),
            BubbleError::Closed => {
                write!(f, "the compositor closed the layer surface")
            }
            BubbleError::Disconnected(detail) => {
                write!(f, "the display-server connection broke: {detail}")
            }
        }
    }
}

impl std::error::Error for BubbleError {}

use super::font;
use super::pass_through;
use crate::config::{Config, Rgb};
use crate::inject::{BTN_LEFT, BTN_RIGHT};

/// The letter ink: near-white (alpha applied at paint time).
const LETTER_INK: Rgb = Rgb {
    r: 0xF2,
    g: 0xF4,
    b: 0xF8,
};

/// The black the play-mode ring darkens toward, and the white the
/// pressed fill brightens toward — the two blend poles the renderer
/// walks.
const BLACK: Rgb = Rgb {
    r: 0x00,
    g: 0x00,
    b: 0x00,
};
const WHITE: Rgb = Rgb {
    r: 0xFF,
    g: 0xFF,
    b: 0xFF,
};

/// The window's engraved border: grey, PERMANENT by design
/// (night-cybergym-3, the owner's law: "the border is always
/// permanent, grey — if the user changes the theme or a custom
/// color it has no effect, deliberate by design"). A constant, not
/// a style field: no theme and no custom color can ever reach it.
const WINDOW_BORDER_GREY: Rgb = Rgb {
    r: 0x80,
    g: 0x80,
    b: 0x80,
};

/// The header band's deep grey (night-cybergym-7, the owner's
/// ask: "di headernya backgroundnya dari grey ganti menjadi deep
/// grey agak gelap/dimmed sedikit"): the border grey walked 40%
/// of the way to black — the grip strip's own face, dimmed a touch
/// under the rim it rides. A constant like the rim's: no theme and
/// no custom color ever reaches it.
const WINDOW_HEADER_GREY: Rgb = Rgb {
    r: 0x4C,
    g: 0x4C,
    b: 0x4C,
};

/// The refusal blink's yellow (night-cybergym-7, the owner's
/// two-color law: "change-key-to blinks yellow when already taken,
/// red when invalid"): the taken-key field blinks this muted
/// brass yellow, SOLID, dark ink. night-cybergym-11: the exit
/// verbs' own tone lane retired (the owner's verdict: "the
/// closed button and turn-off-zenictra must now follow the theme's
/// style, so remove the red and yellow styles") —
/// this pair now serves the edit form's refusal blink alone.
const BLINK_YELLOW: Rgb = Rgb {
    r: 0xB8,
    g: 0x99,
    b: 0x2A,
};

/// The refusal blink's red (the same two-color law): the
/// invalid-input field blinks this deep dimmed red, solid, dark
/// ink. The button tones are gone; the blink keeps its own pair.
const BLINK_RED: Rgb = Rgb {
    r: 0x9E,
    g: 0x2A,
    b: 0x26,
};

/// The dim law's ink: the LETTER ink walked halfway to black — a
/// dead button's word reads at half light, its box stays solid.
fn dim_ink() -> Rgb {
    LETTER_INK.lerp(BLACK, 0.5)
}

// ── the theme-unified footer verbs (night-cybergym-11) ────────────
//
// The owner's verdict, verbatim: "the closed button and
// turn-off-zenictra must now follow the theme's style, so remove
// the red and yellow styles — in my view they are out of sync and
// inconsistent" — the exit verbs wore their own dimmed
// red and yellow since night-cybergym-4, and the owner retired the
// split: close and turn-off-zenictra paint the THEME gradient like
// every other row, the engraved tone lane deleted whole. The
// refusal blink keeps its own red/yellow pair (a field's verdict
// color, not a button style).

/// How far a pressed cell or bubble sinks, px (the premium press
/// feel, night-cybergym-3: "when I touch it it sinks a little
/// and then comes back" — the touch moves it down a touch, the release
/// restores it).
pub const PRESS_SINK_PX: i32 = 2;

/// The window drag's repaint pace (night-cybergym-4, the "kesetrum"
/// fix): the coalescing's time gate — one full-scene repaint per
/// ~16 ms while the header grip is held, the Frame event flushing
/// the batch's final position. Compositor-independent (a seat too
/// old for Frame events still rides the pace alone).
const WINDOW_DRAG_PACE: std::time::Duration = std::time::Duration::from_millis(16);

/// The selection ring: green. A single press on a bubble selects it
/// (the rebind lane's target); the ring is the only indicator, so it
/// must differ from every other ring the scene paints — the play
/// dark, the edit bright, the carry white — and from the brand
/// purple the fill wears (the owner's night-masterclass-4 ask: the
/// edit signal is green, done/normal stays the purple brand).
const SELECTION_GREEN: Rgb = Rgb {
    r: 0x22,
    g: 0xC5,
    b: 0x5E,
};

// ── the black-hole birth (night-cybergym-8, the owner's ask) ────────
//
// The owner's vision, verbatim: "when I run zenictra on a dot
// appears at the screen center, then suddenly grows while blinking;
// the burst is not a destruction but a collapse fade, and then the
// zenictra bubbles appear with an elegant smooth slow move" —
// a dot at the center, it
// grows, it blinks, the "explosion" is a collapse-fade (not
// destruction), then the bubbles emerge with an elegant slow
// drift. The timeline below is the whole sequence, a PURE function
// of the elapsed milliseconds; the paint reads it, the player's
// poll rides it as its wake clock, and ANY input (a click, a gate
// key, the edit gesture) SKIPS to the end — the birth is a
// welcome, never a wait the muscle memory pays for.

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
// after the cold lane); the DEFAULT estate (four arrow bubbles)
// must finish its welcome before that window opens, or the
// one-shot animation's frames bill into the idle CPU budget that
// is not theirs (the first CI run measured exactly that: 1.10%
// against the 1.0% contract). The default total lands at
// 120+300+390+250+750+25*4 = 1910 ms — the welcome ends before
// the measuring begins. A 50-bubble custom estate rides past it;
// the contract measures the default shape, and an owner who
// plants fifty reborn bubbles buys their own animation.
/// The birth's frame pace: 30 fps — the sequence is slow and
/// elegant by design, and the whole-scene repaint stays calm.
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

/// The brand flash's frame pace, ms (~60 fps — the flash's own ramp).
pub const BRAND_FRAME_MS: u64 = 16;
/// The press motion's frame pace, ms (~60 fps while a key holds).
pub const MOTION_FRAME_MS: u64 = 16;

/// The floating window's close fade, ms (night-cybergym-12, the
/// consistency law): the close row folds the window with the same
/// elegant ramp the layer's own close rides on turn-off — the old
/// close was an instant fold while turn-off faded, and the owner
/// called the split out. PAINT-ONLY: the input region stays the
/// modal's whole output until the ramp lands.
pub const WINDOW_FADE_MS: u64 = 180;
/// The window fade's frame pace, ms (~60 fps — a short smooth ramp).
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

/// The brand flash's timeline, pure (night-cybergym-13): the owner's
/// words — "startnya fade flash lalu fade slow sampai gone dan
/// munculah bubbles". A fast ease-in flash reaches full presence at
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
/// The brand word's cap height, px — the owner's own figure ("bisa
/// sampai 112px"): the glyph is 7 rows, so the scale is 16 at the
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
    /// The whole-scene alpha, 0.3..=1.0 (the 30% floor,
    /// night-cybergym-4).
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
    if let Some(elapsed) = chrome.birth {
        match birth_phase(elapsed, bubbles.len()) {
            BirthPhase::Seed | BirthPhase::Grow | BirthPhase::Blink | BirthPhase::Collapse => {
                // The world does not exist yet: the dot alone.
                paint_birth(pixels, width, height, elapsed, style);
                return;
            }
            BirthPhase::Emerge => {
                // The shock ring keeps expanding; the bubbles drift
                // home, fading in, the console with them.
                paint_birth(pixels, width, height, elapsed, style);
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
                paint_console(pixels, width, height, chrome.console, style, alpha);
                return;
            }
            BirthPhase::Done => {}
        }
    }
    // The brand flash (night-cybergym-13): the word alone owns the
    // canvas while it lives — nothing else paints, the bubbles arrive
    // on the very next frame after the fade lands.
    if let Some(elapsed) = chrome.brand {
        paint_brand(pixels, width, height, elapsed, style);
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
    // (night-masterzen-3: wherever the owner dragged it), the oxyzenQ-77ADC
    // window while it stands open (night-masterzen-3 — ONE complete
    // panel, centered, its own surface), and the typed-entry strip
    // while one stands (the deferred lanes gone live — the words ride
    // the Chrome, the dim law with it).
    paint_console(pixels, width, height, chrome.console, style, 1.0);
    if chrome.window.is_some() {
        // The window fade (night-cybergym-12): the close row's own
        // ramp — the panel's ink eases out to nothing before the menu
        // folds, the same elegant close the layer rides on turn-off.
        let window_alpha = chrome
            .window_closing_ms
            .map(window_fade_alpha)
            .unwrap_or(1.0);
        paint_window(pixels, width, height, chrome, style, window_alpha);
    } else if let Some(entry) = &chrome.entry {
        paint_strip(pixels, width, height, chrome.console, entry, style);
    }
}

/// The emergence's warp for one bubble (night-cybergym-8): the
/// paint offset that lands the bubble `travel` (0..=1, eased) of
/// the way from the canvas's CENTER — the collapse's point — to
/// its home, with the fade-in multiplier. Pure.
#[must_use]
fn birth_warp(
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
fn paint_motion_halo(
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
    let ink = style.gradient_start.lerp(WHITE, 0.25);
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
fn paint_motion_pool(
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
    let ink = style.gradient_start.lerp(WHITE, 0.25);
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

/// The brand flash (night-cybergym-13, the owner's masterclass
/// opening): `oxyzenQ-systems` at the canvas's exact center — ONLY
/// the `Q` wears the brand purple #A855F7, every other glyph white —
/// as large as the canvas allows (a 112 px cap; a narrow output scales
/// down so the word always fits). The timeline is the owner's words:
/// a fast flash in, a full-presence hold, then a slow fade to
/// nothing, and the bubbles arrive on the very next frame. Pure;
/// clipped to the buffer like every paint.
fn paint_brand(pixels: &mut [u32], width: i32, height: i32, elapsed_ms: u64, style: &SceneStyle) {
    let alpha = brand_alpha(elapsed_ms) * style.opacity;
    if alpha <= 0.01 {
        return;
    }
    let cells = (BRAND_WORD.chars().count() as i32 * 6 - 1).max(1);
    let fit = (width * 9 / 10).max(1) / cells;
    let scale = fit.min(BRAND_CAP_PX / font::GLYPH_H as i32).max(1);
    let word_w = cells * scale;
    let word_h = font::GLYPH_H as i32 * scale;
    let x0 = (width - word_w) / 2;
    let y0 = (height - word_h) / 2;
    let x1 = (x0 + word_w).clamp(0, width);
    let y1 = (y0 + word_h).clamp(0, height);
    let base_x = x0.clamp(0, width);
    let base_y = y0.clamp(0, height);
    for py in base_y..y1 {
        for px in base_x..x1 {
            let lx = px - x0;
            let ly = py - y0;
            if lx < 0 || ly < 0 {
                continue;
            }
            let col = (lx / scale) as u32;
            let within = col % 6;
            if within >= font::GLYPH_W {
                // The word's inter-letter gap — no ink.
                continue;
            }
            let cell_index = (col / 6) as usize;
            let Some(ch) = BRAND_WORD.chars().nth(cell_index) else {
                continue;
            };
            let Some(glyph) = font::oqs_glyph(ch) else {
                continue;
            };
            let row = (ly / scale) as usize;
            if row >= glyph.len() {
                continue;
            }
            if glyph[row] & (1 << (font::GLYPH_W - 1 - within)) == 0 {
                continue;
            }
            let color = if ch == 'Q' { BRAND_PURPLE } else { WHITE };
            let index = (py * width + px) as usize;
            if index < pixels.len() {
                pixels[index] = premultiplied(color, alpha);
            }
        }
    }
    // The underline: a thin brand-purple rule under the word, its own
    // alpha a fraction of the word's — the one accent line the
    // masterclass flash wears.
    let rule_alpha = alpha * 0.55;
    let rule_y = y0 + word_h + scale;
    if (0..height).contains(&rule_y) {
        for px in x0.max(0)..(x0 + word_w).min(width) {
            let index = (rule_y * width + px) as usize;
            if index < pixels.len() && pixels[index] == 0 {
                pixels[index] = premultiplied(BRAND_PURPLE, rule_alpha);
            }
        }
    }
}

/// The black-hole birth's own paint (night-cybergym-8, the owner's
/// vision): a POINT at the canvas's exact center, growing, then
/// blinking, then collapsing — the implosion-fade with the
/// expanding shock ring ("the burst is not a destruction but a
/// collapse fade"). The dot wears the theme's own accent (the gradient's
/// start color) as its accretion glow with a black core — the
/// black-hole look, whatever theme stands. Pure; clipped to the
/// buffer like every paint.
fn paint_birth(pixels: &mut [u32], width: i32, height: i32, elapsed_ms: u64, style: &SceneStyle) {
    let (cx, cy) = (f64::from(width) / 2.0, f64::from(height) / 2.0);
    let accent = style.gradient_start;
    // The dot's full radius: a sixth of the canvas's shorter edge,
    // clamped to a readable band — a presence, never a screen
    // takeover (the world arrives after it).
    let full_r = (width.min(height) as f64 / 6.0).clamp(56.0, 220.0);
    let growth = birth_dot_growth(elapsed_ms);
    let blink = birth_blink_alpha(elapsed_ms);
    let (dot_r, dot_alpha, ring_t) = match birth_phase(elapsed_ms, 0) {
        BirthPhase::Collapse => {
            let t = (elapsed_ms - (BIRTH_SEED_MS + BIRTH_GROW_MS + BIRTH_BLINK_MS)) as f64
                / BIRTH_COLLAPSE_MS as f64;
            let (r, a, ring) = birth_collapse_shape(t);
            (r * full_r, a, ring)
        }
        // The emergence keeps the ring expanding past its own
        // window — the shock outlives the collapse that made it.
        BirthPhase::Emerge => (0.0, 0.0, 1.0),
        _ => (growth * full_r, blink, -1.0),
    };
    // The shock ring's band while one stands (the collapse and the
    // emergence): from the dot's full radius outward, eased, its
    // alpha fading as it widens — the collapse fade's outer half.
    let ring_alpha = if ring_t >= 0.0 {
        let expand = ring_t.max(0.0);
        0.9 * (1.0 - expand).max(0.0)
    } else {
        0.0
    };
    let ring_r = if ring_t >= 0.0 {
        full_r + ease_out_cubic(ring_t.max(0.0)) * full_r * 3.0
    } else {
        0.0
    };
    let ring_w = (full_r * 0.08).max(3.0);
    // The paint box: the widest thing the frame can paint, clipped.
    let reach = (ring_r + ring_w + 1.0).max(dot_r + 2.0);
    let x0 = (cx - reach).floor().max(0.0) as i32;
    let x1 = (cx + reach).ceil().min(f64::from(width)) as i32;
    let y0 = (cy - reach).floor().max(0.0) as i32;
    let y1 = (cy + reach).ceil().min(f64::from(height)) as i32;
    for py in y0..y1 {
        for px in x0..x1 {
            let dx = f64::from(px) + 0.5 - cx;
            let dy = f64::from(py) + 0.5 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            let mut color: Option<Rgb> = None;
            // The shock ring: a thin band, the accent, fading as it
            // expands — the ONLY thing that grows in the collapse.
            if ring_alpha > 0.0
                && dist >= ring_r - ring_w
                && dist <= ring_r
                && dist > dot_r.max(1.0)
            {
                color = Some(accent);
            }
            // The dot: a black core with a bright accretion rim —
            // the black-hole look (the core dark, the rim the
            // theme's own accent).
            if dist <= dot_r {
                let rim = (dot_r * 0.18).max(2.0);
                color = if dist > dot_r - rim {
                    Some(accent)
                } else {
                    Some(BLACK)
                };
            }
            let Some(color) = color else { continue };
            let a = if dist <= dot_r {
                style.opacity * dot_alpha.max(0.0)
            } else {
                style.opacity * ring_alpha
            };
            let index = (py * width + px) as usize;
            if index < pixels.len() && a > 0.0 {
                pixels[index] = premultiplied(color, a);
            }
        }
    }
}

/// Paint the set-master console (night-masterzen-2; the set-master
/// name and face, night-masterzen-1; the face engraved "[Q]" at
/// night-masterzen-3, "oQs" since night-cybercryo-2 — the owner's
/// rebrand, the console wearing the estate's one name): the oQs face in
/// the reserved top-right corner — the single-click door to the
/// complete floating window. The same circle craft as a bubble
/// (gradient fill, ring, centered ink), but a THREE-glyph strip
/// instead of one letter, and no key, no press state, no selection:
/// chrome never takes a bubble's state.
fn paint_console(
    pixels: &mut [u32],
    width: i32,
    height: i32,
    console: (i32, i32),
    style: &SceneStyle,
    alpha: f64,
) {
    let size = style.size;
    let (bx, by) = console;
    let center = f64::from(size) / 2.0;
    let radius = center;
    let ring_w = (size / 12).max(2) as f64;
    let (top, bottom) = (style.gradient_start, style.gradient_end);
    let ring = if style.edit_mode {
        top.lerp(WHITE, 0.45)
    } else {
        top.lerp(BLACK, 0.35)
    };

    // The oQs strip (night-cybercryo-2; the "[Q]" strip of
    // night-masterzen-3 before it): three 5-wide glyphs with one
    // glyph-column of gap between them — 17 columns in all, scaled
    // to fit the fill. The glyphs come from the same table a
    // bubble's letter paints with (the lowercase o and s, the
    // uppercase Q), so the face and the bubbles share one ink law.
    let inner = size - (ring_w as i32 * 2) - 4;
    let scale = (inner / 17).max(1);
    let strip_w = 17 * scale;
    let strip_h = font::GLYPH_H as i32 * scale;
    let gx0 = (size - strip_w) / 2;
    let gy0 = (size - strip_h) / 2;

    let x0 = bx.clamp(0, width);
    let x1 = (bx + size).clamp(0, width);
    let y0 = by.clamp(0, height);
    let y1 = (by + size).clamp(0, height);
    for py in y0..y1 {
        for px in x0..x1 {
            let lx = px - bx;
            let ly = py - by;
            let dx = f64::from(lx) + 0.5 - center;
            let dy = f64::from(ly) + 0.5 - center;
            // The console WEARS the active shape (night-compact-1,
            // the owner's ask: "the set-master button must follow what
            // the user does — never stale"): the same SDF a
            // bubble paints with, realtime — a hexagon theme paints
            // a hexagon set button, a cyber theme the cut-corner
            // silhouette, never the stale circle this console
            // hardcoded before.
            let d = shape_sdf(style.shape, dx, dy, radius);
            let color = if d > 0.0 {
                None
            } else if d > -ring_w {
                Some(ring)
            } else {
                let t = (f64::from(ly) + 0.5) / f64::from(size);
                Some(top.lerp(bottom, t))
            };
            let Some(mut color) = color else { continue };
            // The strip: cell = which symbol, within = the column
            // inside it (the sixth column of every cell is the gap).
            let in_strip = lx >= gx0 && lx < gx0 + strip_w && ly >= gy0 && ly < gy0 + strip_h;
            if in_strip {
                let col = ((lx - gx0) / scale) as u32;
                let within = col % 6;
                let cell = (col / 6) as usize;
                let symbol = ['o', 'Q', 's'][cell];
                if within < font::GLYPH_W
                    && let Some(glyph) = font::oqs_glyph(symbol)
                {
                    let row = glyph[((ly - gy0) / scale) as usize];
                    if row & (1 << (font::GLYPH_W - 1 - within)) != 0 {
                        color = LETTER_INK;
                    }
                }
            }
            let index = (py * width + px) as usize;
            if index < pixels.len() {
                pixels[index] = premultiplied(color, style.opacity * alpha.clamp(0.0, 1.0));
            }
        }
    }
}

/// One label row of the window (night-masterzen-3; night-
/// cybergym-8 carries the SCALE): the word, its plain-text rect
/// (the paint reads it; the hit-test never does), and the paint
/// scale — the oQs size hierarchy's own tier. The NAMED fields
/// are the crate's own law (positional tuples breed transposition
/// bugs; the label rows grew a third field).
pub struct WindowLabel {
    /// The row's word, verbatim — empty on a RULE row (the rule
    /// paints a bar, not a letter; night-cybergym-9).
    pub word: String,
    /// The row's rect (the paint reads it; the hit-test never does).
    pub rect: (i32, i32, i32, i32),
    /// The paint scale — the size tier the row rides: the brand
    /// line and the section titles one notch above the body
    /// (night-cybergym-8, the owner's ask: "jangan disama ratakan
    /// semua" — one flat size is hard to read; a title leads, the
    /// body names).
    pub scale: i32,
    /// The RULE row's own flag (night-cybergym-9): true paints the
    /// smooth 4 px bar across the rect's width (the sub-box gap's
    /// boundary, the resize handle's own craft laid horizontal),
    /// false paints the word's letters. The flag, not the empty
    /// word, is the law — an explicit field, never a stringly
    /// dispatch.
    pub rule: bool,
}

/// The window's whole surface: the panel rect, the header's drag
/// grip, the interactive cells, and the plain-text labels — the
/// shared build the paint and the pointer's hit-test both read.
pub type WindowSurface = (
    (i32, i32, i32, i32),
    (i32, i32, i32, i32),
    Vec<SheetCell>,
    Vec<WindowLabel>,
);

/// Build the oxyzenQ-77ADC window's surface (night-masterzen-3, the
/// owner's engrave): ONE complete floating panel, CENTERED on the
/// canvas — the title and copyright, the [main] / [advanced] /
/// [program] sections, every lane as a label row (the live value,
/// plain text) or a cell row (the click it owns), the cells
/// wrapping within the panel's width. Pure — pinned by the scene
/// tests; the paint and the pointer's hit-test read the SAME cells
/// (one geometry law, two consumers, the sheet's own discipline).
///
/// night-cybergym-4, the frame law: the panel is a FIXED iPhone-like
/// frame — the header (the grip + the banner trio) and the footer
/// (close, turn-off) pinned, the sections scrolling between them
/// under `scroll` (the wheel and the panel-drag lane own it; the
/// paint clips the viewport, the hit-test honors it, and the footer
/// cells are the vec's LAST [`SHEET_FOOTER_CELLS`] so the guard can
/// name them).
pub fn window_surface(
    view: &WindowView,
    width: i32,
    height: i32,
    origin: (i32, i32),
    scroll: i32,
) -> WindowSurface {
    use crate::settings::{AdcEngine, AdcStyle};
    let pill_scale = ((SHEET_ROW_H - 8) / 7).max(1);
    // The cell's width from its word — the pill's own law (the box
    // never drifts from the text it centers).
    let cell_w = |word: &str| (word.chars().count() as i32 * 6 - 1).max(1) * pill_scale + 16;
    // The label's width from its word at the row's own scale — the
    // plain-text twin, tier-aware since night-cybergym-8.
    let label_w = |word: &str, scale: i32| word.chars().count() as i32 * 6 * scale;
    // The oQs size hierarchy's tiers (night-cybergym-8, the
    // owner's ask: "pastikan sesuaikan sizenya — jangan disama
    // ratakan semua, bahaya bisa sulit dibaca"): the body rides
    // pill_scale (the cells' own size, one glyph law for the row
    // and its verb), and the TITLES ride one tier up — the brand
    // line, the section markers — so the eye finds the group
    // before it reads the row. A tier lower than the body would
    // read as a whisper (5x7 at scale 1 is 7 px — unreadable);
    // the hierarchy is two tiers, lead and body.
    let title_scale = pill_scale + 1;

    // The lines of the panel: a label paints its plain text (the
    // live value a row names), a row carries its interactive cells,
    // a TITLE paints one tier up (night-cybergym-8, the oQs
    // size hierarchy — the brand line and the section markers
    // lead at their own size, the body rows name at theirs), and a
    // RULE paints the smooth gap line the sub-boxes ride
    // (night-cybergym-9, the owner's ask: "the content has a
    // gap/border sub-box ... use a smooth line like the
    // bottom-border indicator's style").
    enum Line {
        /// The header's drag grip (the owner's "----------" strip:
        /// the whole row is the handle that moves the window).
        Grip,
        Label(String),
        /// A titled row — the size tier above the body labels.
        Title(String),
        /// The smooth rule line: a full-row slot carrying a 4 px
        /// rounded bar across the content's width — the group
        /// separator the dash glyphs used to fake. The air around
        /// the bar (the row's own slack, half above, half below)
        /// is the sub-box gap the eye reads; the scrollable
        /// content's boundaries are rules too — the banner's rule
        /// below the copyright leads, the viewport's floor above
        /// the close button closes (painted from the frame, never
        /// scrolled).
        Rule,
        Row(Vec<SheetCell>),
    }
    let cell = |word: &str, action: SheetAction| SheetCell {
        rect: (0, 0, cell_w(word), SHEET_ROW_H),
        word: word.to_string(),
        fill: None,
        dimmed: false,
        blink: None,
        action,
    };

    // The active session's own word (the owner's [active]
    // notation, the mark the eye follows).
    let session_active = view
        .active_session
        .clone()
        .unwrap_or_else(|| "live".to_string());

    let mut lines: Vec<Line> = Vec::new();
    // The banner trio (night-cybergym-3, the owner's exact lines —
    // the same three the terminal's `zenictra on` prints; the
    // copyright's lowercase spelling is the owner's
    // night-cybergym-7 sketch, verbatim): the product line, the
    // copyright, the rule line. Above it all stands the
    // GRIP row (the drag handle — the owner's strip: press it
    // anywhere to move the window). The product line rides the
    // TITLE tier (night-cybergym-8, the oQs size hierarchy — the
    // brand leads the window at the title size). The third row is
    // a RULE since night-cybergym-9 (the owner's ask: "the gap
    // starts below the copyright header, use a smooth line like the
    // bottom-border indicator's style"): the 42 dash glyphs
    // retired for the smooth bar — the top boundary of the
    // sub-box estate, standing where the dashes stood, one row,
    // one slot, the header's geometry unchanged. The terminal's
    // own banner keeps its dashes (a text lane speaks in text; a
    // pixel lane speaks in bars).
    lines.push(Line::Grip);
    lines.push(Line::Title("zenictra, A realtime setup.".to_string()));
    lines.push(Line::Label(
        "copyright (c) 2026 rezky_nightky (oxyzenQ)".to_string(),
    ));
    lines.push(Line::Rule);

    // ── MAIN (night-cybergym-7, the owner's total redesign: the
    // titled sections carry the rule between the groups — since
    // night-cybergym-9 the smooth rule lines, the sub-box gaps the
    // scroll reads, never the dash glyphs the eye misread as
    // noise) ─────────────────────────────────────────────────
    lines.push(Line::Title("MAIN".to_string()));
    lines.push(Line::Rule);
    // The owner's vertical order (night-cybergym-5, carried): the
    // save FIRST — the row the flow touches most — then the float
    // door on its own row.
    lines.push(Line::Row(vec![cell("save-setup", SheetAction::SaveSetup)]));
    lines.push(Line::Rule);
    lines.push(Line::Row(vec![cell(
        "setup-float-position",
        SheetAction::SetupFloat,
    )]));
    lines.push(Line::Rule);
    // The counter (night-cybergym-7, the owner's own word): the
    // live count over the 50-key domain's ceiling.
    lines.push(Line::Label(format!(
        "list-bubble-keys: {}/{}",
        view.bubble_keys.len(),
        crate::keys::DOMAIN_SIZE
    )));
    // The key list (night-cybergym-7, the owner's redesign): one
    // indicator row per live bubble — "key-1: a", the row number
    // and the key's own spelling, the arrows by their words.
    // Indicators, not buttons: the edit form below owns the
    // edits, a click never binds.
    for (index, key) in view.bubble_keys.iter().enumerate() {
        lines.push(Line::Label(format!(
            "key-{}: {}",
            index + 1,
            key.file_spelling()
        )));
    }
    // The edit form (night-cybergym-7, the owner's redesign): the
    // section title (a title, not a button), the number field (a
    // box — click it to focus, the typed digits landing live), the
    // readonly key indicator (realtime: it names the key the typed
    // number selects), the key field (click to focus, the word
    // building), and the confirm button — the judge on the click,
    // no delay to wait out. A standing refusal blinks its own
    // field: RED the invalid input, YELLOW the taken key.
    let form = view.edit_form.as_ref();
    let no_value = form
        .map(|f| f.no_buffer.clone())
        .filter(|buffer| !buffer.is_empty())
        .unwrap_or_else(|| "1".to_string());
    let key_value = form
        .map(|f| f.key_buffer.clone())
        .filter(|buffer| !buffer.is_empty())
        .unwrap_or_else(|| "v".to_string());
    // The live selection: the typed number's own bubble (the empty
    // buffer rides the placeholder's default, bubble 1), the
    // honest dash when the number stands out of range.
    let selected = form
        .and_then(|f| f.no_buffer.trim().parse::<usize>().ok())
        .unwrap_or(1);
    let current_key = if selected >= 1 && selected <= view.bubble_keys.len() {
        view.bubble_keys[selected - 1].file_spelling()
    } else {
        "-".to_string()
    };
    // The refusal's phase on one field: Some(color) on the lit
    // half of the blip, None on the dark half and while nothing
    // stands.
    let refusal_blink = |field: EditField| {
        view.edit_form.as_ref().and_then(|f| {
            let (refused_field, blink) = f.refusal?;
            (refused_field == field && f.blink_on).then_some(blink)
        })
    };
    lines.push(Line::Label("edit-bubble-bellow".to_string()));
    let no_word = format!("bubble-to-edit-no: {no_value}");
    lines.push(Line::Row(vec![SheetCell {
        rect: (0, 0, cell_w(&no_word), SHEET_ROW_H),
        word: no_word,
        fill: None,
        dimmed: false,
        blink: refusal_blink(EditField::No),
        action: SheetAction::FocusEditNo,
    }]));
    lines.push(Line::Label(format!("current-key-use: {current_key}")));
    let key_word = format!("change-key-to: {key_value}");
    lines.push(Line::Row(vec![SheetCell {
        rect: (0, 0, cell_w(&key_word), SHEET_ROW_H),
        word: key_word,
        fill: None,
        dimmed: false,
        blink: refusal_blink(EditField::Key),
        action: SheetAction::FocusEditKey,
    }]));
    lines.push(Line::Row(vec![cell("confirm", SheetAction::ConfirmEdit)]));
    // The steppers ride the form's tail (the quick add/del the
    // owner already owns), the dim law painting their refusals: a
    // full domain dims the plus, an empty layout dims the minus.
    lines.push(Line::Row(vec![
        SheetCell {
            rect: (0, 0, cell_w("add-bubble+"), SHEET_ROW_H),
            word: "add-bubble+".to_string(),
            fill: None,
            dimmed: view.bubble_keys.len() >= crate::keys::DOMAIN_SIZE,
            blink: None,
            action: SheetAction::AddBubble,
        },
        SheetCell {
            rect: (0, 0, cell_w("del-bubble-"), SHEET_ROW_H),
            word: "del-bubble-".to_string(),
            fill: None,
            dimmed: view.bubble_keys.is_empty(),
            blink: None,
            action: SheetAction::DelBubble,
        },
    ]));
    lines.push(Line::Rule);
    lines.push(Line::Label(format!("session: {session_active}")));
    // The named sessions: one pill each, the active one wears the
    // [active] mark, a click loads its layout.
    let mut session_cells: Vec<SheetCell> = Vec::new();
    for name in &view.sessions {
        let word = if Some(name) == view.active_session.as_ref() {
            format!("{name} [active]")
        } else {
            name.clone()
        };
        session_cells.push(cell(&word, SheetAction::LoadSession(name.clone())));
    }
    if !session_cells.is_empty() {
        lines.push(Line::Row(session_cells));
    }
    // The del row dims while no session is active (there is nothing
    // to delete — the dim law names the refusal).
    lines.push(Line::Row(vec![
        cell("add-session", SheetAction::AddSession),
        SheetCell {
            rect: (0, 0, cell_w("del-session"), SHEET_ROW_H),
            word: "del-session".to_string(),
            fill: None,
            dimmed: view.active_session.is_none(),
            blink: None,
            action: SheetAction::DelSession,
        },
    ]));
    // The session group's own closing rule (night-cybergym-9, the
    // owner's report: "bagian ADVANCED section tertimpa session
    // live" — the ADVANCED title stood glued to the del-session
    // row, no boundary between the groups; the owner's own sketch
    // names the shape: del-session, gap, rule, gap, ADVANCED). The
    // rule gives the session estate its sub-box floor and the
    // ADVANCED title its own air — the group boundary every other
    // seam already carries.
    lines.push(Line::Rule);

    // ── ADVANCED ──────────────────────────────────────────────
    lines.push(Line::Title("ADVANCED".to_string()));
    lines.push(Line::Rule);
    lines.push(Line::Label(format!("color: {}", view.color.to_hex())));
    // The saved swatches: the fill IS the color, the active one
    // carries the [active] mark as its word.
    let mut color_cells: Vec<SheetCell> = Vec::new();
    for color in &view.colors {
        let word = if *color == view.color { "[active]" } else { "" };
        color_cells.push(SheetCell {
            rect: (0, 0, SHEET_SWATCH_W, SHEET_ROW_H),
            word: word.to_string(),
            fill: Some(*color),
            dimmed: false,
            blink: None,
            action: SheetAction::SetColor(*color),
        });
    }
    color_cells.push(cell("type", SheetAction::OpenHex));
    color_cells.push(SheetCell {
        rect: (0, 0, cell_w("remove-colors"), SHEET_ROW_H),
        word: "remove-colors".to_string(),
        fill: None,
        dimmed: view.colors.len() <= 1,
        blink: None,
        action: SheetAction::DropColor,
    });
    lines.push(Line::Row(color_cells));
    lines.push(Line::Rule);
    lines.push(Line::Label(format!("style: {}", view.style.as_str())));
    // The seven styles, the owner's own words (the display names;
    // the file spelling rides its own law in the settings store).
    let style_names: [(AdcStyle, &str); 7] = [
        (AdcStyle::Hexagon, "hexagon"),
        (AdcStyle::Octagon, "octagon"),
        (AdcStyle::Circle, "circle"),
        (AdcStyle::Orion, "orion"),
        (AdcStyle::Rounded, "rounded-square"),
        (AdcStyle::OQs, "oQs"),
        (AdcStyle::Box, "box"),
    ];
    let style_cells: Vec<SheetCell> = style_names
        .iter()
        .map(|(style, name)| {
            let word = if *style == view.style {
                format!("{name} [active]")
            } else {
                (*name).to_string()
            };
            cell(&word, SheetAction::SetStyle(*style))
        })
        .collect();
    lines.push(Line::Row(style_cells));
    lines.push(Line::Rule);
    lines.push(Line::Label(format!("size: {}", view.size_px)));
    lines.push(Line::Row(vec![
        cell("size+", SheetAction::SizeStep(4)),
        cell("size-", SheetAction::SizeStep(-4)),
    ]));
    lines.push(Line::Rule);
    lines.push(Line::Label(format!("fade: {:.1}", view.opacity)));
    lines.push(Line::Row(vec![
        cell("fade+", SheetAction::FadeStep(0.1)),
        cell("fade-", SheetAction::FadeStep(-0.1)),
    ]));
    lines.push(Line::Rule);
    lines.push(Line::Label(format!(
        "oxyzenQ-77ADC: {}",
        view.engine.as_str()
    )));
    let engine_cells: Vec<SheetCell> = [
        AdcEngine::Adaptive,
        AdcEngine::LowLatency,
        AdcEngine::Balance,
    ]
    .iter()
    .map(|engine| {
        let word = if *engine == view.engine {
            format!("{} [active]", engine.as_str())
        } else {
            engine.as_str().to_string()
        };
        cell(&word, SheetAction::SetEngine(*engine))
    })
    .collect();
    lines.push(Line::Row(engine_cells));
    lines.push(Line::Rule);
    // The theme lane: the estate's six plus the zyntralium ports
    // (night-cybergym-7) — one row of cells, a click applying the
    // pair realtime, the ACTIVE one wearing [active]. The window's
    // own panel stays pure black whatever the theme (the owner's
    // law: no color conflicts behind the rows).
    lines.push(Line::Label(format!("theme: {}", view.theme.as_str())));
    let theme_cells: Vec<SheetCell> = crate::settings::AdcTheme::ALL
        .iter()
        .map(|theme| {
            let word = if *theme == view.theme {
                format!("{} [active]", theme.as_str())
            } else {
                theme.as_str().to_string()
            };
            cell(&word, SheetAction::SetTheme(*theme))
        })
        .collect();
    lines.push(Line::Row(theme_cells));
    lines.push(Line::Rule);

    // ── PROGRAM ───────────────────────────────────────────────
    lines.push(Line::Title("PROGRAM".to_string()));
    lines.push(Line::Rule);
    // The canvas row's label names the LIVE output (the machine's
    // own truth, read from the compositor — never a stored guess).
    lines.push(Line::Label(format!(
        "canvas-screen-autodetect: {}x{}",
        view.live.0, view.live.1
    )));
    // The canvas presets: the default plus the owner's adopted
    // customs — the active one wears [active], a click makes a
    // preset active. night-cybergym-4's adaptive law: the
    // add-custom/del-custom cells are GONE — the LIVE output size
    // is the label's own truth, and the coordinate limit is the
    // KERNEL's, not zenictra's.
    let mut canvas_cells: Vec<SheetCell> = Vec::new();
    for preset in &view.canvases {
        let word = if *preset == view.canvas {
            format!("{}x{} [active]", preset.0, preset.1)
        } else {
            format!("{}x{}", preset.0, preset.1)
        };
        canvas_cells.push(cell(&word, SheetAction::SetCanvas(*preset)));
    }
    lines.push(Line::Row(canvas_cells));
    // ── the bubble animation (night-cybergym-13, the owner's ask:
    // "put this animation below the
    // canvas-screen-autodetect button") — the row rides BELOW the canvas
    // presets, exactly where the owner drew it: a label naming the
    // live choice, then the six doors (the oQs first — the
    // default, the luxury one, night-cybergym-16), the active one
    // wearing [active].
    // A click applies REALTIME — the next pressed bubble and cell
    // ride the new motion at once, no reload and no turn-off — and
    // saves with the sheet's dirty flag.
    lines.push(Line::Rule);
    lines.push(Line::Label(format!(
        "bubble-animation: {}",
        view.motion.as_str()
    )));
    let motion_cells: Vec<SheetCell> = crate::settings::AdcMotion::ALL
        .iter()
        .map(|motion| {
            let word = if *motion == view.motion {
                format!("{} [active]", motion.as_str())
            } else {
                motion.as_str().to_string()
            };
            cell(&word, SheetAction::SetMotion(*motion))
        })
        .collect();
    lines.push(Line::Row(motion_cells));
    // ── the opening cinematic (night-cybergym-13, the owner's ask:
    // "put this opening-cinematic below the
    // canvas-screen-autodetect button") — the row rides BELOW the canvas
    // presets, exactly where the owner drew it: a label naming the
    // saved choice, then the two doors (the brand flash first — the
    // default — then the heritage birth), the saved one wearing
    // [active]. A click SAVES the choice at once (the owner's flow:
    // "click the button ... save, turn zenictra off and reload" —
    // the reload the owner's own verb; both openings are startup
    // shapes, naming the next start honestly).
    lines.push(Line::Rule);
    lines.push(Line::Label(format!(
        "opening-cinematic: {}",
        view.opening.as_str()
    )));
    let opening_cells: Vec<SheetCell> = crate::settings::AdcOpening::ALL
        .iter()
        .map(|opening| {
            let word = if *opening == view.opening {
                format!("{} [active]", opening.as_str())
            } else {
                opening.as_str().to_string()
            };
            cell(&word, SheetAction::SetOpening(*opening))
        })
        .collect();
    lines.push(Line::Row(opening_cells));
    // The pinned footer (the frame's bottom bar): the two exit
    // verbs and the VERSION row — dynamic, cut from the package's
    // own version (night-cybergym-7, the owner's ask: "jangan sampai
    // stale/hardcoded harus dynamic ngeikuti package" —
    // env!("CARGO_PKG_VERSION") at compile time, the same constant
    // -V prints; a version bump moves it with the package, never by
    // hand). night-cybergym-10: the dash rule between the verbs and
    // the version row RETIRES — the owner's verdict, "ada stale '-'
    // di bawah button turn-off-zenictra": a bare `-` glyph was
    // decoration left behind by the night-cybergym-7 footer craft,
    // stale the day the rule lines arrived (the sub-box seams are
    // the smooth bars now), and the footer speaks without it. The
    // row the dash occupied leaves with it — the footer is three
    // rows (close, turn-off, version), the pinned band that much
    // shorter, the viewport that much taller.
    // night-cybergym-11, the theme-unified verbs: the owner retired
    // the engraved red and yellow — "the style must now follow the
    // theme, so remove the red and yellow styles — in my view they
    // are out of sync and inconsistent" — close and turn-off-zenictra paint
    // the THEME gradient like every other row (the tone lane is
    // deleted whole; the refusal blink keeps its own pair).
    lines.push(Line::Row(vec![cell("close", SheetAction::CloseWindow)]));
    lines.push(Line::Row(vec![cell(
        "turn-off-zenictra",
        SheetAction::TurnOff,
    )]));
    // The VERSION row (night-cybergym-7, the owner's ask: "jangan
    // sampai stale/hardcoded harus dynamic ngeikuti package"): cut
    // straight from the package's own version at compile time —
    // the same constant info::build::VERSION carries (kept inline
    // so the spike binary's tree needs no info module), a version
    // bump moving it with the package, never by hand.
    lines.push(Line::Label(format!("v{}", env!("CARGO_PKG_VERSION"))));
    // The panel's FIXED frame (night-cybergym-4, the owner's
    // iPhone-screen law): the width reduced ~12 px and the height
    // halved from the cybergym-3 frame — 553 wide (the even-law
    // rounds the panel to 554) and 530 tall, positioned at the
    // canvas's CENTER like a phone screen. The frame is FIXED on
    // BOTH axes now: content NEVER grows or shrinks it — a taller
    // estate SCROLLS inside the viewport below, it never resizes
    // the window (the cybergym-3 "content may grow it" half died
    // with the scroll law: a bub-50 estate rides the same frame a
    // four-bubble one does).
    let content_w = SHEET_CONTENT_FLOOR_W;
    let panel_w = content_w + 2 * SHEET_PAD;
    // The panel rides an EVEN width (the owner's engrave: the window
    // stands at the canvas's CENTER — an odd panel would sit a
    // half-pixel left of it on every even canvas).
    let panel_w = panel_w + (panel_w & 1);
    // The height rides the same even law. night-cybergym-5, the
    // owner's height-only resize: the panel's height is the view's
    // own override when the owner has dragged the bottom grip —
    // clamped to the band — else the phone-screen floor. The WIDTH
    // is never resizable (the fixed-frame law); the content scrolls
    // whatever the height.
    let panel_h_base = view
        .panel_height
        .unwrap_or(SHEET_PANEL_FLOOR_H)
        .clamp(SHEET_PANEL_MIN_H, SHEET_PANEL_MAX_H);
    let panel_h = panel_h_base + (panel_h_base & 1);

    // The ORIGIN is the caller's law (night-cybergym-3, the
    // drag-by-header ask): the parked place from the config, else
    // the canvas's CENTER — clamped on screen with a standing
    // margin, never past the edges.
    let margin = 12;
    let x = origin
        .0
        .clamp(margin, (width - panel_w - margin).max(margin));
    let y = origin
        .1
        .clamp(margin, (height - panel_h - margin).max(margin));

    // The frame's own zones (night-cybergym-4, the scroll law): the
    // FIXED header (the grip + the banner trio — the window's own
    // chrome, never scrolled), the SCROLLING viewport (the
    // sections), and the FIXED footer (close and turn-off — always
    // reachable whatever the scroll, the phone-screen bottom-bar
    // law).
    let header_h = (SHEET_HEADER_ROWS * SHEET_ROW_H) + ((SHEET_HEADER_ROWS - 1) * SHEET_GAP);
    let footer_h = (SHEET_FOOTER_ROWS * SHEET_ROW_H) + ((SHEET_FOOTER_ROWS - 1) * SHEET_GAP);
    // The viewport's own band is [`window_viewport`]'s law — the
    // paint and the hit-test both read it from the panel rect (one
    // geometry law, two consumers), never from a local here.
    let viewport_top = y + SHEET_PAD + header_h + SHEET_GAP;

    // The placement pass: the grip records its strip rect (the drag
    // handle's hit zone), the labels record their plain-text rects
    // (the paint reads them; the hit-test never does), the cells
    // carry their rects. The header rides the top, the content
    // begins at the viewport's top MINUS the scroll, and the footer
    // pins to the frame's bottom whatever the scroll.
    let header_len = SHEET_HEADER_ROWS as usize;
    let footer_start = lines.len().saturating_sub(SHEET_FOOTER_ROWS as usize);
    let mut out: Vec<SheetCell> = Vec::new();
    let mut labels: Vec<WindowLabel> = Vec::new();
    let mut grip = (0, 0, 0, 0);
    let mut cy = y + SHEET_PAD;
    for (index, line) in lines.iter().enumerate() {
        if index == header_len && index < footer_start {
            // The content's own start: the viewport's top, the scroll
            // riding above it (rows scrolled past the top keep their
            // true rects — the paint clips, the hit-test honors the
            // viewport, nothing hidden ever fires).
            cy = viewport_top - scroll.max(0);
        }
        if index == footer_start {
            // The footer's pin: the frame's bottom whatever the
            // scroll — close and turn-off are always on screen.
            cy = y + panel_h - SHEET_PAD - footer_h;
        }
        match line {
            Line::Grip => {
                // The whole first row, content-wide: the handle.
                grip = (x + SHEET_PAD, cy, content_w, SHEET_ROW_H);
            }
            Line::Label(word) => {
                labels.push(WindowLabel {
                    word: word.clone(),
                    rect: (x + SHEET_PAD, cy, label_w(word, pill_scale), SHEET_ROW_H),
                    scale: pill_scale,
                    rule: false,
                });
            }
            Line::Title(word) => {
                labels.push(WindowLabel {
                    word: word.clone(),
                    rect: (x + SHEET_PAD, cy, label_w(word, title_scale), SHEET_ROW_H),
                    scale: title_scale,
                    rule: false,
                });
            }
            Line::Rule => {
                // The rule's slot: one full row, the bar riding its
                // vertical center — the slack above and below the
                // 4 px bar is the gap the eye reads as the sub-box
                // boundary (night-cybergym-9). The bar spans the
                // content's width; the paint clips the scrollable
                // ones to the viewport (the label loop's own law).
                labels.push(WindowLabel {
                    word: String::new(),
                    rect: (x + SHEET_PAD, cy, content_w, SHEET_ROW_H),
                    scale: pill_scale,
                    rule: true,
                });
            }
            Line::Row(cells) => {
                let mut cx = x + SHEET_PAD;
                for c in cells {
                    if cx > x + SHEET_PAD && cx + c.rect.2 > x + SHEET_PAD + content_w {
                        cx = x + SHEET_PAD;
                        cy += SHEET_ROW_H + SHEET_GAP;
                    }
                    let mut placed = c.clone();
                    placed.rect.0 = cx;
                    placed.rect.1 = cy;
                    out.push(placed);
                    cx += c.rect.2 + SHEET_GAP;
                }
            }
        }
        cy += SHEET_ROW_H + SHEET_GAP;
    }
    ((x, y, panel_w, panel_h), grip, out, labels)
}

/// The window frame's scrollable band, absolute (top, bottom) — the
/// viewport the paint clips to and the hit-test honors. Pure over
/// the panel rect; the tests pin it against the frame constants.
pub fn window_viewport(panel: (i32, i32, i32, i32)) -> (i32, i32) {
    let (_x, y, _w, h) = panel;
    let header_h = (SHEET_HEADER_ROWS * SHEET_ROW_H) + ((SHEET_HEADER_ROWS - 1) * SHEET_GAP);
    let footer_h = (SHEET_FOOTER_ROWS * SHEET_ROW_H) + ((SHEET_FOOTER_ROWS - 1) * SHEET_GAP);
    (
        y + SHEET_PAD + header_h + SHEET_GAP,
        // night-cybergym-10: the floor side rides its own gap — the
        // band between the viewport's floor (the night-cybergym-9
        // border line's home) and the footer's top is the footer
        // gap, wider than the content's 5 px seams. The 4 px bar
        // rides the band's top; the rest is clean air above the
        // close button — the owner's ask, "leave a gap above the
        // close button so it never collides with the border line":
        // the old 5 px seam left ONE pixel between the bar's bottom
        // edge and the close row's top, the eye read it as a
        // collision.
        y + h - SHEET_PAD - footer_h - SHEET_FOOTER_GAP,
    )
}

/// The scroll's own ceiling (night-cybergym-4): the content height
/// above the viewport's bottom, at scroll zero — the last content
/// row's bottom edge minus the viewport's floor, never below zero
/// (short content never scrolls). Pure; the wheel and drag lanes
/// clamp against this, and every content change re-clamps the live
/// scroll (a del-bubble must never leave the window scrolled past
/// its own end). The measure counts EVERY content row, wherever the
/// zero-scroll placement left it — a row placed below the viewport
/// (clipped by the paint, guarded by the hit-test) is exactly the
/// row the ceiling exists to reach; only the FOOTER cells (the
/// vec's LAST [`SHEET_FOOTER_CELLS`], the pinned pair) stand
/// outside the measure — they never move with the scroll.
pub fn window_scroll_max(view: &WindowView, width: i32, height: i32) -> i32 {
    let (panel, _grip, cells, labels) = window_surface(view, width, height, (0, 0), 0);
    let (_viewport_top, viewport_bottom) = window_viewport(panel);
    // The footer's boundary in the cells vec: the LAST
    // SHEET_FOOTER_CELLS cells are the pinned footer — everything
    // before them is scrolling content, wherever it was placed.
    let footer_from = cells.len().saturating_sub(SHEET_FOOTER_CELLS);
    // The footer's own labels (night-cybergym-7, narrowed by
    // night-cybergym-10: the version row — the dash label retired
    // with its row) are pinned chrome — the LAST
    // SHEET_FOOTER_LABELS labels stand outside the scroll's
    // measure, INDEX-based (a deep content label sits below the
    // footer band at scroll zero too — geometry would misread
    // it); the banner trio rides the header, far above the floor.
    let footer_labels_from = labels.len().saturating_sub(SHEET_FOOTER_LABELS);
    let content_extent = cells
        .iter()
        .enumerate()
        .filter(|(index, _)| *index < footer_from)
        .map(|(_, c)| c.rect)
        .chain(
            labels
                .iter()
                .enumerate()
                .filter(|(index, _)| *index < footer_labels_from)
                .map(|(_, label)| label.rect),
        )
        .map(|rect| rect.1 + rect.3)
        .max()
        .unwrap_or(viewport_bottom);
    (content_extent - viewport_bottom).max(0)
}

/// The window's default origin (night-cybergym-3, the
/// drag-by-header law): the config's PARKED place clamped on screen,
/// else the canvas's CENTER — the same standing margin the surface's
/// own clamp carries. Pure — the tests pin both halves.
pub fn window_origin(
    parked: Option<(i32, i32)>,
    width: i32,
    height: i32,
    panel_w: i32,
    panel_h: i32,
) -> (i32, i32) {
    let margin = 12;
    let clamp = |(x, y): (i32, i32)| {
        (
            x.clamp(margin, (width - panel_w - margin).max(margin)),
            y.clamp(margin, (height - panel_h - margin).max(margin)),
        )
    };
    parked
        .map(clamp)
        .unwrap_or_else(|| clamp(((width - panel_w) / 2, (height - panel_h) / 2)))
}

/// The centered build (the tests' seam and the first-open's shape
/// before a park): the surface at the canvas's center, the same
/// clamp the origin law carries.
pub fn window_surface_centered(view: &WindowView, width: i32, height: i32) -> WindowSurface {
    let probe = window_surface(view, width, height, (0, 0), 0);
    let (panel_w, panel_h) = (probe.0.2, probe.0.3);
    let origin = window_origin(None, width, height, panel_w, panel_h);
    window_surface(view, width, height, origin, 0)
}

/// The centered surface AT a scroll offset (the scroll lane's own
/// seam — the tests pin the scrolled rows against it).
pub fn window_surface_centered_at(
    view: &WindowView,
    width: i32,
    height: i32,
    scroll: i32,
) -> WindowSurface {
    let probe = window_surface(view, width, height, (0, 0), 0);
    let (panel_w, panel_h) = (probe.0.2, probe.0.3);
    let origin = window_origin(None, width, height, panel_w, panel_h);
    window_surface(view, width, height, origin, scroll)
}

/// The next free key for the window's add-bubble lane
/// (night-masterzen-3; the domain walk since night-cybergym-3): the
/// first key of the 50-key domain no live bubble owns — a letter
/// first, then a digit, then a no-shift symbol, then an arrow. Pure
/// — pinned by the scene tests.
pub fn next_free_key(bubbles: &[crate::config::Bubble]) -> Option<crate::keys::Key> {
    crate::keys::domain()
        .into_iter()
        .find(|key| !bubbles.iter().any(|b| b.key == *key))
}

/// Paint one rounded box with a word in it — the shared craft every
/// chrome surface rides (the pill stacks, the strip's field, the
/// strip's cells, the action pills). The word's ink is the same
/// glyph law a bubble's letter paints with; a space paints its gap
/// (the blank cell column), a None glyph paints nothing — the box
/// stays a box. The scale is the caller's law (pills size their
/// own words; the field's long verdicts ride a smaller one).
#[allow(clippy::too_many_arguments)]
fn paint_word_box(
    pixels: &mut [u32],
    width: i32,
    height: i32,
    rect: (i32, i32, i32, i32),
    word: &str,
    scale: i32,
    alpha: f64,
    style: &SceneStyle,
    radius: f64,
) {
    paint_word_box_ink(
        pixels, width, height, rect, word, scale, alpha, style, radius, LETTER_INK,
    );
}

/// The ink-lawed twin of [`paint_word_box`] (night-cybergym-4): the
/// same box craft with the CALLER's ink — the dimmed cell's
/// half-light word. One geometry law, two ink laws (the retired
/// tone cells' dark ink rode this twin until night-cybergym-11
/// retired the lane).
#[allow(clippy::too_many_arguments)]
fn paint_word_box_ink(
    pixels: &mut [u32],
    width: i32,
    height: i32,
    rect: (i32, i32, i32, i32),
    word: &str,
    scale: i32,
    alpha: f64,
    style: &SceneStyle,
    radius: f64,
    ink: Rgb,
) {
    paint_word_box_clipped(
        pixels, width, height, rect, word, scale, alpha, style, radius, ink, None,
    );
}

/// The viewport-lawed twin (night-cybergym-4, the scroll law): the
/// same craft with an optional CLIP rectangle (x0, y0, x1, y1) — the
/// scrolling content paints inside the frame's viewport and nowhere
/// else. The loop bounds narrow to the clip; the glyph math rides
/// the box's own frame unchanged (a clipped row is a row cut at the
/// viewport's edge, the phone-screen scroll look).
#[allow(clippy::too_many_arguments)]
fn paint_word_box_clipped(
    pixels: &mut [u32],
    width: i32,
    height: i32,
    (x, y, w, h): (i32, i32, i32, i32),
    word: &str,
    scale: i32,
    alpha: f64,
    style: &SceneStyle,
    radius: f64,
    ink: Rgb,
    clip: Option<(i32, i32, i32, i32)>,
) {
    let (top, bottom) = (style.gradient_start, style.gradient_end);
    // The word: one glyph-column of gap between letters — N
    // letters span (N*6 - 1) columns. The width is COMPUTED from
    // the word (the set-master's words differ: "set" is 3, "save"
    // is 4), so the box can never drift from the text it centers.
    // The .max(0) is night-compact-1's: the tree panel paints as
    // an empty word (fill only, no ink), and N=0 would span a
    // negative width; clamped, the panel is a plain box.
    let word_w = (word.chars().count() as i32 * 6 - 1).max(0) * scale;
    // The word box in the BOX'S OWN FRAME (lx/ly below are
    // box-frame: px - x, py - y). The first draft of this craft
    // added x/y here and the word never painted — the mixed frames
    // made `lx >= gx0` always false at any canvas size
    // (night-masterzen-3, the owner's "empty pills" report).
    let gx0 = (w - word_w) / 2;
    let gy0 = (h - font::GLYPH_H as i32 * scale) / 2;

    // The paint bounds: the buffer's own clip, narrowed to the
    // caller's viewport when one stands (the scroll law).
    let x0 = x.clamp(0, width).max(clip.map(|c| c.0).unwrap_or(i32::MIN));
    let x1 = (x + w)
        .clamp(0, width)
        .min(clip.map(|c| c.2).unwrap_or(i32::MAX));
    let y0 = y
        .clamp(0, height)
        .max(clip.map(|c| c.1).unwrap_or(i32::MIN));
    let y1 = (y + h)
        .clamp(0, height)
        .min(clip.map(|c| c.3).unwrap_or(i32::MAX));
    for py in y0..y1 {
        for px in x0..x1 {
            let lx = px - x;
            let ly = py - y;
            // The rounded box: the core rectangle plus four
            // corner circles of the box's radius.
            let cx = f64::from(lx) + 0.5;
            let cy = f64::from(ly) + 0.5;
            let r_edge = if cx < radius && cy < radius {
                ((cx - radius) * (cx - radius) + (cy - radius) * (cy - radius)).sqrt()
            } else if cx > f64::from(w) - radius && cy < radius {
                let e = f64::from(w) - radius;
                ((cx - e) * (cx - e) + (cy - radius) * (cy - radius)).sqrt()
            } else if cx < radius && cy > f64::from(h) - radius {
                let e = f64::from(h) - radius;
                ((cx - radius) * (cx - radius) + (cy - e) * (cy - e)).sqrt()
            } else if cx > f64::from(w) - radius && cy > f64::from(h) - radius {
                let ex = f64::from(w) - radius;
                let ey = f64::from(h) - radius;
                ((cx - ex) * (cx - ex) + (cy - ey) * (cy - ey)).sqrt()
            } else {
                0.0
            };
            if r_edge > radius {
                continue;
            }
            let t = (f64::from(ly) + 0.5) / f64::from(h);
            let mut color = top.lerp(bottom, t);
            // The word's ink.
            let in_word = lx >= gx0
                && lx < gx0 + word_w
                && ly >= gy0
                && ly < gy0 + font::GLYPH_H as i32 * scale;
            if in_word {
                let col = ((lx - gx0) / scale) as u32;
                let within = col % 6;
                let cell = (col / 6) as usize;
                if within < font::GLYPH_W
                    && let Some(ch) = word.chars().nth(cell)
                    && let Some(glyph) = font::oqs_glyph(ch)
                    && (glyph[((ly - gy0) / scale) as usize] & (1 << (font::GLYPH_W - 1 - within)))
                        != 0
                {
                    color = ink;
                }
            }
            let index = (py * width + px) as usize;
            if index < pixels.len() {
                pixels[index] = premultiplied(color, alpha);
            }
        }
    }
}

/// Paint one plain word — text without a box (the window's label
/// rows: the title, the copyright, the section headers, the live
/// values). The same glyph law every chrome word rides, the ink the
/// letter's own, no fill, no rounding — the scrim behind it is the
/// panel's, not the word's. The optional clip narrows the paint
/// bounds (the scroll law's viewport, night-cybergym-4).
#[allow(clippy::too_many_arguments)]
fn paint_word(
    pixels: &mut [u32],
    width: i32,
    height: i32,
    rect: (i32, i32, i32, i32),
    word: &str,
    scale: i32,
    alpha: f64,
    clip: Option<(i32, i32, i32, i32)>,
) {
    paint_word_face(
        pixels,
        width,
        height,
        rect,
        word,
        scale,
        alpha,
        clip,
        // night-cybergym-8, the oQs face: the overlay's whole text
        // estate rides oxyzenQ-systems oQs — the local
        // Monaspace-Krypton-inspired face; there is no second
        // table to choose anymore, the parameter stays because the
        // arrows and any future face keep their own lane.
        font::oqs_glyph,
    );
}

/// The face-lawed twin (night-cybergym-4): the same word craft
/// with the CALLER's glyph table — a custom face keeps its own
/// lane. One geometry law, any face.
#[allow(clippy::too_many_arguments)]
fn paint_word_face(
    pixels: &mut [u32],
    width: i32,
    height: i32,
    (x, y, _w, h): (i32, i32, i32, i32),
    word: &str,
    scale: i32,
    alpha: f64,
    clip: Option<(i32, i32, i32, i32)>,
    face: fn(char) -> Option<[u8; 7]>,
) {
    let word_w = (word.chars().count() as i32 * 6 - 1).max(0) * scale;
    let gy0 = (h - font::GLYPH_H as i32 * scale) / 2;
    let x1 = (x + word_w)
        .clamp(0, width)
        .min(clip.map(|c| c.2).unwrap_or(i32::MAX));
    let y1 = (y + h)
        .clamp(0, height)
        .min(clip.map(|c| c.3).unwrap_or(i32::MAX));
    let y0 = y
        .clamp(0, height)
        .max(clip.map(|c| c.1).unwrap_or(i32::MIN));
    let x0 = x.clamp(0, width).max(clip.map(|c| c.0).unwrap_or(i32::MIN));
    for py in y0..y1 {
        for px in x0..x1 {
            let lx = px - x;
            let ly = py - y;
            let in_word =
                lx >= 0 && lx < word_w && ly >= gy0 && ly < gy0 + font::GLYPH_H as i32 * scale;
            if in_word {
                let col = (lx / scale) as u32;
                let within = col % 6;
                let cell_index = (col / 6) as usize;
                if within < font::GLYPH_W
                    && let Some(ch) = word.chars().nth(cell_index)
                    && let Some(glyph) = face(ch)
                    && (glyph[((ly - gy0) / scale) as usize] & (1 << (font::GLYPH_W - 1 - within)))
                        != 0
                {
                    let index = (py * width + px) as usize;
                    if index < pixels.len() {
                        pixels[index] = premultiplied(LETTER_INK, alpha);
                    }
                }
            }
        }
    }
}

/// Paint the oxyzenQ-77ADC window (night-masterzen-3): ONE complete
/// floating panel, centered — the dark scrim box with the menu
/// window's own rounding (radius 14, the sheet's law), the label
/// rows as plain text on it, and the cell rows as the pill craft
/// (the word boxes, the color swatches painting their own fills).
/// The dim law rides the shared surface (the cell that does not
/// apply renders dimmed: the eye sees what the click would do).
fn paint_window(
    pixels: &mut [u32],
    width: i32,
    height: i32,
    chrome: &Chrome,
    base: &SceneStyle,
    fade: f64,
) {
    let Some(view) = &chrome.window else { return };
    // The fade rides the opacity alone (night-cybergym-12): the
    // whole panel — its rim, its black scrim, every row's ink —
    // eases out together; the geometry, the glyphs' shapes, and
    // the hit-test never move.
    let faded = SceneStyle {
        opacity: base.opacity * fade,
        ..*base
    };
    let style = &faded;
    let (panel, grip, cells, labels) = window_surface(
        view,
        width,
        height,
        chrome.window_origin,
        chrome.window_scroll,
    );
    // The frame's viewport (night-cybergym-4, the scroll law): the
    // scrolling content clips to this band; the header and the
    // footer never clip (they are the frame, not the content).
    let (viewport_top, viewport_bottom) = window_viewport(panel);
    let viewport = (panel.0, viewport_top, panel.0 + panel.2, viewport_bottom);
    // The footer's boundary in the cells vec: the LAST
    // SHEET_FOOTER_CELLS cells are the pinned footer (close,
    // turn-off) — everything before them is scrolling content.
    let footer_from = cells.len().saturating_sub(SHEET_FOOTER_CELLS);
    // The engraved border (night-cybergym-3, the owner's law): a
    // grey rim, 2 px, rounded with the panel's own craft — painted
    // from a CONSTANT, so no theme and no custom color can touch it
    // (by design, disengaja). The rim rides under the panel: a
    // slightly larger grey box, the black panel over its center.
    let (bx, by, bw, bh) = panel;
    let mut rim_style = *style;
    rim_style.gradient_start = WINDOW_BORDER_GREY;
    rim_style.gradient_end = WINDOW_BORDER_GREY;
    paint_word_box(
        pixels,
        width,
        height,
        (bx - 2, by - 2, bw + 4, bh + 4),
        "",
        3,
        style.opacity,
        &rim_style,
        16.0,
    );
    // The panel box: the PURE BLACK scrim (night-masterzen-4, the
    // owner's law: "background floating window keep netral
    // blur/solid gradient pure black, to avoid conflict colors" —
    // the old scrim lerped the active color toward black, so a
    // warm theme warmed the window behind its rows; the window is
    // the control center, NETRAL whatever the theme, and a
    // compositor blur is not a thing a shm renderer can buy
    // honestly — the solid is), with the floating menu's
    // own rounding (the owner's engrave: "rounding floating window
    // is correct, like on function button menu").
    let mut panel_style = *style;
    panel_style.gradient_start = BLACK;
    panel_style.gradient_end = BLACK;
    paint_word_box(
        pixels,
        width,
        height,
        panel,
        "",
        3,
        style.opacity,
        &panel_style,
        14.0,
    );
    let pill_scale = ((SHEET_ROW_H - 8) / 7).max(1);
    // The grip (night-cybergym-3, the drag-by-header law): the
    // owner's header strip. night-cybergym-4's SOLID law holds (a
    // handle reads as furniture, and furniture is solid, never a
    // translucent wash); night-cybergym-5's revision retired the
    // dashes word (the owner's ask: "drop the top header's '------',
    // change it to a simple two 'Q'"), and night-cybergym-9 retires
    // the two Q glyphs in turn (the owner's ask: "remove the header's
    // two Q, leave it plain but still movable") — the strip stands
    // PLAIN, the deep grey band
    // its own face. The whole row stays the drag handle: press it
    // anywhere to move the window.
    {
        let (gx, gy, gw, gh) = grip;
        // The header band's deep grey (night-cybergym-7, the
        // owner's ask): the strip dims under the rim's own grey —
        // the SOLID law holds (a handle reads as furniture, and
        // furniture is solid, never a translucent wash).
        let mut grip_style = *style;
        grip_style.gradient_start = WINDOW_HEADER_GREY;
        grip_style.gradient_end = WINDOW_HEADER_GREY;
        paint_word_box(
            pixels,
            width,
            height,
            (gx, gy, gw, gh),
            "",
            2,
            style.opacity,
            &grip_style,
            6.0,
        );
    }
    // The labels: plain text, the letter's own ink, riding the
    // panel's scrim (a touch dimmer than the cells — the labels
    // name, the cells act). The BANNER trio rides the header (never
    // clipped); the content labels ride the viewport's clip.
    // night-cybergym-8, the oQs size hierarchy: every label paints
    // at the scale its row carries — the brand line and the section
    // titles lead a tier above the body, one paint law for both
    // (the old index-0 special case died with the carried scale:
    // the face is ONE face now, only the size differs).
    let header_labels = SHEET_HEADER_ROWS as usize - 1; // the grip is not a label
    // The footer's own labels (night-cybergym-7, narrowed by
    // night-cybergym-10): the LAST SHEET_FOOTER_LABELS labels — the
    // version row alone, the dash label retired with its row — are
    // pinned chrome like the footer cells. INDEX-based,
    // never geometry: a deep content label sits below the footer
    // band at scroll zero too, and a geometry test would unclip
    // the whole deep estate under the rim (the leak the scrolled-
    // content pin caught in the first draft).
    let footer_labels_from = labels.len().saturating_sub(SHEET_FOOTER_LABELS);
    for (index, label) in labels.iter().enumerate() {
        let clip = if index < header_labels || index >= footer_labels_from {
            None
        } else {
            Some(viewport)
        };
        if label.rule {
            // The rule line (night-cybergym-9, the owner's ask:
            // "the content has a gap/border sub-box ... use a smooth
            // line like the bottom-border indicator's style"):
            // the height-resize handle's own craft laid
            // horizontal — a smooth 4 px bar, radius 2, spanning
            // the content's width, riding its row's vertical
            // center. The furniture law: the border's own grey,
            // the scene's own opacity, never the label dim, never
            // a letter. The scrollable rules clip to the viewport
            // (the label loop's own clip law); the banner's rule
            // rides the header unclipped.
            let (rx, ry, rw, rh) = label.rect;
            let bar_h = 4;
            let rule_style = SceneStyle {
                gradient_start: WINDOW_BORDER_GREY,
                gradient_end: WINDOW_BORDER_GREY,
                ..*style
            };
            paint_word_box_clipped(
                pixels,
                width,
                height,
                (rx, ry + (rh - bar_h) / 2, rw, bar_h),
                "",
                1,
                style.opacity,
                &rule_style,
                2.0,
                LETTER_INK,
                clip,
            );
            continue;
        }
        paint_word(
            pixels,
            width,
            height,
            label.rect,
            &label.word,
            label.scale,
            style.opacity * 0.85,
            clip,
        );
    }
    for (index, cell) in cells.iter().enumerate() {
        // night-cybergym-4, the SOLID law (the owner's report:
        // "transparent background masih ada di beberapa button"): a
        // cell's BOX never rides below the scene's own opacity — the
        // dim law dims the INK, and no lane leaves a translucent hole
        // the eye reads as a missing button. Only the fade row's own
        // knob (the scene opacity) may soften the window, all of it
        // together.
        let alpha = style.opacity;
        // The scroll law: content cells clip to the viewport; the
        // pinned footer never clips.
        let cell_clip = (index < footer_from).then_some(viewport);
        // The press sink (night-cybergym-3, the premium touch): the
        // pressed cell paints two rows lower — "turun sedikit, lalu
        // balik lagi". The rect itself never moves (the hit-test
        // stays honest); only the ink sinks. The match rides the
        // cell's ACTION (the identity that survives its own click's
        // relayout), never a stale rect. night-cybergym-13: the
        // bubble-animation's own lift rides on top — every pressed
        // cell and every pressed bubble move on ONE clock.
        let mut rect = cell.rect;
        if chrome.window_press.as_ref() == Some(&cell.action) {
            let motion = MotionPaint::resolve(chrome.motion, chrome.motion_ms);
            rect.1 += PRESS_SINK_PX + motion.lift;
        }
        if let Some(blink_color) = cell.blink {
            // The blink law (night-cybergym-7, the owner's
            // two-color ask): the refused field paints its own
            // deep dimmed color, SOLID, dark ink — RED the invalid
            // input, YELLOW the taken key — immune to every
            // theme and custom color (a field's verdict color,
            // never a button style; the exit verbs' tone lane
            // retired at night-cybergym-11). The phase (the blip)
            // rides the view's blink flag; the tick flips it until
            // a correct confirm clears the refusal.
            let mut blink_style = *style;
            blink_style.gradient_start = match blink_color {
                EditBlink::Red => BLINK_RED,
                EditBlink::Yellow => BLINK_YELLOW,
            };
            blink_style.gradient_end = blink_style.gradient_start;
            paint_word_box_clipped(
                pixels,
                width,
                height,
                rect,
                &cell.word,
                pill_scale,
                alpha,
                &blink_style,
                10.0,
                BLACK,
                cell_clip,
            );
        } else if let Some(color) = cell.fill {
            // A swatch: the fill IS the saved color (a flat pair,
            // the pill's gradient pinned at the slot's own value).
            // night-cybergym-3, the 'ti' leak fix: the active slot
            // used to carry "[active]" as its WORD, and the word
            // overflows a 30 px swatch — the middle glyphs ("ti")
            // painted over the NEXT swatch, riding along with every
            // switch (the owner watched a two-glyph ghost in the
            // grey slot). The mark is now an INK DOT inside the
            // swatch's own box: nothing leaves its rect, whatever
            // the lane carries.
            let mut swatch_style = *style;
            swatch_style.gradient_start = color;
            swatch_style.gradient_end = color;
            let active = !cell.word.is_empty();
            paint_word_box_clipped(
                pixels,
                width,
                height,
                rect,
                "",
                pill_scale,
                alpha,
                &swatch_style,
                8.0,
                LETTER_INK,
                cell_clip,
            );
            if active {
                // The active mark: a white dot at the swatch's
                // center (6 px, inside the box — the eye reads the
                // mark, the rect keeps its own pixels), clipped to
                // the viewport when the row scrolls (the scroll
                // law's own discipline).
                let (x, y, w, h) = rect;
                let (vy0, vy1) = cell_clip.map_or((i32::MIN, i32::MAX), |c| (c.1, c.3));
                let dot = 6;
                let dx = x + (w - dot) / 2;
                let dy = y + (h - dot) / 2;
                for py in dy..dy + dot {
                    for px in dx..dx + dot {
                        if px >= 0 && py >= 0 && px < width && py < height && py >= vy0 && py < vy1
                        {
                            let index = (py * width + px) as usize;
                            pixels[index] = premultiplied(LETTER_INK, alpha);
                        }
                    }
                }
            }
        } else if cell.dimmed {
            // night-cybergym-3, the owner's dim law: a cell that
            // does not apply (no session to de-session, no custom
            // to drop, the live canvas already the active preset)
            // paints DIMMED BLACK — a solid dark box with dim ink,
            // not the old alpha-transparent gradient over the scrim
            // (hard to see). The eye sees a dead button as a
            // button, not as a hole. night-cybergym-4, the solid
            // law's completion: the box rides FULL alpha and the
            // DIM rides the ink alone (the letter walked halfway to
            // black) — a translucent box over the panel's rim read
            // as a missing button, exactly the wash the owner
            // hunted out of the window.
            let mut dim_style = *style;
            dim_style.gradient_start = BLACK;
            dim_style.gradient_end = BLACK;
            paint_word_box_clipped(
                pixels,
                width,
                height,
                rect,
                &cell.word,
                pill_scale,
                alpha,
                &dim_style,
                10.0,
                dim_ink(),
                cell_clip,
            );
        } else {
            paint_word_box_clipped(
                pixels, width, height, rect, &cell.word, pill_scale, alpha, style, 10.0,
                LETTER_INK, cell_clip,
            );
        }
    }
    // The viewport's floor line (night-cybergym-9, the owner's ask:
    // "and below it, above the close button, because the last gap
    // boundary is there"): the content sub-box's LAST boundary
    // — a smooth 4 px bar spanning the content's width, pinned at
    // the band's top (night-cybergym-10: the band is the footer
    // gap's own 10 px — [`SHEET_FOOTER_GAP`], no longer the content
    // seams' 5 px, so clean air stands between the bar's bottom
    // edge and the close row's top instead of ONE pixel). The frame
    // furniture law: the border's own grey, solid, painted after
    // the content (it never moves with the scroll) and outside the
    // viewport's clip (the content ends AT the floor, the bar rides
    // the band below it — nothing overlaps, whatever the scroll).
    {
        let (bx, _by, bw, _bh) = panel;
        let bar_h = 4;
        let mut floor_style = *style;
        floor_style.gradient_start = WINDOW_BORDER_GREY;
        floor_style.gradient_end = WINDOW_BORDER_GREY;
        paint_word_box(
            pixels,
            width,
            height,
            (bx + SHEET_PAD, viewport_bottom, bw - 2 * SHEET_PAD, bar_h),
            "",
            1,
            style.opacity,
            &floor_style,
            2.0,
        );
    }
    // The scroll indicator (night-cybergym-7, the owner's ask:
    // "put a line at the right border for the indicator so this can
    // be scrolled, shaped like the line at the bottom center that can
    // be scrolled down"): the thumb riding the right border's inside
    // edge. night-cybergym-9, the owner's revision: "no dots for the
    // scroll dots indicator on the right border — use the same style
    // as the bottom border's height-resize line" — the dashed
    // segments (6 px blobs parted by 4 px gaps, the eye read them
    // as dots) retire for ONE SMOOTH bar: the height-resize
    // handle's own craft stood upright, the same rounded solid the
    // bottom edge speaks. The THUMB: its length is the viewport's
    // own share of the content, its place the scroll's own
    // fraction of the travel — the eye reads how deep the estate
    // runs and where the row stands. Nothing paints while the
    // content fits (a full bar on an unscrollable window is a lie).
    {
        let max = window_scroll_max(view, width, height);
        if max > 0 {
            let track_h = viewport_bottom - viewport_top;
            let content_h = track_h + max;
            // The viewport's share, floored at a finger-visible
            // thumb (a 50-row estate never shrinks it to a hair).
            let thumb_h = ((track_h * track_h) / content_h).max(24).min(track_h);
            let travel = (track_h - thumb_h).max(0);
            let thumb_y = viewport_top + (travel * chrome.window_scroll.max(0)) / max;
            let (bx, _by, bw, _bh) = panel;
            let sx = bx + bw - SHEET_PAD + 2;
            let mut bar_style = *style;
            bar_style.gradient_start = WINDOW_BORDER_GREY;
            bar_style.gradient_end = WINDOW_BORDER_GREY;
            // The smooth thumb: one bar, 4 px wide, the thumb's
            // whole length, radius 2 — the resize handle's own
            // rounded craft, upright.
            paint_word_box(
                pixels,
                width,
                height,
                (sx, thumb_y, 4, thumb_h),
                "",
                1,
                style.opacity,
                &bar_style,
                2.0,
            );
        }
    }
    // The height-resize handle (night-cybergym-5, the owner's
    // height-only-resize ask): a short grey bar centered in the
    // panel's bottom pad — the affordance the eye reads, the hit
    // zone the whole bottom strip carries. The width never resizes
    // (the fixed-frame law); the bar paints the border's own grey,
    // solid, the furniture law the grip rides.
    {
        let (bx, by, bw, bh) = panel;
        let bar_w = 120;
        let bar_h = 4;
        let bar_x = bx + (bw - bar_w) / 2;
        let bar_y = by + bh - SHEET_PAD + 3;
        let mut bar_style = *style;
        bar_style.gradient_start = WINDOW_BORDER_GREY;
        bar_style.gradient_end = WINDOW_BORDER_GREY;
        paint_word_box(
            pixels,
            width,
            height,
            (bar_x, bar_y, bar_w, bar_h),
            "",
            2,
            style.opacity,
            &bar_style,
            2.0,
        );
    }
}

/// Paint the typed-entry strip (the deferred lanes gone live): the
/// field (the buffer or the verdict word, the refusal in the
/// owner's own words), the cell grid (one glyph a cell), and the
/// three action pills (ok / del / exit) — the same rounded-box
/// craft, one geometry law.
fn paint_strip(
    pixels: &mut [u32],
    width: i32,
    height: i32,
    console: (i32, i32),
    entry: &EntryState,
    style: &SceneStyle,
) {
    let surface = strip_surface(console, style.size, width, height, entry.kind);
    // The field: the verdict word is long ("wrong format colors",
    // 19 chars), so it rides scale 2 where the pill words ride 3 —
    // the field is the strip's own wide box, not a 96-px pill.
    paint_word_box(
        pixels,
        width,
        height,
        surface.field,
        entry.field_word(),
        2,
        style.opacity,
        style,
        10.0,
    );
    for (box_rect, ch) in surface.cells.iter() {
        let word: String = ch.to_string();
        paint_word_box(
            pixels,
            width,
            height,
            *box_rect,
            &word,
            3,
            style.opacity,
            style,
            8.0,
        );
    }
    let pill_scale = ((MENU_PILL_H - 8) / 7).max(1);
    for (word, box_rect) in ["ok", "del", "exit"].iter().zip(surface.actions.iter()) {
        paint_word_box(
            pixels,
            width,
            height,
            *box_rect,
            word,
            pill_scale,
            style.opacity,
            style,
            10.0,
        );
    }
}

/// The shape engine (night-masterzen-2, oxyzenQ-77ADC): the signed
/// distance to a shape's boundary, centered coordinates, `r` the
/// shape's circumradius (the box's half). `d <= 0` is inside;
/// `d <= 0 && d > -ring_w` is the ring band. The seven shapes:
///
/// - the circle (the original bubble): `hypot - r`;
/// - the hexagon (the default): pointy-top, the three band
///   constraints at 0/60/120 degrees, inradius `r*sqrt(3)/2`;
/// - the rounded square: the standard rounded-rect SDF (half-size
///   `0.98r`, corner `0.35r`) — the fullest shape in the box;
/// - the octagon: the regular eight-gon, inradius `r*cos(22.5)`;
/// - the cut-corner square (cyberpunk 45 degrees): the square with
///   TWO asymmetric corner cuts — the top-left deep, the
///   bottom-right shallow — the silhouette that reads cyberpunk;
/// - the orion (night-masterzen-3, the owner's list): the
///   four-point star — the L^0.6 ball, a diamond whose sides pull
///   concave, tips on the axes at the circumradius, the sparkle
///   silhouette;
/// - the box (night-masterzen-3): the plain square — the walls
///   straight, the corners sharp, half-size `r/sqrt(2)` so the
///   corners ride the circumradius like every other shape's
///   extremes (the inscribed law).
///
/// Pure, pinned by the scene tests (each style's fill count is
/// distinct; the ring and the glyph ride every shape).
///
/// The shape engine's own constants — lifted (night-cybergym-6,
/// oQs DEEP, the owner's pick) from the SDF's arms to named
/// laws so each silhouette and the glyph-fit law below share the
/// one number: a shape and its letter's cell can never drift apart
/// (the orion's ORION_P precedent, now the estate's discipline).
///
/// The orion's power exponent (night-cybergym-6, lifted from the
/// SDF's own arm to a named constant): the L^0.6 ball — the star's
/// silhouette law and its glyph-fit law share the one number, so
/// the letter's cell and the shape's waist can never drift apart.
const ORION_P: f64 = 0.6;

/// The hexagon's inradius factor and plane normal: sqrt(3)/2.
const HEX_SIN_60: f64 = 0.866_025_4;

/// The rounded square's half-extent factor.
const ROUNDED_HALF: f64 = 0.98;

/// The rounded square's corner radius factor.
const ROUNDED_CORNER: f64 = 0.35;

/// The octagon's inradius factor: cos(22.5 degrees).
const OCT_INRADIUS: f64 = 0.923_879_5;

/// The cut-corner square's half-extent factor.
const CUT_HALF: f64 = 0.82;

/// The cut's deep top-left plane depth (a fraction of the half-extent).
const CUT_TL: f64 = 0.7;

/// The cut's shallow bottom-right plane depth (a fraction of the half-extent).
const CUT_BR: f64 = 0.42;

/// The glyph cell's half-extents the inscribed laws share: five
/// wide, seven tall — the 5x7 glyph domain's own proportion.
const CELL_HALF_W: f64 = 2.5;
const CELL_HALF_H: f64 = 3.5;

fn shape_sdf(shape: crate::settings::AdcStyle, dx: f64, dy: f64, r: f64) -> f64 {
    match shape {
        crate::settings::AdcStyle::Circle => (dx * dx + dy * dy).sqrt() - r,
        crate::settings::AdcStyle::Hexagon => {
            let a = r * HEX_SIN_60;
            let b1 = (dx * 0.5 + dy * HEX_SIN_60).abs();
            let b2 = (dx * 0.5 - dy * HEX_SIN_60).abs();
            dx.abs().max(b1).max(b2) - a
        }
        crate::settings::AdcStyle::Rounded => {
            let a = r * ROUNDED_HALF;
            let c = r * ROUNDED_CORNER;
            let qx = dx.abs() - (a - c);
            let qy = dy.abs() - (a - c);
            let corner = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
            corner + qx.max(qy).min(0.0) - c
        }
        crate::settings::AdcStyle::Octagon => {
            let i = r * OCT_INRADIUS;
            let diag = (dx.abs() + dy.abs()) * std::f64::consts::FRAC_1_SQRT_2;
            dx.abs().max(dy.abs()).max(diag) - i
        }
        crate::settings::AdcStyle::OQs => {
            let a = r * CUT_HALF;
            let cut_tl = a * CUT_TL;
            let cut_br = a * CUT_BR;
            let square = dx.abs().max(dy.abs()) - a;
            // The 45-degree cuts: top-left (deep) and bottom-right
            // (shallow) — the diagonal planes.
            let tl = -(dx + dy) - (2.0 * a - cut_tl);
            let br = (dx + dy) - (2.0 * a - cut_br);
            square.max(tl).max(br)
        }
        crate::settings::AdcStyle::Orion => {
            // The L^p ball with p < 1: a diamond whose sides curve
            // CONCAVE (p = 0.6 — the waist pulls to ~0.45r while the
            // tips stay at r). The power form is not a true distance
            // near the tips (the field steepens there), which the
            // ring reads as a taper — the star's own craft.
            let p = ORION_P;
            (dx.abs().powf(p) + dy.abs().powf(p)).powf(1.0 / p) - r
        }
        crate::settings::AdcStyle::Box => {
            let a = r * std::f64::consts::FRAC_1_SQRT_2;
            dx.abs().max(dy.abs()) - a
        }
    }
}

/// The glyph's scale law (night-cybergym-6, oQs DEEP — the
/// owner's pick): EVERY shape's letter rides the shape's own
/// INSCRIBED cell — the largest 5x7-proportioned box whose corners
/// stay inside the silhouette, each branch sized from the same
/// constants the shape's own SDF paints from (the orion's
/// whole-letter law, generalized to the whole estate). No ink is
/// ever clipped by any silhouette, at any size, for any glyph —
/// the retired box-band law (the inner square from the ring and a
/// pixel of breathing room) clipped the corner-inkers' stem tips
/// on the cut's deep plane at the default size, and above 48 px it
/// clipped even 'a' on the box and hexagon (up to ~3% at 64/96,
/// the audit's measurements). The 12 px floor keeps the orion's
/// honest clamp: no 5x7 cell rides any 12 px star body; the floor
/// clamps at scale 1 and clips, documented.
pub(crate) fn glyph_scale_for(shape: crate::settings::AdcStyle, size: i32) -> i32 {
    let r = f64::from(size) / 2.0;
    let (cx, cy) = (CELL_HALF_W, CELL_HALF_H);
    let k = match shape {
        // The circle: the cell corner's Euclidean reach binds.
        crate::settings::AdcStyle::Circle => r / (cx * cx + cy * cy).sqrt(),
        // The box: the straight wall under the cell's taller half.
        crate::settings::AdcStyle::Box => r * std::f64::consts::FRAC_1_SQRT_2 / cy,
        // The hexagon: the 60-degree plane at the (+x, +y) cell
        // corner binds — the wall (a / cx) and the mirrored plane
        // (a / (sin60*cy - 0.5*cx)) both sit slacker by 70%+.
        crate::settings::AdcStyle::Hexagon => r * HEX_SIN_60 / (0.5 * cx + HEX_SIN_60 * cy),
        // The octagon: the 45-degree plane at the (+x, +y) cell
        // corner binds — the axis wall (i / cy) sits slacker.
        crate::settings::AdcStyle::Octagon => {
            r * OCT_INRADIUS * std::f64::consts::SQRT_2 / (cx + cy)
        }
        // The rounded square: the cell corner rides the corner-arc
        // circle — centered at (a - c, a - c), radius c — and the
        // arc's upper root binds: (cx*k - q)^2 + (cy*k - q)^2 <=
        // c^2 with q = a - c, the taller half carrying the 12 in
        // 2*(cx+cy)*q and the 18.5 in cx^2 + cy^2. The straight
        // wall's own ceiling (a / cy) sits just above the root and
        // only governs the band below the arc's entry, where the
        // root already fits.
        crate::settings::AdcStyle::Rounded => {
            let (a, c) = (r * ROUNDED_HALF, r * ROUNDED_CORNER);
            let q = a - c;
            (q * 12.0 + (74.0 * c * c - 4.0 * q * q).sqrt()) / 37.0
        }
        // The cut: three budgets the four cell corners spend — the
        // wall (a / cy), the shallow bottom-right plane at the
        // (+x, +y) corner, and the deep top-left plane at the
        // (-x, -y) corner. The deep cut binds (the others sit
        // slacker by 30%+); the min carries the law without asking
        // the reader to trust the ordering.
        crate::settings::AdcStyle::OQs => {
            let a = r * CUT_HALF;
            let wall = a / cy;
            let tl = a * (2.0 - CUT_TL) / (cx + cy);
            let br = a * (2.0 - CUT_BR) / (cx + cy);
            wall.min(tl).min(br)
        }
        // The orion: the L^p ball's own diagonal — the star's law
        // since the whole-letter fix, unchanged.
        crate::settings::AdcStyle::Orion => {
            let cell_diagonal =
                (CELL_HALF_W.powf(ORION_P) + CELL_HALF_H.powf(ORION_P)).powf(1.0 / ORION_P);
            r / cell_diagonal
        }
    };
    (k as i32).max(1)
}

// The paint twin carries the same allowance as the frame above:
// one flat value, eight fields of one bubble's render, not a
// design smell.
//
// night-cybergym-8, the emergence's `warp`: `Some((dx, dy, alpha))`
// shifts the PAINT box and scales its opacity — the black-hole
// birth's drift. The hit-test, the touch centers, and the carry
// math all ride the HOME box; the warp is paint-only.
#[allow(clippy::too_many_arguments)]
fn paint_bubble(
    pixels: &mut [u32],
    width: i32,
    height: i32,
    bubble: &crate::config::Bubble,
    pressed: &[crate::keys::Key],
    grabbed: Option<crate::keys::Key>,
    selected: Option<crate::keys::Key>,
    style: &SceneStyle,
    warp: Option<(i32, i32, f64)>,
    motion: MotionPaint,
) {
    let size = style.size;
    // The warp: the emergence's drift — the paint box shifts by
    // the travel's remainder and the opacity scales by the
    // fade-in (the home box's geometry is the only truth the
    // interaction lanes ever read).
    let (warp_dx, warp_dy, warp_alpha) = warp.unwrap_or((0, 0, 1.0));
    let is_pressed = pressed.contains(&bubble.key);
    let is_grabbed = grabbed == Some(bubble.key);
    // The press motion (night-cybergym-13): the sheet's named motion
    // rides ONLY the pressed ink — the release lands home on the next
    // frame. The bubble's PLACE never moves (the hit-test and the
    // touch center stay honest) — only the paint does.
    let opacity = style.opacity
        * warp_alpha.clamp(0.0, 1.0)
        * (1.0 + if is_pressed { motion.brighten } else { 0.0 });
    let center = f64::from(size) / 2.0;
    let radius = center + if is_pressed { motion.radius_delta } else { 0.0 };
    let ring_w = (size / 12).max(2) as f64;
    // The press sink (night-cybergym-3, the premium touch — the
    // owner's ask: "when I press the keyboard key a on the bubble
    // with the a icon, it has a click effect"): the pressed bubble's
    // ink paints a couple of rows lower and returns on the keyup,
    // long-standing brighten. The motion's own lift rides on top:
    // the aurora's negative lift carries the ink UP — the "rise
    // and fall when pressed" the owner asked for.
    let sink = if is_pressed {
        PRESS_SINK_PX + motion.lift
    } else {
        0
    };

    // The palette: the vertical gradient walk (start at the top,
    // end at the bottom), brightened under the key's press, with the
    // ring chosen by the scene's mode.
    let (mut top, mut bottom) = (style.gradient_start, style.gradient_end);
    if is_pressed {
        top = top.lerp(WHITE, 0.25 + motion.brighten);
        bottom = bottom.lerp(WHITE, 0.25 + motion.brighten);
    }
    let ring = if is_grabbed {
        WHITE
    } else if selected == Some(bubble.key) {
        SELECTION_GREEN
    } else if style.edit_mode {
        top.lerp(WHITE, 0.45)
    } else {
        top.lerp(BLACK, 0.35)
    };
    let ring_grab_extra = if is_grabbed { 1.0 } else { 0.0 };

    // The glyph scale: the shape's own inscribed cell — every
    // corner-inker rides whole, no silhouette ever clips the ink.
    let glyph_scale = glyph_scale_for(style.shape, size);
    let glyph_w = font::GLYPH_W as i32 * glyph_scale;
    let glyph_h = font::GLYPH_H as i32 * glyph_scale;

    // The bubble's own glyph, hoisted from the walk (the optical
    // centering below reads it, and the loop no longer re-resolves
    // it): an arrow-INJECT bubble carries its arrow (the direction
    // it moves a character — the function is what the eye needs
    // mid-game), an arrow-KEYED bubble carries its key's own arrow
    // (night-cybergym-3: the key IS the arrow button), and a
    // character bubble its trigger's glyph.
    let glyph = match arrow_kind(bubble.inject) {
        Some(kind) => Some(font::arrow_glyph(kind)),
        None => match bubble.key {
            crate::keys::Key::Arrow(arrow) => Some(font::arrow_glyph(arrow_kind_of(arrow))),
            crate::keys::Key::Char(c) => font::oqs_glyph(c),
        },
    };
    // The optical centering (night-cybergym-6, oQs DEEP — the
    // owner's pick): a lone x-height letter rode its ink mass a
    // row below the cell's middle (the table's own signature: the
    // x-height letters leave rows 0-1 blank so a WORD's shared
    // baseline reads — inside a round bubble, a lone letter reads
    // low). The box lifts half a row so the mass sits centered;
    // words keep the shared baseline (the window's strips and
    // labels never ride this law), and neither do the marks — the
    // minus at the center row and the underscore at the baseline
    // are already their own optical law. The glyph's own table
    // decides (rows 0-1 blank AND the bubble's key a lowercase
    // letter): the arrows, the digits, and the ascenders keep the
    // geometric seat.
    let x_height = matches!(bubble.key, crate::keys::Key::Char(c) if c.is_ascii_lowercase())
        && glyph.is_some_and(|g| g[0] == 0 && g[1] == 0);
    let gy_lift = i32::from(x_height) * (glyph_scale / 2);

    // The bounding box, clipped to the buffer (the sink shifts the
    // PAINT, so the box sinks with it; the birth's warp shifts it
    // the same way — the home box's truth stays the hit-test's).
    let x0 = (bubble.x + warp_dx).clamp(0, width);
    let x1 = (bubble.x + warp_dx + size).clamp(0, width);
    let y0 = (bubble.y + sink + warp_dy).clamp(0, height);
    let y1 = (bubble.y + sink + warp_dy + size).clamp(0, height);

    for py in y0..y1 {
        for px in x0..x1 {
            // The pixel's position in the bubble's own frame.
            let lx = px - bubble.x - warp_dx;
            let ly = py - bubble.y - sink - warp_dy;
            let dx = f64::from(lx) + 0.5 - center;
            let dy = f64::from(ly) + 0.5 - center;
            // The shape engine: one SDF serves every style — inside
            // is the fill, the last ring_w is the ring, outside is
            // nothing (the buffer stays transparent — the scene
            // never overwrites).
            let d = shape_sdf(style.shape, dx, dy, radius);
            let color = if d <= 0.0 && d > -(ring_w + ring_grab_extra) {
                // The comet (night-cybergym-13): a bright highlight
                // rides the rim at the orbit's own angle — the one
                // ring pixel that answers WHITE while the key holds.
                if is_pressed && let Some(orbit) = motion.orbit {
                    let angle = dy.atan2(dx);
                    let mut delta = (angle - orbit).abs();
                    if delta > std::f64::consts::PI {
                        delta = std::f64::consts::TAU - delta;
                    }
                    if delta < 0.45 {
                        Some(WHITE)
                    } else {
                        Some(ring)
                    }
                } else {
                    Some(ring)
                }
            } else if d <= -(ring_w + ring_grab_extra) {
                // The gradient: t walks 0.0 (top) .. 1.0 (bottom).
                let t = (f64::from(ly) + 0.5) / f64::from(size);
                Some(top.lerp(bottom, t))
            } else {
                None
            };
            let Some(mut color) = color else { continue };
            // The letter over the fill: the glyph box sits centered
            // (the x-height letter lifted half a row), and a set
            // glyph pixel answers the ink.
            let gx0 = (size - glyph_w) / 2;
            let gy0 = (size - glyph_h) / 2 - gy_lift;
            let in_glyph = lx >= gx0 && lx < gx0 + glyph_w && ly >= gy0 && ly < gy0 + glyph_h;
            if in_glyph && let Some(glyph) = glyph {
                let col = ((lx - gx0) / glyph_scale) as u32;
                let row = glyph[((ly - gy0) / glyph_scale) as usize];
                if row & (1 << (font::GLYPH_W - 1 - col)) != 0 {
                    color = LETTER_INK;
                }
            }
            let index = (py * width + px) as usize;
            if index < pixels.len() {
                pixels[index] = premultiplied(color, opacity);
            }
        }
    }
}

/// One ARGB8888 (premultiplied) pixel: the color at the scene's
/// opacity. Premultiplication is the wl_shm contract — R/G/B carry
/// their alpha already.
fn premultiplied(color: Rgb, opacity: f64) -> u32 {
    let a = ((opacity.clamp(0.0, 1.0)) * 255.0).round() as u32;
    let m = |channel: u8| -> u32 { (u32::from(channel) * a + 127) / 255 };
    (a << 24) | (m(color.r) << 16) | (m(color.g) << 8) | m(color.b)
}

/// The edit lane's pointer law, pure — the half the scene tests pin
/// without a compositor (night-masterclass-2). A press is judged from
/// three facts only: whether a bubble is carried, which bubble (if
/// any) is selected, and which bubble (if any) sits under the pointer.
/// There is NO clock in the law: night-masterclass-1 judged a carry
/// by two presses inside 500 ms, and on the owner's desktop the
/// verdicts were "press a bubble first" (the rebind arrived after the
/// window) and carries that never followed — a timed gesture is a
/// gesture a human loses.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Press {
    /// The selection becomes the given bubble (`None` = the empty
    /// scene was pressed: the selection clears).
    Select(Option<crate::keys::Key>),
    /// The pressed bubble IS the selection: it attaches to the
    /// pointer. A second press on an already-selected bubble is the
    /// attach, however long the owner took between the two.
    Attach,
    /// A bubble is carried: this press parks it where the pointer is.
    Drop,
}

/// One press's verdict — see [`Press`].
pub fn press_verdict(
    carrying: bool,
    selected: Option<crate::keys::Key>,
    hit: Option<crate::keys::Key>,
) -> Press {
    if carrying {
        Press::Drop
    } else if hit.is_some() && hit == selected {
        Press::Attach
    } else {
        Press::Select(hit)
    }
}

// The release law while a bubble is carried
// (night-masterzen-2): the release ALWAYS settles the carry where
// it stands. The carry exists ONLY while the button is held — no
// attach-without-hold, ever (the retired double-click lane's
// free-cursor follow was the owner's tornado; see the Carry doc).
// The law lives in the pointer dispatch's release arm — a plain
// comment here because it documents a behavior, not an item.

/// The grab offset: where the pointer holds the bubble, in the
/// bubble's own frame (pointer minus top-left). The carry keeps it
/// for its whole life — the bubble never snaps to center itself under
/// the pointer (night-masterclass-1 centered it on attach, which moved
/// every bubble by the distance between the press and its center: the
/// "small jump" the owner saw on every grab). Pure.
pub fn grab_offset(px: i32, py: i32, bubble_x: i32, bubble_y: i32) -> (i32, i32) {
    (px - bubble_x, py - bubble_y)
}

/// The carried bubble's top-left for a pointer position and its grab
/// offset, clamped on screen. Pure.
pub fn carry_pos(
    px: i32,
    py: i32,
    offset_x: i32,
    offset_y: i32,
    width: i32,
    height: i32,
    size: i32,
) -> (i32, i32) {
    clamp_pos(px - offset_x, py - offset_y, width, height, size)
}

/// The completed carries queue: the edit lane's only output. `(key,
/// x, y)` — the bubble's key and the top-left corner it settled at.
/// The caller persists them.
pub type Drops = Vec<(crate::keys::Key, i32, i32)>;

/// The grab's hit-test: the topmost bubble under the pointer, or
/// none. Later bubbles paint on top, so the search walks the list
/// backwards. Pure — the scene tests pin it.
pub fn hit_test(
    bubbles: &[crate::config::Bubble],
    size: i32,
    px: i32,
    py: i32,
) -> Option<crate::keys::Key> {
    bubbles
        .iter()
        .rev()
        .find(|b| px >= b.x && px < b.x + size && py >= b.y && py < b.y + size)
        .map(|b| b.key)
}

/// Clamp a bubble's top-left corner into an output of `width` x
/// `height`: a bubble never parks past the edge. The carry's clamp
/// and the initial placement share the law. Pure.
pub fn clamp_pos(x: i32, y: i32, width: i32, height: i32, size: i32) -> (i32, i32) {
    (
        x.clamp(0, (width - size).max(0)),
        y.clamp(0, (height - size).max(0)),
    )
}

/// The console bubble's margin from the output's edges, px
/// (night-masterzen-2).
pub const CONSOLE_MARGIN_PX: i32 = 12;
/// The set-master's menu stack (night-masterzen-2, oxyzenQ-77ADC): the
/// console's click opens the oxyzenQ-77ADC window — the realtime
/// settings surface, ONE floating panel — and the window's `type`
/// and `add-session` rows open the two entry strips (HexEntry,
/// NameEntry) that carry the typed input, the on-screen cell strip
/// the font grew its digits for. Every open state is MODAL in its
/// input (the whole output's input region: a press outside never
/// falls through) and resolves only on its own verbs (the
/// only-button law, night-cybergym-5): a stray click is swallowed,
/// never a close.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MenuState {
    /// Closed — the console paints alone.
    #[default]
    Closed,
    /// The oxyzenQ-77ADC window (night-masterzen-3, the owner's engrave):
    /// ONE complete floating panel, CENTERED on the canvas until the
    /// header grip parks it elsewhere — every lane the set-master
    /// owns as a row: the main setup rows (save-setup, the float
    /// door, the key list, the edit form, the bubble count steppers,
    /// the sessions), the advanced rows (colors, the seven shapes,
    /// size, fade, the engine, the themes), and the program rows
    /// (the canvas presets, the bubble animation, the opening,
    /// close, turn-off). A single click on the oQs console opens it;
    /// a row's click applies realtime, the window stays open across
    /// its own rows (the tuning law the sheet already carried).
    Window,
    /// The typed-hex entry strip: the # 0-9 a-f cells, the field
    /// with the owner's own verdict words, the ok / del / exit
    /// actions.
    HexEntry,
    /// The session-name entry strip: the a-z 0-9 space cells, the
    /// field with the name laws, the same actions.
    NameEntry,
}

impl MenuState {
    /// The static pill words this state paints, top to bottom —
    /// always none today: the window is its own surface
    /// (window_surface) and the strips are theirs (strip_surface).
    /// The method stays for the tests that pin the empty answer.
    pub fn pills(self) -> &'static [&'static str] {
        match self {
            MenuState::Closed | MenuState::Window | MenuState::HexEntry | MenuState::NameEntry => {
                &[]
            }
        }
    }

    /// True while this state paints a typed-entry strip (the
    /// field/cell surface) instead of the window.
    pub fn is_strip(self) -> bool {
        matches!(self, MenuState::HexEntry | MenuState::NameEntry)
    }

    /// True when any menu state is open (the modal law's flag).
    pub fn is_open(self) -> bool {
        !matches!(self, MenuState::Closed)
    }
}

// =============================================================================
// The compact tree sheet (night-compact-1)
// =============================================================================
//
// The owner's contract, verbatim: the old sheet surfaced its
// settings as one flat row of independent pills — style, size-,
// size+, fade, solid, color, engine — and three of them lied:
// "size-" and "size+" painted the IDENTICAL word (the glyph table
// had no marks, so the operators rendered as nothing), the engine
// pill cycled its profile invisibly (nothing on the screen named
// adaptive from low-latency from balance), and every pill floated
// as its own small box. The compact tree answers with ONE panel:
// a single floating box under the set-master, every setting a ROW
// with its live value ("style: hexagon", "engine: adaptive"), and
// a row's click EXPANDS ITS OWN OPTIONS INLINE — the tree the
// owner drew: "style - list style : hexagon [x] cyber", the
// steppers "[+] 48 [-]", the picker cells carrying their [x] mark.
// One row stands open at a time (the accordion law — the panel
// stays compact), the [x] marks the ACTIVE option (the owner's own
// notation), and the sheet stays open across its own cells (the
// realtime tuning law the old sheet already carried).

/// The click semantics of one window cell (the dispatcher routes by
/// this, never by index — the panel's geometry may wrap).
#[derive(Debug, Clone, PartialEq)]
pub enum SheetAction {
    /// Enter the edit mode's FLOAT scope — the setup-float-position
    /// row: the bubbles carry to their new homes (the click-drag
    /// lane), the window resolves. night-cybergym-4's separation
    /// law carries on half-width: this door owns POSITIONING only —
    /// the rebind lane stays disarmed (a game key pressed mid-drag
    /// can never rewrite a bubble). The old edit-bubble-keys door
    /// retired with the manager (night-cybergym-5): the edit-key
    /// rows ARE the keys lane now — a row's ARM is the explicit
    /// intent no scope gate can beat.
    SetupFloat,
    /// Focus the edit form's number field (night-cybergym-7, the
    /// owner's redesign): bubble-to-edit-no — the keyboard feeds
    /// the digits, the current-key-use indicator follows live. The
    /// form is one state: the buffers and any standing refusal
    /// carry across the field switch.
    FocusEditNo,
    /// Focus the edit form's key field: change-key-to — the
    /// keyboard builds the new key's word (letters append, an
    /// unambiguous stroke replaces).
    FocusEditKey,
    /// The confirm button (night-cybergym-7, the owner's ask:
    /// "confirm perubahan realtime tanpa wait jeda 3 detik seperti
    /// versi old"): the judge runs on the CLICK — a bind lands
    /// live, an invalid input blinks the field red, a taken key
    /// blinks it yellow, and the blink stands until a correct
    /// confirm resolves it.
    ConfirmEdit,
    /// Add one bubble (the count stepper's + lane): the next free
    /// letter, the default mode and inject, a cascade position —
    /// the 50-key law and the free-key law name their refusals.
    AddBubble,
    /// Remove the layout's LAST bubble (the count stepper's -
    /// lane) — deterministic: the indicator row names the count,
    /// the minus walks it down.
    DelBubble,
    /// Save the current setup: settle the edit mode (the same
    /// toggle, the save direction), queue the whole live layout's
    /// config write, and mark the settings dirty.
    SaveSetup,
    /// Load a named session (its layout becomes the live one).
    LoadSession(String),
    /// Open the session-name entry strip (the add-session row); the
    /// commit saves the LIVE layout under the typed name.
    AddSession,
    /// Delete the ACTIVE named session (the del-session row; the
    /// last session may leave — an empty list is legal).
    DelSession,
    /// Apply a shape, realtime.
    SetStyle(crate::settings::AdcStyle),
    /// Step the size, ±4 px (12..=64).
    SizeStep(i32),
    /// Step the fade, ±0.1 — clamped to the owner's 0.3..=1.0 band
    /// (night-cybergym-4: below 0.3 the scene is hard to see).
    FadeStep(f64),
    /// Apply a saved color, realtime.
    SetColor(Rgb),
    /// Make a saved canvas preset the active one (the preset pill's
    /// click — the default-layout coordinate space).
    SetCanvas((u32, u32)),
    /// Open the typed hex strip (the color row's type cell).
    OpenHex,
    /// Free the active color's saved slot (the ten-slot law; the
    /// remove-color row).
    DropColor,
    /// Apply an engine profile, realtime.
    SetEngine(crate::settings::AdcEngine),
    /// Apply a whole-look theme (night-masterzen-4): the gradient
    /// PAIR every bubble paints — realtime, the active color
    /// following the theme's own start (the swatch lane stays
    /// coherent).
    SetTheme(crate::settings::AdcTheme),
    /// Pick the opening cinematic (night-cybergym-13): the choice
    /// SAVES into the [zxq] sheet at once — the click and the save;
    /// both openings are startup shapes, so the selection names the
    /// next start honestly (the owner's own reload verb).
    SetOpening(crate::settings::AdcOpening),
    /// Pick the bubble animation (night-cybergym-13): the choice
    /// applies REALTIME — the very next pressed bubble and pressed
    /// cell ride it, no reload and no turn-off — and saves with the
    /// sheet's dirty flag.
    SetMotion(crate::settings::AdcMotion),
    /// Close the window (the close row — the setup is untouched,
    /// only the panel folds).
    CloseWindow,
    /// Turn zenictra off: the overlay leaves the desktop (the
    /// scene tears down — the same clean exit the compositor-gone
    /// path walks); the tap's on/off stays the CLI verb's lane.
    TurnOff,
}

/// One interactive cell of the tree panel — the shared surface
/// both the paint and the pointer's hit-test read (one geometry
/// law, two consumers, the pill stack's own discipline).
#[derive(Clone)]
pub struct SheetCell {
    /// The cell's box, output coordinates (panel-local fields in the
    /// builder, absolute here).
    pub rect: (i32, i32, i32, i32),
    /// The word the cell paints ("" = a swatch: fill only).
    pub word: String,
    /// Some: a color swatch cell — the fill is the saved color and
    /// the word (the mark) rides its ink; None: a word cell.
    pub fill: Option<Rgb>,
    /// The dim law: the cell that does not apply paints dimmed.
    pub dimmed: bool,
    /// The blink law (night-cybergym-7, the owner's two-color
    /// law): the field carrying a standing refusal blinks its own
    /// color — RED for the invalid input, YELLOW for the taken key
    /// (the collision) — the paint reads the phase the view
    /// carries, the tick flips it, and a correct confirm clears
    /// it. None while no refusal stands.
    pub blink: Option<EditBlink>,
    /// The click's semantics.
    pub action: SheetAction,
}

/// The edit form's view (night-cybergym-7, the owner's
/// redesign): what the form's rows and the blink paint — the
/// focused field, the two typed buffers, and the standing refusal
/// (its field, its color, and the blink's phase — true = the lit
/// half of the blip).
#[derive(Debug, Clone, PartialEq)]
pub struct EditFormView {
    /// The focused field (which one the keyboard feeds).
    pub focus: EditField,
    /// The number field's typed digits ("" = the placeholder's
    /// default, bubble 1).
    pub no_buffer: String,
    /// The key field's typed word ("" = the placeholder "v").
    pub key_buffer: String,
    /// The standing refusal: its field, its color, and the phase
    /// the blip paints (None while no verdict stands).
    pub refusal: Option<(EditField, EditBlink)>,
    /// The blink's phase — the tick flips it at the cadence.
    pub blink_on: bool,
}

/// The sheet's data view (the values the rows and cells paint —
/// a snapshot of the settings' own fields, carried the way the
/// browser's names ride the Chrome; Some while the tree stands).
#[derive(Debug, Clone, PartialEq)]
pub struct WindowView {
    /// The active shape (the style row's live value).
    pub style: crate::settings::AdcStyle,
    /// The live size, 12..=64 px.
    pub size_px: i32,
    /// The live fade, 0.3..=1.0 (the 30% floor, night-cybergym-4).
    pub opacity: f64,
    /// The active engine profile (the oxyzenQ-77ADC row's live
    /// value).
    pub engine: crate::settings::AdcEngine,
    /// The active whole-look theme (night-masterzen-4, the theme
    /// row's live value).
    pub theme: crate::settings::AdcTheme,
    /// The active opening cinematic (night-cybergym-13, the opening
    /// row's live value — the saved choice the [active] mark
    /// follows).
    pub opening: crate::settings::AdcOpening,
    /// The active bubble animation (night-cybergym-13, the motion
    /// row's live value — the choice the [active] mark follows).
    pub motion: crate::settings::AdcMotion,
    /// The active color (the swatch that carries the mark).
    pub color: Rgb,
    /// The saved color slots, at most ten (the swatch cells).
    pub colors: Vec<Rgb>,
    /// The named sessions, at most ten (the session pills).
    pub sessions: Vec<String>,
    /// The ACTIVE session's name (the pill that carries [active];
    /// None = the live setup, no session named yet).
    pub active_session: Option<String>,
    /// The live bubbles' keys, in layout order (the key list rows'
    /// own estate — one row per live bubble, the counter above
    /// them).
    pub bubble_keys: Vec<crate::keys::Key>,
    /// The edit form (night-cybergym-7): the focused field, its
    /// typed buffers, and the standing refusal — None while no
    /// field stands focused (the rows still paint, on their
    /// placeholder defaults).
    pub edit_form: Option<EditFormView>,
    /// The canvas presets, at most ten (the canvas rows).
    pub canvases: Vec<(u32, u32)>,
    /// The active canvas preset (the row that carries [active]).
    pub canvas: (u32, u32),
    /// The LIVE output size (the canvas-screen row's own value —
    /// the machine's truth, read from the compositor).
    pub live: (i32, i32),
    /// The panel's height override (night-cybergym-5, the owner's
    /// height-only resize): Some while the owner has dragged the
    /// bottom grip — clamped to the MIN..=MAX band by the surface
    /// build — else None (the phone-screen floor). The width is
    /// never overridable (the fixed-frame law).
    pub panel_height: Option<i32>,
}

/// The window panel's row height, px (night-masterzen-4: 26 — the
/// theme lane's rows joined and the panel outgrew the 1200-tall
/// canvas at 30; the compact pitch keeps every row on the owner's
/// own machine, one interactive line still one line).
pub const SHEET_ROW_H: i32 = 26;
/// The window panel's vertical gap between lines, px.
pub const SHEET_GAP: i32 = 5;
/// The window panel's inner padding, px.
pub const SHEET_PAD: i32 = 10;
/// The swatch cell's width, px (the color lane's squares — a
/// touch wider than a glyph cell so the fill reads as color).
pub const SHEET_SWATCH_W: i32 = 30;
/// The window panel's FIXED content width, px (night-cybergym-4,
/// the owner's iPhone-screen law: the width reduced ~12 px from
/// the cybergym-3 565 — 553 of content, the even-law rounding the
/// panel to 554). FIXED: no row and no wrap may ever widen it —
/// the cells wrap, the frame stays.
pub const SHEET_CONTENT_FLOOR_W: i32 = 553 - 2 * SHEET_PAD;
/// The window panel's FLOOR height, px (night-cybergym-4, the
/// owner's iPhone-screen law: the height HALVED from the
/// cybergym-3 1060). The default; night-cybergym-5's height-only
/// resize lets the owner drag the bottom grip inside the
/// [`SHEET_PANEL_MIN_H`]..=[`SHEET_PANEL_MAX_H`] band — content
/// longer than the frame SCROLLS (the viewport between the header
/// and the footer), it never grows the window on its own.
pub const SHEET_PANEL_FLOOR_H: i32 = 530;
/// The height-resize band's floor (night-cybergym-5, the owner's
/// height-only-resize ask — recomputed by night-cybergym-7's
/// widened footer, again by night-cybergym-10's three-row footer
/// and its own footer gap): the header (4 rows) plus the footer (3
/// rows — the two verbs and the version, the dash rule retired)
/// plus the pads, the content seams, the footer gap, and a two-row
/// viewport — a phone screen folded nearly shut, but never past its
/// own chrome. The arithmetic: 10 pad + 119 header + 5 gap + 57
/// viewport (2 rows) + 10 footer gap + 88 footer (3 rows) + 10 pad
/// = 299, odd — the even law rounds it to 300.
pub const SHEET_PANEL_MIN_H: i32 = 300;
/// The height-resize band's ceiling: a tall phone screen; the
/// content still scrolls inside whatever the height (a bub-50
/// estate outgrows any panel — the scroll law owns it).
pub const SHEET_PANEL_MAX_H: i32 = 900;
/// The frame's FIXED header rows (night-cybergym-4, the scroll
/// law): the drag grip + the owner's three banner lines — the
/// window's own chrome, never scrolled.
pub const SHEET_HEADER_ROWS: i32 = 4;
/// The frame's FIXED footer rows (night-cybergym-4's scroll law,
/// widened by night-cybergym-7, narrowed by night-cybergym-10, the
/// owner's "ada stale '-'" verdict): close, turn-off, and the
/// VERSION row — pinned to the frame's bottom, always reachable
/// whatever the scroll (the phone-screen bottom-bar law). The
/// dash rule that once split the verbs from the version row left
/// with its row: the sub-box seams are the rule lines' smooth bars,
/// and a bare `-` glyph below the turn-off button was the last
/// stale decoration in the pinned band.
pub const SHEET_FOOTER_ROWS: i32 = 3;
/// The footer's cell count — the LAST cells of the surface's vec
/// (the hit-test's viewport guard names them; a test pins the
/// count against the window's own build).
pub const SHEET_FOOTER_CELLS: usize = 2;
/// The footer's LABEL count (night-cybergym-7, narrowed by
/// night-cybergym-10): the version row alone — the last label of
/// the surface's vec, pinned chrome beside the footer cells (the
/// dash rule label retired with its row).
pub const SHEET_FOOTER_LABELS: usize = 1;
/// The band between the viewport's floor and the footer's top, px
/// (night-cybergym-10, the owner's ask: "leave a gap above the
/// close button so it never collides with the border line").
/// floor line (the smooth 4 px border bar) rides the band's TOP;
/// the rest is clean air — the close button never touches the
/// border line. Wider than the content's own [`SHEET_GAP`] seams:
/// the old 5 px seam left a single pixel between the bar's bottom
/// edge and the close row's top, the eye read the pair as one
/// collision. One geometry law, two consumers: the paint reads the
/// viewport's floor from [`window_viewport`], the footer pins from
/// the frame's bottom — the gap is the space the law keeps
/// between them.
pub const SHEET_FOOTER_GAP: i32 = 10;

/// A strip action cell (ok / del / exit), px wide.
pub const MENU_PILL_W: i32 = 96;
/// A strip action cell, px tall.
pub const MENU_PILL_H: i32 = 30;
/// The strip's vertical gap, px.
pub const MENU_PILL_GAP: i32 = 8;

// =============================================================================
// The oxyzenQ-77ADC typed-entry strip (the deferred lanes, gone live)
// =============================================================================
//
// The owner's contract, verbatim: a user "can set other color with
// rules code format should same as a default if wrong input code
// color format zenictra not crash but reject with indicator on
// input filed msg 'wrong format colors'", and "enter name session
// 'my pubg setup 1' click save successfully". The overlay owns NO
// keyboard (KeyboardInteractivity::None is the law — a macro
// engine's layer must never steal the session's keys, and the tap
// itself observes letters only, so digits never ride the kernel
// lane), so the typing surface is the ON-SCREEN CELL STRIP the
// font grew its digits for: one clickable cell per glyph, the
// field above showing the buffer and the verdict words, the
// actions (ok / del / exit) as pills below — one geometry, one
// paint, one hit-test, the same rounded-box grammar every pill
// already carries.

/// One entry strip cell, px wide (one glyph plus its margins).
pub const STRIP_CELL_W: i32 = 36;
/// One entry strip cell, px tall (the pill's own height).
pub const STRIP_CELL_H: i32 = 30;
/// The gap between strip cells, px.
pub const STRIP_CELL_GAP: i32 = 4;
/// The cells per strip row (the strip's width is this many cells:
/// 8x36 + 7x4 = 316 px, wide enough for the three 96-px action
/// pills plus their gaps).
pub const STRIP_COLS: usize = 8;

/// Which strip stands open (the two typed-entry lanes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    /// The hex color strip: the cells # 0-9 a-f, the buffer capped
    /// at 7 (#rrggbb), the commit parsed by the store's own
    /// Rgb::parse — the format contract stays the file's.
    Hex,
    /// The session-name strip: the cells a-z 0-9 space, the buffer
    /// capped at the store's SESSION_NAME_MAX (24).
    Name,
}

/// The strip's cells, in click order (pure — the strip paints and
/// hit-tests this list).
pub fn entry_cells(kind: EntryKind) -> Vec<char> {
    match kind {
        EntryKind::Hex => {
            let mut cells = vec!['#'];
            cells.extend('0'..='9');
            cells.extend('a'..='f');
            cells
        }
        EntryKind::Name => {
            let mut cells: Vec<char> = ('a'..='z').collect();
            cells.extend('0'..='9');
            cells.push(' ');
            cells
        }
    }
}

/// The buffer cap per lane (the store's own laws: 7 for the color
/// (#rrggbb), SESSION_NAME_MAX for the name).
pub fn entry_cap(kind: EntryKind) -> usize {
    match kind {
        EntryKind::Hex => 7,
        EntryKind::Name => crate::settings::SESSION_NAME_MAX,
    }
}

/// The strip's whole painted surface: the field's box, the cell
/// boxes (with the char each paints), and the three action pills.
/// Owned rects — the paint and the hit-test read the same build.
#[derive(Debug, Clone, PartialEq)]
pub struct StripSurface {
    /// The whole strip's bounds — field, grid and pills as one box
    /// (the input region's claim while the strip stands,
    /// night-cybercryo-2).
    pub bounds: (i32, i32, i32, i32),
    /// The field: the buffer's (or the verdict's) word box.
    pub field: (i32, i32, i32, i32),
    /// The cells: (box, char) in click order.
    pub cells: Vec<((i32, i32, i32, i32), char)>,
    /// The action pills: ok / del / exit, left to right.
    pub actions: [(i32, i32, i32, i32); 3],
}

/// Build the strip's surface for one entry kind: the field on top,
/// the cell grid below it, the three action pills at the bottom.
/// The placement is the menu stack's own law — below the console
/// when the output has room, flipped above it when it does not,
/// clamped at the output's edges — so the strip follows the parked
/// console the same way every pill stack does.
pub fn strip_surface(
    console: (i32, i32),
    size: i32,
    width: i32,
    height: i32,
    kind: EntryKind,
) -> StripSurface {
    let cells = entry_cells(kind);
    let rows = cells.len().div_ceil(STRIP_COLS);
    let grid_w = (STRIP_COLS as i32 * STRIP_CELL_W) + ((STRIP_COLS as i32 - 1) * STRIP_CELL_GAP);
    let actions_w = 3 * MENU_PILL_W + 2 * MENU_PILL_GAP;
    let surface_w = grid_w.max(actions_w);
    let field_h = MENU_PILL_H;
    let stack = field_h
        + MENU_PILL_GAP
        + (rows as i32 * STRIP_CELL_H)
        + ((rows as i32 - 1).max(0) * STRIP_CELL_GAP)
        + MENU_PILL_GAP
        + MENU_PILL_H;
    let x = (console.0 + size - surface_w).clamp(0, (width - surface_w).max(0));
    let below = console.1 + size + MENU_PILL_GAP;
    let y = if height - below >= stack {
        below
    } else {
        (console.1 - MENU_PILL_GAP - stack).max(0)
    };
    let field = (x, y, surface_w, field_h);
    let mut cell_rects = Vec::with_capacity(cells.len());
    for (i, ch) in cells.iter().enumerate() {
        let row = i / STRIP_COLS;
        let col = (i % STRIP_COLS) as i32;
        let cx = x + col * (STRIP_CELL_W + STRIP_CELL_GAP);
        let cy = y + field_h + MENU_PILL_GAP + (row as i32 * (STRIP_CELL_H + STRIP_CELL_GAP));
        cell_rects.push(((cx, cy, STRIP_CELL_W, STRIP_CELL_H), *ch));
    }
    let actions_y = y + stack - MENU_PILL_H;
    let mut actions = [(0, 0, 0, 0); 3];
    for (pill, ax) in actions
        .iter_mut()
        .zip((0..3).map(|i| x + i * (MENU_PILL_W + MENU_PILL_GAP)))
    {
        *pill = (ax, actions_y, MENU_PILL_W, MENU_PILL_H);
    }
    StripSurface {
        bounds: (x, y, surface_w, stack),
        field,
        cells: cell_rects,
        actions,
    }
}

/// The add lane's placement, PURE over the live bubbles (the
/// deferred lanes gone live): the output's center, cascading one
/// step (size + 8) down-right per bubble already parked at the
/// candidate place — the owner drags it home, the carry law —
/// clamped to the output's edges.
pub fn spawn_position(
    bubbles: &[crate::config::Bubble],
    width: i32,
    height: i32,
    size: i32,
) -> (i32, i32) {
    let step = size + 8;
    let mut x = (width - size) / 2;
    let mut y = (height - size) / 2;
    let mut cascade = 0;
    while bubbles.iter().any(|b| b.x == x && b.y == y) && cascade < bubbles.len() {
        x = (x + step).min((width - size).max(0));
        y = (y + step).min((height - size).max(0));
        cascade += 1;
    }
    (x, y)
}

/// The typed-entry state the scene carries while a strip stands
/// open: the kind, the buffer, and the verdict word (None while the
/// field paints the buffer; Some while it names the refusal — the
/// owner's own words, cleared by the next cell press).
#[derive(Debug, Clone, PartialEq)]
pub struct EntryState {
    /// Which strip is open.
    pub kind: EntryKind,
    /// The typed text so far.
    pub buffer: String,
    /// The refusal word the field paints (None = the buffer).
    pub verdict: Option<String>,
}

impl EntryState {
    /// A fresh, empty strip of one kind.
    pub fn new(kind: EntryKind) -> Self {
        Self {
            kind,
            buffer: String::new(),
            verdict: None,
        }
    }

    /// One cell press: the verdict clears (a new stroke answers a
    /// stale refusal), the char lands under the lane's cap. A cell
    /// past the cap is the no-op the cap names (the field keeps
    /// painting the buffer; the strip never crashes on input — the
    /// owner's law).
    pub fn press(&mut self, ch: char) {
        self.verdict = None;
        if self.buffer.chars().count() < entry_cap(self.kind) {
            self.buffer.push(ch);
        }
    }

    /// The backspace: the verdict clears, the last char lifts.
    pub fn backspace(&mut self) {
        self.verdict = None;
        self.buffer.pop();
    }

    /// The field's word: the verdict when one stands, else the
    /// buffer (an empty buffer paints the placeholder that names
    /// the lane's format).
    pub fn field_word(&self) -> &str {
        if let Some(word) = &self.verdict {
            return word;
        }
        match self.buffer.as_str() {
            "" => match self.kind {
                EntryKind::Hex => "#rrggbb",
                EntryKind::Name => "session name",
            },
            other => other,
        }
    }
}

/// The verdict words (the owner's own message, verbatim — the
/// words the field paints).
pub mod verdicts {
    /// The wrong color format (the owner's exact words).
    pub const WRONG_FORMAT: &str = "wrong format colors";
    /// The ten-slot law, refused politely.
    pub const SLOTS_FULL: &str = "slots full remove one";
    /// The name band.
    pub const NAME_BAND: &str = "name is 1..=24 chars";
    /// The session-slot law.
    pub const SESSIONS_FULL: &str = "sessions full delete 1";
}

/// The commit's own verdict — PURE over the buffer and the store's
/// laws (the repo's own discipline: the decision pinned, the
/// orchestration thin). The strip's ok action matches on this.
#[derive(Debug, Clone, PartialEq)]
pub enum CommitVerdict {
    /// The refusal word: the field paints it, the strip stays open
    /// (no crash — the owner's law, the indicator on the input
    /// field).
    Refuse(&'static str),
    /// The hex commit: apply the color realtime; push the saved
    /// slot when there is room (a full ten with a NEW color still
    /// applies, and the verdict names the slot law while it stays).
    ApplyHex {
        color: crate::config::Rgb,
        push_slot: bool,
        stay_open: Option<&'static str>,
    },
    /// The name commit: save (or re-save) this session name.
    SaveSession { name: String },
}

/// The commit's whole law, pure over the typed buffer: the store's
/// own judges (Rgb::parse's format contract, the name band, the
/// ten-slot ceilings) — the same grammar the file carries, the
/// same words the field paints.
pub fn entry_commit(
    kind: EntryKind,
    buffer: &str,
    colors: &[crate::config::Rgb],
    sessions: &[crate::settings::Session],
) -> CommitVerdict {
    match kind {
        EntryKind::Hex => match crate::config::Rgb::parse(buffer) {
            // The owner's contract, verbatim: a wrong color code
            // format rejects with "wrong format colors" — the store's
            // own Rgb::parse is the judge (the # required, exactly six
            // hex digits; "#ffff" is a refusal, never a crash).
            Err(_) => CommitVerdict::Refuse(verdicts::WRONG_FORMAT),
            Ok(color) => {
                // The saved slots: at most ten (the owner's law —
                // full means one removed first); a color already
                // saved needs no second slot.
                if colors.contains(&color) {
                    CommitVerdict::ApplyHex {
                        color,
                        push_slot: false,
                        stay_open: None,
                    }
                } else if colors.len() >= crate::settings::COLOR_SLOTS_MAX {
                    // Full: the color still applies (realtime), the
                    // verdict names the slot law while the strip
                    // stays open.
                    CommitVerdict::ApplyHex {
                        color,
                        push_slot: false,
                        stay_open: Some(verdicts::SLOTS_FULL),
                    }
                } else {
                    CommitVerdict::ApplyHex {
                        color,
                        push_slot: true,
                        stay_open: None,
                    }
                }
            }
        },
        EntryKind::Name => {
            // The name laws: 1..=24 chars (the store's own band),
            // not all spaces; a same-named session's layout updates
            // in place (the re-save), ten slots the ceiling (a slot
            // freed first, the refusal names it).
            let trimmed = buffer.trim();
            let len = buffer.chars().count();
            if trimmed.is_empty() || len == 0 || len > crate::settings::SESSION_NAME_MAX {
                return CommitVerdict::Refuse(verdicts::NAME_BAND);
            }
            let full = sessions.len() >= crate::settings::SESSION_SLOTS_MAX
                && !sessions.iter().any(|s| s.name == trimmed);
            if full {
                return CommitVerdict::Refuse(verdicts::SESSIONS_FULL);
            }
            CommitVerdict::SaveSession {
                name: trimmed.to_string(),
            }
        }
    }
}

// =============================================================================
// The oxyzenQ-77ADC edit form (night-cybergym-7, the owner's redesign)
// =============================================================================
//
// The owner's contract, verbatim: the edit-key rows and the
// 3-second settle retired with the manager-era lane; the edit
// section is a FORM now — "bubble-to-edit-no: 1" (which bubble the
// change aims at), "current-key-use: a" (the readonly indicator,
// updating realtime as the number is typed), and "change-key-to: v"
// (the new key) — with a CONFIRM button that judges on the click,
// realtime, no delay to wait out. The verdicts wear their own
// colors (the owner's two-color law): an invalid input blinks the
// field RED, a key another bubble already owns blinks it YELLOW
// (the collision), and a correct confirm applies silently —
// "when the input is right, nothing — just fine realtime work". The
// blink stands until a correct confirm resolves it ("the blink goes
// away once I enter a correct input"), and the verbose lane prints
// the same words the blink rides.

/// The refusal blink's cadence, whole milliseconds (the blip's own
/// pace, ~2.5 Hz — the eye catches it, the repaint stays cheap).
pub const EDIT_BLINK_MS: u64 = 400;
/// The key field's hard cap (the longest legal word is five
/// letters; a runaway buffer is a runaway typo, refused at the
/// confirm like any other stranger).
pub const EDIT_BUFFER_CAP: usize = 8;
/// The number field's cap (two digits — the 50-bubble ceiling never
/// needs a third).
pub const EDIT_NUMBER_CAP: usize = 2;

/// The form's fields — which one the keyboard feeds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditField {
    /// bubble-to-edit-no: the number being typed.
    No,
    /// change-key-to: the key being typed.
    Key,
}

/// The standing refusal's color (the owner's two-verdict law).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditBlink {
    /// The invalid input — the red blip.
    Red,
    /// The taken key (the collision) — the yellow blip.
    Yellow,
}

/// The standing refusal on one field: the color the blip paints and
/// the word the verbose lane prints.
#[derive(Debug, Clone, PartialEq)]
pub struct EditRefusal {
    /// The field the refusal stands on.
    pub field: EditField,
    /// The blip's color.
    pub blink: EditBlink,
    /// The verbose word (the terminal prints what the blip rides).
    pub word: String,
}

/// The live form state the scene carries while a field stands
/// focused (the player's key lane hands every domain key here).
#[derive(Debug, Clone, PartialEq)]
pub struct EditForm {
    /// The focused field — the one the keyboard feeds.
    pub focus: EditField,
    /// The number field's typed digits ("" = the placeholder's own
    /// default, bubble 1).
    pub no_buffer: String,
    /// The key field's typed word ("" = the placeholder "v").
    pub key_buffer: String,
    /// The standing refusal (the blip rides until a correct confirm
    /// resolves it); None while no verdict stands.
    pub refusal: Option<EditRefusal>,
    /// The blink's phase — the tick flips it while a refusal stands.
    pub blink_on: bool,
    /// The blink's last flip (the cadence clock).
    pub blink_last_flip: std::time::Instant,
}

impl EditForm {
    /// Focus a field: the form is ONE state — the buffers and any
    /// standing refusal carry across the field switch (switching
    /// fields is not a new answer). A first focus starts fresh.
    fn focus(field: EditField, previous: Option<Self>) -> Self {
        if let Some(mut form) = previous {
            form.focus = field;
            return form;
        }
        let now = std::time::Instant::now();
        Self {
            focus: field,
            no_buffer: String::new(),
            key_buffer: String::new(),
            refusal: None,
            blink_on: false,
            blink_last_flip: now,
        }
    }
}

/// The confirm's verdict — PURE over the form's buffers and the
/// layout (the decision pinned, the orchestration thin).
#[derive(Debug, Clone, PartialEq)]
pub enum ConfirmVerdict {
    /// The number field names no live bubble — the red blip rides
    /// the number field.
    BadNumber(String),
    /// The key field names no domain key — the red blip rides the
    /// key field.
    InvalidKey(String),
    /// The key field names a key another bubble already owns — the
    /// yellow blip (the collision's own color).
    Collision(String),
    /// The key field names the target's own key — the correct input
    /// that was already correct: nothing changes, the blink
    /// clears, the verbose lane still names it.
    SameKey(String),
    /// The rebind: bubble no. `no`'s key becomes `to`, live.
    Bind { no: usize, to: crate::keys::Key },
}

/// The confirm's whole judge, PURE (the tests pin every law): the
/// number field names a live bubble (the empty buffer rides the
/// placeholder's own default, bubble 1), the key field names one of
/// the 50-key domain's spellings — a single character or an arrow's
/// word — and the key it names must be free. Every refusal word is
/// the word the verbose lane prints and the blip rides.
pub fn edit_confirm_judge(
    no_buffer: &str,
    key_buffer: &str,
    bubble_keys: &[crate::keys::Key],
) -> ConfirmVerdict {
    if bubble_keys.is_empty() {
        return ConfirmVerdict::BadNumber("no bubble stands — add one first".to_string());
    }
    let typed_no = no_buffer.trim();
    let no = if typed_no.is_empty() {
        1
    } else {
        match typed_no.parse::<usize>() {
            Ok(no) => no,
            Err(_) => {
                return ConfirmVerdict::BadNumber(format!(
                    "`{typed_no}` is not a bubble number — 1..={}",
                    bubble_keys.len()
                ));
            }
        }
    };
    if no < 1 || no > bubble_keys.len() {
        return ConfirmVerdict::BadNumber(format!(
            "bubble no. {no} does not stand — the layout holds 1..={}",
            bubble_keys.len()
        ));
    }
    let target = bubble_keys[no - 1];
    let typed = key_buffer.trim();
    if typed.is_empty() {
        return ConfirmVerdict::InvalidKey("the key field is empty — type the new key".to_string());
    }
    let key = match crate::keys::Key::parse(typed) {
        Ok(key) => key,
        Err(_) => {
            return ConfirmVerdict::InvalidKey(format!(
                "`{typed}` is not a key — a..z, 0..9, the no-shift symbols, or \
                 up | down | left | right"
            ));
        }
    };
    if key == target {
        return ConfirmVerdict::SameKey(format!("bubble no. {no} already answers to '{target}'"));
    }
    if bubble_keys.contains(&key) {
        return ConfirmVerdict::Collision(format!(
            "key '{key}' already owns a bubble — pick a free key"
        ));
    }
    ConfirmVerdict::Bind { no, to: key }
}

/// The render seam's chrome inputs: everything the window and the
/// strips paint — the console's live place, the strip's live
/// state, and the window's complete view. Named
/// fields, not a positional list (the RegionInputs lesson:
/// positional surfaces breed transposition bugs).
#[derive(Debug, Clone, Default)]
pub struct Chrome {
    /// The console bubble's live parked place.
    pub console: (i32, i32),
    /// The strip's live state while an entry stands open.
    pub entry: Option<EntryState>,
    /// The oxyzenQ-77ADC window's view (night-masterzen-3): Some while the
    /// window stands open — the live values its labels and cells
    /// paint, the whole set-master estate in one panel.
    pub window: Option<WindowView>,
    /// The window's live origin (night-cybergym-3, the
    /// drag-by-header law): the parked place, else the canvas's
    /// center — the grip row moves it, the release parks it.
    pub window_origin: (i32, i32),
    /// The window's live scroll (night-cybergym-4, the frame law):
    /// the content's offset inside the viewport — the wheel and the
    /// panel-drag lane own it, the open resets it.
    pub window_scroll: i32,
    /// The window's pressed cell (night-cybergym-3, the premium
    /// touch): the cell's ACTION under the pointer's current press
    /// — it paints two rows sunk, restoring on the release. The
    /// action is the identity, not the rect: a click may rewrite
    /// the very row it lands on (the [active] marker moves, wraps
    /// shift), and the sink follows the cell that now carries the
    /// action, never a stale rect.
    pub window_press: Option<SheetAction>,
    /// The black-hole birth's live clock (night-cybergym-8): the
    /// elapsed ms since the sequence began — the world stands only
    /// at its end (or after a skip: any input ends the welcome,
    /// the interaction never waits). None while no sequence runs.
    pub birth: Option<u64>,
    /// The floating window's close fade clock (night-cybergym-12):
    /// the elapsed ms since the close row was pressed — the window
    /// paints at [`window_fade_alpha`] until the ramp lands and the
    /// menu folds. None while no fade runs.
    pub window_closing_ms: Option<u64>,
    /// The brand flash's live clock (night-cybergym-13): the elapsed
    /// ms since the opening began — the word alone owns the canvas
    /// until the fade lands (or a skip ends it at once). None while
    /// no flash runs.
    pub brand: Option<u64>,
    /// The bubble press animation the paint answers
    /// (night-cybergym-13) and its live clock, ms — one motion law
    /// for every pressed bubble and every pressed window cell,
    /// synchronized.
    pub motion: crate::settings::AdcMotion,
    pub motion_ms: u64,
}

/// The console's click floor, in pointer pixels
/// (night-masterzen-3): a press on the console that stays inside
/// this neighborhood is a CLICK (the release opens the settings
/// window); one that leaves it is a DRAG (the release parks it).
/// The same jitter-floor idea the retired bubble lane once used,
/// at the scale of a deliberate hand movement.
pub const CONSOLE_CLICK_FLOOR_PX: f64 = 4.0;

/// The edit mode's own scope (night-cybergym-4, the owner's
/// separation law): the two powers the old single mode conflated —
/// positioning a bubble and rebinding its key — now stand behind
/// their own doors in the window. The FLOAT scope
/// (setup-float-position) owns the drag lane and disarms the
/// rebind lane: a game key pressed mid-positioning is silence, it
/// never rewrites a bubble. The FULL scope is the DESKTOP cadence's
/// own: three right-presses on a ring enter the classic dual mode
/// — drag AND rebind, the owner's engraved flow the proof battery
/// pins. One power per window door; the desktop gesture keeps
/// them both (the master door, the no-terminal quick lane). The
/// retired KEYS scope (the bubble-key manager's lane) is gone
/// entirely night-depth-cleanup — no door ever assigned it, and
/// the match arms that still read it went with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditScope {
    /// The positioning door: drag-and-drop, the rebind lane
    /// disarmed.
    Float,
    /// The desktop cadence's door: BOTH powers — the classic dual
    /// mode (drag AND the keyboard rebind lane), the flow the
    /// proof battery pins and the owner's own sessions ride.
    Full,
}

/// The console bubble's live drag state (night-masterzen-3): the
/// press that grabbed it, its grab offset, and the click-or-drag
/// verdict. The console follows the BUBBLE grab law — the carry
/// exists only while the button is held, and the release ALWAYS
/// settles: a click (inside the floor) opens the settings window,
/// a drag (outside it) parks it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConsoleCarry {
    /// The grab offset, X (pointer minus the console's top-left).
    pub offset_x: i32,
    /// The grab offset, Y.
    pub offset_y: i32,
    /// The pointer's position at the press — the click-or-drag
    /// anchor.
    pub press_x: f64,
    pub press_y: f64,
    /// True once the pointer left the click floor: this stroke is a
    /// drag, not a click.
    pub dragging: bool,
}

/// The set-master window's live drag (night-cybergym-3, the
/// drag-by-header law): the grip's grab offset and the panel's own
/// size (the clamp on screen needs it while mid-air). The carry
/// exists only while the button is held — the release ALWAYS parks
/// the window where it stands (the same law a console carry and a
/// bubble carry ride).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindowCarry {
    /// The grab offset, X (pointer minus the panel's top-left).
    pub offset_x: i32,
    /// The grab offset, Y.
    pub offset_y: i32,
    /// The panel's width (the follow's clamp).
    pub panel_w: i32,
    /// The panel's height (the follow's clamp).
    pub panel_h: i32,
}

/// The panel-drag scroll carry (night-cybergym-4, the frame law): a
/// press on the window's own body — not a cell, not the grip — held
/// and moved. The content follows the finger (drag down walks the
/// viewport up, the phone-screen touch-scroll law); an UNMOVED
/// release is the desktop's own click, swallowed (night-cybergym-5,
/// the owner's only-button law: nothing outside the window's own
/// verbs ever closes it). The same click-versus-drag verdict shape
/// the console carry rides.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScrollCarry {
    /// The press's Y (the scroll's own zero).
    pub press_y: f64,
    /// The scroll at the press (the drag's origin).
    pub start_scroll: i32,
    /// True once the pointer left the click floor (a scroll, not a
    /// click — the release keeps the window open).
    pub dragging: bool,
}

/// The window's height-only resize carry (night-cybergym-5, the
/// owner's height-only-resize law): a press on the panel's
/// bottom-edge grip, held and moved. The panel's bottom edge
/// follows the finger (the top edge stays — the origin never
/// moves); the release settles the height where the finger left it.
/// The width is never part of the gesture (the fixed-frame law).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResizeCarry {
    /// The press's Y (the height's own zero).
    pub press_y: f64,
    /// The panel height at the press (the resize's origin).
    pub start_h: i32,
}

/// True once the pointer left the press point's neighborhood — the
/// console carry's click-or-drag verdict. Pure.
pub fn console_dragging(px: f64, py: f64, press_x: f64, press_y: f64) -> bool {
    let dx = px - press_x;
    let dy = py - press_y;
    dx * dx + dy * dy >= CONSOLE_CLICK_FLOOR_PX * CONSOLE_CLICK_FLOOR_PX
}

/// The console's home: the top-right corner, reserved. The
/// set-master console is CHROME, not a config bubble — it has no
/// key, no binding, and never collides with the bubble list by
/// construction. Since night-masterzen-3 it is MOVABLE: the config
/// parks it wherever the owner dragged it, and this corner is the
/// default a fresh install falls back to. Pure, pinned by the
/// tests.
pub fn console_home(width: i32, size: i32) -> (i32, i32) {
    (
        (width - size - CONSOLE_MARGIN_PX).max(CONSOLE_MARGIN_PX),
        CONSOLE_MARGIN_PX,
    )
}

/// The console bubble's input box (the home plus the bubble's size).
pub fn console_box(width: i32, size: i32) -> (i32, i32, i32, i32) {
    let (x, y) = console_home(width, size);
    (x, y, size, size)
}

/// True when the pixel is inside the rect (half-open, the input
/// region's own convention).
fn in_rect(px: i32, py: i32, rect: (i32, i32, i32, i32)) -> bool {
    rect.0 <= px && px < rect.0 + rect.2 && rect.1 <= py && py < rect.1 + rect.3
}

/// The input region's rectangles — the pure half of the
/// region law, pinned by the scene tests. The edit mode is EXACTLY the
/// bubbles' own boxes while NO bubble is carried (the presses on the
/// bubbles arrive and the rest of the desktop stays clickable —
/// editing never blocks the desktop, the owner's dynamic law),
/// and the WHOLE output while one is carried mid-air (the owner's
/// grab law: a carried bubble must never escape the cursor, even
/// carried out past its own box — the whole-output region keeps
/// every motion and the drop-click arriving on the surface).
///
/// night-cybercryo-2, the oxyzenQ-77ADC independence law (the
/// owner's ask: with the floating set-master open, the cursor
/// outside it must be free to touch any app, the window stays
/// where it is, and only the cursor INSIDE it moves, touches and
/// scrolls the set-master): an OPEN window or entry strip claims
/// its OWN rects — the panel's (the strip's bounds) — beside the
/// mode's bubble and console rects, never the whole output. The
/// desktop between and around it stays the apps' own; the window
/// never closes on its own — it resolves only on its own verbs.
///
/// The input region's pure law — every mode branch lives here and
/// only here. The interactive band is SHAPE-AGNOSTIC (the box's
/// outer quarter-band, whatever the paint's shape): the hit region
/// is an interaction law, not a silhouette — a style change never
/// moves a clickable pixel's lane (the first edit trip wrote the whole output on BOTH
/// transitions and the play lane never regained its click-through —
/// the one-way ratchet the live session hit: window switching stayed
/// dead until the player died; night-cybergym-10's resync law is the
/// standing net for the whole class — every loop tick re-derives
/// these rects from the current state and reasserts them on any
/// difference, so a lane that ever misses its reapply cannot hold a
/// stale shape longer than one iteration).
///
/// Since night-masterzen-1 the PLAY mode carries the bubbles' RING
/// DONUTS instead of nothing: the right-click edit gesture's lane.
/// The centers and everything between the bubbles stay
/// click-through. The CONSOLE bubble's box is input in every mode
/// (night-masterzen-2: the set-master corner console is the
/// set/save switch). An open window claims ONLY its own rects since
/// night-cybercryo-2 (the independence law above); a carried
/// bubble, a dragged console or a window mid-drag (scroll, resize)
/// owns the whole output. During a pass-through replay the
/// region is EMPTY regardless of mode: the synthetic press must
/// fall through to the app below.
fn input_rects(inputs: &RegionInputs<'_>) -> Vec<(i32, i32, i32, i32)> {
    if inputs.pass_through {
        // The replay window: the overlay must not intercept the
        // synthetic gesture it is replaying.
        return Vec::new();
    }
    if inputs.carrying {
        // A carried bubble, a dragged console, or a window dragged
        // by its grip, scrolled or resized owns the whole output.
        return vec![(0, 0, inputs.width.max(0), inputs.height.max(0))];
    }
    let console = (inputs.console.0, inputs.console.1, inputs.size, inputs.size);
    // The mode's own rects: the bubbles' boxes in the edit mode
    // (the presses on them arrive), their rings in the play mode.
    let mut rects: Vec<(i32, i32, i32, i32)> = if inputs.edit_mode {
        inputs
            .bubbles
            .iter()
            .map(|b| (b.x, b.y, inputs.size, inputs.size))
            .collect()
    } else {
        ring_rects(inputs.bubbles, inputs.size)
    };
    // The console's box, then the open window's (or the entry
    // strip's) own rects — the independence law.
    rects.push(console);
    rects.extend_from_slice(inputs.menu_rects);
    rects
}

/// The input-region law's inputs, NAMED (night-masterzen-2: the
/// fourth boolean arrived, and positional booleans breed
/// transposition bugs — the pins now read like the law).
/// `console` is the console bubble's LIVE position
/// (night-masterzen-3), `carrying` covers EVERY carry — a carried
/// bubble, a dragged console and a window mid-drag each own the
/// whole output while the button is held — and `menu_rects` is the
/// open window's own rects (empty while it is closed): the panel's,
/// or the entry strip's bounds (night-cybercryo-2).
pub struct RegionInputs<'a> {
    pub edit_mode: bool,
    pub bubbles: &'a [crate::config::Bubble],
    pub size: i32,
    pub width: i32,
    pub height: i32,
    pub carrying: bool,
    pub pass_through: bool,
    pub menu_rects: &'a [(i32, i32, i32, i32)],
    pub console: (i32, i32),
}

/// One bubble's interactive ring, as four thin rects forming a
/// donut: the outer `size` square minus the inner hole. The band is
/// a quarter of the bubble (12 px on the default 48) — wide enough
/// to click by hand, thin enough that a chess piece grab aimed at
/// the board between two bubbles never lands on it. Pure, pinned by
/// the scene tests.
fn ring_rects(bubbles: &[crate::config::Bubble], size: i32) -> Vec<(i32, i32, i32, i32)> {
    let band = size / 4;
    let inner = (size - 2 * band).max(0);
    let mut rects = Vec::with_capacity(bubbles.len() * 4);
    for b in bubbles {
        if band <= 0 || inner <= 0 {
            // Degenerate sizes: no ring, fully click-through (the
            // honest fallback for a config the ranges already
            // refuse).
            continue;
        }
        rects.push((b.x, b.y, size, band));
        rects.push((b.x, b.y + size - band, size, band));
        rects.push((b.x, b.y + band, band, inner));
        rects.push((b.x + size - band, b.y + band, band, inner));
    }
    rects
}

/// The arrow a bubble injects, as the font's drawing kind — `None`
/// for a pointer bubble. The bridge lives here because the fuzz
/// include law keeps font.rs crate-import-free (the harnesses
/// compile it standalone).
fn arrow_kind(inject: crate::config::BubbleInject) -> Option<crate::overlay::font::ArrowKind> {
    use crate::config::BubbleInject as B;
    use crate::overlay::font::ArrowKind;
    match inject {
        B::Pointer => None,
        B::ArrowUp => Some(ArrowKind::Up),
        B::ArrowDown => Some(ArrowKind::Down),
        B::ArrowLeft => Some(ArrowKind::Left),
        B::ArrowRight => Some(ArrowKind::Right),
    }
}

/// An ARROW KEY's own glyph kind (night-cybergym-3: an arrow-keyed
/// bubble paints its key's arrow — the key IS the arrow button).
/// The same fuzz-include bridge as [`arrow_kind`].
fn arrow_kind_of(arrow: crate::keys::Arrow) -> crate::overlay::font::ArrowKind {
    use crate::overlay::font::ArrowKind;
    match arrow {
        crate::keys::Arrow::Up => ArrowKind::Up,
        crate::keys::Arrow::Down => ArrowKind::Down,
        crate::keys::Arrow::Left => ArrowKind::Left,
        crate::keys::Arrow::Right => ArrowKind::Right,
    }
}

/// The click law's center: the bubble is a circle of `size` px; the
/// click lands at its CENTER, not its top-left corner — the owner
/// aims with the visible circle (the X button lived at the center's
/// right, the corner click missed it by up to half the bubble;
/// night-masterclass-1's money fix). Pure, pinned by the tests.
pub fn click_center(x: i32, y: i32, size: i32) -> (i32, i32) {
    (x + size / 2, y + size / 2)
}

/// The owner's grab law (night-masterclass-2, retired in half by
/// night-masterzen-2): a bubble is carried with a GRAB OFFSET, under
/// the pointer's implicit grab. Press a bubble to select it (the
/// green ring); press the selected bubble and it attaches where it
/// stands — the pointer holds it at the point it was pressed, no
/// jump — and every motion while the button is down moves it (the
/// Wayland implicit grab: a compositor delivers every motion to the
/// surface that saw the press, on every compositor). THE RELEASE
/// ALWAYS SETTLES IT WHERE IT STANDS: the carry exists ONLY while
/// the button is held, never past it. The retired half — release
/// without moving kept the carry attached to a free cursor — was
/// the owner's tornado: with no button held, the bubble "followed
/// the free cursor" through ungrabbed motion delivery (the
/// compositor's choice, and the owner's KWin never honored it),
/// the whole-output input region swallowed every click, and the
/// per-motion surface commits thrashed the overlay until
/// `zenictra off` was the only way out. The double-click flow the
/// attach-without-hold served is retired with it; the console
/// bubble (night-masterzen-2) is the edit/save lane now. A press
/// while carrying still parks it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Carry {
    /// The carried bubble's key.
    key: crate::keys::Key,
    /// The grab offset, X (pointer minus the bubble's top-left).
    offset_x: i32,
    /// The grab offset, Y.
    offset_y: i32,
}

/// The scene handle: the connection, the event queue, and the state
/// in one owned object. The player drives it beside the ring-buffer
/// poll (the socket fd and the read lane are exposed for exactly
/// that); the spike drives it standalone.
pub struct Scene {
    conn: Connection,
    queue: EventQueue<SceneState>,
    state: SceneState,
}

impl Scene {
    /// Connect, build the layer surface over the WHOLE output, and
    /// place every configured bubble. Returns once the first
    /// configure was acked and the bubbles are on screen.
    pub fn connect(
        config: &Config,
        settings: &crate::settings::Settings,
    ) -> Result<Self, BubbleError> {
        let conn =
            Connection::connect_to_env().map_err(|e| BubbleError::NoCompositor(e.to_string()))?;
        let (globals, queue) = registry_queue_init::<SceneState>(&conn)
            .map_err(|e| BubbleError::NoCompositor(e.to_string()))?;

        // ONE queue (the bubble lane's lesson: a second, never-
        // dispatched queue starves the configure).
        let qh = queue.handle();
        let mut scene = Self {
            queue,
            state: SceneState::new(&globals, &qh, config, settings)?,
            conn,
        };
        scene
            .queue
            .roundtrip(&mut scene.state)
            .map_err(|e| BubbleError::Disconnected(e.to_string()))?;
        // The bubbles render on the first configure; the roundtrip
        // above has dispatched it. One explicit repaint keeps the
        // contract (an already-painted scene repaints identical
        // pixels — harmless).
        scene.state.repaint()?;
        scene
            .conn
            .flush()
            .map_err(|e| BubbleError::Disconnected(e.to_string()))?;
        Ok(scene)
    }

    /// The oxyzenQ-77ADC dirty lane: the settings changed since the last
    /// persist — the player saves (hash + verify) and re-arms; None
    /// when nothing changed.
    pub fn take_adc_change(&mut self) -> Option<crate::settings::Settings> {
        if self.state.adc_dirty {
            self.state.adc_dirty = false;
            Some(self.state.settings.clone())
        } else {
            None
        }
    }

    /// The live oxyzenQ-77ADC engine profile (the player's spin law).
    pub fn adc_engine(&self) -> crate::settings::AdcEngine {
        self.state.settings.engine
    }

    /// The live oxyzenQ-77ADC settings, snapshotted for the ONE writer
    /// (night-cybergym-3): the player's persist lanes write the
    /// whole estate — the bubbles AND the settings — so a drag-save
    /// and a sheet change land in the same sealed file, never two.
    pub fn settings_snapshot(&self) -> crate::settings::Settings {
        self.state.settings.clone()
    }

    /// The output width the compositor configured (the aim domain's
    /// X ceiling for the injection lane).
    pub fn width(&self) -> i32 {
        self.state.width
    }

    /// The output height (the aim domain's Y ceiling).
    pub fn height(&self) -> i32 {
        self.state.height
    }

    /// How many bubbles the scene carries (the overlay spike's
    /// startup report).
    pub fn bubble_count(&self) -> usize {
        self.state.bubbles.len()
    }

    /// The Wayland session's own facts, cut from the connection the
    /// scene actually bound (night-cybergym-10's verbose banner): the
    /// negotiated compositor and layer-shell interface versions —
    /// read straight off the bound proxies, the truth the session
    /// runs, never a guess or a hardcoded label. The banner prints
    /// them beside the socket name.
    pub fn wayland_facts(&self) -> (u32, u32) {
        (self.state.compositor.version(), self.state.layer.version())
    }

    /// Flip the edit mode: the input region swaps between empty
    /// (play: every click falls through) and the bubbles' own boxes
    /// (edit: the bubbles attach and carry, the rest of the desktop
    /// stays clickable). The ring brightens while the mode is up. A
    /// mid-carry flip parks the carried bubble where it stands (the
    /// drop is already persisted by then — the player's edit-exit
    /// lane calls this on the way OUT of edit mode only).
    pub fn set_edit(&mut self, edit: bool) -> Result<(), BubbleError> {
        if self.state.closed {
            return Err(BubbleError::Closed);
        }
        if self.state.edit_mode == edit {
            return Ok(());
        }
        // night-cybergym-8: the edit gesture ends the welcome — the
        // owner who acts mid-birth never waits the sequence out —
        // and disarms any live pass-through replay: the mid-hold
        // flip is the primary swallow (the release arrives while
        // edit_mode stands, the play-mode arm that would answer it
        // never runs), and a left-armed `replaying` after the flip
        // queues every later motion as a stale aim — the magnetic
        // drag class the owner reported live.
        self.state.skip_birth();
        self.state.skip_brand();
        self.state.disarm_replay();
        self.state.edit_mode = edit;
        // A mode flip closes the settings window (night-masterzen-2):
        // the window asked for the flip, its job is done — and the
        // window's press state resolves with it (a mid-press cell
        // never leaks into the next open), the edit form with it
        // (a typed buffer never leaks into a closed window).
        self.state.menu = MenuState::Closed;
        self.state.window_press = None;
        self.state.edit_form = None;
        // The flag lives TWICE by design - once in the state (the
        // input region and the resize path), once in the style
        // snapshot the pure renderer reads for the ring color - and
        // the FIRST M2 push wired only the state half: the markers
        // printed, the input region flipped, and the ring never
        // brightened (the window battery's edit-flip row caught it
        // live; the pure tests could not, they set the style field by
        // hand). One setter, both flags, always.
        self.state.style.edit_mode = edit;
        self.state.apply_input_region()?;
        self.state.repaint()?;
        self.conn
            .flush()
            .map_err(|e| BubbleError::Disconnected(e.to_string()))
    }

    /// The region resync (night-cybergym-10, the owner's live bug:
    /// "after an edit ... why can't my cursor touch anything while
    /// my bubbles can still be touched and clicked" —
    /// the desktop dead while the bubbles answered, the same shape
    /// as the one-way ratchet the input law's doc already records
    /// from an earlier live trip). The Wayland input region is a
    /// property with NO read back: every mode lane must reapply it
    /// after the state it reads moves, and the one lane that ever
    /// forgets holds a stale shape on the surface forever — the
    /// whole-output grab where the play lane's click-through should
    /// stand, the desktop unreachable while the bubbles (sitting ON
    /// the overlay) keep working. The heal: every loop tick the
    /// player's drain calls this, the law's rects re-derive from the
    /// CURRENT state and compare against what the surface last
    /// committed — equal means fresh (zero Wayland traffic, zero
    /// cost, a healthy gesture never disturbed); a difference means
    /// a lane missed its reapply (or its commit never flushed past
    /// an idle compositor) and the region reasserts NOW, one flush
    /// behind it. Returns true when a heal ran — the caller may
    /// count it; silence is the healthy tick's own answer.
    ///
    /// Gated to the live surface: before the first configure the
    /// canvas has no size and the setup's EMPTY region IS the law
    /// (the first configure applies the real shape); after a close
    /// the scene is gone. A failed heal closes the scene the way
    /// every lane's failure does.
    pub fn resync_region(&mut self) -> bool {
        if self.state.closed || !self.state.configured {
            return false;
        }
        if !self.state.region_stale() {
            return false;
        }
        if self.state.apply_input_region().is_err() || self.flush().is_err() {
            self.state.closed = true;
            return false;
        }
        true
    }

    /// Press feedback: the bubble brightens while its key is down
    /// (both modes; the press rides the whole hold). The key is any
    /// domain key (night-cybergym-3: a letter, a digit, a symbol, or
    /// an arrow).
    pub fn set_pressed(&mut self, key: crate::keys::Key, down: bool) -> Result<(), BubbleError> {
        if self.state.closed {
            return Err(BubbleError::Closed);
        }
        // night-cybergym-8: a gate key's own press ends the welcome —
        // the finger that acts mid-birth sees the standing world.
        if down {
            self.state.skip_birth();
            self.state.skip_brand();
        }
        let changed = if down {
            self.state.pressed.insert(key)
        } else {
            self.state.pressed.remove(&key)
        };
        if !changed {
            return Ok(());
        }
        self.state.repaint()?;
        self.conn
            .flush()
            .map_err(|e| BubbleError::Disconnected(e.to_string()))
    }

    /// The bubble the rebind lane targets: the carried bubble when one
    /// is attached (rebind mid-carry), else the selection (the last
    /// bubble pressed in the edit mode — it stands until another
    /// bubble is pressed, the empty scene is pressed, or the mode
    /// ends; there is no clock on it), else none (the rebind lane is
    /// silent until the owner selects).
    pub fn selected_key(&self) -> Option<crate::keys::Key> {
        if let Some(carry) = self.state.carry {
            return Some(carry.key);
        }
        self.state.selected
    }

    /// Take the edit gesture's verdict (night-masterzen-1): true
    /// exactly once when three right-presses landed inside the
    /// gesture window. The player's loop top drains it and runs the
    /// mode toggle — the scene never flips the mode itself.
    pub fn take_edit_toggle(&mut self) -> bool {
        std::mem::take(&mut self.state.edit_toggle_pending)
    }

    /// Take the scope the NEXT edit-mode entry carries
    /// (night-cybergym-4, the separation law): the door's own ask —
    /// Full from the desktop gesture, Float from
    /// setup-float-position. The player's entering flip drains it;
    /// the default stands for every door that never names one.
    pub fn take_edit_scope_next(&mut self) -> EditScope {
        std::mem::replace(&mut self.state.edit_scope_next, EditScope::Float)
    }

    /// True while a field of the edit form stands focused and the
    /// window holds it (night-cybergym-7): every domain key the
    /// player observes routes into the focused field while this
    /// answers true — the inject and rebind lanes stand down for
    /// the typing.
    pub fn edit_input_armed(&self) -> bool {
        // night-cybercryo-2: the keyboard feeds the form only while
        // the cursor stands inside the window — outside, the apps
        // below own the keys (the independence law).
        self.state.menu == MenuState::Window
            && self.state.edit_form.is_some()
            && self.state.pointer_over_menu()
    }

    /// One typed domain key into the edit form's focused field
    /// (night-cybergym-7) — see [`SceneState::edit_input_press`]
    /// for the law. Repaints (the field's word carries the live
    /// buffer, the key indicator follows live).
    pub fn edit_input_press(&mut self, key: crate::keys::Key) -> Result<(), BubbleError> {
        self.state.edit_input_press(key);
        if self.state.closed {
            return Err(BubbleError::Closed);
        }
        if self.state.repaint().is_err() {
            self.state.closed = true;
            return Err(BubbleError::Disconnected(
                "the scene repaint after the typed key failed".to_string(),
            ));
        }
        Ok(())
    }

    /// The scene's next wake, whole milliseconds — the earliest
    /// clock that needs the loop again (night-cybergym-8 unified
    /// the two): the edit form's blink cadence while a refusal
    /// stands, the black-hole birth's next frame while the welcome
    /// runs, the brand flash's own ramp (night-cybergym-13), the
    /// window's close fade, and the press motion's loop while a key
    /// or a cell is held — None while none lives. The player's poll
    /// rides the answer as its timeout so neither the blip nor any
    /// animation ever depends on the compositor speaking.
    pub fn wake_ms(&self) -> Option<u64> {
        let edit = self
            .state
            .edit_form
            .as_ref()
            .and_then(|form| form.refusal.as_ref().map(|_| EDIT_BLINK_MS));
        let birth = self.state.birth.map(|_| BIRTH_FRAME_MS);
        let brand = self.state.brand.map(|_| BRAND_FRAME_MS);
        // The window's close fade (night-cybergym-12): the ramp's own
        // frame pace while it runs.
        let window_fade = self.state.window_closing.map(|_| WINDOW_FADE_FRAME_MS);
        // The press motion (night-cybergym-13): while a key or a
        // window cell is held, the motion loops at the frame pace.
        let motion = self.state.motion_live().then_some(MOTION_FRAME_MS);
        [edit, birth, brand, window_fade, motion]
            .into_iter()
            .flatten()
            .min()
    }

    /// The clocks' tick (night-cybergym-7's edit form; night-
    /// cybergym-8's black-hole birth; night-cybergym-13's brand flash
    /// and press motion): the edit form's blink, the birth's own
    /// 30-fps frame pace, the brand's ramp, and the motion's loop
    /// while a key or a cell is held. Cheap when nothing lives. Every
    /// lane's frame flushes (the birth's own flush law — a tick that
    /// commits without one paints into the out-buffer forever on an
    /// idle compositor).
    pub fn tick(&mut self) {
        self.state.tick_edit_form();
        if let Some(start) = self.state.birth {
            let elapsed = start.elapsed().as_millis() as u64;
            let total = birth_total_ms(self.state.bubbles.len());
            let painted = if elapsed >= total {
                // The sequence is over: the world stands (and the
                // landing flag tells the player's banner).
                self.state.birth = None;
                self.state.birth_landed = true;
                self.state.repaint()
            } else if elapsed / BIRTH_FRAME_MS > self.state.birth_frame {
                self.state.birth_frame = elapsed / BIRTH_FRAME_MS;
                self.state.repaint()
            } else {
                Ok(())
            };
            // The flush law (the CI proof battery's catch): the
            // backend buffers every request until an explicit
            // flush — a tick that commits without one paints into
            // the out-buffer forever on an idle compositor (no
            // event ever wakes read_socket's own flush), the frames
            // never reach the surface, and the world never stands.
            // The birth's frames flush here, every one.
            if painted.is_err() || self.flush().is_err() {
                self.state.closed = true;
            }
        }
        // The brand flash (night-cybergym-13): every frame of the
        // ramp repaints the word at its eased alpha; at the bound the
        // word clears itself, the world stands, and the landing flag
        // tells the player's banner — the bubbles paint on the very
        // next frame.
        if let Some(start) = self.state.brand {
            let elapsed = start.elapsed().as_millis() as u64;
            let painted = if elapsed >= BRAND_TOTAL_MS {
                self.state.brand = None;
                self.state.birth_landed = true;
                self.state.repaint()
            } else if elapsed / BRAND_FRAME_MS > self.state.brand_frame {
                self.state.brand_frame = elapsed / BRAND_FRAME_MS;
                self.state.repaint()
            } else {
                Ok(())
            };
            // The flush law rides here too — a word that never
            // flushes is a word the screen never sees.
            if painted.is_err() || self.flush().is_err() {
                self.state.closed = true;
            }
        }
        // The window's close fade (night-cybergym-12): every frame of
        // the ramp repaints the panel at its eased alpha; at the bound
        // the menu folds and the frame clears the window's own press
        // and form state with it (the action's own tail law, carried
        // to the clock lane — the menu stayed Window through the ramp
        // so the tail never saw the fold).
        let window_painted = if let Some(start) = self.state.window_closing {
            if start.elapsed().as_millis() as u64 >= WINDOW_FADE_MS {
                self.state.window_closing = None;
                self.state.menu = MenuState::Closed;
                self.state.window_press = None;
                self.state.edit_form = None;
            }
            self.state.repaint().is_ok()
        } else {
            false
        };
        // The press motion (night-cybergym-13): while a key or a
        // window cell is held the phase advances with the frames and
        // every frame repaints the pressed ink; the release lands
        // home on the very next frame.
        let motion_painted = if self.state.motion_live() {
            self.state.motion_ms = self.state.motion_ms.saturating_add(MOTION_FRAME_MS);
            self.state.repaint().is_ok()
        } else {
            false
        };
        if (window_painted || motion_painted) && self.flush().is_err() {
            self.state.closed = true;
        }
    }

    /// Take the welcome's landing flag (night-cybergym-8): true
    /// exactly once, when the opening ends — by its own clock or by
    /// a skip (any input lands the world at once), and for every
    /// ambient opening (night-cybergym-11) with the very first
    /// frame. The player drains it into the landing banner the
    /// measuring batteries wait for — the line is the OPENING's own
    /// words (the birth keeps its historical line, every ambient
    /// mode names itself), always ending in "the world stands".
    pub fn take_birth_landed(&mut self) -> Option<&'static str> {
        if std::mem::take(&mut self.state.birth_landed) {
            Some(self.state.settings.opening.landing_line())
        } else {
            None
        }
    }

    /// Take the edit form's verbose notices (night-cybergym-7):
    /// the bind confirmations and the refusal words the player's
    /// terminal prints — the honest lane beside the blink.
    pub fn take_edit_notices(&mut self) -> Vec<String> {
        std::mem::take(&mut self.state.edit_notices)
    }

    /// Take the pending play-mode pointer replays (the pass-through
    /// lane). Under the deferral law the queue only ever holds
    /// CLOSED gestures (press, motions, the closing release), so
    /// the player drains each one whole — on the schedule
    /// `overlay::pass_through` builds for it.
    pub fn take_pointer_replays(&mut self) -> Vec<PointerReplay> {
        std::mem::take(&mut self.state.pointer_replays)
    }

    /// True while a closed gesture waits in the replay queue. The
    /// player asks before it takes: the quiet lane (a held bubble
    /// key) leaves the queue standing (night-cybergym-18).
    pub fn has_pointer_replays(&self) -> bool {
        !self.state.pointer_replays.is_empty()
    }

    /// Drop every queued gesture — the quiet lane's patience ran out.
    /// Returns how many events left the queue.
    pub fn drop_pointer_replays(&mut self) -> usize {
        let dropped = self.state.pointer_replays.len();
        self.state.pointer_replays.clear();
        dropped
    }

    /// Empty the input region for a replay press (the synthetic
    /// gesture must fall through to the app below). The commit this
    /// writes is BUFFERED until a flush; the player rides
    /// [`Scene::sync_region`] right after, so the compositor applies
    /// the empty region before the synthetic press exists.
    pub fn begin_pass_through(&mut self) -> Result<(), BubbleError> {
        if self.state.pass_through {
            return Ok(());
        }
        self.state.pass_through = true;
        self.state.apply_input_region()
    }

    /// End the pass-through window: the rings (or the edit boxes)
    /// come back. The player rides this BEFORE the synthetic release
    /// (night-cybergym-18): the app below holds the implicit grab
    /// until the release lands, and the release is what hands the
    /// pointer focus back to the ring — the finger cursor returns
    /// with no synthetic motion. Ride [`Scene::sync_region`] after
    /// it, so the restored region is applied before the release.
    pub fn end_pass_through(&mut self) -> Result<(), BubbleError> {
        if !self.state.pass_through {
            return Ok(());
        }
        self.state.pass_through = false;
        self.state.apply_input_region()
    }

    /// Wait until the compositor APPLIED the region the last commit
    /// wrote (night-cybergym-18): a `wl_display.sync` roundtrip. The
    /// compositor answers the sync only after it processed every
    /// request that preceded it, so the roundtrip returning IS the
    /// proof the region stands. Every event the compositor sent on
    /// the way is dispatched here too — through the scene's own
    /// handlers, while the window flag still reads what the player
    /// last set — so an echo that arrives inside the window meets
    /// the echo law with the law armed.
    pub fn sync_region(&mut self) -> Result<usize, BubbleError> {
        let dispatched = self.queue.roundtrip(&mut self.state).map_err(|e| {
            self.state.closed = true;
            BubbleError::Disconnected(e.to_string())
        })?;
        self.conn.flush().map_err(|e| {
            self.state.closed = true;
            BubbleError::Disconnected(e.to_string())
        })?;
        Ok(dispatched)
    }

    /// Open the echo window around a synthetic press: the stamp is
    /// the kernel-clock millisecond read just before the write
    /// (night-cybergym-18, the echo identity).
    pub fn note_echo_press(&mut self, press_ms: u32) {
        self.state.echo_window = Some(pass_through::echo_window_opens(press_ms));
    }

    /// Close the echo window's far edge past a synthetic release.
    pub fn note_echo_release(&mut self, release_ms: u32) {
        if let Some(window) = self.state.echo_window {
            self.state.echo_window = Some(pass_through::echo_window_closes(window, release_ms));
        }
    }

    /// True while the compositor's pointer stands exactly where a
    /// gesture pressed (night-cybergym-18): the replay's press lands
    /// in place only then — a pointer that moved on (the gesture
    /// waited on a quiet lane) or left the ring gets the aim.
    pub fn pointer_stands_at(&self, x: i32, y: i32) -> bool {
        self.state.pointer == Some((f64::from(x), f64::from(y)))
    }

    /// Take the echo ledger: how many presses the two echo nets
    /// dropped since the last read (the verbose lane's own line).
    pub fn take_echo_drops(&mut self) -> u64 {
        std::mem::take(&mut self.state.echo_drops)
    }

    /// The parked console's config write, handed to the player —
    /// exactly the drops queue's shape (night-masterzen-3). A
    /// console drop is one save.
    pub fn take_console_drop(&mut self) -> Option<(i32, i32)> {
        self.state.console_drop.take()
    }

    /// The parked set-master window's config write (night-cybergym-3,
    /// the drag-by-header law): the same lane a console drop rides —
    /// one park, one save, one banner.
    pub fn take_window_drop(&mut self) -> Option<(i32, i32)> {
        self.state.window_drop.take()
    }

    /// Settle a carry without dropping it elsewhere: the carried
    /// bubble parks exactly where it stands and its place joins the
    /// drops queue (the edit-exit settle lane — the owner's save law).
    /// The selection clears with it: a new edit session starts
    /// unselected.
    pub fn settle_carry(&mut self) {
        if let Some(carry) = self.state.carry.take() {
            if let Some(bubble) = self.state.bubbles.iter().find(|b| b.key == carry.key) {
                self.state.drops.push((bubble.key, bubble.x, bubble.y));
            }
            if self.state.apply_input_region().is_err() {
                self.state.closed = true;
            }
            if self.state.repaint().is_err() {
                self.state.closed = true;
            }
        }
        self.state.selected = None;
    }

    /// The rebind lane's write (night-cybergym-3 shape): the bubble
    /// keyed `from` becomes keyed `to` with the named inject — the
    /// same box, the new key's glyph and, for the arrow lane, the
    /// arrow's own real function. The config already refused the
    /// collision; this half only follows it. The carry and the
    /// selection follow the rekey (a carried or selected bubble
    /// rebinds in place — the owner's flow).
    pub fn rebind_bubble(
        &mut self,
        from: crate::keys::Key,
        to: crate::keys::Key,
        inject: crate::config::BubbleInject,
    ) -> Result<(), BubbleError> {
        if self.state.closed {
            return Err(BubbleError::Closed);
        }
        if let Some(bubble) = self.state.bubbles.iter_mut().find(|b| b.key == from) {
            bubble.key = to;
            bubble.inject = inject;
        }
        if let Some(carry) = &mut self.state.carry
            && carry.key == from
        {
            carry.key = to;
        }
        if self.state.selected == Some(from) {
            self.state.selected = Some(to);
        }
        self.state.repaint()?;
        self.conn
            .flush()
            .map_err(|e| BubbleError::Disconnected(e.to_string()))
    }

    /// Take the completed carries since the last call — the edit lane's
    /// output, the persistence contract.
    pub fn take_drops(&mut self) -> Drops {
        std::mem::take(&mut self.state.drops)
    }

    /// The del pill's drained key (the deferred lanes gone live):
    /// the player's config write — the bubble already left the
    /// live scene (the click removed it); the file follows here.
    pub fn take_deleted_bubble(&mut self) -> Option<crate::keys::Key> {
        self.state.deleted_bubble.take()
    }

    /// The browser's loaded layout (the deferred lanes gone live):
    /// the named session's bubbles — the live scene already swapped;
    /// the player writes them into the bubble config (zenictra.toml,
    /// the atomic writer) so the next `on` boots the loaded setup.
    pub fn take_loaded_layout(&mut self) -> Option<Vec<crate::config::Bubble>> {
        self.state.loaded_layout.take()
    }

    /// The loaded session's name (night-cybergym-12): paired with
    /// [`Self::take_loaded_layout`] — the banner that prints the load
    /// names the session it loaded.
    pub fn take_loaded_name(&mut self) -> Option<String> {
        self.state.loaded_name.take()
    }

    /// The window's layout edit (night-masterzen-3): the whole live
    /// layout after an add-bubble, a del-bubble, or a save-setup —
    /// the live scene already carries it; the player writes it into
    /// the bubble config so the next `on` boots the edited setup
    /// (the same lane a session load rides, its own name).
    pub fn take_layout_edit(&mut self) -> Option<Vec<crate::config::Bubble>> {
        self.state.layout_edit.take()
    }

    /// Spawn a NEW bubble (the add lane, the owner's ask: "user can
    /// add upto 50 key"): the key lands at [`spawn_position`]'s
    /// place (the center, cascading past collisions, clamped). The
    /// scene's live list takes it (the repaint and the input
    /// region follow); the CALLER adds the config's row (the
    /// player's lane) so the two lists never drift.
    pub fn spawn_bubble(&mut self, key: crate::keys::Key) -> Result<(i32, i32), BubbleError> {
        let size = self.state.style.size;
        let (x, y) = spawn_position(
            &self.state.bubbles,
            self.state.width,
            self.state.height,
            size,
        );
        // The key's own default (night-cybergym-3): an arrow key
        // spawns the arrow button — key and inject the arrow; a
        // character key spawns a pointer bubble.
        self.state.bubbles.push(crate::config::Bubble {
            key,
            x,
            y,
            inject: crate::config::default_inject_for(key),
        });
        if self.state.apply_input_region().is_err() {
            self.state.closed = true;
        }
        self.state.repaint()?;
        Ok((x, y))
    }

    /// Hide the whole scene: the buffer detaches and the surface
    /// presents nothing (the M0 spike's hide phase, the diagnostic
    /// lane's eyes-off mode). `set_hidden(false)` repaints.
    pub fn set_hidden(&mut self, hidden: bool) -> Result<(), BubbleError> {
        if self.state.closed {
            return Err(BubbleError::Closed);
        }
        if self.state.hidden == hidden {
            return Ok(());
        }
        self.state.hidden = hidden;
        if hidden {
            self.state.surface.attach(None, 0, 0);
            self.state.surface.commit();
            self.conn
                .flush()
                .map_err(|e| BubbleError::Disconnected(e.to_string()))
        } else {
            self.state.repaint()?;
            self.conn
                .flush()
                .map_err(|e| BubbleError::Disconnected(e.to_string()))
        }
    }

    /// True when the compositor closed the surface (or the
    /// connection died) — the caller's shutdown verdict.
    pub fn is_closed(&self) -> bool {
        self.state.closed
    }

    /// The compositor connection's socket — for callers that poll
    /// [this fd, their own fds] in one loop.
    pub fn socket_fd(&self) -> BorrowedFd<'_> {
        let raw = self
            .conn
            .prepare_read()
            .expect("the single-threaded queue always prepares")
            .connection_fd()
            .as_raw_fd();
        // SAFETY: the raw fd is the connection's socket, owned by
        // self.conn, which outlives the returned borrow (the borrow
        // is tied to &self).
        unsafe { BorrowedFd::borrow_raw(raw) }
    }

    /// Flush pending requests to the compositor.
    pub fn flush(&self) -> Result<(), BubbleError> {
        self.conn
            .flush()
            .map_err(|e| BubbleError::Disconnected(e.to_string()))
    }

    /// Run the handlers for events already read into the queue.
    ///
    /// The flush law: a dispatched handler may queue requests of its
    /// own — the seat's `get_pointer` when a pointer capability is
    /// announced mid-session, a pointer handler's repaint commits —
    /// and the client backend buffers every request until an
    /// explicit flush (a full out-buffer is the only other thing
    /// that empties it). Without this flush, the `get_pointer` for a
    /// pointer that appears after startup (a headless seat's virtual
    /// pointer; a USB mouse plugged in mid-session) never reaches
    /// the compositor, so the compositor has no wl_pointer to
    /// deliver to and every pointer event dies unread — the proof
    /// seat's press row, red since night-masterclass-2 while the
    /// owner's desktop worked (its seat owns a pointer from boot, so
    /// the bind rides the startup roundtrip). And on a live desktop
    /// the pointer-driven repaints (the selection ring, the carry's
    /// follow) froze in the buffer until it filled — the carried
    /// bubble sticking at its home through a whole drag, the exact
    /// "stuck in place" the owner reported.
    pub fn dispatch_pending(&mut self) -> Result<usize, BubbleError> {
        let dispatched = self.queue.dispatch_pending(&mut self.state).map_err(|e| {
            self.state.closed = true;
            BubbleError::Disconnected(e.to_string())
        })?;
        self.conn.flush().map_err(|e| {
            self.state.closed = true;
            BubbleError::Disconnected(e.to_string())
        })?;
        Ok(dispatched)
    }

    /// Read compositor events from the socket and dispatch them (one
    /// batch — call from a poll wake on [`Self::socket_fd`]).
    pub fn read_socket(&mut self) -> Result<usize, BubbleError> {
        let Some(guard) = self.conn.prepare_read() else {
            // Another thread is mid-read; our batch arrives with its
            // dispatch.
            return Ok(0);
        };
        guard
            .read()
            .map_err(|e| BubbleError::Disconnected(e.to_string()))?;
        self.dispatch_pending()
    }
}

/// The compositor-visible state: every proxy plus the buffer, the
/// bubbles, and the edit lane. Not Clone — one surface, one state.
struct SceneState {
    qh: QueueHandle<Self>,
    surface: wl_surface::WlSurface,
    layer: super::protocol::zwlr_layer_surface_v1::ZwlrLayerSurfaceV1,
    compositor: wl_compositor::WlCompositor,
    shm: wl_shm::WlShm,
    /// The draw slots (night-cybergym-5, the drag-glitch fix): two
    /// buffers minimum, ping-ponged — a slot is BUSY from its attach
    /// until the compositor's `wl_buffer.release` frees it, so the
    /// renderer never rewrites pixels the compositor may still be
    /// reading (the single-buffer tear the owner watched as the
    /// window's contents glitching mid-drag). Grows to
    /// [`MAX_BUFFER_SLOTS`] when a compositor is slow to release;
    /// beyond the cap the round-robin reuses the oldest slot — a
    /// degraded frame beats a dead renderer, and the honest path
    /// (release-synced double buffering) is the norm.
    slots: Vec<SceneBuffer>,
    /// The round-robin cursor over [`Self::slots`] — the next
    /// repaint starts its free-slot search here.
    slot_cursor: usize,
    width: i32,
    height: i32,
    /// True after the first configure was acked (the layer-shell
    /// contract: no buffer may attach before that).
    configured: bool,
    closed: bool,
    /// The scene's bubbles — LIVE positions (a carry moves the live
    /// copy; the caller persists the drop).
    bubbles: Vec<crate::config::Bubble>,
    /// The keys currently down (press feedback).
    pressed: BTreeSet<crate::keys::Key>,
    /// The carried bubble (edit mode's attach lane), if any.
    carry: Option<Carry>,
    /// The completed carries, waiting for [`Scene::take_drops`].
    drops: Drops,
    /// The edit mode's selection: the last bubble pressed (the green
    /// ring, the rebind lane's target). It stands until another
    /// bubble is pressed, the empty scene is pressed, or the mode
    /// ends — there is no clock on it.
    selected: Option<crate::keys::Key>,
    /// The pointer's last known position. Play mode receives ring
    /// events since night-masterzen-1 (the gesture lane) — not only
    /// the edit mode's carries.
    pointer: Option<(f64, f64)>,
    /// True once the seat's capability event advertised a pointer and
    /// the pointer object was bound. The capability may re-announce;
    /// the bind happens exactly once per scene.
    pointer_bound: bool,
    /// The bound wl_pointer proxy itself, kept alive for the scene's
    /// whole life (the cursor lane's device holds its own reference
    /// via get_pointer; the seat's capability dispatch hands the
    /// proxy here so the object never drops while the seat speaks).
    pointer_dispatch_sink: Option<wl_pointer::WlPointer>,
    /// The cursor-shape lane (night-cybergym-15, the owner's ask:
    /// a click on a zenictra bubble must wear the FINGER cursor —
    /// "the cursor should change to the shape of a finger clicking"
    /// — whatever the OS theme, Wayland only): the manager is bound
    /// once when the pointer binds, and every wl_pointer Enter
    /// carries the enter's own serial forward into set_shape, the
    /// protocol's contract (a serial that does not match the latest
    /// enter is silently ignored). The device proxy is created in
    /// the seat's capability dispatch (the manager's get_pointer
    /// needs the LIVE wl_pointer), so the field is Option — None
    /// until the seat advertises a pointer on a compositor that
    /// implements wp_cursor_shape_manager_v1. Compositors without
    /// the extension never bind the manager: the lane degrades to
    /// the compositor's own default cursor, never a failure (the
    /// honest non-holder law the protocol module's doc names).
    cursor_shape_manager:
        Option<super::protocol::cursor_shape::wp_cursor_shape_manager_v1::WpCursorShapeManagerV1>,
    cursor_device:
        Option<super::protocol::cursor_shape::wp_cursor_shape_device_v1::WpCursorShapeDeviceV1>,
    /// The serial of the LAST wl_pointer Enter (the cursor lane's
    /// own book): set_shape's serial argument must match it, so the
    /// Enter handler records it before the shape request rides.
    pointer_enter_serial: u32,
    /// True once the seat's capability event advertised touch and
    /// the touch object was bound (night-cybergym-12, the touch lane):
    /// a touchscreen drives the same press/release/motion lanes the
    /// mouse does — the overlay is no longer pointer-only. Bound
    /// exactly once, whatever the seat re-announces.
    touch_bound: bool,
    /// The adopted touch's id (night-cybergym-12): the FIRST finger on
    /// the overlay drives its lanes (one overlay, one live pointer —
    /// the secondary fingers are the apps' own business); None while
    /// no adopted finger stands. The id is the compositor's own.
    touch_id: Option<i32>,
    /// The edit flag (the ring color and the input region both ride
    /// it).
    edit_mode: bool,
    /// The scope the NEXT edit-mode entry carries — the door's own
    /// ask, drained by the player's toggle (the gesture writes
    /// Float, the window rows write their door's scope).
    edit_scope_next: EditScope,
    /// The hidden flag (the buffer detaches; presentation stops).
    hidden: bool,
    style: SceneStyle,
    /// The right-click cadence's press times, ms since the scene's
    /// clock started (the edit gesture, night-masterzen-1 — the
    /// owner's ask: three right-clicks near a bubble, no terminal,
    /// no key).
    right_presses: std::collections::VecDeque<u64>,
    /// The cadence's verdict, waiting for the player's loop top (the
    /// scene cannot toggle the mode itself — the session owns it).
    edit_toggle_pending: bool,
    /// The play-mode pass-through replays, waiting for the player
    /// (the scene does not own the injector). A real gesture that
    /// landed on a ring is replayed on the virtual pointer so the
    /// app below receives it. Under the deferral law (the kwin
    /// wedge) the queue is only ever handed a gesture the real
    /// release ALREADY closed — [`SceneState::replay_buffer`] holds
    /// the open shape until then.
    pointer_replays: Vec<PointerReplay>,
    /// The open gesture's own recording (night-cybergym-17's second
    /// report, the deferral law): a press that landed on a ring
    /// opens a gesture (press + every motion of the held button);
    /// the real release closes it and hands the WHOLE shape to the
    /// queue in one atomic write — the synthetic press never rides
    /// while the real button is still held (two downs on one seat
    /// pointer at once is the wire shape that wedged kwin's button
    /// accounting and froze the owner's desktop).
    replay_buffer: Vec<PointerReplay>,
    /// True while a gesture is open (a replayed press awaiting its
    /// release — the implicit grab keeps delivering the held
    /// button's motions here).
    replaying: bool,
    /// True while the player empties the input region for a replay
    /// press (the synthetic press must fall through to the app
    /// below). The flag feeds [`input_rects`]; the player restores
    /// it before the synthetic release (the schedule law,
    /// night-cybergym-18 — `overlay::pass_through`).
    pass_through: bool,
    /// The echo window (night-cybergym-18): the kernel-clock
    /// milliseconds the player stamped around its own synthetic
    /// press and release. A LEFT Button(down) whose stamp lies inside
    /// it is the overlay's own press coming home, whatever the flag
    /// above reads when the event is dispatched — the second net
    /// behind [`echo_verdict`] (the window flag is only true while
    /// the player is inside the drain; an echo dispatched after it
    /// closed would otherwise read as a real press and arm the loop
    /// the owner's desktop froze on).
    echo_window: Option<(u32, u32)>,
    /// How many presses the two echo nets dropped — the verbose
    /// lane's own ledger.
    echo_drops: u64,
    /// The input region the surface last committed, as the pure
    /// law's own rects (night-cybergym-10, the region resync law's
    /// baseline). The region is a Wayland PROPERTY with no read
    /// back: every mode lane mutates the state the law reads and
    /// must remember to reapply — and a single lane that ever
    /// forgets leaves the surface holding a stale shape (the live
    /// session's one-way ratchet, twice: window switching dead
    /// until the player died, the cursor unable to reach anything
    /// while the bubbles still answered). The resync lane compares
    /// the law's rects against this record every loop tick and
    /// reasserts the region on a difference — a missed apply cannot
    /// outlive one loop iteration.
    region_applied: Vec<(i32, i32, i32, i32)>,
    /// The scene's own clock, the cadence window's timebase.
    clock: std::time::Instant,
    /// The black-hole birth's start (night-cybergym-8, the owner's
    /// ask): Some while the welcome sequence runs — set at the FIRST
    /// configure (the canvas's size known, the world about to stand),
    /// cleared at its end or its skip. None afterwards and for every
    /// re-configure (a resize never rebirths).
    birth: Option<std::time::Instant>,
    /// The birth's last painted frame (elapsed / BIRTH_FRAME_MS) —
    /// the tick's own pace gate, so the animation repaints at 30 fps
    /// and the poll's wake asks exactly for the next frame.
    birth_frame: u64,
    /// The welcome's landing flag (night-cybergym-8): true exactly
    /// once, when the sequence ends — by its clock or its skip. The
    /// player drains it into the landing banner line the measuring
    /// batteries wait for (a parked player is quiet; a birthing one
    /// is a bounded startup, and the batteries' windows open after
    /// the landing).
    birth_landed: bool,
    /// The brand flash's start (night-cybergym-13): Some while the
    /// opening runs — set at the FIRST configure like the birth,
    /// cleared at its end or its skip. None afterwards and for every
    /// re-configure (a resize never re-flashes).
    brand: Option<std::time::Instant>,
    /// The brand flash's last painted frame (elapsed / BRAND_FRAME_MS)
    /// — the tick's own pace gate.
    brand_frame: u64,
    /// The press motion's phase accumulator, ms
    /// (night-cybergym-13): advanced only while a key or a window
    /// cell is held, so the four motions loop on the sheet's choice.
    motion_ms: u64,
    /// The floating window's close fade (night-cybergym-12): the
    /// moment the close row was pressed — the panel eases out over
    /// [`WINDOW_FADE_MS`] and the menu folds at the end. None while
    /// no fade runs.
    window_closing: Option<std::time::Instant>,
    /// The set-master's menu stack (night-masterzen-2, oxyzenQ-77ADC): the
    /// open menu state — modal, any press resolves it.
    menu: MenuState,
    /// The live oxyzenQ-77ADC settings (night-masterzen-2): the sheet's
    /// pills mutate these realtime; the player polls the dirty flag
    /// and saves (hash + verify) on its own loop.
    settings: crate::settings::Settings,
    /// True when the settings changed since the player's last
    /// persist (the save lane's trigger).
    adc_dirty: bool,
    /// The typed-entry state while a strip stands open (the
    /// deferred lanes gone live): the buffer, its kind, and the
    /// verdict word the field paints. None while no strip is up.
    entry: Option<EntryState>,
    /// The live edit form (night-cybergym-7, the owner's
    /// redesign): Some while a field stands focused — the focused
    /// field, the two typed buffers, and any standing refusal's
    /// blink phase. Every OTHER window action resolves it (the
    /// click IS the intent marker; one intent at a time).
    edit_form: Option<EditForm>,
    /// The edit form's verbose notices (night-cybergym-7), queued
    /// for the player's println — the terminal's own honest lane
    /// ("not only the verbose lane should tell about invalid input").
    edit_notices: Vec<String>,
    /// The ACTIVE session's name (night-masterzen-3): set by a
    /// save (the name it saved under) and by a load (the name it
    /// loaded); None while the live setup belongs to no session.
    active_session: Option<String>,
    /// The deleted bubble's key, queued for the player's config
    /// write exactly like a drop (the window's del lanes).
    deleted_bubble: Option<crate::keys::Key>,
    /// A loaded session's layout, queued for the player's config
    /// write (the session pill's load lane — the bubbles swapped
    /// live, the file follows on the player's loop).
    loaded_layout: Option<Vec<crate::config::Bubble>>,
    /// The loaded session's name (night-cybergym-12, the honest
    /// ledger): the pill that was pressed — the player's load banner
    /// names it (the old line said only "the session loaded", four
    /// loads in a row read as one lying line).
    loaded_name: Option<String>,
    /// The window's layout edit (night-masterzen-3), queued for
    /// the player's config write: the whole live layout (an
    /// add-bubble, a del-bubble, or a save-setup) — the config
    /// follows on the player's loop, the same lane a session load
    /// rides.
    layout_edit: Option<Vec<crate::config::Bubble>>,
    /// The console bubble's LIVE position (night-masterzen-3): the
    /// config's parked place once the configure sized the output,
    /// the reserved top-right corner when the file never placed
    /// it, and wherever the owner is dragging it mid-stroke.
    console: (i32, i32),
    /// The config's parked console place, verbatim (the live
    /// position's first-configure seed).
    console_from_config: Option<(i32, i32)>,
    /// True once the first configure parked the console (the seed
    /// happens once; a resize only re-clamps the live position).
    console_set: bool,
    /// The console bubble's live drag (night-masterzen-3) — see
    /// [`ConsoleCarry`]. The carry exists only while the button is
    /// held.
    console_carry: Option<ConsoleCarry>,
    /// The parked console's config write, queued for the player
    /// exactly like a bubble's drop.
    console_drop: Option<(i32, i32)>,
    /// The set-master window's live origin (night-cybergym-3): the
    /// dragged-or-parked top-left; None while it never moved (the
    /// parked-from-config or centered derivation answers then).
    window_pos: Option<(i32, i32)>,
    /// The config's parked window place, verbatim (the live
    /// origin's first-open seed).
    window_from_config: Option<(i32, i32)>,
    /// The set-master window's live drag — see [`WindowCarry`]. The
    /// carry exists only while the button is held.
    window_carry: Option<WindowCarry>,
    /// The window drag's paint coalescing (night-cybergym-4, the
    /// "kesetrum" glitch fix): true when a motion moved the window
    /// and the frame has not painted it yet — the Frame event (the
    /// compositor's own batch boundary) flushes it.
    window_pending: bool,
    /// The last window-drag paint's instant (the pace law's clock).
    window_last_paint: Option<std::time::Instant>,
    /// The window's live scroll (night-cybergym-4, the frame law):
    /// the content's offset inside the viewport, clamped to the
    /// scroll max — the wheel and the panel-drag lane own it, the
    /// open resets it, and every content change re-clamps it.
    window_scroll: i32,
    /// The panel-drag scroll carry (night-cybergym-4): a press on
    /// the panel's own body (not a cell, not the grip) — see
    /// [`ScrollCarry`]. The click-versus-drag verdict rides the
    /// release (a moved one scrolled; an unmoved one is the desktop's
    /// own click, swallowed — night-cybergym-5 retired the resolve:
    /// only the window's own verbs close it).
    scroll_carry: Option<ScrollCarry>,
    /// The window's height-only resize carry (night-cybergym-5): a
    /// press on the panel's bottom-edge grip — see
    /// [`ResizeCarry`]. The width is never resizable (the
    /// fixed-frame law); the release settles the height where the
    /// finger left it (session-only — the park, not the height,
    /// persists).
    resize_carry: Option<ResizeCarry>,
    /// The window's live height override (night-cybergym-5): Some
    /// once the owner has dragged the bottom grip; the surface
    /// build clamps it to the MIN..=MAX band every frame.
    window_height: Option<i32>,
    /// The parked window's config write, queued for the player
    /// exactly like a console drop.
    window_drop: Option<(i32, i32)>,
    /// The window's pressed cell (the premium touch's state — the
    /// paint reads the ACTION, the release clears it).
    window_press: Option<SheetAction>,
}

/// One play-mode pointer replay (night-masterzen-1): the pass-through
/// lane. A real gesture that landed on a bubble's ring is replayed on
/// the virtual pointer while the overlay's input region is
/// temporarily empty — the app below receives the click (or the
/// drag, motion for motion) it aimed at. Since night-cybergym-18 the
/// lane rides the pure schedule (`overlay::pass_through`): the empty
/// region is APPLIED before the press, the region RETURNS before the
/// release, and a click carries no motion of its own.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PointerReplay {
    /// The button went down at (x, y) somewhere the pointer was not:
    /// the gesture was born on the touchscreen, so the synthetic
    /// press aims there first.
    Press(i32, i32),
    /// The button went down at (x, y) where the pointer already
    /// stood (the mouse's own gesture): the synthetic press lands in
    /// place — no aim, no motion, nothing tugs the cursor. A gesture
    /// that waited for a quiet lane still aims (the pointer may have
    /// moved since); the schedule decides.
    PressHere(i32, i32),
    /// The pointer moved while the button was down: the synthetic
    /// walk (the same pure aim the drag law rides).
    Motion(i32, i32),
    /// The button came up: the synthetic release, after the region
    /// returned (the app below holds the implicit grab until it
    /// lands).
    Release,
}

/// Which surface handed the button lane its event
/// (night-cybergym-18): the mouse's pointer, or the touchscreen's
/// adopted finger. The replay lane presses in place only for the
/// pointer — a finger's position was never the pointer's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonOrigin {
    Pointer,
    Touch,
}

/// The edit gesture's window, whole milliseconds (night-masterzen-1,
/// the owner's ask: "3-4 right-clicks near a bubble"). Three presses
/// inside this window toggle the mode.
pub const GESTURE_WINDOW_MS: u64 = 1500;
/// The edit gesture's press count.
pub const GESTURE_CLICKS: usize = 3;

/// The edit gesture's pure law: push the fresh right-press time,
/// drop the entries older than the window, and fire exactly when the
/// count reaches [`GESTURE_CLICKS`] — firing clears the list, so the
/// fourth click of a happy hand never double-toggles. Pure over the
/// press list and the clock's reading, pinned by the scene tests.
pub fn right_cadence(presses: &mut std::collections::VecDeque<u64>, now_ms: u64) -> bool {
    while let Some(&first) = presses.front()
        && now_ms.saturating_sub(first) > GESTURE_WINDOW_MS
    {
        presses.pop_front();
    }
    presses.push_back(now_ms);
    if presses.len() >= GESTURE_CLICKS {
        presses.clear();
        return true;
    }
    false
}

/// A memfd-backed, mmap-ed ARGB8888 pixel buffer shared with the
/// compositor through wl_shm (the bubble lane's shape, sized to the
/// whole output).
struct ShmMapping {
    ptr: *mut u8,
    len: usize,
}

// SAFETY: the mapping is only ever touched from the thread that owns
// the Scene (single-threaded event queue).
unsafe impl Send for ShmMapping {}
unsafe impl Sync for ShmMapping {}

impl Drop for ShmMapping {
    fn drop(&mut self) {
        // SAFETY: the pointer and length are exactly what mmap
        // returned; the pool (dropped before this, per the field
        // order in SceneState) no longer references the memory.
        unsafe {
            libc::munmap(self.ptr as *mut libc::c_void, self.len);
        }
    }
}

impl SceneState {
    /// The carry lane's follow: the carried bubble keeps its grab
    /// offset under the pointer (the bubble moves exactly as far as
    /// the pointer does — no centering, no jump), clamped on screen,
    /// then repaints. Called on every motion while carrying.
    fn carry_follow(&mut self) {
        let (px, py) = self.carry_pointer();
        let Some(carry) = self.carry else {
            return;
        };
        let size = self.style.size;
        let (x, y) = carry_pos(
            px,
            py,
            carry.offset_x,
            carry.offset_y,
            self.width,
            self.height,
            size,
        );
        if let Some(bubble) = self.bubbles.iter_mut().find(|b| b.key == carry.key) {
            bubble.x = x;
            bubble.y = y;
        }
        if self.repaint().is_err() {
            self.closed = true;
        }
    }

    /// The pointer's last known position in bubble pixels. The
    /// follow and the drop park the bubble under the LAST position
    /// the compositor delivered — nothing is invented.
    fn carry_pointer(&self) -> (i32, i32) {
        match self.pointer {
            Some((px, py)) => (px as i32, py as i32),
            None => (0, 0),
        }
    }

    /// The carry lane's drop: the carried bubble parks where it
    /// stands (one last follow for a press that arrived ahead of its
    /// motion), the settled place lands in the drops queue, and the
    /// input region returns to the bubbles' own boxes (the desktop
    /// is clickable again — the drop IS the persist signal). The
    /// dropped bubble stays selected.
    fn drop_carry(&mut self) {
        self.carry_follow();
        let Some(carry) = self.carry.take() else {
            return;
        };
        if let Some(bubble) = self.bubbles.iter().find(|b| b.key == carry.key) {
            self.drops.push((bubble.key, bubble.x, bubble.y));
        }
        // The settled bubble's box moved: the input region follows it
        // home, or the next press lands on the OLD rect while the NEW
        // home passes clicks through.
        if self.apply_input_region().is_err() {
            self.closed = true;
        }
        if self.repaint().is_err() {
            self.closed = true;
        }
    }

    /// The console carry's follow (night-masterzen-3): every motion
    /// while the button is held moves the console by the grab
    /// offset, clamped to the output — the same law
    /// [`carry_follow`](Self::carry_follow) walks a carried bubble
    /// through. The first motion outside the click floor flips the
    /// stroke's verdict to a drag; inside it, the press is still a
    /// click and the console stays put.
    fn console_follow(&mut self) {
        let Some(carry) = self.console_carry else {
            return;
        };
        let Some((px, py)) = self.pointer else {
            return;
        };
        if !carry.dragging && !console_dragging(px, py, carry.press_x, carry.press_y) {
            return;
        }
        let (x, y) = clamp_pos(
            px as i32 - carry.offset_x,
            py as i32 - carry.offset_y,
            self.width,
            self.height,
            self.style.size,
        );
        self.console_carry = Some(ConsoleCarry {
            dragging: true,
            ..carry
        });
        self.console = (x, y);
        if self.repaint().is_err() {
            self.closed = true;
        }
    }

    /// The oxyzenQ-77ADC window's cell actions (night-masterzen-3): every
    /// click mutates the live state REALTIME — the row's own label
    /// carries the live value ("size: 56", "engine: adaptive"), the
    /// [active] mark moves to the clicked option, and the window
    /// stays open across its own cells (the realtime tuning law the
    /// sheet already carried). The input region follows a size that
    /// moved hit boxes, and the dirty flags hand the persists (hash
    /// + verify + the config write) to the player's loop.
    fn window_cell_action(&mut self, action: SheetAction) {
        // A closing panel is deaf (night-cybergym-12): the close fade
        // owns the window until it folds — a second press on a cell
        // mid-ramp neither re-arms the fade nor fires a stale action.
        if self.window_closing.is_some() {
            return;
        }
        let before = self.settings.clone();
        // The form's own one-intent law (night-cybergym-7): every
        // action OUTSIDE the form resolves it — a click IS the
        // intent marker, and the form's own three cells are the
        // only ones that keep it standing.
        if !matches!(
            action,
            SheetAction::FocusEditNo | SheetAction::FocusEditKey | SheetAction::ConfirmEdit
        ) {
            self.edit_form = None;
        }
        match action {
            // The float door (night-cybergym-4, the separation law
            // carried on half-width): the same enter-toggle, the
            // FLOAT scope — the drag lane, the rebind lane quiet.
            // The keys door retired with the manager
            // (night-cybergym-5): the edit-key rows are the keys
            // lane, a row's arm the explicit intent.
            SheetAction::SetupFloat => {
                self.edit_toggle_pending = true;
                self.edit_scope_next = EditScope::Float;
                self.menu = MenuState::Closed;
            }
            // The edit form's field focuses (night-cybergym-7, the
            // owner's redesign): a click on a field IS the focus —
            // the keyboard feeds it from the next stroke. The form
            // is ONE state: the buffers and any standing refusal
            // carry across the switch (switching fields is not a
            // new answer).
            SheetAction::FocusEditNo => {
                self.edit_form = Some(EditForm::focus(EditField::No, self.edit_form.take()));
            }
            SheetAction::FocusEditKey => {
                self.edit_form = Some(EditForm::focus(EditField::Key, self.edit_form.take()));
            }
            // The confirm button (night-cybergym-7, the owner's
            // ask: "confirm perubahan realtime tanpa wait jeda 3
            // detik seperti versi old"): the judge runs on the
            // CLICK. A bind lands live (the form resolves, the
            // blink gone); the target's own key resolves clean
            // too (the correct input that was already correct);
            // every refusal stands as its own color on its own
            // field — RED the invalid input, YELLOW the taken key
            // — the blip riding until a correct confirm clears
            // it, the same word queued for the verbose lane.
            SheetAction::ConfirmEdit => {
                let Some(form) = self.edit_form.clone() else {
                    return;
                };
                let bubble_keys: Vec<crate::keys::Key> =
                    self.bubbles.iter().map(|b| b.key).collect();
                match edit_confirm_judge(&form.no_buffer, &form.key_buffer, &bubble_keys) {
                    ConfirmVerdict::Bind { no, to } => {
                        let from = bubble_keys[no - 1];
                        self.rebind_bubble_live(from, to);
                        self.edit_notices
                            .push(format!("bubble no. {no} is now bound to '{to}'"));
                        // The form resolves with the bind: the field's
                        // word resets to its placeholder, the blink is
                        // gone (the correct input landed).
                        self.edit_form = None;
                    }
                    ConfirmVerdict::SameKey(word) => {
                        self.edit_notices.push(word);
                        // Already correct — nothing changes, the
                        // blink clears all the same.
                        self.edit_form = None;
                    }
                    ConfirmVerdict::BadNumber(word) => {
                        self.edit_notices.push(word.clone());
                        // The blip stands on the number field — the
                        // buffers stay (the eye reads what it
                        // typed) until a correct confirm resolves.
                        self.edit_form = Some(EditForm {
                            focus: form.focus,
                            no_buffer: form.no_buffer,
                            key_buffer: form.key_buffer,
                            refusal: Some(EditRefusal {
                                field: EditField::No,
                                blink: EditBlink::Red,
                                word,
                            }),
                            blink_on: true,
                            blink_last_flip: std::time::Instant::now(),
                        });
                    }
                    ConfirmVerdict::InvalidKey(word) => {
                        self.edit_notices.push(word.clone());
                        // The red blip on the key field.
                        self.edit_form = Some(EditForm {
                            focus: form.focus,
                            no_buffer: form.no_buffer,
                            key_buffer: form.key_buffer,
                            refusal: Some(EditRefusal {
                                field: EditField::Key,
                                blink: EditBlink::Red,
                                word,
                            }),
                            blink_on: true,
                            blink_last_flip: std::time::Instant::now(),
                        });
                    }
                    ConfirmVerdict::Collision(word) => {
                        self.edit_notices.push(word.clone());
                        // The yellow blip — the taken key's own color.
                        self.edit_form = Some(EditForm {
                            focus: form.focus,
                            no_buffer: form.no_buffer,
                            key_buffer: form.key_buffer,
                            refusal: Some(EditRefusal {
                                field: EditField::Key,
                                blink: EditBlink::Yellow,
                                word,
                            }),
                            blink_on: true,
                            blink_last_flip: std::time::Instant::now(),
                        });
                    }
                }
            }
            // The add lane: the next free key of the 50-key domain
            // (a letter, then a digit, then a symbol, then an arrow),
            // the key's own default inject (an arrow key spawns the
            // arrow button), the spawn cascade (the center, past
            // collisions, clamped — the same craft the player's
            // spawn lane rides). The 50-key law and the free-key law
            // name their own refusals by doing nothing (the dim law
            // paints them before the click ever lands).
            SheetAction::AddBubble => {
                if self.bubbles.len() < crate::config::MAX_BUBBLES
                    && let Some(key) = next_free_key(&self.bubbles)
                {
                    let (x, y) =
                        spawn_position(&self.bubbles, self.width, self.height, self.style.size);
                    self.bubbles.push(crate::config::Bubble {
                        key,
                        x,
                        y,
                        inject: crate::config::default_inject_for(key),
                    });
                    self.layout_edit = Some(self.bubbles.clone());
                }
            }
            // The del lane: the layout's LAST bubble leaves —
            // deterministic, the counter row names the count the
            // minus walks down. The form keeps its own state (its
            // number is judged at the confirm against whatever
            // the layout then holds — an out-of-range number
            // refuses there, honestly).
            SheetAction::DelBubble => {
                if let Some(bubble) = self.bubbles.pop() {
                    self.pressed.remove(&bubble.key);
                    if self.selected == Some(bubble.key) {
                        self.selected = None;
                    }
                    if self.carry.as_ref().is_some_and(|c| c.key == bubble.key) {
                        self.carry = None;
                    }
                    self.layout_edit = Some(self.bubbles.clone());
                }
            }
            // The save row: settle the edit mode (the same toggle,
            // the save direction), queue the whole live layout's
            // config write, and mark the settings dirty — the owner's
            // "save current setup", everything at once. The window
            // RESOLVES with the save (the old save pill's own law:
            // the settle returns the desktop, the panel folds).
            SheetAction::SaveSetup => {
                if self.edit_mode {
                    self.edit_toggle_pending = true;
                }
                self.layout_edit = Some(self.bubbles.clone());
                self.adc_dirty = true;
                self.menu = MenuState::Closed;
            }
            // A session pill: load its layout (the same lane the old
            // browser's click rode — the bubbles swap live, the
            // selection and carries clear, the player's config write
            // follows) and the name becomes the active one.
            // night-cybergym-11, the advanced look lanes: a session
            // that carries the theme, the style, the engine, or the
            // opening applies them REALTIME — the same laws their
            // own rows ride (the tuning law); a LEGACY session
            // (None lanes) keeps the live values, nothing forced.
            SheetAction::LoadSession(name) => {
                if let Some(session) = self
                    .settings
                    .sessions
                    .iter()
                    .find(|s| s.name == name)
                    .cloned()
                {
                    if let Some(theme) = session.theme {
                        let (start, end) = theme.pair();
                        self.settings.theme = theme;
                        self.settings.color = start;
                        self.style.gradient_start = start;
                        self.style.gradient_end = end;
                    }
                    if let Some(style) = session.style {
                        self.settings.style = style;
                        self.style.shape = style;
                    }
                    if let Some(engine) = session.engine {
                        self.settings.engine = engine;
                        crate::inject::set_spin_tail_ns(engine.spin_us() * 1_000);
                    }
                    if let Some(opening) = session.opening {
                        self.settings.opening = opening;
                    }
                    if let Some(motion) = session.motion {
                        self.settings.motion = motion;
                    }
                    self.bubbles = session.layout;
                    self.selected = None;
                    self.carry = None;
                    self.pressed.clear();
                    self.loaded_layout = Some(self.bubbles.clone());
                    self.loaded_name = Some(name.clone());
                    self.active_session = Some(name);
                }
            }
            // The add-session row: the name entry strip opens (its
            // own modal surface — the commit saves the LIVE layout
            // under the typed name, the window returns).
            SheetAction::AddSession => {
                self.menu = MenuState::NameEntry;
                self.entry = Some(EntryState::new(EntryKind::Name));
            }
            // The del-session row: the ACTIVE named session leaves
            // (the pill that wore [active]); an empty list is legal —
            // the live setup needs no name.
            SheetAction::DelSession => {
                if let Some(name) = self.active_session.clone() {
                    self.settings.sessions.retain(|s| s.name != name);
                    self.active_session = None;
                }
            }
            SheetAction::SetStyle(style) => {
                self.settings.style = style;
                self.style.shape = style;
            }
            SheetAction::SizeStep(step) => {
                self.settings.size_px = (self.settings.size_px + step).clamp(12, 64);
                self.style.size = self.settings.size_px;
            }
            SheetAction::FadeStep(step) => {
                self.settings.opacity = ((self.settings.opacity + step)
                    .clamp(crate::settings::OPACITY_FLOOR, 1.0)
                    * 10.0)
                    .round()
                    / 10.0;
                self.style.opacity = self.settings.opacity;
            }
            SheetAction::SetColor(color) => {
                self.settings.color = color;
                self.style.gradient_start = color;
            }
            // A canvas preset pill: it becomes the active one (the
            // default-layout coordinate space). night-cybergym-4: the
            // adoption/drop lanes are retired with their cells — the
            // OS's own condition is the truth the label names, the
            // kernel is the limit, and the preset list is the file's
            // own curated lane (hand edits while zenictra is off).
            SheetAction::SetCanvas(preset) => {
                self.settings.canvas = preset;
            }
            // The typed hex strip replaces the window (its own modal
            // surface — the commit returns or refuses with the
            // verdict word).
            SheetAction::OpenHex => {
                self.menu = MenuState::HexEntry;
                self.entry = Some(EntryState::new(EntryKind::Hex));
            }
            // Free the active color's saved slot (the ten-slot
            // law; the last color stays — the dim law names it).
            SheetAction::DropColor => {
                if self.settings.colors.len() > 1 {
                    self.settings.colors.retain(|c| *c != self.settings.color);
                }
            }
            // The engine row: the profile lands in the store AND
            // retunes the injector's live spin tail on the very
            // click (night-cybergym-2 — the row said "retooled
            // live" and the honest reading of the old handler was
            // boot-time-only: the atomic re-tuned at scene start and
            // session save, so a click bought the new profile only
            // after the next reload. Now the click IS the retune:
            // set_spin_tail_ns lands before the panel closes, and
            // the very next click's wait loop rides the new tail —
            // the seam the engine measurement pins).
            SheetAction::SetEngine(engine) => {
                self.settings.engine = engine;
                crate::inject::set_spin_tail_ns(engine.spin_us() * 1_000);
            }
            // The theme row: the pair applies REALTIME — every
            // bubble's gradient start AND end on the next frame —
            // and the active color follows the theme's own start
            // (the swatch lane's mark rides it; the color lane can
            // still refine the start after, the boot law applying
            // the theme's end beneath it).
            SheetAction::SetTheme(theme) => {
                let (start, end) = theme.pair();
                self.settings.theme = theme;
                self.settings.color = start;
                self.style.gradient_start = start;
                self.style.gradient_end = end;
            }
            // The opening row (night-cybergym-13): the choice SAVES at
            // once — the click is the save and the [active] mark
            // follows. The brand flash and the birth are both startup
            // shapes, so the selection names the next start honestly
            // (the ambient hot swap died with the four retired modes).
            SheetAction::SetOpening(opening) => {
                self.settings.opening = opening;
            }
            // The bubble-animation row (night-cybergym-13): the motion
            // applies REALTIME on the click — the very next pressed
            // bubble and cell ride it, no reload and no turn-off; the
            // dispatcher's own tail marks the store dirty.
            SheetAction::SetMotion(motion) => {
                self.settings.motion = motion;
            }
            // The close row: the panel folds with the same elegant
            // ramp the layer rides on turn-off (night-cybergym-12 —
            // the old close was an instant fold, and the owner called
            // the split out). The fade paints the panel out over
            // [`WINDOW_FADE_MS`] and the menu folds at the end.
            SheetAction::CloseWindow => {
                self.window_closing = Some(std::time::Instant::now());
            }
            // The turn-off row: the overlay leaves the desktop — the
            // same clean teardown the compositor-gone path walks (the
            // player's loop reads the closed flag and the process
            // exits through the surface's own destroy). The tap's
            // on/off stays the CLI verb's lane.
            SheetAction::TurnOff => {
                self.menu = MenuState::Closed;
                self.closed = true;
            }
        }
        if self.settings != before {
            self.adc_dirty = true;
        }
        // The scroll's re-clamp (night-cybergym-4): every content
        // change re-measures the ceiling — the manager's pills
        // re-wrap (the [active] mark lengthens its row), the
        // add/del rows land, the swatch row wraps with a new slot —
        // and a shorter estate must never leave the window
        // scrolled past its own end. One law, one place: the
        // action's tail, while the window still stands.
        if self.menu == MenuState::Window {
            self.window_clamp_scroll();
        }
        // The premium touch's resolve law: an action that folded
        // the window (setup-float, the strips, save, close,
        // turn-off) clears the press with it — a sunk cell never
        // leaks into the window's next open. The edit form folds
        // with it too: a typed buffer never leaks into a
        // window that is no longer there.
        if self.menu != MenuState::Window {
            self.window_press = None;
            self.edit_form = None;
        }
        // The size moved every hit box: the region follows, then the
        // frame. A failure closes the scene (the shutdown lane every
        // scene error rides).
        if self.apply_input_region().is_err() {
            self.closed = true;
        }
        if self.repaint().is_err() {
            self.closed = true;
        }
    }

    /// The strip's ok action — the thin orchestration over
    /// [`entry_commit`]'s pure verdict (the deferred lanes gone
    /// live). A REFUSAL stays open with the verdict word in the
    /// field (the owner's own words, the indicator on the input
    /// field — no crash, the strip answers); a CLEAN commit closes
    /// the strip and hands the persist to the player's loop (the
    /// dirty flag, the same lane every window change rides).
    fn commit_entry(&mut self) {
        let Some(entry) = self.entry.clone() else {
            self.menu = MenuState::Closed;
            return;
        };
        match entry_commit(
            entry.kind,
            &entry.buffer,
            &self.settings.colors,
            &self.settings.sessions,
        ) {
            CommitVerdict::Refuse(word) => {
                if let Some(entry) = self.entry.as_mut() {
                    entry.verdict = Some(word.to_string());
                }
            }
            CommitVerdict::ApplyHex {
                color,
                push_slot,
                stay_open,
            } => {
                // The color applies REALTIME (every bubble's
                // gradient on the next frame — the owner's
                // "zenictra change all button with that colors on
                // realtime"); the slot pushes when the law allows.
                self.settings.color = color;
                self.style.gradient_start = color;
                self.adc_dirty = true;
                if push_slot {
                    self.settings.colors.push(color);
                }
                if let Some(word) = stay_open {
                    if let Some(entry) = self.entry.as_mut() {
                        entry.verdict = Some(word.to_string());
                    }
                } else {
                    // The strip opened FROM the window (the type
                    // cell): a clean commit returns there — the
                    // window's own law, the set-master estate in one
                    // panel. A FRESH open: the scroll stands at the
                    // top (the open-reset law, night-cybergym-4).
                    self.menu = MenuState::Window;
                    self.window_scroll = 0;
                    self.entry = None;
                }
            }
            CommitVerdict::SaveSession { name } => {
                // The saved layout is the LIVE one (the bubbles as
                // they stand — the whole point of the save); the
                // ADVANCED look lanes ride with it
                // (night-cybergym-11, the owner's ask: "fungsi
                // save/loads session itu punya ability advanced
                // bisa save config theme, style, scheduler engine,
                // opening theme, end to end") — the theme, the
                // style, the engine, and the opening the estate
                // wears at the save. A same-named session re-saves
                // in place, and the saved name becomes the ACTIVE
                // one (the [active] mark follows it).
                let layout = self.bubbles.clone();
                let look = (
                    Some(self.settings.theme),
                    Some(self.settings.style),
                    Some(self.settings.engine),
                    Some(self.settings.opening),
                    Some(self.settings.motion),
                );
                self.active_session = Some(name.clone());
                if let Some(existing) = self.settings.sessions.iter_mut().find(|s| s.name == name) {
                    existing.layout = layout;
                    existing.theme = look.0;
                    existing.style = look.1;
                    existing.engine = look.2;
                    existing.opening = look.3;
                    existing.motion = look.4;
                } else {
                    self.settings.sessions.push(crate::settings::Session {
                        name,
                        layout,
                        theme: look.0,
                        style: look.1,
                        engine: look.2,
                        opening: look.3,
                        motion: look.4,
                    });
                }
                self.adc_dirty = true;
                // The strip's clean commit returns to the window: a
                // FRESH open — the scroll stands at the top (the
                // open-reset law, night-cybergym-4).
                self.menu = MenuState::Window;
                self.window_scroll = 0;
                self.entry = None;
            }
        }
    }

    /// The realtime rebind the edit-key settle rides (the old
    /// manager-pill lane's own mutations, one helper now): the
    /// bubble swaps its key IN PLACE — the inject follows the key's
    /// own default (the arrow law: an arrow slot breeds the arrow
    /// button), the selection and the carry follow the key, and the
    /// whole live layout queues for the player's config write (the
    /// same lane an add-bubble rides).
    fn rebind_bubble_live(&mut self, from: crate::keys::Key, to: crate::keys::Key) {
        if let Some(bubble) = self.bubbles.iter_mut().find(|b| b.key == from) {
            bubble.key = to;
            bubble.inject = crate::config::default_inject_for(to);
        }
        self.pressed.remove(&from);
        if self.selected == Some(from) {
            self.selected = Some(to);
        }
        if self.carry.as_ref().is_some_and(|c| c.key == from) {
            self.carry = None;
        }
        self.layout_edit = Some(self.bubbles.clone());
    }

    /// One typed keypress into the edit form's focused field
    /// (night-cybergym-7, the player's lane hands every domain key
    /// here while a field stands focused): the NUMBER field owns
    /// digits (each landing live — the current-key-use indicator
    /// follows on the next paint, realtime); the KEY field owns the
    /// word law — a LETTER appends (only letters build words, so
    /// "left" is never judged as the free key "l" mid-word) and an
    /// unambiguous stroke (a digit, a symbol, an arrow — no word
    /// contains them) REPLACES the buffer with its own spelling. A
    /// stroke after a refused confirm starts the buffer fresh (the
    /// next answer), but the BLIP itself rides on — only a correct
    /// confirm clears it, the owner's own law.
    fn edit_input_press(&mut self, key: crate::keys::Key) {
        let Some(mut form) = self.edit_form.take() else {
            return;
        };
        match form.focus {
            EditField::No => {
                // The number field: digits land under the cap (the
                // 50-bubble ceiling never needs a third); a fresh
                // stroke on a refused number starts the digits over.
                if let crate::keys::Key::Char(c) = key
                    && c.is_ascii_digit()
                {
                    if form
                        .refusal
                        .as_ref()
                        .is_some_and(|r| r.field == EditField::No)
                    {
                        form.no_buffer.clear();
                    }
                    if form.no_buffer.chars().count() < EDIT_NUMBER_CAP {
                        form.no_buffer.push(c);
                    }
                }
                // A non-digit stroke into the number field is the
                // silent no-op (the field owns digits; the owner's
                // other lane — the key field — owns the rest).
            }
            EditField::Key => {
                // A fresh stroke after a refused confirm starts the
                // word over — the next answer to the same question.
                if form
                    .refusal
                    .as_ref()
                    .is_some_and(|r| r.field == EditField::Key)
                {
                    form.key_buffer.clear();
                }
                match key {
                    crate::keys::Key::Char(c) if c.is_ascii_lowercase() => {
                        if form.key_buffer.chars().count() < EDIT_BUFFER_CAP {
                            form.key_buffer.push(c);
                        }
                    }
                    key => {
                        // The unambiguous stroke: the buffer IS this
                        // key's own spelling now (no word contains a
                        // digit, a symbol, or an arrow).
                        form.key_buffer = key.file_spelling();
                    }
                }
            }
        }
        self.edit_form = Some(form);
    }

    /// The edit form's clock tick (night-cybergym-7), the player's
    /// loop calls it every iteration: the confirm button owns the
    /// judging now (no settle clock — the delay retired with the
    /// old lane), so the tick's whole job is the refusal blip —
    /// flipping its phase at the cadence, each flip repainting the
    /// frame (the blip is a painted fact, not a promise).
    fn tick_edit_form(&mut self) {
        let Some(form) = self.edit_form.clone() else {
            return;
        };
        if form.refusal.is_some()
            && form.blink_last_flip.elapsed() >= std::time::Duration::from_millis(EDIT_BLINK_MS)
        {
            if let Some(live) = self.edit_form.as_mut() {
                live.blink_on = !live.blink_on;
                live.blink_last_flip = std::time::Instant::now();
            }
            if self.repaint().is_err() {
                self.closed = true;
            }
        }
    }

    fn window_view(&self) -> WindowView {
        WindowView {
            style: self.settings.style,
            size_px: self.settings.size_px,
            opacity: self.settings.opacity,
            engine: self.settings.engine,
            theme: self.settings.theme,
            opening: self.settings.opening,
            motion: self.settings.motion,
            color: self.settings.color,
            colors: self.settings.colors.clone(),
            sessions: self
                .settings
                .sessions
                .iter()
                .map(|s| s.name.clone())
                .collect(),
            active_session: self.active_session.clone(),
            // The key list rows' estate: the live bubbles' keys in
            // layout order, one row per bubble, and the FORM's own
            // state (the focused field, the typed buffers, the
            // refusal blip's phase) — the fields and the blip the
            // surface paints.
            bubble_keys: self.bubbles.iter().map(|b| b.key).collect(),
            edit_form: self.edit_form.as_ref().map(|form| EditFormView {
                focus: form.focus,
                no_buffer: form.no_buffer.clone(),
                key_buffer: form.key_buffer.clone(),
                refusal: form.refusal.as_ref().map(|r| (r.field, r.blink)),
                blink_on: form.blink_on,
            }),
            canvases: self.settings.canvases.clone(),
            canvas: self.settings.canvas,
            live: (self.width, self.height),
            panel_height: self.window_height,
        }
    }

    /// The window's live origin (night-cybergym-3): the dragged
    /// place, else the config's parked place, else the canvas's
    /// center — measured from a throwaway build (the surface is a
    /// pure function; the measure costs nothing). Cached: the first
    /// answer stands until a drag moves it or a park writes it.
    fn window_origin_live(&mut self) -> (i32, i32) {
        if let Some(pos) = self.window_pos {
            return pos;
        }
        let view = self.window_view();
        // The measure is geometric (the panel's own frame, never the
        // content's place inside it) — the scroll rides zero.
        let (panel, _, _, _) = window_surface(&view, self.width, self.height, (0, 0), 0);
        let origin = window_origin(
            self.window_from_config,
            self.width,
            self.height,
            panel.2,
            panel.3,
        );
        self.window_pos = Some(origin);
        origin
    }

    /// The window carry's follow (night-cybergym-3): every motion
    /// while the button is held moves the window by the grab
    /// offset, clamped to the output — the same grab law a console
    /// and a carried bubble ride. The release ALWAYS parks it.
    ///
    /// night-cybergym-4, the "kesetrum" fix: the ORIGIN updates on
    /// every motion (cheap state — the hit-test and the park read
    /// the truth, never a stale frame), but the REPAINT — the full
    /// software render of the whole scene — rides the pace law
    /// (one per [`WINDOW_DRAG_PACE`]) and the Frame event's flush
    /// (the compositor's own event-batch boundary). The old lane
    /// repainted per motion: a high-rate pointer outran the
    /// compositor's frame pacing, the commit queue backed up, and
    /// the window hopped after the cursor in bursts — the owner's
    /// "move-nya ngeglitch kek orang kesetrum" report. The
    /// bubbles' own carry stays per-motion (the owner measured it
    /// smooth — one bubble's paint is a fraction of the window's).
    fn window_follow(&mut self) {
        let Some(carry) = self.window_carry else {
            return;
        };
        let Some((px, py)) = self.pointer else {
            return;
        };
        let margin = 12;
        let x = (px as i32 - carry.offset_x)
            .clamp(margin, (self.width - carry.panel_w - margin).max(margin));
        let y = (py as i32 - carry.offset_y)
            .clamp(margin, (self.height - carry.panel_h - margin).max(margin));
        self.window_pos = Some((x, y));
        self.window_pending = true;
        let paced = self
            .window_last_paint
            .is_none_or(|at| at.elapsed() >= WINDOW_DRAG_PACE);
        if paced {
            self.window_drag_paint();
        }
    }

    /// The window drag's paint half: the coalesced flush — the
    /// pending flag clears, the pace clock arms, the frame renders.
    fn window_drag_paint(&mut self) {
        self.window_pending = false;
        self.window_last_paint = Some(std::time::Instant::now());
        if self.repaint().is_err() {
            self.closed = true;
        }
    }

    /// The scroll carry's follow (night-cybergym-4, the frame law):
    /// the content follows the finger — a drag DOWN walks the
    /// viewport UP (natural touch-scroll), clamped to the scroll
    /// max. The pace law rides the same clock the window drag does.
    fn scroll_follow(&mut self) {
        let Some(carry) = self.scroll_carry else {
            return;
        };
        let Some((_px, py)) = self.pointer else {
            return;
        };
        let dy = py - carry.press_y;
        let max = self.window_scroll_max();
        self.window_scroll = (carry.start_scroll - dy as i32).clamp(0, max);
        if dy.abs() >= CONSOLE_CLICK_FLOOR_PX {
            self.scroll_carry = Some(ScrollCarry {
                dragging: true,
                ..carry
            });
        }
        self.window_pending = true;
        let paced = self
            .window_last_paint
            .is_none_or(|at| at.elapsed() >= WINDOW_DRAG_PACE);
        if paced {
            self.window_drag_paint();
        }
    }

    /// The scroll carry's settle (night-cybergym-4; night-cybergym-5,
    /// the owner's only-button law): the release decides — a MOVED
    /// one scrolled and the window stays open with the content where
    /// the finger left it; an UNMOVED press is the desktop's own
    /// click, SWALLOWED (nothing outside the window's own verbs —
    /// close, the doors, save, turn-off — ever closes it; the
    /// off-cell resolve the old law carried is retired).
    fn settle_scroll(&mut self) {
        self.scroll_carry = None;
        if self.apply_input_region().is_err() {
            self.closed = true;
        }
        if self.repaint().is_err() {
            self.closed = true;
        }
    }

    /// The resize carry's follow (night-cybergym-5, the owner's
    /// height-only-resize law): the panel's bottom edge follows
    /// the finger — the height is the press's height plus the drag's
    /// dy, clamped to the band AND the output (a panel taller than
    /// the screen it lives on is not a shape the law allows). The
    /// origin never moves (the top edge is the anchor); the scroll
    /// re-clamps as the viewport grows and shrinks. The pace law
    /// rides the same clock the window drag does.
    fn resize_follow(&mut self) {
        let Some(carry) = self.resize_carry else {
            return;
        };
        let Some((_px, py)) = self.pointer else {
            return;
        };
        let dy = py - carry.press_y;
        let max_on_output = (self.height - 24).max(SHEET_PANEL_MIN_H);
        let ceiling = SHEET_PANEL_MAX_H.min(max_on_output);
        let h = (carry.start_h + dy as i32).clamp(SHEET_PANEL_MIN_H, ceiling);
        self.window_height = Some(h);
        self.window_clamp_scroll();
        self.window_pending = true;
        let paced = self
            .window_last_paint
            .is_none_or(|at| at.elapsed() >= WINDOW_DRAG_PACE);
        if paced {
            self.window_drag_paint();
        }
    }

    /// The resize carry's settle (night-cybergym-5): the height
    /// stands where the finger left it — session-only (the config
    /// writes the park, never the height; a fresh open rides the
    /// floor).
    fn settle_resize(&mut self) {
        self.resize_carry = None;
        if self.apply_input_region().is_err() {
            self.closed = true;
        }
        if self.repaint().is_err() {
            self.closed = true;
        }
    }

    /// The wheel's lane (night-cybergym-4, the frame law): one
    /// vertical axis event steps the scroll ~60 px (the standard
    /// notch is 15 — four pips a notch, two rows a turn), clamped
    /// to the max, painted at once (the wheel's own rate is slow —
    /// the coalescing law the drag rides does not apply).
    fn window_wheel(&mut self, value: f64) {
        let max = self.window_scroll_max();
        let step = (value * 4.0) as i32;
        let next = (self.window_scroll + step).clamp(0, max);
        if next != self.window_scroll {
            self.window_scroll = next;
            if self.repaint().is_err() {
                self.closed = true;
            }
        }
    }

    /// The scroll's re-clamp (night-cybergym-4): every content
    /// change re-measures the ceiling — a del-bubble must never
    /// leave the window scrolled past its own end (an empty band
    /// where the rows used to be).
    fn window_scroll_max(&mut self) -> i32 {
        let view = self.window_view();
        window_scroll_max(&view, self.width, self.height)
    }

    /// The content changed while the window stands: re-clamp the
    /// live scroll against the new ceiling.
    fn window_clamp_scroll(&mut self) {
        let max = self.window_scroll_max();
        self.window_scroll = self.window_scroll.min(max);
    }

    /// The window carry's settle: the release parks the window
    /// exactly where it stands and queues the config write (the
    /// same one-save lane a console park rides). The window STAYS
    /// OPEN — the grip is a handle, not a resolver.
    fn settle_window(&mut self) {
        self.window_carry = None;
        self.window_press = None;
        self.window_pending = false;
        self.window_last_paint = None;
        if let Some(pos) = self.window_pos {
            self.window_drop = Some(pos);
        }
        if self.apply_input_region().is_err() {
            self.closed = true;
        }
        if self.repaint().is_err() {
            self.closed = true;
        }
    }

    /// The console carry's settle (night-masterzen-3): the release
    /// ALWAYS resolves the stroke — a DRAG parks the console at its
    /// live place and queues the config write (exactly a bubble's
    /// drop); a CLICK (inside the floor) opens the oxyzenQ-77ADC window
    /// (the oQs face's single-click door, the complete floating
    /// panel at the canvas's center).
    fn settle_console(&mut self) {
        if let Some(carry) = self.console_carry.take() {
            if carry.dragging {
                self.console_drop = Some(self.console);
            } else {
                // The window opens: a stale press from a previous
                // session never rides in (the open is a fresh
                // surface — nothing is mid-press on it).
                self.window_press = None;
                // The open is a fresh surface (the same law that
                // clears the press): the scroll stands at the top —
                // whatever the last session scrolled, the next
                // open starts from the estate's head.
                self.menu = MenuState::Window;
                self.window_scroll = 0;
            }
        }
        if self.apply_input_region().is_err() {
            self.closed = true;
        }
        if self.repaint().is_err() {
            self.closed = true;
        }
    }

    fn new(
        globals: &GlobalList,
        qh: &QueueHandle<Self>,
        config: &Config,
        settings: &crate::settings::Settings,
    ) -> Result<Self, BubbleError> {
        let compositor: wl_compositor::WlCompositor =
            globals
                .bind(qh, 1..=6, ())
                .map_err(|_| BubbleError::MissingGlobal {
                    name: "wl_compositor",
                })?;
        let shm: wl_shm::WlShm = globals
            .bind(qh, 1..=1, ())
            .map_err(|_| BubbleError::MissingGlobal { name: "wl_shm" })?;
        let shell: super::protocol::zwlr_layer_shell_v1::ZwlrLayerShellV1 = globals
            .bind(qh, 1..=4, ())
            .map_err(|_| BubbleError::MissingGlobal {
                name: "zwlr_layer_shell_v1",
            })?;
        // The seat is OPTIONAL: a session without one still renders
        // (play mode needs no pointer), it just cannot edit. The
        // refusal for a seatless session would be a lie — the bubbles
        // work, the carry does not. The seat is only BOUND here: the
        // pointer object itself waits for the seat's capability
        // event (a get_pointer on a seat that never advertised one
        // is a protocol error — the headless CI seats advertise
        // none, and the first M2 push died on exactly that).
        let _seat: Option<wl_seat::WlSeat> = globals.bind(qh, 1..=9, ()).ok();

        // The cursor-shape manager (night-cybergym-15, the finger
        // cursor): OPTIONAL the same way — a compositor that does
        // not implement wp_cursor_shape_manager_v1 simply never
        // binds it, and the cursor stays the compositor's own
        // default. The device proxy waits for the seat's pointer
        // capability (get_pointer needs the LIVE wl_pointer), so
        // only the MANAGER is bound here; the capability dispatch
        // does the rest. The shape rides set_shape(serial, Pointer)
        // on every wl_pointer Enter — the compositor resolves the
        // shape against ITS OWN cursor theme, so the finger lands
        // whatever the OS theme spells (the protocol's own promise:
        // the theme is the compositor's business, the client sends
        // a NAME, never pixels — zero new syscalls, the request
        // rides the socket lane the scene already owns).
        let cursor_shape_manager: Option<
            super::protocol::cursor_shape::wp_cursor_shape_manager_v1::WpCursorShapeManagerV1,
        > = globals.bind(qh, 1..=1, ()).ok();

        let surface = compositor.create_surface(qh, ());

        // The EMPTY input region: play mode is click-through before
        // the first frame ever lands (the owner's first law). The
        // edit mode swaps in the whole output later.
        let empty_region: wl_region::WlRegion = compositor.create_region(qh, ());
        surface.set_input_region(Some(&empty_region));
        empty_region.destroy();

        let layer = shell.get_layer_surface(
            &surface,
            None,
            super::protocol::zwlr_layer_shell_v1::Layer::Top,
            "zenictra".to_string(),
            qh,
            (),
        );
        // Anchored to ALL four edges with size (0, 0): the
        // compositor fills the output and configures with its full
        // size — the scene's canvas.
        let edges = super::protocol::zwlr_layer_surface_v1::Anchor::Top
            .union(super::protocol::zwlr_layer_surface_v1::Anchor::Left)
            .union(super::protocol::zwlr_layer_surface_v1::Anchor::Right)
            .union(super::protocol::zwlr_layer_surface_v1::Anchor::Bottom);
        layer.set_anchor(edges);
        layer.set_margin(0, 0, 0, 0);
        layer.set_exclusive_zone(-1);
        layer.set_keyboard_interactivity(
            super::protocol::zwlr_layer_surface_v1::KeyboardInteractivity::None,
        );
        layer.set_size(0, 0);
        surface.commit();

        // The live style is the SETTINGS' own law (night-masterzen-2,
        // oxyzenQ-77ADC): the shape, size, opacity, and the active color ride
        // the settings store; the gradient's END is the THEME's own
        // (night-masterzen-4: the whole-look pair wins at boot — the
        // default theme's pair IS the shipped constants, the
        // night-cybergym-6 oQs DEEP pair a fresh install paints;
        // a picked theme's end rides every boot after, the color
        // lane's start refinement layered on top).
        let style = SceneStyle {
            shape: settings.style,
            gradient_start: settings.color,
            gradient_end: settings.theme.pair().1,
            opacity: settings.opacity,
            size: settings.size_px,
            edit_mode: false,
        };
        Ok(Self {
            qh: qh.clone(),
            surface,
            layer,
            compositor,
            shm,
            cursor_shape_manager,
            slots: Vec::new(),
            slot_cursor: 0,
            width: 0,
            height: 0,
            configured: false,
            closed: false,
            bubbles: config.bubbles.clone(),
            pressed: BTreeSet::new(),
            carry: None,
            drops: Vec::new(),
            selected: None,
            pointer: None,
            pointer_bound: false,
            pointer_dispatch_sink: None,
            cursor_device: None,
            pointer_enter_serial: 0,
            touch_bound: false,
            touch_id: None,
            edit_mode: false,
            edit_scope_next: EditScope::Float,
            hidden: false,
            style,
            right_presses: std::collections::VecDeque::new(),
            edit_toggle_pending: false,
            pointer_replays: Vec::new(),
            replay_buffer: Vec::new(),
            replaying: false,
            pass_through: false,
            echo_window: None,
            echo_drops: 0,
            clock: std::time::Instant::now(),
            birth: None,
            birth_frame: 0,
            birth_landed: false,
            brand: None,
            brand_frame: 0,
            motion_ms: 0,
            window_closing: None,
            menu: MenuState::Closed,
            settings: settings.clone(),
            adc_dirty: false,
            entry: None,
            edit_form: None,
            edit_notices: Vec::new(),
            active_session: None,
            deleted_bubble: None,
            loaded_layout: None,
            loaded_name: None,
            layout_edit: None,
            // The console's live position waits for the first
            // configure (the output's size is the corner's other
            // half); the config's parked place seeds it there.
            console: config.console.unwrap_or((0, 0)),
            console_from_config: config.console,
            console_set: false,
            console_carry: None,
            console_drop: None,
            // The window's live origin waits for its first open (the
            // parked place, else the center — measured then); the
            // drag-by-header lane moves it from there.
            window_pos: None,
            window_pending: false,
            window_last_paint: None,
            window_scroll: 0,
            scroll_carry: None,
            resize_carry: None,
            window_height: None,
            window_from_config: config.window,
            window_carry: None,
            window_drop: None,
            window_press: None,
            // The surface ships with the setup's own EMPTY region
            // (play mode is click-through before the first
            // configure) — the record starts there, and the first
            // configure's apply writes the law's real rects over it.
            region_applied: Vec::new(),
        })
    }

    /// The mode's input region rects, read from the CURRENT state —
    /// the pure [`input_rects`] law over this scene's own inputs.
    /// One law, three consumers: the apply writes them, the resync
    /// compares them, the tests pin them.
    fn current_input_rects(&self) -> Vec<(i32, i32, i32, i32)> {
        input_rects(&RegionInputs {
            edit_mode: self.edit_mode,
            bubbles: &self.bubbles,
            size: self.style.size,
            width: self.width,
            height: self.height,
            // EVERY carry owns the whole output while the button is
            // held: a dragged bubble, a dragged console and a
            // window dragged by its grip, scrolled or resized are
            // the same grab law (night-masterzen-3; the window's
            // three since night-cybercryo-2).
            carrying: self.carry.is_some()
                || self.console_carry.is_some()
                || self.window_carry.is_some()
                || self.scroll_carry.is_some()
                || self.resize_carry.is_some(),
            pass_through: self.pass_through,
            menu_rects: &self.menu_rects_live(),
            console: self.console,
        })
    }

    /// The open window's own rects (night-cybercryo-2, the
    /// independence law's live half): the panel's rect at its live
    /// origin, the entry strip's bounds while a strip stands, and
    /// NOTHING while the menu is closed. The pointer's hit-test and
    /// the typed-input gate read the same rects.
    fn menu_rects_live(&self) -> Vec<(i32, i32, i32, i32)> {
        match self.menu {
            MenuState::Closed => Vec::new(),
            MenuState::Window => {
                let view = self.window_view();
                let origin = self.window_pos.unwrap_or_else(|| {
                    // The measure is geometric — the panel's own frame.
                    let (frame, _, _, _) =
                        window_surface(&view, self.width, self.height, (0, 0), 0);
                    window_origin(
                        self.window_from_config,
                        self.width,
                        self.height,
                        frame.2,
                        frame.3,
                    )
                });
                let (panel, _, _, _) =
                    window_surface(&view, self.width, self.height, origin, self.window_scroll);
                vec![panel]
            }
            MenuState::HexEntry | MenuState::NameEntry => {
                let Some(entry) = self.entry.as_ref() else {
                    return Vec::new();
                };
                let surface = strip_surface(
                    self.console,
                    self.style.size,
                    self.width,
                    self.height,
                    entry.kind,
                );
                vec![surface.bounds]
            }
        }
    }

    /// True while the pointer stands INSIDE the open window's own
    /// rects (night-cybercryo-2): the cursor is home, the set-master
    /// takes its touches and its typed keys; outside, the apps
    /// below take both.
    fn pointer_over_menu(&self) -> bool {
        let Some((sx, sy)) = self.pointer else {
            return false;
        };
        let (px, py) = (sx as i32, sy as i32);
        self.menu_rects_live()
            .iter()
            .any(|rect| in_rect(px, py, *rect))
    }

    /// The staleness verdict (night-cybergym-10, the region resync
    /// law's decision half): true when the law's rects for the
    /// CURRENT state differ from the rects the surface last
    /// committed — a state lane moved without its reapply, and the
    /// region must follow. Pure over the record; the loop tick's
    /// resync rides this verdict.
    fn region_stale(&self) -> bool {
        self.current_input_rects() != self.region_applied
    }

    /// The mode's input region, applied to the surface: play mode is
    /// the EMPTY region (every click falls through — the owner's
    /// first law), the edit mode is the bubbles' own boxes while
    /// nothing is carried (the desktop stays clickable — the owner's
    /// dynamic law) and the WHOLE output while one is (the carried
    /// bubble never escapes the cursor). The rects are the pure
    /// [`input_rects`] law; this half only writes them — and RECORDS
    /// what it wrote (night-cybergym-10): the resync's baseline, so
    /// a later tick can tell a fresh region from a stale one.
    fn apply_input_region(&mut self) -> Result<(), BubbleError> {
        let rects = self.current_input_rects();
        let region = self.compositor.create_region(&self.qh, ());
        for (x, y, w, h) in &rects {
            region.add(*x, *y, *w, *h);
        }
        self.surface.set_input_region(Some(&region));
        region.destroy();
        self.surface.commit();
        self.region_applied = rects;
        Ok(())
    }

    /// Repaint after a chrome-only change (the menu's open/close).
    /// The pointer dispatch is infallible, so failures close the
    /// scene the way every other lane does.
    fn chrome_changed(&mut self) {
        self.window_press = None;
        if self.apply_input_region().is_err() {
            self.closed = true;
        }
        if self.repaint().is_err() {
            self.closed = true;
        }
    }

    /// Render the scene and present it. Legal any time after the
    /// first configure (before it, this is a no-op — the configure
    /// handler calls back). While hidden, a repaint only refreshes
    /// the buffer — presentation stays off until `set_hidden(false)`.
    ///
    /// night-cybergym-5, the release-synced draw: the frame lands in
    /// a FREE slot (a buffer whose `wl_buffer.release` has come
    /// back, or a fresh one), the slot turns busy at the attach, and
    /// the compositor's release event frees it again — the renderer
    /// never rewrites pixels the compositor may still be reading.
    /// The single-buffer lane the drag glitch rode is gone with the
    /// same stroke: a window drag repaints into the OTHER slot while
    /// the compositor presents the last committed one, so the
    /// contents never tear mid-move.
    /// Skip the black-hole birth (night-cybergym-8): the state
    /// half — the welcome dies at once, one repaint paints the
    /// standing world. Idempotent by construction (Option::take).
    fn skip_birth(&mut self) {
        if self.birth.take().is_some() {
            self.birth_landed = true;
            if self.repaint().is_err() {
                self.closed = true;
            }
        }
    }

    /// Skip the brand flash (night-cybergym-13): any input ends the
    /// opening at once — the same law the birth rides, the
    /// interaction never waits. Idempotent.
    fn skip_brand(&mut self) {
        if self.brand.take().is_some() {
            self.birth_landed = true;
            if self.repaint().is_err() {
                self.closed = true;
            }
        }
    }

    /// The press motion's liveness (night-cybergym-13): true while a
    /// gate key is held OR a window cell is under the pointer's
    /// press — the one clock every pressed bubble and cell rides.
    fn motion_live(&self) -> bool {
        !self.pressed.is_empty() || self.window_press.is_some()
    }

    /// Disarm the pass-through replay (night-cybergym-8, the
    /// anti-tornado law's pointer half, sharpened by the deferral
    /// law): a mode flip or a modal that consumes a live gesture's
    /// release would leave `replaying` armed forever — every motion
    /// the cursor then delivers over the region records a stale
    /// `aim`. The deferral law makes the discard total: an OPEN
    /// gesture never rode a single synthetic event, so closing it
    /// discards the recording (nothing to lift — the virtual button
    /// never went down for a swallowed gesture, and no synthetic
    /// click fires into the modal's whole-output region the flip
    /// just armed). Idempotent (no gesture, no write).
    fn disarm_replay(&mut self) {
        if self.replaying {
            self.replaying = false;
            self.replay_buffer.clear();
        }
    }

    fn repaint(&mut self) -> Result<(), BubbleError> {
        if !self.configured || self.closed || self.hidden {
            return Ok(());
        }
        self.ensure_slots()?;
        let slot_index = self.acquire_slot()?;
        // The window's live origin resolves BEFORE the mapping
        // borrow (the measure may cache — a &mut self step).
        let window_origin = if self.menu == MenuState::Window {
            self.window_origin_live()
        } else {
            (0, 0)
        };
        let buffer = self.slots[slot_index].buffer.clone();
        self.slots[slot_index].busy = true;
        {
            let mapping = &self.slots[slot_index].mapping;
            let len = mapping.len;
            // SAFETY: the mapping covers exactly `len` bytes (mmap'd
            // and ftruncate'd to that size); this call is on the only
            // thread that touches it, and the busy flag above keeps
            // the compositor's read and this write off the same slot.
            let pixels =
                unsafe { core::slice::from_raw_parts_mut(mapping.ptr as *mut u32, len / 4) };
            // The transparent reset first: bubbles vanish when they
            // move (a carry must not smear).
            pixels.fill(0x00_00_00_00);
            let pressed: Vec<crate::keys::Key> = self.pressed.iter().copied().collect();
            let carried = self.carry.map(|c| c.key);
            // The chrome view: the console's live place, the
            // strip's live buffer, and the window's complete view
            // (the render seam carries what the surfaces paint —
            // nothing more).
            let chrome = Chrome {
                console: self.console,
                birth: self.birth.map(|start| start.elapsed().as_millis() as u64),
                window_closing_ms: self
                    .window_closing
                    .map(|start| start.elapsed().as_millis() as u64),
                // The opening clock (night-cybergym-13): the brand
                // flash's live elapsed, the press motion and its own
                // phase — what the pure paint reads.
                brand: self.brand.map(|start| start.elapsed().as_millis() as u64),
                motion: self.settings.motion,
                motion_ms: self.motion_ms,
                window_origin,
                window_scroll: self.window_scroll,
                window_press: self.window_press.clone(),
                entry: self.entry.clone(),
                // The window's own view: Some only while it stands
                // open — the live values the labels and cells paint,
                // rebuilt every frame so a click answers on the very
                // next paint (the realtime law).
                window: (self.menu == MenuState::Window).then(|| WindowView {
                    style: self.settings.style,
                    size_px: self.settings.size_px,
                    opacity: self.settings.opacity,
                    engine: self.settings.engine,
                    theme: self.settings.theme,
                    opening: self.settings.opening,
                    motion: self.settings.motion,
                    color: self.settings.color,
                    colors: self.settings.colors.clone(),
                    sessions: self
                        .settings
                        .sessions
                        .iter()
                        .map(|s| s.name.clone())
                        .collect(),
                    active_session: self.active_session.clone(),
                    bubble_keys: self.bubbles.iter().map(|b| b.key).collect(),
                    edit_form: self.edit_form.as_ref().map(|form| EditFormView {
                        focus: form.focus,
                        no_buffer: form.no_buffer.clone(),
                        key_buffer: form.key_buffer.clone(),
                        refusal: form.refusal.as_ref().map(|r| (r.field, r.blink)),
                        blink_on: form.blink_on,
                    }),
                    canvases: self.settings.canvases.clone(),
                    canvas: self.settings.canvas,
                    live: (self.width, self.height),
                    panel_height: self.window_height,
                }),
            };
            render_scene(
                pixels,
                self.width,
                self.height,
                &self.bubbles,
                &pressed,
                carried,
                self.selected,
                &chrome,
                &self.style,
            );
        }
        self.surface.attach(Some(&buffer), 0, 0);
        self.surface.damage_buffer(0, 0, self.width, self.height);
        self.surface.commit();
        Ok(())
    }

    /// The draw-slot acquisition (night-cybergym-5): the first FREE
    /// slot after the round-robin cursor; a fully-busy set below the
    /// cap grows one slot; a fully-busy set AT the cap reuses the
    /// cursor's slot — a compositor that has quietly stopped sending
    /// releases must never stop the renderer (the degraded frame is
    /// the honest fallback, the hang is not an option).
    fn acquire_slot(&mut self) -> Result<usize, BubbleError> {
        let cursor = self.slot_cursor;
        let busy: Vec<bool> = self.slots.iter().map(|slot| slot.busy).collect();
        if let Some(index) = next_free_slot(&busy, cursor) {
            self.slot_cursor = (index + 1) % self.slots.len().max(1);
            return Ok(index);
        }
        if self.slots.len() < MAX_BUFFER_SLOTS {
            let slot = self.build_slot()?;
            self.slots.push(slot);
            let index = self.slots.len() - 1;
            self.slot_cursor = (index + 1) % self.slots.len();
            return Ok(index);
        }
        let index = cursor % self.slots.len();
        self.slot_cursor = (index + 1) % self.slots.len();
        Ok(index)
    }

    /// Keep at least two draw slots alive for the configured size
    /// (the ping-pong pair; the growth lane lives in
    /// [`Self::acquire_slot`]).
    fn ensure_slots(&mut self) -> Result<(), BubbleError> {
        if self.width <= 0 || self.height <= 0 {
            return Ok(());
        }
        while self.slots.len() < MIN_BUFFER_SLOTS {
            let slot = self.build_slot()?;
            self.slots.push(slot);
        }
        Ok(())
    }

    /// Build one draw slot: its own memfd-backed pool, buffer, and
    /// mapping for the configured size.
    fn build_slot(&mut self) -> Result<SceneBuffer, BubbleError> {
        let len = (self.width * self.height * 4) as usize;
        let fd = memfd(len)?;
        // SAFETY: a fresh anonymous mapping of exactly `len` bytes;
        // the fd is ours (memfd) and the length is the ftruncate'd
        // size.
        let ptr = unsafe {
            libc::mmap(
                core::ptr::null_mut(),
                len,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_SHARED,
                fd.as_raw_fd(),
                0,
            )
        };
        if ptr == libc::MAP_FAILED {
            return Err(BubbleError::Disconnected(
                "the scene's shared-memory buffer could not be mapped".to_string(),
            ));
        }
        let pool = self.shm.create_pool(fd.as_fd(), len as i32, &self.qh, ());
        let buffer = pool.create_buffer(
            0,
            self.width,
            self.height,
            self.width * 4,
            wl_shm::Format::Argb8888,
            &self.qh,
            (),
        );
        Ok(SceneBuffer {
            pool,
            buffer,
            mapping: ShmMapping {
                ptr: ptr as *mut u8,
                len,
            },
            busy: false,
        })
    }

    /// Drop the buffer stack (a resize's first step: the old pools
    /// were sized for the old output). The round-robin cursor
    /// resets with the stack — the fresh slots are all free.
    fn drop_buffer(&mut self) {
        for slot in &self.slots {
            slot.buffer.destroy();
        }
        self.slots.clear();
        self.slot_cursor = 0;
    }
}

/// The draw-slot floor (night-cybergym-5): the ping-pong pair — one
/// frame committed while the next renders into the other.
const MIN_BUFFER_SLOTS: usize = 2;
/// The draw-slot ceiling: a compositor that holds its releases may
/// push the set this far before the round-robin degrades to reuse
/// (never a hang).
const MAX_BUFFER_SLOTS: usize = 4;

/// One draw slot (night-cybergym-5, the drag-glitch fix): its own
/// pool, buffer, and mapping. A slot is BUSY from its attach until
/// the compositor's `wl_buffer.release` frees it; the renderer only
/// ever writes a FREE slot, so the compositor's read and the next
/// frame's write never share pixels. The field order is the drop
/// order's law: the pool (and its buffer proxy) go before the
/// mapping unmaps.
struct SceneBuffer {
    pool: wl_shm_pool::WlShmPool,
    buffer: wl_buffer::WlBuffer,
    mapping: ShmMapping,
    /// True while the compositor may still be reading the buffer
    /// (attached, release not yet delivered).
    busy: bool,
}

/// The free-slot search, PURE (the tests pin the policy): over the
/// slots' busy flags, the first non-busy slot at or after the
/// round-robin cursor, wrapping — `None` when every slot is busy.
/// `cursor` lands modulo the set's length; an empty set answers
/// None.
fn next_free_slot(busy: &[bool], cursor: usize) -> Option<usize> {
    let len = busy.len();
    if len == 0 {
        return None;
    }
    (0..len)
        .map(|offset| (cursor + offset) % len)
        .find(|&index| !busy[index])
}

/// One memfd ftruncate'd to `len` bytes — the wl_shm pool's backing.
fn memfd(len: usize) -> Result<OwnedFd, BubbleError> {
    // SAFETY: a plain memfd_create call with a NUL-terminated name;
    // the returned fd is checked immediately.
    let fd = unsafe { libc::memfd_create(c"zenictra-scene".as_ptr(), libc::MFD_CLOEXEC) };
    if fd < 0 {
        return Err(BubbleError::Disconnected(
            "the scene's shared-memory buffer could not be created".to_string(),
        ));
    }
    // SAFETY: the fd is valid (checked above) and owned from here.
    let fd = unsafe { OwnedFd::from_raw_fd(fd) };
    // SAFETY: a plain ftruncate over our own fd.
    if unsafe { libc::ftruncate(fd.as_raw_fd(), len as libc::off_t) } < 0 {
        return Err(BubbleError::Disconnected(
            "the scene's shared-memory buffer could not be sized".to_string(),
        ));
    }
    Ok(fd)
}

// ── The Wayland dispatch surface ─────────────────────────────────────────

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for SceneState {
    fn event(
        _state: &mut Self,
        _proxy: &wl_registry::WlRegistry,
        _event: wl_registry::Event,
        _data: &GlobalListContents,
        _conn: &Connection,
        _qhandle: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_compositor::WlCompositor, ()> for SceneState {
    fn event(
        _state: &mut Self,
        _proxy: &wl_compositor::WlCompositor,
        _event: wl_compositor::Event,
        _data: &(),
        _conn: &Connection,
        _qhandle: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_shm::WlShm, ()> for SceneState {
    fn event(
        _state: &mut Self,
        _proxy: &wl_shm::WlShm,
        _event: wl_shm::Event,
        _data: &(),
        _conn: &Connection,
        _qhandle: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_shm_pool::WlShmPool, ()> for SceneState {
    fn event(
        _state: &mut Self,
        _proxy: &wl_shm_pool::WlShmPool,
        _event: wl_shm_pool::Event,
        _data: &(),
        _conn: &Connection,
        _qhandle: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_buffer::WlBuffer, ()> for SceneState {
    fn event(
        state: &mut Self,
        proxy: &wl_buffer::WlBuffer,
        event: wl_buffer::Event,
        _data: &(),
        _conn: &Connection,
        _qhandle: &QueueHandle<Self>,
    ) {
        // The release lane (night-cybergym-5, the drag-glitch fix):
        // the compositor has finished reading the buffer, so its slot
        // is free to draw into again. The buffer proxies identify
        // their slot by object id — the one lane the single-buffer
        // renderer never listened to, and the reason its repaints
        // could tear mid-read while the window dragged.
        if let wl_buffer::Event::Release = event
            && let Some(slot) = state
                .slots
                .iter_mut()
                .find(|slot| slot.buffer.id() == proxy.id())
        {
            slot.busy = false;
        }
    }
}

impl Dispatch<wl_surface::WlSurface, ()> for SceneState {
    fn event(
        _state: &mut Self,
        _proxy: &wl_surface::WlSurface,
        _event: wl_surface::Event,
        _data: &(),
        _conn: &Connection,
        _qhandle: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_region::WlRegion, ()> for SceneState {
    fn event(
        _state: &mut Self,
        _proxy: &wl_region::WlRegion,
        _event: wl_region::Event,
        _data: &(),
        _conn: &Connection,
        _qhandle: &QueueHandle<Self>,
    ) {
    }
}

// The cursor-shape lane's no-op dispatches (night-cybergym-15): the
// manager and the device carry NO events — the whole lane is
// client-to-compositor requests (one get_pointer, one set_shape per
// enter). The impls exist so the proxies can ride the scene's queue
// like every other object.
impl Dispatch<super::protocol::cursor_shape::wp_cursor_shape_manager_v1::WpCursorShapeManagerV1, ()>
    for SceneState
{
    fn event(
        _state: &mut Self,
        _proxy: &super::protocol::cursor_shape::wp_cursor_shape_manager_v1::WpCursorShapeManagerV1,
        _event: super::protocol::cursor_shape::wp_cursor_shape_manager_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qhandle: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<super::protocol::cursor_shape::wp_cursor_shape_device_v1::WpCursorShapeDeviceV1, ()>
    for SceneState
{
    fn event(
        _state: &mut Self,
        _proxy: &super::protocol::cursor_shape::wp_cursor_shape_device_v1::WpCursorShapeDeviceV1,
        _event: super::protocol::cursor_shape::wp_cursor_shape_device_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qhandle: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_seat::WlSeat, ()> for SceneState {
    fn event(
        state: &mut Self,
        proxy: &wl_seat::WlSeat,
        event: wl_seat::Event,
        _data: &(),
        _conn: &Connection,
        qhandle: &QueueHandle<Self>,
    ) {
        // The pointer is bound ONLY when the seat advertises the
        // capability — the Wayland contract: get_pointer on a seat
        // that never had one is a protocol error that kills the whole
        // connection (the headless CI seats advertise none, and the
        // first M2 push lost every player spawn to exactly that).
        // The edit lane simply stays closed on a pointerless seat;
        // play mode is unaffected — it receives no pointer events by
        // construction. Bound exactly once, whatever the seat
        // re-announces.
        if let wl_seat::Event::Capabilities { capabilities } = event
            && let wayland_client::WEnum::Value(caps) = capabilities
        {
            if caps.contains(wl_seat::Capability::Pointer) && !state.pointer_bound {
                state.pointer_bound = true;
                let pointer = proxy.get_pointer(qhandle, ());
                // The cursor lane's own device (night-cybergym-15):
                // the manager's get_pointer needs the LIVE wl_pointer,
                // so the device is born HERE, beside the pointer's
                // own bind — one proxy, one lane, and only where the
                // compositor advertised the manager at all (an honest
                // non-holder keeps the default cursor, the lane
                // degrades to nothing).
                state.cursor_device = state
                    .cursor_shape_manager
                    .as_ref()
                    .map(|m| m.get_pointer(&pointer, qhandle, ()));
                // The proxy's own dispatch is a no-op (the device
                // carries no events) — the () data rides the same
                // shape every scene proxy carries.
                state.pointer_dispatch_sink = Some(pointer);
            }
            // The touchscreen's own lane (night-cybergym-12): a seat
            // that advertises touch binds the touch object under the
            // same once-only law — the overlay answers fingers
            // natively, whatever the pointer lane does.
            if caps.contains(wl_seat::Capability::Touch) && !state.touch_bound {
                state.touch_bound = true;
                proxy.get_touch(qhandle, ());
            }
        }
    }
}

impl SceneState {
    /// The pointer's button lane (night-cybergym-12, the touch lane's
    /// shared half): the ONE press/release law the mouse and the
    /// touchscreen's touch both drive — the modal's arms, the play
    /// mode's replay, the edit mode's carries. The pointer's Button
    /// event and the touch Down/Up pair hand the same verdict here.
    fn pointer_button(
        &mut self,
        button: u32,
        button_state: wayland_client::WEnum<wl_pointer::ButtonState>,
        stamp_ms: u32,
        origin: ButtonOrigin,
    ) {
        // night-cybergym-18, the echo identity — the second net. The
        // window flag above (night-cybergym-17) is only true while
        // the player stands inside its drain, and the player reads
        // its socket AFTER the drain closed the window: an echo that
        // reached the socket late was dispatched with the flag down
        // and read as a real press — the loop the owner's desktop
        // froze on, live through every earlier echo law. The stamp
        // closes the gap: the event carries the kernel's own
        // CLOCK_MONOTONIC reading of OUR write (the input core stamps
        // an event as it passes it down), so a press whose stamp lies
        // inside the window the player recorded around its injection
        // is our own word whatever lane it arrives on. Only the LEFT
        // press is judged: the RIGHT button is a real hand's wire,
        // and a release is never an echo (nothing is armed for it to
        // close).
        let is_down = matches!(
            button_state,
            wayland_client::WEnum::Value(wl_pointer::ButtonState::Pressed)
        );
        let is_left = button == BTN_LEFT as u32;
        if is_left && is_down && pass_through::echo_identity(self.echo_window, stamp_ms) {
            self.echo_drops += 1;
            return;
        }
        // night-cybergym-17, the echo law (the owner's frozen-desktop
        // report): while the pass-through window lives, the overlay's
        // input region is EMPTY — a real press cannot originate on
        // this surface, so a LEFT Button(down) that arrives in the
        // window is OUR OWN synthetic press echoing home (the
        // injector's virtual pointer feeds the compositor, and the
        // compositor delivers the held button to its grab holder —
        // this surface's own replay armed the grab; the replay lane
        // injects the LEFT button only). Re-arming a replay on the
        // echo breeds the infinite loop the owner hit: each synthetic
        // press echoes back, re-arms another, and the last down never
        // meets its release — the compositor holds the implicit grab
        // forever, the cursor freezes mid-gesture, and the whole
        // desktop stops answering clicks. The echo is dropped here —
        // it is our own word coming back, never a player's press. The
        // RIGHT button rides its own wire even mid-window (the edit
        // gesture's three clicks are a real hand); the player's real
        // gesture resolves through the armed replay's own Release
        // (the implicit grab delivers it to this surface regardless
        // of the region).
        if echo_verdict(self.pass_through, is_left, is_down) {
            self.echo_drops += 1;
            return;
        }
        // night-cybergym-8: any press — the welcome's own
        // skip. The birth is paint-only; the owner who
        // touches anything mid-sequence sees the standing
        // world on the very next frame.
        if matches!(
            button_state,
            wayland_client::WEnum::Value(wl_pointer::ButtonState::Pressed)
        ) {
            self.skip_birth();
            self.skip_brand();
        }
        // The edit gesture rides the RIGHT button
        // (night-masterzen-1, the owner's ask: three
        // right-clicks near a bubble, in either mode — the
        // play mode's rings carry it, the edit mode's boxes
        // include them). The pure cadence law decides.
        if button == BTN_RIGHT as u32 {
            if matches!(
                button_state,
                wayland_client::WEnum::Value(wl_pointer::ButtonState::Pressed)
            ) && right_cadence(
                &mut self.right_presses,
                self.clock.elapsed().as_millis() as u64,
            ) {
                self.edit_toggle_pending = true;
                // The gesture is the FULL door (the
                // separation law, night-cybergym-4): the
                // desktop cadence keeps BOTH powers — the
                // classic dual mode the proof battery pins.
                // The one-power doors live in the window,
                // beside the manager.
                self.edit_scope_next = EditScope::Full;
            }
            return;
        }
        if button != BTN_LEFT as u32 {
            return;
        }
        // The set-master chrome (night-masterzen-2): the
        // corner console and its settings window. An OPEN window
        // is MODAL in its input — every press is consumed here
        // (the whole output is its input region, so the press
        // never reaches the bubble lanes) — and since the
        // only-button law (night-cybergym-5) it resolves only
        // on its own verbs: a cell runs its action, a stray
        // press outside the panel is swallowed, never a close.
        if self.menu.is_open() {
            // night-cybergym-8, the anti-tornado law: a
            // live pass-through gesture CANNOT outlive the
            // modal — the modal consumes every button event
            // (the release the play arm would answer is
            // swallowed here), so the gesture closes NOW:
            // the synthetic Release lifts the virtual
            // button and ends the pass-through window on
            // the player's next drain, and no stale `aim`
            // can queue behind a gesture that already died.
            self.disarm_replay();
            // The window lane's RELEASE half (night-cybergym-3's
            // completion, found by the proof battery's grip-drag
            // row on both arches): a drag's release parks the
            // window, a cell press's release restores the sink.
            // The release rides its OWN arm, BEFORE the
            // press-only guard below — the first draft of the
            // grip lane wrote this handling INSIDE the
            // press-only block, where it was unreachable dead
            // code, and the drag never settled: the window
            // stayed glued to the cursor past the release (the
            // tornado shape) and the park never landed at all.
            // Only the WINDOW lane admits releases; the strips
            // and the menu-resolution lanes stay press-only
            // (the round-1 catch below keeps its law).
            if matches!(
                button_state,
                wayland_client::WEnum::Value(wl_pointer::ButtonState::Released)
            ) && self.menu == MenuState::Window
                && (self.window_carry.is_some()
                    || self.window_press.is_some()
                    || self.scroll_carry.is_some()
                    || self.resize_carry.is_some())
            {
                // The release settles the drag or restores the
                // pressed cell (the window stays open — the
                // grip is a handle, the cell already acted on
                // the press). The scroll carry's release rides
                // the same arm: a moved one scrolled and the
                // window stays where the content landed; an
                // unmoved one is a swallowed click (the
                // only-button law). The resize carry's release
                // settles the height where the finger left it.
                if self.window_carry.is_some() {
                    self.settle_window();
                } else if self.resize_carry.is_some() {
                    self.settle_resize();
                } else if self.scroll_carry.is_some() {
                    self.settle_scroll();
                } else {
                    self.window_press = None;
                    self.chrome_changed();
                }
                return;
            }
            let outside = !self.pointer_over_menu();
            // Only PRESSES resolve the menu: the release of
            // the very click that opened it must not close
            // it again (round 1's catch — the pills never
            // painted because the release shut the menu the
            // press had just opened).
            if matches!(
                button_state,
                wayland_client::WEnum::Value(wl_pointer::ButtonState::Pressed)
            ) && let Some((sx, sy)) = self.pointer
            {
                let (px, py) = (sx as i32, sy as i32);
                // night-cybercryo-2, the independence law: a press
                // OUTSIDE the window's own rects is no press of the
                // window's — it falls through to the lanes below
                // (the bubbles, the replay), and the window stays
                // open where it is. Only the cursor inside moves,
                // touches and scrolls the set-master.
                // The strip surface: the entry strips carry
                // their own geometry (the field, the cells,
                // the action pills) — one build, hit-tested
                // here and painted by render_scene. The
                // hit is computed under a shared borrow and
                // resolved after it (the commit needs the
                // whole scene).
                if self.menu.is_strip() && !outside {
                    enum StripHit {
                        Field,
                        Cell(char),
                        Ok,
                        Backspace,
                        Exit,
                        Off,
                    }
                    let strip_kind = self.entry.as_ref().map(|e| e.kind);
                    let hit = match strip_kind {
                        Some(kind) => {
                            let surface = strip_surface(
                                self.console,
                                self.style.size,
                                self.width,
                                self.height,
                                kind,
                            );
                            if in_rect(px, py, surface.field) {
                                StripHit::Field
                            } else if let Some((_, ch)) =
                                surface.cells.iter().find(|(r, _)| in_rect(px, py, *r))
                            {
                                StripHit::Cell(*ch)
                            } else if in_rect(px, py, surface.actions[0]) {
                                StripHit::Ok
                            } else if in_rect(px, py, surface.actions[1]) {
                                StripHit::Backspace
                            } else if in_rect(px, py, surface.actions[2]) {
                                StripHit::Exit
                            } else {
                                StripHit::Off
                            }
                        }
                        None => StripHit::Off,
                    };
                    match hit {
                        StripHit::Field => {
                            // The field's own click clears a
                            // stale verdict (the next stroke
                            // answers the refusal).
                            if let Some(entry) = self.entry.as_mut() {
                                entry.verdict = None;
                            }
                        }
                        StripHit::Cell(ch) => {
                            if let Some(entry) = self.entry.as_mut() {
                                // A cell press: the verdict clears,
                                // the char lands under the cap —
                                // the strip never crashes on input
                                // (the owner's law).
                                entry.press(ch);
                            }
                        }
                        StripHit::Backspace => {
                            if let Some(entry) = self.entry.as_mut() {
                                entry.backspace();
                            }
                        }
                        StripHit::Exit | StripHit::Off => {
                            // The strip opened FROM the window:
                            // abandoning it returns there (the
                            // window is the set-master's home).
                            // The strip's exit returns to the
                            // window: a fresh open, the scroll
                            // back at the top.
                            self.menu = MenuState::Window;
                            self.window_scroll = 0;
                            self.entry = None;
                        }
                        StripHit::Ok => {
                            // The commit — the lane's own law
                            // (the color's format contract, the
                            // name's band): a refusal stays open
                            // with the verdict word, a clean
                            // commit closes the strip.
                            self.commit_entry();
                        }
                    }
                    self.chrome_changed();
                    return;
                }
                // The oxyzenQ-77ADC window (night-masterzen-3): the
                // shared surface build (one geometry law, the
                // paint and the hit-test read the same truth),
                // the cells route by ACTION (the dispatcher
                // never reads an index — the panel's geometry
                // may wrap). night-cybergym-3 adds the header
                // GRIP: a press there drags the window (the
                // release arm above parks it), and a press on
                // a cell records the premium press sink beside
                // its realtime action (the release arm above
                // restores it). night-cybergym-4 adds the
                // frame law: the hit honors the VIEWPORT (a
                // row scrolled out of the band never fires;
                // the pinned footer always does), and a press
                // on the panel's own body rides the SCROLL
                // CARRY — an unmoved release is swallowed (the
                // only-button law), a moved one scrolled.
                let view = self.window_view();
                let origin = self.window_origin_live();
                let (panel, grip, cells, _) =
                    window_surface(&view, self.width, self.height, origin, self.window_scroll);
                if in_rect(px, py, grip) {
                    // The header grip: the drag starts (the
                    // grab offset and the panel's own size —
                    // the clamp's other half).
                    self.window_carry = Some(WindowCarry {
                        offset_x: px - panel.0,
                        offset_y: py - panel.1,
                        panel_w: panel.2,
                        panel_h: panel.3,
                    });
                    self.chrome_changed();
                    return;
                }
                let (viewport_top, viewport_bottom) = window_viewport(panel);
                let footer_from = cells.len().saturating_sub(SHEET_FOOTER_CELLS);
                // The viewport law: a CONTENT cell fires only
                // inside the band (a row scrolled out never
                // fires, whatever its rect still spans); the
                // pinned FOOTER cells fire wherever they stand.
                let hit = cells.iter().enumerate().position(|(i, c)| {
                    in_rect(px, py, c.rect)
                        && (i >= footer_from || (py >= viewport_top && py < viewport_bottom))
                });
                match hit {
                    Some(i) => {
                        // The premium touch, pressed half
                        // (night-cybergym-3's completion): the
                        // cell's ACTION becomes the press
                        // identity — set BEFORE the action runs,
                        // so the action's own repaint already
                        // paints the sunk cell, and it PERSISTS
                        // until the release arm restores it.
                        // The first draft of this lane set the
                        // press and then cleared it in the
                        // same handler (chrome_changed's
                        // window_press reset) — two commits
                        // back-to-back, the compositor only
                        // ever showed the second, and the
                        // "premium" sink never appeared. The
                        // press now lives exactly as long as
                        // the button: press -> action (sink
                        // painted) -> release -> restore.
                        self.window_press = Some(cells[i].action.clone());
                        self.window_cell_action(cells[i].action.clone());
                        // window_cell_action's own tail clears
                        // the press when the action resolved
                        // the window (setup-float, the strips,
                        // save, close, turn-off) — nothing
                        // leaks into the next open.
                    }
                    None => {
                        // night-cybergym-5, the height-only
                        // resize: a press on the panel's
                        // bottom-edge strip (the last pad's
                        // own band, below the pinned footer)
                        // starts the RESIZE CARRY — the
                        // bottom edge follows the finger, the
                        // width never moves (the fixed-frame
                        // law). Checked BEFORE the body's
                        // scroll lane: the strip is inside
                        // the panel, and a resize is never a
                        // scroll.
                        let strip_top = panel.1 + panel.3 - SHEET_PAD;
                        if in_rect(px, py, panel) && py >= strip_top {
                            self.resize_carry = Some(ResizeCarry {
                                press_y: sy,
                                start_h: panel.3,
                            });
                            self.chrome_changed();
                            return;
                        }
                        // night-cybergym-4, the frame law: a
                        // press on the panel's own BODY (not a
                        // cell, not the grip) starts the SCROLL
                        // CARRY — the touch-scroll lane. The
                        // release decides: a MOVED one
                        // scrolled; an UNMOVED press is the
                        // desktop's own click, SWALLOWED.
                        // night-cybergym-5, the owner's only-button
                        // law ("when I click outside the box or inside
                        // it, if it is not a click on a button it must
                        // not close by itself"):
                        // a press OUTSIDE the panel is
                        // swallowed the same way — the window
                        // resolves ONLY on its own verbs (the
                        // close row, the doors, save-setup,
                        // turn-off), never on a stray click.
                        if in_rect(px, py, panel) {
                            self.scroll_carry = Some(ScrollCarry {
                                press_y: sy,
                                start_scroll: self.window_scroll,
                                dragging: false,
                            });
                            self.chrome_changed();
                        }
                        // A press on the panel's own body, not on a button: consumed
                        // and otherwise ignored — the window resolves ONLY on
                        // its own verbs (the owner's only-button law).
                    }
                }
            }
            // A press inside the window's rects is resolved here;
            // an outside press falls through to the lanes below
            // (night-cybercryo-2, the independence law).
            if !outside {
                return;
            }
        }
        // Play mode: the pass-through lane. A left gesture
        // that landed on a ring is replayed on the virtual
        // pointer (the player drains the queue and empties
        // the input region for the synthetic press), so the
        // app below receives the click or drag it aimed at
        // — a ring is an affordance, never a dead pixel. The
        // console bubble opens the settings window instead (it
        // is chrome, not a bubble — the click is the window's).
        if !self.edit_mode {
            match button_state {
                wayland_client::WEnum::Value(wl_pointer::ButtonState::Pressed) => {
                    if let Some((sx, sy)) = self.pointer {
                        let (px, py) = (sx as i32, sy as i32);
                        if in_rect(
                            px,
                            py,
                            (
                                self.console.0,
                                self.console.1,
                                self.style.size,
                                self.style.size,
                            ),
                        ) {
                            // A play-mode press on the console is
                            // a click on the oQs face's door: the
                            // oxyzenQ-77ADC window opens — and since
                            // night-cybercryo-2 (the independence law:
                            // the console's box is the window's
                            // neighbor, no longer inside its
                            // claim) the same press CLOSES an open
                            // window, through the close row's own
                            // fade. The door toggles; nothing
                            // else ever closes the window.
                            // (Dragging the console is the edit
                            // mode's lane.)
                            if self.menu.is_open() {
                                if self.window_closing.is_none() {
                                    self.entry = None;
                                    self.edit_form = None;
                                    self.window_closing = Some(std::time::Instant::now());
                                    self.chrome_changed();
                                }
                                return;
                            }
                            // A fresh open: the scroll stands
                            // at the top (the open-reset law).
                            self.menu = MenuState::Window;
                            self.window_scroll = 0;
                            self.chrome_changed();
                            return;
                        }
                        // night-cybergym-8: never twice
                        // armed — a stale gesture left
                        // open by an earlier swallow
                        // discards itself here, so the
                        // buffer can never stack two
                        // gestures.
                        self.disarm_replay();
                        // The deferral law (night-cybergym-17's
                        // second report, the kwin wedge): the
                        // press OPENS a gesture — it records
                        // (press and every motion of the held
                        // button) and rides NOTHING yet. The
                        // synthetic press never climbs onto the
                        // seat while the real button is still
                        // held (two downs on one pointer at
                        // once wedged kwin's button accounting:
                        // the cursor froze mid-gesture, every
                        // desktop click died; sway — the proof
                        // seat — tolerated the shape, so the
                        // batteries read green while the
                        // owner's desktop read dead). The real
                        // release closes the gesture and hands
                        // the whole shape to the queue.
                        self.replaying = true;
                        // night-cybergym-18: the mouse's own gesture
                        // presses in place — the pointer stood here
                        // when the button went down, and the replay's
                        // press needs no aim to land where the gesture
                        // did (the aim was the owner's micro-magnetic
                        // cursor: a tug back to the pixel, then the
                        // one-pixel grab jitter). A finger's gesture
                        // was never the pointer's: it rides the aim.
                        // A DRAG keeps the aim too (the shape the
                        // reverse-drag report validated) — the
                        // schedule decides that from the gesture's
                        // motions, not the press's origin.
                        self.replay_buffer.push(if origin == ButtonOrigin::Pointer {
                            PointerReplay::PressHere(px, py)
                        } else {
                            PointerReplay::Press(px, py)
                        });
                    }
                }
                wayland_client::WEnum::Value(wl_pointer::ButtonState::Released)
                    if self.replaying =>
                {
                    // The deferral law's closing half: the real
                    // button came up — the gesture is CLOSED and
                    // its whole recorded shape (press, the held
                    // button's motions, this closing release)
                    // hands to the player's queue in ONE atomic
                    // write. The player drains it on its next
                    // loop pass: the pass-through window lives
                    // only for that drain, and the compositor sees
                    // two sequential clicks — never the overlap
                    // that wedged its seat.
                    self.replaying = false;
                    // The closing release is the hand's own last
                    // event — the buffer holds the press and the
                    // held button's motions, the release CLOSES the
                    // gesture and rides the hand as its final event
                    // (the first deferral cut handed the recorded
                    // shape alone: the drain replayed a press with
                    // NO release after it, the pass-through window
                    // never closed, the region stood empty forever —
                    // the owner's frozen desktop and the proof
                    // battery's 0 px window row, both the same
                    // orphaned press).
                    self.replay_buffer.push(PointerReplay::Release);
                    let handed = deferred_handoff(&self.replay_buffer, true);
                    self.replay_buffer.clear();
                    self.pointer_replays.extend(handed);
                }
                _ => {}
            }
            return;
        }
        // Edit mode: the console bubble is DRAGGABLE chrome
        // (night-masterzen-3, the owner's ask) under the
        // same grab law a bubble carries. A press on it
        // starts a CONSOLE CARRY — the click-or-drag verdict
        // rides the release: an unmoved press (inside the
        // click floor) is a CLICK and opens the settings window,
        // a press that left the floor is a DRAG and parks it
        // wherever the pointer led. A press while a BUBBLE
        // carry is mid-air parks the bubble first — the drag
        // completes, the console reads the next press.
        if self.carry.is_none()
            && matches!(
                button_state,
                wayland_client::WEnum::Value(wl_pointer::ButtonState::Pressed)
            )
            && let Some((sx, sy)) = self.pointer
            && in_rect(
                sx as i32,
                sy as i32,
                (
                    self.console.0,
                    self.console.1,
                    self.style.size,
                    self.style.size,
                ),
            )
        {
            let (offset_x, offset_y) =
                grab_offset(sx as i32, sy as i32, self.console.0, self.console.1);
            self.console_carry = Some(ConsoleCarry {
                offset_x,
                offset_y,
                press_x: sx,
                press_y: sy,
                dragging: false,
            });
            // The grabbed console owns the whole output while
            // it is held mid-air — the same never-escape law
            // a carried bubble carries.
            if self.apply_input_region().is_err() {
                self.closed = true;
            }
            return;
        }
        match button_state {
            wayland_client::WEnum::Value(wl_pointer::ButtonState::Pressed) => {
                // A press while the console is mid-air
                // completes ITS stroke first (the Drop law's
                // mirror): the bubble lane reads the next
                // press, never a stacked carry.
                if self.console_carry.is_some() {
                    self.settle_console();
                    return;
                }
                let Some((sx, sy)) = self.pointer else {
                    return;
                };
                let (px, py) = (sx as i32, sy as i32);
                let size = self.style.size;
                let hit = hit_test(&self.bubbles, size, px, py);
                // night-cybergym-4, the separation law: the doors
                // never leak into each other — and the leak gate
                // lived HERE once, in the KEYS scope's
                // attach-to-selection degrade. The scope retired
                // with the edit form and no door ever assigned it;
                // the branch is cut night-depth-cleanup and the
                // pure verdict decides (its own tests ride their
                // own law). The rebind half of the law lives in the
                // player's scope gate, where it still works.
                let verdict = press_verdict(self.carry.is_some(), self.selected, hit);
                match verdict {
                    // A press while carrying parks the bubble
                    // where the pointer is and hands the
                    // settled place to the drops queue.
                    Press::Drop => self.drop_carry(),
                    // The pressed bubble is the selection: it
                    // attaches where it stands, held at the
                    // point it was pressed. The whole-output
                    // region follows at once: when the release
                    // keeps the carry, the surface must still
                    // receive whatever the compositor delivers
                    // outside the bubbles' boxes.
                    Press::Attach => {
                        if let Some(key) = hit
                            && let Some(bubble) = self.bubbles.iter().find(|b| b.key == key)
                        {
                            let (offset_x, offset_y) = grab_offset(px, py, bubble.x, bubble.y);
                            self.carry = Some(Carry {
                                key,
                                offset_x,
                                offset_y,
                            });
                            if self.apply_input_region().is_err() {
                                self.closed = true;
                            }
                            if self.repaint().is_err() {
                                self.closed = true;
                            }
                        }
                    }
                    // The selection follows the press: the
                    // bubble under the pointer, or nothing
                    // (the empty scene was pressed). The
                    // selection ring repaints only on a change.
                    Press::Select(selection) => {
                        if self.selected != selection {
                            self.selected = selection;
                            if self.repaint().is_err() {
                                self.closed = true;
                            }
                        }
                    }
                }
            }
            // The release ALWAYS settles the carry where it
            // stands (night-masterzen-2's law: the carry
            // exists only while the button is held — the
            // retired keep-attached flow was the owner's
            // tornado, see [`Carry`]). A drag parks at the
            // pointer; a click-on-selected parks where it
            // already is — the same one-line law covers both.
            // The console's carry settles the same way
            // (night-masterzen-3): a drag parks it, a click
            // opens the settings window.
            wayland_client::WEnum::Value(wl_pointer::ButtonState::Released)
                if self.carry.is_some() =>
            {
                self.drop_carry();
            }
            wayland_client::WEnum::Value(wl_pointer::ButtonState::Released)
                if self.console_carry.is_some() =>
            {
                self.settle_console();
            }
            // night-cybergym-8: the bare release the edit
            // arm swallows is exactly the release a live
            // pass-through gesture waits for (the mid-hold
            // flip's shape) — the disarm closes it.
            _ => self.disarm_replay(),
        }
    }

    /// The pointer's motion lane (night-cybergym-12, the touch lane's
    /// shared half): the live pointer, the input stamp, the ambient
    /// lanes' frame marks and trail samples, the replay walk, and the
    /// carries' follow — the pointer's Motion event and the touch
    /// Motion event drive the same follow law.
    fn pointer_motion(&mut self, surface_x: f64, surface_y: f64) {
        self.pointer = Some((surface_x, surface_y));
        // The play-mode pass-through replay walk: a gesture
        // that started on a ring records its motions too (the
        // implicit grab delivers every motion of the held button
        // here) — under the deferral law the recording waits in
        // the gesture's own buffer for the closing release.
        if !self.edit_mode && self.replaying {
            self.replay_buffer
                .push(PointerReplay::Motion(surface_x as i32, surface_y as i32));
        }
        // The carry lane: while a bubble is carried (the
        // button held, under the implicit grab), every motion
        // moves it by the grab offset; the dragged console
        // follows the same law (night-masterzen-3), the
        // dragged window its own (night-cybergym-3), and the
        // scrolled content its (night-cybergym-4, the frame
        // law) — the touch-scroll lane, the content under
        // the finger.
        if self.carry.is_some() {
            self.carry_follow();
        } else if self.console_carry.is_some() {
            self.console_follow();
        } else if self.window_carry.is_some() {
            self.window_follow();
        } else if self.resize_carry.is_some() {
            self.resize_follow();
        } else if self.scroll_carry.is_some() {
            self.scroll_follow();
        }
    }

    /// The compositor's own batch boundary (night-cybergym-12, the
    /// touch lane's shared half): the pointer's Frame event and the
    /// touch Frame event close the same batch — the window drag's
    /// coalesced flush.
    fn pointer_frame(&mut self) {
        if self.window_pending
            && (self.window_carry.is_some()
                || self.scroll_carry.is_some()
                || self.resize_carry.is_some())
        {
            self.window_drag_paint();
        }
    }
}

impl Dispatch<wl_pointer::WlPointer, ()> for SceneState {
    fn event(
        state: &mut Self,
        _proxy: &wl_pointer::WlPointer,
        event: wl_pointer::Event,
        _data: &(),
        _conn: &Connection,
        _qhandle: &QueueHandle<Self>,
    ) {
        match event {
            wl_pointer::Event::Enter {
                surface_x,
                surface_y,
                serial,
                ..
            } => {
                state.pointer = Some((surface_x, surface_y));
                // The finger cursor (night-cybergym-15, the owner's
                // ask): the pointer ENTERED zenictra's surface — the
                // compositor delivers Enter only where the input
                // region covers (the bubbles' rings, the console, the
                // modal window), so entering IS hovering a zenictra
                // control. set_shape(Pointer) wears the theme's own
                // pointing hand; the serial is the enter's own (the
                // protocol ignores a stale serial — the recorded
                // serial is written BEFORE the request rides).
                state.pointer_enter_serial = serial;
                if let Some(device) = &state.cursor_device {
                    device.set_shape(
                        serial,
                        super::protocol::cursor_shape::wp_cursor_shape_device_v1::Shape::Pointer,
                    );
                }
            }
            wl_pointer::Event::Motion {
                surface_x,
                surface_y,
                ..
            } => {
                state.pointer_motion(surface_x, surface_y);
            }
            // The compositor's own batch boundary (night-cybergym-4,
            // the "kesetrum" fix): the pointer's event group closes
            // here — the window drag's coalesced motion (many Motion
            // events, one repaint at the batch's end) flushes its
            // final position on the Frame, so the window lands where
            // the cursor IS, not where it was three motions ago. The
            // scroll carry and the height resize ride the same flush
            // (the content lands where the finger left it; the bottom
            // edge where the finger left it).
            wl_pointer::Event::Frame => {
                state.pointer_frame();
            }
            // The wheel's lane (night-cybergym-4, the frame law): the
            // vertical axis steps the scroll while the window stands
            // open. The legacy `axis` event rides the notch law the
            // window_wheel doc declares (a standard notch is 15); the
            // vendored core protocol of this pin has no v5 `axis120`
            // event, and every compositor still sends the legacy
            // `axis` event beside its high-resolution twin (the
            // compat contract) — the one lane covers every wheel.
            wl_pointer::Event::Axis {
                axis,
                value,
                time: _,
            } => {
                if axis == wayland_client::WEnum::Value(wl_pointer::Axis::VerticalScroll)
                    && state.menu == MenuState::Window
                {
                    state.window_wheel(value);
                }
            }
            wl_pointer::Event::Button {
                button,
                state: button_state,
                time,
                ..
            } => {
                // The button lane lives in ONE method (night-cybergym-12):
                // the pointer and the touchscreen's touch drive the same
                // press/release law — two input surfaces, one verdict.
                // The event's own stamp rides along (night-cybergym-18):
                // it is the kernel's reading of the write, the echo
                // identity's ruler.
                state.pointer_button(button, button_state, time, ButtonOrigin::Pointer);
            }
            // The pointer left the surface: a press or a motion
            // that follows carries fresh coordinates (the enter),
            // so the stale ones are dropped — EXCEPT mid-carry: a
            // carried bubble OR a dragged console keeps its last
            // known pointer (the follow must never fall back to an
            // invented position and park the carry at the output's
            // corner — night-masterzen-3 widened the law to the
            // console carry). Under the implicit grab the
            // compositor keeps delivering to the surface that saw
            // the press anyway.
            wl_pointer::Event::Leave { .. }
                if state.carry.is_none()
                    && state.console_carry.is_none()
                    && state.window_carry.is_none()
                    && state.scroll_carry.is_none()
                    && state.resize_carry.is_none() =>
            {
                state.pointer = None;
            }
            _ => {}
        }
    }
}

/// The touchscreen's own lane (night-cybergym-12, the Wayland touch
/// lever): wl_touch drives the SAME press/release/motion law the
/// pointer does — the overlay is touch-native, no pointer emulation
/// needed. The FIRST finger on the overlay is the adopted one (one
/// overlay, one live pointer — the secondary fingers stay the apps'
/// own business): its Down is a press, its Motion the follow (the
/// ambient trails, the carries, the replay walk), its Up the release,
/// and the compositor's Cancel lifts it cleanly (never a ghost carry).
impl Dispatch<wl_touch::WlTouch, ()> for SceneState {
    fn event(
        state: &mut Self,
        _proxy: &wl_touch::WlTouch,
        event: wl_touch::Event,
        _data: &(),
        _conn: &Connection,
        _qhandle: &QueueHandle<Self>,
    ) {
        match event {
            wl_touch::Event::Down { id, x, y, time, .. } => {
                state.touch_id = touch_adopt(state.touch_id, id, true);
                if state.touch_id == Some(id) {
                    // The entry carries its own sample and stamp (the
                    // pointer's Enter law), then the press lands.
                    state.pointer_motion(x, y);
                    state.pointer_button(
                        BTN_LEFT as u32,
                        wayland_client::WEnum::Value(wl_pointer::ButtonState::Pressed),
                        time,
                        ButtonOrigin::Touch,
                    );
                }
            }
            wl_touch::Event::Motion { id, x, y, .. } => {
                if state.touch_id == Some(id) {
                    state.pointer_motion(x, y);
                }
            }
            wl_touch::Event::Up { id, time, .. } => {
                let was_adopted = state.touch_id == Some(id);
                state.touch_id = touch_adopt(state.touch_id, id, false);
                if was_adopted {
                    state.pointer_button(
                        BTN_LEFT as u32,
                        wayland_client::WEnum::Value(wl_pointer::ButtonState::Released),
                        time,
                        ButtonOrigin::Touch,
                    );
                    state.pointer = None;
                }
            }
            wl_touch::Event::Frame => state.pointer_frame(),
            // The compositor cancels the touches (a grab, a seat
            // change): the adopted finger lifts through the same
            // release law — the desktop never inherits a ghost. The
            // cancel carries no stamp; a release is never an echo.
            wl_touch::Event::Cancel if state.touch_id.take().is_some() => {
                state.pointer_button(
                    BTN_LEFT as u32,
                    wayland_client::WEnum::Value(wl_pointer::ButtonState::Released),
                    0,
                    ButtonOrigin::Touch,
                );
                state.pointer = None;
            }
            _ => {}
        }
    }
}

impl Dispatch<super::protocol::zwlr_layer_shell_v1::ZwlrLayerShellV1, ()> for SceneState {
    fn event(
        _state: &mut Self,
        _proxy: &super::protocol::zwlr_layer_shell_v1::ZwlrLayerShellV1,
        _event: super::protocol::zwlr_layer_shell_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qhandle: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<super::protocol::zwlr_layer_surface_v1::ZwlrLayerSurfaceV1, ()> for SceneState {
    fn event(
        state: &mut Self,
        _proxy: &super::protocol::zwlr_layer_surface_v1::ZwlrLayerSurfaceV1,
        event: super::protocol::zwlr_layer_surface_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qhandle: &QueueHandle<Self>,
    ) {
        match event {
            super::protocol::zwlr_layer_surface_v1::Event::Configure {
                serial,
                width,
                height,
            } => {
                state.layer.ack_configure(serial);
                // night-cybergym-8: the FIRST configure — the canvas
                // sized, the world about to stand — starts the opening
                // (later configures only resize; a resize never replays
                // it). night-cybergym-13, the two doors: the brand flash
                // (the default) and the heritage black-hole birth play
                // when the [zxq] sheet names them; the world stands at
                // once otherwise, its landing banner firing with the
                // first frame (the batteries wait on "the world
                // stands", true in every mode).
                if !state.configured {
                    match state.settings.opening {
                        crate::settings::AdcOpening::BlackholeBirth => {
                            state.birth = Some(std::time::Instant::now());
                            state.birth_frame = 0;
                        }
                        crate::settings::AdcOpening::OQs => {
                            state.brand = Some(std::time::Instant::now());
                            state.brand_frame = 0;
                        }
                    }
                }
                state.configured = true;
                if width > 0 && height > 0 {
                    let new_w = width as i32;
                    let new_h = height as i32;
                    if new_w != state.width || new_h != state.height {
                        state.width = new_w;
                        state.height = new_h;
                        // A resize (or the first size) re-sizes the
                        // canvas: the buffer stack is rebuilt and the
                        // bubbles are clamped back on screen.
                        state.drop_buffer();
                        let size = state.style.size;
                        for bubble in &mut state.bubbles {
                            let (x, y) = clamp_pos(bubble.x, bubble.y, new_w, new_h, size);
                            bubble.x = x;
                            bubble.y = y;
                        }
                        // The console bubble (night-masterzen-3): the
                        // FIRST configure parks it — the config's
                        // place clamped to the output, or the
                        // reserved top-right corner when the file
                        // never placed it. Later configures only
                        // re-clamp the live position: a parked
                        // console never snaps back to the corner.
                        if !state.console_set {
                            state.console = match state.console_from_config {
                                Some((x, y)) => clamp_pos(x, y, new_w, new_h, size),
                                None => console_home(new_w, size),
                            };
                            state.console_set = true;
                        } else {
                            let (x, y) =
                                clamp_pos(state.console.0, state.console.1, new_w, new_h, size);
                            state.console = (x, y);
                        }
                        // The input region follows the configure in
                        // EVERY mode (night-masterzen-1's catch):
                        // the play mode's RINGS must be applied at
                        // the first configure too — the scene ships
                        // with the empty region the surface setup
                        // commits, and the first live run of the
                        // ring gesture proved the gap (three
                        // right-clicks on a ring that was still
                        // click-through). The edit side needs it as
                        // before (the region is output-sized while
                        // carried).
                        let _ = state.apply_input_region();
                    }
                }
                if state.configured {
                    let _ = state.repaint();
                }
            }
            super::protocol::zwlr_layer_surface_v1::Event::Closed => {
                state.closed = true;
            }
        }
    }
}

/// The shared scene fixtures (cfg(test) only): the default look, the
/// one-bubble factory, and the canvas — ONE place so the scene
/// lane's law tests and the paint lane's pins fixture the same world
/// (a change to the default look changes both families' proofs at
/// once). The canvas carries the interpreted twin
/// (night-masterzen-2, the compactness law): miri pays per element,
/// so the canvas shrinks 64x under the interpreter while the native
/// lanes keep the owner's own 1280x720 — every assertion in both
/// families is bubble-local or canvas-relative, so the same law
/// reads at either size.
#[cfg(test)]
pub(crate) mod testkit {
    use super::*;
    use crate::config::{Bubble, Rgb};

    /// The default look: the brand purple fading into the oQs
    /// DEEP slate (night-cybergym-6, the owner's dark-end pick —
    /// the default theme's own pair), 80% opacity, 48 px bubbles.
    pub(crate) fn style() -> SceneStyle {
        SceneStyle {
            shape: crate::settings::AdcStyle::Circle,
            gradient_start: Rgb {
                r: 0xa8,
                g: 0x55,
                b: 0xf7,
            },
            gradient_end: Rgb {
                r: 0x28,
                g: 0x18,
                b: 0x38,
            },
            opacity: 0.8,
            size: 48,
            edit_mode: false,
        }
    }

    pub(crate) fn bubble(key: crate::keys::Key, x: i32, y: i32) -> Bubble {
        Bubble {
            key,
            x,
            y,
            inject: crate::config::default_inject_for(key),
        }
    }

    /// A chrome view at a console place: no strip, no window (the
    /// tests that need the window build their own).
    pub(crate) fn chrome(console: (i32, i32)) -> Chrome {
        Chrome {
            console,
            entry: None,
            window: None,
            window_origin: (0, 0),
            window_scroll: 0,
            window_press: None,
            birth: None,
            window_closing_ms: None,
            brand: None,
            motion: crate::settings::AdcMotion::AuroraLift,
            motion_ms: 0,
        }
    }

    /// The window's default view (night-masterzen-3): the shipped
    /// settings — hexagon, 48 px, full fade, adaptive — with two
    /// saved color slots, one named session (the active one), four
    /// live bubbles, the default canvas preset, and a 1920x1200
    /// live output (the estate's own machine).
    pub(crate) fn window_view() -> WindowView {
        WindowView {
            style: crate::settings::AdcStyle::Hexagon,
            size_px: 48,
            opacity: 1.0,
            engine: crate::settings::AdcEngine::Adaptive,
            theme: crate::settings::AdcTheme::OQs,
            opening: crate::settings::AdcOpening::OQs,
            motion: crate::settings::AdcMotion::AuroraLift,
            color: Rgb {
                r: 0xa8,
                g: 0x55,
                b: 0xf7,
            },
            colors: vec![
                Rgb {
                    r: 0xa8,
                    g: 0x55,
                    b: 0xf7,
                },
                Rgb {
                    r: 0x00,
                    g: 0xff,
                    b: 0x00,
                },
            ],
            sessions: vec!["zenictra".to_string()],
            active_session: Some("zenictra".to_string()),
            // The edit-key rows' estate: four live bubbles — a, b, c, d
            // — no row armed (the tests that need an arm build their
            // own view).
            bubble_keys: vec![
                crate::keys::Key::Char('a'),
                crate::keys::Key::Char('b'),
                crate::keys::Key::Char('c'),
                crate::keys::Key::Char('d'),
            ],
            edit_form: None,
            canvases: vec![crate::settings::DEFAULT_CANVAS],
            canvas: crate::settings::DEFAULT_CANVAS,
            live: (1920, 1200),
            panel_height: None,
        }
    }

    /// A chrome view carrying the oxyzenQ-77ADC window
    /// (night-masterzen-3): the window's live view at a console
    /// place.
    pub(crate) fn chrome_window(view: WindowView, console: (i32, i32)) -> Chrome {
        Chrome {
            console,
            entry: None,
            window: Some(view),
            window_origin: (0, 0),
            window_scroll: 0,
            window_press: None,
            birth: None,
            window_closing_ms: None,
            brand: None,
            motion: crate::settings::AdcMotion::AuroraLift,
            motion_ms: 0,
        }
    }

    /// A chrome view carrying a typed-entry strip.
    pub(crate) fn chrome_entry(entry: EntryState, console: (i32, i32)) -> Chrome {
        Chrome {
            console,
            entry: Some(entry),
            window: None,
            window_origin: (0, 0),
            window_scroll: 0,
            window_press: None,
            birth: None,
            window_closing_ms: None,
            brand: None,
            motion: crate::settings::AdcMotion::AuroraLift,
            motion_ms: 0,
        }
    }

    /// A black, empty canvas, the proof output's own size — wide
    /// enough that the console bubble's reserved corner
    /// (night-masterzen-2) paints far from every assertion (the
    /// 100x50 canvas of the early days put it right on the clip
    /// test's "stays empty" pixel). Under miri: the compactness
    /// law's 160x90 twin — the console's reserved corner still
    /// starts at column 100, one pixel past the clip test's deepest
    /// sample (column 99).
    pub(crate) fn canvas() -> (Vec<u32>, i32, i32) {
        #[cfg(miri)]
        let (w, h) = (160, 90);
        #[cfg(not(miri))]
        let (w, h) = (1280, 720);
        (vec![0xFF_00_00_00; (w * h) as usize], w, h)
    }
}

#[cfg(test)]
#[path = "../../test/overlay/scene_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "../../test/overlay/scene_paint_tests.rs"]
mod paint_tests;
