// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
//! The oQs-ZADC oQs-control's geometry — the surface build, its viewport, scroll and origin laws.

use super::sheet_lines::{Line, label_w, pill_scale, sheet_lines};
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
    /// The DEBUG row's own flag (night-cybercryo-21): true paints
    /// the word in the refusal's yellow while the keyboard form's
    /// blip stands, the letter ink otherwise. The flag, never a
    /// stringly dispatch on the word.
    pub blink: bool,
}

/// The window's whole surface: the panel rect, the header's drag
/// grip (the WHOLE header block since night-cybermaster-4 - the grip
/// row, the title and the header's rule), the interactive cells, and
/// the plain-text labels — the shared build the paint and the
/// pointer's hit-test both read.
pub type WindowSurface = (
    (i32, i32, i32, i32),
    (i32, i32, i32, i32),
    Vec<SheetCell>,
    Vec<WindowLabel>,
);

/// The viewport's two BOUNDARY bars (night-cafe-6) as (x, y, w, h)
/// rects: entry 0 the CEILING (the header's own rule), entry 1 the
/// FLOOR (the footer's line) — `window_rule_bars`.
pub type RuleBars = [(i32, i32, i32, i32); 2];

/// Build the oQs-ZADC window's surface (night-masterzen-3, the
/// owner's engrave): ONE complete floating panel, CENTERED on the
/// canvas — the title, the [main] / [advanced] /
/// [program] sections, every lane as a label row (the live value,
/// plain text) or a cell row (the click it owns), the cells
/// wrapping within the panel's width. Pure — pinned by the scene
/// tests; the paint and the pointer's hit-test read the SAME cells
/// (one geometry law, two consumers, the sheet's own discipline).
///
/// night-cybergym-4, the frame law: the panel is a FIXED iPhone-like
/// frame — the header (the banner's trio: the grip, the title, the
/// rule) and the footer
/// (the identity rows) pinned, the sections scrolling between them
/// under `scroll` (the wheel and the panel-drag lane own it; the
/// paint clips the viewport, the hit-test honors it, and the footer
/// cells are the vec's LAST [`SHEET_FOOTER_CELLS`] so the guard can
/// name them).
/// The label's adaptive fit into the FIXED content width
/// (night-cafe-5, the owner's ask: "textnya harus adaptive terhadap
/// width nya karena width di floating window itu emang by design
/// fixed"). The frame never moves; the TEXT adapts, in two honest
/// steps: a word wider than the content at its own tier first steps
/// ONE scale tier down (a title reads at the body size, a body word
/// at the small size — the size hierarchy's own ladder, one rung),
/// and a word still wider TRUNCATES with the estate's own ".." tail
/// (the input field's idiom, the glyphs the face owns) to the pixel
/// budget — a cut VALUE names its cut honestly, never bleeding past
/// the panel's edge onto the desktop. Pure; the placement and the
/// pins read the one law.
///
/// The arms that never adapt: the RULE rows and the GRIP are
/// geometry, not text (full-width bars); the CELLS wrap by the row
/// law (night-cybergym-4); the banner's title at 486 px and every
/// estate string at today's caps fit untouched — the law exists for
/// the FREE strings (a lane's refusal word, a custom session name)
/// and for whatever a future estate carries.
#[must_use]
pub fn fit_label(word: &str, scale: i32, content_w: i32) -> (String, i32, i32) {
    let mut scale = scale;
    let mut text = word.to_string();
    let mut w = label_w(&text, scale);
    if w > content_w && scale > 1 {
        scale -= 1;
        w = label_w(&text, scale);
    }
    if w > content_w {
        // The honest tail: keep trimming the end until the word plus
        // its ".." fits. Two glyphs stay as a floor ("x.." never
        // becomes a bare ".." of nothing).
        let chars: Vec<char> = text.chars().collect();
        let mut keep = chars.len();
        while keep > 2 {
            let trimmed: String = chars[..keep].iter().collect();
            let candidate = format!("{trimmed}..");
            if label_w(&candidate, scale) <= content_w {
                text = candidate;
                w = label_w(&text, scale);
                break;
            }
            keep -= 1;
        }
        if keep <= 2 {
            text = format!("{}..", chars[..2].iter().collect::<String>());
            w = label_w(&text, scale);
        }
    }
    (text, scale, w)
}

pub fn window_surface(
    view: &WindowView,
    width: i32,
    height: i32,
    origin: (i32, i32),
    scroll: i32,
) -> WindowSurface {
    let lines = sheet_lines(view);
    // The size hierarchy's two tiers (the build half's own law): the body rides
    // pill_scale, the titles one tier up.
    let pill_scale = pill_scale();
    let title_scale = pill_scale + 1;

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
    // sections), and the FIXED footer (the identity rows — always
    // readable whatever the scroll; the exit verbs ride the content
    // since night-engrave-1, the owner's word).
    let header_h = (SHEET_HEADER_ROWS * SHEET_ROW_H) + ((SHEET_HEADER_ROWS - 1) * SHEET_GAP);
    let footer_h = (SHEET_FOOTER_ROWS * SHEET_ROW_H) + ((SHEET_FOOTER_ROWS - 1) * SHEET_GAP);
    // The viewport's own band is [`window_viewport`]'s law — the
    // paint and the hit-test both read it from the panel rect (one
    // geometry law, two consumers), never from a local here.
    let viewport_top = y + SHEET_PAD + header_h + SHEET_GAP + SHEET_RULE_MARGIN;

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
    // The rule lines' breathing (night-caffeine-2): a content rule
    // carries SHEET_RULE_MARGIN of extra air on each side — the
    // sub-box boundaries never read as colliding with the rows they
    // bound. The header's own rule is the viewport's CEILING bar
    // (night-cafe-6, see `window_rule_bars`) — it takes no row
    // breathing here, its rect IS the bar — and the footer's floor
    // rides the margin inside SHEET_FOOTER_GAP; the resets below
    // clear the carry so no margin lands twice.
    let mut after_rule = false;
    for (index, line) in lines.iter().enumerate() {
        if index == header_len && index < footer_start {
            // The content's own start: the viewport's top plus
            // [`SHEET_CONTENT_LEAD`] (the owner's gap above MAIN —
            // the first row clears the ceiling bar like every row
            // clears a seam), the scroll riding above it (rows
            // scrolled past the top keep their true rects — the
            // paint clips, the hit-test honors the viewport, nothing
            // hidden ever fires).
            cy = viewport_top - scroll.max(0) + SHEET_CONTENT_LEAD;
            after_rule = false;
        }
        if index == footer_start {
            // The footer's pin: the frame's bottom whatever the
            // scroll — the identity rows are always on screen.
            cy = y + panel_h - SHEET_PAD - footer_h;
            after_rule = false;
        }
        let is_rule = matches!(line, Line::Rule);
        if is_rule || after_rule {
            cy += SHEET_RULE_MARGIN;
        }
        after_rule = is_rule;
        // night-cafe-4, the owner's ask: the frame's own chrome
        // CENTERS dynamically — the header's title and every footer
        // row ride the PANEL's midline whatever the frame's width
        // (the even-law's rounded pixel included: the centering
        // reads panel_w itself, so the chrome sits on the panel's
        // true midline, never half a pixel off the content floor's
        // odd width), while the BODY keeps night-cafe-3's
        // left-to-right law (the content starts at the left pad,
        // flows ascending x, wraps back to the left pad) — with the
        // owner's exceptions of night-engrave-1: the body's SECTION
        // TITLES (MAIN, ADVANCED, MASTER) and the exit verbs stand
        // on the panel's absolute midline. The grip (the whole
        // header block is the handle) and the rules (full-width
        // bars) carry no centering to take.
        let frame_centered = (index > 0 && index < header_len) || index >= footer_start;
        let center_x = |word_w: i32| -> i32 {
            if frame_centered {
                (x + (panel_w - word_w).max(0) / 2).max(x + SHEET_PAD)
            } else {
                x + SHEET_PAD
            }
        };
        match line {
            Line::Grip => {
                // The handle. night-cybermaster-4, the owner's
                // revision ("made simple": every block of the
                // header, the title included, now moves the window
                // on a press): the WHOLE header is the grip - one
                // block from the panel's top pad down to the
                // viewport's top, content wide: the grip row, the
                // title row, the header's rule row and the ceiling
                // bar the rule paints below it, every gap between
                // them included - where the first row alone was the
                // handle before. The header holds no cell (labels
                // and rules alone), so the block takes no press from
                // any control; its bottom IS the viewport's top, so
                // no content row is ever inside it. The paint is
                // untouched (the title and the bar still paint
                // themselves - the handle lives in the hit-test,
                // never in the paint).
                grip = (x + SHEET_PAD, cy, content_w, viewport_top - cy);
            }
            Line::Label(word) => {
                // night-cafe-5: the adaptive fit — the text yields to
                // the fixed width, never the reverse.
                let (text, scale, w) = fit_label(word, pill_scale, content_w);
                labels.push(WindowLabel {
                    word: text,
                    rect: (center_x(w), cy, w, SHEET_ROW_H),
                    scale,
                    rule: false,
                    blink: false,
                });
            }
            Line::Debug(word) => {
                // The refusal row rides the same adaptive law — its
                // word is a FREE string (the lane's own verdict),
                // the one label the estate does not cap.
                let (text, scale, w) = fit_label(word, pill_scale, content_w);
                labels.push(WindowLabel {
                    word: text,
                    rect: (center_x(w), cy, w, SHEET_ROW_H),
                    scale,
                    rule: false,
                    blink: true,
                });
            }
            Line::Title(word) => {
                // The size tier's row centers on the panel's ABSOLUTE
                // midline (night-engrave-1, the owner's word: MAIN,
                // ADVANCED and MASTER stand dead center — the header
                // title's own centering law carried into the body;
                // every other body label keeps the left pad). The
                // centering reads panel_w, the even-law's rounded
                // pixel included, so a title never sits half a pixel
                // off the panel's true center.
                let (text, scale, w) = fit_label(word, title_scale, content_w);
                labels.push(WindowLabel {
                    word: text,
                    rect: (
                        (x + (panel_w - w).max(0) / 2).max(x + SHEET_PAD),
                        cy,
                        w,
                        SHEET_ROW_H,
                    ),
                    scale,
                    rule: false,
                    blink: false,
                });
            }
            Line::Rule => {
                // The header's own rule is the viewport's ceiling bar
                // (night-cafe-6, the owner's report: "in the header,
                // below the gap line, near the scrollable sub-box's
                // border there is still black background left, while
                // at the footer the gap line sits exactly at the
                // boundary") — the footer's floor bar's mirror: its
                // rect IS the bar, SHEET_RULE_MARGIN above the stage,
                // the same width the floor bar wears, so the two
                // boundary bars frame the sub-box identically and no
                // black band stands between the line and the stage.
                if index + 1 == header_len {
                    labels.push(WindowLabel {
                        word: String::new(),
                        rect: window_rule_bars((x, y, panel_w, panel_h))[0],
                        scale: pill_scale,
                        rule: true,
                        blink: false,
                    });
                } else {
                    // A content rule's slot: one full row, the bar
                    // riding its vertical center — the slack above
                    // and below the 4 px bar is the gap the eye reads
                    // as the sub-box boundary (night-cybergym-9). The
                    // bar spans the content's width; the paint clips
                    // the scrollable ones to the viewport (the label
                    // loop's own law).
                    labels.push(WindowLabel {
                        word: String::new(),
                        rect: (x + SHEET_PAD, cy, content_w, SHEET_ROW_H),
                        scale: pill_scale,
                        rule: true,
                        blink: false,
                    });
                }
            }
            Line::Row(cells) | Line::Centered(cells) => {
                // A frame row centers its whole span on the midline
                // (night-cafe-4 — the footer's verb rows); a body
                // row keeps the left pad. The span is the cells plus
                // their gaps; the wrap law below still owns any row
                // that outgrows the content (a wrapped line returns
                // to the left pad, the body's own law). A CENTERED
                // row (night-engrave-1, the exit verbs inside the
                // sub-box) takes the midline inside the body: the
                // owner's "for position keep center" — the footer's
                // centering law following the verbs into the content.
                let row_centered = frame_centered || matches!(line, Line::Centered(_));
                let span: i32 = cells.iter().map(|c| c.rect.2).sum::<i32>()
                    + SHEET_GAP * (cells.len().saturating_sub(1)) as i32;
                let mut cx = if row_centered {
                    (x + (panel_w - span).max(0) / 2).max(x + SHEET_PAD)
                } else {
                    x + SHEET_PAD
                };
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
        y + SHEET_PAD + header_h + SHEET_GAP + SHEET_RULE_MARGIN,
        // night-cybergym-10: the floor side rides its own gap — the
        // band between the viewport's floor (the night-cybergym-9
        // border line's home) and the footer's top is the footer
        // gap, wider than the content's 5 px seams. The 4 px bar
        // rides the band's top; the rest is clean air above the
        // footer's rows — the owner's ask, "leave a gap above the
        // close button so it never collides with the border line"
        // (the verbs lived here when it was made):
        // the old 5 px seam left ONE pixel between the bar's bottom
        // edge and the close row's top, the eye read it as a
        // collision.
        y + h - SHEET_PAD - footer_h - SHEET_FOOTER_GAP,
    )
}

/// The viewport's two BOUNDARY bars (night-cafe-6) over the panel rect
/// — [`RuleBars`]: the CEILING (the header's own rule) and the FLOOR.
/// One law, two bars: each rides [`SHEET_RULE_MARGIN`]
/// OUTSIDE the viewport's own side (the ceiling above the viewport's
/// top, the floor below its bottom), [`RULE_BAR_H`] tall and the
/// panel less its pads wide (the even-law's rounded pixel included —
/// the span the floor bar always wore), so the sub-box is framed
/// identically at both ends and no black band stands between a bar
/// and the stage (the owner's report at night-cafe-6: the header's
/// line sat a row-slot's slack above the stage while the footer's
/// hugged it). The air below the floor bar is the footer gap the
/// owner asked for above the close row; the air above the ceiling
/// bar is the header's own. Pure; the surface (the ceiling label's
/// rect) and the paint (the floor bar) both read it — one geometry
/// law, two consumers.
#[must_use]
pub fn window_rule_bars(panel: (i32, i32, i32, i32)) -> RuleBars {
    let (bx, _by, bw, _bh) = panel;
    let (top, bottom) = window_viewport(panel);
    let (bar_x, bar_w) = (bx + SHEET_PAD, bw - 2 * SHEET_PAD);
    [
        (
            bar_x,
            top - SHEET_RULE_MARGIN - RULE_BAR_H,
            bar_w,
            RULE_BAR_H,
        ),
        (bar_x, bottom + SHEET_RULE_MARGIN, bar_w, RULE_BAR_H),
    ]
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
/// vec's LAST [`SHEET_FOOTER_CELLS`] — none since night-engrave-1,
/// the constant stays the boundary's one name) stand outside the
/// measure — they never move with the scroll.
pub fn window_scroll_max(view: &WindowView, width: i32, height: i32) -> i32 {
    let (panel, _grip, cells, labels) = window_surface(view, width, height, (0, 0), 0);
    let (_viewport_top, viewport_bottom) = window_viewport(panel);
    // The footer's boundary in the cells vec: the LAST
    // SHEET_FOOTER_CELLS cells are the pinned footer (zero since
    // night-engrave-1 — every cell scrolls) — everything before
    // them is scrolling content, wherever it was placed.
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
