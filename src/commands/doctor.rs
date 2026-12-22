// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The `doctor` verb: the system-health report (night-masterzen-1,
//! the zylaxion doctor shape, ported and trimmed to zenictra's
//! stations).
//!
//! The report leads with the BUILD facts block — the binary answers
//! "which exact artifact am I?" before anything about the host,
//! because on a foreign build every host verdict below reads
//! differently. Then the KERNEL station (the attach chain's four
//! probes, re-run read-only — the same lanes `attach` and `status`
//! use, so the three surfaces cannot drift on facts), the SESSION
//! station (the two things `on` asks of the machine: the Wayland
//! session and the uinput grant), and the TAP's live state
//! (informational — a fresh boot has no tap, and that is not a
//! sickness). Every verdict names its fix.
//!
//! What the doctor deliberately does NOT do: duplicate the setup
//! ledger's machine rows (`zenictra setup --check` owns that
//! verdict, and the doctor says so), invent new probes, or touch
//! any state — the verb is read-only end to end.

use crate::ebpf::floor::{self, FloorVerdict};
use crate::ebpf::loader;
use crate::ebpf::pin;
use crate::output::{fail_line, ok_line, print_stdout_line, section, tip_line, warn_line};

/// The doctor's verdict tier helper: a labeled row whose value rides
/// the named verdict tier. Plain bytes when stdout cannot carry
/// color (the gate lives inside the tier helpers).
fn row(label: &str, value: &str) {
    let label = label.trim_end_matches(':');
    print_stdout_line(&format!("{label}: {value}"));
}

/// Run the doctor verb. Returns the process exit code (0: every
/// verdict holds; 1: at least one failed — see above for fixes).
pub fn run() -> i32 {
    print_stdout_line(&section("zenictra diagnostics report doctor"));

    let mut ok = true;

    // Privilege awareness (the zylaxion audit's warn lane): the
    // doctor stays reachable as root (a diagnostic must diagnose),
    // but every verdict below would describe ROOT's session — root
    // always passes the uinput probe (root can write any device
    // node), and root's desktop environment is not the user's. The
    // distortion is named so the report cannot mislead.
    let root = loader::current_user_is_root();
    let mut warnings: Vec<&'static str> = Vec::new();
    if root {
        warnings.push(
            "running as root — the session verdicts above describe root's \
             session, not yours; re-run without sudo",
        );
    }

    // 0. Build facts (compile-time truth — cannot fail, never counts
    //    against the ok verdict). The binary answers "which exact
    //    artifact am I?" first.
    row("Version:", &format!("v{}", crate::info::build::VERSION));
    row(
        "Build:",
        &format!(
            "{} ({})",
            crate::info::build::build_label(),
            crate::info::build::build_hash()
        ),
    );
    row("Build-time:", crate::info::build::build_time());
    let provenance = crate::info::signature::provenance_view();
    row("Signature:", &provenance.manifest);
    // The Depth-matrix line is the affirmative verdict of the
    // embedded provenance — it rides the status-green tier (the same
    // law the -V body carries). The depth_line CARRIES its own
    // "Depth-matrix: " label (the -V body's exact line, one source),
    // so the wrap adds only the tier, never a second label.
    print_stdout_line(&ok_line(&provenance.depth_line));

    // 1. The kernel station — the attach chain's four probes,
    //    re-run read-only. The SAME pure lanes attach and status
    //    use; no new check is invented here.
    print_stdout_line("");
    let release = loader::kernel_release();
    let floor_verdict = floor::kernel_floor_verdict(release.as_deref());
    match floor_verdict {
        None => row(
            "kernel:",
            &ok_line(&format!(
                "{} — verified supported (the 6.6 floor holds)",
                release.as_deref().unwrap_or("")
            )),
        ),
        Some(FloorVerdict::TooOld { release: seen }) => {
            row(
                "kernel:",
                &fail_line(&format!(
                    "{seen} is below the 6.6 floor — the tap refuses every verb there"
                )),
            );
            row(
                "fix:",
                &tip_line("boot a 6.6-or-newer kernel (the floor is the owner's LTS law)"),
            );
            ok = false;
        }
        Some(FloorVerdict::Unverifiable { detail }) => {
            row("kernel:", &fail_line(detail));
            ok = false;
        }
    }
    if loader::lockdown_blocks_bpf() {
        row(
            "lockdown:",
            &fail_line("kernel lockdown (integrity or confidentiality) refuses the BPF syscall"),
        );
        ok = false;
    } else {
        row(
            "lockdown:",
            &ok_line("open — the BPF syscall lane is available"),
        );
    }
    if loader::bpffs_mounted() {
        row("bpffs:", &ok_line("mounted at /sys/fs/bpf"));
    } else {
        row("bpffs:", &fail_line("not mounted at /sys/fs/bpf"));
        row(
            "fix:",
            &tip_line("sudo mount -t bpf bpffs /sys/fs/bpf (or boot with bpfs mounted by init)"),
        );
        ok = false;
    }
    if crate::commands::status::vmlinux_btf_readable() {
        row(
            "vmlinux BTF:",
            &ok_line("readable at /sys/kernel/btf/vmlinux"),
        );
    } else {
        row(
            "vmlinux BTF:",
            &fail_line("/sys/kernel/btf/vmlinux is not readable — the fentry lane cannot resolve"),
        );
        ok = false;
    }

    // 2. The session station — the two things `on` asks of the
    //    machine. Root's shell never carries a desktop session, so
    //    the station downgrades to a warning there (the zylaxion
    //    night-dinner-3 stance: a root doctor must not fail on
    //    facts that describe nobody's desktop).
    print_stdout_line("");
    if root {
        row(
            "wayland:",
            &warn_line(
                "a root shell — the desktop session belongs to the user; re-run without sudo",
            ),
        );
        row(
            "uinput:",
            &warn_line("root can write every device node — the user's grant is what `on` rides"),
        );
    } else {
        match (
            std::env::var_os("WAYLAND_DISPLAY"),
            std::env::var_os("WAYLAND_SOCKET"),
        ) {
            (Some(display), _) => row(
                "wayland:",
                &ok_line(&format!("$WAYLAND_DISPLAY = {}", display.to_string_lossy())),
            ),
            (None, Some(_)) => {
                row(
                    "wayland:",
                    &ok_line("$WAYLAND_SOCKET is set (the inherited-session shape)"),
                );
            }
            (None, None) => {
                row(
                    "wayland:",
                    &fail_line(
                        "neither $WAYLAND_DISPLAY nor $WAYLAND_SOCKET is set — `on` needs the session",
                    ),
                );
                row(
                    "fix:",
                    &tip_line(
                        "run zenictra from inside the Wayland session (the desktop terminal)",
                    ),
                );
                ok = false;
            }
        }
        match nix::unistd::access("/dev/uinput", nix::unistd::AccessFlags::W_OK) {
            Ok(()) => {
                row(
                    "uinput:",
                    &ok_line("/dev/uinput is writable by this user (the uaccess grant holds)"),
                );
            }
            Err(e) => {
                row(
                    "uinput:",
                    &fail_line(&format!("/dev/uinput is not writable by this user ({e})")),
                );
                row(
                    "fix:",
                    &tip_line(
                        "plant the udev uaccess rule — `zenictra setup` prints the recipe, then re-login",
                    ),
                );
                ok = false;
            }
        }
    }

    // 3. The tap's live state — informational, never a verdict: a
    //    fresh boot has no tap, and that is the lifecycle working,
    //    not a sickness. The deep read is `zenictra status`.
    print_stdout_line("");
    let complete = pin::all_pins_present();
    let partial = pin::any_pin_present();
    if complete {
        row(
            "tap:",
            &ok_line("attached (every pin present) — the deep read is `zenictra status`"),
        );
    } else if partial {
        row(
            "tap:",
            &warn_line(
                "PARTIAL — some pins are missing (a crashed attach? `sudo zenictra attach` self-heals)",
            ),
        );
    } else {
        row(
            "tap:",
            "not attached — `sudo zenictra attach` plants it (once per boot)",
        );
    }

    // The report-level Warnings block (the zelynic shape): cautions
    // that belong to the whole report, rendered between the facts
    // and the exit verdict.
    if !warnings.is_empty() {
        print_stdout_line("");
        print_stdout_line(&warn_line("Warnings:"));
        for w in &warnings {
            print_stdout_line(&warn_line(&format!("  - {w}")));
        }
    }

    print_stdout_line("");
    if ok {
        print_stdout_line(&ok_line("All checks passed — zenictra is ready to run."));
        0
    } else {
        print_stdout_line(&fail_line("Some checks failed — see above for fixes."));
        1
    }
}
