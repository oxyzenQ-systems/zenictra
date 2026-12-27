// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The /dev/uinput access diagnosis (night-caffeine-3, the owner's
//! reboot bug): `on` refused after every reboot with the generic
//! "install the rule" line even when the rule WAS installed. The
//! truth has three states, all readable without root:
//!
//! - [`UaccessState::RuleMissing`] — no rule installed anywhere; the
//!   grant itself is absent. The install recipe is the remedy.
//! - [`UaccessState::AclPending`] — the rule is installed and a
//!   local seat session is live, but the node's ACL has not landed
//!   for this session. THE REBOOT CASE: /dev/uinput is born at boot,
//!   before any seat session exists, so the uaccess builtin finds
//!   nobody to grant and logind's later re-apply misses the node on
//!   some systems. One command lands it without a reboot:
//!   `sudo udevadm trigger --subsystem-match=misc --sysname-match=uinput`.
//! - [`UaccessState::NoSeat`] — the rule is installed but this shell
//!   carries no local seat (SSH or pre-login). uaccess refuses by
//!   design here — the estate's own "designed failure, never a
//!   fallback" stance; the remedy is the desktop session, not a
//!   group or a chmod.
//!
//! A fourth shape rides the open's ENOENT arm (the uinput module
//! itself is not loaded) and carries the modprobe remedy.
//!
//! Laws:
//! - The probe reads the filesystem. It runs ONLY on a refused open
//!   (the error path) and inside `doctor`/`setup`'s own probe lanes —
//!   never on the happy path, never inside a miri-executed test (the
//!   admission law: filesystem-reading code stays out of the
//!   interpreted families). The pure remedies below are the test
//!   surface; the probe itself is a runtime fact reader, pinned by
//!   the native lanes' live runs.
//! - One truth, three readers: the error line, `doctor`'s row and
//!   warning, and `setup`'s capability note all render from THIS
//!   module's state machine — the wording cannot drift apart.
//!
//! What this module deliberately does NOT do: weaken the grant. No
//! group fallback, no MODE=0666, no root escalation — the rule's own
//! comment block names the philosophy (uaccess is scoped to the
//! active seat user and disappears at logout; a group is a forever
//! grant). The reboot case is a diagnosis gap, not a design gap.

use std::path::Path;

/// The rule's two canonical homes: the admin install path (the
/// recipe's own target) and the packaged path (a distro-style install
/// may land it there).
const RULE_PATHS: [&str; 2] = [
    "/etc/udev/rules.d/60-zenictra-uinput.rules",
    "/usr/lib/udev/rules.d/60-zenictra-uinput.rules",
];

/// The one-command trigger that lands the uaccess ACL on a node born
/// before the session (the reboot case's whole remedy).
pub(crate) const TRIGGER_REMEDY: &str =
    "sudo udevadm trigger --subsystem-match=misc --sysname-match=uinput";

/// The ENOENT remedy: the node is not there because the module is
/// not loaded.
pub(crate) const MODULE_MISSING_REMEDY: &str =
    "load the uinput module: sudo modprobe uinput (or the kernel lacks CONFIG_UINPUT)";

/// The uaccess grant's state for this user, this session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UaccessState {
    /// No rule installed anywhere — the grant itself is missing.
    RuleMissing,
    /// The rule is installed, a local seat session is live, and the
    /// node's ACL has not landed — the reboot case.
    AclPending,
    /// The rule is installed but this shell carries no local seat
    /// (SSH or pre-login) — the designed refusal.
    NoSeat,
}

/// Read the live state (the probe): the rule's presence across both
/// homes, then the seat marker. `/run/user/<uid>` is logind's own
/// creation at login — its existence IS the local-seat fact, no
/// systemd bus, no root, no guessing.
pub(crate) fn probe() -> UaccessState {
    let rule_installed = RULE_PATHS.iter().any(|p| Path::new(p).exists());
    if !rule_installed {
        return UaccessState::RuleMissing;
    }
    let run_user = format!("/run/user/{}", nix::unistd::getuid().as_raw());
    if Path::new(&run_user).exists() {
        UaccessState::AclPending
    } else {
        UaccessState::NoSeat
    }
}

/// The error-line remedy: the full sentence `on`'s refusal prints.
/// Pure — pinned by the in-module tests, miri-safe.
pub(crate) fn remedy(state: UaccessState) -> String {
    match state {
        UaccessState::RuleMissing => String::from(
            "install the udev uaccess rule (sudo cp scripts/package/60-zenictra-uinput.rules \
             /etc/udev/rules.d/, then sudo udevadm control --reload-rules && sudo udevadm \
             trigger) or run `on` through sudo",
        ),
        UaccessState::AclPending => format!(
            "the udev uaccess rule is installed and a local seat session is live, but the \
             node's ACL has not landed for this session (the reboot case: /dev/uinput is born \
             at boot, before the session) — run: {TRIGGER_REMEDY} (one command, no reboot; \
             or log out and back in)"
        ),
        UaccessState::NoSeat => String::from(
            "the udev uaccess rule is installed but this session carries no local seat \
             (SSH or pre-login) — uaccess refuses by design; run `on` from the desktop \
             session",
        ),
    }
}

/// The row note: the shorter sentence `setup`'s capability row and
/// `doctor`'s factual row print. Pure — pinned by the in-module
/// tests, miri-safe.
pub(crate) fn note(state: UaccessState) -> String {
    match state {
        UaccessState::RuleMissing => String::from("no uaccess rule is installed"),
        UaccessState::AclPending => format!(
            "the rule is installed but the session's ACL has not landed (the reboot \
             case) — run: {TRIGGER_REMEDY}"
        ),
        UaccessState::NoSeat => {
            String::from("the rule is installed but no local seat holds this shell")
        }
    }
}

#[cfg(test)]
#[path = "../../test/mtouch/uaccess_tests.rs"]
mod tests;
