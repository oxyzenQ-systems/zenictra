// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

// version_report_tests.rs — the cli/mod.rs test pins (the zelynic
// Pattern C test tree: every *.rs test file lives under the crate's
// test/ directory, wired via #[path]). Re-cut at
// night-critical-estate-2 for the identity report. The module
// position is unchanged, so super::* still resolves.

use super::*;

/// Test-local minimal strip for the only escape shapes this crate
/// emits: ESC ... m spans. The header pin rides the de-spanned text so
/// the equality holds on both sides of the color gate.
fn strip_brand_spans(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut in_span = false;
    for ch in line.chars() {
        if ch == '\x1b' {
            in_span = true;
        } else if in_span {
            if ch == 'm' {
                in_span = false;
            }
        } else {
            out.push(ch);
        }
    }
    out
}

#[test]
fn version_report_carries_the_identity_line_contract() {
    let body = version_body_with(fixture_digest());
    // The geometry (night-critical-estate-15): every fact row is the
    // identity row — the label padded to fifteen columns, one space.
    for (label, value) in [
        ("Build:", crate::info::build::build_label()),
        (
            "Owner:",
            crate::info::identity::author_display().to_string(),
        ),
        ("Publisher:", crate::info::identity::PUBLISHER.to_string()),
    ] {
        let row = crate::output::row(label, &value);
        let count = body.matches(&row).count();
        assert_eq!(count, 1, "row must appear exactly once: {row:?}");
    }
    for line in ["License:", "Copyright:"] {
        let count = body.lines().filter(|l| l.contains(line)).count();
        assert_eq!(count, 1, "line must appear exactly once: {line}");
    }
    for retired in [
        "Official Build",
        "Depth-matrix",
        "Signature:",
        "AUTHENTIC",
        "TAMPERED",
    ] {
        assert!(
            !body.contains(retired),
            "no verdict wording may return: {retired}"
        );
    }
    let lines: Vec<&str> = body.lines().collect();
    let position = |prefix: &str| {
        lines
            .iter()
            .position(|l| l.starts_with(prefix))
            .unwrap_or_else(|| panic!("{prefix} line present: {lines:?}"))
    };
    let order = [
        position("Build:"),
        position("Commit:"),
        position("Build-time:"),
        position("Compiler:"),
        position("eBPF rustc:"),
        position("bpf-linker:"),
        position("Owner:"),
        position("Publisher:"),
        position("License:"),
        position("Source:"),
        position("Binary SHA-256:"),
        position("Copyright:"),
    ];
    assert!(
        order.windows(2).all(|w| w[0] < w[1]),
        "documented order, got {order:?}"
    );
    // One row per fact, no blank line inside the body, and the digest
    // on its own row — the supplied digest verbatim; a named failure
    // renders as a named absence, never as a digest.
    assert!(!body.contains("\n\n"), "compact: {body:?}");
    assert!(body.contains(&format!("Binary SHA-256: {}", "ab".repeat(32))));
    let absent = version_body_with(Err("cannot open the image".into()));
    assert!(absent.contains("Binary SHA-256: unavailable: cannot open the image"));
}

#[test]
fn version_report_identity_lines_come_from_the_canonical_module() {
    let body = version_body_with(fixture_digest());
    assert!(body.contains(&crate::output::row(
        "Owner:",
        crate::info::identity::author_display()
    )));
    assert!(body.contains(&crate::output::row(
        "Publisher:",
        crate::info::identity::PUBLISHER
    )));
    assert!(body.contains(&crate::output::row(
        "Source:",
        crate::info::identity::REPOSITORY
    )));
    // The final row's value is DERIVED from the canonical masterclass
    // constant - the record's field and the report's last row cannot
    // drift apart.
    assert!(body.contains(&crate::output::row(
        "Copyright:",
        crate::info::identity::copyright_value()
    )));
    assert!(body.contains(&crate::output::row(
        "License:",
        crate::info::identity::LICENSE_SPDX
    )));
    // The toolchain rows are the compile-time stamps — the userspace
    // rustc cargo drove, the eBPF nightly and the bpf-linker the
    // build script bound in — never literals maintained beside them.
    let toolchain = crate::info::build::Toolchain::current();
    assert!(
        toolchain.ebpf_rustc.is_some(),
        "the test build stamps the eBPF toolchain"
    );
    assert!(
        toolchain.bpf_linker.is_some(),
        "the test build stamps the bpf-linker"
    );
    for (label, value) in [
        ("Compiler:", toolchain.rustc),
        ("eBPF rustc:", toolchain.ebpf_rustc.unwrap_or_default()),
        ("bpf-linker:", toolchain.bpf_linker.unwrap_or_default()),
    ] {
        assert!(body.contains(&crate::output::row(label, value)), "{label}");
    }
}

/// The Binary SHA-256 block carries a 64-hex digest of THIS test
/// image — the fingerprint law: computed on request, lowercase hex,
/// equal to an independent read of the image.
/// A fixture digest: the render tests are pure and read no file.
fn fixture_digest() -> Result<String, String> {
    Ok("ab".repeat(32))
}

#[test]
#[cfg_attr(
    miri,
    ignore = "real file I/O - the executable digest reads the running image"
)]
fn the_binary_digest_block_is_a_sha256_fingerprint() {
    let body = version_body();
    let digest = body
        .lines()
        .find_map(|l| l.strip_prefix("Binary SHA-256: "))
        .expect("the digest row present");
    assert_eq!(digest.len(), 64, "{digest}");
    assert!(
        digest
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()),
        "{digest}"
    );
    let expected = crate::info::digest::file_sha256(std::path::Path::new("/proc/self/exe"))
        .expect("the test image hashes");
    assert_eq!(digest, expected);
}

#[test]
fn license_line_is_the_contiguous_bytes_the_release_probe_greps() {
    // The row: the label, whitespace only, the manifest's own SPDX
    // expression to the end of the line — the shape the release
    // probe greps (`^License:[[:space:]]+AGPL-...$`), assembled once.
    let line = license_line();
    let (label, value) = line
        .trim_end()
        .split_once(char::is_whitespace)
        .expect("a label");
    assert_eq!(label, "License:");
    assert_eq!(value.trim_start(), "AGPL-3.0-only OR LicenseRef-Commercial");
    assert!(line.ends_with('\n'));
    assert!(version_body_with(fixture_digest()).contains(&line));
}

/// The copyright is the ABSOLUTE bottom of the report (the owner's
/// final micro-correction): the exact masterclass form, the last
/// output line, nothing after it — and the line is the canonical
/// identity module's own constant, never a re-typed copy.
#[test]
fn copyright_is_the_final_line_of_the_report() {
    let body = version_body_with(fixture_digest());
    let last = body.trim_end().lines().last().expect("a line");
    assert_eq!(
        last,
        "Copyright:      (c) 2025-2027 rezky_nightky (oxyzenQ)"
    );
    assert_eq!(
        last,
        crate::output::row("Copyright:", crate::info::identity::copyright_value()).trim_end()
    );
    // The printed shape: the print site trims the body's trailing
    // newline and adds one, so the terminal's last line is the
    // Copyright row exactly.
    let printed = format!(
        "{}\n{}\n",
        "header",
        version_body_with(fixture_digest()).trim_end_matches('\n')
    );
    assert!(printed.trim_end().ends_with(last));
    // The header block and the field block are separated by one blank
    // line (the owner's identity-card spec).
    assert!(body.starts_with('\n'));
}

/// The embedded record's copyright field keeps the masterclass form —
/// ONE contiguous literal, no colon after the Copyright word — the
/// canonical identity module's own constant; the report's final row
/// derives its `Copyright:` value from the same constant, so the two
/// cannot drift.
#[test]
fn copyright_line_is_the_masterclass_form() {
    assert_eq!(
        COPYRIGHT_LINE,
        "Copyright (c) 2025-2027 rezky_nightky (oxyzenQ)"
    );
    assert!(
        !COPYRIGHT_LINE.starts_with("Copyright:"),
        "the masterclass form carries no colon after the Copyright word"
    );
    assert!(std::ptr::eq(
        &COPYRIGHT_LINE,
        &crate::info::identity::COPYRIGHT_LINE
    ));
    assert_eq!(
        crate::info::identity::copyright_value(),
        "(c) 2025-2027 rezky_nightky (oxyzenQ)"
    );
}

/// The body is plain text — color wraps are the print site's
/// decision, never the payload's.
#[test]
fn version_report_body_is_plain_estate_parity() {
    let (_header, body) = version_report_payload_with(fixture_digest());
    assert!(
        !body.contains('\x1b'),
        "the -V payload must print plain — color wraps are the print \
         site's decision, never the payload's"
    );
}

/// The header payload is exactly the two brand lines — name+version,
/// then the tagline — and each line carries at most ONE brand span
/// (the single-line law). The equality rides the DE-SPANNED text: the
/// gate is environment law (Miri's isatty answer is nightly-dependent).
#[test]
fn version_report_header_is_two_single_brand_lines() {
    let (header, _body) = version_report_payload_with(fixture_digest());
    let mut lines = header.lines();
    let first = lines.next().expect("the name+version line");
    let second = lines.next().expect("the tagline line");
    assert!(lines.next().is_none(), "the header is exactly two lines");
    for line in [first, second] {
        let spans = line.matches('\x1b').count();
        assert!(
            spans == 0 || spans == 2,
            "one brand span per line, never a multi-line span: {line:?}"
        );
    }
    assert_eq!(
        strip_brand_spans(first),
        format!("zenictra: v{}", crate::info::identity::VERSION)
    );
    assert_eq!(strip_brand_spans(second), ABOUT);
}

#[test]
fn build_time_stamp_shape_is_iso8601_yyyy_mm_dd_hh_mm_z() {
    let body = version_body_with(fixture_digest());
    let line = body
        .lines()
        .find(|l| l.starts_with("Build-time:"))
        .expect("Build-time line present")
        .trim_start_matches("Build-time:")
        .trim();
    assert!(
        line == "unknown"
            || (line.len() == 17
                && line.as_bytes()[4] == b'-'
                && line.as_bytes()[7] == b'-'
                && line.as_bytes()[10] == b' '
                && line.ends_with('Z')),
        "ISO 8601 UTC minute shape or unknown, got: {line}"
    );
}

/// One renderer: the report is built only by `version_body`, and the
/// header it prints carries the same version constant the identity
/// module names.
#[test]
fn one_renderer_carries_the_version_constant() {
    let (header, body) = version_report_payload_with(fixture_digest());
    assert_eq!(
        strip_brand_spans(header.lines().next().unwrap()),
        format!("zenictra: v{}", crate::info::identity::VERSION)
    );
    assert!(body.contains(&crate::output::row(
        "Build:",
        &crate::info::build::build_label()
    )));
}
