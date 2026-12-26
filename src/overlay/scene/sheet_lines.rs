// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
//! The set-master's LINES — every row the panel shows, built from the view: the
//! header, the sections with their labels and cells, the pinned footer. The frame
//! and the placement pass (window_surface) turn these lines into the surface.

use super::*;

/// The body tier's scale: the cells' own glyph size (one glyph law for a row
/// and its verb — 5x7 ink in a 26 px row, 8 px of air kept back).
pub(super) fn pill_scale() -> i32 {
    ((SHEET_ROW_H - 8) / 7).max(1)
}

// The cell's width from its word — the pill's own law (the box
// never drifts from the text it centers).
pub(super) fn cell_w(word: &str) -> i32 {
    (word.chars().count() as i32 * 6 - 1).max(1) * pill_scale() + 16
}

// The label's width from its word at the row's own scale — the
// plain-text twin, tier-aware since night-cybergym-8.
pub(super) fn label_w(word: &str, scale: i32) -> i32 {
    word.chars().count() as i32 * 6 * scale
}

pub(super) // The lines of the panel: a label paints its plain text (the
// live value a row names), a row carries its interactive cells,
// a TITLE paints one tier up (night-cybergym-8, the oQs
// size hierarchy — the brand line and the section markers
// lead at their own size, the body rows name at theirs), and a
// RULE paints the smooth gap line the sub-boxes ride
// (night-cybergym-9, the owner's ask: "the content has a
// gap/border sub-box ... use a smooth line like the
// bottom-border indicator's style").
enum Line {
    /// The header's drag grip (the owner's "----------" strip:
    /// the whole row is the handle that moves the window).
    Grip,
    Label(String),
    /// A titled row — the size tier above the body labels.
    Title(String),
    /// The smooth rule line: a full-row slot carrying a 4 px
    /// rounded bar across the content's width — the group
    /// separator the dash glyphs used to fake. The air around
    /// the bar (the row's own slack, half above, half below)
    /// is the sub-box gap the eye reads; the scrollable
    /// content's boundaries are rules too — the banner's rule
    /// below the copyright leads, the viewport's floor above
    /// the close button closes (painted from the frame, never
    /// scrolled).
    Rule,
    Row(Vec<SheetCell>),
}
/// The panel's lines from the view — the build half of `window_surface`: pure,
/// the paint and the hit-test read the SAME cells it leads to (one geometry
/// law, two consumers, the sheet's own discipline).
pub(super) fn sheet_lines(view: &WindowView) -> Vec<Line> {
    use crate::settings::{AdcEngine, AdcStyle};
    // the row tiers ride literal scales below; cell_w is the fn in this file

    let cell = |word: &str, action: SheetAction| SheetCell {
        rect: (0, 0, cell_w(word), SHEET_ROW_H),
        word: word.to_string(),
        fill: None,
        dimmed: false,
        blink: None,
        action,
    };

    // The active session's own word (the owner's [active]
    // notation, the mark the eye follows).
    let session_active = view
        .active_session
        .clone()
        .unwrap_or_else(|| "live".to_string());

    let mut lines: Vec<Line> = Vec::new();
    // The banner trio (night-cybergym-3, the owner's exact lines —
    // the same three the terminal's `zenictra on` prints; the
    // copyright's lowercase spelling is the owner's
    // night-cybergym-7 sketch, verbatim): the product line, the
    // copyright, the rule line. Above it all stands the
    // GRIP row (the drag handle — the owner's strip: press it
    // anywhere to move the window). The product line rides the
    // TITLE tier (night-cybergym-8, the oQs size hierarchy — the
    // brand leads the window at the title size). The third row is
    // a RULE since night-cybergym-9 (the owner's ask: "the gap
    // starts below the copyright header, use a smooth line like the
    // bottom-border indicator's style"): the 42 dash glyphs
    // retired for the smooth bar — the top boundary of the
    // sub-box estate, standing where the dashes stood, one row,
    // one slot, the header's geometry unchanged. The terminal's
    // own banner keeps its dashes (a text lane speaks in text; a
    // pixel lane speaks in bars).
    lines.push(Line::Grip);
    lines.push(Line::Title("zenictra, A realtime setup.".to_string()));
    lines.push(Line::Label(
        "copyright (c) 2026 rezky_nightky (oxyzenQ)".to_string(),
    ));
    lines.push(Line::Rule);

    // ── MAIN (night-cybergym-7, the owner's total redesign: the
    // titled sections carry the rule between the groups — since
    // night-cybergym-9 the smooth rule lines, the sub-box gaps the
    // scroll reads, never the dash glyphs the eye misread as
    // noise) ─────────────────────────────────────────────────
    lines.push(Line::Title("MAIN".to_string()));
    lines.push(Line::Rule);
    // The owner's vertical order (night-cybergym-5, carried): the
    // save FIRST — the row the flow touches most — then the float
    // door on its own row.
    lines.push(Line::Row(vec![cell("save-setup", SheetAction::SaveSetup)]));
    lines.push(Line::Rule);
    lines.push(Line::Row(vec![cell(
        "setup-float-position",
        SheetAction::SetupFloat,
    )]));
    lines.push(Line::Rule);
    // The counter (night-cybergym-7, the owner's own word): the
    // live count over the 50-key domain's ceiling.
    lines.push(Line::Label(format!(
        "list-bubble-keys: {}/{}",
        view.bubble_keys.len(),
        crate::keys::DOMAIN_SIZE
    )));
    // The key list (night-cybergym-7, the owner's redesign): one
    // indicator row per live bubble — "key-1: a", the row number
    // and the key's own spelling, the arrows by their words.
    // Indicators, not buttons: the edit form below owns the
    // edits, a click never binds.
    for (index, key) in view.bubble_keys.iter().enumerate() {
        lines.push(Line::Label(format!(
            "key-{}: {}",
            index + 1,
            key.file_spelling()
        )));
    }
    // The edit form (night-cybergym-7, the owner's redesign): the
    // section title (a title, not a button), the number field (a
    // box — click it to focus, the typed digits landing live), the
    // readonly key indicator (realtime: it names the key the typed
    // number selects), the key field (click to focus, the word
    // building), and the confirm button — the judge on the click,
    // no delay to wait out. A standing refusal blinks its own
    // field: RED the invalid input, YELLOW the taken key.
    let form = view.edit_form.as_ref();
    let no_value = form
        .map(|f| f.no_buffer.clone())
        .filter(|buffer| !buffer.is_empty())
        .unwrap_or_else(|| "1".to_string());
    let key_value = form
        .map(|f| f.key_buffer.clone())
        .filter(|buffer| !buffer.is_empty())
        .unwrap_or_else(|| "v".to_string());
    // The live selection: the typed number's own bubble (the empty
    // buffer rides the placeholder's default, bubble 1), the
    // honest dash when the number stands out of range.
    let selected = form
        .and_then(|f| f.no_buffer.trim().parse::<usize>().ok())
        .unwrap_or(1);
    let current_key = if selected >= 1 && selected <= view.bubble_keys.len() {
        view.bubble_keys[selected - 1].file_spelling()
    } else {
        "-".to_string()
    };
    // The refusal's phase on one field: Some(color) on the lit
    // half of the blip, None on the dark half and while nothing
    // stands.
    let refusal_blink = |field: EditField| {
        view.edit_form.as_ref().and_then(|f| {
            let (refused_field, blink) = f.refusal?;
            (refused_field == field && f.blink_on).then_some(blink)
        })
    };
    lines.push(Line::Label("edit-bubble-bellow".to_string()));
    let no_word = format!("bubble-to-edit-no: {no_value}");
    lines.push(Line::Row(vec![SheetCell {
        rect: (0, 0, cell_w(&no_word), SHEET_ROW_H),
        word: no_word,
        fill: None,
        dimmed: false,
        blink: refusal_blink(EditField::No),
        action: SheetAction::FocusEditNo,
    }]));
    lines.push(Line::Label(format!("current-key-use: {current_key}")));
    let key_word = format!("change-key-to: {key_value}");
    lines.push(Line::Row(vec![SheetCell {
        rect: (0, 0, cell_w(&key_word), SHEET_ROW_H),
        word: key_word,
        fill: None,
        dimmed: false,
        blink: refusal_blink(EditField::Key),
        action: SheetAction::FocusEditKey,
    }]));
    lines.push(Line::Row(vec![cell("confirm", SheetAction::ConfirmEdit)]));
    // The steppers ride the form's tail (the quick add/del the
    // owner already owns), the dim law painting their refusals: a
    // full domain dims the plus, an empty layout dims the minus.
    lines.push(Line::Row(vec![
        SheetCell {
            rect: (0, 0, cell_w("add-bubble+"), SHEET_ROW_H),
            word: "add-bubble+".to_string(),
            fill: None,
            dimmed: view.bubble_keys.len() >= crate::keys::DOMAIN_SIZE,
            blink: None,
            action: SheetAction::AddBubble,
        },
        SheetCell {
            rect: (0, 0, cell_w("del-bubble-"), SHEET_ROW_H),
            word: "del-bubble-".to_string(),
            fill: None,
            dimmed: view.bubble_keys.is_empty(),
            blink: None,
            action: SheetAction::DelBubble,
        },
    ]));
    lines.push(Line::Rule);
    lines.push(Line::Label(format!("session: {session_active}")));
    // The named sessions: one pill each, the active one wears the
    // [active] mark, a click loads its layout.
    let mut session_cells: Vec<SheetCell> = Vec::new();
    for name in &view.sessions {
        let word = if Some(name) == view.active_session.as_ref() {
            format!("{name} [active]")
        } else {
            name.clone()
        };
        session_cells.push(cell(&word, SheetAction::LoadSession(name.clone())));
    }
    if !session_cells.is_empty() {
        lines.push(Line::Row(session_cells));
    }
    // The del row dims while no session is active (there is nothing
    // to delete — the dim law names the refusal).
    lines.push(Line::Row(vec![
        cell("add-session", SheetAction::AddSession),
        SheetCell {
            rect: (0, 0, cell_w("del-session"), SHEET_ROW_H),
            word: "del-session".to_string(),
            fill: None,
            dimmed: view.active_session.is_none(),
            blink: None,
            action: SheetAction::DelSession,
        },
    ]));
    // The session group's own closing rule (night-cybergym-9, the
    // owner's report: "bagian ADVANCED section tertimpa session
    // live" — the ADVANCED title stood glued to the del-session
    // row, no boundary between the groups; the owner's own sketch
    // names the shape: del-session, gap, rule, gap, ADVANCED). The
    // rule gives the session estate its sub-box floor and the
    // ADVANCED title its own air — the group boundary every other
    // seam already carries.
    lines.push(Line::Rule);

    // ── ADVANCED ──────────────────────────────────────────────
    lines.push(Line::Title("ADVANCED".to_string()));
    lines.push(Line::Rule);
    lines.push(Line::Label(format!("color: {}", view.color.to_hex())));
    // The saved swatches: the fill IS the color, the active one
    // carries the [active] mark as its word.
    let mut color_cells: Vec<SheetCell> = Vec::new();
    for color in &view.colors {
        let word = if *color == view.color { "[active]" } else { "" };
        color_cells.push(SheetCell {
            rect: (0, 0, SHEET_SWATCH_W, SHEET_ROW_H),
            word: word.to_string(),
            fill: Some(*color),
            dimmed: false,
            blink: None,
            action: SheetAction::SetColor(*color),
        });
    }
    color_cells.push(cell("type", SheetAction::OpenHex));
    color_cells.push(SheetCell {
        rect: (0, 0, cell_w("remove-colors"), SHEET_ROW_H),
        word: "remove-colors".to_string(),
        fill: None,
        dimmed: view.colors.len() <= 1,
        blink: None,
        action: SheetAction::DropColor,
    });
    lines.push(Line::Row(color_cells));
    lines.push(Line::Rule);
    lines.push(Line::Label(format!("style: {}", view.style.as_str())));
    // The seven styles, the owner's own words (the display names;
    // the file spelling rides its own law in the settings store).
    let style_names: [(AdcStyle, &str); 7] = [
        (AdcStyle::Hexagon, "hexagon"),
        (AdcStyle::Octagon, "octagon"),
        (AdcStyle::Circle, "circle"),
        (AdcStyle::Orion, "orion"),
        (AdcStyle::Rounded, "rounded-square"),
        (AdcStyle::OQs, "oQs"),
        (AdcStyle::Box, "box"),
    ];
    let style_cells: Vec<SheetCell> = style_names
        .iter()
        .map(|(style, name)| {
            let word = if *style == view.style {
                format!("{name} [active]")
            } else {
                (*name).to_string()
            };
            cell(&word, SheetAction::SetStyle(*style))
        })
        .collect();
    lines.push(Line::Row(style_cells));
    lines.push(Line::Rule);
    lines.push(Line::Label(format!("size: {}", view.size_px)));
    lines.push(Line::Row(vec![
        cell("size+", SheetAction::SizeStep(4)),
        cell("size-", SheetAction::SizeStep(-4)),
    ]));
    lines.push(Line::Rule);
    lines.push(Line::Label(format!("fade: {:.1}", view.opacity)));
    lines.push(Line::Row(vec![
        cell("fade+", SheetAction::FadeStep(0.1)),
        cell("fade-", SheetAction::FadeStep(-0.1)),
    ]));
    lines.push(Line::Rule);
    lines.push(Line::Label(format!(
        "oxyzenQ-77ADC: {}",
        view.engine.as_str()
    )));
    let engine_cells: Vec<SheetCell> = [
        AdcEngine::Adaptive,
        AdcEngine::LowLatency,
        AdcEngine::Balance,
    ]
    .iter()
    .map(|engine| {
        let word = if *engine == view.engine {
            format!("{} [active]", engine.as_str())
        } else {
            engine.as_str().to_string()
        };
        cell(&word, SheetAction::SetEngine(*engine))
    })
    .collect();
    lines.push(Line::Row(engine_cells));
    lines.push(Line::Rule);
    // The theme lane: the estate's six plus the zyntralium ports
    // (night-cybergym-7) — one row of cells, a click applying the
    // pair realtime, the ACTIVE one wearing [active]. The window's
    // own panel stays pure black whatever the theme (the owner's
    // law: no color conflicts behind the rows).
    lines.push(Line::Label(format!("theme: {}", view.theme.as_str())));
    let theme_cells: Vec<SheetCell> = crate::settings::AdcTheme::ALL
        .iter()
        .map(|theme| {
            let word = if *theme == view.theme {
                format!("{} [active]", theme.as_str())
            } else {
                theme.as_str().to_string()
            };
            cell(&word, SheetAction::SetTheme(*theme))
        })
        .collect();
    lines.push(Line::Row(theme_cells));
    lines.push(Line::Rule);

    // ── PROGRAM ───────────────────────────────────────────────
    lines.push(Line::Title("PROGRAM".to_string()));
    lines.push(Line::Rule);
    // The canvas row's label names the LIVE output (the machine's
    // own truth, read from the compositor — never a stored guess).
    lines.push(Line::Label(format!(
        "canvas-screen-autodetect: {}x{}",
        view.live.0, view.live.1
    )));
    // The canvas presets: the default plus the owner's adopted
    // customs — the active one wears [active], a click makes a
    // preset active. night-cybergym-4's adaptive law: the
    // add-custom/del-custom cells are GONE — the LIVE output size
    // is the label's own truth, and the coordinate limit is the
    // KERNEL's, not zenictra's.
    let mut canvas_cells: Vec<SheetCell> = Vec::new();
    for preset in &view.canvases {
        let word = if *preset == view.canvas {
            format!("{}x{} [active]", preset.0, preset.1)
        } else {
            format!("{}x{}", preset.0, preset.1)
        };
        canvas_cells.push(cell(&word, SheetAction::SetCanvas(*preset)));
    }
    lines.push(Line::Row(canvas_cells));
    // ── the bubble animation (night-cybergym-13, the owner's ask:
    // "put this animation below the
    // canvas-screen-autodetect button") — the row rides BELOW the canvas
    // presets, exactly where the owner drew it: a label naming the
    // live choice, then the six doors (the oQs first — the
    // default, the luxury one, night-cybergym-16), the active one
    // wearing [active].
    // A click applies REALTIME — the next pressed bubble and cell
    // ride the new motion at once, no reload and no turn-off — and
    // saves with the sheet's dirty flag.
    lines.push(Line::Rule);
    lines.push(Line::Label(format!(
        "bubble-animation: {}",
        view.motion.as_str()
    )));
    let motion_cells: Vec<SheetCell> = crate::settings::AdcMotion::ALL
        .iter()
        .map(|motion| {
            let word = if *motion == view.motion {
                format!("{} [active]", motion.as_str())
            } else {
                motion.as_str().to_string()
            };
            cell(&word, SheetAction::SetMotion(*motion))
        })
        .collect();
    lines.push(Line::Row(motion_cells));
    // ── the opening cinematic (night-cybergym-13, the owner's ask:
    // "put this opening-cinematic below the
    // canvas-screen-autodetect button") — the row rides BELOW the canvas
    // presets, exactly where the owner drew it: a label naming the
    // saved choice, then the two doors (the brand flash first — the
    // default — then the heritage birth), the saved one wearing
    // [active]. A click SAVES the choice at once (the owner's flow:
    // "click the button ... save, turn zenictra off and reload" —
    // the reload the owner's own verb; both openings are startup
    // shapes, naming the next start honestly).
    lines.push(Line::Rule);
    lines.push(Line::Label(format!(
        "opening-cinematic: {}",
        view.opening.as_str()
    )));
    let opening_cells: Vec<SheetCell> = crate::settings::AdcOpening::ALL
        .iter()
        .map(|opening| {
            let word = if *opening == view.opening {
                format!("{} [active]", opening.as_str())
            } else {
                opening.as_str().to_string()
            };
            cell(&word, SheetAction::SetOpening(*opening))
        })
        .collect();
    lines.push(Line::Row(opening_cells));
    // The pinned footer (the frame's bottom bar): the two exit
    // verbs and the VERSION row — dynamic, cut from the package's
    // own version (night-cybergym-7, the owner's ask: "jangan sampai
    // stale/hardcoded harus dynamic ngeikuti package" —
    // env!("CARGO_PKG_VERSION") at compile time, the same constant
    // -V prints; a version bump moves it with the package, never by
    // hand). night-cybergym-10: the dash rule between the verbs and
    // the version row RETIRES — the owner's verdict, "ada stale '-'
    // di bawah button turn-off-zenictra": a bare `-` glyph was
    // decoration left behind by the night-cybergym-7 footer craft,
    // stale the day the rule lines arrived (the sub-box seams are
    // the smooth bars now), and the footer speaks without it. The
    // row the dash occupied leaves with it — the footer is three
    // rows (close, turn-off, version), the pinned band that much
    // shorter, the viewport that much taller.
    // night-cybergym-11, the theme-unified verbs: the owner retired
    // the engraved red and yellow — "the style must now follow the
    // theme, so remove the red and yellow styles — in my view they
    // are out of sync and inconsistent" — close and turn-off-zenictra paint
    // the THEME gradient like every other row (the tone lane is
    // deleted whole; the refusal blink keeps its own pair).
    lines.push(Line::Row(vec![cell("close", SheetAction::CloseWindow)]));
    lines.push(Line::Row(vec![cell(
        "turn-off-zenictra",
        SheetAction::TurnOff,
    )]));
    // The VERSION row (night-cybergym-7, the owner's ask: "jangan
    // sampai stale/hardcoded harus dynamic ngeikuti package"): cut
    // straight from the package's own version at compile time —
    // the same constant info::build::VERSION carries (kept inline
    // so the spike binary's tree needs no info module), a version
    // bump moving it with the package, never by hand.
    lines.push(Line::Label(format!("v{}", env!("CARGO_PKG_VERSION"))));
    lines
}
