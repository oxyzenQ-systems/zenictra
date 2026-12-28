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

use crate::ebpf::floor::{kernel_ceiling_verdict, kernel_floor_verdict};
use crate::ebpf::loader;
use crate::ebpf::pin;
use crate::output::{fail_line, ok_line, warn_line};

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
                "{UINPUT_NODE} refuses this user — {}",
                crate::mtouch::uaccess::note(crate::mtouch::uaccess::probe())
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
        None => match kernel_ceiling_verdict(release.as_deref()) {
            // night-cafe-5: the floor holds AND the line is beyond
            // the newest tested seat — the row stays OK, the honest
            // caution rides the note (the machine works; the
            // promise does not follow it past the tested span).
            Some(crate::ebpf::floor::CeilingVerdict::BeyondTested { release: seen }) => Row::new(
                "kernel",
                Verdict::Ok,
                format!(
                    "{seen} — the 6.6 floor holds; beyond the newest tested \
                         line 7.4: no smooth-run promise, running with care"
                ),
            ),
            None => Row::new(
                "kernel",
                Verdict::Ok,
                format!("{release_s} — the 6.6 floor holds"),
            ),
        },
        Some(crate::ebpf::floor::FloorVerdict::TooOld { release }) => Row::new(
            "kernel",
            Verdict::Denied,
            // night-cafe-5, the owner's cold refusal wording.
            format!("{release} is below the 6.6 LTS minimum — zenictra refuses to run here"),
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
// The render half (night-cybercryo-3, the 600-LOC split): the
// ledger, --emit, the check and JSON reports live in their own
// file — the probes and the types stay here.
#[path = "setup_ledger.rs"]
mod setup_ledger;

#[cfg_attr(not(test), allow(unused_imports))]
pub(crate) use setup_ledger::json_escape;
pub(crate) use setup_ledger::run;

#[cfg(test)]
#[path = "../../test/setup_tests.rs"]
mod tests;
