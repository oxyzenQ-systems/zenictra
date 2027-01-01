// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The oQs-ZADC settings store (night-cybergym-8 unified the
//! architecture and the engine under ONE name: oQs-ZADC,
//! Zenlysium Adaptive Dynamic Curiosity; night-masterzen-2; ONE file since
//! night-cybergym-3): the realtime settings the oQs-control console
//! drives — bubble style, size, opacity, the active color and its
//! saved slots, the oQs-ZADC engine profile, and the named edit
//! sessions.
//!
//! The name law (night-cybermaster-1): one architecture, one
//! engine, one name — oQs-ZADC, Zenlysium Adaptive Dynamic
//! Curiosity (re-branded from oxyzenQ-77ADC, the night-cybergym-8
//! name that had unified what the product used to split across
//! two identities, the ZXQ-77 settings system and the ZXQ-O2
//! eBPF-supercharger engine profiles). The file grammar is
//! FROZEN — `[zxq]` stays `[zxq]` (a sealed file
//! on disk must keep loading byte-compatible, the seal's own law);
//! every name a human READS (banners, windows, docs) carries the
//! one name.
//!
//! # The file — ONE file
//!
//! `~/.config/zenictra/zenictra.toml` (XDG respected, the SAME root
//! law the bubble config carries — including the oQs-ZADC danger-path
//! refusal: a redirect into `/tmp` or its kin is refused named).
//! The owner's law, night-cybergym-3: "make the zenictra config
//! one file" — the settings live in the BUBBLE config's own file, as the
//! `[zxq]`, `[[colors]]`, and `[[sessions]]`
//! sections under a trailing SHA-256 `hash-sha256` line (the key
//! names its algorithm — night-cybergym-4, the owner's
//! simpler-and-faster law) that seals the
//! WHOLE file (bubbles and settings together — a wider seal than
//! the old store ever had). The bubble parser skips these sections;
//! this parser skips `[global]` and `[[bubbles]]`; the two readers
//! meet at one file. (night-cybermaster-6, the LTS close: the
//! seal is `hash-sha256`, the ONLY kind — a legacy bare `hash`
//! line REFUSES with the recovery named instead of verifying an
//! older law.)
//!
//! The LTS close (night-cybermaster-6): the legacy load lanes are
//! GONE whole. The zen.toml migration (an install from before the
//! unification carried a hash-less `zenictra.toml` beside a sealed
//! `zen.toml`) is deleted, so a hash-less file REFUSES with the
//! recovery named (`zenictra config-setup-new`), a leftover
//! `zen.toml` is a stray the collision warning names and nothing
//! reads, and the file that runs is the one sealed file or
//! nothing. A leftover foreign `.toml` beside the one file still
//! warns, exactly as the owner drew the law.
//!
//! One hand-written TOML subset, no serde (the estate's dependency
//! law), parsed by a line scanner like the bubble config's own.
//!
//! # The OPSEC law
//!
//! The file carries a SHA-256 hash of its own bytes (everything
//! above the final `hash-sha256 = "…"` line — the seal cannot cover
//! its own line, so `sha256sum` of the whole file differs BY
//! DESIGN; verify the bytes above the seal). Every load recomputes
//! and
//! compares: a mismatch — tampering, corruption, a collision
//! attempt, injected content — REFUSES TO RUN, named, with the fix
//! (`zenictra config-setup-new` plants a fresh one, or repair the
//! file by hand while zenictra is off). Every save the product
//! writes re-computes the hash and re-reads the file to verify it:
//! the settings that run are the settings that verified.
//!
//! While the player is alive the file (and the bubble config)
//! ride mode 0444 — read-only, the owner's OPSEC posture: hand
//! edits want zenictra off. Root can force a chmod past the
//! posture — the honest statement is that the permissions are the
//! fence and the hash is the detector, defense in depth, not a
//! cryptographic seal against a sophisticated root attacker.
//!
//! # The bands
//!
//! style: the seven shapes (oQs the default — night-cybercryo-1, the owner's
//! rebrand; hexagon until then); size 12..=64 px;
//! opacity 0.3..=1.0 (the 30 percent floor, night-cybergym-4: below
//! it the scene is hard to see); engine: the three
//! oQs-ZADC profiles (adaptive the default); theme: the eleven whole-look
//! presets (oQs the default, the shipped pair); color:
//! `#rrggbb`; at
//! most 50 saved color slots and 50 named sessions (a session's
//! layout: at most 50 bubbles, the owner's 50-key law); canvas
//! presets: at most 10, `WxH`, the default 1920x1200 the floor law.

use std::fmt;
use std::path::PathBuf;

use crate::config::{Bubble, BubbleInject, Rgb};

/// The maximum saved color slots (the owner's law, walked from ten
/// to fifty at night-cybercryo-21 — the color lane's own 50-slot
/// law, the sessions' and the bubble keys' twin; the window's scroll
/// viewport carries the longer swatch estate inside the same fixed
/// frame). Fill all fifty and a new color still applies realtime;
/// its slot needs one removed first.
pub const COLOR_SLOTS_MAX: usize = 50;

/// The whole-scene opacity floor (night-cybergym-4, the owner's
/// law): the fade never rides below 0.3 — below it the overlay is
/// hard to see (hard to see), and a near-invisible scene is a
/// hazard, not a feature. The fade row's minus walk and the file's
/// opacity field both clamp and validate against this. A legacy
/// file below the floor loads AT the floor (the parse-side clamp
/// below — an old install keeps running, the next save writes the
/// clamped value).
pub const OPACITY_FLOOR: f64 = 0.3;

/// The maximum named sessions (the owner's law, night-cybercryo-3:
/// the ceiling walked from ten to fifty — the session lane's own
/// 50-slot law, the bubble keys' twin; the window's scroll viewport
/// carries the longer list inside the same fixed phone-screen
/// frame).
pub const SESSION_SLOTS_MAX: usize = 50;

/// The maximum characters in a session name (the sheet paints it;
/// longer names are refused, not truncated — an honest name is a
/// short name).
pub const SESSION_NAME_MAX: usize = 24;

/// The default canvas preset (night-masterzen-3, the owner's law):
/// the machine the estate was built on — 1920x1200, the coordinate
/// space the default layout generates for.
pub const DEFAULT_CANVAS: (u32, u32) = (1920, 1200);

/// The opening cinematic (night-cybergym-11, the owner's ask; trimmed
/// to two at night-cybergym-13 by the owner's own verdict; the
/// spelling renamed at night-cybergym-14): the animation identity
/// the world answers when zenictra comes alive. The owner retired
/// the four ambient modes ("the four opening animations ... except
/// blackhole birth, that one is real") and asked for ONE
/// masterclass branding opening instead: `oxyzenQ-systems` flashes
/// at the canvas's center — only the `Q` in the brand purple,
/// every other glyph white — then eases away and the bubbles
/// appear. The DEFAULT is the oQs (the owner's own button
/// name — "that button's name is the flash, not the brand flash";
/// oQs since the night-cybercryo-1 rebrand),
/// and the setting rides the `[zxq]` sheet beside the engine it
/// names.
// The four split children (night-cybercryo-3, the 600-LOC law's
// remedy): the look-lane enums, the parse codec, the store (load/
// serialize/save), the seal (the unified writer and its
// arms), and the hash estate. Every pub name re-exported unchanged
// at every call site — crate::settings::<name> stays true everywhere.
#[path = "settings_enums.rs"]
mod enums;

#[path = "settings_theme.rs"]
mod theme;

#[path = "settings_codec.rs"]
mod codec;

#[path = "settings_lex.rs"]
mod lex;

#[path = "settings_store.rs"]
mod store;

#[path = "settings_seal.rs"]
mod seal;

#[path = "settings_hash.rs"]
mod hash;

#[cfg_attr(not(test), allow(unused_imports))]
pub(crate) use codec::ordinal;
pub use enums::{AdcEngine, AdcMotion, AdcOpening, AdcStyle, canvas_to_string, parse_canvas};
#[cfg_attr(not(test), allow(unused_imports))]
pub(crate) use hash::sha256;
#[allow(unused_imports)]
pub use seal::{
    SaveOutcome, arm_readonly, disarm_readonly, plant_fresh, save_unified, save_unified_at,
    unified_toml,
};
pub use theme::AdcTheme;

/// One named edit session: a saved bubble layout under a name the
/// owner gives it ("my pubg setup 1"), plus the ADVANCED look
/// lanes night-cybergym-11 asked the save to carry end to end —
/// the theme, the style, the scheduler engine, and the opening
/// cinematic. The layout serializes in the compact grammar
/// `key x y inject` per bubble, `|`-separated — the same facts
/// zenictra.toml's [[bubbles]] rows carry, one line.
/// (night-cybermaster-6, the LTS close) The grammar is the pipe
/// alone: the retired mode word and the legacy semicolon spelling
/// REFUSE with the fix named. The look lanes are Option: a session
/// block without them (the lean shape — the writer spells a lane
/// only where the session carries one) loads with its Nones and
/// keeps the live values.
#[derive(Debug, Clone, PartialEq)]

pub struct Session {
    /// The owner-given name, 1..=24 chars.
    pub name: String,
    /// The saved layout (0..=50 bubbles, the 50-key law).
    pub layout: Vec<Bubble>,
    /// The saved whole-look theme (None on a legacy session).
    pub theme: Option<AdcTheme>,
    /// The saved shape (None on a legacy session).
    pub style: Option<AdcStyle>,
    /// The saved scheduler engine (None on a legacy session).
    pub engine: Option<AdcEngine>,
    /// The saved opening cinematic (None on a legacy session).
    pub opening: Option<AdcOpening>,
    /// The saved bubble animation (None on a legacy session).
    pub motion: Option<AdcMotion>,
}

impl Session {
    /// Serialize the layout line.
    pub fn layout_to_string(layout: &[Bubble]) -> String {
        layout
            .iter()
            .map(|b| {
                format!(
                    "{} {} {} {}",
                    b.key.file_spelling(),
                    b.x,
                    b.y,
                    b.inject.as_str()
                )
            })
            .collect::<Vec<_>>()
            // night-cafe-2, the hardening pass: the separator is the
            // pipe - a character the fifty-key domain never spells. The
            // old separator was the semicolon, which IS a domain key, so
            // a bubble keyed `;` could never round-trip a session (it was
            // written as its own separator and misparsed on load).
            .join("|")
    }

    /// Parse the layout line (the inverse; each bubble's grammar is
    /// `key x y [inject]`, the inject defaulting to the click).
    ///
    /// night-cybermaster-6, the LTS close: the grammar is the pipe
    /// ALONE — the legacy semicolon spelling (from before the `;`
    /// key joined the fifty-key domain) refuses with the fix named,
    /// and the retired mode word refuses in any seat: a row is
    /// `key x y` or `key x y inject`, and a fourth word that does
    /// not name an inject refuses with the word named, never
    /// silently loads as the pointer default.
    ///
    /// The key itself is the 50-key domain's spelling (the arrow
    /// words `left` `right` `up` `down` or one character), pinned by
    /// [`crate::keys::Key::parse`].
    pub fn parse_layout(text: &str) -> Result<Vec<Bubble>, String> {
        let mut out = Vec::new();
        // night-cybermaster-6, the LTS close: the separator is the
        // pipe ALONE — the legacy semicolon spelling (from before
        // the `;` key joined the fifty-key domain) refuses below
        // with the fix named; a one-bubble layout carries no
        // separator at all and parses as itself.
        let parts: Vec<&str> = text.split('|').collect();
        for part in parts {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            let fields: Vec<&str> = part.split_whitespace().collect();
            let parse_err = |what: &str| format!("`{part}` — {what}");
            // The retired separator's own shape: inside ONE bubble a
            // `;` only ever arrives glued to another word — a `;`
            // KEY is its own whitespace word, and the pipe already
            // split the bubbles apart.
            if fields.iter().any(|word| word.contains(';') && *word != ";") {
                return Err(parse_err(
                    "the layout grammar is pipe-separated (`key x y [inject]` per \
                     bubble, `|` between) — the legacy semicolon spelling is retired \
                     and `;` is a key; rewrite the separators",
                ));
            }
            if !(3..=4).contains(&fields.len()) {
                return Err(parse_err(
                    "a layout bubble is `key x y [inject]` (the retired mode word \
                     refuses — hold is the only behavior)",
                ));
            }
            let key = crate::keys::Key::parse(fields[0])
                .map_err(|e| parse_err(&format!("the key: {e}")))?;
            let x: i32 = fields[1]
                .parse()
                .map_err(|_| parse_err("x is a whole number of pixels"))?;
            let y: i32 = fields[2]
                .parse()
                .map_err(|_| parse_err("y is a whole number of pixels"))?;
            // The coordinate law every bubble follows (night-oQs-1): a
            // sealed layout once carried a negative or an overflowing
            // place and read as healthy; it refuses with the law named.
            if x < 0 || y < 0 {
                return Err(parse_err(&format!(
                    "bubble `{}` at ({x}, {y}) — a screen coordinate is >= 0",
                    fields[0]
                )));
            }
            // The inject word is the ONLY optional fourth field
            // (night-cybermaster-6, the LTS close): a word in the
            // seat that does not name an inject — the retired mode
            // word or any stray — refuses with the word named,
            // never silently loads as the pointer default.
            let inject = if fields.len() == 4 {
                BubbleInject::parse(fields[3]).map_err(|e| parse_err(&e))?
            } else {
                BubbleInject::Pointer
            };
            out.push(Bubble { key, x, y, inject });
        }
        // night-cafe-2, the hardening pass: a sealed file is hand-editable
        // while zenictra is off, and a session layout that rode past the
        // config lane's laws reached the touchscreen lane as a slot the
        // device refuses at press time (too many bubbles) or as a key
        // two bubbles claimed - the slot map keeping one and silently
        // never touching the other. The config lane's two laws now hold
        // HERE too, at the parse, with the config lane's own words.
        if out.len() > crate::config::MAX_BUBBLES {
            return Err(format!(
                "{} bubbles - the ceiling is {} (the owner's spec)",
                out.len(),
                crate::config::MAX_BUBBLES
            ));
        }
        let mut seen = std::collections::BTreeSet::new();
        for bubble in &out {
            if !seen.insert(bubble.key) {
                return Err(format!(
                    "bubble key `{}` appears twice - every key maps to ONE bubble",
                    bubble.key
                ));
            }
        }
        Ok(out)
    }
}

/// The whole oQs-ZADC settings model.
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    /// The bubble shape (the paint's own law).
    pub style: AdcStyle,
    /// The bubble size, 12..=64 px.
    pub size_px: i32,
    /// The BUBBLES' opacity, 0.3..=1.0 — the 30% floor is the
    /// owner's law (night-cybergym-4: below it the scene is hard to
    /// see, so 0.0 is refused at parse, at validate, and at the fade
    /// row's minus walk — the parse clamps a legacy sub-floor value
    /// up to the floor so an old install keeps running). The scope
    /// is bubble-only since night-cybercryo-21 (the owner's new
    /// rule): the oQs-control console and the floating window paint
    /// at full opacity whatever this field holds.
    pub opacity: f64,
    /// The oQs-ZADC engine profile.
    pub engine: AdcEngine,
    /// The opening cinematic (night-cybergym-13): the animation
    /// identity the world answers at the spawn — the brand flash or
    /// the black-hole birth. The default is the brand flash.
    pub opening: AdcOpening,
    /// The bubble press animation (night-cybergym-13): the one motion
    /// every pressed bubble and pressed window cell rides. The default
    /// is the owner's luxury pick, aurora-lift.
    pub motion: AdcMotion,
    /// The active color (the gradient start every bubble paints).
    pub color: Rgb,
    /// The whole-look theme (night-masterzen-4): the gradient PAIR
    /// the bubbles paint — its end rides the boot law (the theme
    /// wins over the config's legacy end; the color lane's start
    /// refinement survives on top).
    pub theme: AdcTheme,
    /// The saved color slots, at most 50 (night-cybercryo-21).
    pub colors: Vec<Rgb>,
    /// The named sessions, at most 50 (the owner's 50-slot law,
    /// night-cybercryo-3).
    pub sessions: Vec<Session>,
    /// The active canvas (night-cybermaster-6, the LTS close: the
    /// `[[canvases]]` presets table is RETIRED with the pills that
    /// once switched it — the sealed file's own lane, refused on
    /// load with the fix named): the coordinate space a
    /// still-pristine pad falls back to when the compositor has
    /// named no output, and nothing else — the LIVE output owns the
    /// spacing (`player_persist`'s `space_pristine_pad`).
    pub canvas: (u32, u32),
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            style: AdcStyle::OQs,
            size_px: 48,
            opacity: 1.0,
            engine: AdcEngine::Adaptive,
            opening: AdcOpening::OQs,
            // The sheet's own default (the enum's #[default] — the
            // luxury halo shimmer, night-cybergym-16): the explicit
            // spelling names the SAME variant the attribute carries
            // (the twin-default law the engine row rides).
            motion: AdcMotion::OQs,
            color: Rgb::parse("#a855f7").expect("the built-in default color"),
            theme: AdcTheme::default(),
            colors: vec![Rgb::parse("#a855f7").expect("the built-in default color")],
            sessions: Vec::new(),
            canvas: DEFAULT_CANVAS,
        }
    }
}

/// Every classified failure of the oQs-ZADC lane.
#[derive(Debug)]
pub enum SettingsError {
    /// The settings path was refused by the path law (relative XDG,
    /// a danger-lane redirect) — the message names the law.
    Path(String),
    /// The file could not be read.
    Read { path: PathBuf, detail: String },
    /// The file parsed into words but not into a legal settings set.
    Parse { line: usize, detail: String },
    /// The settings failed their own bands (the value and the fix).
    Validate(String),
    /// The hash does not match the bytes — tampered or corrupt.
    Tampered { path: PathBuf, detail: &'static str },
    /// The file could not be written.
    Write(String),
}

impl fmt::Display for SettingsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SettingsError::Path(detail) => write!(f, "{detail}"),
            SettingsError::Read { path, detail } => {
                write!(f, "cannot read {}: {detail}", path.display())
            }
            SettingsError::Parse { line, detail } => {
                write!(f, "{}: {detail}", ordinal(*line))
            }
            SettingsError::Validate(detail) => write!(f, "{detail}"),
            SettingsError::Tampered { path, detail } => write!(
                f,
                "{}: {detail} — zenictra will not run on a settings file that \
                 does not verify; repair it by hand while zenictra is off, or run \
                 `zenictra config-setup-new` to plant a fresh one",
                path.display()
            ),
            SettingsError::Write(detail) => write!(f, "cannot write the settings: {detail}"),
        }
    }
}

impl std::error::Error for SettingsError {}

#[cfg(test)]
#[path = "../../test/settings_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "../../test/settings_tests_2.rs"]
mod tests_2;

#[cfg(test)]
#[path = "../../test/settings_tests_3.rs"]
mod tests_3;

#[cfg(test)]
#[path = "../../test/settings_tests_4.rs"]
mod tests_4;
