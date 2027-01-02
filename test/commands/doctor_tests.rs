// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

// doctor_tests.rs — the commands/doctor.rs test pins (the Pattern C
// test tree: every *.rs test file lives under the crate's test/
// directory, wired via #[path]). The module position is unchanged,
// so super::* still resolves. The render is a pure function of the
// synthetic fact sets below — no host probing inside the pins, the
// same seam the help reference rides.

use super::*;

/// The healthy-host facts: every station holds, no warnings.
fn healthy_facts() -> DoctorFacts {
    DoctorFacts {
        root: false,
        kernel_release: "6.12.4-arch1-1".to_string(),
        floor: FloorOutcome::Met,
        lockdown_blocks: false,
        bpffs: true,
        vmlinux_btf: true,
        wayland: WaylandState::Display("wayland-0".to_string()),
        uinput_writable: true,
        uinput_error: None,
        retired: Vec::new(),
        systemd: false,
        tap: TapState::Complete,
    }
}

/// The refusing-host facts: the kernel below the floor, no bpffs, no
/// session, no uinput grant, no tap — the shared-sandbox shape.
fn refusing_facts() -> DoctorFacts {
    DoctorFacts {
        root: false,
        kernel_release: "5.10.134-013.15.kangaroo.al8.x86_64".to_string(),
        floor: FloorOutcome::TooOld {
            release: "5.10.134-013.15.kangaroo.al8.x86_64".to_string(),
        },
        lockdown_blocks: false,
        bpffs: false,
        vmlinux_btf: true,
        wayland: WaylandState::Absent,
        uinput_writable: false,
        uinput_error: Some(NodeRefusal::Missing(
            "No such file or directory (os error 2)".to_string(),
        )),
        retired: Vec::new(),
        systemd: false,
        tap: TapState::Absent,
    }
}

/// night-cafe-5's third shape: the floor holds AND the line is
/// newer than the matrix's newest proven seat — the caution rows,
/// never a refusal.
fn beyond_tested_facts() -> DoctorFacts {
    DoctorFacts {
        root: false,
        kernel_release: "8.0.0-future".to_string(),
        floor: FloorOutcome::BeyondTested {
            release: "8.0.0-future".to_string(),
        },
        lockdown_blocks: false,
        bpffs: true,
        vmlinux_btf: true,
        wayland: WaylandState::Display("wayland-1".to_string()),
        uinput_writable: true,
        uinput_error: None,
        retired: Vec::new(),
        systemd: false,
        tap: TapState::Complete,
    }
}

#[test]
fn the_beyond_tested_kernel_row_carries_the_caution_never_a_refusal() {
    // night-cafe-5, the owner's upper half: a kernel newer than the
    // newest tested line (7.4) is a WARNING — the row names the
    // honest "no smooth-run promise", the warnings block carries the
    // same caution with the report-back fix, and NOTHING in the text
    // reads as a refusal (the machine works; the promise does not
    // follow it past the tested span).
    let (text, healthy) = render_report(&beyond_tested_facts(), false);
    assert!(
        text.contains("8.0.0-future (beyond the newest tested line 7.4"),
        "the kernel row carries the beyond-tested caution:\n{text}"
    );
    assert!(
        text.contains("no smooth-run promise"),
        "the row sells no hope:\n{text}"
    );
    assert!(
        !text.contains("refuses to run"),
        "the beyond-tested row never refuses:\n{text}"
    );
    assert!(
        text.contains("! kernel 8.0.0-future is newer than the newest tested line"),
        "the warnings block carries the caution's own bullet:\n{text}"
    );
    assert!(
        healthy,
        "the beyond-tested shape is a healthy machine carrying a caution"
    );
}

#[test]
fn the_banner_carries_the_interpunct_and_opens_with_one_blank() {
    // The sibling's banner law: `· doctor` — the interpunct the
    // zyntralium doctor rides — then ONE blank line before the BUILD
    // block, never two.
    let (text, _) = render_report(&healthy_facts(), false);
    let mut lines = text.lines();
    assert_eq!(
        lines.next(),
        Some("━━━ zenictra diagnostics report · doctor ━━━"),
        "the banner carries the sibling's interpunct:\n{text}"
    );
    assert_eq!(
        lines.next(),
        Some(""),
        "one blank line after the banner:\n{text}"
    );
    assert_eq!(
        lines.next(),
        Some("  Build:      FULL-LIFE (eBPF objects: source-built)"),
        "the BUILD block's flavor row follows the blank (the test build rides \
         the source-built checkout lane):\n{text}"
    );
}

#[test]
fn the_build_block_leads_with_the_flavor_and_the_seven_facts() {
    // The sibling's BUILD block: the flavor/lane verdict first, then
    // version, commit, variant, built, rustc, profile — every row on
    // the two-space/eleven-column field() law. The Signature and
    // Depth-matrix rows are NOT the doctor's: the version report
    // owns them there too.
    let (text, _) = render_report(&healthy_facts(), false);
    for prefix in [
        "  Build:      ",
        "  Version:    v",
        "  Commit:     ",
        "  Variant:    ",
        "  Built:      ",
        "  Rustc:      ",
        "  Profile:    ",
    ] {
        assert!(
            text.contains(prefix),
            "the BUILD block's field() law (label padded to eleven):\n{text}"
        );
    }
    let flavor_row = text
        .lines()
        .find(|line| line.starts_with("  Build:      "))
        .expect("the flavor row exists");
    let lane = crate::info::build::ebpf_lane();
    assert_eq!(
        flavor_row,
        format!("  Build:      FULL-LIFE (eBPF objects: {lane})").as_str(),
        "the flavor names the lane the binary actually rode:\n{text}"
    );
    assert!(
        !text.contains("Depth-matrix"),
        "the provenance rows belong to -V and sig, never the doctor:\n{text}"
    );
}

#[test]
fn every_fact_row_rides_the_field_law() {
    // Every station row — kernel, lockdown, BPF fs, vmlinux BTF,
    // Wayland, uinput, Root, tap — renders through the one field()
    // helper, so the geometry cannot drift per row. The pad widths
    // below are the two-space indent + the eleven-column label.
    let (text, _) = render_report(&healthy_facts(), false);
    for prefix in [
        "  Kernel:     ",
        "  Lockdown:   ",
        "  BPF fs:     ",
        "  vmlinux BTF: ",
        "  Wayland:    ",
        "  uinput:     ",
        "  Root:       ",
        "  tap:        ",
    ] {
        assert!(
            text.contains(prefix),
            "the fact row rides the field() law:\n{text}"
        );
    }
}

#[test]
fn the_categorical_verdicts_tier_their_token_never_the_line() {
    // The sibling's tier law: YES / NO ride the bold token tier; the
    // row's label and prose stay default. The plain render carries
    // the bare tokens with zero escape bytes.
    let (text, _) = render_report(&healthy_facts(), false);
    assert!(
        text.contains("  BPF fs:     YES\n"),
        "the categorical YES rides the row:\n{text}"
    );
    let (refused, _) = render_report(&refusing_facts(), false);
    assert!(
        refused.contains("  BPF fs:     NO\n"),
        "the categorical NO rides the row:\n{text}"
    );
    assert!(
        refused.contains("  Root:       NO\n"),
        "Root's NO rides the caution tier in both siblings:\n{text}"
    );
}

#[test]
fn a_refusing_host_names_its_fixes_inline_in_the_warnings_block() {
    let (text, ok) = render_report(&refusing_facts(), false);
    assert!(!ok, "a refusing host fails the exit law");
    assert!(
        text.contains("Warnings:"),
        "the report-level cautions close in the Warnings block:\n{text}"
    );
    assert!(
        text.contains(
            "  ! kernel 5.10.134-013.15.kangaroo.al8.x86_64 is below zenictra's minimum 6.6"
        ),
        "the floor's own bullet names the release and the fix:\n{text}"
    );
    assert!(
        text
            .contains("  ! BPF filesystem not mounted at /sys/fs/bpf — mount it: sudo mount -t bpf bpffs /sys/fs/bpf"),
        "the bpffs bullet carries its fix inline (the sibling's shape):\n{text}"
    );
    assert!(
        text.contains(
            "  ! /dev/uinput does not exist — the uinput module is not loaded: sudo modprobe uinput"
        ),
        "the missing node names its remedy:\n{text}"
    );
    assert!(
        text.contains("Some checks failed — see above for fixes.\n"),
        "the failing tail names the exit's own reason:\n{text}"
    );
}

#[test]
fn a_healthy_host_never_raises_the_warnings_block() {
    let (text, ok) = render_report(&healthy_facts(), false);
    assert!(ok, "a healthy host passes the exit law");
    assert!(
        !text.contains("Warnings:"),
        "no caution, no Warnings header:\n{text}"
    );
    assert!(
        text.contains("  Ready: run 'zenictra on' — the bubbles go live, the keys click.\n"),
        "the ready tail rides the sibling's Ready: shape:\n{text}"
    );
}

#[test]
fn a_root_run_downgrades_the_session_station_to_cautions() {
    // The zylaxion night-dinner-3 stance, kept: a root doctor must
    // not fail on facts that describe nobody's desktop — the session
    // station downgrades to cautions, the Root row answers YES, and
    // the distortion is named.
    let mut facts = healthy_facts();
    facts.root = true;
    facts.tap = TapState::Absent;
    let (text, ok) = render_report(&facts, false);
    assert!(
        ok,
        "the root distortion is a caution, never a failure:\n{text}"
    );
    assert!(
        text.contains("  Root:       YES\n"),
        "the root run answers YES on the Root row:\n{text}"
    );
    assert!(
        text.contains("a root shell — the desktop session belongs to the user"),
        "the Wayland row names the distortion:\n{text}"
    );
    assert!(
        text.contains("  ! running as root"),
        "the Warnings block carries the distortion bullet:\n{text}"
    );
}

#[test]
fn the_tap_row_names_all_three_states_without_failing() {
    // The tap's live state is informational by design: a fresh boot
    // has no tap, and that is the lifecycle working, not a sickness.
    for (state, needle) in [
        (TapState::Complete, "attached (every pin present)"),
        (
            TapState::Partial,
            "PARTIAL — some pins are missing (a crashed attach? `sudo zenictra attach` \
             self-heals)",
        ),
        (
            TapState::Absent,
            "not attached — `sudo zenictra attach` plants it (once per boot)",
        ),
    ] {
        let mut facts = healthy_facts();
        facts.tap = state;
        let (text, ok) = render_report(&facts, false);
        assert!(
            ok,
            "the tap state never counts against the verdict:\n{text}"
        );
        assert!(
            text.contains(needle),
            "the tap row names the state:\n{text}"
        );
    }
}

#[test]
fn the_plain_render_carries_no_ansi() {
    // The render under a piped stdout is byte-exact plain text — zero
    // escape bytes anywhere, the same degrade law every report rides.
    let (text, _) = render_report(&refusing_facts(), false);
    assert!(
        !text.contains('\x1b'),
        "the plain render must carry zero escape bytes:\n{text}"
    );
}

/// night-latenight-1: the node refuses this user — the row and the
/// bullet name the ONE command that arms the grant, and the retired
/// recipes (a rule to install, a unit to enable, a re-login) are
/// gone from the report.
#[test]
fn a_refused_node_names_the_one_command_that_arms_the_grant() {
    let mut facts = refusing_facts();
    facts.kernel_release = "6.12.4-arch1-1".to_string();
    facts.floor = FloorOutcome::Met;
    facts.bpffs = true;
    facts.wayland = WaylandState::Display("wayland-0".to_string());
    facts.uinput_error = Some(NodeRefusal::Denied(
        "Permission denied (os error 13)".to_string(),
    ));
    facts.tap = TapState::Complete;
    let (text, ok) = render_report(&facts, false);
    assert!(
        !ok,
        "a refused node still refuses the run — the doctor says why"
    );
    assert!(
        text.contains(
            "run `sudo zenictra attach`: it plants the tap and hands this user the grant"
        ),
        "the bullet carries the one command:\n{text}"
    );
    assert!(
        text.contains(
            "/dev/uinput is not writable by this user (Permission denied (os error 13)) — run \
             `sudo zenictra attach`"
        ),
        "the row carries the refusal shape and the command:\n{text}"
    );
    for retired in ["uaccess", "zenictra setup", "rules.d", "reboot case"] {
        assert!(
            !text.contains(retired),
            "the retired recipe word '{retired}' is gone from the report:\n{text}"
        );
    }
}

/// night-latenight-1: a machine that still carries the retired
/// udev/systemd plumbing gets one warning naming the removal recipe
/// — and the warning never counts against the exit verdict.
#[test]
fn the_retired_plumbing_is_named_with_its_removal_recipe() {
    let mut facts = healthy_facts();
    facts.retired = vec![
        "/etc/udev/rules.d/60-zenictra-uinput.rules",
        "/etc/systemd/system/zenictra-handover.path",
        "/etc/systemd/system/zenictra-handover.service",
    ];
    // The recipe carries its unit step only under systemd; the fact
    // is collected, never probed inside the render (the admission
    // law: the render stays pure, so miri can run it).
    facts.systemd = true;
    let (text, ok) = render_report(&facts, false);
    assert!(
        ok,
        "a clean machine with stale files is still ready:\n{text}"
    );
    assert!(
        text.contains("! the retired udev/systemd plumbing is still installed"),
        "the warning names the stale files:\n{text}"
    );
    assert!(
        text.contains("zenictra-handover.path"),
        "the warning lists the unit that loops on the owner's machine:\n{text}"
    );
    assert!(
        text.contains("sudo rm -f /etc/udev/rules.d/60-zenictra-uinput.rules"),
        "the removal recipe is copy-pasteable:\n{text}"
    );
}

/// night-caffeine-3: the multitouch row names the KERNEL's own law
/// (no protocol-B slot ceiling, the consumers carry their own) with
/// the kernel release inline — never a hardcoded band.
#[test]
fn the_multitouch_row_names_the_kernel_law() {
    let (text, _) = render_report(&healthy_facts(), false);
    assert!(
        text.contains("Multitouch:"),
        "the doctor names the kernel's multitouch law:\n{text}"
    );
    assert!(
        text.contains("no protocol-B slot ceiling"),
        "the row carries the kernel's own truth:\n{text}"
    );
    assert!(
        text.contains("6.12.4-arch1-1"),
        "the row names the kernel release:\n{text}"
    );
}
