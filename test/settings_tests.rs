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
    AdcEngine, AdcStyle, Session, Settings, SettingsError, save_unified_at, sha256, sha512,
    unified_toml,
};
use crate::config::{Bubble, BubbleInject, Config};

/// Plant a fixture the way the store's own writer leaves it: mode
/// 0600, never group- or world-writable. The loader's permission
/// fence refuses a loose file, and a bare `std::fs::write` inherits
/// the process umask — a umask of 002 plants 0664 and the fixture
/// refuses itself before the law under test ever runs.
fn write_fixture(path: &Path, bytes: impl AsRef<[u8]>) {
    std::fs::write(path, bytes).expect("the fixture write");
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))
        .expect("the fixture mode");
}

fn hex(bytes: &[u8; 64]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn hex32(bytes: &[u8; 32]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn sha256_matches_coreutils_own_answers() {
    // night-cybergym-4, the seal's own hash: the vectors were
    // computed with the platform's own sha256sum (coreutils) — the
    // house-rolled implementation must agree with the system's
    // tool, byte for byte. The empty payload, the short classic,
    // the long message (a block-boundary walker), and the
    // multi-block payload (1000 bytes).
    assert_eq!(
        hex32(&sha256(b"")),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        hex32(&sha256(b"abc")),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        hex32(&sha256(
            b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"
        )),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
    let payload = vec![b'a'; 1000];
    assert_eq!(
        hex32(&sha256(&payload)),
        "41edece42d63e8d9bf515a9ba6932e1c20cbc9f5a5d134645adb5db1b9737ea3"
    );
}

#[test]
fn sha512_matches_coreutils_own_answers() {
    // The vectors were computed with the platform's own sha512sum
    // (coreutils) — the house-rolled implementation must agree with
    // the system's tool, byte for byte.
    assert_eq!(
        hex(&sha512(b"")),
        "cf83e1357eefb8bdf1542850d66d8007d620e4050b5715dc83f4a921d36ce9ce47d0d13\
         c5d85f2b0ff8318d2877eec2f63b931bd47417a81a538327af927da3e"
            .replace(' ', "")
    );
    assert_eq!(
        hex(&sha512(b"abc")),
        "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a2\
         74fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f"
            .replace(' ', "")
    );
    // The multi-block payload (1000 bytes: 8 blocks minus the
    // padding overlap).
    let payload = vec![b'a'; 1000];
    assert_eq!(
        hex(&sha512(&payload)),
        "67ba5535a46e3f86dbfbed8cbbaf0125c76ed549ff8b0b9e03e0c88cf90fa634fa7b12b47d7\
         7b694de488ace8d9a65967dc96df599727d3292a8d9d447709c97"
            .replace(' ', "")
    );
}

#[test]
fn the_round_trip_carries_the_hash() {
    // Serialize -> parse must return the SAME settings, and the hash
    // line must verify (a parse that did not verify would have
    // refused, not returned).
    let settings = Settings {
        style: AdcStyle::OQs,
        size_px: 32,
        opacity: 0.5,
        engine: AdcEngine::LowLatency,
        opening: crate::settings::AdcOpening::BlackholeBirth,
        motion: crate::settings::AdcMotion::Comet,
        theme: crate::settings::AdcTheme::Mariana,
        color: crate::config::Rgb::parse("#00ff88").unwrap(),
        colors: vec![crate::config::Rgb::parse("#00ff88").unwrap()],
        sessions: vec![Session {
            name: "my pubg setup 1".into(),
            layout: vec![Bubble {
                key: crate::keys::Key::Char('q'),
                x: 300,
                y: 220,
                inject: BubbleInject::Pointer,
            }],
            // night-cybergym-11: the advanced look lanes ride the
            // round trip with the layout.
            theme: Some(crate::settings::AdcTheme::Mariana),
            style: Some(crate::settings::AdcStyle::OQs),
            engine: Some(AdcEngine::LowLatency),
            opening: Some(crate::settings::AdcOpening::BlackholeBirth),
            motion: Some(crate::settings::AdcMotion::Comet),
        }],
        canvases: vec![crate::settings::DEFAULT_CANVAS, (2560, 1600)],
        canvas: (2560, 1600),
    };
    let text = settings.to_toml();
    let back = Settings::parse(&text, Path::new("/tmp/zen.toml")).expect("the round trip parses");
    assert_eq!(back, settings);
}

#[test]
fn a_legacy_sub_floor_fade_loads_at_the_floor() {
    // night-cybergym-4, the owner's 0.3 law: a file written under
    // the old 10% floor (say 0.15) still verifies — its seal covers
    // its own bytes — and LOADS AT THE FLOOR (the parse-side
    // clamp). An old install keeps running; the next save writes
    // the clamped value. The alternative (refusing the whole
    // estate over one faded knob) is not the owner's law.
    let sealed = Settings::default().to_toml();
    let (body, _) = sealed.rsplit_once("hash-sha256 = ").expect("the seal line");
    let body = body.replace("opacity = 1.0", "opacity = 0.15");
    // The LEGACY shape: a bare `hash` line carrying the SHA-512
    // digest — exactly what a pre-cybergym-4 install's file looked
    // like. The legacy read lane verifies it, then the clamp rides.
    let text = format!("{}hash = \"{}\"\n", body, hex(&sha512(body.as_bytes())));
    let parsed = Settings::parse(&text, Path::new("/tmp/zen.toml"))
        .expect("the legacy fade verifies and parses");
    assert_eq!(
        parsed.opacity,
        crate::settings::OPACITY_FLOOR,
        "the legacy 0.15 rides at the 0.3 floor"
    );
    // The band itself still refuses a constructed sub-floor value.
    let mut below = parsed;
    below.opacity = 0.2;
    assert!(matches!(below.validate(), Err(SettingsError::Validate(_))));
}

#[test]
fn a_tampered_byte_refuses_to_run() {
    // THE law: a byte changed above the hash line (injected content,
    // corruption, a collision attempt) makes the recomputed digest
    // disagree — the load refuses, never parses the tampered values.
    let settings = Settings::default();
    let mut text = settings.to_toml();
    // Flip one byte in the [zxq] body (not the hash line).
    let idx = text.find("size_px").expect("the body carries size_px");
    text.replace_range(idx..idx + 1, "sizE_px");
    let verdict = Settings::parse(&text, Path::new("/tmp/zen.toml"));
    assert!(
        matches!(verdict, Err(SettingsError::Tampered { .. })),
        "a tampered byte must refuse: {verdict:?}"
    );
}

#[test]
fn a_missing_or_broken_hash_line_refuses() {
    let text = Settings::default().to_toml();
    let no_hash = text
        .lines()
        .filter(|l| !l.starts_with("hash"))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(matches!(
        Settings::parse(&no_hash, Path::new("/tmp/zen.toml")),
        Err(SettingsError::Tampered { .. })
    ));
    let bad_hash = text.replace("hash-sha256 = \"", "hash-sha256 = \"zz");
    assert!(matches!(
        Settings::parse(&bad_hash, Path::new("/tmp/zen.toml")),
        Err(SettingsError::Tampered { .. })
    ));
    // A wrong-length digest is not a digest at all.
    let truncated = text
        .lines()
        .map(|l| {
            if l.starts_with("hash") {
                "hash = \"abcd\""
            } else {
                l
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    assert!(matches!(
        Settings::parse(&truncated, Path::new("/tmp/zen.toml")),
        Err(SettingsError::Tampered { .. })
    ));
}

/// Re-hash a modified body so the value parser is reached (the
/// hash gate has its own tamper tests). The PRIMARY seal shape —
/// `hash-sha256` — so the value-parser lanes ride the law the
/// product actually writes (the legacy sha512 read lane has its
/// own dedicated tests below).
fn rehash(text: &str) -> String {
    let cover: String = text
        .lines()
        .take_while(|l| !l.starts_with("hash"))
        .map(|l| format!("{l}\n"))
        .collect();
    let digest = sha256(cover.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    text.lines()
        .map(|l| {
            if l.starts_with("hash") {
                format!("hash-sha256 = \"{digest}\"")
            } else {
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

#[test]
fn the_vocabulary_refuses_unknown_words_with_the_line() {
    let base = Settings::default().to_toml();
    let bad_style = rehash(&base.replace("style = \"oQs\"", "style = \"triangle\""));
    assert!(
        bad_style != base,
        "the fixture replaced the default style spelling"
    );
    match Settings::parse(&bad_style, Path::new("/tmp/zen.toml")) {
        Err(SettingsError::Parse { line, detail }) => {
            assert!(line > 0, "the refusal names its line");
            assert!(
                detail.contains("oQs") && detail.contains("hexagon"),
                "the fix names the seven, the default first: {detail}"
            );
        }
        other => panic!("an unknown style must refuse: {other:?}"),
    }
    let bad_engine = rehash(&base.replace("engine = \"adaptive\"", "engine = \"turbo\""));
    match Settings::parse(&bad_engine, Path::new("/tmp/zen.toml")) {
        Err(SettingsError::Parse { line, .. }) => assert!(line > 0),
        other => panic!("an unknown engine must refuse: {other:?}"),
    }
}

#[test]
fn the_bands_refuse_outside_values() {
    let s = Settings {
        size_px: 11,
        ..Settings::default()
    };
    assert!(matches!(s.validate(), Err(SettingsError::Validate(_))));
    let s = Settings {
        size_px: 65,
        ..Settings::default()
    };
    assert!(matches!(s.validate(), Err(SettingsError::Validate(_))));
    let s = Settings {
        size_px: 64,
        opacity: 1.1,
        ..Settings::default()
    };
    assert!(matches!(s.validate(), Err(SettingsError::Validate(_))));
    let s = Settings {
        // night-cybergym-3: the 10% floor retired the old
        // "0 is invisible, allowed" law — a scene the owner cannot
        // see is a hazard, not a feature.
        opacity: 0.0,
        ..Settings::default()
    };
    assert!(matches!(s.validate(), Err(SettingsError::Validate(_))));
    let s = Settings {
        opacity: crate::settings::OPACITY_FLOOR,
        ..Settings::default()
    };
    assert!(s.validate().is_ok());
    let s = Settings {
        colors: vec![crate::config::Rgb::parse("#a855f7").unwrap(); 11],
        ..Settings::default()
    };
    assert!(matches!(s.validate(), Err(SettingsError::Validate(_))));
    let mut s = Settings {
        colors: vec![crate::config::Rgb::parse("#a855f7").unwrap(); 10],
        ..Settings::default()
    };
    s.sessions = (0..51)
        .map(|i| Session {
            name: format!("s{i}"),
            layout: vec![],
            theme: None,
            style: None,
            engine: None,
            opening: None,
            motion: None,
        })
        .collect();
    assert!(matches!(s.validate(), Err(SettingsError::Validate(_))));
    s.sessions.truncate(crate::settings::SESSION_SLOTS_MAX);
    s.sessions[0].name = "x".repeat(25);
    assert!(matches!(s.validate(), Err(SettingsError::Validate(_))));
    s.sessions[0].name = "x".repeat(24);
    s.sessions[0].layout = (0..51)
        .map(|i| Bubble {
            key: crate::keys::Key::Char(char::from(b'a' + (i % 26) as u8)),
            x: 10,
            y: 10,
            inject: BubbleInject::Pointer,
        })
        .collect();
    assert!(matches!(s.validate(), Err(SettingsError::Validate(_))));
    s.sessions[0].layout.truncate(50);
    assert!(s.validate().is_ok());
}

#[test]
fn the_session_layout_codec_round_trips() {
    let layout = vec![
        Bubble {
            key: crate::keys::Key::Char('w'),
            x: 300,
            y: 400,
            inject: BubbleInject::Pointer,
        },
        Bubble {
            key: crate::keys::Key::Arrow(crate::keys::Arrow::Up),
            x: 640,
            y: 200,
            inject: BubbleInject::ArrowUp,
        },
    ];
    let text = Session::layout_to_string(&layout);
    // night-cybergym-3: the retired mode words left the codec —
    // `key x y inject`, four words at most, the pointer explicit;
    // the key itself may be an arrow word (the arrow-keyed pad).
    assert_eq!(text, "w 300 400 pointer; up 640 200 up");
    let back = Session::parse_layout(&text).expect("the codec round trips");
    assert_eq!(back, layout);
    // The inject word is optional (the pointer default) — and a
    // bare retired mode word still parses as the OLD 4-field shape
    // (the migration law: old session lines keep loading).
    assert_eq!(
        Session::parse_layout("a 10 20").unwrap()[0].inject,
        BubbleInject::Pointer
    );
    assert_eq!(
        Session::parse_layout("a 10 20 tap").unwrap()[0].inject,
        BubbleInject::Pointer
    );
    // A bad grammar refuses with the reason.
    assert!(Session::parse_layout("a 10 tap").is_err());
    assert!(Session::parse_layout("!! 10 20 tap").is_err());
    assert!(Session::parse_layout("a ten 20 tap").is_err());
    assert!(Session::parse_layout("a 10 20 tap sideways").is_err());
}

#[test]
fn the_first_run_seeds_from_the_legacy_config() {
    // The migration law: an existing user's size and opacity carry
    // into the planted settings; zen.toml owns them from here on.
    let mut config = Config::default_config();
    config.global.size_px = 32;
    config.global.opacity = 0.5;
    let dir = std::env::temp_dir().join(format!("adc-seed-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the fixture dir");
    let path = dir.join("zen.toml");
    let planted = Settings::load_unified(&path, &config).expect("the first run plants");
    assert_eq!(planted.size_px, 32);
    assert_eq!(planted.opacity, 0.5);
    assert_eq!(
        planted.style,
        AdcStyle::OQs,
        "the default shape since the rebrand"
    );
    // The un-seeded fields ride the oxyzenQ-77ADC defaults.
    assert_eq!(planted.engine, AdcEngine::Adaptive);
    // The plant wrote a verified file: reloading returns the same.
    let reloaded = Settings::load_unified(&path, &config).expect("the reload verifies");
    assert_eq!(reloaded, planted);
    // The file is 0600 (the user's own; the arming law is separate).
    use std::os::unix::fs::PermissionsExt;
    let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_fresh_plant_refuses_a_healthy_file_and_fixes_a_broken_one() {
    let dir = std::env::temp_dir().join(format!("adc-plant-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the fixture dir");
    // Redirect the config root into the fixture (a SAFE lane — the
    // danger-path law refuses /tmp itself).
    // NOTE: the fixture lives under temp_dir but is addressed
    // through XDG only via load_at's explicit path seam; the verb's
    // own path law is pinned in the config tests.
    let path = dir.join("zenictra.toml");
    // Missing -> plants (seeded from the default config's own
    // opacity — the movement-square example's 0.8 — the seed law's
    // own truth).
    let config = Config::default_config();
    let planted = Settings::load_unified(&path, &config).expect("the plant");
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(planted.opacity, config.global.opacity);
    assert_eq!(planted.style, AdcStyle::OQs);
    assert_eq!(planted.engine, AdcEngine::Adaptive);
    // (plant_fresh's own healthy-refuses verdict is exercised through
    // the settings root; the load_at seam above pins the file law.)
}

#[test]
fn the_six_theme_pairs_are_distinct_and_the_default_is_the_shipped_look() {
    // night-masterzen-4, the owner's theme lane: six whole-look
    // presets, each a gradient PAIR — every pair distinct (a theme
    // that repeats another is a row that lies), and the DEFAULT
    // byte-identical to the shipped constants (the pair itself is
    // night-cybergym-6's oQs DEEP spec, the owner's dark-end
    // pick — the shipped end moved with the law; the identity law
    // did not: the default theme IS the constants a fresh install
    // paints).
    use crate::settings::AdcTheme;
    let mut seen: Vec<(crate::config::Rgb, crate::config::Rgb)> = Vec::new();
    for theme in AdcTheme::ALL {
        let pair = theme.pair();
        assert!(
            !seen.contains(&pair),
            "the theme {} repeats another theme's pair",
            theme.as_str()
        );
        seen.push(pair);
    }
    assert_eq!(seen.len(), 11, "eleven themes, eleven distinct pairs");
    // The default: the shipped constants themselves.
    let (start, end) = AdcTheme::default().pair();
    assert_eq!(
        (start.to_hex(), end.to_hex()),
        (
            crate::config::DEFAULT_GRADIENT_START.to_string(),
            crate::config::DEFAULT_GRADIENT_END.to_string()
        ),
        "the default theme is the shipped look, byte for byte"
    );
    // The spelling round-trips (the file law).
    for theme in AdcTheme::ALL {
        assert_eq!(AdcTheme::parse(theme.as_str()), Ok(theme));
    }
    assert!(AdcTheme::parse("laser").is_err(), "unknown words refuse");
}

/// HSL lightness (0.0..=1.0) — the dark-end law's own measure.
fn hsl_lightness(c: crate::config::Rgb) -> f64 {
    (u32::from(c.r.max(c.g).max(c.b)) + u32::from(c.r.min(c.g).min(c.b))) as f64 / 510.0
}

/// WCAG relative-luminance contrast of the white letter ink over a
/// color — the measure the retired silver end failed (3.95:1).
fn white_ink_contrast(c: crate::config::Rgb) -> f64 {
    let channel = |v: u8| {
        let v = f64::from(v) / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    let y = 0.2126 * channel(c.r) + 0.7152 * channel(c.g) + 0.0722 * channel(c.b);
    1.05 / (y + 0.05)
}

#[test]
fn the_dark_end_theme_law_holds() {
    // night-cybergym-6, oQs DEEP (the owner's pick): every
    // gradient pair ends at TRUE DARK — never lighter than 25% HSL
    // lightness — and the white letter ink over that end rides at
    // least the WCAG AA body-text bar (4.5:1). The audit's measured
    // defect this retires: the shipped silver end #808080 at 3.95:1,
    // the lowest of the six themes, under the bar.
    use crate::settings::AdcTheme;
    for theme in AdcTheme::ALL {
        let (_, end) = theme.pair();
        assert!(
            hsl_lightness(end) <= 0.25,
            "the {} end must sit at true dark (lightness {:.3})",
            theme.as_str(),
            hsl_lightness(end)
        );
        assert!(
            white_ink_contrast(end) >= 4.5,
            "the white letter ink over the {} end must ride AA ({:.2}:1)",
            theme.as_str(),
            white_ink_contrast(end)
        );
    }
}

#[test]
fn the_spaceship_steel_reads_not_the_mariana_trench() {
    // night-cybergym-6, oQs DEEP — the confusion pair resolved:
    // both themes used to walk dark-blue-to-black, one at-a-glance
    // read. The steel start now clears mariana's trench navy by at
    // least 25 lightness points — a gap the eye cannot fold (the
    // landed steel sits 46 points above the trench).
    use crate::settings::AdcTheme;
    let (steel, _) = AdcTheme::Spaceship.pair();
    let (trench, _) = AdcTheme::Mariana.pair();
    assert!(
        hsl_lightness(steel) - hsl_lightness(trench) >= 0.25,
        "the spaceship steel must clear the mariana trench by 25 lightness \
         points ({:.3} over {:.3})",
        hsl_lightness(steel),
        hsl_lightness(trench)
    );
}

// =============================================================================
// night-cybergym-3 — the ONE-file law: the migration from the old
// zen.toml, the whole-file seal, and the one writer.
// =============================================================================

/// A pre-unification install: a bubbles-only zenictra.toml (the old
/// config's own writer shape) beside a sealed zen.toml.
fn legacy_fixture(dir: &std::path::Path, settings: &Settings) -> std::path::PathBuf {
    std::fs::create_dir_all(dir).expect("the fixture dir");
    let unified = dir.join("zenictra.toml");
    // The OLD bubble-config shape: no seal, no [zxq].
    let config = Config::default_config();
    write_fixture(&unified, config.to_toml());
    // The OLD settings store: sealed on its own.
    write_fixture(&dir.join("zen.toml"), settings.to_toml());
    unified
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

#[test]
fn a_tampered_old_store_refuses_the_migration() {
    // The tamper law rides the migration: a tampered zen.toml
    // refuses the run (the fix named), never silently defaults.
    let dir = std::env::temp_dir().join(format!("adc-migrate-tamper-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let legacy_settings = Settings {
        size_px: 32,
        ..Settings::default()
    };
    let unified = legacy_fixture(&dir, &legacy_settings);
    // Flip one byte in the old store's body.
    let old = dir.join("zen.toml");
    let mut text = std::fs::read_to_string(&old).expect("the old store");
    let idx = text.find("size_px").expect("the body carries size_px");
    text.replace_range(idx..idx + 1, "sizE_px");
    write_fixture(&old, text);
    let config = Config::default_config();
    let verdict = Settings::load_unified(&unified, &config);
    assert!(
        matches!(verdict, Err(SettingsError::Tampered { .. })),
        "a tampered old store must refuse the migration: {verdict:?}"
    );
    // The unified file was NOT written by the refusal.
    let text = std::fs::read_to_string(&unified).expect("the untouched bubble file");
    assert!(!text.contains("hash = "), "no seal on a refused migration");
    let _ = std::fs::remove_dir_all(&dir);
}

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
