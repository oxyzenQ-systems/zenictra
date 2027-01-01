// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The scene lane's tests, part five of six: the animation row's seat, the taller estate's scroll, the key list, the keyboard form's field and blink, the steppers' dim law, the float door, the type button and the free-slot walk.

//! A pure move at the #[test] boundaries (night-cybercryo-8, the 600-LOC law): every test byte-identical, the wiring in scene.rs names the six parts.

use super::testkit::window_view;
use super::*;
#[test]
fn the_bubble_animation_row_rides_below_the_theme_and_above_the_opening() {
    // night-cybergym-13, the owner's ask stood the motion below the
    // canvas presets; night-cybermaster-5, the owner's revision put
    // it in the LOOK group — below the theme cells, above the
    // opening doors (the canvas row is an indicator with no cell
    // now). The six doors carry their file spellings, the default
    // wears the silent mark, and every cell's click is the SetMotion
    // door.
    let view = window_view();
    let (_, _, cells, _) = window_surface_centered(&view, 1920, 1200);
    for word in [
        "aurora-lift",
        "ripple",
        "pulse",
        "comet",
        "oQs",
        "liquid-sink",
    ] {
        assert!(
            cells.iter().any(|c| c.word == word),
            "the motion row carries `{word}`"
        );
    }
    let motion = cells
        .iter()
        .position(|c| c.word == "aurora-lift")
        .expect("the motion row rides the estate");
    // The word alone is ambiguous since the rebrand — the theme
    // cell spells the same `oQs [active]` — so the door is found by
    // its action, and the action's cell carries the word.
    let opening = cells
        .iter()
        .position(|c| c.action == SheetAction::SetOpening(crate::settings::AdcOpening::OQs))
        .expect("the opening row rides the estate");
    assert_eq!(
        cells[opening].word, "oQs",
        "the default door wears the mark"
    );
    let theme = cells
        .iter()
        .position(|c| c.action == SheetAction::SetTheme(crate::settings::AdcTheme::OQs))
        .expect("the theme row rides the estate");
    assert!(
        theme < motion && motion < opening,
        "the motion row stands between the theme and the opening"
    );
    assert!(
        opening < cells.len() - SHEET_FOOTER_CELLS,
        "the motion row stands above the pinned footer"
    );
    // Every door's click is the SetMotion action it spells.
    for motion in crate::settings::AdcMotion::ALL {
        assert!(
            cells
                .iter()
                .any(|c| c.action == SheetAction::SetMotion(motion)),
            "the `{}` door is clickable",
            motion.as_str()
        );
    }
    // A different saved motion moves the [active] mark — the mark
    // follows the sheet's own value (the realtime law).
    let mut saved = window_view();
    saved.motion = crate::settings::AdcMotion::Ripple;
    let (_, _, saved_cells, _) = window_surface_centered(&saved, 1920, 1200);
    assert!(
        saved_cells.iter().any(|c| c.word == "ripple" && c.active),
        "the active mark follows the saved motion"
    );
    assert!(
        !saved_cells
            .iter()
            .any(|c| c.word == "aurora-lift" && c.active),
        "the old mark left with the choice"
    );
}

#[test]
fn a_taller_estate_scrolls_inside_the_same_frame() {
    // The owner's law in the large (night-cybergym-4): a fat estate
    // — ten saved colors, eight named sessions — rides the SAME
    // fixed frame the shipped one does, its rows wrapping inside the
    // fixed content width and scrolling inside the same viewport;
    // the ceiling grows, the window does not. (The ten canvas
    // presets it once carried left the estate at night-cybermaster-5:
    // the canvas row is an indicator alone.)
    let mut view = window_view();
    view.colors = (0..10)
        .map(|i| Rgb {
            r: 10 * i as u8,
            g: 15 * i as u8,
            b: 25 * i as u8,
        })
        .collect();
    view.sessions = (0..8).map(|i| format!("session-{i}")).collect();
    view.active_session = Some("session-0".to_string());
    let base = window_surface_centered(&window_view(), 1920, 1200).0;
    let fat = window_surface_centered(&view, 1920, 1200).0;
    assert_eq!(base, fat, "the fat estate rides the same fixed frame");
    let base_max = window_scroll_max(&window_view(), 1920, 1200);
    let fat_max = window_scroll_max(&view, 1920, 1200);
    assert!(
        fat_max > base_max,
        "the taller estate scrolls deeper (fat {fat_max} vs base {base_max})"
    );
    // The ceiling still lands the deepest row on the viewport's
    // floor (the arithmetic holds at any estate size).
    let (panel, _, cells, labels) = window_surface_centered_at(&view, 1920, 1200, fat_max);
    let (_viewport_top, viewport_bottom) = window_viewport(panel);
    let footer_from = cells.len().saturating_sub(SHEET_FOOTER_CELLS);
    let labels_to = labels.len().saturating_sub(SHEET_FOOTER_LABELS);
    let deepest = cells[..footer_from]
        .iter()
        .map(|c| c.rect.1 + c.rect.3)
        .chain(labels[..labels_to].iter().map(|l| l.rect.1 + l.rect.3))
        .max()
        .expect("the fat estate carries content rows");
    assert_eq!(
        deepest, viewport_bottom,
        "the fat estate's deepest row lands on the floor"
    );
}

// ── night-cybergym-4, the bubble-key manager ─────────────────────
// The owner's ask: the 50-key domain as a manager — every slot in
// domain order, add/del, realtime edit, the icon never drifting.

#[test]
fn the_key_list_paints_one_row_per_live_bubble() {
    // night-cybercryo-2, the owner's redesign: the key-x rows are
    // INDICATOR + BUTTON — one CELL per live bubble, the row number
    // and the key's own spelling, a click selecting that row (the
    // selected one wearing the bracket mark). The counter above
    // them names the estate (the owner's own word,
    // list-bubble-keys).
    let view = window_view();
    let (_, _, cells, labels) = window_surface_centered(&view, 1920, 1200);
    for (index, expected) in view.bubble_keys.iter().enumerate() {
        let word = if index == 0 {
            format!("[key-{}: {}]", index + 1, expected.file_spelling())
        } else {
            format!("key-{}: {}", index + 1, expected.file_spelling())
        };
        assert!(
            cells
                .iter()
                .any(|c| c.word == word && c.action == SheetAction::SelectKeyRow(index + 1)),
            "the {word} row rides the estate as a button"
        );
    }
    assert!(
        labels.iter().any(|l| l.word == "list-bubble-keys: 4/50"),
        "the counter carries the owner's own word"
    );
    // An empty estate carries no rows (no bubbles, no rows).
    let mut empty = window_view();
    empty.bubble_keys = Vec::new();
    let (_, _, cells, labels) = window_surface_centered(&empty, 1920, 1200);
    assert!(
        cells
            .iter()
            .all(|c| !matches!(c.action, SheetAction::SelectKeyRow(_))),
        "no bubbles, no rows"
    );
    assert!(
        labels.iter().any(|l| l.word == "list-bubble-keys: 0/50"),
        "the counter names the empty estate honestly"
    );
}

#[test]
fn the_keyboard_form_carries_its_field_the_selected_row_and_the_blink() {
    // The keyboard form's own law (night-cybercryo-2): the input
    // field carries the typed buffer ("your input: lef"),
    // the SELECTED key row wears the bracket mark (the owner's
    // indicator + button), the selected-key indicator names it, and
    // a standing refusal rides the field's blink — RED the invalid
    // input, YELLOW the taken key.
    let mut view = window_view();
    view.selected_key = 4;
    view.kbd_form = Some(KbdFormView {
        lane: KbdLane::Keys,
        buffer: "lef".to_string(),
        refusal: None,
        refusal_word: None,
        blink_on: false,
    });
    let (_, _, cells, labels) = window_surface_centered(&view, 1920, 1200);
    let input = cells
        .iter()
        .find(|c| c.word == "your input: lef")
        .expect("the input field carries the typed buffer");
    assert_eq!(input.action, SheetAction::FocusKbdInput);
    assert!(
        cells
            .iter()
            .any(|c| c.word == "[key-4: d]" && c.action == SheetAction::SelectKeyRow(4)),
        "the selected row wears the bracket mark and selects"
    );
    assert!(
        labels.iter().any(|l| l.word == "selected key: 4"),
        "the selected-key indicator names the row live"
    );
    // The unselected rows carry no mark.
    assert!(
        cells
            .iter()
            .any(|c| c.word == "key-1: a" && c.action == SheetAction::SelectKeyRow(1)),
        "an unselected row rides its plain word"
    );

    // The default view (no form typed): the bare placeholder rides
    // and the selected row is 1.
    let base = window_view();
    let (_, _, cells, labels) = window_surface_centered(&base, 1920, 1200);
    assert!(
        cells.iter().any(|c| c.word == "your input:"),
        "the empty buffer paints the bare placeholder"
    );
    assert!(
        labels.iter().any(|l| l.word == "selected key: 1"),
        "the default selected row is 1"
    );
    assert!(
        cells.iter().any(|c| c.word == "[key-1: a]"),
        "the default row wears the mark"
    );

    // The refused blink (one YELLOW since night-cybercryo-21 — the
    // owner's "a wrong input blinks yellow"): the invalid input and
    // the taken key wear the same color — on the INPUT FIELD only,
    // the dark half of the blip painting nothing, the debug row
    // carrying the word.
    for (color, word) in [
        (EditBlink::Yellow, "bad number"),
        (EditBlink::Yellow, "b is already use for key-2"),
    ] {
        let mut refused = window_view();
        refused.kbd_form = Some(KbdFormView {
            lane: KbdLane::Keys,
            buffer: "v".to_string(),
            refusal: Some((KbdField::Input, color)),
            refusal_word: Some(word.to_string()),
            blink_on: true,
        });
        let (_, _, cells, labels) = window_surface_centered(&refused, 1920, 1200);
        for c in &cells {
            // Only the KEYS lane's field carries this refusal (the
            // form rides one lane; the other lanes' fields paint
            // their own empty placeholders).
            let is_field = c.action == SheetAction::FocusKbdInput && c.word == "your input: v";
            assert_eq!(
                c.blink,
                is_field.then_some(color),
                "the {color:?} refusal paints the input field only (word {})",
                c.word
            );
        }
        assert!(
            labels.iter().any(|l| l.word == format!("debug: {word}")),
            "the debug row carries the refusal's own word"
        );
        // The dark half of the blip paints nothing.
        refused.kbd_form.as_mut().expect("form").blink_on = false;
        let (_, _, cells, _) = window_surface_centered(&refused, 1920, 1200);
        assert!(
            cells.iter().all(|c| c.blink.is_none()),
            "the dark half of the blip paints nothing"
        );
    }
}

#[test]
fn the_steppers_dim_law_rides_the_rows() {
    // The steppers' own refusals, painted (night-cybergym-4): a
    // full domain dims the plus (no free key to add), an empty
    // layout dims the minus (nothing to remove). The dim law the
    // owner asked for — a dead button reads as a button.
    let mut full = window_view();
    full.bubble_keys = crate::keys::domain();
    let (_, _, cells, _) = window_surface_centered(&full, 1920, 1200);
    let plus = cells.iter().find(|c| c.word == "add-bubble+").unwrap();
    assert!(plus.dimmed, "a full domain dims the add");
    let minus = cells.iter().find(|c| c.word == "del-bubble-").unwrap();
    assert!(!minus.dimmed, "a full layout keeps the del lit");

    let mut empty = window_view();
    empty.bubble_keys = Vec::new();
    let (_, _, cells, _) = window_surface_centered(&empty, 1920, 1200);
    let plus = cells.iter().find(|c| c.word == "add-bubble+").unwrap();
    assert!(!plus.dimmed, "an empty layout keeps the add lit");
    let minus = cells.iter().find(|c| c.word == "del-bubble-").unwrap();
    assert!(minus.dimmed, "an empty layout dims the del");
    // The empty estate carries NO indicator rows (no bubbles, no
    // rows — the list is the estate, not the domain; the key-list
    // test above pins the labels' own law).
    let mut empty = window_view();
    empty.bubble_keys = Vec::new();
    let (_, _, _, labels) = window_surface_centered(&empty, 1920, 1200);
    assert!(
        labels.iter().all(|l| !l.word.starts_with("key-")),
        "no bubbles, no indicator rows"
    );
}

#[test]
fn the_float_door_stands_alone_at_the_estates_head() {
    // night-cybergym-5, the owner's vertical order: save-setup
    // FIRST, the float door on its own row beneath it (the keys
    // door retired with the manager — the edit-key rows are the
    // keys lane, a row's arm the explicit intent), both inside the
    // viewport at scroll zero whatever the rows grow beneath.
    let view = window_view();
    let (panel, _, cells, _) = window_surface_centered(&view, 1920, 1200);
    let save = cells.iter().find(|c| c.word == "save-setup").unwrap();
    let float = cells
        .iter()
        .find(|c| c.word == "setup-float-position")
        .unwrap();
    assert_eq!(save.action, SheetAction::SaveSetup, "the save row's action");
    assert_eq!(
        float.action,
        SheetAction::SetupFloat,
        "the float door's action"
    );
    assert!(
        save.rect.1 < float.rect.1,
        "the save row stands above the float door"
    );
    assert_eq!(
        cells.iter().filter(|c| c.rect.1 == float.rect.1).count(),
        1,
        "the float door rides its own row"
    );
    let (viewport_top, viewport_bottom) = window_viewport(panel);
    for head in [save, float] {
        assert!(
            head.rect.1 >= viewport_top && head.rect.1 + head.rect.3 <= viewport_bottom,
            "the row {:?} stands in the viewport at scroll zero",
            head.word
        );
    }
}

#[test]
fn the_type_button_stays_inside_the_color_sections_window() {
    // night-cybergym-4, the owner's ask: the type button (the hex
    // strip's door) rides the color section's row and never leaves
    // the window — the WRAP law is the guarantee (a cell that
    // would cross the fixed content edge wraps to the next row
    // instead, whatever the swatch count grows the row to). This
    // row pins it at the extremes: one saved color, and the full
    // ten — the type and remove-colors cells stay inside the panel
    // every time, on whichever wrap row they land.
    for slots in [1usize, 5, 10] {
        let mut view = window_view();
        view.colors = (0..slots)
            .map(|i| Rgb {
                r: 10 * i as u8,
                g: 0x55,
                b: 0xf7,
            })
            .collect();
        let (panel, _, cells, _) = window_surface_centered(&view, 1920, 1200);
        for word in ["add-color", "del-color"] {
            let cell = cells
                .iter()
                .find(|c| c.word == word)
                .unwrap_or_else(|| panic!("the {word} cell rides the color row ({slots} slots)"));
            let (cx, _cy, cw, _ch) = cell.rect;
            assert!(
                cx >= panel.0 + SHEET_PAD && cx + cw <= panel.0 + panel.2 - SHEET_PAD,
                "the {word} cell stays inside the panel's content band ({slots} slots)"
            );
        }
    }
}

#[test]
fn the_free_slot_search_walks_the_round_robin() {
    // night-cybergym-5, the drag-glitch fix's policy: the first free
    // slot at or after the cursor, wrapping — never a busy one, None
    // only when the whole set is committed.
    assert_eq!(next_free_slot(&[], 0), None, "an empty set has no slot");
    assert_eq!(
        next_free_slot(&[false, false], 0),
        Some(0),
        "a fresh pair starts at the cursor"
    );
    assert_eq!(
        next_free_slot(&[true, false], 0),
        Some(1),
        "a busy front slot passes the turn to its twin"
    );
    assert_eq!(
        next_free_slot(&[true, false], 1),
        Some(1),
        "the cursor itself is free when it is the only free one"
    );
    assert_eq!(
        next_free_slot(&[false, true], 1),
        Some(0),
        "the search wraps past the end"
    );
    assert_eq!(
        next_free_slot(&[true, true, true, true], 3),
        None,
        "a fully-busy set answers None — the caller grows or degrades"
    );
    // The cursor lands modulo the length: an oversized cursor from a
    // shrunk set still answers a legal index.
    assert_eq!(
        next_free_slot(&[false, false, false], 7),
        Some(1),
        "7 % 3 = 1 — the cursor lands on 1"
    );
}

#[test]
fn the_ambient_lane_skips_a_beat_rather_than_tearing_a_frame() {
    // night-cafe-8, the blink audit's one tree-side tear lane: the
    // interactive acquire degrades to the cursor's BUSY slot when the
    // whole set is committed at the cap (a frame that must land); the
    // ambient lane - the rim's crests - refuses that slot: every slot
    // busy at the cap answers None and the beat is skipped, never a
    // frame drawn into a buffer the compositor may still be reading.
    assert_eq!(
        super::buffers::ambient_slot(&[], 0),
        None,
        "nothing to build under a zero cap"
    );
    assert_eq!(
        super::buffers::ambient_slot(&[], 4),
        Some(0),
        "an empty set under a positive cap builds its first slot"
    );
    assert_eq!(
        super::buffers::ambient_slot(&[true, true], 4),
        Some(2),
        "every slot busy BELOW the cap: the growth slot serves"
    );
    assert_eq!(
        super::buffers::ambient_slot(&[true, true], 2),
        None,
        "every slot busy AT the cap: no frame this beat — never the cursor's busy slot"
    );
    assert_eq!(
        super::buffers::ambient_slot(&[true, true, true, true], 4),
        None,
        "the degraded reuse's very shape — the lane that can tear — is None here"
    );
    assert_eq!(
        super::buffers::ambient_slot(&[true, false, true, true], 4),
        Some(1),
        "any free slot serves — the cursor is the interactive lane's"
    );
    assert_eq!(
        super::buffers::ambient_slot(&[true, false, true, true], 0),
        Some(1),
        "a free slot serves under any cap (the cap bounds growth alone)"
    );
}

#[test]
fn the_height_only_resize_grows_and_shrinks_the_frame_inside_its_band() {
    // night-cybergym-5, the owner's height-only-resize law: the
    // panel's height follows the view's override, clamped to the
    // MIN..=MAX band and rounded even; the WIDTH never moves (the
    // fixed-frame law — no override, no drag, nothing resizes it).
    let view = window_view();
    let (floor_panel, _, _, _) = window_surface_centered(&view, 1920, 1200);
    let mut resized = window_view();
    for (height_override, expected) in [
        (Some(700), 700),
        (Some(700 + 1), 702), // the even law rounds an odd height up
        (Some(10), SHEET_PANEL_MIN_H),
        (Some(5_000), SHEET_PANEL_MAX_H),
        (None, SHEET_PANEL_FLOOR_H),
    ] {
        resized.panel_height = height_override;
        let (panel, _, _, _) = window_surface_centered(&resized, 1920, 1200);
        assert_eq!(
            panel.3, expected,
            "the height lands clamped and even (override {height_override:?})"
        );
        assert_eq!(
            panel.2, floor_panel.2,
            "the width never resizes (override {height_override:?})"
        );
        assert_eq!(
            panel.0, floor_panel.0,
            "the top edge is the anchor — the origin never moves (override {height_override:?})"
        );
    }
}

#[test]
fn the_height_resize_band_keeps_the_frame_chrome_inside() {
    // The band's own floor: the header and the pinned footer both
    // fit inside the panel whatever the owner's height — a phone
    // screen folded nearly shut is still a whole window, never a
    // torn one.
    let mut view = window_view();
    view.panel_height = Some(SHEET_PANEL_MIN_H);
    let (panel, grip, cells, _) = window_surface_centered(&view, 1920, 1200);
    let (viewport_top, viewport_bottom) = window_viewport(panel);
    let (_gx, gy, _gw, gh) = grip;
    assert!(
        gy >= panel.1 && gy + gh <= panel.1 + panel.3,
        "the grip fits the minimum height"
    );
    assert!(
        viewport_top < viewport_bottom,
        "the viewport stays a band at the minimum height"
    );
    // night-oQs-1: the floor's own arithmetic, pinned — at the band's
    // floor the viewport stands at least 51 px (two rows less a pixel,
    // the law's number), so a footer that grows without the floor
    // following reds here instead of folding the viewport shut (the
    // fifth footer row once left it twenty pixels tall, unread).
    assert!(
        viewport_bottom - viewport_top >= 2 * SHEET_ROW_H - 1,
        "the minimum height keeps the law's two-row viewport ({} px)",
        viewport_bottom - viewport_top
    );
    let footer_from = cells.len().saturating_sub(SHEET_FOOTER_CELLS);
    for (_index, cell) in cells.iter().enumerate().skip(footer_from) {
        let (cx, cy, cw, ch) = cell.rect;
        assert!(
            cy + ch <= panel.1 + panel.3 && cy >= panel.1,
            "the pinned footer rides inside the minimum height ({} at {cy})",
            cell.word
        );
        assert!(cx + cw <= panel.0 + panel.2, "the footer keeps the width");
    }
}
