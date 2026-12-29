// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The config lane's tests — the parser's law, the writer's shape,
//! and the validation bands, pinned exactly.

use super::*;
use crate::keys::{Arrow, Key};

/// The example file's exact text (assets/zenictra.toml.example
/// mirrors this shape; the test keeps its own copy so a broken
/// example cannot hide).
pub(super) const SAMPLE: &str = r##"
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
pub(super) fn the_console_place_parses_parks_and_persists() {
    // night-masterzen-3: the oQs-control console is movable chrome — its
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
pub(super) fn parses_the_full_sample() {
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
pub(super) fn round_trips_through_the_writer() {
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
pub(super) fn the_inject_lane_parses_and_round_trips() {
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
pub(super) fn the_inject_lane_refuses_unknown_spellings() {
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
pub(super) fn uppercase_keys_normalize_to_lowercase() {
    let config =
        Config::parse("[[bubbles]]\nkey = \"A\"\nx = 1\ny = 2\n").expect("uppercase parses");
    assert_eq!(config.bubbles[0].key, Key::Char('a'));
}

#[test]
pub(super) fn defaults_apply_when_global_is_missing() {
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
pub(super) fn a_missing_mode_line_is_the_clean_new_shape() {
    // night-cybergym-3: the mode field is retired — a row without
    // it is the CLEAN shape (no warning fuel, no behavior choice:
    // hold is the only behavior).
    let config = Config::parse("[[bubbles]]\nkey = \"a\"\nx = 1\ny = 2\n").expect("parses");
    assert_eq!(config.retired_mode_lines, 0);
}

#[test]
pub(super) fn integer_in_a_float_field_is_accepted() {
    let config = Config::parse("[global]\nopacity = 1\n[[bubbles]]\nkey = \"a\"\nx = 1\ny = 2\n")
        .expect("opacity = 1 parses as 1.0");
    assert_eq!(config.global.opacity, 1.0);
}

#[test]
pub(super) fn comments_outside_strings_are_ignored() {
    let config = Config::parse(
        "# top note\n[global] # table note\nopacity = 0.5 # half\n\
         [[bubbles]]\nkey = \"a\" # the letter\nx = 3\ny = 4\n",
    )
    .expect("comments parse");
    assert_eq!(config.global.opacity, 0.5);
    assert_eq!(config.bubbles[0].x, 3);
}

#[test]
pub(super) fn hash_inside_a_string_is_data() {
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
pub(super) fn parse_errors_name_the_line() {
    let bad = "[global]\nopacity = 0.5\nnonsense\n";
    let e = Config::parse(bad).expect_err("the stray word refuses");
    match e {
        ConfigError::Parse { line, .. } => assert_eq!(line, 3),
        other => panic!("expected a parse error, got {other:?}"),
    }
}

#[test]
pub(super) fn unknown_global_field_refuses() {
    let e = Config::parse("[global]\nvelocity = 10\n[[bubbles]]\nkey = \"a\"\nx = 1\ny = 2\n")
        .expect_err("velocity is not a field");
    assert!(matches!(e, ConfigError::Parse { line: 2, .. }), "got {e}");
}

#[test]
pub(super) fn unknown_table_refuses() {
    let e = Config::parse("[server]\nport = 1\n").expect_err("a server table is not ours");
    assert!(matches!(e, ConfigError::Parse { line: 1, .. }), "got {e}");
}

#[test]
pub(super) fn assignment_before_any_header_refuses() {
    let e = Config::parse("opacity = 0.5\n").expect_err("orphan assignment");
    assert!(matches!(e, ConfigError::Parse { line: 1, .. }), "got {e}");
}

#[test]
pub(super) fn bubble_without_key_refuses() {
    let e = Config::parse("[[bubbles]]\nx = 1\ny = 2\n").expect_err("keyless bubble");
    assert!(matches!(e, ConfigError::Parse { line: 3, .. }), "got {e}");
}

#[test]
pub(super) fn bubble_without_position_refuses() {
    let e = Config::parse("[[bubbles]]\nkey = \"a\"\nx = 1\n").expect_err("y-less bubble");
    assert!(matches!(e, ConfigError::Parse { line: 3, .. }), "got {e}");
}

#[test]
pub(super) fn duplicate_keys_refuse() {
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
pub(super) fn more_than_one_hundred_bubbles_refuse() {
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
pub(super) fn the_fifty_domain_keys_validate_at_the_ceiling() {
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
pub(super) fn size_px_out_of_band_refuses() {
    for bad in [11, 65] {
        let e = Config::parse(&format!("[global]\nsize_px = {bad}\n")).and_then(|c| c.validate());
        assert!(
            matches!(e, Err(ConfigError::Validate(ref t)) if t.contains("size_px")),
            "size {bad} must refuse"
        );
    }
}

#[test]
pub(super) fn opacity_out_of_band_refuses() {
    for bad in ["0.05", "1.5"] {
        let e = Config::parse(&format!("[global]\nopacity = {bad}\n")).and_then(|c| c.validate());
        assert!(
            matches!(e, Err(ConfigError::Validate(ref t)) if t.contains("opacity")),
            "opacity {bad} must refuse"
        );
    }
}

#[test]
pub(super) fn opacity_floor_is_inclusive() {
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
pub(super) fn bad_color_refuses() {
    for bad in ["a855f7", "#a85", "#a855f", "purple"] {
        let e = Config::parse(&format!("[global]\ngradient_start = \"{bad}\"\n"));
        assert!(e.is_err(), "color {bad} must refuse");
    }
}

#[test]
pub(super) fn a_retired_mode_line_is_accepted_in_any_spelling() {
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
pub(super) fn the_key_domain_parses_and_the_owner_refusals_stay_refused() {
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
pub(super) fn negative_coordinates_refuse() {
    let e = Config::parse("[[bubbles]]\nkey = \"a\"\nx = -5\ny = 2\n").expect_err("a negative x");
    match e {
        ConfigError::Validate(text) => {
            assert!(text.contains(">= 0"), "the refusal names the band: {text}")
        }
        other => panic!("expected a validation error, got {other:?}"),
    }
}

#[test]
pub(super) fn empty_bubble_list_refuses() {
    let e = Config::parse("[global]\nopacity = 0.5\n").expect_err("no bubbles");
    match e {
        ConfigError::Validate(text) => {
            assert!(text.contains("no [[bubbles]]"), "got {text}")
        }
        other => panic!("expected a validation error, got {other:?}"),
    }
}

#[test]
pub(super) fn lookups_and_set_position_work() {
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
pub(super) fn the_bubble_ceiling_is_the_domain_size() {
    // night-cybergym-3: the two laws are one — the 50-bubble
    // ceiling is exactly the 50-key domain's size.
    assert_eq!(
        MAX_BUBBLES,
        crate::keys::DOMAIN_SIZE,
        "the bubble ceiling is the domain size"
    );
    assert_eq!(crate::keys::domain().len(), MAX_BUBBLES);
}
