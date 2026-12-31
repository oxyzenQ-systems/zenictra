// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The oQs-ZADC settings store's pins, part four (night-cybermaster-6,
//! the LTS close's second read): the one-spelling law in the settings
//! half.

use std::path::Path;

use super::hash::{sha256, to_hex64};
use super::{Settings, SettingsError};

/// night-cybermaster-6, the LTS close's second read: the one-spelling
/// law in the settings half — [zxq] opens once, a slot names its hex
/// once, a session block names each of its keys once. Sealed over every
/// byte above the exact seal key, so the VALUE fences are under test.
#[test]
fn a_repeated_key_refuses_in_zxq_colors_and_sessions() {
    let base = Settings::default().to_toml();
    let body = || -> String {
        base.lines()
            .filter(|l| !l.starts_with("hash"))
            .map(|l| format!("{l}\n"))
            .collect()
    };
    let seal = |whole: String| {
        let digest = to_hex64(&sha256(whole.as_bytes()));
        format!("{whole}hash-sha256 = \"{digest}\"\n")
    };
    let refuse =
        |text: String, detail: &str| match Settings::parse(&text, Path::new("/tmp/zen.toml")) {
            Err(SettingsError::Parse {
                line,
                detail: found,
            }) => {
                assert_eq!(found, detail);
                assert!(line > 0, "the refusal names its line");
            }
            other => panic!("{detail}: expected a parse refusal, got {other:?}"),
        };
    refuse(
        seal(body().replacen("opacity = 1.0", "opacity = 1.0\nopacity = 0.9", 1)),
        "duplicate `opacity` — [zxq] names it once; delete the extra line",
    );
    refuse(
        seal(format!("{}[zxq]\nsize_px = 40\n", body())),
        "a second [zxq] table — the file names it once; delete the repeated header",
    );
    refuse(
        seal(format!("{}hex = \"#000000\"\n", body())),
        "duplicate `hex` — a [[colors]] slot names it once; delete the extra line",
    );
    refuse(
        seal(format!(
            "{}[[sessions]]\nname = \"s\"\nlayout = \"a 1 1\"\nname = \"t\"\n",
            body()
        )),
        "duplicate `name` — a [[sessions]] block names it once; delete the extra line",
    );
    refuse(
        seal(format!(
            "{}[[sessions]]\nname = \"s\"\nlayout = \"a 1 1\"\nlayout = \"b 2 2\"\n",
            body()
        )),
        "duplicate `layout` — a [[sessions]] block names it once; delete the extra line",
    );
    // The legal shape still loads: a second slot is a second block.
    let two = seal(format!("{}[[colors]]\nhex = \"#000000\"\n", body()));
    assert_eq!(
        Settings::parse(&two, Path::new("/tmp/zen.toml"))
            .expect("two slots load")
            .colors
            .len(),
        2
    );
}
