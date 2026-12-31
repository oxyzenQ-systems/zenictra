// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! `zenictra config-setup-new` — the fresh-estate verb
//! (night-masterzen-2; the ONE-file shape since night-cybergym-3):
//! plant a fresh zenictra.toml when the current one is tampered,
//! corrupt, or missing — the fix the tamper refusal names. A
//! HEALTHY file refuses (an accidental overwrite is the mistake the
//! refusal prevents: delete the file by hand first).

use crate::settings;

/// Run the verb. Returns the process exit code (0: planted; 1: the
/// healthy-file refusal).
pub fn run() -> i32 {
    match settings::plant_fresh() {
        Ok(path) => {
            println!(
                "zenictra: the fresh settings are planted at {} — the defaults, \
                 hash-verified on the disk",
                path.display()
            );
            0
        }
        Err(e) => {
            crate::output::error(e.to_string());
            1
        }
    }
}
