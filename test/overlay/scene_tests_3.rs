// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The scene lane's tests, part three of six: the sheet's cell estate - the grab offset and click center, the style bands and the owner's seven words, the engine mark, the steppers, the color swatches, the session pills, the canvas floor, the menu stack, the free-key walk, the spin budgets, the style store, the keyboard grammar and form, and the commit law.

//! A pure move at the #[test] boundaries (night-cybercryo-8, the 600-LOC law): every test byte-identical, the wiring in scene.rs names the six parts.

use super::testkit::{bubble, window_view};
use super::*;
use crate::keys::Key;
use crate::settings::AdcEngine;
#[test]
fn the_grab_offset_law() {
    // The bubble is held where it was pressed: the offset is the
    // pointer minus the bubble's top-left, signed either way.
    assert_eq!(grab_offset(324, 244, 300, 220), (24, 24));
    assert_eq!(grab_offset(301, 221, 300, 220), (1, 1));
    assert_eq!(grab_offset(700, 460, 724, 484), (-24, -24));
    // The attach never moves the bubble: with the press position and
    // its own offset the carried position IS the bubble's home.
    assert_eq!(carry_pos(324, 244, 24, 24, 1280, 720, 48), (300, 220));
    // A 100 px move of the pointer moves the bubble by exactly 100 px.
    assert_eq!(carry_pos(424, 344, 24, 24, 1280, 720, 48), (400, 320));
    // Clamped at the output's edges.
    assert_eq!(carry_pos(10, 10, 24, 24, 1280, 720, 48), (0, 0));
    assert_eq!(carry_pos(1279, 719, 24, 24, 1280, 720, 48), (1232, 672));
}

#[test]
fn the_click_center_law() {
    // The injection's aim point is the bubble's CENTER, not its
    // corner — the owner aims with the visible circle.
    assert_eq!(click_center(300, 400, 48), (324, 424));
    assert_eq!(click_center(0, 0, 12), (6, 6));
    assert_eq!(click_center(700, 300, 48), (724, 324));
    // Odd sizes: integer center, always inside the box.
    let (cx, cy) = click_center(0, 0, 13);
    assert_eq!((cx, cy), (6, 6));
    assert!(cx < 13 && cy < 13);
}

#[test]
fn the_style_carries_the_config_bands() {
    // The scene style is the config's global table, verbatim.
    let config = Config::parse(
        "[global]\nopacity = 0.5\ngradient_start = \"#ff0000\"\ngradient_end = \
         \"#0000ff\"\nsize_px = 24\n\n[[bubbles]]\nkey = \"z\"\nx = 3\ny = 4\nmode = \
         \"tap\"\n",
    )
    .expect("parses");
    let s = SceneStyle {
        shape: crate::settings::AdcStyle::Circle,
        gradient_start: config.global.gradient_start,
        gradient_end: config.global.gradient_end,
        opacity: config.global.opacity,
        size: config.global.size_px,
        edit_mode: false,
    };
    assert_eq!(s.size, 24);
    assert_eq!(s.opacity, 0.5);
    assert_eq!(s.gradient_start.r, 0xFF);
    assert_eq!(s.gradient_end.b, 0xFF);
}

#[test]
fn the_style_cells_carry_the_owners_seven_words() {
    // night-masterzen-3, the owner's engrave: the style lane names
    // the SEVEN shapes in the owner's own words — orion (the
    // four-point star) and box (the plain square) join the five.
    // The ACTIVE one wears the owner's [active] notation.
    let mut view = window_view();
    view.style = crate::settings::AdcStyle::Orion;
    let (_, _, cells, labels) = window_surface_centered(&view, 1920, 1200);
    let words: Vec<&str> = cells
        .iter()
        .filter(|c| matches!(c.action, SheetAction::SetStyle(_)))
        .map(|c| c.word.as_str())
        .collect();
    assert_eq!(
        words,
        [
            "hexagon",
            "octagon",
            "circle",
            "orion [active]",
            "rounded-square",
            "oQs",
            "box",
        ],
        "the seven styles, the owner's own display words"
    );
    assert!(
        labels.iter().any(|l| l.word == "button-style: orion"),
        "the style label carries the live value"
    );
    // The file spelling rides its own law (the settings store): the
    // display words parse too (the aliases), the file words stay
    // the canonical five plus the two new.
    for (word, style) in [
        ("hexagon", crate::settings::AdcStyle::Hexagon),
        ("rounded-square", crate::settings::AdcStyle::Rounded),
        ("oQs", crate::settings::AdcStyle::OQs),
        ("cut-corner-square", crate::settings::AdcStyle::OQs),
        ("orion", crate::settings::AdcStyle::Orion),
        ("box", crate::settings::AdcStyle::Box),
    ] {
        assert_eq!(
            crate::settings::AdcStyle::parse(word),
            Ok(style),
            "the display word parses"
        );
    }
}

#[test]
fn the_engine_cells_carry_the_active_mark() {
    // The oxyzenQ-77ADC lane: the three profiles, the
    // active one wearing [active] — the picker the owner asked for,
    // verbatim ("adaptive, low-latency, balance — mark it so it is
    // simple: it is already in use").
    let mut view = window_view();
    view.engine = AdcEngine::LowLatency;
    let (_, _, cells, labels) = window_surface_centered(&view, 1920, 1200);
    let words: Vec<&str> = cells
        .iter()
        .filter(|c| matches!(c.action, SheetAction::SetEngine(_)))
        .map(|c| c.word.as_str())
        .collect();
    assert_eq!(words, ["adaptive", "low-latency [active]", "balance"]);
    assert!(
        labels
            .iter()
            .any(|l| l.word == "oxyzenQ-77ADC engine: low-latency"),
        "the oxyzenQ-77ADC label carries the live profile"
    );
}

#[test]
fn the_steppers_carry_their_operators() {
    // The size lane: size+ size- (the owner's own words), four
    // pixels a click, the label carrying the live count. The fade
    // lane the same, a tenth a click.
    let (_, _, cells, labels) = window_surface_centered(&window_view(), 1920, 1200);
    let size_words: Vec<&str> = cells
        .iter()
        .filter(|c| matches!(c.action, SheetAction::SizeStep(_)))
        .map(|c| c.word.as_str())
        .collect();
    assert_eq!(
        size_words,
        ["size+", "size-"],
        "the owner's own stepper words"
    );
    let fade_words: Vec<&str> = cells
        .iter()
        .filter(|c| matches!(c.action, SheetAction::FadeStep(_)))
        .map(|c| c.word.as_str())
        .collect();
    assert_eq!(fade_words, ["fade+", "fade-"]);
    assert!(labels.iter().any(|l| l.word == "button-fade: 1.0"));
}

#[test]
fn the_color_cells_paint_their_swatches() {
    // The color lane: the saved slots as SWATCH cells (the fill is
    // the color itself, the active one carrying the [active] mark
    // as ink), the typed strip's door, and the slot-freeing
    // remove-colors with its dim law (the last slot stays).
    let (_, _, cells, _) = window_surface_centered(&window_view(), 1920, 1200);
    // night-cybercryo-2: the color lane carries the ACTIVE DOT (a
    // fill cell whose fill is the live color) plus one swatch per
    // saved slot — the active one wearing [active], the dot and
    // the active swatch carrying the same purple.
    let fills: Vec<&SheetCell> = cells.iter().filter(|c| c.fill.is_some()).collect();
    assert_eq!(fills.len(), 3, "the dot plus one cell per saved slot");
    let dot = cells
        .iter()
        .find(|c| c.action == SheetAction::CycleColor)
        .expect("the color dot rides the row");
    assert_eq!(
        dot.fill,
        Some(window_view().color),
        "the dot's fill IS the live color"
    );
    let active = fills
        .iter()
        .find(|c| c.word == "[active]")
        .expect("the active swatch carries the owner's mark");
    assert_eq!(active.rect.2, SHEET_SWATCH_W, "the swatch cell's own width");
    assert!(
        cells
            .iter()
            .any(|c| c.word == "add-colors" && c.action == SheetAction::AddColors),
        "the color lane's save verb rides the row"
    );
    assert!(
        cells
            .iter()
            .any(|c| c.word == "del-colors" && c.action == SheetAction::DropColor),
        "the del-colors verb rides the row (the owner's rename)"
    );
    let mut lone = window_view();
    lone.colors.truncate(1);
    let (_, _, cells, _) = window_surface_centered(&lone, 1920, 1200);
    let drop = cells
        .iter()
        .find(|c| c.word == "del-colors")
        .expect("the del-colors cell");
    assert!(drop.dimmed, "the last slot never drops (the dim names it)");
}

#[test]
fn the_session_pills_carry_the_active_mark() {
    // The session lane: one pill per named session, the active one
    // wearing [active], a click loads it; the del row frees the
    // active one (the dim law: no active session, no delete).
    let mut view = window_view();
    view.sessions = vec!["my pubg setup 1".to_string(), "my cod setup".to_string()];
    view.active_session = Some("my cod setup".to_string());
    let (_, _, cells, labels) = window_surface_centered(&view, 1920, 1200);
    let session_words: Vec<&str> = cells
        .iter()
        .filter(|c| matches!(c.action, SheetAction::LoadSession(_)))
        .map(|c| c.word.as_str())
        .collect();
    assert_eq!(
        session_words,
        ["my pubg setup 1", "my cod setup [active]"],
        "the named sessions, the active mark"
    );
    assert!(
        labels.iter().any(|l| l.word == "session: my cod setup"),
        "the session label carries the active name"
    );
    // No active session: the del row dims, the label says live.
    let mut live = view.clone();
    live.active_session = None;
    let (_, _, cells, labels) = window_surface_centered(&live, 1920, 1200);
    let del = cells
        .iter()
        .find(|c| c.word == "del-session")
        .expect("the del-session cell");
    assert!(del.dimmed, "no active session: the del dims");
    assert!(
        labels.iter().any(|l| l.word == "session: live"),
        "the label names the live setup"
    );
}

#[test]
fn the_canvas_cells_and_their_floor_law() {
    // The canvas lane (night-cybergym-4, the adaptive law): the
    // LIVE output names itself in the label (the machine's own
    // truth, read from the compositor — never a stored guess),
    // the presets ride as pills with [active] on the active one,
    // and the add-custom/del-custom cells are GONE: zenictra is
    // dynamic and aware of the OS's own condition (a 4K/8K gaming
    // panel is the same truth, the kernel the only limit), so a
    // curated preset list needs no adoption buttons. The preset
    // table is the file's own lane (hand edits while zenictra is
    // off).
    let mut view = window_view();
    view.canvases = vec![crate::settings::DEFAULT_CANVAS, (2560, 1600)];
    view.canvas = (2560, 1600);
    let (_, _, cells, labels) = window_surface_centered(&view, 1920, 1200);
    assert!(
        labels
            .iter()
            .any(|l| l.word == "canvas-screen-autodetect: 1920x1200"),
        "the label names the LIVE output, not the preset"
    );
    let canvas_words: Vec<&str> = cells
        .iter()
        .filter(|c| matches!(c.action, SheetAction::SetCanvas(_)))
        .map(|c| c.word.as_str())
        .collect();
    assert_eq!(canvas_words, ["1920x1200", "2560x1600 [active]"]);
    // The retirement: no adoption cell, no drop cell — the canvas
    // rows carry preset pills only.
    assert!(
        !cells
            .iter()
            .any(|c| c.word == "add-custom" || c.word == "del-custom"),
        "the adoption cells are retired"
    );
}

#[test]
fn the_menu_stack_law_holds() {
    // The stack's own law (night-masterzen-3): closed paints
    // nothing, the WINDOW is the one surface (its own panel, never
    // a pill stack — pills() stays empty so no paint path mistakes
    // it), the strips are the entry lanes, and the open flag
    // follows the open states.
    assert_eq!(MenuState::Closed.pills().len(), 0);
    assert_eq!(MenuState::Window.pills().len(), 0);
    assert!(!MenuState::Closed.is_open());
    assert!(MenuState::Window.is_open());
    // night-cybercryo-2: the typed-entry strips retired whole — the
    // window's own keyboard rides inside the panel, and no state
    // paints a strip anymore (the flag stays for the region law).
    assert!(!MenuState::Window.is_strip());
    assert!(!MenuState::Closed.is_strip());
}

#[test]
fn the_next_free_key_walks_the_key_domain() {
    // The add lane's key law: the next free letter is the first of
    // night-cybergym-3: the domain walk — a..z first, the digits,
    // the symbols, the arrows; a full domain refuses (the add dims
    // — the 50-key domain is the real ceiling and the count law's
    // own arithmetic).
    assert_eq!(next_free_key(&[]), Some(Key::Char('a')));
    let bubbles: Vec<crate::config::Bubble> = ('a'..='e')
        .map(|k| bubble(Key::Char(k), 100, 100))
        .collect();
    assert_eq!(next_free_key(&bubbles), Some(Key::Char('f')));
    let letters: Vec<crate::config::Bubble> = ('a'..='z')
        .map(|k| bubble(Key::Char(k), 100, 100))
        .collect();
    assert_eq!(
        next_free_key(&letters),
        Some(Key::Char('1')),
        "the digits follow the letters"
    );
    let digits: Vec<crate::config::Bubble> = "1234567890"
        .chars()
        .map(|k| bubble(Key::Char(k), 100, 100))
        .collect();
    let mut so_far = letters;
    so_far.extend(digits);
    assert_eq!(next_free_key(&so_far), Some(Key::Char('-')));
    let full: Vec<crate::config::Bubble> = crate::keys::domain()
        .into_iter()
        .map(|k| bubble(k, 100, 100))
        .collect();
    assert_eq!(next_free_key(&full), None, "the domain exhausted");
}

#[test]
fn the_adc_engine_spin_profiles_answer_their_budgets() {
    // oxyzenQ-77ADC (night-masterzen-2): the three named profiles and
    // their spin budgets — adaptive the shipped 200 µs law, the
    // low-latency posture 600, the balance posture 120. The row is
    // three pills, one per profile; nothing cycles them
    // (night-depth-cleanup cut the unused cycle).
    use crate::settings::AdcEngine;
    assert_eq!(AdcEngine::Adaptive.spin_us(), 200);
    assert_eq!(AdcEngine::LowLatency.spin_us(), 600);
    assert_eq!(AdcEngine::Balance.spin_us(), 120);
    // The live knob: the default is the adaptive law (the battery's
    // pin), and the set lane changes it. The whole window holds the
    // test-wide guard (night-cybergym-2): the engine instruments in
    // inject_tests mutate the same global in their own threads.
    let _guard = crate::inject::spin_tail_guard().lock().unwrap();
    assert_eq!(crate::inject::spin_tail_ns(), 200_000);
    crate::inject::set_spin_tail_ns(600_000);
    assert_eq!(crate::inject::spin_tail_ns(), 600_000);
    crate::inject::set_spin_tail_ns(200_000);
}

#[test]
fn the_style_store_pins_the_seven_in_order() {
    // The style row is seven pills, one per shape — the pills paint
    // from the ALL store, so the declaration order is a law of its
    // own, and each spelling round-trips through the parser.
    // (night-depth-cleanup: the cycle helper is gone — no row of
    // the window cycles, the pills are one per shape.)
    use crate::settings::AdcStyle;
    assert_eq!(
        AdcStyle::ALL,
        [
            AdcStyle::Hexagon,
            AdcStyle::Circle,
            AdcStyle::Rounded,
            AdcStyle::Octagon,
            AdcStyle::OQs,
            AdcStyle::Orion,
            AdcStyle::Box,
        ]
    );
    for shape in AdcStyle::ALL {
        assert_eq!(AdcStyle::parse(shape.as_str()), Ok(shape));
    }
}

// =============================================================================
// The deferred lanes, gone live (the compactness round's continuation): the
// typed-entry strip, the commit's pure law, the add lane's placement.
// =============================================================================

#[test]
fn the_keyboard_cells_carry_the_strict_grammar() {
    // night-cybercryo-2, the owner's filter law: the keys and
    // session lanes carry the full domain grammar (a..z, the
    // digits, the ten no-shift symbols — and NO space since
    // night-kafein-1, the owner's "total remove support key
    // space"), the color lane carries the hex grammar (#, a-f,
    // 0-9) — and a "$" (or any shift-row glyph) lands in NO lane's
    // buffer: the grid IS the grammar, nothing a cell does not
    // carry can enter.
    let (keys_cells, keys_cap) = kbd_cells_and_cap(KbdLane::Keys);
    // night-cybercryo-21: ten digits (the old table's stray second
    // zero retired); the four arrows ride the grid as their own
    // word cells, outside the char grammar.
    assert_eq!(
        keys_cells.len(),
        26 + 10 + 10,
        "letters, digits, symbols — no space cell"
    );
    assert!(keys_cells.contains(&'a') && keys_cells.contains(&'z'));
    assert!(keys_cells.contains(&'-') && keys_cells.contains(&'/'));
    assert!(
        !keys_cells.contains(&' '),
        "the space cell is retired (night-kafein-1)"
    );
    assert_eq!(keys_cap, EDIT_BUFFER_CAP);
    let (session_cells, session_cap) = kbd_cells_and_cap(KbdLane::Session);
    assert_eq!(
        session_cells, keys_cells,
        "the session lane rides the same grammar"
    );
    assert_eq!(session_cap, crate::settings::SESSION_NAME_MAX);
    let (color_cells, color_cap) = kbd_cells_and_cap(KbdLane::Color);
    assert_eq!(color_cells.len(), 1 + 6 + 10, "# plus a-f plus the digits");
    assert!(
        color_cells.contains(&'#') && color_cells.contains(&'f') && !color_cells.contains(&'g')
    );
    assert_eq!(color_cap, 7, "#rrggbb is the color's whole word");
    // The strict gate: a glyph no lane carries never lands.
    for stray in ['$', '%', '^', '&', '*', '(', ')', '"', 'A', 'Z'] {
        let mut form = KbdForm::new(KbdLane::Keys);
        form.press(stray);
        assert!(
            form.buffer.is_empty(),
            "the stray {stray:?} never enters the buffer"
        );
    }
}

#[test]
fn the_keyboard_form_answers_presses_under_its_cap() {
    // The form never crashes on input (the owner's law): presses
    // land under the lane's cap, the del empties whole, a stale
    // refusal clears on the next press, the arrow words land whole.
    let mut form = KbdForm::new(KbdLane::Keys);
    for ch in ['a', 'b'] {
        form.press(ch);
    }
    assert_eq!(form.buffer, "ab");
    form.press('c');
    assert_eq!(form.buffer, "abc");
    form.clear();
    assert!(form.buffer.is_empty(), "the del empties whole");
    let mut color = KbdForm::new(KbdLane::Color);
    for ch in ['#', 'a', '8', '5', '5', 'f', '7'] {
        color.press(ch);
    }
    assert_eq!(color.buffer, "#a855f7");
    color.press('f');
    assert_eq!(
        color.buffer, "#a855f7",
        "the cap holds at seven — an eighth char is the no-op the cap names"
    );
}

#[test]
fn the_commit_law_judges_the_owners_own_examples() {
    // The owner's contract, carried (night-cybercryo-2): "#ffff" is
    // a REFUSAL on the debug row ("wrong format colors" — no
    // crash), "#a1b2c3" applies realtime and saves a slot, the
    // duplicate refuses ("duplicate colors" — the owner's new law),
    // and a full palette names the slot law while the color still
    // applies.
    let purple = crate::config::Rgb::parse("#a855f7").unwrap();
    let colors = vec![purple];
    match color_commit_judge("#ffff", &colors) {
        ColorVerdict::Refuse(word) => assert_eq!(word, verdicts::WRONG_FORMAT),
        other => panic!("#ffff must refuse, not commit: {other:?}"),
    }
    match color_commit_judge("a1b2c3", &colors) {
        ColorVerdict::Refuse(word) => assert_eq!(word, verdicts::WRONG_FORMAT),
        other => panic!("a bare hex string must refuse (the # is the contract): {other:?}"),
    }
    match color_commit_judge("#a1b2c3", &colors) {
        ColorVerdict::Apply {
            color,
            push_slot,
            refusal,
        } => {
            assert_eq!(color, crate::config::Rgb::parse("#a1b2c3").unwrap());
            assert!(push_slot, "a new color saves a slot while there is room");
            assert_eq!(refusal, None, "a clean commit resolves the form");
        }
        other => panic!("#a1b2c3 must commit: {other:?}"),
    }
    // The owner's duplicate law (night-cybercryo-2): the debug row
    // says "duplicate colors" — the re-apply lane retired with the
    // del-colors verb owning the cleanup.
    match color_commit_judge("#a855f7", &colors) {
        ColorVerdict::Refuse(word) => {
            assert_eq!(word, verdicts::DUPLICATE_COLOR, "the owner's own word")
        }
        other => panic!("a saved duplicate must refuse now: {other:?}"),
    }
    // The fifty-slot law (night-cybercryo-21; ten before): a full palette still applies a NEW color
    // (realtime), and the verdict names the slot law.
    let mut full_colors = vec![purple; crate::settings::COLOR_SLOTS_MAX];
    full_colors[9] = crate::config::Rgb::parse("#010203").unwrap();
    match color_commit_judge("#010204", &full_colors) {
        ColorVerdict::Apply {
            color,
            push_slot,
            refusal,
        } => {
            assert_eq!(color, crate::config::Rgb::parse("#010204").unwrap());
            assert!(!push_slot, "the law refuses the slot past the cap");
            assert_eq!(refusal, Some(verdicts::SLOTS_FULL));
        }
        other => panic!("a full palette still applies realtime: {other:?}"),
    }
    // The name laws: the band, the all-spaces refusal, the owner's
    // own examples, the duplicate law (night-cybercryo-2: a
    // same-named session REFUSES — "duplicate name session found"),
    // and the slot ceiling.
    match session_commit_judge("   ", &[]) {
        SessionVerdict::Refuse(word) => assert_eq!(word, verdicts::NAME_BAND),
        other => panic!("an all-spaces name must refuse: {other:?}"),
    }
    let long = "x".repeat(crate::settings::SESSION_NAME_MAX + 1);
    match session_commit_judge(&long, &[]) {
        SessionVerdict::Refuse(word) => assert_eq!(word, verdicts::NAME_BAND),
        other => panic!("a 25-char name must refuse: {other:?}"),
    }
    match session_commit_judge("my pubg setup 1", &[]) {
        SessionVerdict::Save { name } => {
            assert_eq!(
                name, "my pubg setup 1",
                "the owner's own example name commits"
            )
        }
        other => panic!("'my pubg setup 1' must save: {other:?}"),
    }
    let full: Vec<crate::settings::Session> = (0..crate::settings::SESSION_SLOTS_MAX)
        .map(|i| crate::settings::Session {
            name: format!("setup {i}"),
            layout: vec![],
            theme: None,
            style: None,
            engine: None,
            opening: None,
            motion: None,
        })
        .collect();
    match session_commit_judge("my cod setup", &full) {
        SessionVerdict::Refuse(word) => assert_eq!(word, verdicts::SESSIONS_FULL),
        other => panic!("a fifty-first session must refuse: {other:?}"),
    }
    // The duplicate law: "setup 3" is taken — the owner's own word
    // refuses it (the re-save lane retired with del-session).
    match session_commit_judge("setup 3", &full) {
        SessionVerdict::Refuse(word) => {
            assert_eq!(word, verdicts::DUPLICATE_SESSION, "the owner's own word")
        }
        other => panic!("a same-named save must refuse now: {other:?}"),
    }
}

#[test]
fn the_add_lanes_placement_cascades_from_the_center() {
    // The add lane's placement: the output's center when it is
    // free, one step down-right past a collision, clamped at the
    // edges — the owner drags it home.
    let size = 48;
    let empty: Vec<crate::config::Bubble> = Vec::new();
    assert_eq!(spawn_position(&empty, 1280, 720, size), (616, 336));
    let center = bubble(Key::Char('a'), 616, 336);
    let (x, y) = spawn_position(&[center], 1280, 720, size);
    assert_eq!(
        (x, y),
        (672, 392),
        "one step (size + 8) past the parked bubble"
    );
    let taken: Vec<crate::config::Bubble> = (0..6)
        .map(|i| bubble(Key::Char('a'), 616 + i * 56, 336 + i * 56))
        .collect();
    let (x, y) = spawn_position(&taken, 1280, 720, size);
    assert_eq!(
        (x, y),
        (952, 672),
        "the cascade walks the diagonal to the clamp's edge"
    );
    assert!(
        x + size <= 1280 && y + size <= 720,
        "the clamp holds the placement on screen"
    );
}
