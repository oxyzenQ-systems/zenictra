// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! `zenictra attach` — the privileged one-shot: load the tap, pin
//! everything, hand the pins to the desktop user.

use crate::ebpf::loader;

/// Run the attach verb. Returns the process exit code.
pub fn run() -> i32 {
    match loader::attach() {
        Ok(summary) => {
            println!("{summary}");
            0
        }
        Err(e) => {
            crate::output::error(format!("attach failed: {e}"));
            1
        }
    }
}
