// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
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
    /// A row the BODY centers on the panel's midline (night-engrave-1,
    /// the owner's word: the exit verbs ride INSIDE the sub-box now,
    /// "for position keep center") — the footer's own centering law
    /// carried into the content for the rows that ask for it; every
    /// other body row keeps the left-to-right law.
    Centered(Vec<SheetCell>),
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
    // scroll reads). night-cybermaster-5, the owner's revision of
    // the gap lines: a rule separates GROUPS and nothing else — the
    // rule between the save row and the float door, and the six
    // that stood between every two look rows, are gone (too many
    // bars cut the blackhole backdrop the owner watches) ─────────
    lines.push(Line::Title("MAIN".to_string()));
    lines.push(Line::Rule);
    // The owner's vertical order (night-cybergym-5, carried): the
    // save FIRST — the row the flow touches most — then the float
    // door under it; one group since night-cybermaster-5.
    lines.push(Line::Row(vec![cell("save-setup", SheetAction::SaveSetup)]));
    lines.push(Line::Row(vec![cell(
        "setup-float-position",
        SheetAction::SetupFloat,
    )]));
    lines.push(Line::Rule);
    // The guide rows (night-cybercryo-2's one comment line, the
    // owner's two since night-cybermaster-5): the flow named before
    // the rows it rides — click a key row and confirm to save; click
    // add-bubble+ when there is no key row yet. LABELS (plain ink,
    // never buttons).
    lines.push(Line::Label(
        "// click a key row, then confirm to save".to_string(),
    ));
    lines.push(Line::Label(
        "// click add-bubble+ if no key row exists".to_string(),
    ));
    // The counter (night-cybergym-7, the owner's own word): the
    // live count over the 50-key domain's ceiling — the slot law's
    // own indicator (the estate saves up to fifty bubbles).
    lines.push(Line::Label(format!(
        "list-bubble-keys: {}/{}",
        view.bubble_keys.len(),
        crate::keys::DOMAIN_SIZE
    )));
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
        &["// type a new key e.g a for bubble number 1"],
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
    // grid, debug, and the three verbs in the owner's order since
    // night-cybermaster-5 (add-session ARMS the keyboard,
    // del-session erases a wrong input — or, with nothing typed,
    // the active session —, save-session commits the typed name).
    // The shared blocks come from one builder (the same law painted
    // three times over three lanes, one place).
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
    kbd_block::kbd_block(
        &mut lines,
        view,
        KbdLane::Session,
        &[
            "// type the session name e.g pubg-1",
            "// click add-session first to type",
        ],
        &[
            ("add-session", SheetAction::AddSession),
            ("del-session", SheetAction::DelSession),
            ("save-session", SheetAction::SaveSession),
        ],
    );
    // The session group's own closing rule (night-cybergym-9, the
    // owner's report: "bagian ADVANCED section tertimpa session
    // live" — the ADVANCED title stood glued to the del-session
    // row, no boundary between the groups): the group boundary
    // every other seam carries.
    lines.push(Line::Rule);

    // ── ADVANCED ──────────────────────────────────────────────
    lines.push(Line::Title("ADVANCED".to_string()));
    lines.push(Line::Rule);
    // The color indicator (night-cybercryo-2, the owner's law):
    // "color: #a855f7" — the LIVE color, spelled #rrggbb, and
    // nothing else (the "(default, never removed)" suffix retired
    // at night-cybermaster-5 on the owner's sketch: the del-color
    // dim carries that floor, a word never had to).
    lines.push(Line::Label(format!("color: {}", view.color.to_hex())));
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
    // grammar, the lane's own two guides (the hex format, the
    // unknown-format verdict), and the three verbs in the owner's
    // singular since night-cybermaster-5 — add-color ARMS the
    // keyboard, del-color erases a wrong input (or, with nothing
    // typed, frees the active slot), save-color commits the hex.
    // Three guides since the owner's sketch: the hex and its
    // commit verb, the arm step, the unknown format's verdict.
    // The deprecated `type` button stays retired.
    kbd_block::kbd_block(
        &mut lines,
        view,
        KbdLane::Color,
        &[
            "// type a color e.g #a855f7, then save-color",
            "// click add-color first to type",
            "// an unknown format is ignored (a warning)",
        ],
        &[
            ("add-color", SheetAction::AddColors),
            ("del-color", SheetAction::DropColor),
            ("save-color", SheetAction::SaveColors),
        ],
    );
    // ── the look group (night-cybermaster-5: ONE group, no rule
    // between its rows — the style, the size, the fade, the theme,
    // the bubble animation and the opening cinematic, in the
    // owner's order) ──────────────────────────────────────────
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
    lines.push(Line::Label(format!("button-size: {}", view.size_px)));
    lines.push(Line::Row(vec![
        cell("size+", SheetAction::SizeStep(4)),
        cell("size-", SheetAction::SizeStep(-4)),
    ]));
    lines.push(Line::Label(format!("button-fade: {:.1}", view.opacity)));
    lines.push(Line::Row(vec![
        cell("fade+", SheetAction::FadeStep(0.1)),
        cell("fade-", SheetAction::FadeStep(-0.1)),
    ]));
    // The theme lane: the estate's six plus the zyntralium ports
    // (night-cybergym-7) and the measured themes (night-cafe-8, the
    // aurora/storm pair and the Tron: Legacy pair) — one row of
    // cells (wrapping inside the fixed frame's own wrap law), a
    // click applying the pair realtime, the ACTIVE one wearing the
    // silent mark. The window's own panel stays pure black whatever
    // the theme (the owner's law: no color conflicts behind the
    // rows). night-kafein-1, the owner's catch: the mark and the
    // label follow the LIVE color, never the last saved theme word
    // — a custom grey set through the color lane leaves every
    // theme cell plain and the label names the custom look, while
    // a theme click (whose law sets the color to the pair's start)
    // lights its own cell.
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
    // The bubble animation (night-cybergym-13): a label naming the
    // live choice, then the six doors (the oQs first — the default,
    // the luxury one, night-cybergym-16), the active one wearing
    // the silent mark. A click applies REALTIME — the next pressed
    // bubble and cell ride the new motion at once, no reload and no
    // turn-off — and saves with the sheet's dirty flag. It rides in
    // the look group since night-cybermaster-5 (it stood under the
    // canvas row before).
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
    // The opening cinematic (night-cybergym-13): a label naming the
    // saved choice, then the doors (the brand flash first — the
    // default — then the laser, then the heritage birth), the saved
    // one wearing the mark. A click SAVES the choice at once (the
    // owner's flow: "click the button ... save, turn zenictra off
    // and reload" — the reload the owner's own verb; every opening
    // is a startup shape, naming the next start honestly).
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
    lines.push(Line::Rule);

    // ── MASTER (the owner's rename of the old PROGRAM section,
    // night-cybermaster-5) ────────────────────────────────────
    lines.push(Line::Title("MASTER".to_string()));
    lines.push(Line::Rule);
    // The canvas row is an INDICATOR alone (night-cybermaster-5, the
    // owner's word: autodetect canvas screen is an indicator now —
    // no button switches between screens any more, because zenictra
    // is adaptive and nothing about the screen size needs editing):
    // the label names the LIVE output, the machine's own truth read
    // from the compositor — never a stored guess — and no cell
    // rides under it. The preset pills night-cybergym-4 left (and
    // the adoption cells it retired before them) are gone with
    // their action; the file's preset table stays the sealed file's
    // own lane, read by the settings law, switched by nothing.
    lines.push(Line::Label(format!(
        "autodetect-canvas-screen: {}x{}",
        view.live.0, view.live.1
    )));
    // The engine tune (the oQs-ZADC profile — the owner's word for
    // the row since night-cybermaster-5): the label names the live
    // profile, the three doors carry their file spellings, the live
    // one wearing the silent mark.
    lines.push(Line::Label(format!(
        "oQs-ZADC engine tune: {}",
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
    // The exit group (night-engrave-1, the owner's word: the close
    // and turn-off-zenictra buttons belong INSIDE the sub-box, not
    // bare above the footer's copyright rows — "for position keep
    // center"). The group opens with its own rule like every group
    // (a rule separates GROUPS), the owner's parting guide leads
    // (night-cybermaster-5's word kept: turn-off-zenictra is the
    // rest — the goodbye plays and the overlay leaves the desktop),
    // and the two verbs ride as CENTERED rows: they scroll with the
    // content like every body cell, and the hit-test's viewport
    // guard owns them (a verb scrolled out of the stage fires
    // nothing). night-cybergym-11's theme-unified verbs stand: both
    // paint the THEME gradient like every other row.
    lines.push(Line::Rule);
    lines.push(Line::Label(
        "// click turn-off-zenictra for a rest".to_string(),
    ));
    lines.push(Line::Centered(vec![cell(
        "close",
        SheetAction::CloseWindow,
    )]));
    lines.push(Line::Centered(vec![cell(
        "turn-off-zenictra",
        SheetAction::TurnOff,
    )]));
    // The pinned footer (the frame's bottom bar): the VERSION rows
    // alone — dynamic, cut from the package's own version
    // (night-cybergym-7, the owner's ask: "jangan sampai
    // stale/hardcoded harus dynamic ngeikuti package" —
    // env!("CARGO_PKG_VERSION") at compile time, the same constant
    // -V prints; a version bump moves it with the package, never by
    // hand). The gap line that once stood between the verbs and the
    // version rows left with the verbs: the viewport's floor bar is
    // the seam now, and a second bar a row under it would read as a
    // doubled line.
    // The VERSION rows (night-cybergym-7's dynamic law, completed
    // at night-caffeine-2 by the owner's ask: the copyright retired
    // from the header, the identity moves to the footer —
    // "v1.0.0 (id commit) by rezky_nightky (oxyzenQ)"): the
    // package's own version and the build's own commit hash, both
    // cut at compile time (build.rs's GIT_HASH, the same constant
    // info::build::build_hash reads), followed by the author's own
    // line. A version bump moves the pair with the package, every
    // commit moves the hash, never by hand — and the author's name
    // rides the same estate the copyright once owned.
    lines.push(Line::Label(format!(
        "v{} ({})",
        env!("CARGO_PKG_VERSION"),
        option_env!("GIT_HASH").unwrap_or("unknown")
    )));
    lines.push(Line::Label("by rezky_nightky (oxyzenQ)".to_string()));
    lines
}
