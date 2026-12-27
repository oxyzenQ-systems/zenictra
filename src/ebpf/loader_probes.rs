// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The loader's probe cluster (night-frontier-Z13, the 600-LOC
//! split): the facts the attach chain and the whole CLI read —
//! root, the kernel release, the 6.6 floor verdict in the attach
//! refusal vocabulary, lockdown, and the bpffs mount. Pure moves
//! from loader.rs: the names are re-exported there, so every call
//! site reads `loader::` exactly as it did (status, doctor, setup,
//! detach, and the attach pre-flight itself).

use super::AttachError;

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
