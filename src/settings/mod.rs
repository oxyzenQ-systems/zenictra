// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The oxyzenQ-77ADC settings store (night-cybergym-8 unified the
//! architecture and the engine under ONE name: oxyzenQ-77ADC,
//! Adaptive Dynamic Curiosity; night-masterzen-2; ONE file since
//! night-cybergym-3): the realtime settings the set-master console
//! drives — bubble style, size, opacity, the active color and its
//! saved slots, the oxyzenQ-77ADC engine profile, and the named edit
//! sessions.
//!
//! The name law (night-cybergym-8): what the product used to split
//! across two identities — the ZXQ-77 settings system and the
//! ZXQ-O2 eBPF-supercharger engine profiles — is ONE architecture,
//! one engine, one name: oxyzenQ-77ADC, Adaptive Dynamic Curiosity.
//! The file grammar is FROZEN — `[zxq]` stays `[zxq]` (a sealed file
//! on disk must keep loading byte-compatible, the seal's own law);
//! every name a human READS (banners, windows, docs) carries the
//! one name.
//!
//! # The file — ONE file
//!
//! `~/.config/zenictra/zenictra.toml` (XDG respected, the SAME root
//! law the bubble config carries — including the oxyzenQ-77ADC danger-path
//! refusal: a redirect into `/tmp` or its kin is refused named).
//! The owner's law, night-cybergym-3: "make the zenictra config
//! one file" — the settings live in the BUBBLE config's own file, as the
//! `[zxq]`, `[[colors]]`, `[[canvases]]`, and `[[sessions]]`
//! sections under a trailing SHA-256 `hash-sha256` line (the key
//! names its algorithm — night-cybergym-4, the owner's
//! simpler-and-faster law) that seals the
//! WHOLE file (bubbles and settings together — a wider seal than
//! the old store ever had). The bubble parser skips these sections;
//! this parser skips `[global]` and `[[bubbles]]`; the two readers
//! meet at one file. A legacy bare `hash` line (the pre-cybergym-4
//! SHA-512 seal) still verifies on read; the first successful load
//! re-seals the file as sha256.
//!
//! The migration (the honest upgrade path): an install from before
//! the unification carries a hash-less `zenictra.toml` beside a
//! sealed `zen.toml`. On the first load the old store's values
//! (its own seal verified — the tamper law rides the migration)
//! land in the unified file, the unified write seals them, and the
//! old `zen.toml` renames itself to `zen.toml.migrated` — out of
//! the `.toml` lane, so the collision warning (the config loader's
//! own law) never fires on zenictra's own retired file. A leftover
//! foreign `.toml` beside the one file still warns, exactly as the
//! owner drew the law.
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
//! oxyzenQ-77ADC profiles (adaptive the default); theme: the eleven whole-look
//! presets (oQs the default, the shipped pair); color:
//! `#rrggbb`; at
//! most 10 saved color slots and 50 named sessions (a session's
//! layout: at most 50 bubbles, the owner's 50-key law); canvas
//! presets: at most 10, `WxH`, the default 1920x1200 the floor law.

use std::fmt;
use std::path::{Path, PathBuf};

use crate::config::{Bubble, BubbleInject, Config, Rgb, atomic_write};

/// The RETIRED store's name (night-cybergym-3, the one-file law):
/// a pre-unification install's `zen.toml`, read once during the
/// migration and renamed away after — never written, never read
/// past the migration.
const LEGACY_FILE_NAME: &str = "zen.toml";

/// The maximum saved color slots (the owner's law: fill all ten and
/// a new color needs one removed first).
pub const COLOR_SLOTS_MAX: usize = 10;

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

/// The maximum canvas presets (the owner's law).
pub const CANVAS_SLOTS_MAX: usize = 10;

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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AdcOpening {
    /// The oQs opening (born night-cybergym-13 as the brand flash;
    /// spelled `o-flash` at night-cybergym-14 by the owner's own
    /// word, and `oQs` since night-cybercryo-1): `oxyzenQ-systems`
    /// at the canvas's center, the lone `Q` in the brand purple
    /// #A855F7 and every other glyph white, as large as the canvas
    /// allows (up to a 112 px cap) — a flash in, a slow fade to
    /// nothing, then the bubbles. A bounded one-shot; any input
    /// skips to the world. The spelling is `oQs` since
    /// night-cybercryo-1 (the owner's rebrand: the estate's four
    /// names answer to one word); the two older spellings load as
    /// the same opening.
    #[default]
    OQs,
    /// The black-hole birth — night-cybergym-8's welcome: the dot,
    /// the collapse, the emergence. A bounded one-shot (~2 s), any
    /// input skipping to the standing world.
    BlackholeBirth,
}

impl AdcOpening {
    /// The file spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            AdcOpening::OQs => "oQs",
            AdcOpening::BlackholeBirth => "blackhole-birth",
        }
    }

    /// Parse the file spelling (unknown words refused, the fix names
    /// the two). The RETIRED spellings are tolerated on load (the
    /// migration law the bubble modes ride: `o-flash` is the
    /// pre-night-cybercryo-1 spelling and `brand-flash` the
    /// pre-night-cybergym-14 one — a sealed file that carries either
    /// must LOAD as the same opening, not refuse to run; the next
    /// save writes the current spelling clean).
    pub fn parse(text: &str) -> Result<Self, String> {
        match text {
            "oQs" | "o-flash" | "brand-flash" => Ok(AdcOpening::OQs),
            "blackhole-birth" => Ok(AdcOpening::BlackholeBirth),
            _ => Err(format!("`{text}` — an opening is oQs | blackhole-birth")),
        }
    }

    /// Both, the sheet row's own order (the oQs first — the
    /// default — then the heritage birth).
    pub const ALL: [AdcOpening; 2] = [AdcOpening::OQs, AdcOpening::BlackholeBirth];

    /// The landing banner's own words — the line the player prints
    /// exactly once when the world stands (the batteries' quiet
    /// marker). The birth keeps its historical line byte-identical;
    /// the oQs opening names itself honestly — the banner is a fact,
    /// never a stale inheritance.
    pub fn landing_line(self) -> &'static str {
        match self {
            AdcOpening::OQs => "the oQs landed — the world stands",
            AdcOpening::BlackholeBirth => "the birth landed — the world stands",
        }
    }
}

/// The bubble press animation (night-cybergym-13, the owner's ask;
/// widened to six at night-cybergym-14 by the owner's own count):
/// the one motion law every pressed bubble AND every pressed window
/// cell ride, synchronized. Six doors, the first the default — the
/// owner's law: "by default zenictra uses the most luxurious,
/// scarcest animation". The choice applies REALTIME on the click (no
/// reload, no turn-off — the same seam the engine row rides) and
/// saves with the rest of the settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AdcMotion {
    /// THE DEFAULT — `oQs` on the file since night-cybercryo-1 (the
    /// owner's rebrand; the retired `halo-shimmer` loads as this
    /// same motion): the double-ring halo breath
    /// (night-cybergym-16, the owner's law made true:
    /// "by default zenictra uses the most luxurious,
    /// scarcest animation" — the default is the MOST LUXURY one): two aura
    /// rings breathe around the pressed bubble in counter-phase —
    /// one swelling while the other shrinks, the quiet luxury of a
    /// halo that never rests, the ink still beneath the double
    /// breath (night-cybergym-14 named it; night-cybergym-16 made
    /// the second ring REAL — the struct had carried one slot, and
    /// the owner's "nothing i see" was the gap between the words
    /// and the wire).
    #[default]
    OQs,
    /// The pressed bubble lifts on a slow eased arc and settles back
    /// — the owner's "rise and fall when pressed" — wearing a soft aura
    /// ring that breathes with the lift.
    AuroraLift,
    /// A thin ring expands from the pressed bubble and fades, over and
    /// over while the key holds.
    Ripple,
    /// The pressed bubble's rim and fill pulse on a heartbeat beat.
    Pulse,
    /// A bright comet highlight orbits the pressed bubble's rim.
    Comet,
    /// The pressed bubble eases DOWN into its own ink — a slow sink
    /// and rise, the mirrored arc of the aurora lift — while a soft
    /// glow pools beneath it (night-cybergym-14 named it;
    /// night-cybergym-16 made the pool REAL: a true glow beneath the
    /// box that follows the sink and thins as the ink lands).
    LiquidSink,
}

impl AdcMotion {
    /// The file spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            AdcMotion::AuroraLift => "aurora-lift",
            AdcMotion::Ripple => "ripple",
            AdcMotion::Pulse => "pulse",
            AdcMotion::Comet => "comet",
            AdcMotion::OQs => "oQs",
            AdcMotion::LiquidSink => "liquid-sink",
        }
    }

    /// Parse the file spelling (unknown words refused, the fix names
    /// the six). The retired `halo-shimmer` spelling loads as the
    /// default motion it always named (night-cybercryo-1, the
    /// rebrand's own migration law: a sealed file never bricks).
    pub fn parse(text: &str) -> Result<Self, String> {
        match text {
            "aurora-lift" => Ok(AdcMotion::AuroraLift),
            "ripple" => Ok(AdcMotion::Ripple),
            "pulse" => Ok(AdcMotion::Pulse),
            "comet" => Ok(AdcMotion::Comet),
            "oQs" | "halo-shimmer" => Ok(AdcMotion::OQs),
            "liquid-sink" => Ok(AdcMotion::LiquidSink),
            _ => Err(format!(
                "`{text}` — a bubble animation is oQs | aurora-lift | ripple | pulse | comet | \
                 liquid-sink"
            )),
        }
    }

    /// Every motion, declaration order (the sheet row's own listing;
    /// the FIRST is the default — the luxury one, night-cybergym-16).
    pub const ALL: [AdcMotion; 6] = [
        AdcMotion::OQs,
        AdcMotion::AuroraLift,
        AdcMotion::Ripple,
        AdcMotion::Pulse,
        AdcMotion::Comet,
        AdcMotion::LiquidSink,
    ];
}

/// Parse a canvas spelling — `WxH` (the window's own notation,
/// `1920x1200`).
pub fn parse_canvas(text: &str) -> Result<(u32, u32), String> {
    let (w, h) = text
        .split_once('x')
        .ok_or_else(|| format!("`{text}` — a canvas is WxH, like 1920x1200"))?;
    let (w, h): (u32, u32) = (
        w.trim()
            .parse()
            .map_err(|_| format!("`{text}` — the width is a whole number"))?,
        h.trim()
            .parse()
            .map_err(|_| format!("`{text}` — the height is a whole number"))?,
    );
    if !(640..=16384).contains(&w) || !(480..=16384).contains(&h) {
        return Err(format!(
            "`{text}` — a canvas is at least 640x480 and at most 16384x16384"
        ));
    }
    Ok((w, h))
}

/// The canvas spelling — `WxH`.
pub fn canvas_to_string(canvas: (u32, u32)) -> String {
    format!("{}x{}", canvas.0, canvas.1)
}

/// The bubble style vocabulary (night-masterzen-2, five shapes;
/// orion and box joined at night-masterzen-3 — seven, the hexagon
/// the default until night-cybercryo-1): the set-master's style lane
/// lists these in declaration order. The default is the oQs since
/// night-cybercryo-1 — the owner's rebrand: the estate's name rides
/// the estate's own shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AdcStyle {
    /// The regular hexagon — the default shape until
    /// night-cybercryo-1.
    Hexagon,
    /// The circle — the original bubble.
    Circle,
    /// The rounded square.
    Rounded,
    /// The regular octagon.
    Octagon,
    /// The cut-corner square, cyberpunk 45-degree — two asymmetric
    /// corner cuts (the deep top-left plane, the shallow
    /// bottom-right). THE DEFAULT, and the estate's own name: `oQs`
    /// on the file (night-cybercryo-1; `cut`, `cut-corner-square`
    /// and `cyber-45-degre` load as this same shape).
    #[default]
    OQs,
    /// The four-point star (night-masterzen-3, the owner's window
    /// list) — the concave diamond silhouette.
    Orion,
    /// The plain square — no rounding, the four walls straight.
    Box,
}

impl AdcStyle {
    /// The file spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            AdcStyle::Hexagon => "hexagon",
            AdcStyle::Circle => "circle",
            AdcStyle::Rounded => "rounded",
            AdcStyle::Octagon => "octagon",
            AdcStyle::OQs => "oQs",
            AdcStyle::Orion => "orion",
            AdcStyle::Box => "box",
        }
    }

    /// Parse the file spelling (unknown words refused, the fix
    /// names the seven). The window's own display words ride as
    /// aliases — `rounded-square` and the cut's three older names
    /// (`cut`, `cut-corner-square`, `cyber-45-degre` — its spellings
    /// before the night-cybercryo-1 rebrand) name the shapes their
    /// owner already calls them, so a sealed file written in any of
    /// those words still parses, never bricks.
    pub fn parse(text: &str) -> Result<Self, String> {
        match text {
            "hexagon" => Ok(AdcStyle::Hexagon),
            "circle" => Ok(AdcStyle::Circle),
            "rounded" | "rounded-square" => Ok(AdcStyle::Rounded),
            "octagon" => Ok(AdcStyle::Octagon),
            "oQs" | "cut" | "cut-corner-square" | "cyber-45-degre" => Ok(AdcStyle::OQs),
            "orion" => Ok(AdcStyle::Orion),
            "box" => Ok(AdcStyle::Box),
            _ => Err(format!(
                "`{text}` — a style is oQs | hexagon | circle | rounded | octagon | orion | box"
            )),
        }
    }

    /// Every style, declaration order (the window's pill-row law).
    pub const ALL: [AdcStyle; 7] = [
        AdcStyle::Hexagon,
        AdcStyle::Circle,
        AdcStyle::Rounded,
        AdcStyle::Octagon,
        AdcStyle::OQs,
        AdcStyle::Orion,
        AdcStyle::Box,
    ];
}

/// The theme vocabulary (night-masterzen-4, the owner's ask: "total
/// ultimate focus for theme style floating window control center"):
/// eleven whole-look presets, each one gradient PAIR (the start every
/// bubble and the console paints from, the end it walks into). The
/// floating window's own panel stays PURE BLACK whatever the theme
/// (the owner's law: "background floating window keep netral
/// blur/solid gradient pure black, to avoid conflict colors") — a
/// theme colors the bubbles, never the window behind them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AdcTheme {
    /// The owner's own idea: the spaceship cockpit — deck steel
    /// fading into hull black, the cold-instrument look.
    Spaceship,
    /// The estate's cyber heritage (the cut-corner nights): a cyan
    /// blade over near-black — the sharp, metallic edge.
    ZCyberBlade,
    /// The shipped brand pair, named (night-masterzen-4's default):
    /// the purple the estate has always painted, walking into the
    /// oQs DEEP slate (night-cybergym-6, the owner's dark-end
    /// pick — the brand hue held at true dark, the white letter ink
    /// riding 16.4:1 where the retired silver rode 3.95:1) — a fresh
    /// install keeps its look byte-for-byte. `oQs` on the file
    /// since night-cybercryo-1 (the owner's rebrand; the retired
    /// `neon-purple` loads as this same pair).
    #[default]
    OQs,
    /// The latency lane's own color (the nanosecond heritage): a
    /// coherent green beam over dark — laser-precise.
    LaserNanoseconds,
    /// The agent's first design: the mariana — the ledger's own
    /// depth rule, deep-ocean steel fading to the trench black.
    Mariana,
    /// The agent's second design: the terminal amber — the CRT
    /// phosphor the consoles before this one glowed, warm over
    /// dark housing.
    TerminalAmber,
    /// The zyntralium port (night-cybergym-7, the owner's ask: bring
    /// zyntralium's theme family into zenictra): the deep woodland —
    /// leaf-green brand #7CB342 over the forest floor dark, muted
    /// where laser-nanoseconds glows (the distinct seat the port
    /// law measured: 53 hue points from the laser's neon green).
    Forest,
    /// The zyntralium port: the near-mono industrial — silver brand
    /// #D6D6D6 over near-black #0A0A0A, the one mono seat the
    /// estate never had (the port's own identity: minimal accents,
    /// the silver walking into the works).
    Carbon,
    /// The zyntralium port: the retro lab bench — atomic orange
    /// #FF6D00 over the rust-dark #321C0B (fire orange where
    /// terminal-amber glows soft yellow: the red lean plus 16.5
    /// lightness points hold the seats apart).
    Atomic,
    /// The zyntralium port: the warm coffee-house — caramel brand
    /// #C68B59 over the coffee-dark #2B2017, muted tan against the
    /// amber's vivid glow (half the saturation, its own read).
    Cafe,
    /// The zyntralium port: the deep ocean — bioluminescent teal
    /// #1FBFAD over the abyss-dark #112C29, the teal seat the
    /// estate never had (the port's closest neighbor by lightness —
    /// z-cyber-blade at 6.5 points — but a 20-hue-point, muted
    /// deep-teal walk the bright saturated cyan blade never
    /// paints).
    DepthSea,
}

impl AdcTheme {
    /// The file spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            AdcTheme::Spaceship => "spaceship",
            AdcTheme::ZCyberBlade => "z-cyber-blade",
            AdcTheme::OQs => "oQs",
            AdcTheme::LaserNanoseconds => "laser-nanoseconds",
            AdcTheme::Mariana => "mariana",
            AdcTheme::TerminalAmber => "terminal-amber",
            AdcTheme::Forest => "forest",
            AdcTheme::Carbon => "carbon",
            AdcTheme::Atomic => "atomic",
            AdcTheme::Cafe => "cafe",
            AdcTheme::DepthSea => "depth-sea",
        }
    }

    /// Parse the file spelling (unknown words refused, the fix
    /// names the eleven). The retired `neon-purple` spelling loads as
    /// the default pair it always named (night-cybercryo-1, the
    /// rebrand's own migration law: a sealed file never bricks).
    pub fn parse(text: &str) -> Result<Self, String> {
        match text {
            "spaceship" => Ok(AdcTheme::Spaceship),
            "z-cyber-blade" => Ok(AdcTheme::ZCyberBlade),
            "oQs" | "neon-purple" => Ok(AdcTheme::OQs),
            "laser-nanoseconds" => Ok(AdcTheme::LaserNanoseconds),
            "mariana" => Ok(AdcTheme::Mariana),
            "terminal-amber" => Ok(AdcTheme::TerminalAmber),
            "forest" => Ok(AdcTheme::Forest),
            "carbon" => Ok(AdcTheme::Carbon),
            "atomic" => Ok(AdcTheme::Atomic),
            "cafe" => Ok(AdcTheme::Cafe),
            "depth-sea" => Ok(AdcTheme::DepthSea),
            _ => Err(format!(
                "`{text}` — a theme is oQs | spaceship | z-cyber-blade | \
                 laser-nanoseconds | mariana | terminal-amber | forest | carbon | \
                 atomic | cafe | depth-sea"
            )),
        }
    }

    /// The theme's gradient pair — the (start, end) every bubble's
    /// fill walks. Pure, pinned by the settings tests (each theme
    /// distinct, the default byte-identical to the shipped pair).
    ///
    /// night-cybergym-6, oQs DEEP (the owner's pick): the
    /// dark-end theme law — every pair ends at TRUE DARK, never
    /// lighter than 25% HSL lightness, so the white letter ink
    /// always rides contrast (the audit measured the retired
    /// silver end at 3.95:1, the lowest of the six, under the
    /// WCAG AA body-text bar; the law is pinned beside these
    /// constants in the settings tests).
    pub fn pair(self) -> (crate::config::Rgb, crate::config::Rgb) {
        use crate::config::Rgb;
        let hex = |text: &str| Rgb::parse(text).expect("the built-in theme pair");
        match self {
            // The confusion pair resolved (night-cybergym-6): the
            // steel start brightened past the muted mid blue — a
            // 46-point lightness gap over mariana's trench navy,
            // where the two blue-to-black walks used to read as one.
            AdcTheme::Spaceship => (hex("#8fa9c9"), hex("#141a22")),
            AdcTheme::ZCyberBlade => (hex("#00c8ff"), hex("#0d1520")),
            // The default: the shipped constants themselves, so a
            // fresh install paints exactly the config's own DEFAULT
            // pair — the brand purple start kept byte-for-byte, the
            // end the oQs DEEP slate (hue 270 against the
            // start's 270.7: the brand held at true dark).
            AdcTheme::OQs => (hex("#a855f7"), hex("#281838")),
            // The dark housing the name always promised (the
            // retired end held the green too bright at the bottom).
            AdcTheme::LaserNanoseconds => (hex("#2eff7b"), hex("#04120a")),
            AdcTheme::Mariana => (hex("#0e3a5f"), hex("#030a10")),
            AdcTheme::TerminalAmber => (hex("#ffb454"), hex("#231708")),
            // The zyntralium ports (night-cybergym-7, the owner's
            // ask): each pair walks zyntralium's own brand RGB into
            // a hue-preserving true-dark end — the dark-end law the
            // whole estate rides since cybergym-6, every port
            // measured against it before it landed (the settings
            // tests pin all eleven pairs to the law).
            AdcTheme::Forest => (hex("#7CB342"), hex("#1F2C11")),
            AdcTheme::Carbon => (hex("#D6D6D6"), hex("#0A0A0A")),
            AdcTheme::Atomic => (hex("#FF6D00"), hex("#321C0B")),
            AdcTheme::Cafe => (hex("#C68B59"), hex("#2B2017")),
            AdcTheme::DepthSea => (hex("#1FBFAD"), hex("#112C29")),
        }
    }

    /// Every theme, declaration order (the window's row order):
    /// the estate's own six, then the zyntralium ports in
    /// zyntralium's catalog order (forest, carbon, atomic, cafe,
    /// depth-sea — the five whose seats measured distinct; the
    /// seven twins the port law skipped are priced in the
    /// night-cybergym-7 audit record).
    pub const ALL: [AdcTheme; 11] = [
        AdcTheme::Spaceship,
        AdcTheme::ZCyberBlade,
        AdcTheme::OQs,
        AdcTheme::LaserNanoseconds,
        AdcTheme::Mariana,
        AdcTheme::TerminalAmber,
        AdcTheme::Forest,
        AdcTheme::Carbon,
        AdcTheme::Atomic,
        AdcTheme::Cafe,
        AdcTheme::DepthSea,
    ];
}

/// The oxyzenQ-77ADC engine profiles (night-masterzen-2): the touch lane's
/// busy-spin budget — the tail of the precise-wait engine, the part
/// of the click schedule the scheduler's wakeup jitter cannot touch.
/// All three ride the same wire law (the click battery's 2 ms
/// touch-down-to-lift bound); the profile changes how much of that
/// budget is bought with spin (CPU) versus trusted to nanosleep.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AdcEngine {
    /// 200 µs spin — the shipped default, the law the battery pins.
    #[default]
    Adaptive,
    /// 600 µs spin — the tighter landing under load, the gamer's
    /// posture.
    LowLatency,
    /// 120 µs spin — the relaxed tail, the battery-friendly posture.
    Balance,
}

impl AdcEngine {
    /// The file spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            AdcEngine::Adaptive => "adaptive",
            AdcEngine::LowLatency => "low-latency",
            AdcEngine::Balance => "balance",
        }
    }

    /// Parse the file spelling (unknown words refused, the fix
    /// names the three).
    pub fn parse(text: &str) -> Result<Self, String> {
        match text {
            "adaptive" => Ok(AdcEngine::Adaptive),
            "low-latency" => Ok(AdcEngine::LowLatency),
            "balance" => Ok(AdcEngine::Balance),
            _ => Err(format!(
                "`{text}` — an engine is adaptive | low-latency | balance"
            )),
        }
    }

    /// The busy-spin tail, microseconds (the profile's whole knob).
    pub fn spin_us(self) -> u64 {
        match self {
            AdcEngine::Adaptive => 200,
            AdcEngine::LowLatency => 600,
            AdcEngine::Balance => 120,
        }
    }
}

/// One named edit session: a saved bubble layout under a name the
/// owner gives it ("my pubg setup 1"), plus the ADVANCED look
/// lanes night-cybergym-11 asked the save to carry end to end —
/// the theme, the style, the scheduler engine, and the opening
/// cinematic. The layout serializes in the compact grammar
/// `key x y inject` per bubble, `;`-separated — the same facts
/// zenictra.toml's [[bubbles]] rows carry, one line.
/// (night-cybergym-3) The retired mode word left the grammar; the
/// parser still accepts the old 4- and 5-field shapes below. The
/// look lanes are Option: a LEGACY session (saved before the
/// advanced lanes) carries None on each — loading it keeps the
/// live values, the honest migration (the owner's old files keep
/// running).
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
            .join("; ")
    }

    /// Parse the layout line (the inverse; each bubble's grammar is
    /// `key x y [inject]`, the inject defaulting to the click).
    ///
    /// night-cybergym-3 migration: the retired mode word is still
    /// accepted where it used to sit — a 5-field row reads
    /// `key x y <mode> [inject]` (the mode ignored), and a 4-field
    /// row is read as the NEW shape when the last word parses as an
    /// inject and as the OLD shape when it does not ("tap"/"hold"
    /// never name an inject). Old session files keep loading; the
    /// next save writes them clean.
    ///
    /// The key itself is the 50-key domain's spelling (the arrow
    /// words `left` `right` `up` `down` or one character), pinned by
    /// [`crate::keys::Key::parse`].
    pub fn parse_layout(text: &str) -> Result<Vec<Bubble>, String> {
        let mut out = Vec::new();
        for part in text.split(';') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            let fields: Vec<&str> = part.split_whitespace().collect();
            let parse_err = |what: &str| format!("`{part}` — {what}");
            if !(3..=5).contains(&fields.len()) {
                return Err(parse_err(
                    "a layout bubble is `key x y [inject]` (a retired mode word is \
                     still accepted between y and inject)",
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
            // The inject word's seat depends on the row's age: a
            // 5-field row carries the retired mode word third and
            // the inject last; a 4-field row is the new shape when
            // the last word names an inject and the old shape when
            // it does not (the mode words never name an inject); a
            // 3-field row is the new minimum (the pointer default).
            let inject = match fields.len() {
                5 => BubbleInject::parse(fields[4]).map_err(|e| parse_err(&e))?,
                4 => match BubbleInject::parse(fields[3]) {
                    Ok(inject) => inject,
                    Err(_) => BubbleInject::Pointer,
                },
                _ => BubbleInject::Pointer,
            };
            out.push(Bubble { key, x, y, inject });
        }
        Ok(out)
    }
}

/// The whole oxyzenQ-77ADC settings model.
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    /// The bubble shape (the paint's own law).
    pub style: AdcStyle,
    /// The bubble size, 12..=64 px.
    pub size_px: i32,
    /// The opacity, 0.3..=1.0 — the 30% floor is the owner's law
    /// (night-cybergym-4: below it the scene is hard to see, so 0.0
    /// is refused at parse, at validate, and at the fade row's
    /// minus walk — the parse clamps a legacy sub-floor value up to
    /// the floor so an old install keeps running).
    pub opacity: f64,
    /// The oxyzenQ-77ADC engine profile.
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
    /// The saved color slots, at most 10.
    pub colors: Vec<Rgb>,
    /// The named sessions, at most 50 (the owner's 50-slot law,
    /// night-cybercryo-3).
    pub sessions: Vec<Session>,
    /// The canvas presets, at most 10 (night-masterzen-3): the
    /// layout coordinate spaces the estate assumes — the default
    /// 1920x1200 plus whatever the owner adopts for a bigger
    /// machine.
    pub canvases: Vec<(u32, u32)>,
    /// The active canvas preset — the coordinate space the default
    /// layout generates for (a fresh machine's bubbles space
    /// themselves for this canvas).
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
            canvases: vec![DEFAULT_CANVAS],
            canvas: DEFAULT_CANVAS,
        }
    }
}

/// Every classified failure of the oxyzenQ-77ADC lane.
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

fn ordinal(line: usize) -> String {
    format!("line {line}")
}

/// A parse refusal with its line number.
fn err(line: usize, detail: &str) -> SettingsError {
    SettingsError::Parse {
        line,
        detail: detail.to_string(),
    }
}

impl Settings {
    /// Load and VERIFY — the ONE file (night-cybergym-3): the
    /// unified `zenictra.toml`. A sealed file verifies its WHOLE
    /// bytes (bubbles and settings together); a seal-less file is
    /// the legacy shape and migrates (the old `zen.toml`'s verified
    /// values land in, the old file renames itself away); a missing
    /// file is the first-run shape (the defaults are seeded from the
    /// bubble config's legacy `[global]` values and the unified file
    /// is planted, sealed). A hash mismatch is
    /// [`SettingsError::Tampered`] — the caller refuses to run, the
    /// whole point of the law.
    pub fn load(config: &Config) -> Result<Self, SettingsError> {
        let path = Config::path().map_err(|e| SettingsError::Path(e.to_string()))?;
        Self::load_unified(&path, config)
    }

    /// The unified load at an explicit path (the seam the tests
    /// use): the seal's verdict decides the lane.
    pub fn load_unified(path: &Path, config: &Config) -> Result<Self, SettingsError> {
        match read_settings_file(path) {
            Ok(text) => {
                if carries_the_seal(&text) {
                    // The unified shape: the seal covers the WHOLE
                    // file — bubbles and settings together (a wider
                    // seal than the old store ever had).
                    let settings = Self::parse(&text, path)?;
                    settings.validate()?;
                    // night-cybergym-4, the one-time re-seal: a file
                    // whose seal is the LEGACY bare `hash` (SHA-512)
                    // verified honestly, but the owner's law names
                    // sha256 under its explicit `hash-sha256` key.
                    // The same values re-seal now (best-effort: a
                    // read-only plane keeps its legacy seal and its
                    // run — the next successful save re-seals it).
                    if seal_is_legacy(&text) {
                        match save_unified_at(path, config, &settings) {
                            Ok(()) => eprintln!(
                                "zenictra: {} re-sealed with sha256 (the hash-sha256 line — \
                                 the legacy sha512 seal verified first)",
                                path.display()
                            ),
                            Err(e) => eprintln!(
                                "zenictra: the sha256 re-seal did not land ({e}) — the \
                                 legacy seal stays, the run continues"
                            ),
                        }
                    }
                    Ok(settings)
                } else {
                    // The legacy shape: a pre-unification
                    // zenictra.toml (or the first-run's bubbles-only
                    // plant) — the migration lane owns it.
                    Self::migrate(path, config)
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                // The first-run shape: seed, plant, seal.
                let settings = Self::seeded_from(config);
                settings.validate()?;
                save_unified_at(path, config, &settings)?;
                Ok(settings)
            }
            Err(e) => Err(SettingsError::Read {
                path: path.to_owned(),
                detail: e.to_string(),
            }),
        }
    }

    /// The migration (night-cybergym-3, the one-file law): the
    /// values come from the old `zen.toml` when it exists — its own
    /// seal verified FIRST (the tamper law rides the migration; a
    /// tampered old file refuses the run with the fix named, never
    /// silently defaults) — else from the legacy `[global]` seed.
    /// The unified write lands both halves under the new whole-file
    /// seal, and the old file renames itself out of the `.toml`
    /// lane (`zen.toml.migrated`) so the collision warning never
    /// fires on zenictra's own retired store.
    fn migrate(path: &Path, config: &Config) -> Result<Self, SettingsError> {
        let legacy = path
            .parent()
            .map(|dir| dir.join(LEGACY_FILE_NAME))
            .ok_or_else(|| SettingsError::Path("the config root has no parent".to_string()))?;
        let from_legacy = match read_settings_file(&legacy) {
            Ok(text) => Some(Self::parse(&text, &legacy)?),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => {
                return Err(SettingsError::Read {
                    path: legacy,
                    detail: e.to_string(),
                });
            }
        };
        let settings = from_legacy.unwrap_or_else(|| Self::seeded_from(config));
        settings.validate()?;
        save_unified_at(path, config, &settings)?;
        // The old store's retirement: renamed away (best-effort — a
        // refused rename leaves the file as a stray, and the
        // collision warning names it honestly on the next load).
        if legacy.exists() {
            let retired = legacy.with_file_name(format!("{LEGACY_FILE_NAME}.migrated"));
            let mut target = retired.clone();
            let mut serial = 0;
            while target.exists() {
                serial += 1;
                target = legacy.with_file_name(format!("{LEGACY_FILE_NAME}.migrated.{serial}"));
            }
            if let Err(e) = std::fs::rename(&legacy, &target) {
                eprintln!(
                    "zenictra: WARNING: the retired {} could not be renamed away ({e}) — it \
                     stays as a collision the next load will warn about; remove it by hand",
                    legacy.display()
                );
            }
        }
        Ok(settings)
    }

    /// The first-run defaults, seeded from the legacy bubble config:
    /// a user's existing size and opacity carry over (the settings
    /// file OWNS them live from here on — the legacy keys in
    /// zenictra.toml were the migration seed, never a second source).
    fn seeded_from(config: &Config) -> Self {
        Settings {
            size_px: config.global.size_px,
            opacity: config.global.opacity,
            ..Settings::default()
        }
    }

    /// Parse the settings subset, verifying the hash line first (the
    /// seal covers the WHOLE unified file's bytes above it).
    /// night-cybergym-4, the owner's law: the seal is SHA-256 under
    /// its own EXPLICIT key — `hash-sha256 = "<64 hex>"` (a digest
    /// names its algorithm; a bare `hash` once left the owner
    /// comparing the seal against `sha512sum` of the whole file).
    /// The legacy `hash = "<128 hex>"` (SHA-512) line still VERIFIES
    /// on read — an old install is honest bytes under an older
    /// seal — and the next write re-seals it as sha256 (see
    /// [`seal_is_legacy`]).
    pub fn parse(text: &str, path: &Path) -> Result<Self, SettingsError> {
        // The hash verdict is FIRST: a file whose bytes do not verify
        // never reaches the value parser — tampered bytes are not
        // parsed, they are refused.
        let hash_line = text
            .lines()
            .enumerate()
            .filter(|(_, l)| !l.trim().is_empty() && !l.trim_start().starts_with('#'))
            .last()
            .filter(|(_, l)| l.trim_start().starts_with("hash"))
            .ok_or_else(|| SettingsError::Tampered {
                path: path.to_owned(),
                detail: "the file carries no hash line",
            })?;
        let line_no = hash_line.0 + 1;
        // The seal's kind by its own key: `hash-sha256` is the law,
        // a bare `hash` is the legacy SHA-512 read lane.
        let (prefix, legacy) = if hash_line.1.trim_start().starts_with("hash-sha256") {
            ("hash-sha256", false)
        } else {
            ("hash", true)
        };
        let want = hash_line
            .1
            .trim_start()
            .strip_prefix(prefix)
            .and_then(|rest| rest.trim_start().strip_prefix('='))
            .map(|rest| rest.trim().trim_matches('"').to_ascii_lowercase())
            .ok_or_else(|| SettingsError::Parse {
                line: line_no,
                detail: format!("the hash line is `{prefix} = \"<{prefix} hex>\"`"),
            })?;
        // The covered bytes: everything before the hash line's own
        // first byte (the newline that closes the previous line
        // included — the cover is every byte the file carries above
        // the hash).
        let cover_end = text
            .lines()
            .take(line_no - 1)
            .map(|l| l.len() + 1)
            .sum::<usize>()
            .min(text.len());
        if legacy {
            let want_bytes = hex128(&want).ok_or_else(|| SettingsError::Tampered {
                path: path.to_owned(),
                detail: "the legacy hash line is not a sha512 hex digest",
            })?;
            let got = sha512(&text.as_bytes()[..cover_end]);
            if got != want_bytes {
                return Err(SettingsError::Tampered {
                    path: path.to_owned(),
                    detail: "the legacy sha512 does not match the bytes above it",
                });
            }
        } else {
            let want_bytes = hex64(&want).ok_or_else(|| SettingsError::Tampered {
                path: path.to_owned(),
                detail: "the hash-sha256 line is not a sha256 hex digest",
            })?;
            let got = sha256(&text.as_bytes()[..cover_end]);
            if got != want_bytes {
                return Err(SettingsError::Tampered {
                    path: path.to_owned(),
                    detail: "the sha256 does not match the bytes above it",
                });
            }
        }
        Self::parse_values(text)
    }

    /// Parse the values (the hash already verified). The config's
    /// own sections — `[global]` and `[[bubbles]]` — are accepted
    /// and SKIPPED (one file, two readers: the bubble lane's
    /// grammar is none of this parser's business, exactly as the
    /// settings sections are none of the bubble parser's).
    fn parse_values(text: &str) -> Result<Self, SettingsError> {
        #[derive(PartialEq)]
        enum Section {
            None,
            Adc,
            Color,
            Session,
            Canvas,
            /// The bubble config's lane: skipped whole.
            Foreign,
        }
        let mut style: Option<AdcStyle> = None;
        let mut size_px: Option<i32> = None;
        let mut opacity: Option<f64> = None;
        let mut engine: Option<AdcEngine> = None;
        let mut opening: Option<AdcOpening> = None;
        let mut motion: Option<AdcMotion> = None;
        let mut theme: Option<AdcTheme> = None;
        let mut color: Option<Rgb> = None;
        let mut colors: Vec<Rgb> = Vec::new();
        let mut sessions: Vec<Session> = Vec::new();
        let mut canvases: Vec<(u32, u32)> = Vec::new();
        let mut canvas: Option<(u32, u32)> = None;
        let mut section = Section::None;
        let mut pending = PendingSession::default();

        for (index, raw) in text.lines().enumerate() {
            let line_no = index + 1;
            let line = strip_comment(raw).trim();
            if line.is_empty() || line.starts_with("hash") {
                continue;
            }
            if let Some(rest) = line.strip_prefix("[[") {
                let name = rest
                    .strip_suffix("]]")
                    .ok_or_else(|| err(line_no, "an unterminated table header (missing ]])"))?;
                close_pending_session(&mut pending, &mut sessions, line_no)?;
                section = match name.trim() {
                    "colors" => Section::Color,
                    "sessions" => Section::Session,
                    "canvases" => Section::Canvas,
                    // The bubble lane's arrays (night-cybergym-3, the
                    // unified file): skipped whole.
                    "bubbles" => Section::Foreign,
                    other => {
                        return Err(err(
                            line_no,
                            &format!(
                                "unknown table `[[{other}]]` — the settings \
                                      carry [zxq], [[colors]], [[sessions]], [[canvases]]"
                            ),
                        ));
                    }
                };
                continue;
            }
            if let Some(name) = line.strip_prefix('[').and_then(|r| r.strip_suffix(']')) {
                close_pending_session(&mut pending, &mut sessions, line_no)?;
                section = match name.trim() {
                    "zxq" => Section::Adc,
                    // The bubble lane's table (night-cybergym-3, the
                    // unified file): skipped whole.
                    "global" => Section::Foreign,
                    other => {
                        return Err(err(
                            line_no,
                            &format!(
                                "unknown table `[{other}]` — the settings \
                                      carry [zxq], [[colors]], [[sessions]]"
                            ),
                        ));
                    }
                };
                continue;
            }
            let (key, value) = split_assignment(line)
                .ok_or_else(|| err(line_no, "a settings line is `key = value`"))?;
            let value = value.trim().trim_matches('"').to_string();
            match section {
                // The bubble lane's sections: every assignment
                // inside them is the config parser's grammar —
                // skipped whole.
                Section::Foreign => {
                    continue;
                }
                Section::None => {
                    return Err(err(line_no, "a value before any table — open [zxq] first"));
                }
                Section::Adc => match key.as_str() {
                    "style" => style = Some(AdcStyle::parse(&value).map_err(|e| err(line_no, &e))?),
                    "size_px" => {
                        size_px = Some(
                            value
                                .parse()
                                .map_err(|_| err(line_no, "size_px is a whole number"))?,
                        )
                    }
                    "opacity" => {
                        let v: f64 = value
                            .parse()
                            .map_err(|_| err(line_no, "opacity is a number 0.3..=1.0"))?;
                        // night-cybergym-4, the parse-side clamp: a
                        // legacy file below the 0.3 floor loads AT
                        // the floor (an old install keeps running; the
                        // next save writes the clamped value).
                        opacity = Some(v.clamp(OPACITY_FLOOR, 1.0));
                    }
                    "engine" => {
                        engine = Some(AdcEngine::parse(&value).map_err(|e| err(line_no, &e))?)
                    }
                    "opening" => {
                        opening = Some(AdcOpening::parse(&value).map_err(|e| err(line_no, &e))?)
                    }
                    "motion" => {
                        motion = Some(AdcMotion::parse(&value).map_err(|e| err(line_no, &e))?)
                    }
                    "theme" => theme = Some(AdcTheme::parse(&value).map_err(|e| err(line_no, &e))?),
                    "color" => {
                        color = Some(
                            Rgb::parse(&value).map_err(|e| err(line_no, &format!("color {e}")))?,
                        )
                    }
                    "canvas" => canvas = Some(parse_canvas(&value).map_err(|e| err(line_no, &e))?),
                    other => {
                        return Err(err(line_no, &format!("unknown key `{other}` in [zxq]")));
                    }
                },
                Section::Canvas => {
                    if key != "size" {
                        return Err(err(
                            line_no,
                            &format!("unknown key `{key}` in [[canvases]]"),
                        ));
                    }
                    canvases.push(parse_canvas(&value).map_err(|e| err(line_no, &e))?);
                }
                Section::Color => {
                    if key != "hex" {
                        return Err(err(line_no, &format!("unknown key `{key}` in [[colors]]")));
                    }
                    colors
                        .push(Rgb::parse(&value).map_err(|e| err(line_no, &format!("color {e}")))?);
                }
                Section::Session => match key.as_str() {
                    "name" => {
                        close_pending_session(&mut pending, &mut sessions, line_no)?;
                        pending.name = Some(value);
                    }
                    "layout" => {
                        pending.layout =
                            Some(Session::parse_layout(&value).map_err(|e| err(line_no, &e))?);
                    }
                    // The advanced look lanes (night-cybergym-11): a
                    // session saves the theme, the style, the engine,
                    // and the opening end to end — a legacy block
                    // without them simply keeps its Nones.
                    "theme" => {
                        pending.theme =
                            Some(AdcTheme::parse(&value).map_err(|e| err(line_no, &e))?);
                    }
                    "style" => {
                        pending.style =
                            Some(AdcStyle::parse(&value).map_err(|e| err(line_no, &e))?);
                    }
                    "engine" => {
                        pending.engine =
                            Some(AdcEngine::parse(&value).map_err(|e| err(line_no, &e))?);
                    }
                    "opening" => {
                        pending.opening =
                            Some(AdcOpening::parse(&value).map_err(|e| err(line_no, &e))?);
                    }
                    "motion" => {
                        pending.motion =
                            Some(AdcMotion::parse(&value).map_err(|e| err(line_no, &e))?);
                    }
                    other => {
                        return Err(err(
                            line_no,
                            &format!("unknown key `{other}` in [[sessions]]"),
                        ));
                    }
                },
            }
        }
        close_pending_session(&mut pending, &mut sessions, usize::MAX)?;
        Ok(Settings {
            style: style.unwrap_or_default(),
            size_px: size_px.unwrap_or(48),
            opacity: opacity.unwrap_or(1.0),
            engine: engine.unwrap_or_default(),
            opening: opening.unwrap_or_default(),
            motion: motion.unwrap_or_default(),
            theme: theme.unwrap_or_default(),
            color: color
                .unwrap_or_else(|| Rgb::parse("#a855f7").expect("the built-in default color")),
            colors,
            sessions,
            canvases: if canvases.is_empty() {
                vec![DEFAULT_CANVAS]
            } else {
                canvases
            },
            canvas: canvas.unwrap_or(DEFAULT_CANVAS),
        })
    }

    /// The bands (the honest validation: values outside refuse, the
    /// message names the band and the fix).
    pub fn validate(&self) -> Result<(), SettingsError> {
        if !(12..=64).contains(&self.size_px) {
            return Err(SettingsError::Validate(format!(
                "size_px {} is outside 12..=64 — the bubble stays visible and \
                 handleable at both ends",
                self.size_px
            )));
        }
        // night-cybergym-4, the owner's floor: opacity never rides
        // below 0.3 — below it the scene is hard to see, and a
        // near-invisible overlay is a hazard (the
        // owner cannot find or control what they can barely see).
        // A legacy sub-floor value never reaches here — the parse
        // clamps it up; a constructed one is refused.
        if !(OPACITY_FLOOR..=1.0).contains(&self.opacity) {
            return Err(SettingsError::Validate(format!(
                "opacity {} is outside 0.3..=1.0 — the 30% floor is the owner's law \
                 (night-cybergym-4: below it the scene is hard to see), past 1 is not a thing",
                self.opacity
            )));
        }
        if self.colors.len() > COLOR_SLOTS_MAX {
            return Err(SettingsError::Validate(format!(
                "{} color slots — the law is at most {COLOR_SLOTS_MAX}; remove one \
                 before saving a new color",
                self.colors.len()
            )));
        }
        if self.sessions.len() > SESSION_SLOTS_MAX {
            return Err(SettingsError::Validate(format!(
                "{} sessions — the law is at most {SESSION_SLOTS_MAX}; delete one \
                 before saving a new session",
                self.sessions.len()
            )));
        }
        if self.canvases.len() > CANVAS_SLOTS_MAX {
            return Err(SettingsError::Validate(format!(
                "{} canvas presets — the law is at most {CANVAS_SLOTS_MAX}; delete one \
                 before adopting a new canvas",
                self.canvases.len()
            )));
        }
        if !self.canvases.contains(&DEFAULT_CANVAS) {
            return Err(SettingsError::Validate(format!(
                "the canvas presets carry no {} — the default canvas is the floor \
                 law, it cannot be deleted",
                canvas_to_string(DEFAULT_CANVAS)
            )));
        }
        if !self.canvases.contains(&self.canvas) {
            return Err(SettingsError::Validate(format!(
                "the active canvas {} is not one of the saved presets",
                canvas_to_string(self.canvas)
            )));
        }
        for session in &self.sessions {
            if session.name.trim().is_empty() || session.name.chars().count() > SESSION_NAME_MAX {
                return Err(SettingsError::Validate(format!(
                    "a session name is 1..={SESSION_NAME_MAX} chars — {:?} is not",
                    session.name
                )));
            }
            if session.layout.len() > 50 {
                return Err(SettingsError::Validate(format!(
                    "session {:?} carries {} bubbles — the 50-key law",
                    session.name,
                    session.layout.len()
                )));
            }
        }
        Ok(())
    }

    /// Serialize to the file body (with the fresh hash line — the
    /// bytes are deterministic: same settings, same bytes).
    /// The settings half of the unified file (night-cybergym-3):
    /// `[zxq]`, `[[colors]]`, `[[canvases]]`, `[[sessions]]` — no
    /// header, no seal (the unified writer carries both; the old
    /// standalone shape is the migration's and the tests' seam).
    fn settings_body(&self) -> String {
        let mut out = String::new();
        out.push_str("[zxq]\n");
        out.push_str(&format!("style = \"{}\"\n", self.style.as_str()));
        out.push_str(&format!("size_px = {}\n", self.size_px));
        out.push_str(&format!("opacity = {}\n", fmt_opacity(self.opacity)));
        out.push_str(&format!("engine = \"{}\"\n", self.engine.as_str()));
        out.push_str(&format!("opening = \"{}\"\n", self.opening.as_str()));
        out.push_str(&format!("motion = \"{}\"\n", self.motion.as_str()));
        out.push_str(&format!("theme = \"{}\"\n", self.theme.as_str()));
        out.push_str(&format!("color = \"{}\"\n", self.color.to_hex()));
        out.push_str(&format!("canvas = \"{}\"\n", canvas_to_string(self.canvas)));
        for slot in &self.colors {
            out.push_str("\n[[colors]]\n");
            out.push_str(&format!("hex = \"{}\"\n", slot.to_hex()));
        }
        for preset in &self.canvases {
            out.push_str("\n[[canvases]]\n");
            out.push_str(&format!("size = \"{}\"\n", canvas_to_string(*preset)));
        }
        for session in &self.sessions {
            out.push_str("\n[[sessions]]\n");
            out.push_str(&format!("name = \"{}\"\n", session.name));
            out.push_str(&format!(
                "layout = \"{}\"\n",
                Session::layout_to_string(&session.layout)
            ));
            // The advanced look lanes (night-cybergym-11): the
            // end-to-end session — theme, style, engine, opening —
            // written only where the session carries one (a legacy
            // session stays lean, loading with its Nones).
            if let Some(theme) = session.theme {
                out.push_str(&format!("theme = \"{}\"\n", theme.as_str()));
            }
            if let Some(style) = session.style {
                out.push_str(&format!("style = \"{}\"\n", style.as_str()));
            }
            if let Some(engine) = session.engine {
                out.push_str(&format!("engine = \"{}\"\n", engine.as_str()));
            }
            if let Some(opening) = session.opening {
                out.push_str(&format!("opening = \"{}\"\n", opening.as_str()));
            }
            if let Some(motion) = session.motion {
                out.push_str(&format!("motion = \"{}\"\n", motion.as_str()));
            }
        }
        out
    }

    /// The old standalone shape (the pre-unification `zen.toml`):
    /// the settings half alone under its own seal. The migration
    /// reads this grammar; the tests pin it; the PRODUCT writes the
    /// unified shape only ([`unified_toml`]).
    pub fn to_toml(&self) -> String {
        let mut out = String::new();
        out.push_str("# zenictra oxyzenQ-77ADC settings (night-masterzen-2) — generated and\n");
        out.push_str("# hash-verified. Hand edits are legal only while zenictra is\n");
        out.push_str("# off (the file rides read-only while the player lives); every\n");
        out.push_str("# change the product writes re-hashes the file, and a load that\n");
        out.push_str("# does not verify refuses to run (zenictra config-setup-new\n");
        out.push_str("# plants a fresh one).\n\n");
        out.push_str(&self.settings_body());
        // The seal: SHA-256 under its explicit key, over every byte
        // above this line's own start (night-cybergym-4).
        let hash = sha256(out.as_bytes());
        out.push_str(&format!("hash-sha256 = \"{}\"\n", to_hex64(&hash)));
        out
    }

    /// The RETIRED standalone save (the pre-unification lane): kept
    /// for the tests' seam only — the product's every write is the
    /// unified lane ([`save_unified_at`]), the one file the owner
    /// asked for.
    #[cfg(test)]
    pub fn save_at(&self, path: &Path) -> Result<(), SettingsError> {
        self.validate()?;
        let text = self.to_toml();
        atomic_write(path, &text, 0o600)
            .map_err(|e| SettingsError::Write(format!("{}: {e}", path.display())))?;
        let back = read_settings_file(path).map_err(|e| {
            SettingsError::Write(format!("{}: the read-back failed: {e}", path.display()))
        })?;
        Self::parse(&back, path).map_err(|e| match e {
            tampered @ SettingsError::Tampered { .. } => SettingsError::Write(format!(
                "{}: the read-back did not verify: {tampered}",
                path.display()
            )),
            other => other,
        })?;
        Ok(())
    }
}

/// True when the file's last meaningful line is the hash seal — the
/// unified shape's own marker (a seal-less file is the legacy shape
/// or the first-run plant, the migration lane's business). Both the
/// sha256 seal and the legacy sha512 one carry it.
fn carries_the_seal(text: &str) -> bool {
    text.lines()
        .rev()
        .find(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#'))
        .is_some_and(|l| l.trim_start().starts_with("hash"))
}

/// True when the file's seal is the LEGACY one — a bare `hash =
/// "<128 hex>"` line (SHA-512, the pre-cybergym-4 spelling). The
/// load's one-time re-seal reads this: honest bytes under the older
/// seal, re-sealed as sha256 on the first successful write.
fn seal_is_legacy(text: &str) -> bool {
    text.lines()
        .rev()
        .find(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#'))
        .is_some_and(|l| {
            let line = l.trim_start();
            line.starts_with("hash") && !line.starts_with("hash-sha256")
        })
}

/// The ONE writer (night-cybergym-3): the whole estate in one file
/// — the bubbles and their `[global]` chrome, the settings' own
/// `[zxq]` family — sealed by one SHA-256 hash over every byte
/// above the seal line (night-cybergym-4: the owner's
/// simpler-and-faster law, the key explicit — `hash-sha256`). The
/// `[global]` legacy trio (opacity,
/// gradient pair, size) mirrors the LIVE settings values, so the
/// file never shows two numbers for one knob: `[zxq]` owns them,
/// the `[global]` block is the old-file seed kept in sync at every
/// write.
pub fn unified_toml(config: &Config, settings: &Settings) -> String {
    let mut out = String::new();
    out.push_str("# zenictra configuration — ONE file (night-cybergym-3): the\n");
    out.push_str("# bubbles, the chrome, and the oxyzenQ-77ADC settings, sealed by the\n");
    out.push_str("# hash-sha256 line at the bottom (night-cybergym-4: sha256, the\n");
    out.push_str("# owner's simpler-and-faster law, the key explicit). The seal\n");
    out.push_str("# covers EVERY byte above it — hand edits are legal only while\n");
    out.push_str("# zenictra is off; a load that does not verify refuses to run;\n");
    out.push_str("# `zenictra config-setup-new` plants a fresh one. NOTE: sha256sum\n");
    out.push_str("# of the WHOLE file will not match the seal BY DESIGN — a line\n");
    out.push_str("# cannot hash itself; verify the bytes ABOVE the seal line.\n\n");
    out.push_str("[global]\n");
    // The legacy trio, mirrored from the live settings: one truth,
    // one mirror, never two numbers for one knob.
    out.push_str(&format!("opacity = {}\n", fmt_opacity(settings.opacity)));
    out.push_str(&format!(
        "gradient_start = \"{}\"\n",
        settings.color.to_hex()
    ));
    out.push_str(&format!(
        "gradient_end = \"{}\"\n",
        settings.theme.pair().1.to_hex()
    ));
    out.push_str(&format!("size_px = {}\n", settings.size_px));
    // The console chrome's parked place: written only once it left
    // the reserved corner (a fresh install's file stays lean).
    if let Some((x, y)) = config.console {
        out.push_str(&format!("console_x = {x}\n"));
        out.push_str(&format!("console_y = {y}\n"));
    }
    // The window's parked place (night-cybergym-3, the
    // drag-by-header law): the same lean law — the center is the
    // silent default.
    if let Some((x, y)) = config.window {
        out.push_str(&format!("window_x = {x}\n"));
        out.push_str(&format!("window_y = {y}\n"));
    }
    out.push_str(&crate::config::bubbles_body(config));
    out.push('\n');
    out.push_str(&settings.settings_body());
    // The seal: over every byte above this line's own start.
    let hash = sha256(out.as_bytes());
    out.push_str(&format!("hash-sha256 = \"{}\"\n", to_hex64(&hash)));
    out
}

/// The unified save at an explicit path: validate BOTH halves, write
/// atomically (0600), then READ THE FILE BACK and verify the seal —
/// the settings that run are the settings that verified on the
/// disk, not the ones in memory (the OPSEC law's read-back, widened
/// to the whole estate).
pub fn save_unified_at(
    path: &Path,
    config: &Config,
    settings: &Settings,
) -> Result<(), SettingsError> {
    config
        .validate()
        .map_err(|e| SettingsError::Validate(e.to_string()))?;
    settings.validate()?;
    let text = unified_toml(config, settings);
    atomic_write(path, &text, 0o600)
        .map_err(|e| SettingsError::Write(format!("{}: {e}", path.display())))?;
    let back = read_settings_file(path).map_err(|e| {
        SettingsError::Write(format!("{}: the read-back failed: {e}", path.display()))
    })?;
    Settings::parse(&back, path).map_err(|e| match e {
        tampered @ SettingsError::Tampered { .. } => SettingsError::Write(format!(
            "{}: the read-back did not verify: {tampered}",
            path.display()
        )),
        other => other,
    })?;
    Ok(())
}

/// The unified save to the config's own path (the player's every
/// persist lane — a bubble drop, a sheet change, an add, a remove —
/// rides this one writer).
pub fn save_unified(config: &Config, settings: &Settings) -> Result<(), SettingsError> {
    let path = Config::path().map_err(|e| SettingsError::Path(e.to_string()))?;
    save_unified_at(&path, config, settings)
}

/// The `zenictra config-setup-new` verb's core: plant a fresh ONE
/// file (night-cybergym-3) — the default settings AND the default
/// layout, sealed together. A HEALTHY existing file refuses
/// (accidental overwrite protection — deleting a good estate by
/// reflex is the mistake the refusal names); a tampered, broken, or
/// missing file is exactly the state the fresh plant fixes. The
/// fresh plant is a FULL reset: a file that does not verify cannot
/// have its bubbles trusted either — the seal is the whole file's
/// now, and the reset is whole with it.
pub fn plant_fresh() -> Result<PathBuf, SettingsError> {
    let path = Config::path().map_err(|e| SettingsError::Path(e.to_string()))?;
    let fresh_settings = Settings::default();
    let fresh_config = Config::default_config();
    let verdict = match read_settings_file(&path) {
        // A readable file: healthy refuses, broken plants.
        Ok(text) => match Settings::parse(&text, &path).and_then(|s| s.validate()) {
            Ok(()) => Err(format!(
                "the current settings file is healthy — delete {} by hand first if \
                 you mean to replace it",
                path.display()
            )),
            Err(e) => {
                eprintln!("zenictra: {e} — planting the fresh estate");
                Ok(())
            }
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => {
            eprintln!(
                "zenictra: {} is unreadable ({e}) — planting the fresh estate",
                path.display()
            );
            Ok(())
        }
    };
    match verdict {
        Err(refusal) => {
            eprintln!("zenictra: {refusal}");
            Err(SettingsError::Validate(refusal))
        }
        Ok(()) => {
            save_unified_at(&path, &fresh_config, &fresh_settings)?;
            Ok(path)
        }
    }
}

/// The read-only arming (the OPSEC posture): chmod 0444 the ONE
/// config file (night-cybergym-3 — the bubbles and the settings
/// ride the same zenictra.toml, so one fence covers the whole
/// estate) — while the player lives, the config plane is read-only
/// for every user (root can force past a chmod; the hash is the
/// detector, this is the fence). Best-effort by design: a mode the
/// filesystem refuses (a read-only mount, a foreign-owned file the
/// load already refused) prints and plays on.
pub fn arm_readonly() {
    if let Ok(path) = Config::path() {
        set_mode(&path, 0o444);
    }
}

/// The disarm (the player's exit lane): restore 0600 so the owner
/// can hand-edit with zenictra off — the law's own lane.
pub fn disarm_readonly() {
    if let Ok(path) = Config::path() {
        set_mode(&path, 0o600);
    }
}

/// One chmod, honestly reported on failure.
fn set_mode(path: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    match std::fs::metadata(path) {
        Ok(md) => {
            let mut perms = md.permissions();
            perms.set_mode(mode);
            if let Err(e) = std::fs::set_permissions(path, perms) {
                eprintln!(
                    "zenictra: could not set mode {mode:o} on {} ({e}) — the hash \
                     verification stays the tamper detector",
                    path.display()
                );
            }
        }
        Err(_) => {
            // A file that does not exist is not armed; the plant or
            // the first run owns it.
        }
    }
}

/// Close the pending [[sessions]] entry (both name and layout are
/// required — half a session is an honest mistake, refused).
fn close_pending_session(
    pending: &mut PendingSession,
    sessions: &mut Vec<Session>,
    line: usize,
) -> Result<(), SettingsError> {
    let Some(name) = pending.name.take() else {
        *pending = PendingSession::default();
        return Ok(());
    };
    let Some(layout) = pending.layout.take() else {
        return Err(err(
            line,
            &format!("session {name:?} carries no layout — both `name` and `layout` are required"),
        ));
    };
    sessions.push(Session {
        name,
        layout,
        theme: pending.theme.take(),
        style: pending.style.take(),
        engine: pending.engine.take(),
        opening: pending.opening.take(),
        motion: pending.motion.take(),
    });
    Ok(())
}

/// A session's parse accumulator — the pending lanes the
/// `[[sessions]]` block feeds before the next header closes it.
#[derive(Default)]
struct PendingSession {
    name: Option<String>,
    layout: Option<Vec<Bubble>>,
    theme: Option<AdcTheme>,
    style: Option<AdcStyle>,
    engine: Option<AdcEngine>,
    opening: Option<AdcOpening>,
    motion: Option<AdcMotion>,
}

/// `key = "value"` / `key = value` splitter (no escapes — the values
/// are plain words and hex).
fn split_assignment(line: &str) -> Option<(String, String)> {
    let eq = line.find('=')?;
    let key = line[..eq].trim().to_string();
    let value = line[eq + 1..].trim().to_string();
    if key.is_empty() {
        return None;
    }
    Some((key, value))
}

/// The comment stripper (a `#` outside a quoted value ends the line).
fn strip_comment(raw: &str) -> &str {
    let mut in_quotes = false;
    for (i, c) in raw.char_indices() {
        match c {
            '"' => in_quotes = !in_quotes,
            '#' if !in_quotes => return &raw[..i],
            _ => {}
        }
    }
    raw
}

/// The opacity's stable file form (always one decimal place — the
/// bytes are deterministic for the same value).
fn fmt_opacity(v: f64) -> String {
    format!("{v:.1}")
}

/// The read lane: the same path-security read the bubble config
/// carries (owner-checked, size-capped — a shared helper would be
/// its own refactor; the settings file is capped tighter: 128 KiB
/// covers the FULL legal estate — fifty sessions of fifty bubbles
/// with every look lane ridden along — with headroom. The 64 KiB
/// era died with the 50-slot law (night-cybercryo-3): a full
/// 50x50 estate serializes to ~68 KiB, so the old cap would refuse
/// the very file the law allows the owner to save).
const SETTINGS_FILE_MAX_BYTES: u64 = 128 << 10;

fn read_settings_file(path: &Path) -> std::io::Result<String> {
    if let Ok(md) = std::fs::metadata(path) {
        use std::os::unix::fs::MetadataExt;
        let euid = nix::unistd::geteuid().as_raw();
        if md.uid() != euid {
            return Err(std::io::Error::other(format!(
                "owned by uid {} — this process runs as {euid}; a settings file \
                 someone else owns is a planted file",
                md.uid()
            )));
        }
        if md.mode() & 0o022 != 0 {
            return Err(std::io::Error::other(
                "group- or world-writable — chmod the file down (go-w)",
            ));
        }
    }
    let file = std::fs::File::open(path)?;
    let mut buf = String::new();
    {
        use std::io::Read;
        file.take(SETTINGS_FILE_MAX_BYTES + 1)
            .read_to_string(&mut buf)?;
    }
    if buf.len() as u64 > SETTINGS_FILE_MAX_BYTES {
        return Err(std::io::Error::other(
            "the settings file exceeds the 64 KiB cap",
        ));
    }
    Ok(buf)
}

/// Parse 128 hex chars into 64 bytes.
fn hex128(text: &str) -> Option<[u8; 64]> {
    if text.len() != 128 || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let mut out = [0u8; 64];
    for (i, byte) in out.iter_mut().enumerate() {
        let hi = (text.as_bytes()[i * 2] as char).to_digit(16)? as u8;
        let lo = (text.as_bytes()[i * 2 + 1] as char).to_digit(16)? as u8;
        *byte = (hi << 4) | lo;
    }
    Some(out)
}

/// 64 lowercase hex chars into 32 bytes (the sha256 seal's own
/// width — a wrong-length digest is not a digest at all).
fn hex64(text: &str) -> Option<[u8; 32]> {
    if text.len() != 64 || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, byte) in out.iter_mut().enumerate() {
        let hi = (text.as_bytes()[i * 2] as char).to_digit(16)? as u8;
        let lo = (text.as_bytes()[i * 2 + 1] as char).to_digit(16)? as u8;
        *byte = (hi << 4) | lo;
    }
    Some(out)
}

/// 32 bytes into 64 lowercase hex chars.
fn to_hex64(bytes: &[u8; 32]) -> String {
    let mut out = String::with_capacity(64);
    for b in bytes {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

// ── SHA-512 (the house-rolled hash, no crate) ────────────────────────
//
// The standard FIPS 180-4 construction, pure Rust, no unsafe: the
// 80-round compression over 1024-bit blocks with the message
// schedule and the Ch/Maj combiners. The unit pins hold it against
// coreutils sha512sum's own answers ("" and "abc" and a multi-block
// payload) — a wrong constant fails the pin, not a user.

/// SHA-512 of the bytes (the 64-byte digest).
pub(crate) fn sha512(data: &[u8]) -> [u8; 64] {
    const K: [u64; 80] = [
        0x428a2f98d728ae22,
        0x7137449123ef65cd,
        0xb5c0fbcfec4d3b2f,
        0xe9b5dba58189dbbc,
        0x3956c25bf348b538,
        0x59f111f1b605d019,
        0x923f82a4af194f9b,
        0xab1c5ed5da6d8118,
        0xd807aa98a3030242,
        0x12835b0145706fbe,
        0x243185be4ee4b28c,
        0x550c7dc3d5ffb4e2,
        0x72be5d74f27b896f,
        0x80deb1fe3b1696b1,
        0x9bdc06a725c71235,
        0xc19bf174cf692694,
        0xe49b69c19ef14ad2,
        0xefbe4786384f25e3,
        0x0fc19dc68b8cd5b5,
        0x240ca1cc77ac9c65,
        0x2de92c6f592b0275,
        0x4a7484aa6ea6e483,
        0x5cb0a9dcbd41fbd4,
        0x76f988da831153b5,
        0x983e5152ee66dfab,
        0xa831c66d2db43210,
        0xb00327c898fb213f,
        0xbf597fc7beef0ee4,
        0xc6e00bf33da88fc2,
        0xd5a79147930aa725,
        0x06ca6351e003826f,
        0x142929670a0e6e70,
        0x27b70a8546d22ffc,
        0x2e1b21385c26c926,
        0x4d2c6dfc5ac42aed,
        0x53380d139d95b3df,
        0x650a73548baf63de,
        0x766a0abb3c77b2a8,
        0x81c2c92e47edaee6,
        0x92722c851482353b,
        0xa2bfe8a14cf10364,
        0xa81a664bbc423001,
        0xc24b8b70d0f89791,
        0xc76c51a30654be30,
        0xd192e819d6ef5218,
        0xd69906245565a910,
        0xf40e35855771202a,
        0x106aa07032bbd1b8,
        0x19a4c116b8d2d0c8,
        0x1e376c085141ab53,
        0x2748774cdf8eeb99,
        0x34b0bcb5e19b48a8,
        0x391c0cb3c5c95a63,
        0x4ed8aa4ae3418acb,
        0x5b9cca4f7763e373,
        0x682e6ff3d6b2b8a3,
        0x748f82ee5defb2fc,
        0x78a5636f43172f60,
        0x84c87814a1f0ab72,
        0x8cc702081a6439ec,
        0x90befffa23631e28,
        0xa4506cebde82bde9,
        0xbef9a3f7b2c67915,
        0xc67178f2e372532b,
        0xca273eceea26619c,
        0xd186b8c721c0c207,
        0xeada7dd6cde0eb1e,
        0xf57d4f7fee6ed178,
        0x06f067aa72176fba,
        0x0a637dc5a2c898a6,
        0x113f9804bef90dae,
        0x1b710b35131c471b,
        0x28db77f523047d84,
        0x32caab7b40c72493,
        0x3c9ebe0a15c9bebc,
        0x431d67c49c100d4c,
        0x4cc5d4becb3e42b6,
        0x597f299cfc657e2a,
        0x5fcb6fab3ad6faec,
        0x6c44198c4a475817,
    ];
    let mut h: [u64; 8] = [
        0x6a09e667f3bcc908,
        0xbb67ae8584caa73b,
        0x3c6ef372fe94f82b,
        0xa54ff53a5f1d36f1,
        0x510e527fade682d1,
        0x9b05688c2b3e6c1f,
        0x1f83d9abfb41bd6b,
        0x5be0cd19137e2179,
    ];

    // The padding: 0x80, zeros, and the 128-bit big-endian bit
    // length — the message is a multiple of 1024 bits after it.
    let bit_len = (data.len() as u128) * 8;
    let mut padded = Vec::with_capacity(data.len() + 145);
    padded.extend_from_slice(data);
    padded.push(0x80);
    while padded.len() % 128 != 112 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    for block in padded.as_chunks::<128>().0 {
        let mut w = [0u64; 80];
        for (i, word) in w.iter_mut().enumerate().take(16) {
            let mut buf = [0u8; 8];
            buf.copy_from_slice(&block[i * 8..i * 8 + 8]);
            *word = u64::from_be_bytes(buf);
        }
        for i in 16..80 {
            let s0 = w[i - 15].rotate_right(1) ^ w[i - 15].rotate_right(8) ^ (w[i - 15] >> 7);
            let s1 = w[i - 2].rotate_right(19) ^ w[i - 2].rotate_right(61) ^ (w[i - 2] >> 6);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..80 {
            let s1 = e.rotate_right(14) ^ e.rotate_right(18) ^ e.rotate_right(41);
            let ch = (e & f) ^ (!e & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(28) ^ a.rotate_right(34) ^ a.rotate_right(39);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut out = [0u8; 64];
    for (i, word) in h.iter().enumerate() {
        out[i * 8..i * 8 + 8].copy_from_slice(&word.to_be_bytes());
    }
    out
}

// ── SHA-256 (the seal's own hash, night-cybergym-4) ──────────────────
//
// The same craft as the SHA-512 half above, sized for the seal the
// owner asked for: "I want to switch from sha512 to sha256 to keep
// it simple and fast; and in the config it must explicitly say
// hash-sha256 = — not just a bare hash =" — the standard FIPS
// 180-4 construction, pure Rust, no unsafe, the 64-round
// compression over 512-bit blocks. The unit pins hold it against
// coreutils sha256sum's own answers ("" and "abc" and a multi-block
// payload) — a wrong constant fails the pin, not a user.

/// SHA-256 of the bytes (the 32-byte digest).
pub(crate) fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];

    // The padding: 0x80, zeros, and the 64-bit big-endian bit length
    // — the message is a multiple of 512 bits after it.
    let bit_len = (data.len() as u64) * 8;
    let mut padded = Vec::with_capacity(data.len() + 72);
    padded.extend_from_slice(data);
    padded.push(0x80);
    while padded.len() % 64 != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    for block in padded.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for (i, word) in w.iter_mut().enumerate().take(16) {
            let mut buf = [0u8; 4];
            buf.copy_from_slice(&block[i * 4..i * 4 + 4]);
            *word = u32::from_be_bytes(buf);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut out = [0u8; 32];
    for (i, word) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

#[cfg(test)]
#[path = "../../test/settings_tests.rs"]
mod tests;
