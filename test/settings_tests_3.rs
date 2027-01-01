// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The oQs-ZADC settings store's pins, part three (night-kafein-1,
//! the 600-line split): the parse vocabulary — the opening, motion,
//! theme, style and engine words, the default pair, the landing
//! lines, the retired shapes' refusals (the LTS close), the rebrand
//! aliases, the full 50x50 estate round trip, and the one-file law.

use std::path::Path;

use super::hash::to_hex64;
use super::tests::write_fixture;
use super::tests_2::hex32;
use super::{AdcEngine, Session, Settings, SettingsError, save_unified_at, sha256, unified_toml};
use crate::config::{Bubble, BubbleInject, Config};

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
    // night-cybermaster-6, the owner's LTS close: the two retired
    // spellings (`o-flash`, the name before the rebrand, and
    // `brand-flash`, its name before night-cybergym-14) REFUSE with
    // the canonical word named - the load-any-old-word lane is gone.
    // (night-cybergym-16's lesson - a hand-edited file refusing a
    // line with no fix named - is answered by the refusal's own
    // words now: the exact word to write.)
    for retired in ["o-flash", "brand-flash"] {
        let refusal = AdcOpening::parse(retired).expect_err("the retired spelling refuses");
        assert!(
            refusal.contains("named `oQs`"),
            "the refusal names the canonical word: {refusal}"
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
    // `halo-shimmer` spelling REFUSES with the canonical word named
    // (night-cybermaster-6, the LTS close: the load-any-old-word
    // lane is gone).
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
    let halo = AdcMotion::parse("halo-shimmer").expect_err("the retired spelling refuses");
    assert!(
        halo.contains("named `oQs`"),
        "the refusal names the canonical word: {halo}"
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
    // answer to one word — the estate's own name. Since
    // night-cybermaster-6 (the owner's LTS close) every retired
    // spelling REFUSES with the canonical word named — the
    // load-any-old-word lane is gone, the file the owner edits by
    // hand says what the window would show — and the writer spells
    // the current word.
    use crate::settings::{AdcMotion, AdcOpening, AdcStyle, AdcTheme};
    for retired in ["cut", "cut-corner-square", "cyber-45-degre"] {
        let refusal = AdcStyle::parse(retired).expect_err("the retired style spelling refuses");
        assert!(
            refusal.contains("named `oQs`"),
            "the refusal names the canonical word: {refusal}"
        );
    }
    let neon = AdcTheme::parse("neon-purple").expect_err("the retired theme spelling refuses");
    assert!(
        neon.contains("named `oQs`"),
        "the refusal names the canonical word: {neon}"
    );
    assert_eq!(AdcStyle::parse("oQs"), Ok(AdcStyle::OQs));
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

/// The fifty-key domain's spellings, in domain order (the fixture's
/// law-abiding key table).
const DOMAIN_KEYS: [&str; 50] = [
    "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p", "q", "r", "s",
    "t", "u", "v", "w", "x", "y", "z", "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "-", "=",
    "[", "]", "\\", ";", "'", ",", ".", "/", "up", "left", "down", "right",
];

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
                        // night-cafe-2: the layout parser holds the
                        // one-key-one-bubble law now, so the fixture rides
                        // the fifty-key domain in order - every key once -
                        // with the same 4-digit coordinates (the honest
                        // worst case a law-abiding file can reach).
                        let key = crate::keys::Key::parse(DOMAIN_KEYS[j]).expect("the key parses");
                        Bubble {
                            key,
                            x: 1000 + ((j % 10) * 111) as i32,
                            y: 1000 + ((j / 10) * 111) as i32,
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
    // night-cafe-2: the fixture once keyed every bubble `right` (fifty
    // times the same key) and so crossed the retired 64 KiB cap; the
    // layout parser holds the one-key-one-bubble law now, and the honest
    // worst case a LAW-ABIDING file reaches is the fifty-key domain
    // itself - about fifty-eight KiB, under the retired cap. The read cap the
    // lane carries keeps its headroom over that; the premise is
    // recorded, not quietly kept.
    assert!(
        size > 56 << 10,
        "the law-abiding worst case sits past fifty-six KiB (is {size})"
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
fn a_pre_unification_bubbles_only_file_refuses_whole() {
    // night-cybermaster-6, the LTS close: the migration lane is
    // GONE — a hash-less bubbles-only file (the pre-unification
    // shape) is REFUSED with the recovery named, never silently
    // re-planted from a store that no longer exists, and the file
    // on disk is untouched by the refusal.
    let dir = std::env::temp_dir().join(format!("adc-preunified-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the fixture dir");
    let unified = dir.join("zenictra.toml");
    // The OLD bubble-config shape: no seal, no [zxq].
    write_fixture(&unified, Config::default_config().to_toml());
    let config = Config::default_config();
    let verdict = Settings::load_unified(&unified, &config);
    match &verdict {
        Err(SettingsError::Tampered { detail, .. }) => {
            assert!(
                detail.contains("no hash-sha256 seal") && detail.contains("config-setup-new"),
                "the refusal names the missing seal and the fix: {detail}"
            );
        }
        other => panic!("a hash-less file must refuse: {other:?}"),
    }
    // The refusal wrote nothing — no seal planted, no settings
    // half appeared.
    let text = std::fs::read_to_string(&unified).expect("the untouched file");
    assert!(!text.contains("hash-sha256"), "no seal was planted: {text}");
    assert!(
        !text.contains("[zxq]"),
        "no settings half was planted: {text}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_session_layout_refuses_the_two_laws_the_config_lane_holds() {
    // night-cafe-2, the hardening pass: a sealed file is hand-editable
    // while zenictra is off, so a session layout read from it carries
    // the config lane's own two laws at the parse - at most fifty
    // bubbles, every key once. Before this pin a layout of sixty
    // bubbles loaded whole and reached the touchscreen lane as a slot
    // the device refuses only at press time; two bubbles on one key
    // loaded whole and the slot map silently kept one of them.
    let mut crowded = String::new();
    let mut add = |key: &str| {
        if !crowded.is_empty() {
            crowded.push('|');
        }
        crowded.push_str(&format!("{key} 10 20"));
    };
    for key in 'a'..='z' {
        add(&key.to_string());
    }
    for key in 0..10 {
        add(&key.to_string());
    }
    for sym in ["-", "=", "[", "]", "\\", ";", "'", ",", ".", "/"] {
        add(sym);
    }
    for word in ["up", "left", "down", "right"] {
        add(word);
    }
    let fifty = Session::parse_layout(&crowded).expect("exactly fifty is the ceiling");
    assert_eq!(fifty.len(), 50);
    crowded.push_str("|q 10 20");
    let refused = Session::parse_layout(&crowded).expect_err("the fifty-first is refused");
    assert!(
        refused.contains("51 bubbles") && refused.contains("the ceiling is 50"),
        "{refused}"
    );
    let twice =
        Session::parse_layout("a 10 20|b 30 40|a 50 60").expect_err("a key twice is refused");
    assert!(twice.contains("`a` appears twice"), "{twice}");
    // night-oQs-1: the coordinate law — a negative place refuses at the
    // parse, the same words the config lane's own bubbles hear; a
    // sealed layout once carried one and read as healthy.
    for layout in ["a -5 20", "a 10 -900", "a -1 -1 up"] {
        let refused = Session::parse_layout(layout).expect_err("a negative place is refused");
        assert!(
            refused.contains("a screen coordinate is >= 0"),
            "{layout}: {refused}"
        );
    }
    assert_eq!(
        Session::parse_layout("a 0 0|b 2147483647 0").unwrap().len(),
        2
    );
    // The laws hold at exactly the boundary and below it.
    assert_eq!(Session::parse_layout("a 10 20|b 30 40").unwrap().len(), 2);
}

#[test]
fn a_semicolon_keyed_bubble_round_trips_a_session_layout() {
    // night-cafe-2, the hardening pass: the layout separator was the
    // semicolon - itself one of the fifty keys - so a bubble keyed `;`
    // was written as its own separator and misparsed on load. The
    // separator is the pipe now (a character the domain never spells),
    // and the legacy semicolon spelling REFUSES with the fix named
    // (night-cybermaster-6, the LTS close).
    let layout = [
        Bubble {
            key: crate::keys::Key::Char(';'),
            x: 10,
            y: 20,
            inject: BubbleInject::Pointer,
        },
        Bubble {
            key: crate::keys::Key::Char('a'),
            x: 30,
            y: 40,
            inject: BubbleInject::Pointer,
        },
    ];
    let text = Session::layout_to_string(&layout);
    assert!(text.split('|').count() == 2, "the pipe separates: {text}");
    let back = Session::parse_layout(&text).expect("the `;` key reloads");
    assert_eq!(back, layout, "the `;` key round-trips whole");
    // night-cybermaster-6, the LTS close: the legacy semicolon
    // spelling REFUSES with the fix named — `;` is a key and the
    // old separator reading is ambiguous by construction, while
    // the `;`-KEYED shape above stays legal (its `;` is a whole
    // word, never a glue).
    let refused =
        Session::parse_layout("a 10 20 pointer;b 30 40 pointer").expect_err("legacy refuses");
    assert!(
        refused.contains("pipe-separated") && refused.contains("rewrite the separators"),
        "the refusal names the grammar and the fix: {refused}"
    );
}

#[test]
fn the_canvases_presets_table_is_retired_and_refuses() {
    // night-cybermaster-6, the owner's LTS close: the [[canvases]]
    // presets table is RETIRED with the pills that once switched it
    // - the sealed file's own lane is gone, and a file that still
    // carries the table is REFUSED with the fix named, never
    // silently loaded. The active `canvas` in [zxq] stays (the
    // pristine pad's fallback), its grammar unchanged.
    use super::*;
    let base = Settings::default();
    let sealed = base.to_toml();
    assert!(
        !sealed.contains("[[canvases]]"),
        "the writer ships no presets table: {sealed}"
    );
    // A file that still carries the table, honestly re-sealed over
    // the doctored bytes (the refusal must be the TABLE's own, not
    // the seal's - the hash lane is the first verdict, so the test
    // seals its own forgery with the crate's own digest lane).
    let doctored = sealed.replace(
        "\n[[colors]]",
        "[[canvases]]\nsize = \"2560x1600\"\n\n[[colors]]",
    );
    let (body, _) = doctored.split_once("hash-sha256").expect("the seal marker");
    let cover_end = body.len();
    let digest = to_hex64(&sha256(&doctored.as_bytes()[..cover_end]));
    let text = format!("{body}hash-sha256 = \"{digest}\"\n");
    let refusal =
        Settings::parse(&text, Path::new("/tmp/zen.toml")).expect_err("the retired table refuses");
    let words = refusal.to_string();
    assert!(
        words.contains("`[[canvases]]` is retired") && words.contains("delete the table"),
        "the refusal names the retirement and the fix: {words}"
    );
    // The active canvas keeps its own grammar and default.
    assert_eq!(base.canvas, crate::settings::DEFAULT_CANVAS);
    assert_eq!(
        crate::settings::parse_canvas("2560x1600"),
        Ok((2560, 1600)),
        "the WxH grammar stands for the active canvas"
    );
}
