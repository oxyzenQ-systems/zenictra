// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The config lexer (night-cybermaster-6, the third read — the
//! settings_lex.rs precedent): the pure TEXT helpers the bubble
//! codec judges with, moved whole out of codec.rs when the parked
//! place's coordinate law pushed that file past the 600-line cap.
//! One concern one file: codec.rs reads the grammar, this file reads
//! the words.

use super::*;

/// Strip a trailing comment: the first `#` OUTSIDE a basic string.
/// A `#` inside quotes is data, not a comment.
pub(crate) fn strip_comment(line: &str) -> &str {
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
pub(crate) fn split_assignment(line: &str) -> Option<(&str, &str)> {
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
pub(crate) fn expect_string(text: &str, line: usize) -> Result<String, ConfigError> {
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
pub(crate) fn expect_int(text: &str, line: usize) -> Result<i64, ConfigError> {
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
