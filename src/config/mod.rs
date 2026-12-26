// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The configuration file — the bubbles, their places on screen, and
//! the look of the overlay. The ONLY persistent runtime state
//! (the project contract): the player reads it at start, the edit
//! mode writes it back on every carry drop and edit-exit settle,
//! and nothing else ever
//! persists a byte.
//!
//! ## The serde law
//!
//! The estate serializes nothing first-party, and the serde family
//! is banned by name (`deny.toml`, `scripts/gates/check-dep-bans.sh`
//! — the dependency law the README carries). This module therefore
//! parses and writes its TOML by hand: a character scanner over the
//! zenictra SUBSET of TOML — `[global]`, `[[bubbles]]`, strings,
//! integers, floats, and comments. Anything outside the subset (a
//! table this tool does not name, a value kind it does not consume,
//! an inline table, a multiline string) is refused with the line
//! number and the reason, never guessed at. The subset is the
//! contract; the contract is tiny on purpose.
//!
//! ## The file
//!
//! `$XDG_CONFIG_HOME/zenictra/zenictra.toml`, or `~/.config/...`
//! when XDG is unset — ONE file since night-cybergym-3 (the
//! owner's ask: "make the zenictra config one file"). The settings
//! store (the oxyzenQ-77ADC sheet) lives in THIS file too, as the `[zxq]`,
//! `[[colors]]`, `[[canvases]]`, and `[[sessions]]` sections under
//! a trailing SHA-256 `hash-sha256` line that seals the WHOLE file
//! (a legacy bare SHA-512 `hash` line still verifies on read; the
//! old `zen.toml` migrates in on the first load, then renames
//! itself out of the way). The settings sections are THIS parser's
//! none-of-its-business: they are accepted and skipped here, parsed
//! and verified by the settings store's own lane — one file, two
//! readers, one seal.
//!
//! A missing file is a FIRST-RUN shape: the player plants the
//! default layout (four hold bubbles, the movement square) and
//! names the path it wrote. An unparsable file is a hard refusal
//! naming the line — a half-applied config would place bubbles the
//! owner did not ask for.
//!
//! A carry drop or an edit-exit settle REGENERATES the file from the
//! in-memory state
//! (deterministic field order, one layout). Hand edits survive as
//! values, not as comments — keep personal notes in a scratch file,
//! not in this one.
//!
//! ## The path-security law (night-masterzen-4, the cosmostrix
//! reference)
//!
//! The config lives in ONE place: the user's own
//! `~/.config/zenictra/zenictra.toml` (an ABSOLUTE `XDG_CONFIG_HOME`
//! may redirect the root — a relative value is refused, it would
//! move the file and every drag-save's writes wherever the CWD
//! points). The read is size-capped (a planted multi-gigabyte file
//! never OOMs the loader), the file must be owned by the running
//! user, and it may not be group- or world-writable — a config
//! someone else owns or everyone may write is a planted config, and
//! it is refused by name. The write is ATOMIC: a temp file created
//! with O_EXCL (never written through a planted symlink), fsynced,
//! and renamed into place — a crash mid-save never leaves a
//! half-written file, and the reader on the other end sees either
//! the old config or the new one, never a torn one. The same
//! accepted residual as the reference project stands, documented
//! honestly: the checks are LEXICAL/stat-based by design, and a
//! symlink planted INSIDE the user's own config directory is not
//! chased — planting it already required write access to that
//! directory, at which point the attacker holds strictly stronger
//! primitives (the shell's own rc files).

use std::fmt;
use std::path::{Path, PathBuf};

use crate::keys::{Arrow, Key};

/// The bubble-count ceiling (the owner's law, night-masterzen-2: at
/// most 50 bubbles). Since night-cybergym-3 the number is not a
/// coincidence: it is EXACTLY the size of the 50-key domain (26
/// letters + 10 digits + 10 no-shift symbols + 4 arrows — see
/// [`crate::keys::DOMAIN_SIZE`]), so every bubble owns its own key
/// with none left over. The keys tests pin the equality.
pub const MAX_BUBBLES: usize = 50;

/// The inject a freshly bound key carries (night-cybergym-3, the
/// arrow lane's own law): an ARROW key's bubble injects that arrow —
/// "an arrow bubble is the arrow button", the icon and the function
/// both real; a character key's bubble is a pointer bubble (the
/// touch at its center). The add lane and the arrow retarget lane
/// share this one default.
pub fn default_inject_for(key: Key) -> BubbleInject {
    match key {
        Key::Arrow(arrow) => inject_for_arrow(arrow),
        Key::Char(_) => BubbleInject::Pointer,
    }
}

/// The inject an arrow names (the [`Arrow`] to [`BubbleInject`]
/// bridge — two enums, one semantics: the key table stays pure
/// (crate-import-free, the fuzz include law), so the inject side
/// owns the translation).
pub fn inject_for_arrow(arrow: Arrow) -> BubbleInject {
    match arrow {
        Arrow::Up => BubbleInject::ArrowUp,
        Arrow::Down => BubbleInject::ArrowDown,
        Arrow::Left => BubbleInject::ArrowLeft,
        Arrow::Right => BubbleInject::ArrowRight,
    }
}

/// The bubble edge-length floor, pixels (the owner's spec).
pub const MIN_SIZE_PX: i32 = 12;

/// The bubble edge-length ceiling, pixels (the owner's spec).
pub const MAX_SIZE_PX: i32 = 64;

/// The opacity floor (night-cybergym-4, the owner's spec: 0.3 —
/// below it the overlay is hard to see). The `[global]` mirror and
/// the `[zxq]` truth carry ONE band: this equals
/// [`crate::settings::OPACITY_FLOOR`], and the tests pin the two
/// against each other so they cannot drift (the keys/filter law's
/// own discipline).
pub const MIN_OPACITY: f64 = 0.3;

/// The brand purple, hex (the default gradient start — the owner's
/// spec).
pub const DEFAULT_GRADIENT_START: &str = "#a855f7";

/// The deep slate, hex (the default gradient end — night-cybergym-6,
/// oQs DEEP, the owner's pick: the brand purple's own hue held at
/// true dark, the white letter ink riding 16.4:1 over it; the retired
/// grey #808080 carried the estate's lowest ink contrast, 3.95:1
/// under the WCAG AA body-text bar).
pub const DEFAULT_GRADIENT_END: &str = "#281838";

/// The default opacity (the owner's spec: 0.8).
pub const DEFAULT_OPACITY: f64 = 0.8;

/// The default bubble size, pixels (inside the 12..=64 band).
pub const DEFAULT_SIZE_PX: i32 = 48;

/// One parsed color: the `#rrggbb` text becomes three channels once,
/// at validation, so the renderer never parses hex on a hot path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    /// Parse `#rrggbb` (case-insensitive on the hex digits; the `#`
    /// is required — a bare `a855f7` is refused, the format is the
    /// contract).
    pub fn parse(text: &str) -> Result<Self, String> {
        let Some(hex) = text.strip_prefix('#') else {
            return Err(format!(
                "`{text}` — a color is `#rrggbb`, the `#` is required"
            ));
        };
        if hex.len() != 6 {
            return Err(format!(
                "`{text}` — a color is exactly six hex digits after the `#`"
            ));
        }
        let bytes = hex.as_bytes();
        let mut channels = [0u8; 3];
        for (slot, channel) in channels.iter_mut().enumerate() {
            let hi = hex_digit(bytes[slot * 2])?;
            let lo = hex_digit(bytes[slot * 2 + 1])?;
            *channel = hi * 16 + lo;
        }
        Ok(Self {
            r: channels[0],
            g: channels[1],
            b: channels[2],
        })
    }

    /// The canonical `#rrggbb` spelling (lowercase) — what the
    /// writer emits, so a parsed-then-written file keeps its shape.
    pub fn to_hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }

    /// A linear blend toward `other` by `t` in 0.0..=1.0 — the
    /// gradient walk and the pressed-state brightening both ride
    /// this. Integer-safe: rounding, no channel wrap.
    pub fn lerp(self, other: Self, t: f64) -> Self {
        let t = t.clamp(0.0, 1.0);
        let mix = |a: u8, b: u8| -> u8 {
            let v = f64::from(a) + (f64::from(b) - f64::from(a)) * t;
            v.round().clamp(0.0, 255.0) as u8
        };
        Self {
            r: mix(self.r, other.r),
            g: mix(self.g, other.g),
            b: mix(self.b, other.b),
        }
    }
}

/// One hex digit (ASCII only — TOML hex escapes do not exist here).
fn hex_digit(byte: u8) -> Result<u8, String> {
    match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        b'A'..=b'F' => Ok(byte - b'A' + 10),
        _ => Err(format!("`{}` is not a hex digit", byte as char)),
    }
}

/// (night-cybergym-3) The bubble MODE is retired: `hold` was always
/// the modern lane — the key holds the touch down, realtime, one
/// finger per bubble — while `tap` was the single-touch virtual
/// click schedule the multitouch architecture made obsolete (the
/// owner tested both, kept hold, and asked the stale one gone). The
/// file key `mode` is still ACCEPTED by the parser (old configs
/// keep running) and IGNORED with a load-time warning; the writer
/// no longer emits it.
/// What a key press injects at the bubble (night-masterzen-1). The
/// original lane is the pointer click; the arrow bubbles inject real
/// KEY_UP/DOWN/LEFT/RIGHT events instead — a hold arrow bubble
/// holds the arrow down while its key is held, which is how an FPS
/// character walks without touching the mouse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BubbleInject {
    /// The click at the bubble's coordinates (the default; a bubble
    /// without an `inject` line is a pointer bubble).
    Pointer,
    /// Inject KEY_UP.
    ArrowUp,
    /// Inject KEY_DOWN.
    ArrowDown,
    /// Inject KEY_LEFT.
    ArrowLeft,
    /// Inject KEY_RIGHT.
    ArrowRight,
}

impl BubbleInject {
    /// The file spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            BubbleInject::Pointer => "pointer",
            BubbleInject::ArrowUp => "up",
            BubbleInject::ArrowDown => "down",
            BubbleInject::ArrowLeft => "left",
            BubbleInject::ArrowRight => "right",
        }
    }

    /// True for the four arrow spellings (the renderer and the
    /// player's inject lane branch on this).
    pub fn is_arrow(self) -> bool {
        !matches!(self, BubbleInject::Pointer)
    }

    /// Parse the file spelling. Unknown words are refused with the
    /// five legal spellings named.
    pub fn parse(text: &str) -> Result<Self, String> {
        match text {
            "pointer" => Ok(BubbleInject::Pointer),
            "up" => Ok(BubbleInject::ArrowUp),
            "down" => Ok(BubbleInject::ArrowDown),
            "left" => Ok(BubbleInject::ArrowLeft),
            "right" => Ok(BubbleInject::ArrowRight),
            _ => Err(format!(
                "`{text}` — a bubble injects \"pointer\", \"up\", \"down\", \"left\" or \
                 \"right\""
            )),
        }
    }
}

impl fmt::Display for BubbleInject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The `[global]` table — the look every bubble shares.
#[derive(Debug, Clone, PartialEq)]
pub struct GlobalStyle {
    /// The whole-bubble alpha, 0.3..=1.0 (see [`MIN_OPACITY`]).
    pub opacity: f64,
    /// The gradient's top color (the brand purple by default).
    pub gradient_start: Rgb,
    /// The gradient's bottom color (the grey by default).
    pub gradient_end: Rgb,
    /// The bubble edge length, `12..=64` pixels.
    pub size_px: i32,
}

/// One `[[bubbles]]` entry: a physical key bound to a place on
/// screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bubble {
    /// The physical key — one of the 50-key domain (a letter, a
    /// digit, a no-shift symbol, or one of the four arrows; see
    /// [`crate::keys`]). The file spelling is one character
    /// (`key = "a"`, `key = "7"`, `key = "-"`) or the arrow word
    /// (`key = "left"`); uppercase is normalized, everything else is
    /// refused with the domain named.
    pub key: Key,
    /// The bubble's left edge, output pixels (>= 0).
    pub x: i32,
    /// The bubble's top edge, output pixels (>= 0).
    pub y: i32,
    /// What the key press injects (night-masterzen-1): the pointer
    /// click, or one of the four arrow keys.
    pub inject: BubbleInject,
}

/// The whole configuration: one `[global]` table plus the bubble
/// list, in file order. `console` carries the set-master console's
/// parked place (night-masterzen-3: the console is movable
/// chrome — dragged in the edit mode, persisted here like any
/// bubble's drop); `None` means the file never placed it and the
/// scene parks it in the reserved top-right corner. `window`
/// carries the set-master WINDOW's parked place (night-cybergym-3,
/// the drag-by-header law — the grip row parks it, the same
/// one-save lane); `None` means the window stands at the canvas's
/// center.
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub global: GlobalStyle,
    pub bubbles: Vec<Bubble>,
    pub console: Option<(i32, i32)>,
    pub window: Option<(i32, i32)>,
    /// night-cybergym-3: how many retired `mode` lines the loaded
    /// file still carries — the load lane's warning fuel (the
    /// writer never emits the line; the field is never serialized).
    pub retired_mode_lines: usize,
}

/// Every classified failure of the config lane. A parse refusal
/// names the line; a validation refusal names the value and the fix.
#[derive(Debug)]
pub enum ConfigError {
    /// The file exists but could not be read.
    Read { path: PathBuf, detail: String },
    /// The file could not be parsed (the zenictra TOML subset).
    Parse { line: usize, detail: String },
    /// The file parsed but names an impossible configuration.
    Validate(String),
    /// The file could not be written back (carry save, first-run
    /// plant).
    Write(String),
    /// No home directory is knowable — the config path cannot be
    /// built.
    NoHome,
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::Read { path, detail } => {
                write!(f, "cannot read {}: {detail}", path.display())
            }
            ConfigError::Parse { line, detail } => {
                write!(f, "{}: {detail}", ordinal(*line))
            }
            ConfigError::Validate(detail) => write!(f, "{detail}"),
            ConfigError::Write(detail) => write!(f, "cannot write the config: {detail}"),
            ConfigError::NoHome => write!(
                f,
                "no home directory is knowable (HOME unset) — the config path cannot be \
                 built"
            ),
        }
    }
}

/// The [[bubbles]] rows alone, the shared half of every writer
/// (night-cybergym-3: the drag-save's own writer and the unified
/// file's writer serialize the SAME rows — one grammar, no drift).
pub(crate) fn bubbles_body(config: &Config) -> String {
    let mut out = String::new();
    for bubble in &config.bubbles {
        out.push_str("\n[[bubbles]]\n");
        // The key's basic-string escape: a domain key may be the
        // backslash itself (`key = "\\"` is the file's honest
        // spelling of `\`), and expect_string's own unescape law
        // reads it back — the round trip holds for every domain
        // key.
        out.push_str(&format!(
            "key = \"{}\"\n",
            bubble.key.file_spelling().replace('\\', "\\\\")
        ));
        out.push_str(&format!("x = {}\n", bubble.x));
        out.push_str(&format!("y = {}\n", bubble.y));
        // The retired `mode` line is never written back
        // (night-cybergym-3): the next save migrates the file to
        // the mode-less shape — old files keep parsing, new
        // files stay clean.
        // The pointer default stays silent: old files never see a
        // new line, and the arrow lines are the only novelty.
        if bubble.inject.is_arrow() {
            out.push_str(&format!("inject = \"{}\"\n", bubble.inject.as_str()));
        }
    }
    out
}

impl std::error::Error for ConfigError {}

/// A human line reference ("line 7"), 1-based — the parse errors'
/// address.
fn ordinal(line: usize) -> String {
    format!("line {line}")
}

impl Config {
    /// Parse the zenictra TOML subset. This is the whole parser: a
    /// line scanner, a section state, and an assignment matcher —
    /// no serde, no external TOML crate, no reflection.
    pub fn parse(text: &str) -> Result<Self, ConfigError> {
        #[derive(Default, PartialEq)]
        enum Section {
            #[default]
            None,
            Global,
            Bubble,
            // night-cybergym-3, the unified file: the settings
            // store's own sections. Accepted and SKIPPED here —
            // their grammar and their hash seal are the settings
            // lane's law (a refusal here would break the one-file
            // contract); unknown tables still refuse.
            Adc,
            Colors,
            Canvases,
            Sessions,
        }

        // The [global] table: every field optional, defaults applied
        // at the end (a partial [global] is legal — the field the
        // file omits rides the default).
        let mut opacity: Option<f64> = None;
        let mut gradient_start: Option<Rgb> = None;
        let mut gradient_end: Option<Rgb> = None;
        let mut size_px: Option<i32> = None;

        // The set-master console's parked place (night-masterzen-3):
        // the console is movable chrome — one pair of keys under
        // [global]. The set-master WINDOW's parked place
        // (night-cybergym-3): the grip row parks it, the same
        // pair law. Half a pair is a refusal (an honest config
        // mistake); a missing pair is the default (the corner for
        // the console, the center for the window). No parse-time
        // bounds check: the screen size is the scene's knowledge,
        // not the file's — the scene clamps on the configure.
        let mut console_x: Option<i32> = None;
        let mut console_y: Option<i32> = None;
        let mut window_x: Option<i32> = None;
        let mut window_y: Option<i32> = None;

        // The bubble list: [[bubbles]] opens one entry; its fields
        // accumulate until the next header (or EOF) closes it.
        let mut bubbles: Vec<Bubble> = Vec::new();
        let mut pending: Option<Bubble> = None;
        let mut seen_in_pending: [bool; 3] = [false; 3]; // key, x, y
        // night-cybergym-3: every retired `mode` line the file still
        // carries — the load lane's warning fuel (old configs keep
        // running, told once what stopped mattering).
        let mut retired_mode_lines: usize = 0;
        let mut section = Section::None;

        for (index, raw) in text.lines().enumerate() {
            let line_no = index + 1;
            let line = strip_comment(raw).trim();
            if line.is_empty() {
                continue;
            }

            // A header line?
            if let Some(rest) = line.strip_prefix("[[") {
                let Some(name) = rest.strip_suffix("]]") else {
                    return Err(err(line_no, "`[[` without the closing `]]`"));
                };
                match name.trim() {
                    "bubbles" => {}
                    // The settings store's arrays (night-cybergym-3,
                    // the unified file): skipped whole.
                    "colors" => {
                        close_pending(&mut pending, &seen_in_pending, &mut bubbles, line_no)?;
                        section = Section::Colors;
                        continue;
                    }
                    "canvases" => {
                        close_pending(&mut pending, &seen_in_pending, &mut bubbles, line_no)?;
                        section = Section::Canvases;
                        continue;
                    }
                    "sessions" => {
                        close_pending(&mut pending, &seen_in_pending, &mut bubbles, line_no)?;
                        section = Section::Sessions;
                        continue;
                    }
                    other => {
                        return Err(err(
                            line_no,
                            &format!(
                                "`[[{other}]]` — the only array-of-tables this file names are \
                                 [[bubbles]], [[colors]], [[canvases]], [[sessions]]"
                            ),
                        ));
                    }
                }
                close_pending(&mut pending, &seen_in_pending, &mut bubbles, line_no)?;
                seen_in_pending = [false; 3];
                pending = Some(Bubble {
                    key: Key::Char(' '),
                    x: 0,
                    y: 0,
                    // A bubble without an `inject` line is a pointer
                    // bubble — every existing config stays valid.
                    inject: BubbleInject::Pointer,
                });
                section = Section::Bubble;
                continue;
            }
            if let Some(rest) = line.strip_prefix('[') {
                let Some(name) = rest.strip_suffix(']') else {
                    return Err(err(line_no, "`[` without the closing `]`"));
                };
                match name.trim() {
                    "global" => {}
                    // The settings store's table (night-cybergym-3,
                    // the unified file): skipped whole.
                    "zxq" => {
                        close_pending(&mut pending, &seen_in_pending, &mut bubbles, line_no)?;
                        section = Section::Adc;
                        continue;
                    }
                    other => {
                        return Err(err(
                            line_no,
                            &format!(
                                "`[{other}]` — the only tables this file names are [global]                                  and [zxq]"
                            ),
                        ));
                    }
                }
                close_pending(&mut pending, &seen_in_pending, &mut bubbles, line_no)?;
                section = Section::Global;
                continue;
            }

            // An assignment line: `bare-key = value`.
            let Some((key, value_text)) = split_assignment(line) else {
                return Err(err(
                    line_no,
                    "not a header, not `key = value` — the zenictra subset carries \
                     nothing else",
                ));
            };
            // The settings store's whole-file seal: the `hash` and
            // `hash-sha256` lines are the settings lane's law, none of
            // ours (they ride wherever the last settings section left
            // the cursor — night-cybergym-4 names the algorithm in
            // the key).
            if key == "hash" || key == "hash-sha256" {
                continue;
            }
            match section {
                // The settings store's own sections (night-cybergym-3,
                // the unified file): every assignment inside them is
                // the settings parser's grammar — skipped whole.
                Section::Adc | Section::Colors | Section::Canvases | Section::Sessions => {
                    continue;
                }
                Section::None => {
                    return Err(err(
                        line_no,
                        "an assignment before any [global] or [[bubbles]] header has no \
                         home",
                    ));
                }
                Section::Global => match key {
                    "opacity" => {
                        let v = expect_float(value_text, line_no)?;
                        opacity = Some(v);
                    }
                    "gradient_start" => {
                        let s = expect_string(value_text, line_no)?;
                        let c = Rgb::parse(&s)
                            .map_err(|e| err(line_no, &format!("gradient_start: {e}")))?;
                        gradient_start = Some(c);
                    }
                    "gradient_end" => {
                        let s = expect_string(value_text, line_no)?;
                        let c = Rgb::parse(&s)
                            .map_err(|e| err(line_no, &format!("gradient_end: {e}")))?;
                        gradient_end = Some(c);
                    }
                    "size_px" => {
                        let v = expect_int(value_text, line_no)?;
                        size_px = Some(i32::try_from(v).map_err(|_| {
                            err(line_no, "size_px does not fit in 12..=64 — absurd value")
                        })?);
                    }
                    "console_x" => {
                        let v = expect_int(value_text, line_no)?;
                        console_x = Some(i32::try_from(v).map_err(|_| {
                            err(line_no, "console_x does not fit a screen — absurd value")
                        })?);
                    }
                    "console_y" => {
                        let v = expect_int(value_text, line_no)?;
                        console_y = Some(i32::try_from(v).map_err(|_| {
                            err(line_no, "console_y does not fit a screen — absurd value")
                        })?);
                    }
                    "window_x" => {
                        let v = expect_int(value_text, line_no)?;
                        window_x = Some(i32::try_from(v).map_err(|_| {
                            err(line_no, "window_x does not fit a screen — absurd value")
                        })?);
                    }
                    "window_y" => {
                        let v = expect_int(value_text, line_no)?;
                        window_y = Some(i32::try_from(v).map_err(|_| {
                            err(line_no, "window_y does not fit a screen — absurd value")
                        })?);
                    }
                    other => {
                        return Err(err(
                            line_no,
                            &format!(
                                "`{other}` — [global] names opacity, gradient_start, \
                                 gradient_end, size_px, console_x, console_y, window_x, \
                                 window_y"
                            ),
                        ));
                    }
                },
                Section::Bubble => {
                    let Some(bubble) = pending.as_mut() else {
                        return Err(err(
                            line_no,
                            "an assignment under no [[bubbles]] header has no home",
                        ));
                    };
                    match key {
                        "key" => {
                            let s = expect_string(value_text, line_no)?;
                            // Uppercase normalizes — the OLD law,
                            // single letters only ("A" reads as
                            // "a"); a multi-char word keeps its case
                            // ("UP" never names the up arrow — the
                            // grammar's words are lowercase).
                            let normalized = if s.chars().count() == 1 {
                                s.to_lowercase()
                            } else {
                                s
                            };
                            bubble.key = Key::parse(&normalized).map_err(|e| err(line_no, &e))?;
                            seen_in_pending[0] = true;
                        }
                        "x" => {
                            let v = expect_int(value_text, line_no)?;
                            bubble.x = i32::try_from(v).map_err(|_| {
                                err(line_no, "x does not fit in a screen coordinate")
                            })?;
                            seen_in_pending[1] = true;
                        }
                        "y" => {
                            let v = expect_int(value_text, line_no)?;
                            bubble.y = i32::try_from(v).map_err(|_| {
                                err(line_no, "y does not fit in a screen coordinate")
                            })?;
                            seen_in_pending[2] = true;
                        }
                        // night-cybergym-3: `mode` is RETIRED — hold
                        // is the only behavior. The line is accepted
                        // (any spelling — "tap" and "hold" alike, so
                        // every old file keeps running) and ignored;
                        // the load lane warns once from the counter.
                        "mode" => {
                            let _ = expect_string(value_text, line_no)?;
                            retired_mode_lines += 1;
                        }
                        "inject" => {
                            // Optional by design (night-masterzen-1):
                            // no seen bit — a bubble without the line
                            // is a pointer bubble.
                            let s = expect_string(value_text, line_no)?;
                            bubble.inject =
                                BubbleInject::parse(&s).map_err(|e| err(line_no, &e))?;
                        }
                        other => {
                            return Err(err(
                                line_no,
                                &format!("`{other}` — [[bubbles]] names key, x, y, inject"),
                            ));
                        }
                    }
                }
            }
        }
        close_pending(
            &mut pending,
            &seen_in_pending,
            &mut bubbles,
            text.lines().count(),
        )?;

        let global = GlobalStyle {
            opacity: opacity.unwrap_or(DEFAULT_OPACITY),
            gradient_start: gradient_start
                .unwrap_or_else(|| expect_default_color(DEFAULT_GRADIENT_START)),
            gradient_end: gradient_end
                .unwrap_or_else(|| expect_default_color(DEFAULT_GRADIENT_END)),
            size_px: size_px.unwrap_or(DEFAULT_SIZE_PX),
        };
        let console = match (console_x, console_y) {
            (Some(x), Some(y)) => Some((x, y)),
            (None, None) => None,
            (Some(_), None) => {
                return Err(ConfigError::Validate(
                    "console_x without console_y — the console's place is a pair, give \
                     both (or neither, for the reserved corner)"
                        .to_string(),
                ));
            }
            (None, Some(_)) => {
                return Err(ConfigError::Validate(
                    "console_y without console_x — the console's place is a pair, give \
                     both (or neither, for the reserved corner)"
                        .to_string(),
                ));
            }
        };
        let window = match (window_x, window_y) {
            (Some(x), Some(y)) => Some((x, y)),
            (None, None) => None,
            (Some(_), None) => {
                return Err(ConfigError::Validate(
                    "window_x without window_y — the window's place is a pair, give \
                     both (or neither, for the center)"
                        .to_string(),
                ));
            }
            (None, Some(_)) => {
                return Err(ConfigError::Validate(
                    "window_y without window_x — the window's place is a pair, give \
                     both (or neither, for the center)"
                        .to_string(),
                ));
            }
        };
        let config = Self {
            global,
            bubbles,
            console,
            window,
            retired_mode_lines,
        };
        config.validate()?;
        Ok(config)
    }

    /// The post-parse law: the values the parser accepted are still
    /// checked against the ranges the owner named. Every refusal
    /// names the field, the value, and the band.
    pub fn validate(&self) -> Result<(), ConfigError> {
        let mut problems: Vec<String> = Vec::new();
        if !(MIN_OPACITY..=1.0).contains(&self.global.opacity) {
            problems.push(format!(
                "global.opacity = {} — the band is {MIN_OPACITY}..=1.0",
                self.global.opacity
            ));
        }
        if !(MIN_SIZE_PX..=MAX_SIZE_PX).contains(&self.global.size_px) {
            problems.push(format!(
                "global.size_px = {} — the band is {MIN_SIZE_PX}..={MAX_SIZE_PX}",
                self.global.size_px
            ));
        }
        if self.bubbles.is_empty() {
            problems.push(
                "no [[bubbles]] — a session with zero bubbles has nothing to \
                           render; add at least one"
                    .to_string(),
            );
        }
        if self.bubbles.len() > MAX_BUBBLES {
            problems.push(format!(
                "{} bubbles — the ceiling is {MAX_BUBBLES} (the owner's spec)",
                self.bubbles.len()
            ));
        }
        let mut seen = std::collections::BTreeSet::new();
        for bubble in &self.bubbles {
            // The parse lane already refused every key outside the
            // domain (Key::parse is the gate); the validate lane's
            // own check is the defensive twin — a programmatic path
            // that smuggled an impossible key fails HERE, honestly.
            // The round trip through the keycode table is the
            // membership proof.
            if crate::keys::key_for_keycode(bubble.key.keycode()) != Some(bubble.key) {
                problems.push(format!(
                    "bubble key `{}` — the key domain is a..z, 0..9, the no-shift symbols \
                     -=[]\\;',./ and the four arrows",
                    bubble.key
                ));
            }
            if !seen.insert(bubble.key) {
                problems.push(format!(
                    "bubble key `{}` appears twice — every key maps to ONE bubble",
                    bubble.key
                ));
            }
            if bubble.x < 0 {
                problems.push(format!(
                    "bubble `{}` x = {} — a screen coordinate is >= 0",
                    bubble.key, bubble.x
                ));
            }
            if bubble.y < 0 {
                problems.push(format!(
                    "bubble `{}` y = {} — a screen coordinate is >= 0",
                    bubble.key, bubble.y
                ));
            }
        }
        if problems.is_empty() {
            Ok(())
        } else {
            Err(ConfigError::Validate(problems.join("; ")))
        }
    }

    /// The deterministic TOML text — what `save` writes and what the
    /// drag-save regenerates. Field order and one blank line between
    /// tables are fixed, so a written file diffs cleanly.
    pub fn to_toml(&self) -> String {
        let mut out = String::with_capacity(256 + self.bubbles.len() * 64);
        out.push_str("# zenictra configuration — regenerated on bubble drag-save.\n");
        out.push_str("# Hand-edit freely; comments do not survive a drag-save.\n\n");
        out.push_str("[global]\n");
        out.push_str(&format!("opacity = {}\n", self.global.opacity));
        out.push_str(&format!(
            "gradient_start = \"{}\"\n",
            self.global.gradient_start.to_hex()
        ));
        out.push_str(&format!(
            "gradient_end = \"{}\"\n",
            self.global.gradient_end.to_hex()
        ));
        out.push_str(&format!("size_px = {}\n", self.global.size_px));
        // The console's parked place (night-masterzen-3): written
        // only once it left the reserved corner (a fresh install's
        // file stays lean; the corner is the silent default).
        if let Some((x, y)) = self.console {
            out.push_str(&format!("console_x = {x}\n"));
            out.push_str(&format!("console_y = {y}\n"));
        }
        // The window's parked place (night-cybergym-3, the
        // drag-by-header law): the same lean law — the center is the
        // silent default.
        if let Some((x, y)) = self.window {
            out.push_str(&format!("window_x = {x}\n"));
            out.push_str(&format!("window_y = {y}\n"));
        }
        out.push_str(&bubbles_body(self));
        out
    }

    /// The config path: `$XDG_CONFIG_HOME/zenictra/zenictra.toml`,
    /// else `$HOME/.config/zenictra/zenictra.toml`. The pure shape
    /// (`path_for`) is what the tests pin; this wrapper reads the
    /// environment.
    pub fn path() -> Result<PathBuf, ConfigError> {
        let xdg = std::env::var("XDG_CONFIG_HOME").ok();
        let home = std::env::var("HOME").ok();
        path_for(xdg.as_deref(), home.as_deref()).ok_or(ConfigError::NoHome)
    }

    /// Load the config from [`Config::path`]. A missing file is the
    /// FIRST-RUN shape: the default layout is planted (the directory
    /// is created) and returned, so the first `zenictra on` always
    /// renders bubbles and always names where they live.
    ///
    /// night-cybergym-3, the owner's ask: if the config directory
    /// holds MORE THAN ONE toml file the run still happens, with a
    /// collision warning naming every ignored stray — the owner was
    /// once confused by two files (the edits landing in the one the
    /// player never reads). The law stays ONE file:
    /// `zenictra.toml` runs; everything else with a `.toml`
    /// extension is named and ignored.
    pub fn load() -> Result<Self, ConfigError> {
        let path = Self::path()?;
        let strays = stray_tomls_in(path.parent(), path.file_name());
        if !strays.is_empty() {
            let chosen = path.display();
            eprintln!(
                "zenictra: WARNING: config collision detected — {} runs; {} other toml \
                 file(s) in the same directory are IGNORED: {}. The law is ONE config \
                 file; move or delete the strays (they are never read)",
                chosen,
                strays.len(),
                strays.join(", ")
            );
        }
        Self::load_at(&path)
    }

    /// The load half at an explicit path (the seam the tests use):
    /// the path-security read, then the parse; a missing file is
    /// the first-run shape (the default layout plants itself).
    pub fn load_at(path: &Path) -> Result<Self, ConfigError> {
        match read_config_file(path) {
            Ok(text) => Self::parse(&text).map_err(|e| match e {
                // Re-address parse errors with the real path for the
                // operator's grep.
                ConfigError::Parse { line, detail } => ConfigError::Parse { line, detail },
                other => other,
            }),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let config = Self::default_config();
                config.save_at(path)?;
                Ok(config)
            }
            Err(e) => Err(ConfigError::Read {
                path: path.to_owned(),
                detail: e.to_string(),
            }),
        }
    }

    /// Write the config back to [`Config::path`] (the drag-save
    /// lane). The directory is created if the first run planted
    /// nothing yet.
    pub fn save(&self) -> Result<(), ConfigError> {
        let path = Self::path()?;
        self.save_at(&path)
    }

    /// The save half of [`Config::save`], at an explicit path (the
    /// seam the tests and the first-run plant use). ATOMIC since
    /// night-masterzen-4 (the cosmostrix pattern): the text lands
    /// in a temp file created with O_EXCL (a planted symlink at
    /// the predictable temp name is never written through —
    /// create_new refuses to follow a pre-existing entry), is
    /// fsynced, and is renamed into place. POSIX `rename(2)` is
    /// atomic: a reader — or a crash — sees either the old config
    /// or the new one, never a torn one. A stale temp from a
    /// crashed run whose pid was recycled is unlinked (unlink drops
    /// the link itself, it never follows it) and the create is
    /// retried exactly once; a failed write cleans its own temp
    /// up.
    pub fn save_at(&self, path: &Path) -> Result<(), ConfigError> {
        // Validation gates the writer: an impossible configuration
        // never reaches the disk, even from a bug.
        self.validate()?;
        let parent = path.parent().filter(|p| !p.as_os_str().is_empty());
        if let Some(parent) = parent {
            std::fs::create_dir_all(parent)
                .map_err(|e| ConfigError::Write(format!("{}: {e}", parent.display())))?;
        }
        let text = self.to_toml();
        // 0600: the config belongs to the user alone. The mode is
        // EXPLICIT inside the writer, never the umask's accident
        // (round 1's catch: a runner with umask 002 left the saved
        // config group-writable, and the very next load refused it
        // as a planted file — the product's own save must obey its
        // own law).
        atomic_write(path, &text, 0o600)
            .map_err(|e| ConfigError::Write(format!("{}: {e}", path.display())))
    }

    /// The default layout — the movement square the first run
    /// plants. Since night-cybergym-3 the pad is ARROW-KEYED (the
    /// owner's law: "the default arrows use the real arrow function,
    /// not the key 'a' — that was a lie"): each bubble fires on its
    /// own arrow key and injects that real arrow event, so the fresh
    /// install scrolls on the arrow keys themselves — and the whole
    /// a..z alphabet stays FREE for the owner's binds (the old pad
    /// consumed w/a/s/d; the "key 'a' is already bound" wall the
    /// owner hit on a fresh install is gone by construction). A
    /// pointer bubble is one deleted `inject` line away. The owner
    /// drags the pad to its real home (and the drag-save writes the
    /// result back).
    pub fn default_config() -> Self {
        Self {
            global: GlobalStyle {
                opacity: DEFAULT_OPACITY,
                gradient_start: expect_default_color(DEFAULT_GRADIENT_START),
                gradient_end: expect_default_color(DEFAULT_GRADIENT_END),
                size_px: DEFAULT_SIZE_PX,
            },
            // The console parks in the reserved top-right corner
            // until the owner drags it (night-masterzen-3).
            console: None,
            // The window stands at the canvas's center until the
            // owner drags its header grip (night-cybergym-3).
            window: None,
            // A planted default carries no retired mode lines.
            retired_mode_lines: 0,
            bubbles: vec![
                Bubble {
                    key: Key::Arrow(Arrow::Up),
                    x: 120,
                    y: 560,
                    inject: BubbleInject::ArrowUp,
                },
                Bubble {
                    key: Key::Arrow(Arrow::Left),
                    x: 120,
                    y: 720,
                    inject: BubbleInject::ArrowLeft,
                },
                Bubble {
                    key: Key::Arrow(Arrow::Down),
                    x: 230,
                    y: 720,
                    inject: BubbleInject::ArrowDown,
                },
                Bubble {
                    key: Key::Arrow(Arrow::Right),
                    x: 230,
                    y: 560,
                    inject: BubbleInject::ArrowRight,
                },
            ],
        }
    }

    /// The default layout for the ACTIVE canvas preset
    /// (night-masterzen-3): the arrow pad below the canvas's center,
    /// proportionally spaced — the same pad `default_config` plants
    /// for 1920x1200, scaled to the owner's machine. A fresh bigger
    /// screen spreads the pad out instead of parking it in the
    /// 1200-tall corner; the owner drags it to its real home and the
    /// drag-save writes the result back.
    pub fn default_config_for(canvas: (u32, u32)) -> Self {
        let mut config = Self::default_config();
        let (w, h) = (i64::from(canvas.0), i64::from(canvas.1));
        let scale = |x: i32, y: i32| -> (i32, i32) {
            let x = i32::try_from(x as i64 * w / 1920).unwrap_or(x);
            let y = i32::try_from(y as i64 * h / 1200).unwrap_or(y);
            (x, y)
        };
        for bubble in &mut config.bubbles {
            let (x, y) = scale(bubble.x, bubble.y);
            bubble.x = x;
            bubble.y = y;
        }
        config
    }

    /// The bubble a keycode's key maps to, if any. The player's
    /// hot path: one linear scan over at most 50 entries.
    pub fn bubble_for_key(&self, key: Key) -> Option<&Bubble> {
        self.bubbles.iter().find(|b| b.key == key)
    }

    /// The bubble a keycode's key maps to, mutably (the carry lane
    /// moves the live copy before the save).
    pub fn bubble_for_key_mut(&mut self, key: Key) -> Option<&mut Bubble> {
        self.bubbles.iter_mut().find(|b| b.key == key)
    }

    /// The bubble's touch slot (zenictra-oxyzenQ-77ADC, night-cyberblade-2):
    /// the bubble's ORDER in the list is its multitouch identity —
    /// slot i is bubble i, one touch slot per bubble on the virtual
    /// touchscreen. The order is stable for the session's life (a
    /// rebind swaps the letter in place, a carry keeps the position —
    /// neither moves a bubble in the list), so the slot the player
    /// reads here never drifts from the device's slots.
    pub fn slot_for_key(&self, key: Key) -> Option<usize> {
        self.bubbles.iter().position(|b| b.key == key)
    }

    /// Move one bubble and remember it — the carry-drop write. The
    /// caller saves (a carry drop is exactly one save).
    pub fn set_position(&mut self, key: Key, x: i32, y: i32) -> bool {
        match self.bubble_for_key_mut(key) {
            Some(bubble) => {
                bubble.x = x;
                bubble.y = y;
                true
            }
            None => false,
        }
    }

    /// Park the console bubble and remember it — the console carry's
    /// drop write (night-masterzen-3). The caller saves (a console
    /// drop is exactly one save, the same lane a bubble drop rides).
    pub fn set_console(&mut self, x: i32, y: i32) {
        self.console = Some((x, y));
    }

    /// Park the set-master window and remember it — the header
    /// grip's drop write (night-cybergym-3, the drag-by-header law).
    /// The caller saves (a window park is exactly one save, the same
    /// lane a console drop rides).
    pub fn set_window(&mut self, x: i32, y: i32) {
        self.window = Some((x, y));
    }

    /// Add one bubble (the add lane, the deferred lanes gone live:
    /// the owner's ask — "user can add upto 50 key or delete upto
    /// 0"). The key must be free (every key maps to one bubble) and
    /// the list under the 50-key law; a refusal names both laws.
    /// The caller saves (an add is exactly one save, the immediate
    /// lane the del lane also rides).
    pub fn add_bubble(&mut self, bubble: Bubble) -> Result<(), ConfigError> {
        if self.bubbles.len() >= MAX_BUBBLES {
            return Err(ConfigError::Validate(format!(
                "{} bubbles — the ceiling is {MAX_BUBBLES} (the owner's spec)",
                self.bubbles.len()
            )));
        }
        if self.slot_for_key(bubble.key).is_some() {
            return Err(ConfigError::Validate(format!(
                "key '{}' is already bound — every key maps to ONE bubble",
                bubble.key
            )));
        }
        self.bubbles.push(bubble);
        Ok(())
    }

    /// Remove one bubble (the del lane): true when the key was in
    /// the list. The caller saves.
    pub fn remove_bubble(&mut self, key: Key) -> bool {
        let before = self.bubbles.len();
        self.bubbles.retain(|b| b.key != key);
        self.bubbles.len() != before
    }

    /// Swap the whole layout (the sessions browser's load lane): a
    /// named session's bubbles become THE config's bubbles — the
    /// load's own law, validated against the same bands a parsed
    /// file answers (the 50-key law, the key uniqueness). A refusal
    /// names the law it broke; the caller keeps the old layout then.
    pub fn set_layout(&mut self, bubbles: Vec<Bubble>) -> Result<(), ConfigError> {
        if bubbles.len() > MAX_BUBBLES {
            return Err(ConfigError::Validate(format!(
                "{} bubbles — the ceiling is {MAX_BUBBLES} (the owner's spec)",
                bubbles.len()
            )));
        }
        let mut seen = std::collections::BTreeSet::new();
        for bubble in &bubbles {
            if !seen.insert(bubble.key) {
                return Err(ConfigError::Validate(format!(
                    "key '{}' rides two bubbles — every key maps to ONE bubble",
                    bubble.key
                )));
            }
        }
        self.bubbles = bubbles;
        Ok(())
    }

    /// Rebind one bubble to a new key (the edit mode's rebind lane,
    /// night-masterclass-1): the bubble keyed `from` becomes keyed
    /// `to` — the same box, the same inject, the new key's glyph. A
    /// collision refuses honestly (another bubble already answers
    /// to `to`: every key maps to ONE bubble, the validation law);
    /// a same-key rebind is a no-op refusal the caller prints
    /// before ever calling here. The caller saves.
    pub fn rebind(&mut self, from: Key, to: Key) -> Result<(), ConfigError> {
        if from == to {
            return Err(ConfigError::Validate(format!(
                "bubble '{from}' already answers to '{to}'"
            )));
        }
        if self.bubble_for_key(to).is_some() {
            return Err(ConfigError::Validate(format!(
                "key '{to}' is already bound — every key maps to ONE bubble; rebind the \
                 other bubble first or pick a free key"
            )));
        }
        match self.bubble_for_key_mut(from) {
            Some(bubble) => {
                bubble.key = to;
                Ok(())
            }
            None => Err(ConfigError::Validate(format!(
                "bubble '{from}' is not in this configuration"
            ))),
        }
    }

    /// Retarget one bubble to an arrow key (night-cybergym-3, the
    /// owner's arrow lane): the bubble keyed `from` BECOMES the
    /// arrow button — key and inject both the named arrow, the icon
    /// the arrow's glyph, the function the real arrow event ("press
    /// the right arrow on the selected bubble and it is the
    /// right-arrow button now"). The letters stay free: the default
    /// pad owns no letter, so a fresh install's a..z answer nobody
    /// but the owner. A collision refuses honestly (another bubble
    /// already owns that arrow key). The caller saves.
    pub fn retarget_arrow(&mut self, from: Key, arrow: Arrow) -> Result<(), ConfigError> {
        let to = Key::Arrow(arrow);
        if from == to {
            return Err(ConfigError::Validate(format!(
                "bubble '{from}' is already the {arrow} arrow button"
            )));
        }
        if self.bubble_for_key(to).is_some() {
            return Err(ConfigError::Validate(format!(
                "the {arrow} arrow key is already bound — every key maps to ONE bubble; \
                 rebind the other bubble first"
            )));
        }
        match self.bubble_for_key_mut(from) {
            Some(bubble) => {
                bubble.key = to;
                bubble.inject = inject_for_arrow(arrow);
                Ok(())
            }
            None => Err(ConfigError::Validate(format!(
                "bubble '{from}' is not in this configuration"
            ))),
        }
    }
}

/// The estate's ONE atomic writer (night-masterzen-4's cosmostrix
/// pattern, shared by every config-plane file since
/// night-masterzen-2): the text lands in a temp file created with
/// O_EXCL (a planted symlink at the predictable temp name is never
/// written through — create_new refuses to follow a pre-existing
/// entry), is fsynced, and is renamed into place. POSIX `rename(2)`
/// is atomic: a reader — or a crash — sees either the old file or
/// the new one, never a torn one. A stale temp from a crashed run
/// whose pid was recycled is unlinked (unlink drops the link
/// itself, it never follows it) and the create is retried exactly
/// once; a failed write cleans its own temp up. The final mode is
/// the caller's law, set on the temp BEFORE the rename (the config
/// plane's own 0600; the armed read-only posture's 0444 — the
/// rename swaps the entry, the mode rides the inode).
pub(crate) fn atomic_write(path: &Path, text: &str, mode: u32) -> std::io::Result<()> {
    let parent = path.parent().filter(|p| !p.as_os_str().is_empty());
    if let Some(parent) = parent {
        std::fs::create_dir_all(parent)?;
    }
    let pid = std::process::id();
    let tmp_path = parent.unwrap_or_else(|| Path::new(".")).join(format!(
        "{}.tmp.{pid}",
        path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("zenictra.toml")
    ));
    let mut tmp_file = match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp_path)
    {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            // A stale temp (a crashed run, the pid recycled): unlink
            // — the LINK, never its target — and retry the exclusive
            // create once.
            let _ = std::fs::remove_file(&tmp_path);
            std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&tmp_path)?
        }
        Err(e) => return Err(e),
    };
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = tmp_file.metadata()?.permissions();
        perms.set_mode(mode);
        tmp_file.set_permissions(perms)?;
    }
    let outcome: std::io::Result<()> = (|| {
        use std::io::Write;
        tmp_file.write_all(text.as_bytes())?;
        // fsync the SAME handle the write rode (opening the path
        // again would race the entry). A failed sync still lets the
        // rename proceed — the data is in the page cache; only the
        // rename's own failure fails the save.
        let _ = tmp_file.sync_all();
        drop(tmp_file);
        std::fs::rename(&tmp_path, path)
    })();
    if outcome.is_err() {
        // Best-effort cleanup: a failed save never strands a temp
        // file in the config directory.
        let _ = std::fs::remove_file(&tmp_path);
    }
    outcome
}

/// The pure path builder behind [`Config::path`]: XDG wins, HOME is
/// the fallback, neither means no path.
/// The config file's hard size cap (night-masterzen-4, the
/// cosmostrix path-security law): a runaway or planted oversized
/// file never OOMs the loader. One mebibyte is ~10,000 bubbles —
/// the parser's own ceiling is far lower.
pub const CONFIG_FILE_MAX_BYTES: u64 = 1 << 20;

/// Read the config file under the path-security law
/// (night-masterzen-4): owned by the running user, writable by
/// nobody else, and size-capped through `Read::take` (bounded
/// syscalls — no stat-then-read TOCTOU; a file growing past the
/// cap mid-read is still bounded, and MAX+1 is read so "at the
/// cap" and "past the cap" are distinguishable without a second
/// stat). `NotFound` passes through untouched (the first-run
/// shape's own lane).
fn read_config_file(path: &Path) -> std::io::Result<String> {
    // Ownership and mode, BEFORE the bytes: the config belongs to
    // the user alone. A foreign owner (root, another user, a
    // planted file) or a group/world-writable mode is a planted
    // config — refused by name. A missing file falls through to
    // the open (NotFound below), which the first-run lane owns.
    if let Ok(md) = std::fs::metadata(path) {
        use std::os::unix::fs::MetadataExt;
        let euid = nix::unistd::geteuid().as_raw();
        if md.uid() != euid {
            return Err(std::io::Error::other(format!(
                "owned by uid {} — this process runs as {euid}; a config someone \
                 else owns is a planted config",
                md.uid()
            )));
        }
        if md.mode() & 0o022 != 0 {
            return Err(std::io::Error::other(
                "group- or world-writable — the config directory is not a shared \
                 notepad; chmod the file down (go-w)",
            ));
        }
    }
    let file = std::fs::File::open(path)?;
    let mut buf = String::new();
    {
        use std::io::Read;
        file.take(CONFIG_FILE_MAX_BYTES + 1)
            .read_to_string(&mut buf)?;
    }
    if buf.len() as u64 > CONFIG_FILE_MAX_BYTES {
        return Err(std::io::Error::other(format!(
            "the config exceeds the {} byte cap — treating as unreadable (defaults \
             or a hand fix apply)",
            CONFIG_FILE_MAX_BYTES
        )));
    }
    Ok(buf)
}

/// The stray-toml scan (night-cybergym-3, the owner's collision
/// law): every `.toml` file in the config directory BESIDE the one
/// that runs, sorted for a stable warning. A directory that cannot
/// be read answers empty — the scan is a WARNING lane, never a
/// refusal; the run itself never dies on it.
fn stray_tomls_in(dir: Option<&Path>, chosen: Option<&std::ffi::OsStr>) -> Vec<String> {
    let Some(dir) = dir else {
        return Vec::new();
    };
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut strays: Vec<String> = entries
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().is_ok_and(|t| t.is_file()))
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| name.ends_with(".toml") && Some(std::ffi::OsStr::new(name)) != chosen)
        .collect();
    strays.sort();
    strays
}

fn path_for(xdg: Option<&str>, home: Option<&str>) -> Option<PathBuf> {
    if let Some(xdg) = xdg.map(str::trim).filter(|s| !s.is_empty()) {
        // The path-security law (night-masterzen-4): the XDG
        // redirect must be ABSOLUTE — a relative value would move
        // the config, and every drag-save's writes, wherever the
        // current working directory happens to point. Refused.
        if !Path::new(xdg).is_absolute() {
            return None;
        }
        // The oxyzenQ-77ADC OPSEC law (night-masterzen-2): the config root
        // must not live in a world-writable danger lane — /tmp and
        // its kin are where planted files and symlink farms live.
        // The redirect is refused, named.
        if config_root_is_dangerous(xdg) {
            return None;
        }
        return Some(Path::new(xdg).join("zenictra").join("zenictra.toml"));
    }
    home.map(str::trim).filter(|s| !s.is_empty()).map(|home| {
        Path::new(home)
            .join(".config")
            .join("zenictra")
            .join("zenictra.toml")
    })
}

/// The oxyzenQ-77ADC danger-path table (night-masterzen-2, the OPSEC law):
/// the config root (the one zenictra.toml) must
/// never live in a shared scratch lane. `/tmp` and `/var/tmp` are
/// world-writable by design (planted files, symlink farms);
/// `/dev/shm` is the same shape; `/dev`, `/proc`, `/sys`, and
/// `/run` are kernel/pseudo filesystems. The HOME fallback
/// (~/.config) never hits this table; only an XDG redirect can.
pub(crate) fn config_root_is_dangerous(xdg: &str) -> bool {
    const DANGER: &[&str] = &[
        "/tmp", "/var/tmp", "/dev", "/dev/shm", "/proc", "/sys", "/run",
    ];
    DANGER
        .iter()
        .any(|d| xdg == *d || xdg.starts_with(&format!("{d}/")))
}

/// The config ROOT directory (the oxyzenQ-77ADC OPSEC law's shared
/// resolver): the same XDG/HOME rule [`path_for`] carries, minus the
/// file name — the settings store resolves against the
/// SAME root the bubble config does, one law for both files.
pub(crate) fn config_root_for(xdg: Option<&str>, home: Option<&str>) -> Option<PathBuf> {
    path_for(xdg, home).and_then(|p| p.parent().map(Path::to_path_buf))
}

/// The default colors are compile-time constants the parser and the
/// default layout share; this helper keeps the unwrap out of two
/// call sites and panics only on a typo in THIS file.
fn expect_default_color(hex: &str) -> Rgb {
    Rgb::parse(hex).expect("the built-in default colors are valid #rrggbb")
}

/// A parse refusal with its line number.
fn err(line: usize, detail: &str) -> ConfigError {
    ConfigError::Parse {
        line,
        detail: detail.to_string(),
    }
}

/// Close the pending [[bubbles]] entry: it must exist and name key,
/// x, and y (mode rides the "tap" default). Called on every header
/// switch and at EOF.
fn close_pending(
    pending: &mut Option<Bubble>,
    seen: &[bool; 3],
    bubbles: &mut Vec<Bubble>,
    line: usize,
) -> Result<(), ConfigError> {
    let Some(bubble) = pending.take() else {
        return Ok(());
    };
    if !seen[0] {
        return Err(err(
            line,
            "a [[bubbles]] entry without `key` — the key is the \
                              whole binding",
        ));
    }
    if !seen[1] {
        return Err(err(
            line,
            "a [[bubbles]] entry without `x` — the place on screen \
                              is the whole point",
        ));
    }
    if !seen[2] {
        return Err(err(
            line,
            "a [[bubbles]] entry without `y` — the place on screen \
                              is the whole point",
        ));
    }
    bubbles.push(bubble);
    Ok(())
}

/// Strip a trailing comment: the first `#` OUTSIDE a basic string.
/// A `#` inside quotes is data, not a comment.
fn strip_comment(line: &str) -> &str {
    let mut in_string = false;
    let mut escaped = false;
    for (index, ch) in line.char_indices() {
        match ch {
            '\\' if in_string => {
                escaped = !escaped;
                continue;
            }
            '"' if !escaped => in_string = !in_string,
            '#' if !in_string => return &line[..index],
            _ => {}
        }
        escaped = false;
    }
    line
}

/// Split `key = value`: the bare key (ASCII letters, digits, `_`,
/// `-`), one or more spaces around `=`, and the rest verbatim.
fn split_assignment(line: &str) -> Option<(&str, &str)> {
    let eq = line.find('=')?;
    let key = line[..eq].trim_end();
    if key.is_empty()
        || !key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return None;
    }
    let value = line[eq + 1..].trim_start();
    if value.is_empty() {
        return None;
    }
    Some((key, value))
}

/// Parse a quoted basic string (the zenictra subset of escapes:
/// `\\`, `\"`, `\n`, `\t` — anything else is refused).
fn expect_string(text: &str, line: usize) -> Result<String, ConfigError> {
    let body = text.trim();
    let Some(rest) = body.strip_prefix('"') else {
        return Err(err(
            line,
            &format!("`{body}` — this field takes a quoted string"),
        ));
    };
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => {
                let trailing = chars.as_str().trim();
                if !trailing.is_empty() {
                    return Err(err(
                        line,
                        &format!("trailing `{trailing}` after the closing quote"),
                    ));
                }
                return Ok(out);
            }
            '\\' => match chars.next() {
                Some('\\') => out.push('\\'),
                Some('"') => out.push('"'),
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                other => {
                    return Err(err(
                        line,
                        &format!(
                            "unsupported escape `\\{}` — the subset carries \\\\, \\\" , \
                             \\n, \\t",
                            other.map(|c| c.to_string()).unwrap_or_default()
                        ),
                    ));
                }
            },
            plain => out.push(plain),
        }
    }
    Err(err(line, "the string never closes — a `\"` is missing"))
}

/// Parse a TOML integer: optional sign, ASCII digits, i64.
fn expect_int(text: &str, line: usize) -> Result<i64, ConfigError> {
    let body = text.trim();
    let digits = body.strip_prefix('+').unwrap_or(body);
    let (sign, digits) = match digits.strip_prefix('-') {
        Some(rest) => (-1i64, rest),
        None => (1i64, digits),
    };
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(err(
            line,
            &format!("`{body}` — an integer is an optional sign and ASCII digits"),
        ));
    }
    digits
        .parse::<i64>()
        .map(|v| sign * v)
        .map_err(|_| err(line, &format!("`{body}` — the integer does not fit in i64")))
}

/// Parse a TOML float: the integer shape plus a fraction or an
/// exponent (a bare integer in a float field is ACCEPTED — `opacity
/// = 1` is 1.0; the fields are typed by name, not by punctuation).
fn expect_float(text: &str, line: usize) -> Result<f64, ConfigError> {
    let body = text.trim();
    let ok_shape = body
        .trim_start_matches(['+', '-'])
        .chars()
        .all(|c| c.is_ascii_digit() || c == '.' || c == 'e' || c == 'E' || c == '+' || c == '-');
    if !ok_shape {
        return Err(err(
            line,
            &format!("`{body}` — a float is digits with a fraction or exponent"),
        ));
    }
    body.parse::<f64>()
        .map_err(|_| err(line, &format!("`{body}` — the float does not parse")))
}

#[cfg(test)]
#[path = "../../test/config_tests.rs"]
mod tests;
