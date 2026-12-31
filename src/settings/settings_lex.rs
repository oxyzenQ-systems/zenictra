// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The settings lexer (night-cybermaster-6, the 600-LOC law's
//! remedy): the text-level helpers the settings codec reads with —
//! the assignment splitter, the exact-key reader, the quoted-string
//! reader, the comment stripper, and the parse refusal's two
//! spellings — moved whole from settings_codec.rs. A pure move: no
//! behavior changed with it. One concern one file.

use super::SettingsError;

/// `key = "value"` / `key = value` splitter (no escapes — the values
/// are plain words and hex).
pub(super) fn split_assignment(line: &str) -> Option<(String, String)> {
    let eq = line.find('=')?;
    let key = line[..eq].trim().to_string();
    let value = line[eq + 1..].trim().to_string();
    if key.is_empty() {
        return None;
    }
    Some((key, value))
}

/// The key of a `key = value` line, trimmed (empty when no `=`).
pub(super) fn key_of(line: &str) -> &str {
    line.split('=').next().unwrap_or("").trim()
}

/// A settings string: a quoted basic string and nothing else. The
/// subset carries NO escapes — a backslash is a backslash (the
/// keyboard's symbol row types one into a session name, and the
/// writer spells it plain), so the value is every byte between the
/// opening quote and the next one; whatever stands after that
/// closing quote is junk, refused by name.
pub(super) fn quoted(text: &str, line: usize) -> Result<String, SettingsError> {
    let body = text.trim();
    let Some(rest) = body.strip_prefix('"') else {
        return Err(err(
            line,
            &format!("`{body}` — this field takes a quoted string"),
        ));
    };
    let (value, after) = rest
        .split_once('"')
        .ok_or_else(|| err(line, "the string never closes — a `\"` is missing"))?;
    let trailing = after.trim();
    if !trailing.is_empty() {
        return Err(err(
            line,
            &format!("trailing `{trailing}` after the closing quote"),
        ));
    }
    Ok(value.to_string())
}

/// The comment stripper (a `#` outside a quoted value ends the line).
pub(super) fn strip_comment(raw: &str) -> &str {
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

pub(crate) fn ordinal(line: usize) -> String {
    format!("line {line}")
}

/// A parse refusal with its line number.
pub(super) fn err(line: usize, detail: &str) -> SettingsError {
    SettingsError::Parse {
        line,
        detail: detail.to_string(),
    }
}
