// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The oxyzenQ-77ADC settings store's pins (night-masterzen-2): the
//! house-rolled SHA-512 against coreutils' own answers, the
//! hash-verified round-trip, the tamper refusals (the whole point of
//! the law), the parse vocabulary, the bands, the session layout
//! codec, and the fresh-plant verb's verdicts.

use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use super::{
    AdcEngine, AdcStyle, SaveOutcome, Session, Settings, SettingsError, save_unified_at, sha256,
    sha512, unified_toml,
};
use crate::config::{Bubble, BubbleInject, Config};

/// Plant a fixture the way the store's own writer leaves it: mode
/// 0600, never group- or world-writable. The loader's permission
/// fence refuses a loose file, and a bare `std::fs::write` inherits
/// the process umask — a umask of 002 plants 0664 and the fixture
/// refuses itself before the law under test ever runs.
pub(super) fn write_fixture(path: &Path, bytes: impl AsRef<[u8]>) {
    std::fs::write(path, bytes).expect("the fixture write");
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))
        .expect("the fixture mode");
}

pub(super) fn hex(bytes: &[u8; 64]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub(super) fn hex32(bytes: &[u8; 32]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

use super::tests::*;

#[test]
fn the_seal_covers_the_whole_file_bubbles_and_all() {
    // night-cybergym-3: the seal is WIDER than the old store's — a
    // tampered BUBBLE byte refuses the run too (the old store could
    // not see the bubbles at all).
    let config = Config::default_config();
    let settings = Settings::default();
    let mut text = unified_toml(&config, &settings);
    let idx = text.find("[[bubbles]]").expect("the bubbles half");
    text.replace_range(idx + 2..idx + 3, "X");
    let verdict = Settings::parse(&text, Path::new("/tmp/zenictra.toml"));
    assert!(
        matches!(verdict, Err(SettingsError::Tampered { .. })),
        "a tampered bubble byte must refuse the run: {verdict:?}"
    );
}

#[test]
fn the_one_writer_round_trips_and_the_legacy_trio_mirrors() {
    // The unified writer: both halves round-trip through the seal,
    // and the [global] legacy trio mirrors the LIVE settings (one
    // truth, one mirror — the file never shows two numbers for one
    // knob).
    let mut config = Config::default_config();
    config.console = Some((300, 200));
    let settings = Settings {
        size_px: 60,
        opacity: 0.4,
        color: crate::config::Rgb::parse("#2eff7b").unwrap(),
        ..Settings::default()
    };
    let text = unified_toml(&config, &settings);
    // The mirror: the [global] trio answers the LIVE values.
    assert!(text.contains("opacity = 0.4"), "the mirror: {text}");
    assert!(text.contains("size_px = 60"), "the mirror: {text}");
    assert!(
        text.contains("gradient_start = \"#2eff7b\""),
        "the mirror: {text}"
    );
    // The console park rides along.
    assert!(text.contains("console_x = 300"), "{text}");
    // The round trip: the settings parse back identical.
    let back =
        Settings::parse(&text, Path::new("/tmp/zenictra.toml")).expect("the unified file verifies");
    assert_eq!(back, settings);
    // The config half parses back too (the config parser skips the
    // settings sections and the seal).
    let config_back = Config::parse(&text).expect("the bubbles parse");
    assert_eq!(config_back.bubbles, config.bubbles);
    assert_eq!(config_back.console, config.console);
    // The read-back save lane: write, read, verify — one command.
    let dir = std::env::temp_dir().join(format!("adc-unified-save-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the fixture dir");
    let path = dir.join("zenictra.toml");
    save_unified_at(&path, &config, &settings).expect("the unified save verifies itself");
    let on_disk = std::fs::read_to_string(&path).expect("the written file");
    assert!(on_disk.contains("hash-sha256 = "), "the seal landed");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_diff_law_skips_the_write_when_no_byte_moved() {
    // night-kafein-1, the owner's law: "if there is no change byte to
    // byte, skip — a user can keep clicking save while nothing
    // moved." The second save of the SAME estate answers Unchanged
    // and the file's bytes stand untouched; a real change answers
    // Written and lands.
    let dir = std::env::temp_dir().join(format!("adc-diff-law-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the fixture dir");
    let path = dir.join("zenictra.toml");
    let config = Config::default_config();
    let settings = Settings::default();
    // The first save: nothing stood — the write lands.
    assert_eq!(
        save_unified_at(&path, &config, &settings).expect("the first save"),
        SaveOutcome::Written,
        "a missing file is written"
    );
    let first_bytes = std::fs::read(&path).expect("the written file");
    // The brute-force lane: the SAME save again — no byte moved, no
    // write (the verdict names the skip, the bytes stand identical).
    assert_eq!(
        save_unified_at(&path, &config, &settings).expect("the identical save"),
        SaveOutcome::Unchanged,
        "an identical estate writes nothing"
    );
    assert_eq!(
        std::fs::read(&path).expect("the standing file"),
        first_bytes,
        "the unchanged save never touched the bytes"
    );
    // A real change (the owner's example: a bigger bubble) — the
    // write lands and the seal covers the new bytes.
    let bigger = Settings {
        size_px: 56,
        ..Settings::default()
    };
    assert_eq!(
        save_unified_at(&path, &config, &bigger).expect("the changed save"),
        SaveOutcome::Written,
        "a moved value is written"
    );
    let changed_bytes = std::fs::read(&path).expect("the rewritten file");
    assert_ne!(changed_bytes, first_bytes, "the change landed on disk");
    assert!(
        std::fs::read_to_string(&path)
            .expect("the rewritten file")
            .contains("size_px = 56")
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_config_parser_skips_the_settings_sections_and_vice_versa() {
    // One file, two readers: the config parser accepts [zxq],
    // [[colors]], [[canvases]], [[sessions]], and the hash line; the
    // settings parser accepts [global] and [[bubbles]]. Both halves
    // read the SAME text without refusals.
    let config = Config::default_config();
    let settings = Settings::default();
    let text = unified_toml(&config, &settings);
    let parsed_config = Config::parse(&text).expect("the config reads the unified file");
    assert_eq!(parsed_config.bubbles, config.bubbles);
    assert_eq!(parsed_config.retired_mode_lines, 0);
    let parsed_settings =
        Settings::parse(&text, Path::new("/tmp/zenictra.toml")).expect("the settings read it");
    assert_eq!(parsed_settings, settings);
    // An unknown table still refuses on BOTH readers.
    assert!(Config::parse(&format!("{text}\n[nonsense]\nx = 1\n")).is_err());
    assert!(
        Settings::parse(
            &format!("{text}\n[nonsense]\nx = 1\n"),
            Path::new("/tmp/zenictra.toml")
        )
        .is_err()
    );
}

#[test]
fn the_seal_names_its_algorithm_in_its_own_key() {
    // night-cybergym-4, the owner's law: "in the config it must
    // say hash-sha256 = explicitly, not just a bare hash =" — a
    // digest names its algorithm. Every seal the product writes
    // carries the explicit key, never the bare `hash` spelling, and
    // the digest is exactly 64 hex chars (a sha256, not a sha512).
    let standalone = Settings::default().to_toml();
    assert!(
        standalone.contains("hash-sha256 = \""),
        "the standalone shape names the algorithm: {standalone}"
    );
    assert!(
        !standalone.contains("\nhash = \""),
        "the bare `hash` key never rides a fresh write"
    );
    let seal = standalone
        .lines()
        .rev()
        .find(|l| l.starts_with("hash-sha256"))
        .expect("the seal line");
    let digest = seal.split('"').nth(1).expect("the quoted digest");
    assert_eq!(
        digest.len(),
        64,
        "a sha256 digest is 64 hex chars (a sha512 is 128 — the wrong width names the wrong hash)"
    );
    let unified = unified_toml(&Config::default_config(), &Settings::default());
    assert!(
        unified.contains("hash-sha256 = \""),
        "the unified shape names the algorithm: {unified}"
    );
}

#[test]
fn a_legacy_sha512_seal_loads_then_reseals_as_sha256() {
    // night-cybergym-4: an install from before the sha256 law
    // carries a bare `hash = "<128 hex>"` line (SHA-512). The load
    // VERIFIES the legacy seal (honest bytes under the older law),
    // then re-seals the same values with sha256 on the spot — the
    // owner sees `hash-sha256 =` in the file after the very next
    // run, and a second load is a plain sha256 load.
    let dir = std::env::temp_dir().join(format!("adc-reseal-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the fixture dir");
    let path = dir.join("zenictra.toml");
    // The legacy file: today's body, yesterday's seal.
    let sealed = unified_toml(&Config::default_config(), &Settings::default());
    let (body, _) = sealed
        .rsplit_once("hash-sha256 = ")
        .expect("the fresh seal line");
    let legacy_text = format!("{}hash = \"{}\"\n", body, hex(&sha512(body.as_bytes())));
    write_fixture(&path, &legacy_text);
    let config = Config::default_config();
    let loaded = Settings::load_unified(&path, &config).expect("the legacy seal verifies");
    assert_eq!(loaded, Settings::default(), "the values ride unchanged");
    let on_disk = std::fs::read_to_string(&path).expect("the re-sealed file");
    assert!(
        on_disk.contains("hash-sha256 = \""),
        "the one-time re-seal landed: {on_disk}"
    );
    assert!(
        !on_disk.contains("\nhash = \""),
        "the legacy line left the file"
    );
    // A second load: the plain sha256 lane, the same values.
    let again = Settings::load_unified(&path, &config).expect("the sha256 reload");
    assert_eq!(again, Settings::default());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_opening_parses_both_doors_and_refuses_the_unknown() {
    // night-cybergym-13, the owner's verdict: the four ambient modes
    // are retired and the opening is a closed set of TWO — the oQs
    // flash plus the heritage birth. The file spellings parse back;
    // an unknown word refuses with the fix naming both (never a
    // silent default).
    use crate::settings::AdcOpening;
    for (text, want) in [
        ("oQs", AdcOpening::OQs),
        ("blackhole-birth", AdcOpening::BlackholeBirth),
    ] {
        assert_eq!(AdcOpening::parse(text).expect("the two parse"), want);
        assert_eq!(want.as_str(), text, "the spelling round-trips");
    }
    // night-cybercryo-1, the rebrand's own migration law: the two
    // retired spellings (`o-flash`, the name before the rebrand, and
    // `brand-flash`, its name before night-cybergym-14) must never
    // brick a sealed config — night-cybergym-16 learned that the hard
    // way (the owner's live session refused line 59 and needed
    // `rm ~/.config/zenictra/*` to start again). Both load as the oQs
    // opening; the next save writes the current spelling clean.
    for retired in ["o-flash", "brand-flash"] {
        assert_eq!(
            AdcOpening::parse(retired).expect("the retired spelling tolerates"),
            AdcOpening::OQs,
            "{retired} is the oQs opening's retired spelling"
        );
    }
    let refusal = AdcOpening::parse("big-bang").expect_err("the unknown refuses");
    for word in ["oQs", "blackhole-birth"] {
        assert!(refusal.contains(word), "the fix names {word}: {refusal}");
    }
    assert!(
        !refusal.contains("o-flash"),
        "the fix names the current spellings only: {refusal}"
    );
}

#[test]
fn the_motion_parses_all_six_and_refuses_the_unknown() {
    // night-cybergym-13 / -14 / -16: the bubble animation is a closed
    // set of six — the oQs breath the default (the `halo-shimmer`
    // name until night-cybercryo-1). The file spellings parse back; an
    // unknown word refuses with the fix naming all six. The retired
    // `halo-shimmer` spelling loads as the same motion (the rebrand's
    // migration law: a sealed file never bricks).
    use crate::settings::AdcMotion;
    for (text, want) in [
        ("oQs", AdcMotion::OQs),
        ("aurora-lift", AdcMotion::AuroraLift),
        ("ripple", AdcMotion::Ripple),
        ("pulse", AdcMotion::Pulse),
        ("comet", AdcMotion::Comet),
        ("liquid-sink", AdcMotion::LiquidSink),
    ] {
        assert_eq!(AdcMotion::parse(text).expect("the six parse"), want);
        assert_eq!(want.as_str(), text, "the spelling round-trips");
    }
    assert_eq!(
        AdcMotion::parse("halo-shimmer").expect("the retired spelling tolerates"),
        AdcMotion::OQs,
        "halo-shimmer is the oQs motion's retired spelling"
    );
    let refusal = AdcMotion::parse("bounce").expect_err("the unknown refuses");
    for word in [
        "oQs",
        "aurora-lift",
        "ripple",
        "pulse",
        "comet",
        "liquid-sink",
    ] {
        assert!(refusal.contains(word), "the fix names {word}: {refusal}");
    }
}

#[test]
fn the_default_opening_and_motion_are_the_oqs() {
    // night-cybergym-13, the owner's law: the brand flash is the
    // default opening. night-cybergym-16, the owner's law made
    // explicit ("by default zenictra uses the most luxurious,
    // scarcest animation"): the bubble animation defaults to the
    // MOST LUXURY one — the double-ring halo breath, whose second
    // ring the same night made real. Both wear the estate's own name
    // since night-cybercryo-1 (the owner's rebrand). A legacy body
    // without the keys loads the defaults, and the writer carries
    // them into the file.
    use crate::settings::{AdcMotion, AdcOpening};
    let defaults = Settings::default();
    assert_eq!(defaults.opening, AdcOpening::OQs);
    assert_eq!(defaults.motion, AdcMotion::OQs);
    // A sealed body (no opening/motion keys) loads at the defaults.
    let sealed = unified_toml(&Config::default_config(), &Settings::default());
    let (body, _) = sealed.rsplit_once("hash-sha256 = ").expect("the seal line");
    let legacy_body = body
        .replace("opening = \"oQs\"\n", "")
        .replace("motion = \"oQs\"\n", "");
    assert!(
        !legacy_body.contains("opening"),
        "the fixture carries no opening key"
    );
    let text = format!(
        "{}hash-sha256 = \"{}\"\n",
        legacy_body,
        hex32(&sha256(legacy_body.as_bytes()))
    );
    let parsed = Settings::parse(&text, Path::new("/tmp/zen.toml")).expect("the legacy body loads");
    assert_eq!(parsed.opening, AdcOpening::OQs);
    assert_eq!(parsed.motion, AdcMotion::OQs);
    // The writer names both lanes in the sealed body, in the current
    // spellings.
    assert!(
        sealed.contains("opening = \"oQs\"\n"),
        "the writer carries the opening"
    );
    assert!(
        sealed.contains("motion = \"oQs\"\n"),
        "the writer carries the motion"
    );
}

#[test]
fn every_landing_line_ends_in_the_world_stands() {
    // The batteries' stable marker (night-cybergym-11): whatever the
    // sheet names, the landing banner the player prints ends in
    // "the world stands" — pr_window, sm_latency, and the
    // supermassive idle witness all wait on it.
    use crate::settings::AdcOpening;
    for opening in AdcOpening::ALL {
        let line = opening.landing_line();
        assert!(
            line.ends_with("the world stands"),
            "{line} does not end in the marker"
        );
    }
    assert_eq!(
        AdcOpening::BlackholeBirth.landing_line(),
        "the birth landed — the world stands",
        "the birth keeps its historical line byte-identical"
    );
}

#[test]
fn a_legacy_session_loads_with_its_look_lanes_as_none() {
    // night-cybergym-11, the honest migration: a session saved
    // before the advanced lanes carries no theme, no style, no
    // engine, no opening — the file keeps loading (the owner's old
    // files keep running), and the Nones name the lanes a load
    // keeps as the live values. The next save writes the lanes.
    let sealed = unified_toml(&Config::default_config(), &Settings::default());
    let (body, _) = sealed.rsplit_once("hash-sha256 = ").expect("the seal line");
    let legacy = format!(
        "{}\n[[sessions]]\nname = \"chess\"\nlayout = \"a 518 1006 pointer\"\n",
        body
    );
    let text = format!(
        "{}hash-sha256 = \"{}\"\n",
        legacy,
        hex32(&sha256(legacy.as_bytes()))
    );
    let parsed =
        Settings::parse(&text, Path::new("/tmp/zen.toml")).expect("the legacy session loads");
    let session = &parsed.sessions[0];
    assert_eq!(session.name, "chess");
    assert_eq!(session.layout.len(), 1);
    assert_eq!(
        session.theme, None,
        "no theme lane: keep the live value on load"
    );
    assert_eq!(
        session.style, None,
        "no style lane: keep the live value on load"
    );
    assert_eq!(
        session.engine, None,
        "no engine lane: keep the live value on load"
    );
    assert_eq!(
        session.opening, None,
        "no opening lane: keep the live value on load"
    );
    // The next save writes the lanes the estate wears.
    let mut grown = parsed.clone();
    grown.sessions[0].theme = Some(crate::settings::AdcTheme::Mariana);
    grown.sessions[0].style = Some(crate::settings::AdcStyle::Orion);
    grown.sessions[0].engine = Some(AdcEngine::Balance);
    grown.sessions[0].opening = Some(crate::settings::AdcOpening::OQs);
    grown.sessions[0].motion = Some(crate::settings::AdcMotion::Ripple);
    let text = grown.to_toml();
    // The lanes ride the file in the session's own block (the
    // [zxq] body carries its own theme/style/engine/opening lines —
    // these are the SESSION's, beside its layout).
    assert!(
        text.contains("layout = \"a 518 1006 pointer\"\ntheme = \"mariana\"\n"),
        "the session's own lanes ride its block: {text}"
    );
    let back =
        Settings::parse(&text, Path::new("/tmp/zen.toml")).expect("the grown session round trips");
    assert_eq!(back.sessions[0], grown.sessions[0]);
}

#[test]
fn the_rebrand_unifies_the_four_names_under_oqs() {
    // night-cybercryo-1, the owner's rebrand: the style button
    // (cut-corner-square, cyber-45-degre), the opening (o-flash),
    // the motion (halo-shimmer) and the theme (neon-purple) all
    // answer to one word — the estate's own name. Every retired
    // spelling still loads as the same value (the migration law: a
    // sealed file never bricks), the writer spells the current word,
    // and the refusal lines name it first.
    use crate::settings::{AdcMotion, AdcOpening, AdcStyle, AdcTheme};
    for retired in ["cut", "cut-corner-square", "cyber-45-degre"] {
        assert_eq!(
            AdcStyle::parse(retired).expect("the retired style spelling tolerates"),
            AdcStyle::OQs,
            "{retired} is the oQs style's retired spelling"
        );
    }
    assert_eq!(AdcStyle::parse("oQs"), Ok(AdcStyle::OQs));
    assert_eq!(AdcTheme::parse("neon-purple"), Ok(AdcTheme::OQs));
    assert_eq!(AdcTheme::parse("oQs"), Ok(AdcTheme::OQs));
    for (text, want) in [
        (AdcStyle::OQs.as_str(), "oQs"),
        (AdcTheme::OQs.as_str(), "oQs"),
        (AdcOpening::OQs.as_str(), "oQs"),
        (AdcMotion::OQs.as_str(), "oQs"),
    ] {
        assert_eq!(text, want, "the writer spells the estate's name");
    }
    // The default is the oQs on all four lanes, and the file a fresh
    // install writes spells each of them.
    let defaults = Settings::default();
    assert_eq!(
        defaults.style,
        AdcStyle::OQs,
        "the oQs is the default shape"
    );
    assert_eq!(defaults.theme, AdcTheme::OQs);
    assert_eq!(defaults.opening, AdcOpening::OQs);
    assert_eq!(defaults.motion, AdcMotion::OQs);
    assert_eq!(AdcStyle::default(), AdcStyle::OQs);
    let toml = defaults.to_toml();
    for lane in ["style", "theme", "opening", "motion"] {
        assert!(
            toml.contains(&format!("{lane} = \"oQs\"\n")),
            "the file spells the {lane} in the estate's name: {toml}"
        );
    }
    // The refusal lines name the default first, and never a retired
    // spelling.
    let style_fix = AdcStyle::parse("triangle").expect_err("the unknown refuses");
    assert!(
        style_fix.starts_with("`triangle` — a style is oQs | hexagon"),
        "{style_fix}"
    );
    let theme_fix = AdcTheme::parse("magenta").expect_err("the unknown refuses");
    assert!(theme_fix.contains("a theme is oQs |"), "{theme_fix}");
    assert!(
        !theme_fix.contains("neon-purple"),
        "the fix never names a retired spelling: {theme_fix}"
    );
}

#[test]
fn the_full_50x50_estate_round_trips_under_the_read_cap() {
    // night-cybercryo-3, the 50-slot law's honest half: a FULL
    // estate — fifty sessions, every one carrying fifty bubbles and
    // every look lane ridden along — must serialize, seal, parse
    // and validate clean. This is the pin the 64 KiB read cap
    // broke: a legal 50x50 file serializes to ~68 KiB, so the cap
    // walked to 128 KiB with the ceiling; this test fails the day
    // anyone walks either number alone again (the ceiling and the
    // cap are one law, tested as one).
    let s = Settings {
        sessions: (0..crate::settings::SESSION_SLOTS_MAX)
            .map(|i| {
                let name = format!("setup {i}");
                let layout = (0..50)
                    .map(|j| {
                        // The longest key spelling (the five-char
                        // arrow word 'right') on EVERY bubble and
                        // 4-digit coordinates: the honest worst case
                        // per bubble, so the size assertion below
                        // measures the ceiling, not a lucky draw.
                        let key = crate::keys::Key::parse("right").expect("the arrow parses");
                        Bubble {
                            key,
                            x: 1000 + (j % 10) * 111,
                            y: 1000 + (j / 10) * 111,
                            inject: BubbleInject::Pointer,
                        }
                    })
                    .collect();
                Session {
                    name,
                    layout,
                    theme: Some(crate::settings::AdcTheme::Mariana),
                    style: Some(crate::settings::AdcStyle::Hexagon),
                    engine: Some(crate::settings::AdcEngine::LowLatency),
                    opening: Some(crate::settings::AdcOpening::BlackholeBirth),
                    motion: Some(crate::settings::AdcMotion::Comet),
                }
            })
            .collect(),
        ..Settings::default()
    };
    assert!(
        s.validate().is_ok(),
        "the full 50x50 estate is legal — the 50-slot law"
    );
    let toml = s.to_toml();
    let size = toml.len() as u64;
    assert!(
        size > 64 << 10,
        "the fixture must honestly exceed the retired 64 KiB cap (is {size})"
    );
    assert!(
        size <= 128 << 10,
        "the full estate must sit under the 128 KiB read cap (is {size})"
    );
    // The sealed round-trip: the writer's own grammar, re-read and
    // re-validated whole (the seal line included).
    let dir = std::env::temp_dir().join("zenictra-50x50-roundtrip");
    std::fs::create_dir_all(&dir).expect("the fixture dir");
    let path = dir.join("zen.toml");
    save_unified_at(&path, &Config::default_config(), &s).expect("the full save");
    let reloaded =
        Settings::load_unified(&path, &Config::default_config()).expect("the full estate reloads");
    assert_eq!(
        reloaded.sessions.len(),
        crate::settings::SESSION_SLOTS_MAX,
        "all fifty sessions survive the round-trip"
    );
    assert_eq!(reloaded.sessions[0].layout.len(), 50);
    assert!(
        reloaded.validate().is_ok(),
        "the reloaded full estate validates clean"
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn the_migration_lands_the_old_values_and_retires_the_old_file() {
    // The owner's ask, one file: the old zen.toml's LIVE values (its
    // own seal verified) land in the unified file, and the old file
    // renames itself out of the .toml lane — the collision warning
    // never fires on zenictra's own retired store.
    let dir = std::env::temp_dir().join(format!("adc-migrate-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let legacy_settings = Settings {
        style: AdcStyle::OQs,
        size_px: 32,
        opacity: 0.5,
        engine: AdcEngine::Balance,
        color: crate::config::Rgb::parse("#00ff88").unwrap(),
        ..Settings::default()
    };
    let unified = legacy_fixture(&dir, &legacy_settings);
    let config = Config::default_config();
    let migrated = Settings::load_unified(&unified, &config).expect("the migration runs");
    assert_eq!(migrated, legacy_settings, "the old store's values win");
    // The unified file now carries the whole estate, sealed.
    let text = std::fs::read_to_string(&unified).expect("the unified file");
    assert!(text.contains("[zxq]"), "the settings landed: {text}");
    assert!(
        text.contains("[[bubbles]]"),
        "the bubbles kept their place: {text}"
    );
    assert!(
        text.contains("hash-sha256 = \""),
        "the whole-file seal: {text}"
    );
    assert!(text.contains("size_px = 32"), "the live value: {text}");
    // The old file retired — renamed out of the .toml lane.
    assert!(
        !dir.join("zen.toml").exists(),
        "the old store left the .toml lane"
    );
    assert!(
        dir.join("zen.toml.migrated").exists(),
        "the old store renamed itself away"
    );
    // A second load is a plain sealed load — the same settings, the
    // old file still gone.
    let again = Settings::load_unified(&unified, &config).expect("the sealed reload");
    assert_eq!(again, migrated);
    assert!(!dir.join("zen.toml").exists());
    let _ = std::fs::remove_dir_all(&dir);
}
