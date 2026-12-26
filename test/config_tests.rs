// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The config lane's tests — the parser's law, the writer's shape,
//! and the validation bands, pinned exactly.

use super::*;
use crate::keys::{Arrow, Key};

/// The example file's exact text (assets/zenictra.toml.example
/// mirrors this shape; the test keeps its own copy so a broken
/// example cannot hide).
const SAMPLE: &str = r##"
# zenictra configuration
[global]
opacity = 0.8
gradient_start = "#a855f7"
gradient_end = "#808080"
size_px = 48
console_x = 640
console_y = 40

[[bubbles]]
key = "a"
x = 120
y = 720
mode = "hold"

[[bubbles]]
key = "q"
x = 1600
y = 90
mode = "tap"
"##;

#[test]
fn the_console_place_parses_parks_and_persists() {
    // night-masterzen-3: the set-master console is movable chrome — its
    // parked place is a pair of [global] keys, refused when half,
    // silent when never parked, and written by the drag-save.
    let config = Config::parse(SAMPLE).expect("the sample parses");
    assert_eq!(config.console, Some((640, 40)), "the parked place parses");
    assert_eq!(
        Config::parse(SAMPLE.replace("\nconsole_y = 40", "").as_str())
            .unwrap_err()
            .to_string(),
        "console_x without console_y — the console's place is a pair, give both (or \
         neither, for the reserved corner)",
        "half a pair is an honest refusal"
    );
    // A file that never parked it stays silent (None — the scene
    // falls back to the reserved top-right corner).
    let bare = Config::parse("[global]\nsize_px = 48\n\n[[bubbles]]\nkey = \"a\"\nx = 1\ny = 1\n")
        .expect("the bare file parses");
    assert_eq!(bare.console, None, "no console keys, no park");
    assert!(
        !bare.to_toml().contains("console_x"),
        "an unparked console writes no lines"
    );
    // set_console parks it; the regenerated file carries the pair.
    let mut parked = bare.clone();
    parked.set_console(300, 200);
    assert_eq!(parked.console, Some((300, 200)));
    let text = parked.to_toml();
    assert!(text.contains("console_x = 300"), "{text}");
    assert!(text.contains("console_y = 200"), "{text}");
    let reloaded = Config::parse(&text).expect("the regenerated file parses");
    assert_eq!(reloaded.console, Some((300, 200)), "the place round-trips");
}

#[test]
fn parses_the_full_sample() {
    let config = Config::parse(SAMPLE).expect("the sample parses");
    assert_eq!(config.global.opacity, 0.8);
    assert_eq!(
        config.global.gradient_start,
        Rgb {
            r: 0xa8,
            g: 0x55,
            b: 0xf7
        }
    );
    assert_eq!(
        config.global.gradient_end,
        Rgb {
            r: 0x80,
            g: 0x80,
            b: 0x80
        }
    );
    assert_eq!(config.global.size_px, 48);
    assert_eq!(config.bubbles.len(), 2);
    assert_eq!(config.bubbles[0].key, Key::Char('a'));
    assert_eq!(config.bubbles[0].x, 120);
    assert_eq!(config.bubbles[0].y, 720);
    // night-cybergym-3: the mode lines are RETIRED — accepted,
    // ignored, and counted for the load lane's warning.
    assert_eq!(config.retired_mode_lines, 2);
    assert_eq!(config.bubbles[1].key, Key::Char('q'));
}

#[test]
fn round_trips_through_the_writer() {
    let config = Config::parse(SAMPLE).expect("the sample parses");
    let text = config.to_toml();
    let again = Config::parse(&text).expect("the written file parses");
    // night-cybergym-3: the round trip is a MIGRATION now — the
    // sample's two retired mode lines (the warning fuel) do not
    // survive the writer; everything the product still reads rides
    // through identical.
    let mut migrated = config;
    migrated.retired_mode_lines = 0;
    assert_eq!(migrated, again);
    // Deterministic: two renders of the same state are identical.
    assert_eq!(text, again.to_toml());
}

#[test]
fn the_inject_lane_parses_and_round_trips() {
    // night-masterzen-1: the arrow bubbles. A bubble without the
    // line stays a pointer bubble (every existing config is valid);
    // the four arrows parse; the writer stays silent about the
    // pointer default and spells the arrows back.
    let plain = Config::parse("[[bubbles]]\nkey = \"a\"\nx = 1\ny = 2\n")
        .expect("a bubble without inject parses");
    assert_eq!(plain.bubbles[0].inject, BubbleInject::Pointer);

    let arrows = Config::parse(
        "[[bubbles]]\nkey = \"w\"\nx = 1\ny = 2\nmode = \"hold\"\ninject = \"up\"\n\n\
         [[bubbles]]\nkey = \"d\"\nx = 3\ny = 4\nmode = \"hold\"\ninject = \"right\"\n",
    )
    .expect("the arrow spellings parse");
    assert_eq!(arrows.bubbles[0].inject, BubbleInject::ArrowUp);
    assert_eq!(arrows.bubbles[1].inject, BubbleInject::ArrowRight);
    assert!(arrows.bubbles[0].inject.is_arrow());
    assert!(arrows.bubbles[1].inject.is_arrow());
    assert!(!plain.bubbles[0].inject.is_arrow());

    let text = arrows.to_toml();
    assert!(
        text.contains("inject = \"up\"\n") && text.contains("inject = \"right\"\n"),
        "the writer spells the arrow lines"
    );
    assert!(
        !Config::parse("[[bubbles]]\nkey = \"a\"\nx = 1\ny = 2\ninject = \"pointer\"\n")
            .expect("the explicit pointer spelling parses")
            .bubbles[0]
            .inject
            .is_arrow(),
        "the explicit default is still the pointer"
    );
    let again = Config::parse(&text).expect("the written arrows parse");
    // The sample rows carry retired mode lines (the warning fuel);
    // the written file drops them — the migration the round trip
    // now is.
    let mut migrated = arrows;
    migrated.retired_mode_lines = 0;
    assert_eq!(migrated, again, "the arrow lane round-trips");
}

#[test]
fn the_inject_lane_refuses_unknown_spellings() {
    let e = Config::parse(
        "[[bubbles]]\nkey = \"a\"\nx = 1\ny = 2\nmode = \"hold\"\ninject = \"sideways\"\n",
    )
    .expect_err("sideways is not a direction");
    assert!(
        e.to_string().contains("sideways"),
        "the refusal names the bad spelling: {e}"
    );
}

#[test]
fn uppercase_keys_normalize_to_lowercase() {
    let config =
        Config::parse("[[bubbles]]\nkey = \"A\"\nx = 1\ny = 2\n").expect("uppercase parses");
    assert_eq!(config.bubbles[0].key, Key::Char('a'));
}

#[test]
fn defaults_apply_when_global_is_missing() {
    let config = Config::parse("[[bubbles]]\nkey = \"a\"\nx = 1\ny = 2\n").expect("parses");
    assert_eq!(config.global.opacity, DEFAULT_OPACITY);
    assert_eq!(config.global.size_px, DEFAULT_SIZE_PX);
    assert_eq!(
        config.global.gradient_start,
        Rgb::parse(DEFAULT_GRADIENT_START).unwrap()
    );
    assert_eq!(
        config.global.gradient_end,
        Rgb::parse(DEFAULT_GRADIENT_END).unwrap()
    );
}

#[test]
fn a_missing_mode_line_is_the_clean_new_shape() {
    // night-cybergym-3: the mode field is retired — a row without
    // it is the CLEAN shape (no warning fuel, no behavior choice:
    // hold is the only behavior).
    let config = Config::parse("[[bubbles]]\nkey = \"a\"\nx = 1\ny = 2\n").expect("parses");
    assert_eq!(config.retired_mode_lines, 0);
}

#[test]
fn integer_in_a_float_field_is_accepted() {
    let config = Config::parse("[global]\nopacity = 1\n[[bubbles]]\nkey = \"a\"\nx = 1\ny = 2\n")
        .expect("opacity = 1 parses as 1.0");
    assert_eq!(config.global.opacity, 1.0);
}

#[test]
fn comments_outside_strings_are_ignored() {
    let config = Config::parse(
        "# top note\n[global] # table note\nopacity = 0.5 # half\n\
         [[bubbles]]\nkey = \"a\" # the letter\nx = 3\ny = 4\n",
    )
    .expect("comments parse");
    assert_eq!(config.global.opacity, 0.5);
    assert_eq!(config.bubbles[0].x, 3);
}

#[test]
fn hash_inside_a_string_is_data() {
    let config = Config::parse(
        "[global]\ngradient_start = \"#a855f7\" # not a comment inside\n\
         [[bubbles]]\nkey = \"a\"\nx = 1\ny = 2\n",
    )
    .expect("the in-string # survives");
    assert_eq!(
        config.global.gradient_start,
        Rgb {
            r: 0xa8,
            g: 0x55,
            b: 0xf7
        }
    );
}

#[test]
fn parse_errors_name_the_line() {
    let bad = "[global]\nopacity = 0.5\nnonsense\n";
    let e = Config::parse(bad).expect_err("the stray word refuses");
    match e {
        ConfigError::Parse { line, .. } => assert_eq!(line, 3),
        other => panic!("expected a parse error, got {other:?}"),
    }
}

#[test]
fn unknown_global_field_refuses() {
    let e = Config::parse("[global]\nvelocity = 10\n[[bubbles]]\nkey = \"a\"\nx = 1\ny = 2\n")
        .expect_err("velocity is not a field");
    assert!(matches!(e, ConfigError::Parse { line: 2, .. }), "got {e}");
}

#[test]
fn unknown_table_refuses() {
    let e = Config::parse("[server]\nport = 1\n").expect_err("a server table is not ours");
    assert!(matches!(e, ConfigError::Parse { line: 1, .. }), "got {e}");
}

#[test]
fn assignment_before_any_header_refuses() {
    let e = Config::parse("opacity = 0.5\n").expect_err("orphan assignment");
    assert!(matches!(e, ConfigError::Parse { line: 1, .. }), "got {e}");
}

#[test]
fn bubble_without_key_refuses() {
    let e = Config::parse("[[bubbles]]\nx = 1\ny = 2\n").expect_err("keyless bubble");
    assert!(matches!(e, ConfigError::Parse { line: 3, .. }), "got {e}");
}

#[test]
fn bubble_without_position_refuses() {
    let e = Config::parse("[[bubbles]]\nkey = \"a\"\nx = 1\n").expect_err("y-less bubble");
    assert!(matches!(e, ConfigError::Parse { line: 3, .. }), "got {e}");
}

#[test]
fn duplicate_keys_refuse() {
    let e = Config::parse(
        "[[bubbles]]\nkey = \"a\"\nx = 1\ny = 2\n\n[[bubbles]]\nkey = \"a\"\nx = 3\ny = 4\n",
    )
    .expect_err("two `a` bubbles");
    match e {
        ConfigError::Validate(text) => {
            assert!(text.contains("twice"), "the refusal names the dup: {text}")
        }
        other => panic!("expected a validation error, got {other:?}"),
    }
}

#[test]
fn more_than_one_hundred_bubbles_refuse() {
    let mut text = String::new();
    for i in 0..51 {
        text.push_str(&format!("[[bubbles]]\nkey = \"a\"\nx = {i}\ny = {i}\n"));
    }
    let e = Config::parse(&text).expect_err("51 bubbles refuse");
    match e {
        ConfigError::Validate(text) => {
            assert!(
                text.contains("ceiling"),
                "the refusal names the law: {text}"
            )
        }
        other => panic!("expected a validation error, got {other:?}"),
    }
}

#[test]
fn the_fifty_domain_keys_validate_at_the_ceiling() {
    // night-cybergym-3: the domain IS the ceiling — 50 unique keys
    // (the letters, the digits, the no-shift symbols, the arrows)
    // parse and validate at exactly the 50-bubble law, and the 51st
    // key cannot exist (the domain has no 51st spelling).
    let mut text = String::new();
    for (i, key) in crate::keys::domain().iter().enumerate() {
        // The writer's own escape (the backslash key rides TOML's
        // basic-string escape).
        let spelling = key.file_spelling().replace('\\', "\\\\");
        text.push_str(&format!(
            "[[bubbles]]\nkey = \"{spelling}\"\nx = {i}\ny = {i}\n"
        ));
    }
    let config = Config::parse(&text).expect("the 50 domain keys parse");
    assert_eq!(config.bubbles.len(), 50);
    config
        .validate()
        .expect("the full domain validates at the ceiling");
}

#[test]
fn size_px_out_of_band_refuses() {
    for bad in [11, 65] {
        let e = Config::parse(&format!("[global]\nsize_px = {bad}\n")).and_then(|c| c.validate());
        assert!(
            matches!(e, Err(ConfigError::Validate(ref t)) if t.contains("size_px")),
            "size {bad} must refuse"
        );
    }
}

#[test]
fn opacity_out_of_band_refuses() {
    for bad in ["0.05", "1.5"] {
        let e = Config::parse(&format!("[global]\nopacity = {bad}\n")).and_then(|c| c.validate());
        assert!(
            matches!(e, Err(ConfigError::Validate(ref t)) if t.contains("opacity")),
            "opacity {bad} must refuse"
        );
    }
}

#[test]
fn opacity_floor_is_inclusive() {
    // night-cybergym-4: the floor rose to 0.3 (the owner's law —
    // below it the overlay is hard to see); the parse still accepts
    // the byte (the mirror is a seed lane), the VALIDATE band
    // refuses what the floor now names.
    let config = Config::parse("[global]\nopacity = 0.3\n[[bubbles]]\nkey = \"a\"\nx = 1\ny = 2\n")
        .expect("0.3 is legal");
    assert_eq!(config.global.opacity, 0.3);
    let legacy = Config::parse("[global]\nopacity = 0.1\n[[bubbles]]\nkey = \"a\"\nx = 1\ny = 2\n");
    assert!(
        legacy.and_then(|c| c.validate()).is_err(),
        "0.1 is now below the owner's floor"
    );
}

#[test]
fn bad_color_refuses() {
    for bad in ["a855f7", "#a85", "#a855f", "purple"] {
        let e = Config::parse(&format!("[global]\ngradient_start = \"{bad}\"\n"));
        assert!(e.is_err(), "color {bad} must refuse");
    }
}

#[test]
fn a_retired_mode_line_is_accepted_in_any_spelling() {
    // night-cybergym-3: the mode key never refuses anymore — every
    // old file ("tap", "hold", or a stray word) keeps running, the
    // line counted as the warning's fuel. The retirement accepts
    // ALL spellings on purpose: a refusal would break every config
    // written before tonight.
    for word in ["tap", "hold", "press"] {
        let config = Config::parse(&format!(
            "[[bubbles]]\nkey = \"a\"\nx = 1\ny = 2\nmode = \"{word}\"\n"
        ))
        .expect("the retired line accepts any spelling");
        assert_eq!(config.retired_mode_lines, 1, "the word {word} counts once");
    }
    // The writer never writes the line back: one save migrates an
    // old file to the clean shape.
    let mut config = Config::parse(SAMPLE).expect("the sample parses");
    assert_eq!(config.retired_mode_lines, 2);
    let text = config.to_toml();
    assert!(
        !text.contains("mode ="),
        "the writer dropped the retired line: {text}"
    );
    let reloaded = Config::parse(&text).expect("the migrated file parses");
    assert_eq!(reloaded.retired_mode_lines, 0, "the migrated file is clean");
    config.set_position(Key::Char('a'), 500, 600);
    let _ = config;
}

#[test]
fn the_key_domain_parses_and_the_owner_refusals_stay_refused() {
    // night-cybergym-3, the 50-key law: the digits, the no-shift
    // symbols, and the arrow words are KEYS now; the owner's
    // engraved refusal list (shift, esc, f1-f10, prt sc, poweroff,
    // delete, tab, capslock, ctrl, fn, super, alt, space, enter,
    // backspace) and every non-domain spelling refuse, the line
    // named. Each case pairs the FILE spelling (the backslash rides
    // TOML's basic-string escape: `"\\"`) with the key it names.
    let cases: &[(&str, Key)] = &[
        ("1", Key::Char('1')),
        ("0", Key::Char('0')),
        ("-", Key::Char('-')),
        ("=", Key::Char('=')),
        ("[", Key::Char('[')),
        ("]", Key::Char(']')),
        ("\\\\", Key::Char('\\')),
        (";", Key::Char(';')),
        ("'", Key::Char('\'')),
        (",", Key::Char(',')),
        (".", Key::Char('.')),
        ("/", Key::Char('/')),
        ("up", Key::Arrow(Arrow::Up)),
        ("down", Key::Arrow(Arrow::Down)),
        ("left", Key::Arrow(Arrow::Left)),
        ("right", Key::Arrow(Arrow::Right)),
    ];
    for (file_spelling, key) in cases {
        let config = Config::parse(&format!(
            "[[bubbles]]\nkey = \"{file_spelling}\"\nx = 1\ny = 2\n"
        ))
        .unwrap_or_else(|e| panic!("key {file_spelling:?} must parse: {e}"));
        assert_eq!(config.bubbles[0].key, *key);
        // The bare spelling parses the same key (the session
        // grammar's word, no quoting).
        assert_eq!(Key::parse(&key.file_spelling()), Ok(*key));
    }
    // (Uppercase is NOT on the refusal list: a single uppercase
    // letter normalizes to lowercase — the old file law, pinned by
    // the uppercase test above. A mixed-case arrow word IS a
    // refusal: "UP" never names a key.)
    for bad in [
        "!",
        "ab",
        "shift",
        "esc",
        "f1",
        "tab",
        "space",
        "enter",
        "backspace",
        "ctrl",
        "fn",
        "poweroff",
        "UP",
    ] {
        let e = Config::parse(&format!("[[bubbles]]\nkey = \"{bad}\"\nx = 1\ny = 2\n"))
            .expect_err(&format!("key {bad:?} is not in the domain"));
        assert!(
            matches!(e, ConfigError::Parse { line: 2, .. }),
            "the refusal names the key line: {e}"
        );
    }
}

#[test]
fn negative_coordinates_refuse() {
    let e = Config::parse("[[bubbles]]\nkey = \"a\"\nx = -5\ny = 2\n").expect_err("a negative x");
    match e {
        ConfigError::Validate(text) => {
            assert!(text.contains(">= 0"), "the refusal names the band: {text}")
        }
        other => panic!("expected a validation error, got {other:?}"),
    }
}

#[test]
fn empty_bubble_list_refuses() {
    let e = Config::parse("[global]\nopacity = 0.5\n").expect_err("no bubbles");
    match e {
        ConfigError::Validate(text) => {
            assert!(text.contains("no [[bubbles]]"), "got {text}")
        }
        other => panic!("expected a validation error, got {other:?}"),
    }
}

#[test]
fn lookups_and_set_position_work() {
    let mut config = Config::parse(SAMPLE).expect("the sample parses");
    assert!(config.bubble_for_key(Key::Char('z')).is_none());
    assert!(config.set_position(Key::Char('a'), 500, 600));
    assert_eq!(
        config.bubble_for_key(Key::Char('a')).map(|b| (b.x, b.y)),
        Some((500, 600))
    );
    assert!(!config.set_position(Key::Char('z'), 1, 1));
    // The domain keys look up too (a digit, a symbol, an arrow).
    assert!(config.bubble_for_key(Key::Char('1')).is_none());
    assert!(config.bubble_for_key(Key::Arrow(Arrow::Left)).is_none());
}

#[test]
fn the_bubble_ceiling_is_the_domain_size() {
    // night-cybergym-3: the two laws are one — the 50-bubble
    // ceiling is exactly the 50-key domain's size.
    assert_eq!(
        MAX_BUBBLES,
        crate::keys::DOMAIN_SIZE,
        "the bubble ceiling is the domain size"
    );
    assert_eq!(crate::keys::domain().len(), MAX_BUBBLES);
}

#[test]
fn the_default_layout_validates_and_round_trips() {
    let config = Config::default_config();
    config.validate().expect("the default layout validates");
    let text = config.to_toml();
    let again = Config::parse(&text).expect("the written default parses");
    assert_eq!(config, again);
    // The movement square, ARROW-KEYED (night-cybergym-3): the pad
    // fires on the arrow keys themselves and the letters stay free.
    assert_eq!(
        config.bubbles.iter().map(|b| b.key).collect::<Vec<_>>(),
        vec![
            Key::Arrow(Arrow::Up),
            Key::Arrow(Arrow::Left),
            Key::Arrow(Arrow::Down),
            Key::Arrow(Arrow::Right),
        ]
    );
    assert!(config.bubbles.iter().all(|b| b.inject.is_arrow()));
    // The file spells the arrow words.
    assert!(text.contains("key = \"up\""), "{text}");
    assert!(text.contains("key = \"left\""), "{text}");
}

#[test]
fn path_for_prefers_xdg_and_falls_back_to_home() {
    // A SAFE redirect (not a danger lane — the oxyzenQ-77ADC OPSEC law
    // refuses /tmp and its kin, pinned in its own test below).
    let xdg = path_for(Some("/home/owner/xdg"), Some("/home/owner"));
    assert_eq!(
        xdg,
        Some(PathBuf::from("/home/owner/xdg/zenictra/zenictra.toml"))
    );
    let home = path_for(None, Some("/home/owner"));
    assert_eq!(
        home,
        Some(PathBuf::from("/home/owner/.config/zenictra/zenictra.toml"))
    );
    let empty_xdg = path_for(Some("  "), Some("/home/owner"));
    assert_eq!(empty_xdg, home, "a blank XDG falls through to HOME");
    assert_eq!(path_for(None, None), None);
    assert_eq!(path_for(None, Some("")), None);
}

#[test]
fn the_adc_danger_path_law_refuses_the_scratch_lanes() {
    // night-masterzen-2, the OPSEC law: the config root (both
    // files) never lives in a world-writable or pseudo lane. An
    // XDG redirect into any danger lane is refused; a prefix of
    // one ("/tmp/x") is the same lane; a safe path is honored.
    for danger in [
        "/tmp", "/var/tmp", "/dev", "/dev/shm", "/proc", "/sys", "/run",
    ] {
        assert_eq!(
            path_for(Some(danger), Some("/home/owner")),
            None,
            "the danger lane itself is refused"
        );
        assert_eq!(
            path_for(Some(&format!("{danger}/cfg")), Some("/home/owner")),
            None,
            "a path under the danger lane is the same lane — refused"
        );
    }
    assert_eq!(
        path_for(Some("/home/owner/cfg"), Some("/home/owner")),
        Some(PathBuf::from("/home/owner/cfg/zenictra/zenictra.toml")),
        "a safe redirect is honored"
    );
    // The shared root resolver answers the same law (zen.toml's
    // own seam).
    assert!(crate::config::config_root_for(Some("/tmp/z"), None).is_none());
    assert!(crate::config::config_root_for(Some("/home/o/cfg"), None).is_some());
}

#[test]
fn rgb_lerp_walks_and_clamps() {
    let a = Rgb { r: 0, g: 0, b: 0 };
    let b = Rgb {
        r: 255,
        g: 100,
        b: 51,
    };
    assert_eq!(a.lerp(b, 0.0), a);
    assert_eq!(a.lerp(b, 1.0), b);
    let mid = a.lerp(b, 0.5);
    assert_eq!(
        mid,
        Rgb {
            r: 128,
            g: 50,
            b: 26
        }
    );
    assert_eq!(a.lerp(b, 2.0), b, "t clamps at 1.0");
    assert_eq!(a.lerp(b, -1.0), a, "t clamps at 0.0");
}

// The rebind lane (night-masterclass-1): the edit mode's key
// reassignment, pinned pure — the same box and mode, a new key, and
// honest collisions.

#[test]
fn rebind_moves_the_key_and_keeps_the_box() {
    let mut config = Config::parse(
        "[global]\nopacity = 0.8\n\n[[bubbles]]\nkey = \"a\"\nx = 300\ny = 400\nmode = \
         \"hold\"\n",
    )
    .expect("parses");
    config
        .rebind(Key::Char('a'), Key::Char('b'))
        .expect("a free letter rebinds");
    let bubble = config
        .bubble_for_key(Key::Char('b'))
        .expect("the bubble answers to b now");
    assert_eq!((bubble.x, bubble.y), (300, 400));
    assert!(
        config.bubble_for_key(Key::Char('a')).is_none(),
        "the old key no longer answers"
    );
    assert!(config.validate().is_ok(), "the rebinding validates");
}

#[test]
fn rebind_refuses_a_collision() {
    let mut config = Config::parse(
        "[global]\nopacity = 0.8\n\n[[bubbles]]\nkey = \"a\"\nx = 10\ny = 20\nmode = \
         \"tap\"\n\n[[bubbles]]\nkey = \"b\"\nx = 30\ny = 40\nmode = \"tap\"\n",
    )
    .expect("parses");
    assert!(
        config.rebind(Key::Char('a'), Key::Char('b')).is_err(),
        "every key maps to ONE bubble — the collision refuses"
    );
    // Nothing moved: both bubbles keep their keys.
    assert!(config.bubble_for_key(Key::Char('a')).is_some());
    assert!(config.bubble_for_key(Key::Char('b')).is_some());
}

#[test]
fn rebind_refuses_the_same_key_and_a_stranger() {
    let mut config = Config::parse(
        "[global]\nopacity = 0.8\n\n[[bubbles]]\nkey = \"a\"\nx = 10\ny = 20\nmode = \
         \"tap\"\n",
    )
    .expect("parses");
    assert!(
        config.rebind(Key::Char('a'), Key::Char('a')).is_err(),
        "a same-key rebind is a no-op refusal"
    );
    assert!(
        config.rebind(Key::Char('z'), Key::Char('q')).is_err(),
        "a bubble that is not there refuses"
    );
    assert!(
        config.bubble_for_key(Key::Char('a')).is_some(),
        "nothing changed"
    );
}

// The arrow retarget lane (night-cybergym-3): the owner's edit
// gesture — press an ARROW on the selected bubble and it becomes
// that arrow's button (key AND inject), the letters staying free.

#[test]
fn retarget_arrow_makes_the_bubble_the_arrows_own_button() {
    let mut config = Config::parse("[[bubbles]]\nkey = \"y\"\nx = 300\ny = 400\n").expect("parses");
    config
        .retarget_arrow(Key::Char('y'), Arrow::Right)
        .expect("a free arrow retargets");
    let bubble = config
        .bubble_for_key(Key::Arrow(Arrow::Right))
        .expect("the bubble answers to the right arrow now");
    assert_eq!((bubble.x, bubble.y), (300, 400), "the same box");
    assert_eq!(bubble.inject, BubbleInject::ArrowRight, "the real function");
    assert!(
        config.bubble_for_key(Key::Char('y')).is_none(),
        "the letter is free again"
    );
    assert!(config.validate().is_ok(), "the retarget validates");
    // The file spells the arrow word.
    let text = config.to_toml();
    assert!(text.contains("key = \"right\""), "{text}");
}

#[test]
fn retarget_arrow_refuses_the_taken_arrow_and_the_same_target() {
    // The default pad owns all four arrows: retargeting a letter
    // bubble onto a taken arrow refuses honestly, nothing moves.
    let mut config = Config::default_config();
    config
        .add_bubble(Bubble {
            key: Key::Char('y'),
            x: 300,
            y: 400,
            inject: BubbleInject::Pointer,
        })
        .expect("a free letter adds");
    let e = config
        .retarget_arrow(Key::Char('y'), Arrow::Up)
        .expect_err("the up arrow is the default pad's own key");
    assert!(
        e.to_string().contains("already bound"),
        "the refusal names the law: {e}"
    );
    assert!(
        config.bubble_for_key(Key::Char('y')).is_some(),
        "nothing moved"
    );
    // Retargeting a bubble onto its own arrow is the no-op refusal.
    let e = config
        .retarget_arrow(Key::Arrow(Arrow::Up), Arrow::Up)
        .expect_err("it is already that button");
    assert!(
        e.to_string().contains("already the"),
        "the refusal names itself: {e}"
    );
}

#[test]
fn the_path_security_law_holds() {
    // night-masterzen-4, the cosmostrix reference applied: the XDG
    // redirect must be absolute (a relative value would move the
    // config — and every drag-save's writes — wherever the CWD
    // points), the read is size-capped, a world-writable config is
    // a planted config, and the save is atomic (no temp strays, no
    // torn files, a planted symlink at the temp name never written
    // through).
    use crate::config::CONFIG_FILE_MAX_BYTES;
    use std::io::Write as _;

    // The XDG redirect: absolute honored (a safe lane), relative
    // refused.
    assert_eq!(
        super::path_for(Some("/home/owner/xdg-root"), Some("/home/owner"))
            .unwrap()
            .to_str()
            .unwrap(),
        "/home/owner/xdg-root/zenictra/zenictra.toml"
    );
    assert!(
        super::path_for(Some("relative/escape"), Some("/home/owner")).is_none(),
        "a relative XDG value moves the config with the CWD — refused"
    );

    let dir = std::env::temp_dir().join(format!("zt-sec-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("the fixture directory");
    let config = Config::parse(SAMPLE).expect("the sample parses");

    // The capped read: a file past the cap reads as unreadable (the
    // loader falls back to its own refusal lane, never an OOM).
    let big = dir.join("big.toml");
    let mut f = std::fs::File::create(&big).expect("the oversized fixture");
    let one_mb = vec![b'#'; CONFIG_FILE_MAX_BYTES as usize + 1];
    f.write_all(&one_mb).expect("the oversized fixture's bytes");
    drop(f);
    let read = Config::load_at(&big);
    assert!(
        read.is_err(),
        "an oversized config reads as unreadable — the cap holds"
    );

    // A world-writable config is a planted config: refused by name.
    let loose = dir.join("loose.toml");
    config.save_at(&loose).expect("the clean save");
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&loose, std::fs::Permissions::from_mode(0o666))
        .expect("the loose mode");
    let perms = std::fs::metadata(&loose).unwrap().permissions();
    assert_eq!(perms.mode() & 0o777, 0o666);
    assert!(
        Config::load_at(&loose).is_err(),
        "a group/world-writable config is refused"
    );

    // The atomic save: the content lands whole, no temp file
    // strays, and a second save overwrites through the rename (the
    // stale-temp retry lane).
    let target = dir.join("atomic.toml");
    config.save_at(&target).expect("the first atomic save");
    // The saved mode is EXPLICIT 0600, never the umask's accident
    // (round 1's CI catch: a umask-002 runner left the save
    // group-writable and the next load refused it as planted).
    {
        let prev = unsafe { libc::umask(0o000) };
        let loose_target = dir.join("umask-probe.toml");
        config
            .save_at(&loose_target)
            .expect("the save under a permissive umask");
        unsafe { libc::umask(prev) };
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&loose_target)
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600, "the save lands 0600 even under umask 000");
    }
    config.save_at(&target).expect("the second atomic save");
    let text = std::fs::read_to_string(&target).expect("the saved file");
    assert!(text.contains("[[bubbles]]"), "the content landed");
    let strays = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_name().to_string_lossy().contains(".tmp."))
        .count();
    assert_eq!(strays, 0, "an atomic save never strands its temp");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn the_shipped_example_parses_with_its_arrow_pad() {
    // night-masterzen-4, the owner's ask ("I keep looking for the
    // left, right, up, down arrow-key bubbles"): the shipped example
    // must parse AND carry the arrow pad visibly — four hold
    // bubbles, each holding its matching arrow key, plus the tap
    // pointer bubble. A broken example can never hide again.
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/zenictra.toml.example");
    let text = std::fs::read_to_string(path).expect("the shipped example exists");
    let config = Config::parse(&text).expect("the shipped example parses");
    assert_eq!(
        config.bubbles.len(),
        5,
        "the arrow square + the tap pointer"
    );
    let arrows: std::collections::BTreeSet<Key> = config
        .bubbles
        .iter()
        .filter(|b| b.inject.is_arrow())
        .map(|b| b.key)
        .collect();
    assert_eq!(
        arrows,
        [
            Key::Arrow(Arrow::Up),
            Key::Arrow(Arrow::Down),
            Key::Arrow(Arrow::Left),
            Key::Arrow(Arrow::Right),
        ]
        .into_iter()
        .collect(),
        "the four arrows are their own keys — the letters stay free"
    );
    // night-cybergym-3: an arrow-keyed bubble IS the arrow's button
    // — the icon and the function both real, the hold law riding.
}

// =============================================================================
// The bubble-edit lane's own laws (the deferred lanes gone live): the add,
// the remove, the load — the config's two lists never drift, the bands refuse.
// =============================================================================

#[test]
fn the_add_remove_and_load_lanes_hold_their_laws() {
    // The owner's ask: "user can add upto 50 key or delete upto 0".
    // The add refuses a taken key (every key maps to ONE bubble) and
    // the 50-key ceiling; the remove answers whether it removed; the
    // load swaps the whole layout under the same bands a parsed
    // file answers.
    let mut config = Config::parse(SAMPLE).expect("the sample parses");
    let count = config.bubbles.len();
    // The add: a free key lands.
    config
        .add_bubble(Bubble {
            key: Key::Char('z'),
            x: 300,
            y: 300,
            inject: BubbleInject::Pointer,
        })
        .expect("a free key adds");
    assert_eq!(config.bubbles.len(), count + 1);
    assert_eq!(config.slot_for_key(Key::Char('z')), Some(count));
    // The add: a taken key refuses, named.
    match config.add_bubble(Bubble {
        key: Key::Char('z'),
        x: 1,
        y: 1,
        inject: BubbleInject::Pointer,
    }) {
        Err(ConfigError::Validate(detail)) => {
            assert!(
                detail.contains("ONE bubble"),
                "the refusal names the law: {detail}"
            );
        }
        other => panic!("a taken key must refuse: {other:?}"),
    }
    // The add: the 50-key ceiling is the domain's own arithmetic
    // (night-cybergym-3) — the whole domain fills the list to
    // exactly the ceiling, and no key beyond it exists.
    let mut ceiling_probe = config.clone();
    for key in crate::keys::domain() {
        if ceiling_probe.slot_for_key(key).is_none() {
            ceiling_probe
                .add_bubble(Bubble {
                    key,
                    x: 0,
                    y: 0,
                    inject: BubbleInject::Pointer,
                })
                .expect("a free domain key adds on the way to the ceiling");
        }
    }
    // The remove: a present key answers true and leaves.
    assert!(ceiling_probe.remove_bubble(Key::Char('z')));
    assert!(
        !ceiling_probe.remove_bubble(Key::Char('z')),
        "the second remove answers honestly"
    );
    assert_eq!(ceiling_probe.slot_for_key(Key::Char('z')), None);
    // The load: a clean layout swaps wholesale.
    let loaded = vec![
        Bubble {
            key: Key::Char('w'),
            x: 10,
            y: 20,
            inject: BubbleInject::Pointer,
        },
        Bubble {
            key: Key::Char('s'),
            x: 30,
            y: 40,
            inject: BubbleInject::ArrowUp,
        },
    ];
    ceiling_probe
        .set_layout(loaded)
        .expect("a clean layout loads");
    assert_eq!(ceiling_probe.bubbles.len(), 2);
    assert_eq!(ceiling_probe.slot_for_key(Key::Char('w')), Some(0));
    // The load: a duplicate key refuses, the old layout stands.
    let duped = vec![
        Bubble {
            key: Key::Char('w'),
            x: 1,
            y: 1,
            inject: BubbleInject::Pointer,
        },
        Bubble {
            key: Key::Char('w'),
            x: 2,
            y: 2,
            inject: BubbleInject::Pointer,
        },
    ];
    match ceiling_probe.set_layout(duped) {
        Err(ConfigError::Validate(detail)) => {
            assert!(
                detail.contains("ONE bubble"),
                "the refusal names the law: {detail}"
            );
        }
        other => panic!("a duped layout must refuse: {other:?}"),
    }
    assert_eq!(
        ceiling_probe.bubbles.len(),
        2,
        "the refused load left the old layout"
    );
    // The load to zero bubbles is legal (the owner's "delete upto 0").
    ceiling_probe
        .set_layout(vec![])
        .expect("an empty layout loads");
    assert_eq!(ceiling_probe.bubbles.len(), 0);
}

#[test]
fn the_stray_toml_scan_names_every_collision_but_the_chosen_one() {
    // night-cybergym-3, the owner's ask: two tomls in the config
    // directory confused the owner once (the edits landing in the
    // file the player never reads). The scan is the warning's own
    // law: the chosen file NEVER appears, every other .toml does
    // (sorted, so the warning is stable), and non-toml neighbors
    // are none of the law's business.
    use super::stray_tomls_in;
    let dir = std::env::temp_dir().join(format!(
        "zenictra-stray-scan-{}-{}",
        std::process::id(),
        line!()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the scratch dir plants");
    let chosen = std::ffi::OsStr::new("zenictra.toml");
    // The quiet directory: the chosen file alone, plus a non-toml
    // neighbor and a directory wearing a .toml-shaped name — neither
    // is a stray.
    std::fs::write(dir.join("zenictra.toml"), b"").expect("chosen plants");
    std::fs::write(dir.join("notes.txt"), b"").expect("a txt plants");
    std::fs::create_dir_all(dir.join("backup.toml")).expect("a dir plants");
    assert!(
        stray_tomls_in(Some(&dir), Some(chosen)).is_empty(),
        "the quiet directory must not warn"
    );
    // The collision: two strays beside the chosen one, answered
    // sorted.
    std::fs::write(dir.join("example.toml"), b"").expect("stray one plants");
    std::fs::write(dir.join("zenictra-old.toml"), b"").expect("stray two plants");
    assert_eq!(
        stray_tomls_in(Some(&dir), Some(chosen)),
        vec!["example.toml".to_string(), "zenictra-old.toml".to_string()],
        "the scan names every toml but the chosen one, sorted"
    );
    // The unreadable and missing lanes answer empty (the warning
    // never refuses the run).
    assert!(stray_tomls_in(None, Some(chosen)).is_empty());
    let missing = dir.join("no-such-dir");
    assert!(stray_tomls_in(Some(&missing), Some(chosen)).is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_global_mirror_floor_equals_the_adc_truth_floor() {
    // night-cybergym-4: the `[global]` mirror and the `[zxq]` truth
    // carry ONE fade band — the two floors are pinned against each
    // other so they cannot drift (the keys/filter law's own
    // discipline, now the fade's too).
    assert_eq!(
        crate::config::MIN_OPACITY,
        crate::settings::OPACITY_FLOOR,
        "one knob, one floor — the mirror and the truth must agree"
    );
}
