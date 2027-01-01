// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The update check — `zenictra --check-update` (night-cybergym-8,
//! the zyntralium reference contract ported to zenictra's surface).
//!
//! The network surface is a plain curl round-trip against the
//! GitHub releases API (the one lane the estate already trusts for
//! the same verb in the sibling): NO dependency enters the tree —
//! curl is spawned with a 15 s cap, a named `User-Agent`, and the
//! API's own `Accept` header; the tag is extracted by a substring
//! parser (the serde law keeps the tree serde-free), compared as
//! semver, and SANITIZED before it ever reaches the terminal (the
//! same terminal-injection contract zyntralium's release-tag lane
//! carries: a MITM'd or compromised proxy response is in the
//! threat model even over TLS, because curl inherits the invoking
//! user's proxy environment).
//!
//! The two standing laws the port keeps:
//!
//! - **The root refusal** (NIGHT-hunt-11 in the reference): a
//!   privileged network round-trip buys nothing — curl inherits
//!   root's environment wholesale — so euid 0 is refused BEFORE any
//!   network I/O happens, with the re-run-without-sudo tip.
//! - **The hourly cooldown** (see [`cooldown`]): at most ONE
//!   completed exchange per hour per user — the agent-swarm
//!   mitigation the reference battery pins. A throttled invocation
//!   answers with a disclosed verdict and exit 0, never a second
//!   fetch; every failure fails open.

use std::io::IsTerminal as _;
use std::process::Command;

mod cooldown;

use cooldown::{cooldown_remaining, read_stamp, stamp_path, write_stamp};

const GITHUB_API_URL: &str =
    "https://api.github.com/repos/oxyzenQ-systems/zenictra/releases/latest";
const RELEASES_URL: &str = "https://github.com/oxyzenQ-systems/zenictra/releases/latest";

/// Root refusal for `--check-update` (the zyntralium contract).
///
/// The update check is a plain network fetch (curl against the
/// GitHub API): running it as root is a privileged network
/// round-trip that buys nothing — curl inherits root's environment
/// wholesale, and any future download step would plant root-owned
/// files into the invoking user's home. The guard refuses euid 0
/// before any network I/O happens.
///
/// Pure function of the euid fact so both the decision and the
/// wording are unit-pinned below.
fn root_refusal(euid_is_root: bool) -> Option<&'static str> {
    if euid_is_root {
        Some(
            "root refused — update check performs a network fetch, do not use sudo\n  \
             tip: re-run without sudo",
        )
    } else {
        None
    }
}

#[derive(Debug, PartialEq, Eq)]
enum UpdateStatus {
    UpToDate,
    UpdateAvailable,
    CurrentIsNewer,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct SemVer {
    major: u64,
    minor: u64,
    patch: u64,
}

impl SemVer {
    fn parse(version: &str) -> Option<Self> {
        let version = version.trim();
        let version = version.strip_prefix('v').unwrap_or(version);
        let version = version
            .split_once('-')
            .map_or(version, |(stable, _)| stable);
        let mut parts = version.split('.');
        let major = parts.next()?.parse().ok()?;
        let minor = parts.next()?.parse().ok()?;
        let patch = parts.next()?.parse().ok()?;
        if parts.next().is_some() {
            return None;
        }
        Some(Self {
            major,
            minor,
            patch,
        })
    }
}

fn normalize_version(version: &str) -> String {
    let version = version.trim();
    if version.starts_with('v') {
        version.to_string()
    } else {
        format!("v{version}")
    }
}

fn compare_versions(current: &str, latest: &str) -> UpdateStatus {
    match (SemVer::parse(current), SemVer::parse(latest)) {
        (Some(current), Some(latest)) if current == latest => UpdateStatus::UpToDate,
        (Some(current), Some(latest)) if current > latest => UpdateStatus::CurrentIsNewer,
        _ => UpdateStatus::UpdateAvailable,
    }
}

fn extract_tag_name(json: &str) -> Option<String> {
    let key = "\"tag_name\"";
    let rest = json.get(json.find(key)? + key.len()..)?;
    let rest = rest.trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn curl_failure(code: i32) -> &'static str {
    match code {
        6 => "DNS resolution failed",
        7 => "connection refused",
        28 => "network request timed out",
        35 => "SSL/TLS handshake failed",
        _ => "network request failed",
    }
}

fn http_failure(code: u16) -> &'static str {
    match code {
        403 => "GitHub API request was rate-limited or forbidden",
        404 => "no latest GitHub release found for oxyzenQ-systems/zenictra",
        _ => "GitHub API returned an unexpected error",
    }
}

/// Replace every control character AND the Unicode bidi formatting
/// family (the Trojan-Source class, U+202A..=U+202E and
/// U+2066..=U+2069) with '?' — the zyntralium `sanitize_comm`
/// contract, update-local here because zenictra has no /proc comm
/// surface; the release tag is this module's one untrusted network
/// string. A tag carrying OSC 52 (clipboard rewrite), ANSI
/// corruption, a forged newline, or an RLO direction-flip all die at
/// this boundary.
fn sanitize_release_tag(raw: &str) -> String {
    if raw.chars().any(needs_sanitize) {
        raw.chars()
            .map(|c| if needs_sanitize(c) { '?' } else { c })
            .collect()
    } else {
        raw.to_string()
    }
}

/// The substitution predicate: every control character (Rust's C0 +
/// DEL + C1 via `char::is_control`) AND the bidi formatting family
/// `is_control` does not catch. Separated so the test tree can pin
/// each family independently.
#[inline]
fn needs_sanitize(c: char) -> bool {
    if c.is_control() {
        return true;
    }
    matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

/// The family report field shape (`  Label:<pad> value`) — the same
/// column contract the zyntralium update report carries, so the two
/// siblings' surfaces read as one family.
fn field(label: &str, value: &str) -> String {
    format!("  {:<11} {}", label, value)
}

/// The verdict word the throttled lane paints: the countdown floors,
/// and the last minute reads "under a minute" — the reference's
/// frozen-minute fix (a div read stays at "60 minute(s)" for the
/// whole first minute; the owner reads a stuck number).
fn throttle_window(remaining: u64) -> String {
    if remaining < 60 {
        "under a minute".to_string()
    } else {
        format!("{} minute(s)", remaining / 60)
    }
}

pub fn check_update(current_version: &str) -> Result<(), String> {
    // Privilege guard first: refuse euid 0 before any network I/O —
    // this is the mirror image of the eBPF handlers' ensure_root()
    // ladder, applied to the one command where root is the hazard
    // instead of the requirement.
    if let Some(refusal) = root_refusal(nix::unistd::geteuid().is_root()) {
        return Err(refusal.to_string());
    }

    // The swarm bound: at most one completed network exchange per
    // hour per user. An agent looped into this command gets one
    // fetch, then disclosed throttles. Fail-open: a missing or
    // broken stamp means the check proceeds.
    let now_secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let stamp = stamp_path(
        std::env::var("XDG_RUNTIME_DIR").ok().as_deref(),
        nix::unistd::geteuid().as_raw(),
    );
    if let Some(last_fetch) = read_stamp(&stamp)
        && let Some(remaining) = cooldown_remaining(now_secs, last_fetch)
    {
        print_report(None, None, Some(remaining));
        return Ok(());
    }

    // The honest slow-path lane: a 15 s network load must not sit
    // silent on a terminal (a silent fetch reads as a hang). One
    // plain line, nothing before it — the reference's piped-run law
    // (a captured stream never sees narration, so the piped output
    // is the report alone, byte for byte) and zenictra's own
    // no-spinner law; the verdict banner prints after, from a fresh
    // line.
    if std::io::stdout().is_terminal() {
        crate::output::print_stdout_line("checking for updates (up to 15 s)...");
    }
    let output = Command::new("curl")
        .args([
            // --disable comes FIRST and reads no ~/.curlrc (night-oQs-1):
            // a user config carrying `insecure` silently turned off the
            // TLS verification this probe's whole verdict rests on.
            "--disable",
            "--silent",
            // --location follows the API's 301 when a repository moves
            // (owner rename or org transfer) so the probe survives both.
            "--location",
            // A redirect may follow, but only to https; and the answer
            // is a small JSON document — a larger body is not the API.
            "--proto",
            "=https",
            "--max-filesize",
            "1048576",
            "--max-time",
            "15",
            "--header",
            "Accept: application/vnd.github+json",
            "--header",
            "User-Agent: zenictra",
            "--write-out",
            "\n%{http_code}",
            GITHUB_API_URL,
        ])
        .output()
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                "curl is not available on PATH".to_string()
            } else {
                format!("failed to run curl: {e}")
            }
        })?;

    if !output.status.success() {
        // Infra failure (DNS, timeout, refused): no exchange
        // completed, no stamp — a transient failure must not
        // suppress the retry the throttled verdict would deny.
        return Err(curl_failure(output.status.code().unwrap_or(-1)).to_string());
    }

    // A completed exchange (curl exit 0 — a real request reached the
    // remote, success or HTTP error): the window starts here, so a
    // rate-limited (403) storm throttles itself after one round
    // trip.
    write_stamp(&stamp, now_secs);

    let raw =
        String::from_utf8(output.stdout).map_err(|_| "response was not valid UTF-8".to_string())?;
    let (body, status) = raw
        .rsplit_once('\n')
        .ok_or_else(|| "GitHub API response was malformed".to_string())?;
    let status = status.trim().parse::<u16>().unwrap_or(0);
    if status != 200 {
        return Err(http_failure(status).to_string());
    }

    let latest_tag = extract_tag_name(body)
        .ok_or_else(|| "could not parse latest release tag from GitHub response".to_string())?;
    // The tag is an untrusted NETWORK string printed to the owner's
    // terminal — OSC 52 clipboard rewrites, ANSI corruption, forged
    // output lines, and the bidi direction-flips all die at this
    // boundary; the tag never reaches the terminal raw.
    let latest_tag = sanitize_release_tag(&latest_tag);

    print_report(Some(current_version), Some(&latest_tag), None);
    Ok(())
}

/// The branded report (pure, split so the test tree can pin the
/// throttle shape without a network): the family banner, then the
/// fact rows. `latest` is `None` and `throttle` is `Some(remaining)`
/// exactly on the throttled lane; the verdict lane carries both
/// versions.
fn print_report(current: Option<&str>, latest: Option<&str>, throttle: Option<u64>) {
    crate::output::print_stdout_line(&crate::output::section("zenictra Update Check"));
    crate::output::print_stdout_line("");
    if let Some(remaining) = throttle {
        crate::output::print_stdout_line(&field(
            "Status:",
            &format!(
                "{} — the hourly window closes in {}",
                crate::output::warn_line("throttled"),
                throttle_window(remaining)
            ),
        ));
        crate::output::print_stdout_line(&field("Source:", RELEASES_URL));
        return;
    }
    let (current, latest) = match (current, latest) {
        (Some(c), Some(l)) => (c, l),
        // The report is only ever called with both (the verdict
        // lane) or with the throttle (above); a mismatched call is
        // a programming error the field shapes refuse silently-empty.
        _ => return,
    };
    crate::output::print_stdout_line(&field("Current:", &normalize_version(current)));
    crate::output::print_stdout_line(&field("Latest:", &normalize_version(latest)));
    let status_line = match compare_versions(current, latest) {
        UpdateStatus::UpToDate => crate::output::ok_line("up to date"),
        UpdateStatus::UpdateAvailable => crate::output::warn_line("update available"),
        UpdateStatus::CurrentIsNewer => "current is newer than latest release".to_string(),
    };
    crate::output::print_stdout_line(&field("Status:", &status_line));
    crate::output::print_stdout_line(&field("Source:", RELEASES_URL));
}

#[cfg(test)]
#[path = "../../test/update/update_tests.rs"]
mod tests;
