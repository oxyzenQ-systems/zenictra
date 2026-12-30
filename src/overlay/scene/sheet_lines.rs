// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
//! The oQs-control's LINES — every row the panel shows, built from the view: the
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

// The lines of the panel: a label paints its plain text (the
// live value a row names), a row carries its interactive cells,
// a TITLE paints one tier up (night-cybergym-8, the oQs
// size hierarchy — the brand line and the section markers
// lead at their own size, the body rows name at theirs), and a
// RULE paints the smooth gap line the sub-boxes ride
// (night-cybergym-9, the owner's ask: "the content has a
// gap/border sub-box ... use a smooth line like the
// bottom-border indicator's style").
pub(super) enum Line {
    /// The header's drag grip (the owner's "----------" strip:
    /// the whole row is the handle that moves the window; since
    /// night-cybermaster-4 the handle is the whole header block,
    /// this row and the title together - `window_surface` records
    /// the block's rect on this row).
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
    /// The debug indicator row (night-cybercryo-21, the owner's
    /// "indicator kalo salah input itu blink yellow"): the debug
    /// word paints the refusal's YELLOW while its blip stands,
    /// the letter ink while nothing is refused — the indicator
    /// itself answers a wrong input, beside the field's own box.
    Debug(String),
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
        active: false,
        action,
    };
    // night-cafe-5, the silent state (the owner's Option B pick):
    // the row's LIVE cell — the word suffix retired, the 2 px
    // live-color underline answers.
    let live = |word: &str, action: SheetAction| SheetCell {
        rect: (0, 0, cell_w(word), SHEET_ROW_H),
        word: word.to_string(),
        fill: None,
        dimmed: false,
        blink: None,
        active: true,
        action,
    };

    // The active session's own word (the owner's [active]
    // notation, the mark the eye follows).
    let session_active = view
        .active_session
        .clone()
        .unwrap_or_else(|| "live".to_string());

    let mut lines: Vec<Line> = Vec::new();
    // The banner (night-cybergym-3's trio, narrowed at
    // night-caffeine-2 by the owner's ask: "sekalian hapus
    // copyright (c) 2026 rezky_nightky (oxyzenQ)" — the copyright
    // row retired whole, the author's name lives in the version
    // footer now): the GRIP row (the drag handle — press it
    // anywhere to move the window), the product line on the TITLE
    // tier (night-cybergym-8, the oQs size hierarchy — the brand
    // leads the window at the title size), and the RULE
    // (night-cybergym-9's smooth bar) as the sub-box estate's top
    // boundary, standing where it stood. The header band itself
    // paints no grey anymore — the drag strip reads as the panel's
    // own black (the owner's ask: consistent with the parent).
    lines.push(Line::Grip);
    // night-cafe-3, the owner's rename: the window's header names
    // what the panel IS — the oQs-control's control surface. The
    // old product tagline ("zenictra, A realtime setup.") stays
    // the CLI banner's own word (its own surface, on.rs's lane);
    // the window's title is the control center's own name.
    lines.push(Line::Title("zenictra oQs-control".to_string()));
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
    // live count over the 50-key domain's ceiling — the slot law's
    // own indicator (the estate saves up to fifty bubbles).
    lines.push(Line::Label(format!(
        "list-bubble-keys: {}/{}",
        view.bubble_keys.len(),
        crate::keys::DOMAIN_SIZE
    )));
    // The guide row (night-cybercryo-2, the owner's new simple
    // layout): one comment line naming the flow — click a key row
    // to select it, click confirm to save the setting. The guide
    // is a LABEL (plain ink, never a button).
    lines.push(Line::Label(
        "// click a key row, then confirm to save".to_string(),
    ));
    // The selection's law (night-cybercryo-2): the row the edit
    // rides — the clicked key row writes it into the view (the
    // default 1 while nothing stands), the selected row carrying
    // the bracket mark so the owner's eye reads the target at
    // rest ("[key-1: a]"). An out-of-range number marks nothing
    // (the selected indicator below paints the honest dash).
    let selected = view.selected_key;
    for (index, key) in view.bubble_keys.iter().enumerate() {
        let word = if index + 1 == selected {
            format!("[key-{}: {}]", index + 1, key.file_spelling())
        } else {
            format!("key-{}: {}", index + 1, key.file_spelling())
        };
        lines.push(Line::Row(vec![SheetCell {
            rect: (0, 0, cell_w(&word), SHEET_ROW_H),
            word,
            fill: None,
            dimmed: false,
            blink: None,
            active: false,
            action: SheetAction::SelectKeyRow(index + 1),
        }]));
    }
    // The selected indicator (night-cybercryo-2): the row the form
    // rides, named plainly — "selected key: 1" under the rows it
    // names; the honest dash while the typed number stands out of
    // range.
    let selected_word = if selected >= 1 && selected <= view.bubble_keys.len() {
        format!("{selected}")
    } else {
        "-".to_string()
    };
    lines.push(Line::Label(format!("selected key: {selected_word}")));
    // The keys lane's virtual keyboard (night-cybercryo-2, the
    // owner's shared grammar; night-cybercryo-21's flow): the guide
    // naming the change flow, then the shared block — the input
    // field, the grid (the arrows included), the LIVE debug
    // indicator, and confirm / del as the verbs. The key-x row is
    // the lane's arm; the old verify button retired.
    kbd_block::kbd_block(
        &mut lines,
        view,
        KbdLane::Keys,
        "// type the new key e.g \"a\" for bubble 1",
        &[
            ("confirm", SheetAction::KbdConfirm),
            ("del", SheetAction::KbdDel),
        ],
    );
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
            active: false,
            action: SheetAction::AddBubble,
        },
        SheetCell {
            rect: (0, 0, cell_w("del-bubble-"), SHEET_ROW_H),
            word: "del-bubble-".to_string(),
            fill: None,
            dimmed: view.bubble_keys.is_empty(),
            blink: None,
            active: false,
            action: SheetAction::DelBubble,
        },
    ]));
    // The session estate (night-cybercryo-2, the owner's new simple
    // layout): the live-or-named indicator, the rows as buttons
    // (a click loads, realtime), then the shared virtual-keyboard
    // block — same grammar as the keys page: guide, input field,
    // grid, debug, and the two verbs. The shared blocks come from
    // one builder (the same law painted three times over three
    // lanes, one place).
    lines.push(Line::Rule);
    lines.push(Line::Label(format!("session: {session_active}")));
    // The named sessions: one pill each, the active one wears the
    // [active] mark, a click loads its layout.
    let mut session_cells: Vec<SheetCell> = Vec::new();
    for name in &view.sessions {
        if Some(name) == view.active_session.as_ref() {
            session_cells.push(live(name, SheetAction::LoadSession(name.clone())));
        } else {
            session_cells.push(cell(name, SheetAction::LoadSession(name.clone())));
        }
    }
    if !session_cells.is_empty() {
        lines.push(Line::Row(session_cells));
    }
    // The session lane's virtual keyboard (night-cybercryo-2; the
    // owner's corrected flow, night-cybercryo-21): the SAME grammar
    // the keys page rides — the input field, the grid, the LIVE
    // debug indicator — with the lane's three verbs: add-session
    // ARMS the keyboard, save-session commits the typed name,
    // del-session erases a wrong input (or, with nothing typed,
    // the active session).
    kbd_block::kbd_block(
        &mut lines,
        view,
        KbdLane::Session,
        "// type the session name e.g \"my pubg-v2\"",
        &[
            ("add-session", SheetAction::AddSession),
            ("save-session", SheetAction::SaveSession),
            ("del-session", SheetAction::DelSession),
        ],
    );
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
    // The color indicator (night-cybercryo-2, the owner's law):
    // "color: #a855f7" — the LIVE color, spelled #rrggbb, with the
    // DEFAULT branding color named as the one slot that never
    // drops (the floor law the del-colors dim carries).
    let color_word = if view.color.to_hex() == crate::config::DEFAULT_GRADIENT_START {
        format!("color: {} (default, never removed)", view.color.to_hex())
    } else {
        format!("color: {}", view.color.to_hex())
    };
    lines.push(Line::Label(color_word));
    // The active color dot (night-cybercryo-2, the owner's
    // indicator + button): a mini box like every other button,
    // filled with the LIVE color — the switchable realtime door
    // (a press cycles to the next saved color, wrapping), the
    // fill moving the moment the color does ("if I fill white,
    // the box turns white" — the fill IS the value).
    lines.push(Line::Row(vec![SheetCell {
        rect: (0, 0, SHEET_SWATCH_W, SHEET_ROW_H),
        word: String::new(),
        fill: Some(view.color),
        dimmed: false,
        blink: None,
        active: false,
        action: SheetAction::CycleColor,
    }]));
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
            active: false,
            action: SheetAction::SetColor(*color),
        });
    }
    if !color_cells.is_empty() {
        lines.push(Line::Row(color_cells));
    }
    // The color lane's virtual keyboard (night-cybercryo-2; the
    // owner's corrected flow, night-cybercryo-21): the SAME shared
    // grammar, the lane's own guide naming the hex format, and the
    // three verbs — add-colors ARMS the keyboard, save-colors
    // commits the hex, del-colors erases a wrong input (or, with
    // nothing typed, frees the active slot). The deprecated `type`
    // button stays retired; `remove-colors` stays renamed.
    kbd_block::kbd_block(
        &mut lines,
        view,
        KbdLane::Color,
        "// type a color e.g \"#a855f7\", save-colors",
        &[
            ("add-colors", SheetAction::AddColors),
            ("save-colors", SheetAction::SaveColors),
            ("del-colors", SheetAction::DropColor),
        ],
    );
    lines.push(Line::Rule);
    lines.push(Line::Label(format!(
        "button-style: {}",
        view.style.as_str()
    )));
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
            if *style == view.style {
                live(name, SheetAction::SetStyle(*style))
            } else {
                cell(name, SheetAction::SetStyle(*style))
            }
        })
        .collect();
    lines.push(Line::Row(style_cells));
    lines.push(Line::Rule);
    lines.push(Line::Label(format!("button-size: {}", view.size_px)));
    lines.push(Line::Row(vec![
        cell("size+", SheetAction::SizeStep(4)),
        cell("size-", SheetAction::SizeStep(-4)),
    ]));
    lines.push(Line::Rule);
    lines.push(Line::Label(format!("button-fade: {:.1}", view.opacity)));
    lines.push(Line::Row(vec![
        cell("fade+", SheetAction::FadeStep(0.1)),
        cell("fade-", SheetAction::FadeStep(-0.1)),
    ]));
    lines.push(Line::Rule);
    lines.push(Line::Label(format!(
        "oQs-ZADC engine: {}",
        view.engine.as_str()
    )));
    let engine_cells: Vec<SheetCell> = [
        AdcEngine::Adaptive,
        AdcEngine::LowLatency,
        AdcEngine::Balance,
    ]
    .iter()
    .map(|engine| {
        if *engine == view.engine {
            live(engine.as_str(), SheetAction::SetEngine(*engine))
        } else {
            cell(engine.as_str(), SheetAction::SetEngine(*engine))
        }
    })
    .collect();
    lines.push(Line::Row(engine_cells));
    lines.push(Line::Rule);
    // The theme lane: the estate's six plus the zyntralium ports
    // (night-cybergym-7) and the measured themes (night-cafe-8, the
    // aurora/storm pair and the Tron: Legacy pair) — one row of
    // cells (wrapping inside the fixed frame's own wrap law), a
    // click applying the
    // pair realtime, the ACTIVE one wearing [active]. The window's
    // own panel stays pure black whatever the theme (the owner's
    // law: no color conflicts behind the rows).
    // night-kafein-1, the owner's catch: the [active] mark and the
    // label follow the LIVE color, never the last saved theme word
    // — a custom grey set through the color lane leaves every
    // theme cell plain and the label names the custom look, while
    // a theme click (whose law sets the color to the pair's start)
    // lights its own cell. The stale `oQs [active]` on a grey
    // estate dies here.
    let live_theme = crate::settings::AdcTheme::for_color(view.color);
    let theme_word = match live_theme {
        Some(theme) => theme.as_str().to_string(),
        None => "custom".to_string(),
    };
    lines.push(Line::Label(format!("theme: {theme_word}")));
    let theme_cells: Vec<SheetCell> = crate::settings::AdcTheme::ALL
        .iter()
        .map(|theme| {
            if Some(*theme) == live_theme {
                live(theme.as_str(), SheetAction::SetTheme(*theme))
            } else {
                cell(theme.as_str(), SheetAction::SetTheme(*theme))
            }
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
        let word = format!("{}x{}", preset.0, preset.1);
        if *preset == view.canvas {
            canvas_cells.push(live(&word, SheetAction::SetCanvas(*preset)));
        } else {
            canvas_cells.push(cell(&word, SheetAction::SetCanvas(*preset)));
        }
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
            if *motion == view.motion {
                live(motion.as_str(), SheetAction::SetMotion(*motion))
            } else {
                cell(motion.as_str(), SheetAction::SetMotion(*motion))
            }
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
            if *opening == view.opening {
                live(opening.as_str(), SheetAction::SetOpening(*opening))
            } else {
                cell(opening.as_str(), SheetAction::SetOpening(*opening))
            }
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
    // The VERSION rows (night-cybergym-7's dynamic law, completed
    // at night-caffeine-2 by the owner's ask: the copyright retired
    // from the header, the identity moves to the footer —
    // "v1.0.0 (id commit) by rezky_nightky (oxyzenQ)"): the
    // package's own version and the build's own commit hash, both
    // cut at compile time (build.rs's GIT_HASH, the same constant
    // info::build::build_hash reads — kept INLINE so the spike
    // binary's tree needs no info module, the version row's own
    // precedent), followed by the author's own line. A
    // version bump moves the pair with the package, every commit
    // moves the hash, never by hand — and the author's name rides
    // the same estate the copyright once owned.
    lines.push(Line::Label(format!(
        "v{} ({})",
        env!("CARGO_PKG_VERSION"),
        option_env!("GIT_HASH").unwrap_or("unknown")
    )));
    lines.push(Line::Label("by rezky_nightky (oxyzenQ)".to_string()));
    lines
}
