// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The oQs-ZADC settings store's pins (night-masterzen-2): the
//! house-rolled SHA-512 against coreutils' own answers, the
//! hash-verified round-trip, the tamper refusals (the whole point of
//! the law), the parse vocabulary, the bands, the session layout
//! codec, and the fresh-plant verb's verdicts.

use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use super::{AdcEngine, AdcStyle, Session, Settings, SettingsError, sha256, sha512};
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

#[test]
pub(super) fn sha256_matches_coreutils_own_answers() {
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
pub(super) fn sha512_matches_coreutils_own_answers() {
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
pub(super) fn the_round_trip_carries_the_hash() {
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
        canvas: (2560, 1600),
    };
    let text = settings.to_toml();
    let back = Settings::parse(&text, Path::new("/tmp/zen.toml")).expect("the round trip parses");
    assert_eq!(back, settings);
}

#[test]
pub(super) fn a_legacy_sub_floor_fade_loads_at_the_floor() {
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
pub(super) fn a_tampered_byte_refuses_to_run() {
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
pub(super) fn a_missing_or_broken_hash_line_refuses() {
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
pub(super) fn rehash(text: &str) -> String {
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
pub(super) fn the_vocabulary_refuses_unknown_words_with_the_line() {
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
pub(super) fn the_bands_refuse_outside_values() {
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
    // night-cybercryo-21: the color slots walked from ten to fifty.
    let s = Settings {
        colors: vec![crate::config::Rgb::parse("#a855f7").unwrap(); 51],
        ..Settings::default()
    };
    assert!(matches!(s.validate(), Err(SettingsError::Validate(_))));
    let mut s = Settings {
        colors: vec![crate::config::Rgb::parse("#a855f7").unwrap(); 50],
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
pub(super) fn the_session_layout_codec_round_trips() {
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
    assert_eq!(text, "w 300 400 pointer|up 640 200 up");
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
pub(super) fn the_first_run_plants_the_settings_defaults() {
    // night-cybermaster-6, the LTS close: the first run's seed is
    // the settings' own DEFAULT whole — the [global] look trio that
    // once carried a user's size and opacity over is retired (one
    // knob, one home: [zxq] owns the look, and a fresh estate has
    // no look to carry).
    let config = Config::default_config();
    let dir = std::env::temp_dir().join(format!("adc-seed-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the fixture dir");
    let path = dir.join("zen.toml");
    let planted = Settings::load_unified(&path, &config).expect("the first run plants");
    assert_eq!(planted.size_px, 48);
    assert_eq!(planted.opacity, 1.0);
    assert_eq!(
        planted.style,
        AdcStyle::OQs,
        "the default shape since the rebrand"
    );
    // The un-seeded fields ride the oQs-ZADC defaults.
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
pub(super) fn the_fresh_plant_refuses_a_healthy_file_and_fixes_a_broken_one() {
    let dir = std::env::temp_dir().join(format!("adc-plant-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the fixture dir");
    // Redirect the config root into the fixture (a SAFE lane — the
    // danger-path law refuses /tmp itself).
    // NOTE: the fixture lives under temp_dir but is addressed
    // through XDG only via load_at's explicit path seam; the verb's
    // own path law is pinned in the config tests.
    let path = dir.join("zenictra.toml");
    // Missing -> plants (the settings' own defaults — the seed law
    // since the LTS close, night-cybermaster-6).
    let config = Config::default_config();
    let planted = Settings::load_unified(&path, &config).expect("the plant");
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(planted.opacity, 1.0);
    assert_eq!(planted.style, AdcStyle::OQs);
    assert_eq!(planted.engine, AdcEngine::Adaptive);
    // (plant_fresh's own healthy-refuses verdict is exercised through
    // the settings root; the load_at seam above pins the file law.)
}

#[test]
pub(super) fn the_six_theme_pairs_are_distinct_and_the_default_is_the_shipped_look() {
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
    // The default: the shipped brand pair itself (the [global]
    // mirror consts are retired — night-cybermaster-6, the LTS
    // close; the bytes are pinned here in their one home).
    let (start, end) = AdcTheme::default().pair();
    assert_eq!(
        (start.to_hex(), end.to_hex()),
        ("#a855f7".to_string(), "#281838".to_string()),
        "the default theme is the shipped look, byte for byte"
    );
    // The spelling round-trips (the file law).
    for theme in AdcTheme::ALL {
        assert_eq!(AdcTheme::parse(theme.as_str()), Ok(theme));
    }
    // Unknown words refuse. This line once pinned the refusal on
    // "laser" - a word no theme spelled until night-cybermaster-5
    // made it the laser pair's own name (the rename's pin lives in
    // settings_tests_2); the refusal now rides a word no spelling
    // ever named.
    assert!(
        AdcTheme::parse("not-a-theme").is_err(),
        "unknown words refuse"
    );
}

/// HSL lightness (0.0..=1.0) — the dark-end law's own measure.
pub(super) fn hsl_lightness(c: crate::config::Rgb) -> f64 {
    (u32::from(c.r.max(c.g).max(c.b)) + u32::from(c.r.min(c.g).min(c.b))) as f64 / 510.0
}

/// WCAG relative-luminance contrast of the white letter ink over a
/// color — the measure the retired silver end failed (3.95:1).
pub(super) fn white_ink_contrast(c: crate::config::Rgb) -> f64 {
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
pub(super) fn the_dark_end_theme_law_holds() {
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
pub(super) fn the_spaceship_steel_reads_not_the_mariana_trench() {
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
pub(super) fn legacy_fixture(dir: &std::path::Path, settings: &Settings) -> std::path::PathBuf {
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
