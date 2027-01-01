// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The scene lane's tests, part four of six: the placement and scroll estate - the add lanes' cascade, the theme row, the window size's stillness, the battery rows, the parked origin, the frame viewport, the fixed frame, the content rows, the scroll ceiling, the footer pair and the opening row.

//! A pure move at the #[test] boundaries (night-cybercryo-8, the 600-LOC law): every test byte-identical, the wiring in scene.rs names the six parts.

use super::testkit::window_view;
use super::*;
#[test]
fn the_theme_row_carries_the_eleven_presets() {
    // night-masterzen-4's six + night-cybergym-7's zyntralium ports,
    // pruned and measured at night-cafe-8: the theme lane under
    // ADVANCED carries every preset — the estate's own five, the two
    // ports the owner kept (forest, carbon), the two measured themes
    // (aurora-borealis, codename-storm) and the Tron: Legacy pair
    // (tron-legacy-white, tron-legacy-blue) — one cell each, a click
    // applying the pair realtime, the ACTIVE one wearing [active],
    // the label carrying the live theme.
    let mut view = window_view();
    view.theme = crate::settings::AdcTheme::AuroraBorealis;
    // night-kafein-1: the [active] mark follows the LIVE color,
    // not the saved theme word — the picked theme's own start.
    view.color = crate::settings::AdcTheme::AuroraBorealis.pair().0;
    let (_, _, cells, labels) = window_surface_centered(&view, 1920, 1200);
    let words: Vec<&str> = cells
        .iter()
        .filter(|c| matches!(c.action, SheetAction::SetTheme(_)))
        .map(|c| c.word.as_str())
        .collect();
    assert_eq!(
        words,
        [
            "spaceship",
            "z-cyber-blade",
            "oQs",
            "laser",
            "mariana",
            "forest",
            "carbon",
            "aurora-borealis",
            "codename-storm",
            "tron-legacy-white",
            "tron-legacy-blue",
        ],
        "the eleven themes, the active mark on the picked one"
    );
    assert!(
        labels.iter().any(|l| l.word == "theme: aurora-borealis"),
        "the theme label carries the live theme"
    );
    // The active mark moves with the view's own theme.
    let default_view = window_view();
    let (_, _, cells, _) = window_surface_centered(&default_view, 1920, 1200);
    assert!(
        cells.iter().any(|c| c.word == "oQs" && c.active),
        "the default theme wears the mark on a fresh view"
    );
}

#[test]
fn the_theme_mark_follows_the_live_color_not_the_saved_word() {
    // night-kafein-1, the owner's catch: a custom grey set through
    // the color lane (SaveColors) left `oQs [active]` standing on
    // a look that was no longer oQs — the saved theme word and the
    // live color had drifted apart, and the row answered the word.
    // The honest law: a theme is active exactly while the live
    // color IS its pair's start; a custom color lights no theme
    // cell and the label names the custom look.
    let mut view = window_view();
    // The stale shape itself: theme word oQs, live color a custom
    // grey — no theme owns #808080.
    view.theme = crate::settings::AdcTheme::OQs;
    view.color = crate::config::Rgb::parse("#808080").expect("the custom grey");
    let (_, _, cells, labels) = window_surface_centered(&view, 1920, 1200);
    let theme_cells: Vec<&str> = cells
        .iter()
        .filter(|c| matches!(c.action, SheetAction::SetTheme(_)))
        .map(|c| c.word.as_str())
        .collect();
    assert!(
        theme_cells.iter().all(|word| !word.contains("[active]")),
        "a custom color lights no theme cell: {theme_cells:?}"
    );
    assert!(
        labels.iter().any(|l| l.word == "theme: custom"),
        "the label names the custom look, never the stale word"
    );
    // The theme click's own law heals it: SetTheme sets the color
    // to the pair's start, so the clicked theme lights at once.
    view.color = crate::settings::AdcTheme::Spaceship.pair().0;
    view.theme = crate::settings::AdcTheme::Spaceship;
    let (_, _, cells, labels) = window_surface_centered(&view, 1920, 1200);
    assert!(
        cells.iter().any(|c| c.word == "spaceship" && c.active),
        "the theme click lights its own cell"
    );
    assert!(
        labels.iter().any(|l| l.word == "theme: spaceship"),
        "the label follows the live theme"
    );
    // The pure verdict the row rides: every theme answers its own
    // start, a foreign color answers None.
    for theme in crate::settings::AdcTheme::ALL {
        assert_eq!(
            crate::settings::AdcTheme::for_color(theme.pair().0),
            Some(theme),
            "a theme owns its own start"
        );
    }
    assert_eq!(
        crate::settings::AdcTheme::for_color(crate::config::Rgb::parse("#808080").expect("grey")),
        None,
        "a custom color owns no theme"
    );
}

#[test]
fn the_window_size_never_moves_with_the_active_marker() {
    // night-cybergym-3, the owner's report: switching the theme
    // row resized the whole window ("my copyright name is gone") —
    // the active marker lengthened one cell, the content width
    // owned the panel, every wrap rewrote itself. The fixed-window
    // law answered on the X axis; night-cybergym-4's frame law
    // completes it on BOTH axes: the panel is a FIXED iPhone-like
    // frame — 554 x 530 (553 of content, the even law's rounding)
    // — whatever rides its rows, and a taller estate SCROLLS
    // inside the viewport, it never resizes the window. This row
    // pins the invariance: every theme, engine, and style marker
    // paints the IDENTICAL panel rect on the same canvas.
    use crate::settings::{AdcEngine, AdcStyle, AdcTheme};
    let mut view = window_view();
    let baseline = window_surface_centered(&view, 1920, 1200);
    let base_rect = baseline.0;
    // The owner's frame (night-cybergym-4, the iPhone-screen law):
    // 554 wide, 530 tall — fixed on BOTH axes.
    assert_eq!((base_rect.2, base_rect.3), (554, 530), "the fixed frame");
    // The rect NEVER moves: neither axis, whatever marker rides the
    // rows (the wrap math runs against the fixed content floor, the
    // height against the fixed frame — the scroll owns the rest).
    for theme in AdcTheme::ALL {
        view.theme = theme;
        for engine in [
            AdcEngine::Adaptive,
            AdcEngine::LowLatency,
            AdcEngine::Balance,
        ] {
            for style in [AdcStyle::Hexagon, AdcStyle::OQs, AdcStyle::Box] {
                view.engine = engine;
                view.style = style;
                let (rect, _, _, _) = window_surface_centered(&view, 1920, 1200);
                assert_eq!(
                    rect, base_rect,
                    "the {theme:?}/{engine:?}/{style:?} marker moved the window's frame"
                );
            }
        }
    }
    // night-caffeine-2: the owner retired the copyright row — the
    // author's name lives in the version footer now, and the title
    // stands alone as the banner's text.
    let (_, _, _, labels) = baseline;
    assert!(
        !labels.iter().any(|l| l.word.contains("copyright")),
        "the copyright line is retired"
    );
    assert!(
        labels.iter().any(|l| l.word == "zenictra oQs-control"),
        "the banner's title stands"
    );
}

#[test]
fn the_edit_battery_row_centers_hit_their_cells() {
    // night-cybergym-3, the b2eaa1a lesson: the proof battery
    // (pr_edit.py) clicks FIXED pixels for the window's
    // setup-float-position and save-setup cells, and the
    // fixed-window law moved the panel (418 wide at x=431 became
    // 566 at x=357 on this 1280x720 canvas) — the save click
    // missed its cell by seven pixels and the battery's tail rows
    // never ran. Worse, the commit that moved the panel read
    // green: its CI run was CANCELLED by the next push, and
    // 'no failure' was mistaken for green. This row pins the
    // battery's two click centers to the REAL cells, so any
    // future geometry drift fails HERE, in the unit suite, before
    // a battery lane ever rides it.
    // night-cybergym-4, the frame law moved the panel again (566
    // wide, 1070 tall at x=357 became 554 x 530 at x=363): both
    // centers ride the same cells on the new frame, still INSIDE
    // the viewport at scroll zero — the battery never scrolls.
    // night-cybergym-7, the total redesign moved both rows again
    // (the MAIN title and the dash rules added two rows above the
    // save, two more above the float door). night-caffeine-2
    // retired the copyright row (the header one row shorter) and
    // the rule-margin law added 3 px around each content rule: the
    // pair settled at save-setup 282, the float door 350 — both
    // still INSIDE the viewport at scroll zero, the battery never
    // scrolls.
    // still INSIDE the viewport at scroll zero, the battery never
    // scrolls. night-cybermaster-5, the owner's gap-line revision
    // retired the rule between the two rows: the save holds its
    // center (440, 282), the float door rose one rule slot to
    // (500, 313) — pr_edit.py's two constants moved with it. Then
    // the owner's gap above the MAIN title (the owner's own catch,
    // the rendered window read it glued to the header bar): the
    // content's lead (SHEET_CONTENT_LEAD, 16 px) stands every row
    // down by the same air under the header's bar — the pair reads
    // (440, 298) and (500, 329), the constants moved with it again.
    let view = window_view();
    let (_, _, cells, _) = window_surface_centered(&view, 1280, 720);
    for (x, y, word) in [(500, 329, "setup-float-position"), (440, 298, "save-setup")] {
        let hit = cells.iter().find(|c| {
            let (cx, cy, cw, ch) = c.rect;
            x >= cx && x < cx + cw && y >= cy && y < cy + ch
        });
        assert_eq!(
            hit.map(|c| c.word.as_str()),
            Some(word),
            "the battery click at ({x}, {y}) must land in the {word} cell"
        );
    }
}

#[test]
fn the_parked_window_origin_reads_the_config_place() {
    // night-cybergym-3's completion, the boot half: the
    // drag-by-header park persists through the config's window
    // place — the next `on` opens the window WHERE THE OWNER
    // PARKED IT (clamped on screen with the standing margin),
    // never back at the canvas's center. The player half (the
    // park queue the loop-top persist drains) is pinned by the
    // proof battery's grip-drag row; this row pins the origin law
    // it reads back. The shipped frame's own shape
    // (night-cybergym-4): 554 wide (553's even-law rounding),
    // 530 tall.
    assert_eq!(
        window_origin(Some((168, 12)), 1280, 720, 554, 530),
        (168, 12),
        "a parked place fully on screen opens where it was parked"
    );
    // A parked place past the edge clamps to the standing margin —
    // the law that keeps a parked window reachable on a smaller
    // canvas.
    assert_eq!(
        window_origin(Some((2000, 5)), 1920, 1200, 554, 530),
        (1920 - 554 - 12, 12),
        "a parked place past the edge clamps on screen"
    );
    // No parked place: the canvas's center (the first-open shape).
    assert_eq!(
        window_origin(None, 1920, 1200, 554, 530),
        ((1920 - 554) / 2, (1200 - 530) / 2),
        "no park: the center"
    );
}

// ── night-cybergym-4, the frame law ──────────────────────────────
// The scroll law's own rows: the fixed iPhone-like frame, the
// viewport band between the chrome, the content's shift under the
// scroll, the chrome that never moves, and the ceiling that lands
// the deepest row exactly on the viewport's floor.

#[test]
fn the_frame_viewport_pins_between_the_header_and_the_footer() {
    // The frame's own zones (night-cybergym-4, the scroll law):
    // the FIXED header (the grip + the banner trio), the SCROLLING
    // viewport, the FIXED footer (close, turn-off). The viewport's
    // band is pinned against the frame constants — the paint clips
    // to it, the hit-test honors it, and every scroll row below
    // reads the same truth.
    let view = window_view();
    let (panel, _, _, _) = window_surface_centered(&view, 1920, 1200);
    let (_x, y, _w, h) = panel;
    let (viewport_top, viewport_bottom) = window_viewport(panel);
    let header_h = (SHEET_HEADER_ROWS * SHEET_ROW_H) + ((SHEET_HEADER_ROWS - 1) * SHEET_GAP);
    let footer_h = (SHEET_FOOTER_ROWS * SHEET_ROW_H) + ((SHEET_FOOTER_ROWS - 1) * SHEET_GAP);
    // night-caffeine-2: the header's rule carries its breathing
    // margin into the viewport's top (the content never rides the
    // boundary bar).
    assert_eq!(
        viewport_top,
        y + SHEET_PAD + header_h + SHEET_GAP + SHEET_RULE_MARGIN,
        "the viewport opens under the header, past the rule's margin"
    );
    assert_eq!(
        viewport_bottom,
        y + h - SHEET_PAD - footer_h - SHEET_FOOTER_GAP,
        "the viewport closes above the footer — across the footer's own gap"
    );
    // night-cybergym-10: the footer gap is wider than the content's
    // seams — the 4 px floor bar rides the band's top and clean air
    // stands between the bar's bottom edge and the close row's top
    // (the owner's collision report, "leave a gap above the close
    // button so it never collides with the border line"). Compile-time pins:
    // the constants' relation is the law, checked before the binary
    // ever exists.
    const {
        assert!(
            SHEET_FOOTER_GAP > SHEET_GAP,
            "the footer's own gap exceeds the content seams"
        );
        assert!(
            SHEET_FOOTER_GAP - SHEET_RULE_MARGIN - 4 > 0,
            "air stands between the floor bar's bottom edge and the close row"
        );
    }
    // The band is a band: the floor stands below the top, and the
    // whole frame stands inside the canvas's margins (the center
    // clamp's own law).
    assert!(viewport_bottom > viewport_top, "the viewport is a band");
    assert!(
        viewport_bottom - viewport_top < h,
        "the viewport never swallows the frame"
    );
}

#[test]
fn the_window_frame_stays_fixed_whatever_the_scroll() {
    // night-cybergym-4, the owner's iPhone-screen law: the frame is
    // fixed on BOTH axes — the content scrolls INSIDE the viewport,
    // the window NEVER resizes or moves. The same panel rect at
    // scroll zero, mid-scroll, and the ceiling.
    let view = window_view();
    let base = window_surface_centered_at(&view, 1920, 1200, 0).0;
    let max = window_scroll_max(&view, 1920, 1200);
    assert!(max > 0, "the shipped estate scrolls (max {max})");
    for scroll in [1, max / 2, max] {
        let rect = window_surface_centered_at(&view, 1920, 1200, scroll).0;
        assert_eq!(rect, base, "the frame never moves at scroll {scroll}");
    }
    // A NEGATIVE scroll (a bug, never a lane) clamps at the
    // placement: the content never rides below its zero place.
    let rect = window_surface_centered_at(&view, 1920, 1200, -40).0;
    assert_eq!(rect, base, "the frame never moves on a negative scroll");
}

#[test]
fn the_content_rows_shift_by_the_scroll_and_the_chrome_pins() {
    // The scroll's own mechanics (night-cybergym-4): every CONTENT
    // row shifts UP by exactly the scroll (the touch-scroll law,
    // the placement's single arithmetic), while the CHROME — the
    // grip, the banner pair, the pinned footer — never moves a
    // pixel whatever the scroll.
    let view = window_view();
    let max = window_scroll_max(&view, 1920, 1200);
    let (_, grip0, cells0, labels0) = window_surface_centered_at(&view, 1920, 1200, 0);
    let (_, grip1, cells1, labels1) = window_surface_centered_at(&view, 1920, 1200, max);
    // The grip never moves.
    assert_eq!(grip0, grip1, "the grip pins under the scroll");
    // The banner pair pins (the header's own labels — the title and
    // its rule — never move under the scroll).
    for (index, label) in labels0
        .iter()
        .take(SHEET_HEADER_ROWS as usize - 1)
        .enumerate()
    {
        assert_eq!(
            Some(label.rect),
            labels1
                .iter()
                .find(|l| l.word == label.word)
                .map(|l| l.rect),
            "the banner label {:?} ({index}) pins under the scroll",
            label.word
        );
    }
    // The pinned footer: the LAST SHEET_FOOTER_CELLS cells never
    // move (close and turn-off stay on screen whatever the scroll).
    let footer_from = cells0.len().saturating_sub(SHEET_FOOTER_CELLS);
    for index in footer_from..cells0.len() {
        assert_eq!(
            cells0[index].word, cells1[index].word,
            "the footer pair keeps its order under the scroll"
        );
        assert_eq!(
            cells0[index].rect, cells1[index].rect,
            "the footer cell {:?} pins under the scroll",
            cells0[index].word
        );
    }
    // The content rows shift by EXACTLY the scroll: same words,
    // same x, y lifted by max. Rows scrolled past the top keep
    // their true rects (the paint clips, the hit-test honors the
    // band) — the placement never invents coordinates.
    for (a, b) in cells0[..footer_from]
        .iter()
        .zip(cells1[..footer_from].iter())
    {
        assert_eq!(
            a.word, b.word,
            "the cells keep their order under the scroll"
        );
        assert_eq!(
            (a.rect.0, a.rect.2, a.rect.3),
            (b.rect.0, b.rect.2, b.rect.3)
        );
        assert_eq!(
            a.rect.1 - max,
            b.rect.1,
            "the row {:?} lifts by the scroll",
            a.word
        );
    }
    // The content labels ride the same law — the footer's own
    // labels (the dash rule and the version row,
    // night-cybergym-7) PINNED beside the footer cells, never
    // moving a pixel whatever the scroll.
    let banner = SHEET_HEADER_ROWS as usize - 1;
    let content_labels_to = labels0.len().saturating_sub(SHEET_FOOTER_LABELS);
    for (a, b) in labels0[banner..content_labels_to]
        .iter()
        .zip(labels1[banner..content_labels_to].iter())
    {
        assert_eq!(
            a.word, b.word,
            "the labels keep their order under the scroll"
        );
        assert_eq!(
            (a.rect.0, a.rect.2, a.rect.3),
            (b.rect.0, b.rect.2, b.rect.3)
        );
        assert_eq!(
            a.rect.1 - max,
            b.rect.1,
            "the label {:?} lifts by the scroll",
            a.word
        );
    }
    for (a, b) in labels0[content_labels_to..]
        .iter()
        .zip(labels1[content_labels_to..].iter())
    {
        assert_eq!(a.word, b.word, "the footer labels keep their order");
        assert_eq!(
            a.rect, b.rect,
            "the footer label {:?} pins under the scroll",
            a.word
        );
    }
}

#[test]
fn the_scroll_ceiling_lands_the_deepest_row_on_the_viewports_floor() {
    // The ceiling's own arithmetic (night-cybergym-4): the scroll
    // max lands the deepest content row's BOTTOM edge exactly on
    // the viewport's floor — the whole estate read to its last
    // line, never a pixel past it (an empty band under the estate
    // is the bug the re-clamp law hunts).
    let view = window_view();
    let max = window_scroll_max(&view, 1920, 1200);
    assert!(max > 0, "the shipped estate scrolls");
    let (panel, _, cells, labels) = window_surface_centered_at(&view, 1920, 1200, max);
    let (_viewport_top, viewport_bottom) = window_viewport(panel);
    // The deepest content row is a cell or a label, whichever sits
    // lower (since night-cybermaster-5 the owner's parting guide —
    // a label — stands under the last cell row of MASTER).
    let footer_from = cells.len().saturating_sub(SHEET_FOOTER_CELLS);
    let labels_to = labels.len().saturating_sub(SHEET_FOOTER_LABELS);
    let deepest = cells[..footer_from]
        .iter()
        .map(|c| c.rect.1 + c.rect.3)
        .chain(labels[..labels_to].iter().map(|l| l.rect.1 + l.rect.3))
        .max()
        .expect("the estate carries content rows");
    assert_eq!(
        deepest, viewport_bottom,
        "the deepest row's bottom lands on the viewport's floor"
    );
}

#[test]
fn the_exit_verbs_ride_the_contents_end_centered() {
    // night-engrave-1, the owner's word: the close and
    // turn-off-zenictra buttons ride INSIDE the sub-box, not above
    // the footer's copyright rows — "for position keep center".
    // The verbs are the estate's LAST cells (the content's own last
    // group, in that order), they are BODY cells — the footer holds
    // no cell — and each centers its span on the panel's midline.
    let view = window_view();
    let (panel, _, cells, _) = window_surface_centered(&view, 1920, 1200);
    assert_eq!(SHEET_FOOTER_CELLS, 0, "no cell rides the footer");
    let last = cells.len();
    assert!(last >= 2, "the estate carries the two exit verbs");
    assert_eq!(cells[last - 2].word, "close", "the second-to-last cell");
    assert_eq!(cells[last - 1].word, "turn-off-zenictra", "the last cell");
    // night-cybergym-11, the theme-unified verbs: plain word cells
    // (no fill swatch, no blink); the paint pin lives in the paint test.
    for cell in &cells[last - 2..] {
        assert!(
            cell.fill.is_none() && cell.blink.is_none(),
            "the verb {:?} is a plain theme word cell",
            cell.word
        );
        let (cx, _cy, cw, _ch) = cell.rect;
        let midline = panel.0 + panel.2 / 2;
        assert!(
            (cx + cw / 2 - midline).abs() <= 1,
            "the verb {:?} centers on the panel's midline ({cx}..{} vs {midline})",
            cell.word,
            cx + cw
        );
    }
}

#[test]
fn the_opening_row_rides_in_the_look_group_above_the_master_section() {
    // night-cybergym-11, the owner's ask stood the opening below
    // the canvas presets. night-cybermaster-5, the owner's revision:
    // the bubble animation and the opening cinematic ride the LOOK
    // group (style, size, fade, theme, motion, opening — no rule
    // between them), the canvas row is an indicator with no cell,
    // and the engine tune rides under MASTER — so the opening's
    // doors stand BELOW the theme and motion cells and ABOVE the
    // engine cells and the pinned footer. The doors carry their file
    // spellings, the saved one wears the silent mark, and every
    // cell's click is the SetOpening door.
    let view = window_view();
    let (_, _, cells, _) = window_surface_centered(&view, 1920, 1200);
    // The owner's three doors (the sketch of night-cybermaster-5).
    let doors = ["oQs", "oqs-laser", "blackhole-birth"];
    for word in doors {
        assert!(
            cells.iter().any(|c| c.word == word),
            "the opening row carries `{word}`"
        );
    }
    // Every door's click is the SetOpening action it spells (the
    // active one included — the click re-asserts the same choice,
    // one save, no harm).
    for opening in crate::settings::AdcOpening::ALL {
        assert!(
            cells
                .iter()
                .any(|c| c.action == SheetAction::SetOpening(opening)),
            "a cell carries the {opening:?} door"
        );
    }
    // The word alone is ambiguous since the rebrand — the theme and
    // the motion cells spell the same `oQs` — so every row is found
    // by its action.
    let at = |action: SheetAction| {
        cells
            .iter()
            .position(|c| c.action == action)
            .expect("the row rides the estate")
    };
    let theme = at(SheetAction::SetTheme(crate::settings::AdcTheme::OQs));
    let motion = at(SheetAction::SetMotion(crate::settings::AdcMotion::OQs));
    let opening = at(SheetAction::SetOpening(crate::settings::AdcOpening::OQs));
    let engine = at(SheetAction::SetEngine(crate::settings::AdcEngine::Adaptive));
    assert_eq!(
        cells[opening].word, "oQs",
        "the default door's word is bare (night-cafe-5)"
    );
    assert!(
        cells[opening].active,
        "the default door wears the silent mark"
    );
    assert!(
        theme < motion && motion < opening,
        "the opening doors stand below the theme and the motion"
    );
    assert!(
        opening < engine,
        "the opening doors stand above the MASTER section's engine row"
    );
    assert!(
        engine < cells.len() - SHEET_FOOTER_CELLS,
        "the engine row stands above the pinned footer"
    );
    // A different saved opening moves the [active] mark — the mark
    // follows the sheet's own value.
    let mut birth = window_view();
    birth.opening = crate::settings::AdcOpening::BlackholeBirth;
    let (_, _, birth_cells, _) = window_surface_centered(&birth, 1920, 1200);
    assert!(
        birth_cells
            .iter()
            .any(|c| c.word == "blackhole-birth" && c.active),
        "the active mark follows the saved opening"
    );
    assert!(
        !birth_cells.iter().any(|c| c.word == "oQs"
            && c.active
            && c.action == SheetAction::SetOpening(crate::settings::AdcOpening::OQs)),
        "the old mark left with the choice"
    );
}
