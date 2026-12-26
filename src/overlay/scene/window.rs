// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
//! The oxyzenQ-77ADC set-master's geometry — the surface build, its viewport, scroll and origin laws.

use super::*;

/// One label row of the window (night-masterzen-3; night-
/// cybergym-8 carries the SCALE): the word, its plain-text rect
/// (the paint reads it; the hit-test never does), and the paint
/// scale — the oQs size hierarchy's own tier. The NAMED fields
/// are the crate's own law (positional tuples breed transposition
/// bugs; the label rows grew a third field).
pub struct WindowLabel {
    /// The row's word, verbatim — empty on a RULE row (the rule
    /// paints a bar, not a letter; night-cybergym-9).
    pub word: String,
    /// The row's rect (the paint reads it; the hit-test never does).
    pub rect: (i32, i32, i32, i32),
    /// The paint scale — the size tier the row rides: the brand
    /// line and the section titles one notch above the body
    /// (night-cybergym-8, the owner's ask: "jangan disama ratakan
    /// semua" — one flat size is hard to read; a title leads, the
    /// body names).
    pub scale: i32,
    /// The RULE row's own flag (night-cybergym-9): true paints the
    /// smooth 4 px bar across the rect's width (the sub-box gap's
    /// boundary, the resize handle's own craft laid horizontal),
    /// false paints the word's letters. The flag, not the empty
    /// word, is the law — an explicit field, never a stringly
    /// dispatch.
    pub rule: bool,
}

/// The window's whole surface: the panel rect, the header's drag
/// grip, the interactive cells, and the plain-text labels — the
/// shared build the paint and the pointer's hit-test both read.
pub type WindowSurface = (
    (i32, i32, i32, i32),
    (i32, i32, i32, i32),
    Vec<SheetCell>,
    Vec<WindowLabel>,
);

/// Build the oxyzenQ-77ADC window's surface (night-masterzen-3, the
/// owner's engrave): ONE complete floating panel, CENTERED on the
/// canvas — the title and copyright, the [main] / [advanced] /
/// [program] sections, every lane as a label row (the live value,
/// plain text) or a cell row (the click it owns), the cells
/// wrapping within the panel's width. Pure — pinned by the scene
/// tests; the paint and the pointer's hit-test read the SAME cells
/// (one geometry law, two consumers, the sheet's own discipline).
///
/// night-cybergym-4, the frame law: the panel is a FIXED iPhone-like
/// frame — the header (the grip + the banner trio) and the footer
/// (close, turn-off) pinned, the sections scrolling between them
/// under `scroll` (the wheel and the panel-drag lane own it; the
/// paint clips the viewport, the hit-test honors it, and the footer
/// cells are the vec's LAST [`SHEET_FOOTER_CELLS`] so the guard can
/// name them).
pub fn window_surface(
    view: &WindowView,
    width: i32,
    height: i32,
    origin: (i32, i32),
    scroll: i32,
) -> WindowSurface {
    use crate::settings::{AdcEngine, AdcStyle};
    let pill_scale = ((SHEET_ROW_H - 8) / 7).max(1);
    // The cell's width from its word — the pill's own law (the box
    // never drifts from the text it centers).
    let cell_w = |word: &str| (word.chars().count() as i32 * 6 - 1).max(1) * pill_scale + 16;
    // The label's width from its word at the row's own scale — the
    // plain-text twin, tier-aware since night-cybergym-8.
    let label_w = |word: &str, scale: i32| word.chars().count() as i32 * 6 * scale;
    // The oQs size hierarchy's tiers (night-cybergym-8, the
    // owner's ask: "pastikan sesuaikan sizenya — jangan disama
    // ratakan semua, bahaya bisa sulit dibaca"): the body rides
    // pill_scale (the cells' own size, one glyph law for the row
    // and its verb), and the TITLES ride one tier up — the brand
    // line, the section markers — so the eye finds the group
    // before it reads the row. A tier lower than the body would
    // read as a whisper (5x7 at scale 1 is 7 px — unreadable);
    // the hierarchy is two tiers, lead and body.
    let title_scale = pill_scale + 1;

    // The lines of the panel: a label paints its plain text (the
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
    // The panel's FIXED frame (night-cybergym-4, the owner's
    // iPhone-screen law): the width reduced ~12 px and the height
    // halved from the cybergym-3 frame — 553 wide (the even-law
    // rounds the panel to 554) and 530 tall, positioned at the
    // canvas's CENTER like a phone screen. The frame is FIXED on
    // BOTH axes now: content NEVER grows or shrinks it — a taller
    // estate SCROLLS inside the viewport below, it never resizes
    // the window (the cybergym-3 "content may grow it" half died
    // with the scroll law: a bub-50 estate rides the same frame a
    // four-bubble one does).
    let content_w = SHEET_CONTENT_FLOOR_W;
    let panel_w = content_w + 2 * SHEET_PAD;
    // The panel rides an EVEN width (the owner's engrave: the window
    // stands at the canvas's CENTER — an odd panel would sit a
    // half-pixel left of it on every even canvas).
    let panel_w = panel_w + (panel_w & 1);
    // The height rides the same even law. night-cybergym-5, the
    // owner's height-only resize: the panel's height is the view's
    // own override when the owner has dragged the bottom grip —
    // clamped to the band — else the phone-screen floor. The WIDTH
    // is never resizable (the fixed-frame law); the content scrolls
    // whatever the height.
    let panel_h_base = view
        .panel_height
        .unwrap_or(SHEET_PANEL_FLOOR_H)
        .clamp(SHEET_PANEL_MIN_H, SHEET_PANEL_MAX_H);
    let panel_h = panel_h_base + (panel_h_base & 1);

    // The ORIGIN is the caller's law (night-cybergym-3, the
    // drag-by-header ask): the parked place from the config, else
    // the canvas's CENTER — clamped on screen with a standing
    // margin, never past the edges.
    let margin = 12;
    let x = origin
        .0
        .clamp(margin, (width - panel_w - margin).max(margin));
    let y = origin
        .1
        .clamp(margin, (height - panel_h - margin).max(margin));

    // The frame's own zones (night-cybergym-4, the scroll law): the
    // FIXED header (the grip + the banner trio — the window's own
    // chrome, never scrolled), the SCROLLING viewport (the
    // sections), and the FIXED footer (close and turn-off — always
    // reachable whatever the scroll, the phone-screen bottom-bar
    // law).
    let header_h = (SHEET_HEADER_ROWS * SHEET_ROW_H) + ((SHEET_HEADER_ROWS - 1) * SHEET_GAP);
    let footer_h = (SHEET_FOOTER_ROWS * SHEET_ROW_H) + ((SHEET_FOOTER_ROWS - 1) * SHEET_GAP);
    // The viewport's own band is [`window_viewport`]'s law — the
    // paint and the hit-test both read it from the panel rect (one
    // geometry law, two consumers), never from a local here.
    let viewport_top = y + SHEET_PAD + header_h + SHEET_GAP;

    // The placement pass: the grip records its strip rect (the drag
    // handle's hit zone), the labels record their plain-text rects
    // (the paint reads them; the hit-test never does), the cells
    // carry their rects. The header rides the top, the content
    // begins at the viewport's top MINUS the scroll, and the footer
    // pins to the frame's bottom whatever the scroll.
    let header_len = SHEET_HEADER_ROWS as usize;
    let footer_start = lines.len().saturating_sub(SHEET_FOOTER_ROWS as usize);
    let mut out: Vec<SheetCell> = Vec::new();
    let mut labels: Vec<WindowLabel> = Vec::new();
    let mut grip = (0, 0, 0, 0);
    let mut cy = y + SHEET_PAD;
    for (index, line) in lines.iter().enumerate() {
        if index == header_len && index < footer_start {
            // The content's own start: the viewport's top, the scroll
            // riding above it (rows scrolled past the top keep their
            // true rects — the paint clips, the hit-test honors the
            // viewport, nothing hidden ever fires).
            cy = viewport_top - scroll.max(0);
        }
        if index == footer_start {
            // The footer's pin: the frame's bottom whatever the
            // scroll — close and turn-off are always on screen.
            cy = y + panel_h - SHEET_PAD - footer_h;
        }
        match line {
            Line::Grip => {
                // The whole first row, content-wide: the handle.
                grip = (x + SHEET_PAD, cy, content_w, SHEET_ROW_H);
            }
            Line::Label(word) => {
                labels.push(WindowLabel {
                    word: word.clone(),
                    rect: (x + SHEET_PAD, cy, label_w(word, pill_scale), SHEET_ROW_H),
                    scale: pill_scale,
                    rule: false,
                });
            }
            Line::Title(word) => {
                labels.push(WindowLabel {
                    word: word.clone(),
                    rect: (x + SHEET_PAD, cy, label_w(word, title_scale), SHEET_ROW_H),
                    scale: title_scale,
                    rule: false,
                });
            }
            Line::Rule => {
                // The rule's slot: one full row, the bar riding its
                // vertical center — the slack above and below the
                // 4 px bar is the gap the eye reads as the sub-box
                // boundary (night-cybergym-9). The bar spans the
                // content's width; the paint clips the scrollable
                // ones to the viewport (the label loop's own law).
                labels.push(WindowLabel {
                    word: String::new(),
                    rect: (x + SHEET_PAD, cy, content_w, SHEET_ROW_H),
                    scale: pill_scale,
                    rule: true,
                });
            }
            Line::Row(cells) => {
                let mut cx = x + SHEET_PAD;
                for c in cells {
                    if cx > x + SHEET_PAD && cx + c.rect.2 > x + SHEET_PAD + content_w {
                        cx = x + SHEET_PAD;
                        cy += SHEET_ROW_H + SHEET_GAP;
                    }
                    let mut placed = c.clone();
                    placed.rect.0 = cx;
                    placed.rect.1 = cy;
                    out.push(placed);
                    cx += c.rect.2 + SHEET_GAP;
                }
            }
        }
        cy += SHEET_ROW_H + SHEET_GAP;
    }
    ((x, y, panel_w, panel_h), grip, out, labels)
}

/// The window frame's scrollable band, absolute (top, bottom) — the
/// viewport the paint clips to and the hit-test honors. Pure over
/// the panel rect; the tests pin it against the frame constants.
pub fn window_viewport(panel: (i32, i32, i32, i32)) -> (i32, i32) {
    let (_x, y, _w, h) = panel;
    let header_h = (SHEET_HEADER_ROWS * SHEET_ROW_H) + ((SHEET_HEADER_ROWS - 1) * SHEET_GAP);
    let footer_h = (SHEET_FOOTER_ROWS * SHEET_ROW_H) + ((SHEET_FOOTER_ROWS - 1) * SHEET_GAP);
    (
        y + SHEET_PAD + header_h + SHEET_GAP,
        // night-cybergym-10: the floor side rides its own gap — the
        // band between the viewport's floor (the night-cybergym-9
        // border line's home) and the footer's top is the footer
        // gap, wider than the content's 5 px seams. The 4 px bar
        // rides the band's top; the rest is clean air above the
        // close button — the owner's ask, "leave a gap above the
        // close button so it never collides with the border line":
        // the old 5 px seam left ONE pixel between the bar's bottom
        // edge and the close row's top, the eye read it as a
        // collision.
        y + h - SHEET_PAD - footer_h - SHEET_FOOTER_GAP,
    )
}

/// The scroll's own ceiling (night-cybergym-4): the content height
/// above the viewport's bottom, at scroll zero — the last content
/// row's bottom edge minus the viewport's floor, never below zero
/// (short content never scrolls). Pure; the wheel and drag lanes
/// clamp against this, and every content change re-clamps the live
/// scroll (a del-bubble must never leave the window scrolled past
/// its own end). The measure counts EVERY content row, wherever the
/// zero-scroll placement left it — a row placed below the viewport
/// (clipped by the paint, guarded by the hit-test) is exactly the
/// row the ceiling exists to reach; only the FOOTER cells (the
/// vec's LAST [`SHEET_FOOTER_CELLS`], the pinned pair) stand
/// outside the measure — they never move with the scroll.
pub fn window_scroll_max(view: &WindowView, width: i32, height: i32) -> i32 {
    let (panel, _grip, cells, labels) = window_surface(view, width, height, (0, 0), 0);
    let (_viewport_top, viewport_bottom) = window_viewport(panel);
    // The footer's boundary in the cells vec: the LAST
    // SHEET_FOOTER_CELLS cells are the pinned footer — everything
    // before them is scrolling content, wherever it was placed.
    let footer_from = cells.len().saturating_sub(SHEET_FOOTER_CELLS);
    // The footer's own labels (night-cybergym-7, narrowed by
    // night-cybergym-10: the version row — the dash label retired
    // with its row) are pinned chrome — the LAST
    // SHEET_FOOTER_LABELS labels stand outside the scroll's
    // measure, INDEX-based (a deep content label sits below the
    // footer band at scroll zero too — geometry would misread
    // it); the banner trio rides the header, far above the floor.
    let footer_labels_from = labels.len().saturating_sub(SHEET_FOOTER_LABELS);
    let content_extent = cells
        .iter()
        .enumerate()
        .filter(|(index, _)| *index < footer_from)
        .map(|(_, c)| c.rect)
        .chain(
            labels
                .iter()
                .enumerate()
                .filter(|(index, _)| *index < footer_labels_from)
                .map(|(_, label)| label.rect),
        )
        .map(|rect| rect.1 + rect.3)
        .max()
        .unwrap_or(viewport_bottom);
    (content_extent - viewport_bottom).max(0)
}

/// The window's default origin (night-cybergym-3, the
/// drag-by-header law): the config's PARKED place clamped on screen,
/// else the canvas's CENTER — the same standing margin the surface's
/// own clamp carries. Pure — the tests pin both halves.
pub fn window_origin(
    parked: Option<(i32, i32)>,
    width: i32,
    height: i32,
    panel_w: i32,
    panel_h: i32,
) -> (i32, i32) {
    let margin = 12;
    let clamp = |(x, y): (i32, i32)| {
        (
            x.clamp(margin, (width - panel_w - margin).max(margin)),
            y.clamp(margin, (height - panel_h - margin).max(margin)),
        )
    };
    parked
        .map(clamp)
        .unwrap_or_else(|| clamp(((width - panel_w) / 2, (height - panel_h) / 2)))
}

/// The centered build (the tests' seam and the first-open's shape
/// before a park): the surface at the canvas's center, the same
/// clamp the origin law carries.
pub fn window_surface_centered(view: &WindowView, width: i32, height: i32) -> WindowSurface {
    let probe = window_surface(view, width, height, (0, 0), 0);
    let (panel_w, panel_h) = (probe.0.2, probe.0.3);
    let origin = window_origin(None, width, height, panel_w, panel_h);
    window_surface(view, width, height, origin, 0)
}

/// The centered surface AT a scroll offset (the scroll lane's own
/// seam — the tests pin the scrolled rows against it).
pub fn window_surface_centered_at(
    view: &WindowView,
    width: i32,
    height: i32,
    scroll: i32,
) -> WindowSurface {
    let probe = window_surface(view, width, height, (0, 0), 0);
    let (panel_w, panel_h) = (probe.0.2, probe.0.3);
    let origin = window_origin(None, width, height, panel_w, panel_h);
    window_surface(view, width, height, origin, scroll)
}
