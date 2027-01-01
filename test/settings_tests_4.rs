// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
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

/// night-cybermaster-6, the third read: three shapes the writer never
/// spells, refused where they stand — a negative-infinite opacity
/// (the floor's clamp is the finite value's alone), an empty
/// `[[colors]]` slot, and an empty `[[sessions]]` block.
#[test]
fn the_shapes_the_writer_never_spells_refuse() {
    let parse = |text: String| Settings::parse(&text, Path::new("/tmp/zen.toml"));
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
    // The clamp is the finite sub-floor value's alone: -inf rides on
    // to the band and is refused by name, while a finite 0.2 still
    // loads at the floor (the owner's standing law).
    // The band is validate's verdict (the production order: parse,
    // then validate).
    let refusal = parse(seal(body().replacen("opacity = 1.0", "opacity = -inf", 1)))
        .and_then(|s| s.validate())
        .expect_err("-inf refuses");
    assert_eq!(
        refusal.to_string(),
        "opacity -inf is outside 0.3..=1.0 — the 30% floor is the owner's law (night-cybergym-4: below it the scene is hard to see), past 1 is not a thing"
    );
    let floored = parse(seal(body().replacen("opacity = 1.0", "opacity = 0.2", 1)))
        .expect("a finite sub-floor value parses");
    floored
        .validate()
        .expect("the floor's value is inside the band");
    assert_eq!(floored.opacity, 0.3);

    // The line the verdict names is derived from the body's own
    // height: the header that closes the block, or the file's last
    // line when the end of the file closes it.
    let n = body().lines().count();
    for (text, line) in [
        (
            seal(format!("{}[[colors]]\n\n[zxq]\nsize_px = 40\n", body())),
            n + 3,
        ),
        (seal(format!("{}[[colors]]\n", body())), n + 2),
    ] {
        let refusal = parse(text).expect_err("an empty color slot refuses");
        assert_eq!(
            refusal.to_string(),
            format!(
                "line {line}: a `[[colors]]` slot carries no `hex` line — a slot names its color once; delete the empty table"
            )
        );
    }
    // An empty session block, one that names a layout but no name,
    // and one the next array header closes.
    for (text, line) in [
        (seal(format!("{}[[sessions]]\n", body())), n + 2),
        (
            seal(format!("{}[[sessions]]\nlayout = \"a 1 1\"\n", body())),
            n + 3,
        ),
        (
            seal(format!(
                "{}[[sessions]]\n\n[[colors]]\nhex = \"#000000\"\n",
                body()
            )),
            n + 3,
        ),
    ] {
        let refusal = parse(text).expect_err("an empty session block refuses");
        assert_eq!(
            refusal.to_string(),
            format!(
                "line {line}: a `[[sessions]]` block carries no `name` — a block names its session; delete the empty table"
            )
        );
    }
    // The legal shapes still load beside the refusals.
    let legal = seal(format!(
        "{}[[colors]]\nhex = \"#000000\"\n\n[[sessions]]\nname = \"s\"\nlayout = \"a 1 1\"\n",
        body()
    ));
    let parsed = parse(legal).expect("a slot and a named session load");
    assert_eq!(parsed.colors.len(), Settings::default().colors.len() + 1);
    assert_eq!(parsed.sessions.len(), 1);
}
