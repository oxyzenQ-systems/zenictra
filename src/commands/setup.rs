// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! `zenictra setup` — the setup LEDGER (night-frontier-Z8): the
//! recipe a machine needs, PRINTED — never applied. The owner's
//! opsec call: the binary stays a reader. It does not write /etc,
//! does not run sudo, does not enable units, does not touch the
//! /dev/uinput ACLs. The user (or a packager) reads the ledger and
//! runs the commands themselves, so every mutation a machine ever
//! receives is a keystroke its owner chose — the installer's
//! convenience without the installer's surface.
//!
//! The four canonical system files ride the binary itself
//! (include_str!, the single-source law: the bytes in
//! scripts/package/ and assets/ ARE the bytes the ledger prints,
//! hashes, and would emit — there is no second copy to drift). The
//! ledger therefore answers the whole question alone: a user with
//! just this binary on a fresh machine can plant the udev grant
//! and the three systemd units without ever fetching the repo.
//!
//! Four surfaces, one truth:
//!
//! - `zenictra setup` — the full ledger: the read-only kernel
//!   probes, each canonical file's path, blake3, and content, the
//!   copy-paste command block, and the never-does contract.
//! - `zenictra setup --check` — only the probes, honestly
//!   verdict-ed (`OK` / `MISSING` / `STALE` / `DENIED` /
//!   `INCONCLUSIVE`), exit 0 when every row is OK, 1 otherwise —
//!   scriptable, fail-loud, never a silent fallback verdict.
//! - `zenictra setup --emit <section>` — one canonical file
//!   verbatim (or the unit set, separator-prefixed), for the
//!   packager's redirection: `--emit udev | sudo tee <path>`.
//! - `zenictra setup --json` — the same verdicts as --check,
//!   machine-readable.
//!
//! The capability probe is the honest one: the uinput row does not
//! parse ACL text, it tries to OPEN /dev/uinput for writing — the
//! exact capability `on` needs, named by its refusal (EACCES: the
//! uaccess grant has not landed or no local seat holds it).

use crate::ebpf::floor::kernel_floor_verdict;
use crate::ebpf::loader;
use crate::ebpf::pin;
use crate::output::{
    error, fail_line, ok_line, print_stdout_line, print_stdout_raw, section, tip_line, warn_line,
};

// ── The canonical system files, single-sourced ──────────────────
// The include_str! paths are relative to THIS file (src/commands/),
// so the build fails loud the day one of the four files moves — a
// drifted recipe is a compile error, never a stale ledger. The same
// four entries ride Cargo.toml's package include list, so a
// registry tarball carries the exact bytes too.

/// The ONE permission the daily verbs need: logind grants the
/// active seat user a write ACL on /dev/uinput (TAG+="uaccess") —
/// no permanent group, no sudo, no /dev/input read access.
const UDEV_RULE: &str = include_str!("../../scripts/package/60-zenictra-uinput.rules");
/// The boot oneshot: plants the kernel-side tap at every boot,
/// exits, stays dead (the daemonless architecture).
const ATTACH_UNIT: &str = include_str!("../../assets/zenictra-attach.service");
/// The first-desktop-login watch: fires when /run/user/<uid>
/// appears and hands the boot's root-owned pins to that user.
const HANDOVER_PATH_UNIT: &str = include_str!("../../assets/zenictra-handover.path");
/// The hand-over's runner: re-runs `zenictra attach`, which
/// resolves the desktop user and heals the pin ownership in place.
const HANDOVER_SERVICE_UNIT: &str = include_str!("../../assets/zenictra-handover.service");

const UDEV_RULE_PATH: &str = "/etc/udev/rules.d/60-zenictra-uinput.rules";
const ATTACH_UNIT_PATH: &str = "/etc/systemd/system/zenictra-attach.service";
const HANDOVER_PATH_UNIT_PATH: &str = "/etc/systemd/system/zenictra-handover.path";
const HANDOVER_SERVICE_UNIT_PATH: &str = "/etc/systemd/system/zenictra-handover.service";

const UINPUT_NODE: &str = "/dev/uinput";
const BTF_NODE: &str = "/sys/kernel/btf/vmlinux";

/// The ledger's one-line contract, printed as the banner's second
/// line: the recipe, not the installer. ONE contiguous literal so
/// the bytes stay contiguous in rodata (the grep-lane law the
/// version report's License line carries).
const CONTRACT_LINE: &str =
    "This binary never writes system files. It prints the recipe; you apply it.";

/// What the binary will never do — the read-only contract, one
/// line per refusal, the same lines the tests pin so the surface
/// cannot quietly grow a write path.
const NEVER_DOES: [&str; 5] = [
    "It will not write /etc (the rule and the units are yours to place).",
    "It will not run sudo (escalation is the user's keystroke, not a subprocess).",
    "It will not enable or start systemd units (daemon-reload is yours).",
    "It will not modify /dev/uinput ACLs (logind's uaccess grant is the design).",
    "It will not reload udev rules (the trigger command is printed, not run).",
];

/// One section of the `--emit` surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Udev,
    Attach,
    HandoverPath,
    HandoverService,
    /// All three systemd units, separator-prefixed.
    Systemd,
    /// Every canonical file, separator-prefixed.
    All,
}

impl Section {
    /// The flag's own vocabulary, printed in the refusal when the
    /// user names something else.
    pub const NAMES: &'static str =
        "udev | attach | handover-path | handover-service | systemd | all";

    /// The same vocabulary as a candidate slice — the did-you-mean
    /// engine's scoring table (night-masterzen-1: the closest-value
    /// match in crate::cli::suggestion rescues a typo'd section).
    const VALUES: &'static [&'static str] = &[
        "udev",
        "attach",
        "handover-path",
        "handover-service",
        "systemd",
        "all",
    ];

    pub fn from_flag(flag: &str) -> Option<Section> {
        match flag {
            "udev" => Some(Section::Udev),
            "attach" => Some(Section::Attach),
            "handover-path" => Some(Section::HandoverPath),
            "handover-service" => Some(Section::HandoverService),
            "systemd" => Some(Section::Systemd),
            "all" => Some(Section::All),
            _ => None,
        }
    }
}

/// A check row's verdict. The vocabulary is the ledger's own:
/// `Ok` the probe passed; `Missing` the file is absent; `Stale` the
/// file exists but is not the canonical bytes (named drift, never
/// assumed fine); `Denied` the capability probe was refused;
/// `Inconclusive` the environment cannot answer (no systemctl, an
/// SSH session with no local seat, an unreadable release).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Ok,
    Missing,
    Stale,
    Denied,
    Inconclusive,
}

impl Verdict {
    /// The exit-code-bearing truth: only `Ok` is green.
    pub fn is_ok(self) -> bool {
        matches!(self, Verdict::Ok)
    }

    /// The ledger's own spelling, one word, stable for scripts.
    pub fn as_str(self) -> &'static str {
        match self {
            Verdict::Ok => "OK",
            Verdict::Missing => "MISSING",
            Verdict::Stale => "STALE",
            Verdict::Denied => "DENIED",
            Verdict::Inconclusive => "INCONCLUSIVE",
        }
    }
}

/// The pure core of a file row: what the disk holds, judged against
/// the canonical bytes. Pure so the unit suite can pin every
/// verdict without a filesystem.
pub fn content_verdict(disk: Option<&str>, canonical: &str) -> Verdict {
    match disk {
        None => Verdict::Missing,
        Some(bytes) if bytes == canonical => Verdict::Ok,
        // The honest drift name: the file exists and is NOT what
        // this binary would print — a stale copy from an older
        // release, or an edited one. Either way the user decides.
        Some(_) => Verdict::Stale,
    }
}

/// The file-row wrapper: read the path, judge the bytes.
fn file_verdict(path: &str, canonical: &str) -> Verdict {
    let disk = std::fs::read_to_string(path).ok();
    content_verdict(disk.as_deref(), canonical)
}

/// The canonical bytes' blake3, hex, 64 characters — the fingerprint
/// a user can recompute from the --emit output itself
/// (`b3sum`), proving the copy is the canonical bytes.
pub fn blake3_hex(content: &str) -> String {
    let mut hasher = blake3::Hasher::new();
    hasher.update(content.as_bytes());
    hasher.finalize().to_hex().to_string()
}

/// The uinput capability row: try the OPEN, not the ACL text — the
/// exact capability `on` needs, named by its refusal shape.
fn uinput_capability() -> (Verdict, String) {
    match std::fs::OpenOptions::new().write(true).open(UINPUT_NODE) {
        // The node opened for writing: whatever granted it (the
        // uaccess rule on a local seat, a group, a chmod) — the
        // verbs' lane works today.
        Ok(_fd) => (
            Verdict::Ok,
            "opens for writing — the injector's lane works".into(),
        ),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (
            Verdict::Missing,
            format!("{UINPUT_NODE} does not exist (modprobe uinput, or the kernel lacks it)"),
        ),
        Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => (
            Verdict::Denied,
            format!(
                "{UINPUT_NODE} refuses this user — the uaccess rule has not landed, \
                 or no local seat holds it (an SSH session never gets the ACL)"
            ),
        ),
        Err(e) => (Verdict::Inconclusive, format!("{UINPUT_NODE}: {e}")),
    }
}

/// A systemd unit's enabled state, read-only: Some(true/false) from
/// `systemctl is-enabled`'s exit code; None when systemctl is
/// absent or refuses (non-systemd hosts stay INCONCLUSIVE, never
/// guessed).
fn unit_enabled(name: &str) -> Option<bool> {
    let out = std::process::Command::new("systemctl")
        .arg("is-enabled")
        .arg(name)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .ok()?;
    Some(out.success())
}

/// One probe row: the label, the verdict, and the note that makes
/// the verdict actionable.
struct Row {
    label: String,
    verdict: Verdict,
    note: String,
}

impl Row {
    fn new(label: impl Into<String>, verdict: Verdict, note: impl Into<String>) -> Row {
        Row {
            label: label.into(),
            verdict,
            note: note.into(),
        }
    }

    /// The ledger line, colored on a TTY, plain on a pipe (the
    /// stdout gate keeps pipes byte-identical plain).
    fn line(&self) -> String {
        let head = format!("{}: {} ({})", self.label, self.verdict.as_str(), self.note);
        match self.verdict {
            Verdict::Ok => ok_line(&head),
            Verdict::Missing | Verdict::Stale | Verdict::Denied => fail_line(&head),
            Verdict::Inconclusive => warn_line(&head),
        }
    }
}

/// Every probe row, read-only. The kernel quartet re-probes the same
/// surfaces `attach`'s pre-flight and `status` report (one truth),
/// then the file rows, the uinput capability, the units' enabled
/// state, and the pins.
fn probe_rows() -> Vec<Row> {
    let mut rows = Vec::new();

    // The kernel quartet (the status shape): release + floor,
    // lockdown, bpffs, BTF.
    let release = loader::kernel_release();
    let release_s = release.as_deref().unwrap_or("(unreadable)");
    rows.push(match kernel_floor_verdict(release.as_deref()) {
        None => Row::new(
            "kernel",
            Verdict::Ok,
            format!("{release_s} — the 6.6 floor holds"),
        ),
        Some(crate::ebpf::floor::FloorVerdict::TooOld { release }) => Row::new(
            "kernel",
            Verdict::Denied,
            format!("{release} is below the 6.6 floor"),
        ),
        Some(crate::ebpf::floor::FloorVerdict::Unverifiable { detail }) => Row::new(
            "kernel",
            Verdict::Inconclusive,
            format!("{release_s}: {detail}"),
        ),
    });
    rows.push(if loader::lockdown_blocks_bpf() {
        Row::new("lockdown", Verdict::Denied, "locks down BPF program load")
    } else {
        Row::new("lockdown", Verdict::Ok, "does not block BPF program load")
    });
    rows.push(if loader::bpffs_mounted() {
        Row::new("bpffs", Verdict::Ok, "mounted at /sys/fs/bpf")
    } else {
        Row::new("bpffs", Verdict::Missing, "not mounted at /sys/fs/bpf")
    });
    rows.push(
        if std::fs::metadata(BTF_NODE)
            .map(|m| m.is_file())
            .unwrap_or(false)
        {
            Row::new("BTF", Verdict::Ok, format!("{BTF_NODE} present"))
        } else {
            Row::new("BTF", Verdict::Missing, format!("{BTF_NODE} absent"))
        },
    );

    // The uinput capability (the open probe, above).
    let (verdict, note) = uinput_capability();
    rows.push(Row::new("uinput", verdict, note));

    // The canonical files on this machine.
    rows.push(Row::new(
        "udev rule",
        file_verdict(UDEV_RULE_PATH, UDEV_RULE),
        UDEV_RULE_PATH,
    ));
    rows.push(Row::new(
        "attach unit",
        file_verdict(ATTACH_UNIT_PATH, ATTACH_UNIT),
        ATTACH_UNIT_PATH,
    ));
    rows.push(Row::new(
        "handover path unit",
        file_verdict(HANDOVER_PATH_UNIT_PATH, HANDOVER_PATH_UNIT),
        HANDOVER_PATH_UNIT_PATH,
    ));
    rows.push(Row::new(
        "handover service unit",
        file_verdict(HANDOVER_SERVICE_UNIT_PATH, HANDOVER_SERVICE_UNIT),
        HANDOVER_SERVICE_UNIT_PATH,
    ));

    // The units' enabled state (systemd's own answer, when present).
    for (name, file) in [
        ("zenictra-attach.service", ATTACH_UNIT_PATH),
        ("zenictra-handover.path", HANDOVER_PATH_UNIT_PATH),
    ] {
        rows.push(match unit_enabled(name) {
            Some(true) => Row::new("enabled", Verdict::Ok, name),
            Some(false) => Row::new(
                "enabled",
                Verdict::Missing,
                format!("{name} is not enabled"),
            ),
            // No systemctl on this host: the enable state is not
            // this machine's vocabulary — named, not guessed.
            None => Row::new(
                "enabled",
                Verdict::Inconclusive,
                format!("{name}: systemctl absent ({file} may still be placed)"),
            ),
        });
    }

    // The tap itself (the ledger's rows are about planting it).
    rows.push(if pin::all_pins_present() {
        Row::new("tap", Verdict::Ok, "attached (all pins present)")
    } else if pin::any_pin_present() {
        Row::new(
            "tap",
            Verdict::Stale,
            "PARTIAL — some pins are missing (attach self-heals)",
        )
    } else {
        Row::new(
            "tap",
            Verdict::Missing,
            "not attached (`sudo zenictra attach`)",
        )
    });

    rows
}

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
    print_stdout_line(&format!("    attach:        {ATTACH_UNIT_PATH}"));
    print_stdout_line(&format!("    handover path: {HANDOVER_PATH_UNIT_PATH}"));
    print_stdout_line(&format!("    handover svc:  {HANDOVER_SERVICE_UNIT_PATH}"));
    print_stdout_raw("\n");

    print_stdout_line("[4] The commands to run (copy-paste — the binary never runs these)");
    print_stdout_line(&format!(
        "    zenictra setup --emit udev | sudo tee {UDEV_RULE_PATH}"
    ));
    print_stdout_line(
        "    sudo udevadm control --reload-rules && sudo udevadm trigger /sys/class/misc/uinput",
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
    print_stdout_line("    sudo systemctl enable --now zenictra-attach zenictra-handover.path");
    print_stdout_line("    sudo systemctl start zenictra-attach");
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
fn print_file(content: &str, pad: &str) {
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
fn emit_section(section: Section) {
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
fn json_escape(s: &str) -> String {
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
fn report_json() -> String {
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

#[cfg(test)]
#[path = "../../test/setup_tests.rs"]
mod tests;
