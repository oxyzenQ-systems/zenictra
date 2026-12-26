// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The settings codec (night-cybercryo-3, the 600-LOC split): the TOML parse lane moved whole from settings/mod.rs — parse, parse_values, validate — with its grammar helpers (close_pending_session, split_assignment, strip_comment, fmt_opacity, ordinal, err). One concern one file.

use crate::config::{Bubble, Rgb};
use std::path::Path;

use super::hash::{hex64, hex128};

use super::*;

impl Settings {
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
pub(crate) fn fmt_opacity(v: f64) -> String {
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
pub(crate) const SETTINGS_FILE_MAX_BYTES: u64 = 128 << 10;

pub(crate) fn read_settings_file(path: &Path) -> std::io::Result<String> {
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

pub(crate) fn ordinal(line: usize) -> String {
    format!("line {line}")
}

/// A parse refusal with its line number.
fn err(line: usize, detail: &str) -> SettingsError {
    SettingsError::Parse {
        line,
        detail: detail.to_string(),
    }
}
