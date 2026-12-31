// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! `zenictra detach` — remove the pin set: unlink the link first
//! (that detaches the tap), then the program and the maps, then the
//! pin directory. Root or the pin owner; idempotent and best-effort
//! with every outcome classified and reported.

use crate::ebpf::loader;
use crate::ebpf::pin;

/// Run the detach verb. Returns the process exit code.
pub fn run() -> i32 {
    // 1. The refusal lane: nothing to detach is a success shape
    //    (idempotent), reported honestly.
    if !pin::any_pin_present() {
        println!("nothing to detach — no pins present (the tap is not attached)");
        return 0;
    }

    // 2. The permission pre-flight: unlink lives on the pin
    //    directory, rmdir on its parent. Root bypasses DAC entirely.
    if !loader::current_user_is_root()
        && !(pin::pins_removable_by_current_user() && pin::pin_dir_removable_by_current_user())
    {
        crate::output::error(
            "this user cannot detach — the pins are not theirs to unlink (root \
             always can: sudo zenictra detach)",
        );
        return 1;
    }

    // 3. The teardown: link first (an interrupted cleanup leaves a
    //    DETACHED tap), maps and program last, the directory last of
    //    all. Every outcome is classified.
    let (removed, dir_outcome) = pin::clear_pins();
    match dir_outcome {
        pin::PinDirRemoval::Removed | pin::PinDirRemoval::AlreadyAbsent => {
            println!(
                "detach: {} pin(s) removed, pin directory gone — the tap is detached",
                removed.len()
            );
            0
        }
        pin::PinDirRemoval::LeftForeignEntries => {
            crate::output::warning(format!(
                "the pin directory {} holds entries zenictra did not create — \
                 the pins are removed, the foreign entries stay; remove them by hand",
                pin::PIN_DIR
            ));
            1
        }
        pin::PinDirRemoval::Unexpected(e) => {
            crate::output::warning(format!(
                "the pin directory {} could not be removed: {e} — the pins are \
                 removed and the tap is detached; an empty directory stub may remain",
                pin::PIN_DIR
            ));
            1
        }
    }
}
