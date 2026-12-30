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
//! store (the oQs-ZADC sheet) lives in THIS file too, as the `[zxq]`,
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

    /// A channel-space blend toward `other` by `t` in 0.0..=1.0 —
    /// the CONFIG lane's arithmetic (a parsed color's own math), no
    /// longer a paint law: since night-cafe-2 every rendered color
    /// walks oklab (`scene::oklab`), and this stays as the contrast
    /// the pins measure the pipeline against. Integer-safe: rounding,
    /// no channel wrap.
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
/// list, in file order. `console` carries the oQs-control console's
/// parked place (night-masterzen-3: the console is movable
/// chrome — dragged in the edit mode, persisted here like any
/// bubble's drop); `None` means the file never placed it and the
/// scene parks it in the reserved top-right corner. `window`
/// carries the oQs-control WINDOW's parked place (night-cybergym-3,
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

// The three split children (night-cybercryo-3, the 600-LOC law's
// remedy): the codec (parse grammar + helpers), the store (persistence
// and placement), the mutations (defaults and live edits). The names
// are re-exported unchanged at every call site.
#[path = "codec.rs"]
mod codec;

#[path = "store.rs"]
mod store;

#[path = "mutate.rs"]
mod mutate;

pub(crate) use codec::{bubbles_body, ordinal};
#[cfg_attr(not(test), allow(unused_imports))]
pub use store::CONFIG_FILE_MAX_BYTES;
#[allow(unused_imports)]
pub(crate) use store::{atomic_write, config_root_for, path_for, stray_tomls_in};

impl std::error::Error for ConfigError {}

#[cfg(test)]
#[path = "../../test/config_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "../../test/config_tests_2.rs"]
mod tests_2;

#[cfg(test)]
#[path = "../../test/config_tests_3.rs"]
mod tests_3;
