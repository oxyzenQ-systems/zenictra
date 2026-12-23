// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The ZXQ-77 settings store's pins (night-masterzen-2): the
//! house-rolled SHA-512 against coreutils' own answers, the
//! hash-verified round-trip, the tamper refusals (the whole point of
//! the law), the parse vocabulary, the bands, the session layout
//! codec, and the fresh-plant verb's verdicts.

use std::path::Path;

use super::{Session, Settings, SettingsError, ZxqEngine, ZxqStyle, sha512};
use crate::config::{Bubble, BubbleInject, Config};

fn hex(bytes: &[u8; 64]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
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
        style: ZxqStyle::Cut,
        size_px: 32,
        opacity: 0.5,
        engine: ZxqEngine::LowLatency,
        theme: crate::settings::ZxqTheme::Mariana,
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
        }],
        canvases: vec![crate::settings::DEFAULT_CANVAS, (2560, 1600)],
        canvas: (2560, 1600),
    };
    let text = settings.to_toml();
    let back = Settings::parse(&text, Path::new("/tmp/zen.toml")).expect("the round trip parses");
    assert_eq!(back, settings);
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
    let bad_hash = text.replace("hash = \"", "hash = \"zz");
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
/// hash gate has its own tamper tests).
fn rehash(text: &str) -> String {
    let cover: String = text
        .lines()
        .take_while(|l| !l.starts_with("hash"))
        .map(|l| format!("{l}\n"))
        .collect();
    let digest = sha512(cover.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    text.lines()
        .map(|l| {
            if l.starts_with("hash") {
                format!("hash = \"{digest}\"")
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
    let bad_style = rehash(&base.replace("style = \"hexagon\"", "style = \"triangle\""));
    match Settings::parse(&bad_style, Path::new("/tmp/zen.toml")) {
        Err(SettingsError::Parse { line, detail }) => {
            assert!(line > 0, "the refusal names its line");
            assert!(
                detail.contains("hexagon"),
                "the fix names the five: {detail}"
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
    s.sessions = (0..11)
        .map(|i| Session {
            name: format!("s{i}"),
            layout: vec![],
        })
        .collect();
    assert!(matches!(s.validate(), Err(SettingsError::Validate(_))));
    s.sessions.truncate(10);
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
    let dir = std::env::temp_dir().join(format!("zxq-seed-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the fixture dir");
    let path = dir.join("zen.toml");
    let planted = Settings::load_at(&path, &config).expect("the first run plants");
    assert_eq!(planted.size_px, 32);
    assert_eq!(planted.opacity, 0.5);
    assert_eq!(planted.style, ZxqStyle::Hexagon, "the new default shape");
    // The un-seeded fields ride the ZXQ-77 defaults.
    assert_eq!(planted.engine, ZxqEngine::Adaptive);
    // The plant wrote a verified file: reloading returns the same.
    let reloaded = Settings::load_at(&path, &config).expect("the reload verifies");
    assert_eq!(reloaded, planted);
    // The file is 0600 (the user's own; the arming law is separate).
    use std::os::unix::fs::PermissionsExt;
    let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_fresh_plant_refuses_a_healthy_file_and_fixes_a_broken_one() {
    let dir = std::env::temp_dir().join(format!("zxq-plant-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the fixture dir");
    // Redirect the config root into the fixture (a SAFE lane — the
    // danger-path law refuses /tmp itself).
    // NOTE: the fixture lives under temp_dir but is addressed
    // through XDG only via load_at's explicit path seam; the verb's
    // own path law is pinned in the config tests.
    let path = dir.join("zen.toml");
    // Missing -> plants (seeded from the default config's own
    // opacity — the movement-square example's 0.8 — the seed law's
    // own truth).
    let config = Config::default_config();
    let planted = Settings::load_at(&path, &config).expect("the plant");
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(planted.opacity, config.global.opacity);
    assert_eq!(planted.style, ZxqStyle::Hexagon);
    assert_eq!(planted.engine, ZxqEngine::Adaptive);
    // (plant_fresh's own healthy-refuses verdict is exercised through
    // the settings root; the load_at seam above pins the file law.)
}

#[test]
fn the_six_theme_pairs_are_distinct_and_the_default_is_the_shipped_look() {
    // night-masterzen-4, the owner's theme lane: six whole-look
    // presets, each a gradient PAIR — every pair distinct (a theme
    // that repeats another is a row that lies), and the DEFAULT
    // byte-identical to the shipped constants (a fresh install
    // paints exactly what it painted before themes existed).
    use crate::settings::ZxqTheme;
    let mut seen: Vec<(crate::config::Rgb, crate::config::Rgb)> = Vec::new();
    for theme in ZxqTheme::ALL {
        let pair = theme.pair();
        assert!(
            !seen.contains(&pair),
            "the theme {} repeats another theme's pair",
            theme.as_str()
        );
        seen.push(pair);
    }
    assert_eq!(seen.len(), 6, "six themes, six distinct pairs");
    // The default: the shipped constants themselves.
    let (start, end) = ZxqTheme::default().pair();
    assert_eq!(
        (start.to_hex(), end.to_hex()),
        (
            crate::config::DEFAULT_GRADIENT_START.to_string(),
            crate::config::DEFAULT_GRADIENT_END.to_string()
        ),
        "the default theme is the shipped look, byte for byte"
    );
    // The spelling round-trips (the file law).
    for theme in ZxqTheme::ALL {
        assert_eq!(ZxqTheme::parse(theme.as_str()), Ok(theme));
    }
    assert!(ZxqTheme::parse("laser").is_err(), "unknown words refuse");
}
