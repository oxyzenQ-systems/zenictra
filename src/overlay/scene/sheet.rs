// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
//! The oQs-control's types — the menu states, the cell actions, the view the paint and the hit-test read, the frame's constants.

use super::*;

/// The console bubble's margin from the output's edges, px
/// (night-masterzen-2).
pub const CONSOLE_MARGIN_PX: i32 = 12;
/// The oQs-control's menu stack (night-masterzen-2, oQs-ZADC): the
/// console's click opens the oQs-ZADC window — the realtime
/// settings surface, ONE floating panel, INDEPENDENT since
/// night-cybercryo-2 (the window claims only its own panel's
/// rect in the input region; the cursor outside it owns the apps
/// below). The typed-entry strips retired with the
/// night-cybercryo-2 redesign: the keyboard is the window's own
/// always-visible cell grid (the strict grammar — a lane's
/// buffer admits only what its own cells carry). The window
/// resolves only on its own verbs (the only-button law,
/// night-cybergym-5): a stray click is swallowed, never a close.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MenuState {
    /// Closed — the console paints alone. Never the boot's own
    /// state (see [`Self::BOOT`]); the fold's two doors live here:
    /// the console's own click and a mode flip's settle.
    #[default]
    Closed,
    /// The oQs-ZADC window (night-masterzen-3, the owner's engrave):
    /// ONE complete floating panel, CENTERED on the canvas until the
    /// header grip parks it elsewhere — every lane the oQs-control
    /// owns as a row: the main setup rows (save-setup, the float
    /// door, the key list, the keyboard, the bubble count steppers,
    /// the sessions), the advanced rows (colors, the seven shapes,
    /// size, fade, the engine, the themes), and the program rows
    /// (the canvas presets, the bubble animation, the opening,
    /// close, turn-off). The window STANDS OPEN from the boot
    /// itself (night-cybermaster-5, the owner's ask: `on` means
    /// the controls are there, no console click needed — see
    /// [`Self::BOOT`]); a single click on the oQs console then
    /// FOLDS it (the door toggles — a second click reopens it),
    /// and a row's click applies realtime, the window staying open
    /// across its own rows (the tuning law the sheet already
    /// carried).
    Window,
}

impl MenuState {
    /// The BOOT state (night-cybermaster-5, the owner's ask: when
    /// `zenictra on` runs, the oQs-control window is already
    /// standing — open at once, no console click needed). The
    /// world's first frame after the opening cinematic carries the
    /// window at its parked-or-centered place; the console's own
    /// click then FOLDS it (the door toggles), a second click
    /// reopens it, and a mode flip's settle folds it as it always
    /// did. A named const, not a literal, so the unit pin and the
    /// state's constructor read one law.
    pub const BOOT: Self = Self::Window;

    /// The static pill words this state paints, top to bottom —
    /// always none today: the window is its own surface
    /// (window_surface). The method stays for the tests that pin
    /// the empty answer.
    pub fn pills(self) -> &'static [&'static str] {
        match self {
            MenuState::Closed | MenuState::Window => &[],
        }
    }

    /// True while this state paints a typed-entry strip — always
    /// false since night-cybercryo-2 (the strips retired into the
    /// window's own keyboard; the flag stays for the region law's
    /// match arms and the tests that pin the retired estate).
    pub fn is_strip(self) -> bool {
        false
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
// a single floating box under the oQs-control, every setting a ROW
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
    /// Select a key row for the edit (night-cybercryo-2, the
    /// owner's redesign): the key-x rows are indicator + BUTTON now
    /// — a click writes the row's number into the view (the
    /// bracket mark rides the selected row, the selected-key
    /// indicator follows live), the keyboard below edits THAT
    /// bubble's key.
    SelectKeyRow(usize),
    /// Focus the window's own input field (night-cybercryo-2):
    /// the shared keyboard block's "your input:" cell — a
    /// click IS the focus, the physical keyboard feeding it while
    /// the cursor stands inside the window (the independence law).
    FocusKbdInput,
    /// One virtual-keyboard cell press (night-cybercryo-2): the
    /// glyph lands in the lane's buffer under the lane's cap —
    /// the STRICT grammar, only what a lane's own cells carry.
    KbdPress(char),
    /// One virtual ARROW cell press (night-cybercryo-21, the
    /// owner's "jangan lupa arrow left, up, down, right"): the
    /// arrow's whole word lands in the keys lane's buffer — the
    /// same law a physical arrow stroke rides.
    KbdPressArrow(crate::keys::Arrow),
    /// The del button (night-cybercryo-2, the wrong-input eraser):
    /// the lane's buffer empties whole (the owner's "delete if
    /// wrong input" — one press, one clean slate), the refusal
    /// clears with it.
    KbdDel,
    /// The confirm button (night-cybercryo-2, the keys lane's
    /// judge): the rebind lands live on the click — the judge is
    /// [`kbd_confirm_judge`]; a standing refusal keeps its blip.
    /// The verify button RETIRED (night-cybercryo-21): the debug
    /// indicator judges LIVE on every stroke, so the confirm is
    /// the one verb after the indicator reads fine.
    KbdConfirm,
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
    /// Arm the session-name lane's keyboard (the add-session
    /// verb, night-cybercryo-21's flow: click add-session, THEN
    /// type — the keyboard serves the lane the verb opened); the
    /// commit is [`Self::SaveSession`].
    AddSession,
    /// Commit the session lane (the save-session verb): the LIVE
    /// layout saves under the typed name when the judge passes —
    /// a standing refusal keeps its blip and saves nothing.
    SaveSession,
    /// Delete (the del-session verb, the owner's "delete if wrong
    /// input"): a typed buffer clears whole; with nothing typed,
    /// the ACTIVE named session leaves (the last session may
    /// leave — an empty list is legal).
    DelSession,
    /// Apply a shape, realtime.
    SetStyle(crate::settings::AdcStyle),
    /// Step the size, ±4 px (12..=64).
    SizeStep(i32),
    /// Step the fade, ±0.1 — clamped to the owner's 0.3..=1.0 band
    /// (night-cybergym-4: below 0.3 the scene is hard to see). The
    /// BUBBLES alone fade (night-cybercryo-21): the console and the
    /// floating window never read this value.
    FadeStep(f64),
    /// Apply a saved color, realtime.
    SetColor(Rgb),
    /// Cycle the live color to the next saved slot
    /// (night-cybercryo-2, the color dot): a press on the dot
    /// walks the saved list forward, wrapping — the realtime
    /// switch the mini box owns.
    CycleColor,
    /// Arm the color lane's keyboard (the add-color verb,
    /// night-cybercryo-21's flow: click add-color, THEN type the
    /// hex); the commit is [`Self::SaveColors`].
    AddColors,
    /// Commit the color lane (the save-color verb): the typed hex
    /// applies REALTIME and its slot saves when the law allows (a
    /// duplicate refuses on the debug indicator, "duplicate
    /// colors"; a standing refusal keeps its blip and saves
    /// nothing).
    SaveColors,
    /// Delete (the del-color verb — the owner's rename of the
    /// remove-colors row, and night-cybercryo-21's "delete if
    /// wrong input"): a typed buffer clears whole; with nothing
    /// typed, the active color's saved slot frees (the default
    /// branding color never drops, the dim law names the floor).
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
    /// The SILENT state mark (night-cafe-5, the owner's Option B
    /// pick): true on the row's LIVE cell — the paint answers with
    /// the 2 px live-color underline inside the plate, and the old
    /// "[active]" word suffix is retired (the state reads as
    /// geometry+light, never as text).
    pub active: bool,
    /// The blink law (night-cybergym-7's shape; ONE color since
    /// night-cybercryo-21, the owner's "salah input blink yellow"):
    /// the field carrying a standing refusal blinks the muted
    /// YELLOW whatever the verdict kind — the paint reads the phase
    /// the view carries, the tick flips it, and a clean verdict
    /// clears it. None while no refusal stands.
    pub blink: Option<EditBlink>,
    /// The click's semantics.
    pub action: SheetAction,
}

/// The keyboard form's view (night-cybercryo-2): what the shared
/// block's field and debug row paint — the lane the form rides,
/// its typed buffer, and the standing refusal (the field and
/// color it blinks). The blink's PHASE is the view's own flag
/// (the tick flips it at the cadence, the dark half paints
/// nothing).
#[derive(Debug, Clone, PartialEq)]
pub struct KbdFormView {
    /// The lane whose buffer this form carries (keys, session or
    /// color — the grammar and the verbs follow it).
    pub lane: KbdLane,
    /// The typed buffer so far ("" paints the bare placeholder).
    pub buffer: String,
    /// The standing refusal: its field and its color (None while
    /// no verdict stands).
    pub refusal: Option<(KbdField, EditBlink)>,
    /// The refusal's own word — what the debug row paints (the
    /// terminal prints the same).
    pub refusal_word: Option<String>,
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
    /// The live fade, 0.3..=1.0 (the 30% floor, night-cybergym-4) —
    /// the bubbles' own alpha since night-cybercryo-21; the window
    /// and the console paint at full opacity whatever it reads.
    pub opacity: f64,
    /// The active engine profile (the oQs-ZADC row's live
    /// value).
    pub engine: crate::settings::AdcEngine,
    /// The saved whole-look theme (night-masterzen-4) — the word
    /// the file carries and the gradient END's source at boot. The
    /// theme row's [active] mark does NOT read this field since
    /// night-kafein-1: it follows the LIVE color
    /// (`AdcTheme::for_color`), so a custom color never leaves a
    /// stale theme word lit.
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
    /// The named sessions, at most 50 (the session pills; the
    /// owner's 50-slot law, night-cybercryo-3 — the list scrolls
    /// inside the fixed frame when the estate outgrows the view).
    pub sessions: Vec<String>,
    /// The ACTIVE session's name (the pill that carries [active];
    /// None = the live setup, no session named yet).
    pub active_session: Option<String>,
    /// The live bubbles' keys, in layout order (the key list rows'
    /// own estate — one row per live bubble, the counter above
    /// them).
    pub bubble_keys: Vec<crate::keys::Key>,
    /// The selected key row (night-cybercryo-2): the bubble the
    /// keyboard's confirm edits — the CLICKED key row writes it
    /// (the bracket mark rides that row), the default 1 while
    /// nothing stands. Honest while out of range (the indicator
    /// paints the dash).
    pub selected_key: usize,
    /// The window's own keyboard form (night-cybercryo-2): the
    /// lane, the buffer, and the standing refusal — None while no
    /// lane holds a typed buffer (the blocks still paint, on
    /// their empty placeholders).
    pub kbd_form: Option<KbdFormView>,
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
/// and its own footer gap, again by night-engrave-1's two-row
/// footer): the header plus the footer plus the pads, the content
/// seams, the footer gap, and a two-row viewport — a phone screen
/// folded nearly shut, but never past its own chrome. The
/// arithmetic (the current constants): 10 pad + 88 header (3 rows)
/// + 5 gap + 3 rule margin + 51 viewport (two rows less a seam) +
/// 14 footer gap (the 3 px margin, the 4 px floor bar and 7 px of
/// air) + 57 footer (2 rows) + 10 pad = 238 — even, the law's own
/// number.
pub const SHEET_PANEL_MIN_H: i32 = 238;
/// The height-resize band's ceiling: a tall phone screen; the
/// content still scrolls inside whatever the height (a bub-50
/// estate outgrows any panel — the scroll law owns it).
pub const SHEET_PANEL_MAX_H: i32 = 900;
/// The frame's FIXED header rows (night-cybergym-4, the scroll
/// law): the drag grip + the owner's three banner lines — the
/// window's own chrome, never scrolled.
pub const SHEET_HEADER_ROWS: i32 = 3;
/// The frame's FIXED footer rows (night-cybergym-4's scroll law,
/// widened by night-cybergym-7, narrowed by night-cybergym-10,
/// widened by night-cybermaster-5, narrowed to two by
/// night-engrave-1): the VERSION row and the author's row —
/// pinned to the frame's bottom, always readable whatever the
/// scroll. The two exit verbs left the footer for the sub-box (the
/// owner's word: "the close and turn-off-zenictra buttons should be
/// put into the sub-box, not above the footer copyright; for
/// position keep center") — they ride the content's last group as
/// centered rows now and scroll with it. The gap line that once
/// split the verbs from the version rows left with them: the
/// viewport's floor bar is the seam above the footer, and a second
/// bar a row under it would read as a doubled line.
pub const SHEET_FOOTER_ROWS: i32 = 2;
/// The footer's cell count — the LAST cells of the surface's vec
/// (the hit-test's viewport guard names them). Zero since
/// night-engrave-1: no cell rides the footer anymore, so every
/// cell of the surface is content and the viewport guard owns them
/// all (the constant stays because the guard, the paint and the
/// tests read one name for the footer's boundary).
pub const SHEET_FOOTER_CELLS: usize = 0;
/// The footer's LABEL count (night-cybergym-7, narrowed by
/// night-cybergym-10, widened by night-caffeine-2 and by
/// night-cybermaster-5, narrowed by night-engrave-1): the version
/// row and the author's row — the LAST TWO labels of the surface's
/// vec, pinned chrome below the scrolled estate. The gap line that
/// rode here as a third label left with the verbs it separated.
pub const SHEET_FOOTER_LABELS: usize = 2;
/// The rule lines' own breathing margin, px (night-caffeine-2, the
/// owner's ask: "gap gap antara border line itu sempit ... gue mau
/// ada gap seperti margin 2.5px gitu biar nggak terlalu berdekatan
/// kek collision"): every rule line carries this much EXTRA air on
/// each side — above and below in the content's flow, between the
/// header's rule and the content, and between the scrolled rows
/// and the viewport's floor bar. The owner asked for 2.5; the
/// device grid is integer, so the law rounds UP to 3 (never down
/// — a breathing law that under-delivers is a collision with a
/// nicer name).
pub const SHEET_RULE_MARGIN: i32 = 3;
/// The rule bars' own height, px (night-cafe-6, named for the two
/// boundary bars): the height-resize handle's own craft laid
/// horizontal — the smooth 4 px bar every rule line paints (the
/// content rules at their row's vertical center, the viewport's
/// CEILING and FLOOR bars at [`SHEET_RULE_MARGIN`] outside the stage
/// — `window_rule_bars`, one law, two consumers).
pub const RULE_BAR_H: i32 = 4;
/// The content's LEAD, px (night-cybermaster-5, the owner's word:
/// make sure a gap stands above the MAIN title, the one it has is
/// still too small): the FIRST content row stands this far under the
/// viewport's top, so the MAIN title clears the header's ceiling bar
/// by the air every row clears a content rule — the half-row slack
/// under a rule bar plus the row gap ((26 - 4) / 2 + 5 = 16 on
/// today's constants; with the ceiling's own [`SHEET_RULE_MARGIN`]
/// that is the 19 px a row stands under any seam). Before it the
/// margin alone was the whole distance and MAIN read glued to the
/// bar while every lower title stood clear under its own rule. The
/// lead is the first row's air, never chrome: it scrolls with the
/// content and the scroll ceiling measures it like any other row.
pub const SHEET_CONTENT_LEAD: i32 = (SHEET_ROW_H - RULE_BAR_H) / 2 + SHEET_GAP;
/// The band between the viewport's floor and the footer's top, px
/// (night-cybergym-10, the owner's ask: "leave a gap above the
/// close button so it never collides with the border line";
/// widened by night-caffeine-2's rule-margin law). The floor line
/// (the smooth 4 px border bar) rides [`SHEET_RULE_MARGIN`] into
/// the band — a row scrolled to the floor never touches the bar —
/// and the rest is clean air above the close button. One geometry
/// law, two consumers: the paint reads the viewport's floor from
/// [`window_viewport`], the footer pins from the frame's bottom —
/// the gap is the space the law keeps between them.
pub const SHEET_FOOTER_GAP: i32 = 14;

/// A strip action cell (ok / del / exit), px wide.
pub const MENU_PILL_W: i32 = 96;
/// A strip action cell, px tall.
pub const MENU_PILL_H: i32 = 30;
/// The strip's vertical gap, px.
pub const MENU_PILL_GAP: i32 = 8;

// =============================================================================
// The window's own keyboard (night-cybercryo-2, the owner's redesign)
// =============================================================================
//
// The owner's contract, carried: a wrong color format never crashes —
// it refuses with the debug indicator's own word ("wrong format
// colors"); a session name commits on the click ("enter name session
// 'my pubg setup 1' click save successfully"). The overlay owns NO
// keyboard focus (KeyboardInteractivity::None is the law — a macro
// engine's layer must never steal the session's keys), so the typing
// surface is the WINDOW'S OWN ALWAYS-VISIBLE CELL GRID: the same
// clickable cells the strips carried, now riding inside the panel
// beside their lane — one geometry, one paint, one hit-test, the
// same rounded-box grammar every pill already carries, and the
// STRICT grammar law (a lane's buffer admits only what its own
// cells carry — a "$" typed on the physical row never lands).
