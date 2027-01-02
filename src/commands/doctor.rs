// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The `doctor` verb: the system-health report, riding the sibling's
//! byte grammar end to end (night-cybergym-13, the owner's
//! "identical end to end" mandate). The banner carries the `· doctor`
//! interpunct and opens with one blank line; the BUILD block leads
//! with the flavor/lane verdict then the seven compile-time facts
//! (Build, Version, Commit, Variant, Built, Rustc, Profile); every
//! fact row renders through the two-space/eleven-column [`field`]
//! law; the categorical verdicts tier their TOKEN (bold YES / NO —
//! never a whole line); and the report-level cautions close in the
//! `Warnings:` block with `!` bullets whose fix advice rides inline,
//! exactly the way the zyntralium doctor renders the same classes.
//! The identity rows (author, publisher, the owner mark, the
//! executable digest) are not the doctor's — the version report and
//! `sig` own them, the sibling's own split.
//!
//! The stations stay zenictra's own (the zylaxion night-masterzen-1
//! shape, ported and trimmed): the KERNEL station (the attach
//! chain's probes, re-run read-only — the same lanes `attach` and
//! `status` use, so the three surfaces cannot drift on facts), the
//! SESSION station (the two things `on` asks of the machine: the
//! Wayland session and the uinput grant), and the TAP's live state
//! (informational — a fresh boot has no tap, and that is not a
//! sickness).
//!
//! The exit law is zenictra's own and stays: 0 when every verdict
//! holds, 1 when at least one failed (the help reference's
//! documented contract). The sibling's doctor answers 0 on the same
//! facts — that behavioral difference is deliberate, not drift, and
//! the failing tail line names the exit's own reason.
//!
//! What the doctor deliberately does NOT do: invent probes, or touch
//! any state — the verb is read-only end to end. Since
//! night-latenight-1 it is the one machine-facing diagnostic: the
//! setup ledger it used to defer to retired with the udev/systemd
//! plumbing it printed.

use crate::ebpf::floor::{self, CeilingVerdict, FloorVerdict};
use crate::ebpf::loader;
use crate::ebpf::pin;
use crate::inject::grant_node::{self, NODE as UINPUT_NODE, NodeRefusal};
use crate::output::{field, print_stdout_line};

/// The session-station verdict: what `on` asks of the desktop.
#[derive(Debug, Clone)]
enum WaylandState {
    /// `$WAYLAND_DISPLAY` is set, carrying its own value.
    Display(String),
    /// Only `$WAYLAND_SOCKET` is set (the inherited-session shape).
    Socket,
    /// Neither is set — `on` has no session to ride.
    Absent,
}

/// The tap's live state, informational by design.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TapState {
    /// Every pin present — the deep read is `zenictra status`.
    Complete,
    /// Some pins present — a crashed attach; `attach` self-heals.
    Partial,
    /// Nothing present — a fresh boot, the lifecycle working.
    Absent,
}

/// The 6.6 floor's verdict, owned (the floor module borrows the
/// caller's release string; the report renders from owned facts).
#[derive(Debug, Clone)]
enum FloorOutcome {
    /// The release meets the floor — the row rides the bare release.
    Met,
    /// The release meets the floor AND sits beyond the newest
    /// tested line (night-cafe-5): the honest caution — too latest,
    /// no smooth-run promise — rides the row, the verbs still run.
    BeyondTested { release: String },
    /// Below the floor — every verb refuses there.
    TooOld { release: String },
    /// The release was unreadable — the safe direction refuses.
    Unverifiable { detail: String },
}

/// The probes' whole truth, collected once and rendered pure — the
/// sibling's CapabilityReport shape: the render is a pure function
/// of these facts, so the test tree pins the grammar against
/// synthetic fact sets with no host probing inside the pins.
#[derive(Debug, Clone)]
struct DoctorFacts {
    /// Running as root (the distortion warning's source).
    root: bool,
    /// The kernel release the station read ("" when unreadable).
    kernel_release: String,
    /// The 6.6 floor's verdict over that release.
    floor: FloorOutcome,
    /// Kernel lockdown refuses the BPF syscall.
    lockdown_blocks: bool,
    /// bpffs is mounted at /sys/fs/bpf.
    bpffs: bool,
    /// /sys/kernel/btf/vmlinux is readable.
    vmlinux_btf: bool,
    /// The Wayland session verdict.
    wayland: WaylandState,
    /// /dev/uinput opens O_RDWR for this user (the real-open
    /// verdict `on` itself rides — night-caffeine-3).
    uinput_writable: bool,
    /// The refusal's shape when the uinput probe failed.
    uinput_error: Option<NodeRefusal>,
    /// The retired udev/systemd plumbing still installed on this
    /// machine (night-latenight-1) — dead weight `doctor` names with
    /// its removal recipe. Empty on a clean machine.
    retired: Vec<&'static str>,
    /// systemd is PID 1 here (the removal recipe's unit step applies
    /// only then). A collected fact, never a probe inside the render.
    systemd: bool,
    /// The tap's live pin state.
    tap: TapState,
}

/// Collect the probes' whole truth (the only side-effecting lane —
/// every read is read-only).
fn collect_facts() -> DoctorFacts {
    let root = loader::current_user_is_root();
    let release = loader::kernel_release();
    let floor = match floor::kernel_floor_verdict(release.as_deref()) {
        None => match floor::kernel_ceiling_verdict(release.as_deref()) {
            // night-cafe-5: the floor holds AND the line is newer
            // than the matrix's newest proven seat — the caution
            // rides the row, never a refusal.
            Some(CeilingVerdict::BeyondTested { release: seen }) => FloorOutcome::BeyondTested {
                release: seen.to_string(),
            },
            None => FloorOutcome::Met,
        },
        Some(FloorVerdict::TooOld { release: seen }) => FloorOutcome::TooOld {
            release: seen.to_string(),
        },
        Some(FloorVerdict::Unverifiable { detail }) => FloorOutcome::Unverifiable {
            detail: detail.to_string(),
        },
    };
    let wayland = match (
        std::env::var_os("WAYLAND_DISPLAY"),
        std::env::var_os("WAYLAND_SOCKET"),
    ) {
        (Some(display), _) => WaylandState::Display(display.to_string_lossy().into_owned()),
        (None, Some(_)) => WaylandState::Socket,
        (None, None) => WaylandState::Absent,
    };
    // The uinput grant's REAL verdict: the doctor opens the node the
    // way `on` does (O_RDWR, closed at once) — the open IS the fact
    // `on` rides; the errno shape rides beside it, and the row names
    // the one command that arms the grant.
    let (uinput_writable, uinput_error) = match grant_node::probe_open() {
        Ok(()) => (true, None),
        Err(detail) => (false, Some(detail)),
    };
    // The retired plumbing, read-only: what a pre-v81 install left
    // behind is named, never assumed gone.
    let retired = grant_node::retired_plumbing();
    let systemd = grant_node::systemd_is_pid1();
    let tap = if pin::all_pins_present() {
        TapState::Complete
    } else if pin::any_pin_present() {
        TapState::Partial
    } else {
        TapState::Absent
    };
    DoctorFacts {
        root,
        kernel_release: release.unwrap_or_default(),
        floor,
        lockdown_blocks: loader::lockdown_blocks_bpf(),
        bpffs: loader::bpffs_mounted(),
        vmlinux_btf: crate::commands::status::vmlinux_btf_readable(),
        wayland,
        uinput_writable,
        uinput_error,
        retired,
        systemd,
        tap,
    }
}

/// Render the whole report as a pure function of the facts AND the
/// color decision — the help reference's own law, learned the hard
/// way by the Miri round (night-cybergym-13's continuation): a
/// render that reads the runtime color gate itself is not pure, and
/// under the interpreter the gate answers differently than the
/// native test lane, so the byte pins broke. The render takes the
/// decision as a parameter; the dispatcher owns the gate. Returns the
/// text and the ok verdict (every station holds).
fn render_report(facts: &DoctorFacts, color: bool) -> (String, bool) {
    // One span painter per tier so a tier can never drift per line —
    // the same law the help reference rides.
    fn span(open: &str, text: &str, on: bool) -> String {
        if on {
            format!("{open}{text}{}", crate::output::RESET)
        } else {
            text.to_string()
        }
    }
    let brand = |t: &str| span(crate::output::BRAND_OPEN, t, color);
    let ok_bold = |t: &str| span(crate::output::OK_BOLD_OPEN, t, color);
    let error_bold = |t: &str| span(crate::output::ERROR_BOLD_OPEN, t, color);
    let warn_bold = |t: &str| span(crate::output::WARN_BOLD_OPEN, t, color);
    let fail_line = |t: &str| span(crate::output::ERROR_OPEN, t, color);

    let mut out = String::new();

    // The banner law: the sibling's `· doctor` interpunct, one blank
    // line after it.
    out.push_str(&brand("━━━ zenictra diagnostics report · doctor ━━━"));
    out.push('\n');
    out.push('\n');

    // The BUILD block: the flavor verdict leads (a downloaded binary
    // is the first question an owner asks), the seven compile-time
    // facts follow. Every row rides the field() law; the flavor's
    // token carries the bold tier, the facts stay plain.
    let lane = crate::info::build::ebpf_lane();
    let flavor = match lane {
        "source-built" | "prebuilt-staged" => {
            format!("{} (eBPF objects: {lane})", ok_bold("FULL-LIFE"))
        }
        other => format!("{} (eBPF objects: {other})", warn_bold("HALF-LIFE")),
    };
    out.push_str(&field("Build:", &flavor));
    out.push('\n');
    out.push_str(&field(
        "Version:",
        &format!("v{}", crate::info::build::VERSION),
    ));
    out.push('\n');
    out.push_str(&field("Commit:", crate::info::build::build_hash()));
    out.push('\n');
    out.push_str(&field("Variant:", &crate::info::build::build_label()));
    out.push('\n');
    out.push_str(&field("Built:", crate::info::build::build_time()));
    out.push('\n');
    out.push_str(&field("Rustc:", crate::info::build::rustc_version()));
    out.push('\n');
    out.push_str(&field("Profile:", &crate::info::build::profile_line()));
    out.push('\n');
    out.push('\n');

    // The kernel station — the attach chain's probes, re-run
    // read-only. The SAME pure lanes attach and status use; no new
    // check is invented here.
    let kernel_row = match &facts.floor {
        FloorOutcome::Met => facts.kernel_release.clone(),
        // night-cafe-5, the owner's honest caution: the line runs,
        // the promise does not follow it past the tested span.
        FloorOutcome::BeyondTested { release } => {
            format!(
                "{release} (beyond the newest tested line 7.4 — too latest, no \
                 smooth-run promise; running with care, as tuned)"
            )
        }
        // night-cafe-5, the owner's cold refusal: professional,
        // named, clean — never a crash, never a degraded run.
        FloorOutcome::TooOld { release } => {
            format!(
                "{release} (below the 6.6 LTS minimum — zenictra refuses to run \
                 here: the fentry input tap needs the 6.6+ kernel lane)"
            )
        }
        FloorOutcome::Unverifiable { detail } => detail.clone(),
    };
    out.push_str(&field("Kernel:", &kernel_row));
    out.push('\n');
    out.push_str(&field(
        "Lockdown:",
        if facts.lockdown_blocks {
            "kernel lockdown (integrity or confidentiality) refuses the BPF syscall"
        } else {
            "open — the BPF syscall lane is available"
        },
    ));
    out.push('\n');
    let bpffs_value = if facts.bpffs {
        ok_bold("YES")
    } else {
        error_bold("NO")
    };
    out.push_str(&field("BPF fs:", &bpffs_value));
    out.push('\n');
    out.push_str(&field(
        "vmlinux BTF:",
        if facts.vmlinux_btf {
            "readable at /sys/kernel/btf/vmlinux"
        } else {
            "/sys/kernel/btf/vmlinux is not readable — the fentry lane cannot resolve"
        },
    ));
    out.push('\n');

    // The session station — the two things `on` asks of the machine.
    // Root's shell never carries a desktop session, so the station
    // downgrades to a caution there (the zylaxion night-dinner-3
    // stance: a root doctor must not fail on facts that describe
    // nobody's desktop).
    if facts.root {
        out.push_str(&field(
            "Wayland:",
            "a root shell — the desktop session belongs to the user; re-run without sudo",
        ));
    } else {
        match &facts.wayland {
            WaylandState::Display(display) => {
                out.push_str(&field("Wayland:", &format!("$WAYLAND_DISPLAY = {display}")))
            }
            WaylandState::Socket => out.push_str(&field(
                "Wayland:",
                "$WAYLAND_SOCKET is set (the inherited-session shape)",
            )),
            WaylandState::Absent => out.push_str(&field(
                "Wayland:",
                "neither $WAYLAND_DISPLAY nor $WAYLAND_SOCKET is set — `on` needs the session",
            )),
        }
    }
    out.push('\n');
    if facts.root {
        out.push_str(&field(
            "uinput:",
            "root can write every device node — the user's grant is what `on` rides",
        ));
    } else {
        // The refusal names its shape and its one remedy: the
        // grant `sudo zenictra attach` arms, or the module.
        let uinput_row = match &facts.uinput_error {
            Some(NodeRefusal::Missing(err)) => format!(
                "{UINPUT_NODE} does not exist ({err}) — the uinput module is not loaded: sudo \
                 modprobe uinput"
            ),
            Some(NodeRefusal::Denied(err)) => format!(
                "{UINPUT_NODE} is not writable by this user ({err}) — run `sudo zenictra \
                 attach`: it plants the tap and hands this user the grant"
            ),
            Some(NodeRefusal::Other(err)) => {
                format!("{UINPUT_NODE} refused the open ({err})")
            }
            None if !facts.uinput_writable => format!("{UINPUT_NODE} is not writable by this user"),
            None => format!(
                "{UINPUT_NODE} opens read-write for this user (the grant `sudo zenictra attach` \
                 armed — probed by the real open `on` rides)"
            ),
        };
        out.push_str(&field("uinput:", &uinput_row));
    }
    out.push('\n');
    // The multitouch kernel row (night-caffeine-3): the doctor names
    // what the KERNEL does for multitouch — the peak truth, not a
    // hardcoded band. Protocol-B relays every slot the device
    // declares (the kernel's uinput core sets no slot ceiling; the
    // abs band IS the declaration), the consumers above the kernel
    // carry their own ceilings, and the session's adaptive arm
    // follows the kernel's word at create time.
    out.push_str(&field(
        "Multitouch:",
        &format!(
            "the kernel ({}) sets no protocol-B slot ceiling — the session's virtual \
             touchscreen declares the domain's band; consumers above the kernel carry \
             their own",
            facts.kernel_release
        ),
    ));
    out.push('\n');
    let root_value = if facts.root {
        ok_bold("YES")
    } else {
        warn_bold("NO")
    };
    out.push_str(&field("Root:", &root_value));
    out.push('\n');

    // The tap's live state — informational, never a verdict: a fresh
    // boot has no tap, and that is the lifecycle working, not a
    // sickness. The deep read is `zenictra status`.
    let tap_row = match facts.tap {
        TapState::Complete => "attached (every pin present) — the deep read is `zenictra status`",
        TapState::Partial => {
            "PARTIAL — some pins are missing (a crashed attach? `sudo zenictra attach` self-heals)"
        }
        TapState::Absent => "not attached — `sudo zenictra attach` plants it (once per boot)",
    };
    out.push_str(&field("tap:", tap_row));
    out.push('\n');

    // The report-level Warnings block: the sibling's law — every
    // caution names its fix INLINE, one `!` bullet per caution, the
    // whole bullet riding the warn tier. The failed rows above stay
    // factual; the alarm lives here.
    let mut warnings: Vec<String> = Vec::new();
    if facts.root {
        warnings.push(
            "running as root — the session verdicts above describe root's session, not \
             yours; re-run without sudo"
                .to_string(),
        );
    }
    match &facts.floor {
        FloorOutcome::Met => {}
        // night-cafe-5: the beyond-tested caution rides the warnings
        // block too — the inline fix pattern holds (the fix is
        // knowledge, not a command: report back, the owner's next
        // tested line widens the span).
        FloorOutcome::BeyondTested { release } => warnings.push(format!(
            "kernel {release} is newer than the newest tested line (7.4) — too \
             latest: no smooth-run promise at this line. zenictra runs with care, \
             as tuned; if a kernel lane misbehaves here, report the release — the \
             owner's next tested line widens the span"
        )),
        FloorOutcome::TooOld { release } => warnings.push(format!(
            "kernel {release} is below zenictra's minimum 6.6 — the tap's eBPF \
             surfaces need 6.6.0 or newer. Upgrade the kernel (any current LTS \
             qualifies) and re-run this command"
        )),
        FloorOutcome::Unverifiable { detail } => warnings.push(detail.clone()),
    }
    if facts.lockdown_blocks {
        warnings.push(
            "kernel lockdown refuses the BPF syscall — the tap cannot plant on a \
             locked-down host"
                .to_string(),
        );
    }
    if !facts.bpffs {
        warnings.push(
            "BPF filesystem not mounted at /sys/fs/bpf — mount it: sudo mount -t \
             bpf bpffs /sys/fs/bpf"
                .to_string(),
        );
    }
    if !facts.vmlinux_btf {
        warnings.push(
            "/sys/kernel/btf/vmlinux is not readable — the fentry lane cannot resolve \
             symbols"
                .to_string(),
        );
    }
    if !facts.root && matches!(facts.wayland, WaylandState::Absent) {
        warnings.push(
            "neither $WAYLAND_DISPLAY nor $WAYLAND_SOCKET is set — run zenictra \
             from inside the Wayland session (the desktop terminal)"
                .to_string(),
        );
    }
    if !facts.root && !facts.uinput_writable {
        let bullet = match &facts.uinput_error {
            Some(NodeRefusal::Missing(_)) => format!(
                "{UINPUT_NODE} does not exist — the uinput module is not loaded: sudo modprobe \
                 uinput (or the kernel lacks CONFIG_UINPUT)"
            ),
            _ => format!(
                "{UINPUT_NODE} is not writable — run `sudo zenictra attach`: it plants the tap \
                 and hands this user the grant (an attached tap is only re-granted); no udev \
                 rule, no systemd unit, no re-login"
            ),
        };
        warnings.push(bullet);
    }
    if !facts.retired.is_empty() {
        warnings.push(grant_node::retired_remedy(&facts.retired, facts.systemd));
    }
    if !warnings.is_empty() {
        out.push('\n');
        out.push_str(&warn_bold("Warnings:"));
        out.push('\n');
        for warning in &warnings {
            out.push_str(&warn_bold(&format!("  ! {warning}")));
            out.push('\n');
        }
    }

    // The exit verdict (zenictra's own law, deliberately stricter
    // than the sibling's): the kernel, lockdown, bpffs, vmlinux, and
    // — for a non-root run — the session station must all hold. The
    // tap's live state never counts; the root distortion is a
    // caution, never a failure.
    // night-cafe-5: the beyond-tested line is a HEALTHY machine
    // carrying a caution (the owner's contract: too latest is a
    // warning, never a refusal) — the exit verdict admits it with
    // the floor-met shape.
    let ok = matches!(
        facts.floor,
        FloorOutcome::Met | FloorOutcome::BeyondTested { .. }
    ) && !facts.lockdown_blocks
        && facts.bpffs
        && facts.vmlinux_btf
        && (facts.root || {
            matches!(
                facts.wayland,
                WaylandState::Display(_) | WaylandState::Socket
            ) && facts.uinput_writable
        });
    out.push('\n');
    if ok {
        out.push_str(&format!(
            "  {} run 'zenictra on' — the bubbles go live, the keys click.\n",
            ok_bold("Ready:")
        ));
    } else {
        out.push_str(&fail_line("Some checks failed — see above for fixes."));
        out.push('\n');
    }
    (out, ok)
}

/// Run the doctor verb. Returns the process exit code (0: every
/// verdict holds; 1: at least one failed — see above for fixes).
pub fn run() -> i32 {
    let facts = collect_facts();
    let (text, ok) = render_report(&facts, crate::output::stdout_color_enabled());
    for line in text.lines() {
        print_stdout_line(line);
    }
    i32::from(!ok)
}

#[cfg(test)]
#[path = "../../test/commands/doctor_tests.rs"]
mod tests;
