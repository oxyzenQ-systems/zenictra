// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! `zenictra attach` — the privileged one-shot, and the ONLY command
//! a machine ever needs from root (night-latenight-1): load the tap,
//! pin everything, hand the pins to the desktop user, and arm that
//! user's /dev/uinput grant — verified before this verb returns.
//! Then `zenictra on` runs unprivileged. No udev rule, no systemd
//! unit, no reboot, no login hand-over.

use crate::ebpf::loader;

/// Run the attach verb. Returns the process exit code: 0 when the
/// tap stands AND the grant holds; 1 when the tap stands but the
/// grant did not land (`on` would refuse — named, never masked).
pub fn run() -> i32 {
    match loader::attach() {
        Ok(outcome) => {
            println!("{}", outcome.summary);
            if !outcome.grant_ok {
                crate::output::error(
                    "the tap is attached, but `zenictra on` will refuse: the /dev/uinput grant \
                     did not land (see the line above); `sudo zenictra on` still works",
                );
                return 1;
            }
            0
        }
        Err(e) => {
            crate::output::error(format!("attach failed: {e}"));
            1
        }
    }
}
