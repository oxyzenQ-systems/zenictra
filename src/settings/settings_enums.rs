// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The look-lane vocabulary (night-cybercryo-3, the 600-LOC split): the five whole-look enums and their parse/spell lanes moved whole from settings/mod.rs — opening, motion, style, theme, engine — plus the canvas grammar. One concern one file: mod.rs owns the types, this file owns the look words.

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
    /// owner's "laser yang turun dari atas center screen sampai
    /// bawah", and only once it has landed does `oxyzenQ-systems`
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
    /// the three). The RETIRED spellings are tolerated on load (the
    /// migration law the bubble modes ride: `o-flash` is the
    /// pre-night-cybercryo-1 spelling and `brand-flash` the
    /// pre-night-cybergym-14 one — a sealed file that carries either
    /// must LOAD as the same opening, not refuse to run; the next
    /// save writes the current spelling clean).
    pub fn parse(text: &str) -> Result<Self, String> {
        match text {
            "oQs" | "o-flash" | "brand-flash" => Ok(AdcOpening::OQs),
            "oqs-laser" => Ok(AdcOpening::OQsLaser),
            "blackhole-birth" => Ok(AdcOpening::BlackholeBirth),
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
/// theme colors the bubbles, and since night-cafe-1 it tints the
/// window's AMBIENT light too (the backdrop's ink is the live color
/// at 30% luminance); the window's body, header and footer stay the
/// pure black the law carved, so the ink never conflicts.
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
    /// The latency lane's own color (the nanosecond heritage): the
    /// red of a REAL laser, measured (night-cafe-8, the owner's word:
    /// "the color should be a real laser's red, 99% identical,
    /// measured") — the He-Ne line, 632.8 nm, through the CIE 1931
    /// 2-degree observer and the sRGB gamut's edge on the white ->
    /// line ray: #FF0048, the hue whole (its dominant wavelength
    /// 633 nm against the line's 632.8) and the most chroma the
    /// gamut carries along that ray (an excitation purity of 68.8%
    /// against the pure line's 100%). The neon green it wore until
    /// night-cafe-8 was a design, not a laser; the deep red housing
    /// is the line's own hue at true dark. `laser` on the file since
    /// night-cybermaster-5 (the owner's shorter word; the pair's
    /// bytes are untouched) — the retired `laser-nanoseconds`
    /// spelling loads as this same pair.
    Laser,
    /// The agent's first design: the mariana — the ledger's own
    /// depth rule, deep-ocean steel fading to the trench black.
    Mariana,
    /// The zyntralium port (night-cybergym-7, the owner's ask: bring
    /// zyntralium's theme family into zenictra): the deep woodland —
    /// leaf-green brand #7CB342 (Material Design's Light Green 600,
    /// byte-identical — night-cafe-8 measured) over the forest
    /// floor dark, muted where the aurora glows.
    Forest,
    /// The zyntralium port: the near-mono industrial — silver brand
    /// #D6D6D6 over near-black #0A0A0A, the one mono seat the
    /// estate never had (the port's own identity: minimal accents,
    /// the silver walking into the works).
    Carbon,
    /// The real aurora borealis, measured (night-cafe-8, the owner's
    /// word: "the colors must match the real aurora borealis, 99%
    /// identical and measured from the source"): the display's own
    /// light is spectral — the green line is atomic oxygen's 557.7
    /// nm, the violet fringe the N2+ band at 427.8 nm — and each
    /// is taken through the CIE 1931 2-degree observer to the sRGB
    /// gamut's edge on the white -> line ray. The start is the green
    /// line, #92FF00 (dominant wavelength 558 nm against 557.7;
    /// purity 75.8% of the pure line); the end is the violet
    /// fringe's own hue at the dark-end law's true dark, #20112D —
    /// the green walking down into the violet, the display's own
    /// shape.
    AuroraBorealis,
    /// codename-storm (night-cafe-8's ask, revised at night-cafe-9
    /// on the owner's word — "codename-storm is still gold, it
    /// should be cyber storm violet purple"): the storm violet of
    /// the W3C CSS Color Module, #9400D3 (a named color IS its own
    /// measurement), walking into its own hue at true dark, #24122B
    /// — the whole pair one violet family, the storm's own. The
    /// first landing read the ask's "golden x storm violet" as a
    /// gold start and carried #FFD700; the revision retires the
    /// gold: the start is the storm violet itself, the end the
    /// darkviolet hue it always walked into. The estate's oQs
    /// purple (#A855F7) stands measured beside it (oklab dE 0.118,
    /// above the row's smallest gap, byte-distinct).
    CodenameStorm,
    /// The Tron: Legacy lightbike's neon WHITE, measured
    /// (night-cafe-8's second landing, the owner's ask: "tron-legacy
    /// lightbike, two neon color variants, white and blue"): the
    /// film's own light measured from a fetched corpus of Tron:
    /// Legacy stills and official art (the corpus, the selection
    /// law and the pooled medians in `scripts/dev/theme_colors.py`
    /// — 7,684 glow pixels, value >= 0.82, saturation <= 0.14,
    /// HSL lightness 0.94-0.985: the white LIGHT at its brightest
    /// honest band, never the blown bloom and never a grey body).
    /// The start #F6F6F4 is that glow's pooled median — the film's
    /// whites read neutral (the corpus's warmth is the JPG's, the
    /// instrument prints it); the end is the glow's own hue at the
    /// dark-end law's true dark, #22221C — the grid's night. The
    /// estate's carbon silver (#D6D6D6) stands measured beside it
    /// (oklab dE 0.097, the row's smallest gap, stated): the muted
    /// metal and the white light.
    TronLegacyWhite,
    /// The Tron: Legacy lightbike's ribbon BLUE, measured (the
    /// owner's ask, the same night): the light ribbon's own color —
    /// the corpus's ribbon BODY pooled median (value >= 0.60,
    /// saturation >= 0.55, HSL lightness <= 0.85 so the bloom's
    /// near-whites never poison the pool, the cyan-blue family):
    /// 1,383,193 pixels read #00AEDB, HSL(192, 100, 43), the hue
    /// deciles 162-204 centered under it. The end is the ribbon's
    /// hue at the dark-end law's true dark, #11272D (15.5:1 under
    /// the white ink). The estate's z-cyber-blade cyan (#00C8FF, a
    /// design) stands measured beside it (oklab dE 0.080, the
    /// row's smallest gap, stated): the film's ribbon and the
    /// estate's blade read as two seats on the same family — every
    /// pair stays byte-distinct (the settings pin).
    TronLegacyBlue,
}

impl AdcTheme {
    /// The file spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            AdcTheme::Spaceship => "spaceship",
            AdcTheme::ZCyberBlade => "z-cyber-blade",
            AdcTheme::OQs => "oQs",
            AdcTheme::Laser => "laser",
            AdcTheme::Mariana => "mariana",
            AdcTheme::Forest => "forest",
            AdcTheme::Carbon => "carbon",
            AdcTheme::AuroraBorealis => "aurora-borealis",
            AdcTheme::CodenameStorm => "codename-storm",
            AdcTheme::TronLegacyWhite => "tron-legacy-white",
            AdcTheme::TronLegacyBlue => "tron-legacy-blue",
        }
    }

    /// Parse the file spelling (unknown words refused, the fix
    /// names the eleven). The retired `neon-purple` spelling loads as
    /// the default pair it always named (night-cybercryo-1, the
    /// rebrand's own migration law: a sealed file never bricks), the
    /// retired `laser-nanoseconds` spelling as the laser pair it
    /// always named (night-cybermaster-5, the same law for a
    /// renamed theme), and so do the four themes night-cafe-8
    /// retired on the owner's word (terminal-amber, atomic, cafe,
    /// depth-sea) — a file that names a retired theme still boots,
    /// on the default pair.
    pub fn parse(text: &str) -> Result<Self, String> {
        match text {
            "spaceship" => Ok(AdcTheme::Spaceship),
            "z-cyber-blade" => Ok(AdcTheme::ZCyberBlade),
            "oQs" | "neon-purple" => Ok(AdcTheme::OQs),
            "laser" | "laser-nanoseconds" => Ok(AdcTheme::Laser),
            "mariana" => Ok(AdcTheme::Mariana),
            "forest" => Ok(AdcTheme::Forest),
            "carbon" => Ok(AdcTheme::Carbon),
            "aurora-borealis" => Ok(AdcTheme::AuroraBorealis),
            "codename-storm" => Ok(AdcTheme::CodenameStorm),
            "tron-legacy-white" => Ok(AdcTheme::TronLegacyWhite),
            "tron-legacy-blue" => Ok(AdcTheme::TronLegacyBlue),
            // The retired spellings (night-cafe-8): the default pair.
            "terminal-amber" | "atomic" | "cafe" | "depth-sea" => Ok(AdcTheme::OQs),
            _ => Err(format!(
                "`{text}` — a theme is oQs | spaceship | z-cyber-blade | \
                 laser | mariana | forest | carbon | \
                 aurora-borealis | codename-storm | tron-legacy-white | \
                 tron-legacy-blue"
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
            // The He-Ne line measured (night-cafe-8): 632.8 nm to the
            // gamut's edge, and its hue at true dark.
            AdcTheme::Laser => (hex("#ff0048"), hex("#2d1118")),
            AdcTheme::Mariana => (hex("#0e3a5f"), hex("#030a10")),
            // The zyntralium ports (night-cybergym-7, the owner's
            // ask): each pair walks zyntralium's own brand RGB into
            // a hue-preserving true-dark end — the dark-end law the
            // whole estate rides since cybergym-6, every port
            // measured against it before it landed (the settings
            // tests pin all eleven pairs to the law).
            AdcTheme::Forest => (hex("#7CB342"), hex("#1F2C11")),
            AdcTheme::Carbon => (hex("#D6D6D6"), hex("#0A0A0A")),
            // The measured pair (night-cafe-8): the aurora's own
            // green line and its violet fringe at true dark.
            AdcTheme::AuroraBorealis => (hex("#92FF00"), hex("#20112D")),
            // The storm violet (night-cafe-9's revision): CSS
            // darkviolet into its own hue at true dark — the pair
            // the first landing walked gold into, retired on the
            // owner's word.
            AdcTheme::CodenameStorm => (hex("#9400D3"), hex("#24122B")),
            // The Tron: Legacy pair (night-cafe-8's second landing):
            // the measured film light — the white glow into the
            // grid's night, the ribbon blue into its own hue at
            // true dark (the corpus in scripts/dev/theme_colors.py).
            AdcTheme::TronLegacyWhite => (hex("#F6F6F4"), hex("#22221C")),
            AdcTheme::TronLegacyBlue => (hex("#00AEDB"), hex("#11272D")),
        }
    }

    /// The theme whose pair START is the live color — the honest
    /// verdict the theme row's `[active]` mark rides
    /// (night-kafein-1, the owner's catch: a custom grey set
    /// through the color lane left `oQs [active]` standing on a
    /// look that was no longer oQs). A theme is active exactly
    /// while the live gradient start IS its own start — the click
    /// on a theme cell sets the color to the pair's start, a
    /// custom color or a saved slot moves the color off it, and
    /// the mark follows the LIVE estate, never the last saved
    /// word. None = a custom color stands (no theme owns it).
    pub fn for_color(color: crate::config::Rgb) -> Option<Self> {
        Self::ALL.into_iter().find(|theme| theme.pair().0 == color)
    }

    /// Every theme, declaration order (the window's row order):
    /// the estate's own five, the two zyntralium ports the owner
    /// kept (forest, carbon), night-cafe-8's two measured themes
    /// (aurora-borealis, codename-storm), and the Tron: Legacy
    /// lightbike's two measured variants (tron-legacy-white,
    /// tron-legacy-blue). The four the owner retired on the
    /// night's word (terminal-amber, atomic, cafe, depth-sea) load
    /// as the default pair — the parse's migration law.
    pub const ALL: [AdcTheme; 11] = [
        AdcTheme::Spaceship,
        AdcTheme::ZCyberBlade,
        AdcTheme::OQs,
        AdcTheme::Laser,
        AdcTheme::Mariana,
        AdcTheme::Forest,
        AdcTheme::Carbon,
        AdcTheme::AuroraBorealis,
        AdcTheme::CodenameStorm,
        AdcTheme::TronLegacyWhite,
        AdcTheme::TronLegacyBlue,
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
