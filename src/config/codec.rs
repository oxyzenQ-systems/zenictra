// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The config codec (night-cybercryo-3, the 600-LOC split): the
//! TOML parse lane and its helpers, moved whole from config/mod.rs
//! — the grammar, the refusal vocabulary, the line plumbing. One
//! concern one file: mod.rs owns the types, this file owns the
//! text-to-Config grammar.

use super::*;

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
        // The retired `mode` line is never written AND never
        // accepted (night-cybermaster-6, the LTS close: a file
        // that still carries one refuses with the line named; the
        // writer has been mode-less since night-cybergym-3).
        // The pointer default stays silent: old files never see a
        // new line, and the arrow lines are the only novelty.
        if bubble.inject.is_arrow() {
            out.push_str(&format!("inject = \"{}\"\n", bubble.inject.as_str()));
        }
    }
    out
}

/// A human line reference ("line 7"), 1-based — the parse errors'
/// address.
pub(crate) fn ordinal(line: usize) -> String {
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
            Sessions,
        }

        // The [global] table since night-cybermaster-6 (the LTS
        // close): the two parked PLACES alone. The look trio that
        // once mirrored [zxq] (opacity, gradient pair, size) is
        // RETIRED — one knob, one home, [zxq] owns the look — and a
        // file that still carries one of the three is REFUSED with
        // the line named and the fix told, never silently loaded
        // from a dead mirror.
        //
        // The oQs-control console's parked place (night-masterzen-3):
        // the console is movable chrome — one pair of keys under
        // [global]. The oQs-control WINDOW's parked place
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
        // key, x, y, inject — each named ONCE per entry (a repeated
        // key is a hand shape the writer never spells: the old lane
        // let the last one win without a word).
        let mut seen_in_pending: [bool; 4] = [false; 4];
        let mut global_seen = false;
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
                    // night-cybermaster-6, the LTS close's second read:
                    // the retired presets table REFUSES here too (the
                    // settings codec judges it, but this codec reads
                    // the file first — the old lane accepted and
                    // skipped it, and the unknown-table message still
                    // advertised it as a table the file names).
                    "canvases" => {
                        return Err(err(
                            line_no,
                            "`[[canvases]]` is retired — the canvas pills are gone \
                             (night-cybermaster-5); the active canvas is `canvas` in [zxq]; \
                             delete the table",
                        ));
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
                                 [[bubbles]], [[colors]], [[sessions]]"
                            ),
                        ));
                    }
                }
                close_pending(&mut pending, &seen_in_pending, &mut bubbles, line_no)?;
                seen_in_pending = [false; 4];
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
                    "global" => {
                        if global_seen {
                            return Err(err(
                                line_no,
                                "a second [global] table — the file names it once; delete the \
                                 repeated header",
                            ));
                        }
                        global_seen = true;
                    }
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
                                "`[{other}]` — the only tables this file names are [global] and [zxq]"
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
                Section::Adc | Section::Colors | Section::Sessions => {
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
                    "opacity" | "gradient_start" | "gradient_end" | "size_px" => {
                        return Err(err(
                            line_no,
                            &format!(
                                "`{key}` in [global] is retired — the look lives in [zxq] \
                                 (one knob, one home); delete the line"
                            ),
                        ));
                    }
                    "console_x" => {
                        park_once(&console_x, "console_x", line_no)?;
                        let v = expect_int(value_text, line_no)?;
                        park_coordinate(v, "console_x", line_no)?;
                        console_x = Some(i32::try_from(v).map_err(|_| {
                            err(line_no, "console_x does not fit a screen — absurd value")
                        })?);
                    }
                    "console_y" => {
                        park_once(&console_y, "console_y", line_no)?;
                        let v = expect_int(value_text, line_no)?;
                        park_coordinate(v, "console_y", line_no)?;
                        console_y = Some(i32::try_from(v).map_err(|_| {
                            err(line_no, "console_y does not fit a screen — absurd value")
                        })?);
                    }
                    "window_x" => {
                        park_once(&window_x, "window_x", line_no)?;
                        let v = expect_int(value_text, line_no)?;
                        park_coordinate(v, "window_x", line_no)?;
                        window_x = Some(i32::try_from(v).map_err(|_| {
                            err(line_no, "window_x does not fit a screen — absurd value")
                        })?);
                    }
                    "window_y" => {
                        park_once(&window_y, "window_y", line_no)?;
                        let v = expect_int(value_text, line_no)?;
                        park_coordinate(v, "window_y", line_no)?;
                        window_y = Some(i32::try_from(v).map_err(|_| {
                            err(line_no, "window_y does not fit a screen — absurd value")
                        })?);
                    }
                    other => {
                        return Err(err(
                            line_no,
                            &format!(
                                "`{other}` — [global] names console_x, console_y, \
                                 window_x, window_y (the parked places alone; the look \
                                 lives in [zxq])"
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
                            once(&mut seen_in_pending, 0, "key", line_no)?;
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
                        }
                        "x" => {
                            once(&mut seen_in_pending, 1, "x", line_no)?;
                            let v = expect_int(value_text, line_no)?;
                            bubble.x = i32::try_from(v).map_err(|_| {
                                err(line_no, "x does not fit in a screen coordinate")
                            })?;
                        }
                        "y" => {
                            once(&mut seen_in_pending, 2, "y", line_no)?;
                            let v = expect_int(value_text, line_no)?;
                            bubble.y = i32::try_from(v).map_err(|_| {
                                err(line_no, "y does not fit in a screen coordinate")
                            })?;
                        }
                        // night-cybermaster-6, the LTS close: `mode`
                        // is RETIRED and now REFUSES — hold has been
                        // the only behavior since night-cybergym-3,
                        // and the accepted-and-warned line is gone
                        // with the rest of the legacy lanes; the
                        // refusal names the fix (delete the line).
                        "mode" => {
                            return Err(err(
                                line_no,
                                "`mode` is retired — hold is the only touch behavior; \
                                 delete the line",
                            ));
                        }
                        "inject" => {
                            // Optional by design (night-masterzen-1):
                            // a bubble without the line is a touch
                            // bubble (close_pending judges the three
                            // required keys alone); the fourth bit
                            // holds the one-spelling law for it.
                            once(&mut seen_in_pending, 3, "inject", line_no)?;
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
            bubbles,
            console,
            window,
        };
        config.validate()?;
        Ok(config)
    }
}

/// A parse refusal with its line number.
pub(crate) fn err(line: usize, detail: &str) -> ConfigError {
    ConfigError::Parse {
        line,
        detail: detail.to_string(),
    }
}

/// Close the pending [[bubbles]] entry: it must exist and name key,
/// x, and y. Called on every header
/// switch and at EOF.
/// The one-spelling law for a [[bubbles]] entry: every key is named
/// once (the writer spells each a single time; a repeated line is a
/// hand edit that would otherwise win silently as "the last one").
fn once(seen: &mut [bool; 4], slot: usize, key: &str, line: usize) -> Result<(), ConfigError> {
    if seen[slot] {
        return Err(err(
            line,
            &format!(
                "duplicate `{key}` — a [[bubbles]] entry names it once; delete the extra line"
            ),
        ));
    }
    seen[slot] = true;
    Ok(())
}

/// The same law for a parked place in [global].
/// A parked place is a screen coordinate (night-cybermaster-6, the
/// third read): the drag lane clamps every drop to the canvas
/// (`clamp_pos`, 0 at the low edge), so the writer never lands a
/// negative — a negative here is a hand edit the file never wrote,
/// refused the way a bubble's coordinate is.
fn park_coordinate(v: i64, key: &str, line: usize) -> Result<(), ConfigError> {
    if v < 0 {
        return Err(err(
            line,
            &format!(
                "`{key}` is a screen coordinate, >= 0 — the drag lane never parks a place off the canvas"
            ),
        ));
    }
    Ok(())
}

fn park_once(slot: &Option<i32>, key: &str, line: usize) -> Result<(), ConfigError> {
    if slot.is_some() {
        return Err(err(
            line,
            &format!("duplicate `{key}` — [global] parks it once; delete the extra line"),
        ));
    }
    Ok(())
}

fn close_pending(
    pending: &mut Option<Bubble>,
    seen: &[bool; 4],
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
