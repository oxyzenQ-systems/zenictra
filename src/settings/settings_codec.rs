// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The settings codec (night-cybercryo-3, the 600-LOC split): the TOML parse lane moved whole from settings/mod.rs — parse, parse_values, validate — with its grammar helpers (close_pending_session, split_assignment, strip_comment, fmt_opacity, ordinal, err). One concern one file.

use crate::config::{Bubble, Rgb};
use std::path::Path;

use super::hash::hex64;

pub(crate) use super::lex::ordinal;
use super::lex::{err, key_of, quoted, split_assignment, strip_comment};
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
                detail: "the file carries no hash-sha256 seal — the one-file law; \
                        run `zenictra config-setup-new` to plant a fresh one",
            })?;
        let line_no = hash_line.0 + 1;
        // The seal's kind by its own key: `hash-sha256` is the law,
        // and since night-cybermaster-6 (the LTS close) the ONLY
        // kind — a bare `hash` (the retired SHA-512 spelling) and a
        // missing seal both refuse with the recovery named, never
        // silently load.
        if !hash_line.1.trim_start().starts_with("hash-sha256") {
            return Err(SettingsError::Tampered {
                path: path.to_owned(),
                detail: "the bare `hash` (SHA-512) seal is retired — the seal is \
                        `hash-sha256`; the values cannot carry over, run `zenictra \
                        config-setup-new` to plant a fresh one",
            });
        }
        let want = hash_line
            .1
            .trim_start()
            .strip_prefix("hash-sha256")
            .and_then(|rest| rest.trim_start().strip_prefix('='))
            // The seal's shape is exact: a quoted digest, nothing
            // else on the line (an unquoted digest is a hand shape
            // the writer never spelled — the refusal names the
            // line). The digest's WIDTH is judged below, where the
            // wrong width stays the tampered verdict it always was.
            .map(|rest| rest.trim())
            .and_then(|rest| {
                let inner = rest.strip_prefix('"')?;
                let digest = inner.strip_suffix('"')?;
                Some(digest)
            })
            .map(|digest| digest.to_ascii_lowercase())
            .ok_or_else(|| SettingsError::Parse {
                line: line_no,
                detail: "the seal line is `hash-sha256 = \"<sha256 hex>\"`".to_string(),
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
        let mut canvas: Option<(u32, u32)> = None;
        let mut section = Section::None;
        let mut pending = PendingSession::default();
        // The one-spelling law (night-cybermaster-6, the LTS close's
        // second read): [zxq] opens once, a [[colors]] slot names its
        // hex once, and a [[sessions]] block names each of its keys
        // once — the writer spells each a single time, and the old
        // lane let a repeated line win silently as "the last one".
        let mut zxq_seen = false;
        let mut hex_seen = false;
        // The no-empty-block law (night-cybermaster-6, the third
        // read): the writer never opens a [[colors]] slot without
        // its `hex` nor a [[sessions]] block without its `name`, so
        // an empty one refuses with the fix named instead of loading
        // as nothing.
        let mut color_slot_open = false;
        let mut session_block_open = false;

        for (index, raw) in text.lines().enumerate() {
            let line_no = index + 1;
            let line = strip_comment(raw).trim();
            if line.is_empty() {
                continue;
            }
            // The seal line itself is the parse's first verdict's
            // business — skipped here by its EXACT key. The old lane
            // skipped every line SPELLED with a `hash` head, which
            // read `hashtable = 1` as legal and let a leftover bare
            // `hash` line ride unjudged anywhere above the seal.
            match key_of(line) {
                "hash-sha256" => continue,
                "hash" => {
                    return Err(err(
                        line_no,
                        "a bare `hash` line is the retired SHA-512 seal — delete the line; the \
                         seal is the one `hash-sha256` line at the bottom of the file (run \
                         `zenictra config-setup-new` to plant a fresh sealed file)",
                    ));
                }
                _ => {}
            }
            if let Some(rest) = line.strip_prefix("[[") {
                let name = rest
                    .strip_suffix("]]")
                    .ok_or_else(|| err(line_no, "an unterminated table header (missing ]])"))?;
                close_open_blocks(color_slot_open, session_block_open, &pending, line_no)?;
                close_pending_session(&mut pending, &mut sessions, line_no)?;
                hex_seen = false;
                section = match name.trim() {
                    "colors" => Section::Color,
                    "sessions" => Section::Session,
                    // night-cybermaster-6, the LTS close: the canvas
                    // presets table is RETIRED with the pills that
                    // once switched it — a file that still carries
                    // the table is REFUSED with the fix named, never
                    // silently loaded.
                    "canvases" => {
                        return Err(err(
                            line_no,
                            "`[[canvases]]` is retired — the canvas pills are gone \
                             (night-cybermaster-5); the active canvas is `canvas` in \
                             [zxq]; delete the table",
                        ));
                    }
                    // The bubble lane's arrays (night-cybergym-3, the
                    // unified file): skipped whole.
                    "bubbles" => Section::Foreign,
                    other => {
                        return Err(err(
                            line_no,
                            &format!(
                                "unknown table `[[{other}]]` — the settings \
                                      carry [zxq], [[colors]], [[sessions]]"
                            ),
                        ));
                    }
                };
                color_slot_open = section == Section::Color;
                session_block_open = section == Section::Session;
                continue;
            }
            if let Some(name) = line.strip_prefix('[').and_then(|r| r.strip_suffix(']')) {
                close_open_blocks(color_slot_open, session_block_open, &pending, line_no)?;
                close_pending_session(&mut pending, &mut sessions, line_no)?;
                color_slot_open = false;
                session_block_open = false;
                section = match name.trim() {
                    "zxq" => {
                        if zxq_seen {
                            return Err(err(
                                line_no,
                                "a second [zxq] table — the file names it once; delete the \
                                 repeated header",
                            ));
                        }
                        zxq_seen = true;
                        Section::Adc
                    }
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
            let (key, raw) = split_assignment(line)
                .ok_or_else(|| err(line_no, "a settings line is `key = value`"))?;
            // night-cybermaster-6, the LTS close's second read: a
            // settings value keeps its TYPE. A number is bare (a
            // quoted number is a string in a number's place — the
            // parse refuses it); a word is a quoted string read by
            // `quoted` below (an unquoted word, a single-quoted
            // word, a doubled quote, or a string that never closes
            // are hand shapes the writer never spelled). The old
            // lane trimmed quotes off every value, which read
            // `theme = oQs` and `size_px = "48"` as legal.
            let bare = raw.trim();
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
                    "style" => {
                        once(&mut style, "style", "[zxq]", line_no)?;
                        style = Some(
                            AdcStyle::parse(&quoted(bare, line_no)?)
                                .map_err(|e| err(line_no, &e))?,
                        )
                    }
                    "size_px" => {
                        once(&mut size_px, "size_px", "[zxq]", line_no)?;
                        size_px = Some(
                            bare.parse()
                                .map_err(|_| err(line_no, "size_px is a whole number"))?,
                        )
                    }
                    "opacity" => {
                        once(&mut opacity, "opacity", "[zxq]", line_no)?;
                        let v: f64 = bare
                            .parse()
                            .map_err(|_| err(line_no, "opacity is a number 0.3..=1.0"))?;
                        // night-cybergym-4, the parse-side clamp: a
                        // file below the 0.3 floor loads AT the
                        // floor (an old install keeps running; the
                        // next save writes the clamped value). The
                        // clamp is the FLOOR's alone: past 1.0 is no
                        // legacy shape, so the value rides on to
                        // validate and refuses with the band named
                        // (the old lane clamped both ends and read
                        // 1.5 as 1.0 without a word). NaN stays NaN
                        // (the comparison is false) and refuses there;
                        // so does a NEGATIVE infinity (the third read):
                        // the clamp is the finite sub-floor value's
                        // alone — `-inf` is not a low opacity but a
                        // pasted word, and it rides on to validate,
                        // which names the band.
                        opacity = Some(if v < OPACITY_FLOOR && v.is_finite() {
                            OPACITY_FLOOR
                        } else {
                            v
                        });
                    }
                    "engine" => {
                        once(&mut engine, "engine", "[zxq]", line_no)?;
                        engine = Some(
                            AdcEngine::parse(&quoted(bare, line_no)?)
                                .map_err(|e| err(line_no, &e))?,
                        )
                    }
                    "opening" => {
                        once(&mut opening, "opening", "[zxq]", line_no)?;
                        opening = Some(
                            AdcOpening::parse(&quoted(bare, line_no)?)
                                .map_err(|e| err(line_no, &e))?,
                        )
                    }
                    "motion" => {
                        once(&mut motion, "motion", "[zxq]", line_no)?;
                        motion = Some(
                            AdcMotion::parse(&quoted(bare, line_no)?)
                                .map_err(|e| err(line_no, &e))?,
                        )
                    }
                    "theme" => {
                        once(&mut theme, "theme", "[zxq]", line_no)?;
                        theme = Some(
                            AdcTheme::parse(&quoted(bare, line_no)?)
                                .map_err(|e| err(line_no, &e))?,
                        )
                    }
                    "color" => {
                        once(&mut color, "color", "[zxq]", line_no)?;
                        color = Some(
                            Rgb::parse(&quoted(bare, line_no)?)
                                .map_err(|e| err(line_no, &format!("color {e}")))?,
                        )
                    }
                    "canvas" => {
                        once(&mut canvas, "canvas", "[zxq]", line_no)?;
                        canvas = Some(
                            parse_canvas(&quoted(bare, line_no)?).map_err(|e| err(line_no, &e))?,
                        )
                    }
                    other => {
                        return Err(err(line_no, &format!("unknown key `{other}` in [zxq]")));
                    }
                },
                Section::Color => {
                    if key != "hex" {
                        return Err(err(line_no, &format!("unknown key `{key}` in [[colors]]")));
                    }
                    if hex_seen {
                        return Err(err(
                            line_no,
                            "duplicate `hex` — a [[colors]] slot names it once; delete the extra \
                             line",
                        ));
                    }
                    hex_seen = true;
                    color_slot_open = false;
                    colors.push(
                        Rgb::parse(&quoted(bare, line_no)?)
                            .map_err(|e| err(line_no, &format!("color {e}")))?,
                    );
                }
                Section::Session => match key.as_str() {
                    "name" => {
                        once(&mut pending.name, "name", "a [[sessions]] block", line_no)?;
                        pending.name = Some(quoted(bare, line_no)?);
                    }
                    "layout" => {
                        once(
                            &mut pending.layout,
                            "layout",
                            "a [[sessions]] block",
                            line_no,
                        )?;
                        pending.layout = Some(
                            Session::parse_layout(&quoted(bare, line_no)?)
                                .map_err(|e| err(line_no, &e))?,
                        );
                    }
                    // The advanced look lanes (night-cybergym-11): a
                    // session saves the theme, the style, the engine,
                    // and the opening end to end — a block without
                    // them (the lean shape the writer itself spells)
                    // simply keeps its Nones.
                    "theme" => {
                        once(&mut pending.theme, "theme", "a [[sessions]] block", line_no)?;
                        pending.theme = Some(
                            AdcTheme::parse(&quoted(bare, line_no)?)
                                .map_err(|e| err(line_no, &e))?,
                        );
                    }
                    "style" => {
                        once(&mut pending.style, "style", "a [[sessions]] block", line_no)?;
                        pending.style = Some(
                            AdcStyle::parse(&quoted(bare, line_no)?)
                                .map_err(|e| err(line_no, &e))?,
                        );
                    }
                    "engine" => {
                        once(
                            &mut pending.engine,
                            "engine",
                            "a [[sessions]] block",
                            line_no,
                        )?;
                        pending.engine = Some(
                            AdcEngine::parse(&quoted(bare, line_no)?)
                                .map_err(|e| err(line_no, &e))?,
                        );
                    }
                    "opening" => {
                        once(
                            &mut pending.opening,
                            "opening",
                            "a [[sessions]] block",
                            line_no,
                        )?;
                        pending.opening = Some(
                            AdcOpening::parse(&quoted(bare, line_no)?)
                                .map_err(|e| err(line_no, &e))?,
                        );
                    }
                    "motion" => {
                        once(
                            &mut pending.motion,
                            "motion",
                            "a [[sessions]] block",
                            line_no,
                        )?;
                        pending.motion = Some(
                            AdcMotion::parse(&quoted(bare, line_no)?)
                                .map_err(|e| err(line_no, &e))?,
                        );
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
        // The file's last line is the address of a block the EOF
        // closes (the old lane passed usize::MAX, and the console
        // read "line 18446744073709551615").
        let last_line = text.lines().count().max(1);
        close_open_blocks(color_slot_open, session_block_open, &pending, last_line)?;
        close_pending_session(&mut pending, &mut sessions, last_line)?;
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
/// The one-spelling law: a key fills its slot once. `home` names the
/// table the key belongs to, for the refusal's own words.
fn once<T>(slot: &mut Option<T>, key: &str, home: &str, line: usize) -> Result<(), SettingsError> {
    if slot.is_some() {
        return Err(err(
            line,
            &format!("duplicate `{key}` — {home} names it once; delete the extra line"),
        ));
    }
    Ok(())
}

/// The no-empty-block verdict (night-cybermaster-6, the third read):
/// a `[[colors]]` slot the writer would have given a `hex`, a
/// `[[sessions]]` block it would have given a `name`, refused the
/// moment the next header or the file's end closes them empty — the
/// shape the product never wrote never loads as nothing.
fn close_open_blocks(
    color_slot_open: bool,
    session_block_open: bool,
    pending: &PendingSession,
    line: usize,
) -> Result<(), SettingsError> {
    if color_slot_open {
        return Err(err(
            line,
            "a `[[colors]]` slot carries no `hex` line — a slot names its color once; delete \
             the empty table",
        ));
    }
    if session_block_open && pending.name.is_none() {
        return Err(err(
            line,
            "a `[[sessions]]` block carries no `name` — a block names its session; delete \
             the empty table",
        ));
    }
    Ok(())
}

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

/// The opacity's stable file form (always one decimal place — the
/// bytes are deterministic for the same value).
pub(crate) fn fmt_opacity(v: f64) -> String {
    format!("{v:.1}")
}
