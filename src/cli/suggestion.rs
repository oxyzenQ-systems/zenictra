// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! CLI suggestion engine — the closest-match core (the zylaxion
//! `cli/suggestion.rs` lineage, ported in night-masterzen-1).
//!
//! Owns the case-insensitive Jaro flag matcher ([`jaro_ci`],
//! [`closest_long_flag_ci`]). Presentation (the canonical `tip:`
//! line format) lives in [`crate::cli::ux`] — the CLI UX contract
//! module.

/// Jaro similarity (clap's own flag-suggestion metric),
/// case-insensitive.
///
/// clap 4's did-you-mean engine scores flag candidates with plain
/// Jaro at a > 0.7 confidence threshold, comparing case-SENSITIVELY
/// — so `--CHECK` (zero matching chars against `--check`) renders
/// tip-less. Lowercasing both sides first lets a case-variant prefix
/// of a known flag still score; for already-lowercase input the
/// score is IDENTICAL to clap's own engine, which is what makes the
/// fallback in [`crate::cli::ux`] safe: it only fires where clap was
/// silent, and can never suggest a flag clap itself would have
/// rejected for the same lowercase input.
pub(crate) fn jaro_ci(a: &str, b: &str) -> f64 {
    let lower = |s: &str| -> Vec<char> { s.chars().flat_map(char::to_lowercase).collect() };
    let a = lower(a);
    let b = lower(b);
    let (a_len, b_len) = (a.len(), b.len());
    if a_len == 0 && b_len == 0 {
        return 1.0;
    }
    if a_len == 0 || b_len == 0 {
        return 0.0;
    }
    if a_len == 1 && b_len == 1 {
        return if a[0] == b[0] { 1.0 } else { 0.0 };
    }
    let search_range = (a_len.max(b_len) / 2).saturating_sub(1);
    let mut b_consumed = vec![false; b_len];
    let mut matches = 0.0_f64;
    let mut transpositions = 0.0_f64;
    let mut b_match_index = 0_usize;
    for (i, &a_elem) in a.iter().enumerate() {
        let min_bound = i.saturating_sub(search_range);
        let max_bound = (b_len - 1).min(i + search_range);
        if min_bound > max_bound {
            continue;
        }
        for (j, &b_elem) in b.iter().enumerate() {
            if min_bound <= j && j <= max_bound && a_elem == b_elem && !b_consumed[j] {
                b_consumed[j] = true;
                matches += 1.0;
                if j < b_match_index {
                    transpositions += 1.0;
                }
                b_match_index = j;
                break;
            }
        }
    }
    if matches == 0.0 {
        0.0
    } else {
        (1.0 / 3.0)
            * ((matches / a_len as f64)
                + (matches / b_len as f64)
                + ((matches - transpositions) / matches))
    }
}

/// Closest long-flag name by case-insensitive Jaro (clap's > 0.7
/// confidence threshold), or `None`. Input and candidates are BARE
/// names (no leading dashes).
///
/// Used ONLY as the fallback when clap's own case-sensitive engine
/// found nothing. Ties resolve to the LAST candidate in declaration
/// order — clap's own engine inserts equal-confidence candidates in
/// iteration order and pops the last, so the lowercase twin of a
/// rescued typo suggests the same flag clap would have suggested.
pub(crate) fn closest_long_flag_ci(input: &str, candidates: &[&str]) -> Option<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }
    let mut best: Option<(String, f64)> = None;
    for candidate in candidates {
        let confidence = jaro_ci(trimmed, candidate);
        if confidence <= 0.7 {
            continue;
        }
        match &best {
            // `>=` not `>`: later candidates win ties, mirroring
            // clap's ascending-sort-then-pop tie-break.
            None => best = Some(((*candidate).to_string(), confidence)),
            Some((_, c)) if confidence >= *c => {
                best = Some(((*candidate).to_string(), confidence));
            }
            _ => {}
        }
    }
    best.map(|(name, _)| name)
}

#[cfg(test)]
#[path = "../../test/cli/suggestion_tests.rs"]
mod tests;
