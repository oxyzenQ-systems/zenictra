// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The attach lane's hand-over cluster (night-cybercryo-3, the
//! 600-LOC split): moved whole from loader.rs — the desktop
//! recipient's resolution (the invoking sudo user first, then the
//! first desktop runtime under /run/user), the pin handover itself
//! (chown to the recipient, the bpffs traversal relax), the
//! traversability probe, and the lane's plain diagnostic line. One
//! concern one file: loader.rs attaches, this file hands the tap
//! AND the one permission `on` needs to the desktop.
//!
//! The recipient resolves through [`desktop_recipient`]: the invoking
//! sudo user first (the attach ran under `sudo` — the human who asked
//! for the tap), then the first desktop runtime directory under
//! `/run/user/<uid>`, uid >= 1000, the lowest wins — the lane for a
//! root shell `sudo` never touched (`su -`). With no recipient at all
//! the pins stay root-owned and nothing is relaxed — honest about
//! that in the summary.
//!
//! night-latenight-1, the owner's two-command contract: the hand-over
//! arms the /dev/uinput grant for the SAME recipient in the same run
//! ([`crate::inject::grant_node`]). The retired design left that
//! grant to a udev rule, logind's uaccess, a boot oneshot and a login
//! hand-over unit; now `sudo zenictra attach` is the whole recipe —
//! the tap, the pins' owner, and the node's grant land together,
//! verified before the verb returns.

// The pin table (the sibling module): the handover walks ALL_PINS.
use super::super::pin;

/// The hand-over's whole job (night-latenight-1): resolve the
/// desktop recipient once, hand the pins over, and arm the
/// /dev/uinput grant for that same user. The note rides the attach
/// summary; the bool says whether the grant holds — a failed arm is
/// named on stderr and in the note, and the caller turns it into the
/// verb's exit (the tap stands; `on` will refuse; `sudo zenictra on`
/// still works).
pub(super) fn hand_over_to_desktop() -> (String, bool) {
    let Err(note) = desktop_recipient() else {
        return hand_over_resolved();
    };
    (format!(" ({note})"), true)
}

/// The resolved half of [`hand_over_to_desktop`]: pins, then grant.
fn hand_over_resolved() -> (String, bool) {
    let Ok((entry, lane)) = desktop_recipient() else {
        unreachable!("the recipient resolved a moment ago")
    };
    let mut note = hand_pins_to(&entry, lane);
    match crate::inject::grant_node::arm(&entry) {
        Ok(report) => {
            note.push_str(&format!("; {report}"));
            (note, true)
        }
        Err(e) => {
            log_line(&format!("uinput grant FAILED: {e}"));
            note.push_str("; the /dev/uinput grant did NOT land — see the line above");
            (note, false)
        }
    }
}

/// Detach's grant half (night-latenight-1): revoke the /dev/uinput
/// grant for the desktop recipient. `None` when this user is not
/// root (the grant outlives an unprivileged detach — root revokes
/// it); otherwise the note, a failure included and never masked.
pub(crate) fn revoke_grant() -> Option<String> {
    if !super::current_user_is_root() {
        return None;
    }
    let Ok((entry, _lane)) = desktop_recipient() else {
        return Some(String::from(
            "uinput grant: no desktop user resolves — nothing to revoke",
        ));
    };
    match crate::inject::grant_node::revoke(&entry) {
        Ok(report) => Some(report.to_string()),
        Err(e) => Some(format!("uinput grant NOT revoked: {e}")),
    }
}

/// The resolved hand-over recipient: the invoking sudo user first,
/// then the first desktop runtime directory under `/run/user`. A
/// `$SUDO_USER` that is set but unresolvable does NOT fall through:
/// the invoking identity was named and lost, and hiding that behind a
/// scan would be a lie.
pub(super) fn desktop_recipient() -> Result<(nix::unistd::User, &'static str), String> {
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
pub(super) fn first_desktop_runtime_user() -> Option<(String, nix::unistd::User)> {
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
pub(super) fn hand_pins_to(entry: &nix::unistd::User, lane: &str) -> String {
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
pub(super) fn bpffs_traversable() -> bool {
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
pub(super) fn relax_bpffs_traversal() -> std::io::Result<u32> {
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
pub(super) fn log_line(message: &str) {
    eprintln!("zenictra: {message}");
}
