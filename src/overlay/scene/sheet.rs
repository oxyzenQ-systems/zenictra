// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
//! The set-master's types — the menu states, the cell actions, the view the paint and the hit-test read, the frame's constants.

use super::*;

/// The console bubble's margin from the output's edges, px
/// (night-masterzen-2).
pub const CONSOLE_MARGIN_PX: i32 = 12;
/// The set-master's menu stack (night-masterzen-2, oxyzenQ-77ADC): the
/// console's click opens the oxyzenQ-77ADC window — the realtime
/// settings surface, ONE floating panel — and the window's `type`
/// and `add-session` rows open the two entry strips (HexEntry,
/// NameEntry) that carry the typed input, the on-screen cell strip
/// the font grew its digits for. Every open state is MODAL in its
/// input (the whole output's input region: a press outside never
/// falls through) and resolves only on its own verbs (the
/// only-button law, night-cybergym-5): a stray click is swallowed,
/// never a close.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MenuState {
    /// Closed — the console paints alone.
    #[default]
    Closed,
    /// The oxyzenQ-77ADC window (night-masterzen-3, the owner's engrave):
    /// ONE complete floating panel, CENTERED on the canvas until the
    /// header grip parks it elsewhere — every lane the set-master
    /// owns as a row: the main setup rows (save-setup, the float
    /// door, the key list, the edit form, the bubble count steppers,
    /// the sessions), the advanced rows (colors, the seven shapes,
    /// size, fade, the engine, the themes), and the program rows
    /// (the canvas presets, the bubble animation, the opening,
    /// close, turn-off). A single click on the oQs console opens it;
    /// a row's click applies realtime, the window stays open across
    /// its own rows (the tuning law the sheet already carried).
    Window,
    /// The typed-hex entry strip: the # 0-9 a-f cells, the field
    /// with the owner's own verdict words, the ok / del / exit
    /// actions.
    HexEntry,
    /// The session-name entry strip: the a-z 0-9 space cells, the
    /// field with the name laws, the same actions.
    NameEntry,
}

impl MenuState {
    /// The static pill words this state paints, top to bottom —
    /// always none today: the window is its own surface
    /// (window_surface) and the strips are theirs (strip_surface).
    /// The method stays for the tests that pin the empty answer.
    pub fn pills(self) -> &'static [&'static str] {
        match self {
            MenuState::Closed | MenuState::Window | MenuState::HexEntry | MenuState::NameEntry => {
                &[]
            }
        }
    }

    /// True while this state paints a typed-entry strip (the
    /// field/cell surface) instead of the window.
    pub fn is_strip(self) -> bool {
        matches!(self, MenuState::HexEntry | MenuState::NameEntry)
    }

    /// True when any menu state is open (the modal law's flag).
    pub fn is_open(self) -> bool {
        !matches!(self, MenuState::Closed)
    }
}

// =============================================================================
// The compact tree sheet (night-compact-1)
// =============================================================================
//
// The owner's contract, verbatim: the old sheet surfaced its
// settings as one flat row of independent pills — style, size-,
// size+, fade, solid, color, engine — and three of them lied:
// "size-" and "size+" painted the IDENTICAL word (the glyph table
// had no marks, so the operators rendered as nothing), the engine
// pill cycled its profile invisibly (nothing on the screen named
// adaptive from low-latency from balance), and every pill floated
// as its own small box. The compact tree answers with ONE panel:
// a single floating box under the set-master, every setting a ROW
// with its live value ("style: hexagon", "engine: adaptive"), and
// a row's click EXPANDS ITS OWN OPTIONS INLINE — the tree the
// owner drew: "style - list style : hexagon [x] cyber", the
// steppers "[+] 48 [-]", the picker cells carrying their [x] mark.
// One row stands open at a time (the accordion law — the panel
// stays compact), the [x] marks the ACTIVE option (the owner's own
// notation), and the sheet stays open across its own cells (the
// realtime tuning law the old sheet already carried).

/// The click semantics of one window cell (the dispatcher routes by
/// this, never by index — the panel's geometry may wrap).
#[derive(Debug, Clone, PartialEq)]
pub enum SheetAction {
    /// Enter the edit mode's FLOAT scope — the setup-float-position
    /// row: the bubbles carry to their new homes (the click-drag
    /// lane), the window resolves. night-cybergym-4's separation
    /// law carries on half-width: this door owns POSITIONING only —
    /// the rebind lane stays disarmed (a game key pressed mid-drag
    /// can never rewrite a bubble). The old edit-bubble-keys door
    /// retired with the manager (night-cybergym-5): the edit-key
    /// rows ARE the keys lane now — a row's ARM is the explicit
    /// intent no scope gate can beat.
    SetupFloat,
    /// Focus the edit form's number field (night-cybergym-7, the
    /// owner's redesign): bubble-to-edit-no — the keyboard feeds
    /// the digits, the current-key-use indicator follows live. The
    /// form is one state: the buffers and any standing refusal
    /// carry across the field switch.
    FocusEditNo,
    /// Focus the edit form's key field: change-key-to — the
    /// keyboard builds the new key's word (letters append, an
    /// unambiguous stroke replaces).
    FocusEditKey,
    /// The confirm button (night-cybergym-7, the owner's ask:
    /// "confirm perubahan realtime tanpa wait jeda 3 detik seperti
    /// versi old"): the judge runs on the CLICK — a bind lands
    /// live, an invalid input blinks the field red, a taken key
    /// blinks it yellow, and the blink stands until a correct
    /// confirm resolves it.
    ConfirmEdit,
    /// Add one bubble (the count stepper's + lane): the next free
    /// letter, the default mode and inject, a cascade position —
    /// the 50-key law and the free-key law name their refusals.
    AddBubble,
    /// Remove the layout's LAST bubble (the count stepper's -
    /// lane) — deterministic: the indicator row names the count,
    /// the minus walks it down.
    DelBubble,
    /// Save the current setup: settle the edit mode (the same
    /// toggle, the save direction), queue the whole live layout's
    /// config write, and mark the settings dirty.
    SaveSetup,
    /// Load a named session (its layout becomes the live one).
    LoadSession(String),
    /// Open the session-name entry strip (the add-session row); the
    /// commit saves the LIVE layout under the typed name.
    AddSession,
    /// Delete the ACTIVE named session (the del-session row; the
    /// last session may leave — an empty list is legal).
    DelSession,
    /// Apply a shape, realtime.
    SetStyle(crate::settings::AdcStyle),
    /// Step the size, ±4 px (12..=64).
    SizeStep(i32),
    /// Step the fade, ±0.1 — clamped to the owner's 0.3..=1.0 band
    /// (night-cybergym-4: below 0.3 the scene is hard to see).
    FadeStep(f64),
    /// Apply a saved color, realtime.
    SetColor(Rgb),
    /// Make a saved canvas preset the active one (the preset pill's
    /// click — the default-layout coordinate space).
    SetCanvas((u32, u32)),
    /// Open the typed hex strip (the color row's type cell).
    OpenHex,
    /// Free the active color's saved slot (the ten-slot law; the
    /// remove-color row).
    DropColor,
    /// Apply an engine profile, realtime.
    SetEngine(crate::settings::AdcEngine),
    /// Apply a whole-look theme (night-masterzen-4): the gradient
    /// PAIR every bubble paints — realtime, the active color
    /// following the theme's own start (the swatch lane stays
    /// coherent).
    SetTheme(crate::settings::AdcTheme),
    /// Pick the opening cinematic (night-cybergym-13): the choice
    /// SAVES into the [zxq] sheet at once — the click and the save;
    /// both openings are startup shapes, so the selection names the
    /// next start honestly (the owner's own reload verb).
    SetOpening(crate::settings::AdcOpening),
    /// Pick the bubble animation (night-cybergym-13): the choice
    /// applies REALTIME — the very next pressed bubble and pressed
    /// cell ride it, no reload and no turn-off — and saves with the
    /// sheet's dirty flag.
    SetMotion(crate::settings::AdcMotion),
    /// Close the window (the close row — the setup is untouched,
    /// only the panel folds).
    CloseWindow,
    /// Turn zenictra off: the overlay leaves the desktop (the
    /// scene tears down — the same clean exit the compositor-gone
    /// path walks); the tap's on/off stays the CLI verb's lane.
    TurnOff,
}

/// One interactive cell of the tree panel — the shared surface
/// both the paint and the pointer's hit-test read (one geometry
/// law, two consumers, the pill stack's own discipline).
#[derive(Clone)]
pub struct SheetCell {
    /// The cell's box, output coordinates (panel-local fields in the
    /// builder, absolute here).
    pub rect: (i32, i32, i32, i32),
    /// The word the cell paints ("" = a swatch: fill only).
    pub word: String,
    /// Some: a color swatch cell — the fill is the saved color and
    /// the word (the mark) rides its ink; None: a word cell.
    pub fill: Option<Rgb>,
    /// The dim law: the cell that does not apply paints dimmed.
    pub dimmed: bool,
    /// The blink law (night-cybergym-7, the owner's two-color
    /// law): the field carrying a standing refusal blinks its own
    /// color — RED for the invalid input, YELLOW for the taken key
    /// (the collision) — the paint reads the phase the view
    /// carries, the tick flips it, and a correct confirm clears
    /// it. None while no refusal stands.
    pub blink: Option<EditBlink>,
    /// The click's semantics.
    pub action: SheetAction,
}

/// The edit form's view (night-cybergym-7, the owner's
/// redesign): what the form's rows and the blink paint — the
/// focused field, the two typed buffers, and the standing refusal
/// (its field, its color, and the blink's phase — true = the lit
/// half of the blip).
#[derive(Debug, Clone, PartialEq)]
pub struct EditFormView {
    /// The focused field (which one the keyboard feeds).
    pub focus: EditField,
    /// The number field's typed digits ("" = the placeholder's
    /// default, bubble 1).
    pub no_buffer: String,
    /// The key field's typed word ("" = the placeholder "v").
    pub key_buffer: String,
    /// The standing refusal: its field, its color, and the phase
    /// the blip paints (None while no verdict stands).
    pub refusal: Option<(EditField, EditBlink)>,
    /// The blink's phase — the tick flips it at the cadence.
    pub blink_on: bool,
}

/// The sheet's data view (the values the rows and cells paint —
/// a snapshot of the settings' own fields, carried the way the
/// browser's names ride the Chrome; Some while the tree stands).
#[derive(Debug, Clone, PartialEq)]
pub struct WindowView {
    /// The active shape (the style row's live value).
    pub style: crate::settings::AdcStyle,
    /// The live size, 12..=64 px.
    pub size_px: i32,
    /// The live fade, 0.3..=1.0 (the 30% floor, night-cybergym-4).
    pub opacity: f64,
    /// The active engine profile (the oxyzenQ-77ADC row's live
    /// value).
    pub engine: crate::settings::AdcEngine,
    /// The active whole-look theme (night-masterzen-4, the theme
    /// row's live value).
    pub theme: crate::settings::AdcTheme,
    /// The active opening cinematic (night-cybergym-13, the opening
    /// row's live value — the saved choice the [active] mark
    /// follows).
    pub opening: crate::settings::AdcOpening,
    /// The active bubble animation (night-cybergym-13, the motion
    /// row's live value — the choice the [active] mark follows).
    pub motion: crate::settings::AdcMotion,
    /// The active color (the swatch that carries the mark).
    pub color: Rgb,
    /// The saved color slots, at most ten (the swatch cells).
    pub colors: Vec<Rgb>,
    /// The named sessions, at most ten (the session pills).
    pub sessions: Vec<String>,
    /// The ACTIVE session's name (the pill that carries [active];
    /// None = the live setup, no session named yet).
    pub active_session: Option<String>,
    /// The live bubbles' keys, in layout order (the key list rows'
    /// own estate — one row per live bubble, the counter above
    /// them).
    pub bubble_keys: Vec<crate::keys::Key>,
    /// The edit form (night-cybergym-7): the focused field, its
    /// typed buffers, and the standing refusal — None while no
    /// field stands focused (the rows still paint, on their
    /// placeholder defaults).
    pub edit_form: Option<EditFormView>,
    /// The canvas presets, at most ten (the canvas rows).
    pub canvases: Vec<(u32, u32)>,
    /// The active canvas preset (the row that carries [active]).
    pub canvas: (u32, u32),
    /// The LIVE output size (the canvas-screen row's own value —
    /// the machine's truth, read from the compositor).
    pub live: (i32, i32),
    /// The panel's height override (night-cybergym-5, the owner's
    /// height-only resize): Some while the owner has dragged the
    /// bottom grip — clamped to the MIN..=MAX band by the surface
    /// build — else None (the phone-screen floor). The width is
    /// never overridable (the fixed-frame law).
    pub panel_height: Option<i32>,
}

/// The window panel's row height, px (night-masterzen-4: 26 — the
/// theme lane's rows joined and the panel outgrew the 1200-tall
/// canvas at 30; the compact pitch keeps every row on the owner's
/// own machine, one interactive line still one line).
pub const SHEET_ROW_H: i32 = 26;
/// The window panel's vertical gap between lines, px.
pub const SHEET_GAP: i32 = 5;
/// The window panel's inner padding, px.
pub const SHEET_PAD: i32 = 10;
/// The swatch cell's width, px (the color lane's squares — a
/// touch wider than a glyph cell so the fill reads as color).
pub const SHEET_SWATCH_W: i32 = 30;
/// The window panel's FIXED content width, px (night-cybergym-4,
/// the owner's iPhone-screen law: the width reduced ~12 px from
/// the cybergym-3 565 — 553 of content, the even-law rounding the
/// panel to 554). FIXED: no row and no wrap may ever widen it —
/// the cells wrap, the frame stays.
pub const SHEET_CONTENT_FLOOR_W: i32 = 553 - 2 * SHEET_PAD;
/// The window panel's FLOOR height, px (night-cybergym-4, the
/// owner's iPhone-screen law: the height HALVED from the
/// cybergym-3 1060). The default; night-cybergym-5's height-only
/// resize lets the owner drag the bottom grip inside the
/// [`SHEET_PANEL_MIN_H`]..=[`SHEET_PANEL_MAX_H`] band — content
/// longer than the frame SCROLLS (the viewport between the header
/// and the footer), it never grows the window on its own.
pub const SHEET_PANEL_FLOOR_H: i32 = 530;
/// The height-resize band's floor (night-cybergym-5, the owner's
/// height-only-resize ask — recomputed by night-cybergym-7's
/// widened footer, again by night-cybergym-10's three-row footer
/// and its own footer gap): the header (4 rows) plus the footer (3
/// rows — the two verbs and the version, the dash rule retired)
/// plus the pads, the content seams, the footer gap, and a two-row
/// viewport — a phone screen folded nearly shut, but never past its
/// own chrome. The arithmetic: 10 pad + 119 header + 5 gap + 57
/// viewport (2 rows) + 10 footer gap + 88 footer (3 rows) + 10 pad
/// = 299, odd — the even law rounds it to 300.
pub const SHEET_PANEL_MIN_H: i32 = 300;
/// The height-resize band's ceiling: a tall phone screen; the
/// content still scrolls inside whatever the height (a bub-50
/// estate outgrows any panel — the scroll law owns it).
pub const SHEET_PANEL_MAX_H: i32 = 900;
/// The frame's FIXED header rows (night-cybergym-4, the scroll
/// law): the drag grip + the owner's three banner lines — the
/// window's own chrome, never scrolled.
pub const SHEET_HEADER_ROWS: i32 = 4;
/// The frame's FIXED footer rows (night-cybergym-4's scroll law,
/// widened by night-cybergym-7, narrowed by night-cybergym-10, the
/// owner's "ada stale '-'" verdict): close, turn-off, and the
/// VERSION row — pinned to the frame's bottom, always reachable
/// whatever the scroll (the phone-screen bottom-bar law). The
/// dash rule that once split the verbs from the version row left
/// with its row: the sub-box seams are the rule lines' smooth bars,
/// and a bare `-` glyph below the turn-off button was the last
/// stale decoration in the pinned band.
pub const SHEET_FOOTER_ROWS: i32 = 3;
/// The footer's cell count — the LAST cells of the surface's vec
/// (the hit-test's viewport guard names them; a test pins the
/// count against the window's own build).
pub const SHEET_FOOTER_CELLS: usize = 2;
/// The footer's LABEL count (night-cybergym-7, narrowed by
/// night-cybergym-10): the version row alone — the last label of
/// the surface's vec, pinned chrome beside the footer cells (the
/// dash rule label retired with its row).
pub const SHEET_FOOTER_LABELS: usize = 1;
/// The band between the viewport's floor and the footer's top, px
/// (night-cybergym-10, the owner's ask: "leave a gap above the
/// close button so it never collides with the border line").
/// floor line (the smooth 4 px border bar) rides the band's TOP;
/// the rest is clean air — the close button never touches the
/// border line. Wider than the content's own [`SHEET_GAP`] seams:
/// the old 5 px seam left a single pixel between the bar's bottom
/// edge and the close row's top, the eye read the pair as one
/// collision. One geometry law, two consumers: the paint reads the
/// viewport's floor from [`window_viewport`], the footer pins from
/// the frame's bottom — the gap is the space the law keeps
/// between them.
pub const SHEET_FOOTER_GAP: i32 = 10;

/// A strip action cell (ok / del / exit), px wide.
pub const MENU_PILL_W: i32 = 96;
/// A strip action cell, px tall.
pub const MENU_PILL_H: i32 = 30;
/// The strip's vertical gap, px.
pub const MENU_PILL_GAP: i32 = 8;

// =============================================================================
// The oxyzenQ-77ADC typed-entry strip (the deferred lanes, gone live)
// =============================================================================
//
// The owner's contract, verbatim: a user "can set other color with
// rules code format should same as a default if wrong input code
// color format zenictra not crash but reject with indicator on
// input filed msg 'wrong format colors'", and "enter name session
// 'my pubg setup 1' click save successfully". The overlay owns NO
// keyboard (KeyboardInteractivity::None is the law — a macro
// engine's layer must never steal the session's keys, and the tap
// itself observes letters only, so digits never ride the kernel
// lane), so the typing surface is the ON-SCREEN CELL STRIP the
// font grew its digits for: one clickable cell per glyph, the
// field above showing the buffer and the verdict words, the
// actions (ok / del / exit) as pills below — one geometry, one
// paint, one hit-test, the same rounded-box grammar every pill
// already carries.
