// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The config lane's tests, part three (night-cybermaster-5): the
//! adaptive canvas made real — the default pad's proportion and
//! reach on every canvas, the live output's canvas verdict, and the
//! pristine layout's law.

use super::*;
use crate::keys::{Arrow, Key};
#[test]
fn the_default_pad_spaces_by_proportion_and_stays_whole_on_every_canvas() {
    // night-cybermaster-5, the adaptive canvas made real: the pad
    // `default_config_for` spaces for a canvas is the default's
    // own, scaled by the canvas over the base — byte-identical on
    // the base — and every bubble stands WHOLE on screen whatever
    // the canvas, at the largest button the size lane allows (64
    // px): a first-run bubble is reachable on every panel.
    let base = Config::default_config();
    assert_eq!(
        Config::default_config_for(crate::settings::DEFAULT_CANVAS).bubbles,
        base.bubbles,
        "the base canvas plants the default byte for byte"
    );
    for (w, h) in [
        (640, 480),
        (1280, 720),
        (1920, 1080),
        (2560, 1440),
        (3840, 2160),
    ] {
        let spaced = Config::default_config_for((w, h));
        assert_eq!(spaced.bubbles.len(), base.bubbles.len());
        for (bubble, own) in spaced.bubbles.iter().zip(&base.bubbles) {
            assert_eq!(bubble.key, own.key);
            let want_x = f64::from(own.x) * f64::from(w) / 1920.0;
            let want_y = f64::from(own.y) * f64::from(h) / 1200.0;
            let dx = (f64::from(bubble.x) - want_x).abs();
            let dy = (f64::from(bubble.y) - want_y).abs();
            assert!(
                dx <= 1.0 && dy <= 1.0,
                "proportional at {w}x{h}: {bubble:?}"
            );
            assert!(
                bubble.x >= 0
                    && bubble.y >= 0
                    && bubble.x + 64 <= w as i32
                    && bubble.y + 64 <= h as i32,
                "whole on screen at {w}x{h}: {bubble:?}"
            );
        }
    }
}

#[test]
fn the_live_output_names_a_canvas_by_the_one_grammar() {
    // night-cybermaster-5: the compositor's output is a canvas exactly
    // when the canvas grammar says so — a silent seat (0x0, a negative
    // configure) names none, the floor (640x480) names one.
    assert_eq!(Config::canvas_for_output(0, 0), None);
    assert_eq!(Config::canvas_for_output(-1, -1), None);
    assert_eq!(Config::canvas_for_output(639, 480), None);
    assert_eq!(Config::canvas_for_output(1280, 720), Some((1280, 720)));
}

#[test]
fn a_pristine_layout_follows_another_canvas_and_never_the_owner_s() {
    // night-cybermaster-5, the pristine pad's verdicts: the planted
    // pad takes another canvas's spacing on the first ask and
    // nothing on the base; one bubble the owner moved (a drag, a
    // rebind, a carry) ends the pad's pristine state for good —
    // the owner's arrangement never re-scales.
    let mut config = Config::default_config();
    assert!(config.layout_is_pristine());
    assert!(
        config
            .pristine_for(crate::settings::DEFAULT_CANVAS)
            .is_none()
    );
    let spaced = config
        .pristine_for((1280, 720))
        .expect("the pristine pad follows");
    assert_eq!(
        spaced.bubbles,
        Config::default_config_for((1280, 720)).bubbles
    );
    assert!(
        config.set_position(Key::Arrow(Arrow::Up), 121, 560),
        "the move lands"
    );
    assert!(
        !config.layout_is_pristine(),
        "a moved bubble ends the pristine state"
    );
    assert!(
        config.pristine_for((1280, 720)).is_none(),
        "the owner's arrangement never re-scales"
    );
}

/// night-cybermaster-6, the LTS close's second read: the one-spelling
/// law. The writer spells each key a single time; the old lane let a
/// repeated line win silently as "the last one".
#[test]
fn a_repeated_key_refuses_in_bubbles_and_global() {
    let dup = |text: &str, detail: &str| match Config::parse(text) {
        Err(ConfigError::Parse {
            line,
            detail: found,
        }) => {
            assert_eq!(found, detail);
            assert!(line > 0, "the refusal names its line");
        }
        other => panic!("{detail}: expected a parse refusal, got {other:?}"),
    };
    dup(
        "[[bubbles]]\nkey = \"a\"\nx = 1\nx = 2\ny = 1\n",
        "duplicate `x` — a [[bubbles]] entry names it once; delete the extra line",
    );
    dup(
        "[[bubbles]]\nkey = \"up\"\nx = 1\ny = 1\ninject = \"up\"\ninject = \"down\"\n",
        "duplicate `inject` — a [[bubbles]] entry names it once; delete the extra line",
    );
    dup(
        "[global]\nconsole_x = 1\nconsole_x = 2\nconsole_y = 2\n",
        "duplicate `console_x` — [global] parks it once; delete the extra line",
    );
    dup(
        "[global]\nconsole_x = 1\nconsole_y = 2\n[global]\n",
        "a second [global] table — the file names it once; delete the repeated header",
    );
    // The legal shapes still load.
    Config::parse("[[bubbles]]\nkey = \"a\"\nx = 1\ny = 1\n").expect("one spelling each loads");
    Config::parse(
        "[global]\nconsole_x = 1\nconsole_y = 2\n[[bubbles]]\nkey = \"a\"\nx = 1\ny = 1\n",
    )
    .expect("a parked pair loads");
}

/// night-cybermaster-6, the LTS close's second read: the retired
/// presets table refuses in the bubble codec too (this codec reads the
/// file first), and the unknown-table messages name the live tables
/// alone — never the retired one, never a run of stray spaces.
#[test]
fn the_retired_table_refuses_in_the_bubble_codec_and_the_table_lists_are_live() {
    let dup = |text: &str, detail: &str| match Config::parse(text) {
        Err(ConfigError::Parse {
            line,
            detail: found,
        }) => {
            assert_eq!(found, detail);
            assert!(line > 0, "the refusal names its line");
        }
        other => panic!("{detail}: expected a parse refusal, got {other:?}"),
    };
    let retired = "`[[canvases]]` is retired — the canvas pills are gone (night-cybermaster-5); the active canvas is `canvas` in [zxq]; delete the table";
    dup(
        "[[bubbles]]\nkey = \"a\"\nx = 1\ny = 1\n[[canvases]]\nw = 1920\n",
        retired,
    );
    dup(
        "[[bubbles]]\nkey = \"a\"\nx = 1\ny = 1\n[[foo]]\n",
        "`[[foo]]` — the only array-of-tables this file names are [[bubbles]], [[colors]], [[sessions]]",
    );
    dup(
        "[[bubbles]]\nkey = \"a\"\nx = 1\ny = 1\n[foo]\n",
        "`[foo]` — the only tables this file names are [global] and [zxq]",
    );
}
