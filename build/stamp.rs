// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The build stamp's reproducibility helpers (night-frontier-2B):
//! the epoch law (SOURCE_DATE_EPOCH honored, the wall clock the
//! documented fallback) and the pure unix-seconds -> stamp
//! formatter. Pure move out of build.rs (the 600-line LOC law). The
//! former FNV-1a lockfile fingerprint is retired
//! (night-critical-estate-2): no runtime consumer ever read it, and
//! the owner's standard admits no custom fingerprint systems.

/// The reproducible-build epoch law (night-frontier-2B): the build
/// timestamp honors `SOURCE_DATE_EPOCH` — the reproducible-builds
/// standard's own variable — when the environment carries a valid
/// value, and falls back to the wall clock otherwise. Returns the
/// seconds AND the clock that answered, so the stamp can name its
/// own source; a machine that pins the epoch renders the same stamp
/// bytes as any other machine pinning it.
pub(super) fn build_epoch_secs() -> (i64, &'static str) {
    if let Some(epoch) = source_date_epoch() {
        return (epoch, "SOURCE_DATE_EPOCH");
    }
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|d| i64::try_from(d.as_secs()).ok())
        .unwrap_or(0);
    (secs, "wall-clock")
}

/// The `SOURCE_DATE_EPOCH` parse (the reproducible-builds contract,
/// the strict reading): decimal digits only — no sign, no spaces, no
/// empty value. An absent or malformed value answers `None` and the
/// wall clock takes over, exactly as the standard prescribes: a
/// malformed pin must never silently shift the date, it must be
/// visibly ignored.
fn source_date_epoch() -> Option<i64> {
    let raw = std::env::var_os("SOURCE_DATE_EPOCH")?;
    let text = raw.to_str()?;
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse::<i64>().ok()
}

/// The rustc that compiled this binary (night-cybergym-13, the
/// zyntralium doctor parity): runs `RUSTC --version` against the
/// compiler cargo itself drives, answering the "rustc 1.101.0
/// (4fe83d837 2026-12-22)" shape the sibling's doctor prints.
/// "unknown" only when the compiler could not answer — which cannot
/// produce a binary either.
pub(super) fn rustc_version_report() -> String {
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    std::process::Command::new(rustc)
        .arg("--version")
        .output()
        .ok()
        .filter(|out| out.status.success())
        .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".to_string())
}

/// Pure formatting function — takes unix-epoch seconds and returns
/// `YYYY-MM-DD HH:MMZ` (ISO 8601, UTC; night-pro-1 aligns the stamp
/// with the flagship's format, replacing the US-ambiguous
/// `M/D/YYYY HH:MM (UTC)` shape). Separated from `format_build_time_utc` so the
/// algorithm is unit-testable without depending on the wall clock.
///
/// Algorithm: split `total_secs` into days + seconds-of-day, then use
/// Howard Hinnant's `civil_from_days` algorithm
/// (http://howardhinnant.github.io/date_algorithms.html) to convert
/// days-since-epoch to (year, month, day). All arithmetic is on `i64` to
/// avoid unsigned-underflow issues when subtracting the 719468-day shift
/// constant. The runtime twin of this core lives in
/// `src/info/clock.rs` (the log timestamp lane) — the pairing is
/// deliberate: zero time crates on both surfaces.
pub(super) fn format_unix_secs_as_build_time(total_secs: i64) -> String {
    let days_since_epoch = total_secs.div_euclid(86_400);
    let secs_of_day = total_secs.rem_euclid(86_400);
    let hour = secs_of_day / 3_600;
    let minute = (secs_of_day % 3_600) / 60;

    let (year, month, day) = civil_from_days(days_since_epoch);

    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}Z")
}

/// Howard Hinnant's `civil_from_days`: converts days-since-1970-01-01
/// to (year, month, day) in the proleptic Gregorian calendar.
/// http://howardhinnant.github.io/date_algorithms.html#civil_from_days
fn civil_from_days(days_since_epoch: i64) -> (i64, u32, u32) {
    let z = days_since_epoch + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097; // [0, 146096]
    let yoe = (doe - doe / 1_460 + doe / 36_524) / 365; // [0, 399]
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let d = doy - (153 * mp + 2) / 5 + 1; // [1, 31]
    let m = if mp < 10 { mp + 3 } else { mp - 9 }; // [1, 12]
    let year = if m <= 2 { y + 1 } else { y };
    (year, m as u32, d as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_time_format_matches_known_unix_epochs() {
        // UNIX epoch: 1970-01-01 00:00:00 UTC.
        assert_eq!(format_unix_secs_as_build_time(0), "1970-01-01 00:00Z");

        // 2000-01-01 00:00:00 UTC = 946_684_800 seconds since epoch.
        assert_eq!(
            format_unix_secs_as_build_time(946_684_800),
            "2000-01-01 00:00Z"
        );

        // 2024-02-29 12:34:00 UTC = 1_709_210_040 seconds since epoch.
        // Leap-day boundary check — Feb 29 must not roll to Mar 1.
        assert_eq!(
            format_unix_secs_as_build_time(1_709_210_040),
            "2024-02-29 12:34Z"
        );

        // 2026-08-04 15:30:00 UTC = 1_785_857_400 seconds since epoch.
        assert_eq!(
            format_unix_secs_as_build_time(1_785_857_400),
            "2026-08-04 15:30Z"
        );
    }

    #[test]
    fn build_time_format_truncates_sub_minute_seconds() {
        // 1_709_210_440 = 2024-02-29 12:40:40 UTC: the 40 sub-minute
        // seconds are dropped (minute precision), never rounded up.
        assert_eq!(
            format_unix_secs_as_build_time(1_709_210_440),
            "2024-02-29 12:40Z"
        );
    }

    #[test]
    fn build_time_format_handles_negative_seconds_gracefully() {
        // Pre-epoch timestamps (negative seconds) should still produce
        // a valid proleptic Gregorian date via the algorithm's signed
        // arithmetic, not panic or underflow. -60 = 1969-12-31 23:59 UTC.
        let result = format_unix_secs_as_build_time(-60);
        assert!(
            result.ends_with('Z'),
            "negative-epoch result should still be Z-suffixed: {result}"
        );
        assert!(
            result.contains("1969"),
            "negative-epoch result should land in 1969: {result}"
        );
    }

    #[test]
    fn source_date_epoch_parses_decimal_digits_only() {
        // The vector rides the build through env-var injection, and
        // this suite runs with a neutral environment, so the parse
        // helper is exercised through a temporary override.
        // SAFETY: single-threaded test binary, no other reader of the
        // variable in this process.
        unsafe { std::env::set_var("SOURCE_DATE_EPOCH", "1_785_857_400") };
        assert_eq!(source_date_epoch(), None);
        // SAFETY: single-threaded test binary, no other reader of the
        // variable in this process (the valid-vector leg).
        unsafe { std::env::set_var("SOURCE_DATE_EPOCH", "1785857400") };
        assert_eq!(source_date_epoch(), Some(1_785_857_400));
        // The strict reading: a sign, a space, an empty value — the
        // standard's malformed-input law is "ignore, never shift the
        // date".
        for hostile in ["-1", " 1785857400", "1785857400 ", "", "+5"] {
            // SAFETY: single-threaded test binary, no other reader of
            // the variable in this process (the hostile-vector leg).
            unsafe { std::env::set_var("SOURCE_DATE_EPOCH", hostile) };
            assert_eq!(source_date_epoch(), None, "hostile value: {hostile}");
        }
        // A value past i64 is malformed by the same law.
        // SAFETY: single-threaded test binary, no other reader of the
        // variable in this process (the overflow-vector leg).
        unsafe { std::env::set_var("SOURCE_DATE_EPOCH", "9".repeat(30)) };
        assert_eq!(source_date_epoch(), None);
        // SAFETY: single-threaded test binary, no other reader of the
        // variable in this process (the teardown restores the neutral
        // environment the suite started in).
        unsafe { std::env::remove_var("SOURCE_DATE_EPOCH") };
        assert_eq!(source_date_epoch(), None);
    }
}
