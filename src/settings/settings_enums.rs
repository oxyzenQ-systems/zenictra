// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The look-lane vocabulary (night-cybercryo-3, the 600-LOC split): the whole-look enums and their parse/spell lanes moved whole from settings/mod.rs — opening, motion, style, engine — plus the canvas grammar. One concern one file: mod.rs owns the types, this file owns the look words. The theme vocabulary lives in its own file since night-cybermaster-6 (the 600-LOC law): `settings_theme.rs`.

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
    /// The oQs laser (night-cybercryo-21, the owner's new opening):
    /// the oQs word's own ramp, led by a beam — a dim violet neon
    /// line drops from the canvas's top-center to its bottom, the
    /// owner's "a laser that drops from the top of the screen's
    /// center to the bottom", and only once it has landed does `oxyzenQ-systems`
    /// flash in exactly as the oQs opening paints it. A bounded
    /// one-shot; any input skips to the world.
    OQsLaser,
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
            AdcOpening::OQsLaser => "oqs-laser",
            AdcOpening::BlackholeBirth => "blackhole-birth",
        }
    }

    /// Parse the file spelling (unknown words refused, the fix names
    /// the three). The RETIRED spellings REFUSE with the canonical
    /// word named (night-cybermaster-6, the LTS close: the
    /// load-any-old-word lane is gone — `o-flash` is the
    /// pre-night-cybercryo-1 spelling and `brand-flash` the
    /// pre-night-cybergym-14 one; a file that still carries either
    /// is told the one word to write instead, never silently
    /// booted on a name the window would never show).
    pub fn parse(text: &str) -> Result<Self, String> {
        match text {
            "oQs" => Ok(AdcOpening::OQs),
            "oqs-laser" => Ok(AdcOpening::OQsLaser),
            "blackhole-birth" => Ok(AdcOpening::BlackholeBirth),
            "o-flash" | "brand-flash" => Err(format!(
                "`{text}` is a retired opening spelling — the opening is named \
                 `oQs`; edit the file"
            )),
            _ => Err(format!(
                "`{text}` — an opening is oQs | oqs-laser | blackhole-birth"
            )),
        }
    }

    /// All three, the sheet row's own order (the oQs first — the
    /// default — then its laser-led twin, then the heritage birth).
    pub const ALL: [AdcOpening; 3] = [
        AdcOpening::OQs,
        AdcOpening::OQsLaser,
        AdcOpening::BlackholeBirth,
    ];

    /// The landing banner's own words — the line the player prints
    /// exactly once when the world stands (the batteries' quiet
    /// marker). The birth keeps its historical line byte-identical;
    /// the oQs opening names itself honestly — the banner is a fact,
    /// never a stale inheritance.
    pub fn landing_line(self) -> &'static str {
        match self {
            AdcOpening::OQs => "the oQs landed — the world stands",
            AdcOpening::OQsLaser => "the oQs laser landed — the world stands",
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
    /// owner's rebrand; the retired `halo-shimmer` spelling refuses
    /// with this word named — the LTS close, night-cybermaster-6):
    /// the double-ring halo breath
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
    /// the six). The retired `halo-shimmer` spelling REFUSES with
    /// the canonical word named (night-cybermaster-6, the LTS
    /// close: the load-any-old-word lane is gone — the file is
    /// told the one word to write instead).
    pub fn parse(text: &str) -> Result<Self, String> {
        match text {
            "aurora-lift" => Ok(AdcMotion::AuroraLift),
            "ripple" => Ok(AdcMotion::Ripple),
            "pulse" => Ok(AdcMotion::Pulse),
            "comet" => Ok(AdcMotion::Comet),
            "oQs" => Ok(AdcMotion::OQs),
            "halo-shimmer" => Err(
                "`halo-shimmer` is a retired motion spelling — the motion is \
                 named `oQs`; edit the file"
                    .to_string(),
            ),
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
/// the default until night-cybercryo-1): the oQs-control's style lane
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
    /// and `cyber-45-degre` are its retired spellings and refuse
    /// with this word named — the LTS close, night-cybermaster-6).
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
    /// names the seven). The window's own display word
    /// `rounded-square` still names the rounded shape (the live UI
    /// vocabulary, never a legacy name); the cut's three older
    /// spellings (`cut`, `cut-corner-square`, `cyber-45-degre` —
    /// its names before the night-cybercryo-1 rebrand) REFUSE with
    /// the canonical word named (night-cybermaster-6, the LTS
    /// close: the load-any-old-word lane is gone — the file the
    /// owner edits by hand says what the window would show).
    pub fn parse(text: &str) -> Result<Self, String> {
        match text {
            "hexagon" => Ok(AdcStyle::Hexagon),
            "circle" => Ok(AdcStyle::Circle),
            "rounded" | "rounded-square" => Ok(AdcStyle::Rounded),
            "octagon" => Ok(AdcStyle::Octagon),
            "oQs" => Ok(AdcStyle::OQs),
            "cut" | "cut-corner-square" | "cyber-45-degre" => Err(format!(
                "`{text}` is a retired style spelling — the style is named \
                 `oQs`; edit the file"
            )),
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

/// The oQs-ZADC engine profiles (night-masterzen-2): the touch lane's
/// busy-spin budget — the tail of the precise-wait engine, the part
/// of the click schedule the scheduler's wakeup jitter cannot touch.
/// All three ride the same wire law (the click battery's 2 ms
/// touch-down-to-lift bound); the profile changes how much of that
/// budget is bought with spin (CPU) versus trusted to nanosleep.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AdcEngine {
    /// The self-calibrating posture (night-frontier-Z14, move 4):
    /// the NOMINAL law is 200 µs (the shipped default, the value
    /// the batteries pin and a session that never calibrates
    /// rides); the LIVE tail is the seat's own measured law —
    /// the boot's worst raw-wake sample plus a 50 µs margin,
    /// clamped into [50 µs, 600 µs] (src/inject/calibrate.rs).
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
