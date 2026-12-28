// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The setup command's RENDER half (night-cybercryo-3, the 600-LOC
//! split): the ledger, the --emit surface, the check and JSON
//! reports — moved verbatim from setup.rs, which keeps the probe
//! types and the probe rows. One concern per file: setup.rs asks
//! the machine; this file speaks the answer.

use super::{
    ATTACH_UNIT, ATTACH_UNIT_PATH, CONTRACT_LINE, HANDOVER_PATH_UNIT, HANDOVER_PATH_UNIT_PATH,
    HANDOVER_SERVICE_UNIT, HANDOVER_SERVICE_UNIT_PATH, NEVER_DOES, Section, UDEV_RULE,
    UDEV_RULE_PATH, blake3_hex, probe_rows,
};
use crate::output::{
    error, fail_line, ok_line, print_stdout_line, print_stdout_raw, section, tip_line,
};

/// Run the setup verb. The exit code: 0 when every probe verdict is
/// OK (or the surface is a pure print), 1 when any is not, 2 on an
/// unknown --emit section.
pub fn run(check: bool, emit: Option<String>, json: bool) -> i32 {
    if let Some(flag) = emit {
        let Some(section) = Section::from_flag(&flag) else {
            // By value: error's argument is generic (impl AsRef<str>),
            // so a borrowed format! is a needless borrow (clippy's
            // own words). The did-you-mean tip rides the same labeled
            // block (night-masterzen-1: the closest-match engine in
            // crate::cli::suggestion scores the section vocabulary —
            // a typo'd unsafe input gets the name the flag accepts,
            // never a bare refusal).
            let tip = crate::cli::suggestion::closest_value_match(&flag, Section::VALUES)
                .map(|best| format!("\ntip: did you mean \"{best}\"?"))
                .unwrap_or_default();
            error(format!(
                "unknown --emit section: {flag} (the vocabulary: {}){tip}",
                Section::NAMES
            ));
            return 2;
        };
        emit_section(section);
        return 0;
    }
    if json {
        print_stdout_raw(&report_json());
        let all_ok = probe_rows().iter().all(|r| r.verdict.is_ok());
        return if all_ok { 0 } else { 1 };
    }
    if check {
        print_stdout_line(&section("zenictra setup check"));
        print_stdout_line(CONTRACT_LINE);
        print_stdout_raw("\n");
        let rows = probe_rows();
        for row in &rows {
            print_stdout_line(&row.line());
        }
        let all_ok = rows.iter().all(|r| r.verdict.is_ok());
        print_stdout_raw("\n");
        if all_ok {
            print_stdout_line(&ok_line(
                "verdict: every row OK — the machine matches the ledger",
            ));
        } else {
            print_stdout_line(&fail_line(
                "verdict: rows above are not all OK — the ledger's [4] block plants the missing ones",
            ));
        }
        return if all_ok { 0 } else { 1 };
    }

    // The full ledger.
    print_stdout_line(&section("zenictra setup ledger"));
    print_stdout_line(CONTRACT_LINE);
    print_stdout_raw("\n");

    print_stdout_line("[1] The kernel prerequisites (probed read-only)");
    let rows = probe_rows();
    for row in rows.iter().take(5) {
        print_stdout_line(&format!("    {}", row.line()));
    }
    print_stdout_raw("\n");

    print_stdout_line("[2] The udev uaccess rule (the canonical file)");
    print_stdout_line(&format!("    path:   {UDEV_RULE_PATH}"));
    print_stdout_line(&format!("    blake3: {}", blake3_hex(UDEV_RULE)));
    print_stdout_line("    content (verbatim — `--emit udev` prints these exact bytes):");
    print_file(UDEV_RULE, "    ");
    print_stdout_raw("\n");

    print_stdout_line("[3] The systemd units (the canonical files)");
    // night-cafe-4, the staleness audit's catch: the README and the
    // module doc promise every canonical file's blake3; the block
    // printed paths alone. The fingerprints are here now — one line
    // a unit — and --emit remains the content's door (the units'
    // bodies are long; the ledger names their bytes by hash, the
    // packager redirects the exact ones).
    print_stdout_line(&format!(
        "    attach:        {}\n    blake3:        {}",
        ATTACH_UNIT_PATH,
        blake3_hex(ATTACH_UNIT)
    ));
    print_stdout_line(&format!(
        "    handover path: {}\n    blake3:        {}",
        HANDOVER_PATH_UNIT_PATH,
        blake3_hex(HANDOVER_PATH_UNIT)
    ));
    print_stdout_line(&format!(
        "    handover svc:  {}\n    blake3:        {}",
        HANDOVER_SERVICE_UNIT_PATH,
        blake3_hex(HANDOVER_SERVICE_UNIT)
    ));
    print_stdout_line(
        "    content: `--emit attach | handover-path | handover-service` prints the exact bytes",
    );
    print_stdout_raw("\n");

    print_stdout_line("[4] The commands to run (copy-paste — the binary never runs these)");
    print_stdout_line(&format!(
        "    zenictra setup --emit udev | sudo tee {UDEV_RULE_PATH}"
    ));
    // night-cafe-4, the staleness audit's catch: the block printed
    // the path-form trigger while the udev rule's own comment, the
    // hand-over unit and every diagnosis lane spell the
    // subsystem form — the same device, but the rule's comment
    // promises setup names "this exact command". One spelling
    // everywhere now.
    print_stdout_line(
        "    sudo udevadm control --reload-rules && \\
sudo udevadm trigger --subsystem-match=misc --sysname-match=uinput",
    );
    print_stdout_line(&format!(
        "    zenictra setup --emit attach | sudo tee {ATTACH_UNIT_PATH}"
    ));
    print_stdout_line(&format!(
        "    zenictra setup --emit handover-path | sudo tee {HANDOVER_PATH_UNIT_PATH}"
    ));
    print_stdout_line(&format!(
        "    zenictra setup --emit handover-service | sudo tee {HANDOVER_SERVICE_UNIT_PATH}"
    ));
    print_stdout_line("    sudo systemctl daemon-reload");
    // night-cafe-4: the bare `start zenictra-attach` after
    // `enable --now` retired — --now already starts the unit, and a
    // redundant command in the copy-paste block is the stale
    // decoration class the owner's own law refuses.
    print_stdout_line("    sudo systemctl enable --now zenictra-attach zenictra-handover.path");
    print_stdout_raw("\n");

    print_stdout_line("[5] Verify");
    print_stdout_line("    zenictra setup --check   (exit 0 when every row is OK)");
    print_stdout_line("    getfacl /dev/uinput      (the active seat user must show rw-)");
    print_stdout_line("    zenictra status          (the tap, the gate, the player)");
    print_stdout_raw("\n");

    print_stdout_line("[6] What the binary will never do");
    for line in NEVER_DOES {
        print_stdout_line(&format!("    {line}"));
    }
    print_stdout_raw("\n");
    print_stdout_line(&tip_line(
        "a packager redirects --emit straight into the package root; the bytes and \
         the blake3 lines above are the proof they are the canonical ones",
    ));
    0
}

/// One file's content, indented for the ledger body (the copy the
/// eye reads; the unindented bytes come from --emit).
pub(crate) fn print_file(content: &str, pad: &str) {
    for line in content.lines() {
        if line.is_empty() {
            print_stdout_raw("\n");
        } else {
            print_stdout_raw(pad);
            print_stdout_line(line);
        }
    }
}

/// The --emit surface: single sections print the bytes VERBATIM
/// (pipe-clean — `| sudo tee <path>` lands the canonical file);
/// the multi-file sections prefix each file with a comment
/// separator naming its target path, so the packager can split.
pub(crate) fn emit_section(section: Section) {
    match section {
        Section::Udev => print_stdout_raw(UDEV_RULE),
        Section::Attach => print_stdout_raw(ATTACH_UNIT),
        Section::HandoverPath => print_stdout_raw(HANDOVER_PATH_UNIT),
        Section::HandoverService => print_stdout_raw(HANDOVER_SERVICE_UNIT),
        Section::Systemd | Section::All => {
            let files: &[(&str, &str)] = if section == Section::All {
                &[
                    (UDEV_RULE_PATH, UDEV_RULE),
                    (ATTACH_UNIT_PATH, ATTACH_UNIT),
                    (HANDOVER_PATH_UNIT_PATH, HANDOVER_PATH_UNIT),
                    (HANDOVER_SERVICE_UNIT_PATH, HANDOVER_SERVICE_UNIT),
                ]
            } else {
                &[
                    (ATTACH_UNIT_PATH, ATTACH_UNIT),
                    (HANDOVER_PATH_UNIT_PATH, HANDOVER_PATH_UNIT),
                    (HANDOVER_SERVICE_UNIT_PATH, HANDOVER_SERVICE_UNIT),
                ]
            };
            for (path, content) in files {
                print_stdout_raw(&format!("# >>> {path}\n"));
                print_stdout_raw(content);
                print_stdout_raw("# <<<\n");
            }
        }
    }
}

/// Escape one string into JSON string bytes (the machine surface
/// stays honest: control bytes named, quotes and backslashes
/// carried).
pub(crate) fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// The JSON verdict surface: one flat object — the canonical files'
/// blake3 fingerprints, then every probe row by name and verdict.
pub(crate) fn report_json() -> String {
    let rows = probe_rows();
    let mut out = String::from(
        "{\n  \"contract\": \"read-only ledger — this binary never writes system files\",\n",
    );
    out.push_str(&format!(
        "  \"udev_blake3\": \"{}\",\n",
        blake3_hex(UDEV_RULE)
    ));
    out.push_str(&format!(
        "  \"attach_unit_blake3\": \"{}\",\n",
        blake3_hex(ATTACH_UNIT)
    ));
    out.push_str(&format!(
        "  \"handover_path_blake3\": \"{}\",\n",
        blake3_hex(HANDOVER_PATH_UNIT)
    ));
    out.push_str(&format!(
        "  \"handover_service_blake3\": \"{}\",\n",
        blake3_hex(HANDOVER_SERVICE_UNIT)
    ));
    out.push_str("  \"rows\": [\n");
    let mut first = true;
    for row in &rows {
        if !first {
            out.push_str(",\n");
        }
        first = false;
        out.push_str(&format!(
            "    {{\"name\": \"{}\", \"verdict\": \"{}\", \"note\": \"{}\"}}",
            json_escape(&row.label),
            row.verdict.as_str(),
            json_escape(&row.note)
        ));
    }
    out.push_str("\n  ]\n}\n");
    out
}
