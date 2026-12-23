// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The tap loader — attach and the attach-failure protocol.
//!
//! This is the privileged one-shot that replaces daemon startup. It
//! loads the embedded tap object, attaches the fentry program,
//! initializes the control plane, and pins EVERYTHING to bpffs —
//! then the process may exit, because the pinned link keeps the tap
//! alive and the pinned maps keep the state alive. After `attach`
//! returns, nothing of zenictra is resident in userspace.
//!
//! ## The attach lane (the contract's law)
//!
//! Exactly ONE lane exists: `fentry:input_event` —
//! BPF_PROG_TYPE_TRACING on the exported `input_event()` function via
//! the BTF trampoline. Aya resolves the attach_btf_id at load time
//! from /sys/kernel/btf/vmlinux. There is NO fallback chain: an
//! attach that cannot ride this lane fails with the reason printed
//! and nothing half-attached (the project contract: "if the attach
//! fails, print the reason and exit — there is no fallback lane").
//!
//! ## The pre-flight
//!
//! Before anything loads, the kernel facts are probed and classified:
//! root privileges, the 6.6 kernel floor (the night-independent-3
//! law: no 6.5-and-older and no legacy kernels — the 6.6 LTS line is
//! the floor), the lockdown posture, the bpffs mount, and readable
//! vmlinux BTF. Each refusal names the
//! exact fix, the same verdicts the hardening pass re-checks.
//!
//! ## Ownership model
//!
//! Attach runs as root (`sudo zenictra attach`), and when invoked
//! through sudo the pins are chowned to the invoking user — so the
//! unprivileged player and CLI can open the pinned maps afterwards
//! (bpffs file permissions govern pinned map access, the same posture
//! systemd-tmpfiles-style boot units use).
//!
//! ## Idempotence and self-heal
//!
//! A complete pin set is already-attached (a success shape — running
//! attach twice is fine); a partial pin set (a crashed attach, a
//! manual `rm`) is cleaned and replanted. The stale-state forensics a
//! daemon needed (PID files, /proc/exe identity checks) reduce to
//! "pins exist and are complete", because the kernel owns the state.

use aya::maps::Array;
use aya::programs::FEntry;
use aya::{Btf, Ebpf, maps::MapData};

use super::bpf_syscall;
use super::embedded;
use super::pin;

/// The embedded pure-Rust tap object: the aya-ebpf ELF staged into
/// OUT_DIR by build.rs (the nested nightly cross-build). It rides
/// inside the aligned wrapper — see `embedded.rs` for the alignment
/// contract.
pub(crate) static TAP_ELF: &[u8] =
    &embedded::AlignedElf::new(*include_bytes!(concat!(env!("OUT_DIR"), "/zenictra-tap.o"))).bytes;

/// The program name in the tap object (the ELF symbol — see
/// ebpf/src/main.rs).
const FENTRY_PROGRAM: &str = "fentry_input_event";

/// The control plane slot contract — the userspace mirror of
/// `control_slots` in ebpf/src/main.rs. Keep both sides in lockstep.
pub mod control {
    /// 1 while the player runs. The kernel gate reads ONLY this slot.
    pub const ENABLED: u32 = 0;
    /// The player process pid — `off` reads it to wake the player.
    /// The kernel never reads it (a userspace-only slot).
    pub const PLAYER_PID: u32 = 1;
    /// The echo-suppression slot (night-cybergym-3, the 50-key law):
    /// while the player injects an ARROW key on the virtual pointer,
    /// the slot holds that arrow's keycode — the tap skips the
    /// matching event so the player's own echo (uinput's write path
    /// re-enters input_event()) never loops. The player arms it
    /// before each arrow write and clears it after; `on` probes the
    /// slot at startup so a control map pinned before the lane
    /// existed (an old attach) refuses honestly, naming the re-attach
    /// fix.
    pub const ECHO_SUPPRESS: u32 = 2;
}

/// The ring buffer record — layout contract with `KeyRingEvent` in
/// ebpf/src/main.rs (16 bytes: repr(C) puts ts_us at 0 and the two
/// u32s at 8/12 — the identical shape on both sides is the contract).
/// The player parses ring items into THIS type directly.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyRingEvent {
    /// CLOCK_MONOTONIC microseconds (stamped by the tap).
    pub ts_us: u64,
    /// The evdev keycode (e.g. KEY_A = 30).
    pub keycode: u32,
    /// 1 = press, 0 = release (the M2 value law: both halves reach
    /// the player; autorepeat (2) died in-kernel).
    pub value: u32,
}

/// The classified attach failure — every refusal names the cause and
/// the fix; nothing arrives as a bare errno.
#[derive(Debug)]
pub enum AttachError {
    /// Attach needs root; the invoking user is not root.
    NotRoot,
    /// The running kernel is below the 6.6 floor.
    KernelTooOld { release: String },
    /// Kernel lockdown is active in a mode that blocks BPF program
    /// load.
    LockdownActive,
    /// /sys/fs/bpf is not a mounted bpffs.
    BpffsUnavailable,
    /// /sys/kernel/btf/vmlinux is missing or unreadable — the fentry
    /// lane cannot resolve its attach target without it.
    NoVmlinuxBtf { detail: String },
    /// The embedded object sits at an unaligned address — a build
    /// regression, not an environment problem.
    ObjectUnaligned { detail: String },
    /// The supply-chain anchor gate refused: the embedded tap object
    /// does not re-hash to the build-time stamp (or the stamp is
    /// absent — an out-of-tree compile bypassing build.rs). The
    /// loader refuses to load an unsealed object into the kernel.
    ObjectUnsealed { detail: String },
    /// The object failed to load (parse or verifier).
    ObjectLoad { detail: String },
    /// The fentry program failed to load.
    ProgramLoad { detail: String },
    /// The tracing-link syscall failed.
    LinkFailed { errno: i32 },
    /// A pin operation failed.
    PinFailed { path: String },
    /// Anything else, named honestly.
    Unknown { detail: String },
}

impl core::fmt::Display for AttachError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            AttachError::NotRoot => write!(
                f,
                "attach needs root — run it through sudo (sudo zenictra attach)"
            ),
            AttachError::KernelTooOld { release } => write!(
                f,
                "kernel {release} is below the 6.6 minimum — zenictra is eBPF-only, \
                 upgrade the kernel (6.6 LTS or newer, no legacy systems)"
            ),
            AttachError::LockdownActive => write!(
                f,
                "kernel lockdown is active and blocks BPF program load — zenictra's fentry \
                 tap cannot attach under lockdown (check /sys/kernel/security/lockdown)"
            ),
            AttachError::BpffsUnavailable => write!(
                f,
                "/sys/fs/bpf is not a mounted bpffs — the pin plane is unavailable"
            ),
            AttachError::NoVmlinuxBtf { detail } => write!(
                f,
                "no usable vmlinux BTF ({detail}) — the fentry lane resolves its attach \
                 target from /sys/kernel/btf/vmlinux; a kernel built without \
                 CONFIG_DEBUG_INFO_BTF=y cannot host the tap"
            ),
            AttachError::ObjectUnaligned { detail } => write!(f, "{detail}"),
            AttachError::ObjectUnsealed { detail } => write!(
                f,
                "the tap object failed the supply-chain anchor gate: {} — the loader \
                 refuses to load an unsealed object into the kernel (run `zenictra sig` \
                 for the full depth-matrix verdict)",
                detail.trim_end()
            ),
            AttachError::ObjectLoad { detail } => {
                write!(f, "failed to load the tap object: {detail}")
            }
            AttachError::ProgramLoad { detail } => {
                write!(f, "the fentry program did not load: {detail}")
            }
            AttachError::LinkFailed { errno } => write!(
                f,
                "the fentry tracing link failed (errno {errno}) — the program loaded but \
                 the attachment did not; nothing stays attached"
            ),
            AttachError::PinFailed { path } => write!(f, "pinning failed at {path}"),
            AttachError::Unknown { detail } => write!(f, "{detail}"),
        }
    }
}

impl std::error::Error for AttachError {}

/// Attach the tap: the privileged one-shot.
///
/// Returns a human-readable summary the CLI prints verbatim; every
/// failure is a classified [`AttachError`] and never leaves a partial
/// pin set.
pub fn attach() -> Result<String, AttachError> {
    // 1. Idempotence outranks the gate: a complete pin set IS a
    //    working tap. A transient probe hiccup must never tear down
    //    what already works. The second attach is a success shape;
    //    the early return still runs the hand-over when root (a
    //    boot-time attach may have run before anyone logged in, so
    //    the pins are root-owned — this lane is the one-command heal:
    //    `sudo zenictra attach` after login hands them over without
    //    the detach cycle).
    if pin::all_pins_present() {
        let ownership = if current_user_is_root() {
            hand_pins_to_desktop_user()
        } else {
            String::new()
        };
        return Ok(format!(
            "tap is already attached — nothing to do (all pins present; `zenictra detach` \
             removes it){ownership}"
        ));
    }

    // 2. THE SUPPLY-CHAIN ANCHOR GATE (night-netrunner-Z1, the
    //    zylaxion loader shape ported): the loader refuses an
    //    unsealed object BEFORE anything else it does — the
    //    artifact's own integrity is a precondition for every probe
    //    and syscall that follows (a tampered binary must not be
    //    trusted to report about the host either). The gate re-hashes
    //    the bytes it is about to hand the kernel against the
    //    build-time stamp (ZENICTRA_TAP_OBJECT_B3) — the same verdict
    //    the sig report's D4 row renders, one core in
    //    [`crate::ebpf::attest`], so the two surfaces can never
    //    disagree about whether the object is sealed. Fail-closed:
    //    only `Pass` loads — a `refused` drift AND an `unavailable`
    //    stamp (an out-of-tree compile that bypassed build.rs) both
    //    refuse — while the sig report's D4 row renders the same
    //    verdict's honest word.
    match crate::ebpf::attest::object_anchor_verdict(option_env!("ZENICTRA_TAP_OBJECT_B3"), TAP_ELF)
    {
        (crate::ebpf::attest::DepthStatus::Pass, _) => {}
        (_, verdict) => {
            return Err(AttachError::ObjectUnsealed { detail: verdict });
        }
    }

    // 3. The privilege gate.
    if !current_user_is_root() {
        return Err(AttachError::NotRoot);
    }

    // 3. The kernel facts, each refusal classified.
    let release = kernel_release();
    if let Some(reason) = kernel_floor_verdict(release.as_deref()) {
        return Err(reason);
    }
    if lockdown_blocks_bpf() {
        return Err(AttachError::LockdownActive);
    }
    if !bpffs_mounted() {
        return Err(AttachError::BpffsUnavailable);
    }
    let btf = match Btf::from_sys_fs() {
        Ok(btf) => btf,
        Err(e) => {
            return Err(AttachError::NoVmlinuxBtf {
                detail: e.to_string(),
            });
        }
    };

    // 4. Self-heal for the partial set: a crashed attach left pins
    //    behind — clean them before replanting.
    if pin::any_pin_present() {
        let (removed, _) = pin::clear_pins();
        log_line(&format!(
            "cleaned partial pin set before re-attach: {removed:?}"
        ));
    }

    // 5. A stale pin directory — a prior attempt mkdir'd it and
    //    failed before planting anything — is removed here, the same
    //    classified path detach uses. Foreign entries are NOT ours to
    //    remove — the honest refusal names them.
    match pin::remove_dir_classified(std::path::Path::new(pin::PIN_DIR)) {
        pin::PinDirRemoval::Removed => {
            log_line("removed a stale pin directory left by a prior failed attach");
        }
        pin::PinDirRemoval::AlreadyAbsent => {}
        pin::PinDirRemoval::LeftForeignEntries => {
            return Err(AttachError::PinFailed {
                path: format!(
                    "{} holds entries zenictra did not create — remove them by hand and \
                     re-run attach",
                    pin::PIN_DIR
                ),
            });
        }
        pin::PinDirRemoval::Unexpected(e) => {
            return Err(AttachError::PinFailed {
                path: format!(
                    "{} (a stale directory could not be removed): {e}",
                    pin::PIN_DIR
                ),
            });
        }
    }

    // 6. The pin directory must exist before anything pins into it.
    if let Err(e) = std::fs::create_dir(pin::PIN_DIR) {
        return Err(AttachError::PinFailed {
            path: format!("{} (is bpffs mounted?): {e}", pin::PIN_DIR),
        });
    }

    // The failure protocol from here on: clean every pin this attempt
    // planted, then return the error. Nothing half-attached.
    match plant(&btf) {
        Ok(()) => {
            // 7. Hand the pins to the desktop user so the
            //    unprivileged player and CLI can open them afterwards.
            let ownership = hand_pins_to_desktop_user();
            // 8. THE TRANSPARENCY RECORD (night-netrunner-Z1): what
            //    loaded, when, from which commit, under whose
            //    signature — appended to the local hash-chained
            //    attestation log (/var/lib/zenictra/attestation.log).
            //    Fail-OPEN by design: the log is evidence, not a gate
            //    — an unwritable state directory (a read-only host, a
            //    stripped container) warns and the attach stands; the
            //    kernel state remains the tap's truth. Only a SUCCESS
            //    writes: the log records what actually loaded, never
            //    an attempt (failures carry the attach error lane).
            //    zenictra's chain step is the single fentry path —
            //    there is no fallback chain to name.
            let record = crate::ebpf::attest::log::AttestRecord {
                timestamp: crate::info::clock::iso_utc_millis(),
                commit: crate::info::build::build_hash().to_string(),
                tap_b3: crate::ebpf::attest::tap_object_digest_hex(),
                sig_state: crate::info::build::vcs_commit_sig().to_string(),
                chain_step: "fentry".to_string(),
            };
            let log_path = std::path::Path::new(crate::ebpf::attest::log::ATTEST_LOG_PATH);
            if let Err(e) = crate::ebpf::attest::log::append(log_path, &record) {
                crate::output::warning(format!(
                    "could not append the attestation record to {}: {e} — the attach stands, \
                     the log does not carry it",
                    crate::ebpf::attest::log::ATTEST_LOG_PATH
                ));
            }
            Ok(format!(
                "attach: fentry:input_event\ntap attached: program {} ({} bytes), link \
                 pinned, control plane live (gate: off, player: none){ownership}",
                pin::PIN_PROG,
                TAP_ELF.len(),
            ))
        }
        Err(e) => {
            let (removed, _) = pin::clear_pins();
            log_line(&format!(
                "attach failed ({e}); cleaned {} pin(s) — nothing of zenictra remains \
                 half-attached",
                removed.len()
            ));
            Err(e)
        }
    }
}

/// The plant half (after the pre-flight): load the object, load the
/// fentry program against the kernel's BTF, pin the link, then
/// initialize and pin the control plane.
fn plant(btf: &Btf) -> Result<(), AttachError> {
    // The alignment preflight (the AlignedElf contract):
    // structurally impossible now, kept so a regression diagnoses in
    // one line.
    if let Some(violation) = embedded::alignment_violation(TAP_ELF, "zenictra-tap") {
        return Err(AttachError::ObjectUnaligned { detail: violation });
    }

    // Load the object (map relocations happen here).
    let mut bpf = Ebpf::load(TAP_ELF).map_err(|e| AttachError::ObjectLoad {
        detail: e.to_string(),
    })?;

    // The program loads BEFORE any map leaves the object: Bpf::load
    // relocates every program against every map's real fd at parse
    // time, so a map taken out of the object and dropped CLOSES that
    // fd — a later program load would present the kernel a dead fd
    // and the verifier answers EBADF.
    let prog: &mut FEntry = bpf
        .program_mut(FENTRY_PROGRAM)
        .ok_or_else(|| AttachError::Unknown {
            detail: format!("the tap object carries no '{FENTRY_PROGRAM}' program"),
        })?
        .try_into()
        .map_err(|e| AttachError::Unknown {
            detail: format!("'{FENTRY_PROGRAM}' is not an fentry program: {e}"),
        })?;
    prog.load("input_event", btf)
        .map_err(|e| AttachError::ProgramLoad {
            detail: e.to_string(),
        })?;

    use std::os::fd::{AsFd as _, AsRawFd as _};
    let prog_fd = prog
        .fd()
        .map_err(|e| AttachError::Unknown {
            detail: format!("failed to get the loaded program fd: {e}"),
        })?
        .as_fd()
        .as_raw_fd();

    // The link: create and pin — the whole attachment, in two
    // syscalls. The pin keeps the tap alive after this process exits.
    bpf_syscall::create_and_pin_fentry_link(prog_fd, pin::PIN_LINK)?;
    prog.pin(pin::PIN_PROG)
        .map_err(|e| AttachError::PinFailed {
            path: format!("{} ({e})", pin::PIN_PROG),
        })?;

    // The control plane: initialize and pin. The defaults put the tap
    // in a defined idle posture — gate off, no player registered.
    {
        let map = bpf
            .take_map("control")
            .ok_or_else(|| AttachError::Unknown {
                detail: "the tap object carries no 'control' map".to_string(),
            })?;
        let mut control_map: Array<MapData, u32> =
            Array::try_from(map).map_err(|e| AttachError::Unknown {
                detail: format!("'control' is not an array map: {e}"),
            })?;
        let defaults = [
            (control::ENABLED, 0),
            (control::PLAYER_PID, 0),
            (control::ECHO_SUPPRESS, 0),
        ];
        for (slot, value) in defaults {
            control_map
                .set(slot, &value, 0)
                .map_err(|e| AttachError::Unknown {
                    detail: format!("control init failed at slot {slot}: {e}"),
                })?;
        }
        control_map
            .pin(pin::PIN_MAP_CONTROL)
            .map_err(|e| AttachError::PinFailed {
                path: format!("{} ({e})", pin::PIN_MAP_CONTROL),
            })?;
    }

    // The event stream pins as-is (a fresh ring buffer is zeroed by
    // the kernel; no initialization needed).
    bpf.take_map("events")
        .ok_or_else(|| AttachError::Unknown {
            detail: "the tap object carries no 'events' map".to_string(),
        })?
        .pin(pin::PIN_MAP_EVENTS)
        .map_err(|e| AttachError::PinFailed {
            path: format!("{} ({e})", pin::PIN_MAP_EVENTS),
        })?;

    // The overflow ledger pins as-is (zeroed by the kernel; the
    // player polls it, night-masterzen-4).
    bpf.take_map("dropped")
        .ok_or_else(|| AttachError::Unknown {
            detail: "the tap object carries no 'dropped' map".to_string(),
        })?
        .pin(pin::PIN_MAP_DROPPED)
        .map_err(|e| AttachError::PinFailed {
            path: format!("{} ({e})", pin::PIN_MAP_DROPPED),
        })?;

    Ok(())
}

/// True when the effective user is root.
pub fn current_user_is_root() -> bool {
    nix::unistd::geteuid().is_root()
}

/// The running kernel release (/proc/sys/kernel/osrelease), None when
/// unreadable — the verdict lane names that honestly.
pub fn kernel_release() -> Option<String> {
    std::fs::read_to_string("/proc/sys/kernel/osrelease")
        .ok()
        .map(|s| s.trim().to_string())
}

/// The 6.6 floor verdict (the night-independent-3 law): `Some(classified
/// refusal)` when the kernel is too old or the release is unreadable,
/// `None` when the floor holds. Each version component reads by its
/// leading digits, so a git-built rc release ("6.13-rc5" — the two-part
/// shape the merge window builds) gets the verdict of its line instead
/// of a bogus below-floor refusal; a digit-free component still refuses,
/// the safe direction.
/// The 6.6 floor verdict (the night-independent-3 law): `Some(classified
/// refusal)` when the kernel is too old or the release is unreadable,
/// `None` when the floor holds. The pure parse lane lives in
/// [`crate::ebpf::floor`] (std-only, the verifier lane's own module);
/// this wrapper translates its verdicts into the attach refusal
/// vocabulary the attach chain speaks.
pub fn kernel_floor_verdict(release: Option<&str>) -> Option<AttachError> {
    crate::ebpf::floor::kernel_floor_verdict(release).map(|verdict| match verdict {
        crate::ebpf::floor::FloorVerdict::TooOld { release } => AttachError::KernelTooOld {
            release: release.to_string(),
        },
        crate::ebpf::floor::FloorVerdict::Unverifiable { detail } => AttachError::Unknown {
            detail: detail.to_string(),
        },
    })
}

/// True when kernel lockdown is active in a mode that blocks BPF
/// program load (integrity or confidentiality). An unreadable lockdown
/// file reads as NOT active — the honest answer for a kernel built
/// without CONFIG_SECURITY_LOCKDOWN_LSM, where lockdown cannot block
/// anything.
pub fn lockdown_blocks_bpf() -> bool {
    let Ok(content) = std::fs::read_to_string("/sys/kernel/security/lockdown") else {
        return false;
    };
    let content = content.trim();
    // The file renders as "[none] integrity confidentiality" — the
    // bracketed value is the active mode.
    let active = content
        .split(['[', ']'])
        .find(|s| !s.is_empty() && content.contains(&format!("[{s}]")))
        .unwrap_or("none");
    !(active == "none" || active.is_empty())
}

/// True when /sys/fs/bpf is a mounted bpffs (the statfs f_type check —
/// BPF_FS_MAGIC, 0xcafe4a11).
pub fn bpffs_mounted() -> bool {
    // SAFETY: a plain statfs(2) over a fixed path into a kernel-owned
    // struct; nothing outlives the call.
    let mut buf: libc::statfs = unsafe { std::mem::zeroed() };
    let rc = unsafe { libc::statfs(c"/sys/fs/bpf".as_ptr(), &mut buf) };
    rc == 0 && buf.f_type == 0xcafe4a11
}

/// Chown the pinned files and the pin directory to the desktop user
/// so the unprivileged player and CLI can open them (and DETACH them
/// — the directory carries the unlink permission), then verify the
/// owner can actually WALK to them: a bpffs mount in mode 0700 (the
/// Debian 13 default; systemd mounts the API filesystem shut) blocks
/// every stat() through `/sys/fs/bpf`, so the hand-over opens the
/// front door by the ONE missing bit — other-execute, never
/// other-read (a user who knows a path may walk it; nobody gains
/// listing, and the pins themselves stay 0600).
///
/// The recipient resolves through [`desktop_recipient`]: the invoking
/// sudo user first (the attach ran under `sudo` — the human who asked
/// for the tap), then the first desktop runtime directory under
/// `/run/user/<uid>`, uid >= 1000, the lowest wins — the boot lane,
/// where a systemd oneshot ran before anyone logged in. With no
/// recipient at all the pins stay root-owned and nothing is relaxed —
/// honest about that in the summary.
fn hand_pins_to_desktop_user() -> String {
    match desktop_recipient() {
        Ok((entry, lane)) => hand_pins_to(&entry, lane),
        Err(note) => format!(" ({note})"),
    }
}

/// The resolved hand-over recipient: the invoking sudo user first,
/// then the first desktop runtime directory under `/run/user`. A
/// `$SUDO_USER` that is set but unresolvable does NOT fall through:
/// the invoking identity was named and lost, and hiding that behind a
/// scan would be a lie.
fn desktop_recipient() -> Result<(nix::unistd::User, &'static str), String> {
    if let Ok(user) = std::env::var("SUDO_USER")
        && !user.is_empty()
        && user != "root"
    {
        return match nix::unistd::User::from_name(&user).ok().flatten() {
            Some(entry) => Ok((entry, "")),
            None => {
                Err("the invoking sudo user is not resolvable — pins stay root-owned".to_string())
            }
        };
    }
    match first_desktop_runtime_user() {
        Some((_, entry)) => Ok((entry, " — resolved from /run/user")),
        None => Err(
            "no desktop user to receive the pins — they stay root-owned; after logging in, \
             `sudo zenictra attach` hands them over"
                .to_string(),
        ),
    }
}

/// The boot-lane recipient: the first desktop runtime directory under
/// `/run/user` with uid >= 1000 (systemd-logind creates it at the
/// user's first login). Non-numeric entries and the system uid range
/// are skipped; on a multi-seat host the lowest uid wins —
/// deterministic, and the common case is one desktop user.
fn first_desktop_runtime_user() -> Option<(String, nix::unistd::User)> {
    let mut best: Option<u32> = None;
    for entry in std::fs::read_dir("/run/user").ok()?.flatten() {
        let Ok(uid) = entry.file_name().to_string_lossy().parse::<u32>() else {
            continue;
        };
        if uid < 1000 {
            continue;
        }
        if best.is_none_or(|current| uid < current) {
            best = Some(uid);
        }
    }
    let entry = nix::unistd::User::from_uid(nix::unistd::Uid::from_raw(best?))
        .ok()
        .flatten()?;
    Some((entry.name.clone(), entry))
}

/// The chown + relax workhorse behind [`hand_pins_to_desktop_user`]:
/// hand every present pin to `entry`, then — when that owner cannot
/// walk the bpffs mount — relax the front door by the one bit. `lane`
/// annotates the summary note with where the recipient came from.
fn hand_pins_to(entry: &nix::unistd::User, lane: &str) -> String {
    let mut handed = 0usize;
    // The pin directory FIRST: unlink permission lives on the
    // containing directory, so a hand-over that stopped at the pin
    // files left the user able to OPEN the pins but never to DETACH
    // them. Owning the directory grants the user create/unlink rights
    // inside it; the pin files stay 0600.
    if std::os::unix::fs::chown(
        std::path::Path::new(pin::PIN_DIR),
        Some(u32::from(entry.uid)),
        Some(u32::from(entry.gid)),
    )
    .is_ok()
    {
        handed += 1;
    }
    for path in pin::ALL_PINS {
        if std::path::Path::new(path).exists()
            && std::os::unix::fs::chown(
                std::path::Path::new(path),
                Some(u32::from(entry.uid)),
                Some(u32::from(entry.gid)),
            )
            .is_ok()
        {
            handed += 1;
        }
    }
    if handed == 0 {
        return " (pin ownership unchanged — unprivileged surfaces may not open them)".to_string();
    }
    let mut note = format!(
        " (pins owned by the hand-over recipient{lane} — unprivileged surfaces can open them)"
    );
    if !bpffs_traversable() {
        match relax_bpffs_traversal() {
            Ok(old) => {
                log_line(&format!(
                    "bpffs front door: /sys/fs/bpf was mode {old:o} — set o+x so the \
                     recipient reaches the pins (undo: sudo chmod o-x /sys/fs/bpf)"
                ));
                note.push_str(&format!(
                    " — bpffs mount relaxed o+x for the recipient (was mode {old:o})"
                ));
            }
            Err(e) => {
                log_line(&format!(
                    "bpffs front door stayed shut: /sys/fs/bpf is not traversable for the \
                     recipient and the chmod failed: {e} — the unprivileged verbs will \
                     refuse; fix by hand: sudo chmod o+x /sys/fs/bpf"
                ));
            }
        }
    }
    note
}

/// True when some user other than root can traverse /sys/fs/bpf (the
/// o+x bit — the walk-to-a-pin permission). Root always traverses;
/// this fact is about the hand-over recipient.
fn bpffs_traversable() -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata("/sys/fs/bpf")
        .map(|m| m.permissions().mode() & 0o001 != 0)
        .unwrap_or(false)
}

/// Open the bpffs front door by one bit: add other-execute to
/// /sys/fs/bpf. Returns the previous permission bits for the log.
/// Runs inside attach — root, after the pins were handed to the
/// desktop user — so the relax IS the hand-over's last step, never a
/// standalone lane.
fn relax_bpffs_traversal() -> std::io::Result<u32> {
    use std::os::unix::fs::PermissionsExt;
    let meta = std::fs::metadata("/sys/fs/bpf")?;
    let old = meta.permissions().mode() & 0o7777;
    let mut perms = meta.permissions();
    perms.set_mode(old | 0o001);
    std::fs::set_permissions("/sys/fs/bpf", perms)?;
    Ok(old)
}

/// The attach lane's diagnostic line — plain stderr, no logging
/// facade to wire (the M0 shape: the summary is the interface).
fn log_line(message: &str) {
    eprintln!("zenictra: {message}");
}

#[cfg(test)]
#[path = "../../test/ebpf/loader_tests.rs"]
mod tests;
