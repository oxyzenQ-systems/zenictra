// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The player's LANES half (night-cybercryo-3, the 600-LOC split): the key-event verdict surface moved whole from player.rs — lane_for, the arrow code and echo lanes, the arrow press/release, toggle_edit, handle_key_event, rebind_lane, inject_lane. One concern one file.

use crate::keys;
use crate::overlay::scene::BubbleError;
use aya::maps::{Array, MapData};
use std::sync::atomic::Ordering;

/// The key event's lane decision — pure, so the suite pins the law
/// and the handler only carries the IO. The laws:
/// - a domain key while an edit-key row stands ARMED (the window
///   open, night-cybergym-5) is the TYPED-INPUT lane: the down half
///   feeds the row's buffer (letters build words; digits, symbols,
///   and arrows settle at once), the up half and autorepeat are
///   silence — the typing owns the keyboard while a row waits for
///   its key, in either mode,
/// - a domain key outside the edit mode is the injection lane (the
///   down half injects, the up half releases the hold),
/// - a domain key INSIDE the edit mode rides the edit mode's own
///   scope (night-cybergym-4, the separation law): in the KEYS
///   scope (the desktop gesture's Full twin) it is the rebind lane
///   (the owner's night-masterclass-1 law, widened by
///   night-cybergym-3: press `b` while a bubble is selected and
///   that bubble becomes `b`; press an ARROW and the bubble becomes
///   that arrow's button — key and inject both the arrow) — a press
///   there would otherwise teleport the absolute pointer onto the
///   bubble and the carry lane would grab it (the phantom-drag
///   crossfire the old silence law was written against; rebind
///   injects nothing). In the FLOAT scope (the
///   setup-float-position door, the desktop gesture) the keyboard
///   is SILENT — positioning never rewrites a key, and a game key
///   pressed mid-drag stays a game key,
/// - anything else the tap admits is the honest drift mark (the
///   domain is the 50-key law since night-cybergym-3; a non-domain
///   keycode reaching the ring is filter/test drift by definition).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum KeyLane {
    /// The typed-input lane (a key's down half while an edit-key
    /// row stands armed — night-cybergym-5).
    EditInput,
    /// The injection lane (a key's down/up halves in play mode).
    Inject,
    /// The rebind lane (a key's down half in the edit mode's KEYS
    /// scope, when a bubble is selected for rebinding).
    Rebind,
    /// The event is heard but drives nothing.
    Silent,
    /// An observed-domain stranger — the honest drift mark.
    Drift,
}

use super::persist::persist_drops;
use super::{LETTER_LINE_OPEN, Session};
use std::io::Write as _;

/// Classify one observed key event into its lane. Four caller
/// facts: `kbd_input_armed` (the window holds an armed keyboard
/// lane — night-cybercryo-2, the typing owns the keyboard),
/// `edit_mode` (the mode is up), `rebind_armed` (the mode's scope
/// is Keys — the separation law; the Float door never arms the
/// rebind), and `held_touch` (night-cybergym-8: THIS key's down
/// half already injected — a touch is held on its slot or an arrow
/// key is held down). The laws, in precedence order:
///
/// - **The held-release law (night-cybergym-8, the anti-tornado
///   class)**: the UP half of a key whose finger is still down
///   ALWAYS rides the injection lane, whatever lane owns the
///   keyboard — a swallowed release leaves the virtual finger
///   held forever (the ghost contact that pins the compositor's
///   cursor at a bubble's position and fights the physical
///   mouse: the owner's live tornado report). A lane change may
///   own every NEW stroke; it never inherits a held finger.
/// - the armed row outranks every other lane (the down half
///   feeds the buffer; the up half of an UNHELD stroke is
///   silence — a typed stroke is one press);
/// - play mode injects; the edit mode's FLOAT scope is total
///   keyboard silence; its FULL scope rides the rebind lane on
///   the down half.
pub(crate) fn lane_for(
    edit_input_armed: bool,
    edit_mode: bool,
    rebind_armed: bool,
    in_domain: bool,
    value: u32,
    held_touch: bool,
) -> KeyLane {
    if in_domain {
        if held_touch && value == 0 {
            return KeyLane::Inject;
        }
        if edit_input_armed {
            return match value {
                // The down half feeds the row; the up half and
                // autorepeat are silence (a typed stroke is one
                // press).
                1 => KeyLane::EditInput,
                _ => KeyLane::Silent,
            };
        }
        if edit_mode {
            return match (rebind_armed, value) {
                // The down half rides the rebind lane; the up half
                // and autorepeat are silence (a rebind is one
                // press).
                (true, 1) => KeyLane::Rebind,
                _ => KeyLane::Silent,
            };
        }
        return match value {
            // The down and the up halves both ride the injection
            // lane; autorepeat (value 2) dies here.
            0 | 1 => KeyLane::Inject,
            _ => KeyLane::Silent,
        };
    }
    KeyLane::Drift
}

// The arrow lane (night-cybercryo-3, the 600-LOC split): the
// keycode mapping and the echo/press/release live in their own file.
#[path = "player_arrows.rs"]
mod arrows;

pub(super) use arrows::{arrow_code, arrow_press, arrow_release};

/// Toggle the edit mode — the overlay's own lanes ring it (the
/// console bubble's settings window, the ring gesture; the retired
/// terminal verb's SIGUSR2 lane died with the verb,
/// night-masterzen-1). The mode flips the input
/// region (play: click-through; edit: the bubbles' own boxes attach
/// and carry) and brightens the rings.
pub(super) fn toggle_edit(
    control: &mut Array<MapData, u32>,
    session: &mut Session<'_>,
) -> Result<(), BubbleError> {
    session.edit_mode = !session.edit_mode;
    if session.edit_mode {
        // The door's own ask (night-cybergym-4, the separation
        // law): the window's row named the scope when it queued the
        // toggle — setup-float-position walks the FLOAT door, the
        // desktop cadence's three right-presses the FULL door; the
        // default is Float. The session carries the live answer the
        // lane gates read (the scene's mirror retired
        // night-depth-cleanup with the KEYS scope's last reader).
        session.edit_scope = session.scene.take_edit_scope_next();
        // The grab law, announced where the session already speaks —
        // the hint names the door the owner actually walked through
        // (the two powers never share a hint: the separation the
        // owner asked for, printed as the law it runs). The hint
        // prints BEFORE the mode marker on purpose: the marker must
        // stay the toggle's LAST print — the proof battery's marker
        // reader keeps a 16-char tail of the stdout stream, and a
        // marker followed by a long line falls out of that window
        // the moment the pipe coalesces both flushes (the Proof
        // lane caught exactly that: the [set] wait timed out, the
        // session stayed in edit mode, and the burst below it went
        // silent under the edit lane).
        match session.edit_scope {
            // night-cybercryo-1, the compact law: the toggle's help
            // is one short line, not a six-line wall at every toggle —
            // the full walk of the mode lives in the docs.
            crate::overlay::scene::EditScope::Float => say!(
                "oQs-control (positioning): press a bubble to select it, press it \
                 again and hold to drag — the keyboard is silent here, the window's \
                 edit-key rows own the rebinds"
            ),
            crate::overlay::scene::EditScope::Full => say!(
                "oQs-control: press a bubble to select it, press it again and hold \
                 to drag; a free key rebinds it, an arrow key makes it that arrow's \
                 button, a free key with nothing selected adds a bubble"
            ),
        }
    }
    if session.edit_mode && !session.held.is_empty() {
        // No held touch may survive into the edit lane (the oQs-ZADC
        // shape of the old held-button law): the touches lift
        // ATOMICALLY (the lift-all frame drops every slot in one
        // report) and the carry lane receives a clean pointer and a
        // clean screen — a held finger would fight every carry and
        // every click.
        if let Err(e) = session.touch.lift_all() {
            fail!("the touch lift on entering edit failed: {e}");
        }
        session.held.clear();
    }
    if session.edit_mode && !session.held_arrows.is_empty() {
        // The same law for the arrow keys: a stuck arrow would walk
        // the character forever while the owner edits bubbles.
        for (key, code) in session.held_arrows.clone() {
            if let Err(e) = arrow_release(control, session.injector, code) {
                fail!("the arrow release for '{key}' failed: {e}");
            }
        }
        session.held_arrows.clear();
    }
    if !session.edit_mode {
        // Leaving the edit mode is the settle lane: a bubble still
        // mid-carry parks where it stands and its settled place
        // joins the drops the loop-top persists (the owner's law —
        // the edit exit saves), and any pending rebind edits land in
        // the config file in the same settle write. The settle
        // print rides BEFORE the mode marker (the same law the entry
        // hint rides: the marker must stay the toggle's LAST print —
        // the proof battery's marker reader keeps a 16-char tail of
        // the stdout stream, and any line printed after the marker
        // pushes it out of that window).
        session.scene.settle_carry();
        persist_drops(session);
        // The line discipline: the settle line below rides the
        // writer, which closes any open letter line first.
        match crate::settings::save_unified(&*session.config, &session.scene.settings_snapshot()) {
            Ok(crate::settings::SaveOutcome::Written) => {
                say!("the oQs-control session saved")
            }
            // The diff law (night-kafein-1): an edit toggle that
            // moved nothing writes nothing — the banner names it.
            Ok(crate::settings::SaveOutcome::Unchanged) => {
                say!("the oQs-control session unchanged — nothing to write")
            }
            Err(e) => fail!(
                "the oQs-control session save failed: {e} — the changes stay \
                 for this session only"
            ),
        }
    }
    mark!("[{}]", if session.edit_mode { "set" } else { "play" });
    session.scene.set_edit(session.edit_mode)?;
    Ok(())
}

/// Handle one observed key event: route it through [`lane_for`] —
/// the touch lane (every bubble presses its own multitouch slot in
/// play mode) and the press feedback (the scene brightens the
/// bubble while its key is down). The edit mode itself no longer
/// rides a key: the console's settings window and the ring gesture ring
/// [`toggle_edit`] through the scene's own verdict lane. The terminal print stays as the diagnostic lane.
/// Injection failures print and the player stays up; scene failures
/// are the shutdown lane (the caller maps them to
/// [`ExitReason::DisplayGone`]).
///
/// night-cybergym-8, the held-release law: the UP half of a key
/// whose finger is still down (a held touch or a held arrow)
/// ALWAYS rides the injection lane — the owner's live tornado
/// report traced to a gate key's release swallowed by the typed-
/// input lane: the ghost contact held its bubble's position
/// forever, the compositor's cursor fought the physical mouse, and
/// the BTN_TOUCH book desynced so badly even the anti-tornado
/// resync's early-return skipped the sweep. A lane change may own
/// every NEW stroke; it never inherits a held finger.
pub(super) fn handle_key_event(
    control: &mut Array<MapData, u32>,
    session: &mut Session<'_>,
    keycode: u32,
    value: u32,
) -> Result<(), BubbleError> {
    let key = keys::key_for_keycode(keycode);
    // night-cybergym-5, the armed edit-key row: while a row waits
    // for its key, the typing owns the keyboard — the armed fact
    // feeds the pure classifier FIRST (it outranks the inject and
    // the rebind lanes in either mode).
    let edit_armed = session.scene.kbd_input_armed();
    // The separation law (night-cybergym-4): the rebind lane rides
    // the FULL scope — the Float door (the positioning mode) keeps
    // the keyboard silent, so a game key pressed mid-positioning
    // never rewrites a bubble. Pure fact into the pure classifier.
    // The held-touch fact (night-cybergym-8): this key's down half
    // already injected — its up half must lift, whatever lane owns
    // the keyboard now.
    let rebind_armed =
        session.edit_mode && session.edit_scope == crate::overlay::scene::EditScope::Full;
    let held_touch =
        key.is_some_and(|k| session.held.contains(&k) || session.held_arrows.contains_key(&k));
    match lane_for(
        edit_armed,
        session.edit_mode,
        rebind_armed,
        key.is_some(),
        value,
        held_touch,
    ) {
        KeyLane::Silent => Ok(()),
        KeyLane::EditInput => {
            // lane_for guarantees: a domain key, the down edge, while
            // a row stands armed (pinned by the lane tests).
            let key = key.expect("the typed-input lane implies a domain key");
            session.scene.kbd_input_press(key)
        }
        KeyLane::Drift => {
            // An observed-domain keycode with no key is filter or
            // test drift — print the honest marker, never a lie.
            mark!("[{keycode}]");
            Ok(())
        }
        KeyLane::Rebind => {
            // lane_for guarantees: a domain key, inside the edit
            // mode, value 1 (the down edge — pinned by the lane
            // tests).
            let key = key.expect("the rebind lane implies a domain key");
            rebind_lane(session, key)
        }
        KeyLane::Inject => {
            // lane_for guarantees: a domain key, outside the edit
            // mode, value 0 or 1 (pinned by the lane tests).
            let key = key.expect("the inject lane implies a domain key");
            inject_lane(control, session, key, value)
        }
    }
}

/// The rebind lane (edit mode, a domain key's down half). The
/// rebind target: the carried bubble, else the selection (the last
/// bubble pressed in the edit mode — it stands until the owner
/// selects another, presses the empty scene, or leaves the mode;
/// there is no clock on it). No target: the ADD lane (the deferred
/// lanes gone live — the owner's ask: "user can add upto 50 key or
/// delete upto 0"): a FREE key spawns its bubble at the output's
/// center (the cascade law); a taken key names its owner honestly.
///
/// night-cybergym-3, the arrow lane: pressing an ARROW on the
/// selected bubble makes it that arrow's BUTTON — the key and the
/// inject both the arrow, the icon the arrow's glyph, the function
/// the real arrow event (the owner's ask: "press the right arrow
/// and the bubble becomes ->"). The letters never collide with the
/// arrows: the default pad is arrow-keyed, so a fresh install's
/// a..z answer nobody but the owner.
pub(super) fn rebind_lane(
    session: &mut Session<'_>,
    key: crate::keys::Key,
) -> Result<(), BubbleError> {
    // The line discipline (night-cafe, re-cut in night-cybercryo-1):
    // this lane prints banners, and every one rides the writer, which
    // closes a letter line the inject lane left open before the first
    // — no lane needs a close of its own.
    let Some(target) = session.scene.selected_key() else {
        // The ADD lane: a free key spawns its bubble.
        if session.config.slot_for_key(key).is_some() {
            say!(
                "key '{key}' already owns a bubble — select that bubble to \
                 rebind it, or pick a free key"
            );
            return Ok(());
        }
        // The guards first (the key free, the list under the 50-key
        // law), then the scene's live spawn (the repaint and the
        // input region follow; the inject is the key's own default —
        // an arrow key spawns the arrow button), then the config's
        // row — the two lists never drift.
        if session.config.bubbles.len() >= crate::config::MAX_BUBBLES {
            say!(
                "{} bubbles — the ceiling is {} (the owner's spec); \
                 delete one first",
                session.config.bubbles.len(),
                crate::config::MAX_BUBBLES
            );
            return Ok(());
        }
        match session.scene.spawn_bubble(key) {
            Ok((x, y)) => {
                // The scene placed it; the config's row follows,
                // saved on the spot (the same immediate lane a drop
                // rides).
                let bubble = crate::config::Bubble {
                    key,
                    x,
                    y,
                    inject: crate::config::default_inject_for(key),
                };
                match session.config.add_bubble(bubble) {
                    Ok(()) => {
                        // night-cybermaster-6, the one-writer law made
                        // whole: the add lane once called the config's
                        // OWN save - a bubbles-only text with no [zxq]
                        // half and no hash-sha256 seal - so an add
                        // through the keyboard left the file unsealed
                        // until the next unified write, and a crash in
                        // that window cost the owner the WHOLE settings
                        // estate on the next boot (the no-seal lane
                        // seeded defaults). The add persists through
                        // the ONE writer now, the same lane every
                        // persist rides: both halves, one seal.
                        match crate::settings::save_unified(
                            &session.config,
                            &session.scene.settings_snapshot(),
                        ) {
                            Ok(_) => {
                                say!("bubble '{key}' added at ({x}, {y}) — drag it home")
                            }
                            Err(e) => fail!(
                                "the add-save failed: {e} — '{key}' lives for this \
                                 session only"
                            ),
                        }
                    }
                    Err(e) => fail!("{e}"),
                }
            }
            Err(e) => fail!("the add failed: {e}"),
        }
        return Ok(());
    };
    match key {
        crate::keys::Key::Arrow(arrow) => {
            // The arrow retarget: the bubble becomes the arrow's own
            // button — key and inject both the arrow.
            let to = crate::keys::Key::Arrow(arrow);
            if target == to {
                say!("bubble '{target}' is already the {arrow} arrow button");
                return Ok(());
            }
            let inject = crate::config::inject_for_arrow(arrow);
            match session.config.retarget_arrow(target, arrow) {
                Ok(()) => {
                    say!(
                        "bubble '{target}' is now the {arrow} arrow button — \
                         the arrow key holds it, the arrow event is real"
                    );
                    // The scene's live bubble list follows the
                    // config: the next repaint renders the arrow
                    // glyph at the same place. A scene failure here
                    // is the shutdown lane like every other scene
                    // write.
                    session.scene.rebind_bubble(target, to, inject)
                }
                Err(e) => {
                    // A collision (another bubble already owns the
                    // arrow key) refuses without touching anything.
                    say!("{e}");
                    Ok(())
                }
            }
        }
        key @ crate::keys::Key::Char(_) => {
            if target == key {
                say!("bubble '{target}' already answers to '{key}'");
                return Ok(());
            }
            // The inject rides unchanged (the function stays; the
            // trigger moves) — read from the config before the
            // rebind moves the row.
            let inject = session
                .config
                .bubble_for_key(target)
                .map(|bubble| bubble.inject)
                .unwrap_or(crate::config::BubbleInject::Pointer);
            match session.config.rebind(target, key) {
                Ok(()) => {
                    say!("bubble '{target}' is now bound to '{key}'");
                    // The scene's live bubble list follows the
                    // config: the next repaint renders the new key's
                    // glyph at the same place.
                    session.scene.rebind_bubble(target, key, inject)
                }
                Err(e) => {
                    // A collision (another bubble already answers to
                    // the key) refuses without touching anything.
                    say!("{e}");
                    Ok(())
                }
            }
        }
    }
}

/// The injection lane (play mode, a domain key's down/up halves).
/// The arrow injects ride the echo law ([`arrow_press`] /
/// [`arrow_release`]); the pointer injects press the bubble's OWN
/// multitouch slot (oQs-ZADC); the press feedback rides both.
pub(super) fn inject_lane(
    control: &mut Array<MapData, u32>,
    session: &mut Session<'_>,
    key: crate::keys::Key,
    value: u32,
) -> Result<(), BubbleError> {
    if value == 1 {
        // The down half: the injection plus the press feedback.
        // The click lands at the bubble's CENTER (the
        // click-center law, night-masterclass-1): the owner
        // aims with the visible circle — a corner click missed
        // the X button by half the bubble, the center click
        // lands where the eye aims.
        //
        // The letter is the DIAGNOSTIC lane, and diagnostics live in
        // the depth lane (night-cybergym-16, the owner's report: a
        // PUBG session's a s d w q r holds dirtied the clean-mode
        // foreground terminal with a stream of letters — "the
        // foreground terminal that runs zenictra is really dirty,
        // full of words"). The clean `on` terminal now stays silent
        // while the keys play; `on -v` keeps every letter (the proof
        // batteries' letter instruments ride the depth lane's own
        // spawn). The guard's Ctrl+C law is untouched — the one live
        // byte still answers.
        if session.verbose {
            // night-cafe, the line discipline: every banner and every
            // marker ends its own line, so the letters always start at
            // column 0 — no blank line opens before them, none glues
            // onto the line before them. Tokens ride space-separated,
            // so a run reads "a b up down" and never "aabaupupdown".
            if LETTER_LINE_OPEN.swap(true, Ordering::SeqCst) {
                print!(" ");
            }
            print!("{key}");
            let _ = std::io::stdout().flush();
        }
        if let Some(slot) = session.config.slot_for_key(key) {
            let (bubble_x, bubble_y, bubble_inject) = {
                let bubble = session
                    .config
                    .bubbles
                    .get(slot)
                    .expect("slot_for_key found the bubble in this list");
                (bubble.x, bubble.y, bubble.inject)
            };
            if let Some(code) = arrow_code(bubble_inject) {
                // The arrow-bubble lane (night-masterzen-1): the
                // key press injects a real ARROW key, not a
                // touch — the FPS movement pad. Keys are
                // independent: a held arrow rides its keydown,
                // two held arrows walk a diagonal. The arrow
                // lane still rides the pointer device (the oQs-ZADC
                // split: keys are the pointer's, touches are
                // the touchscreen's). (night-cybergym-3: the
                // arrow tap — press, pause, release off one
                // keydown — died with the tap mode; arrows
                // hold, full stop.)
                //
                // The echo law (night-cybergym-3, the 50-key law):
                // uinput's write path re-enters input_event() —
                // the tap's own probe — so the injection rides
                // the suppression slot (see [`arrow_press`]) or
                // the player would chase its own echo forever.
                if let Err(e) = arrow_press(control, session.injector, code) {
                    // Not a shutdown lane: the write hiccup names
                    // itself and the session continues.
                    fail!("the arrow key for '{key}' failed: {e}");
                } else {
                    session.held_arrows.insert(key, code);
                }
            } else {
                // The touch lane (oQs-ZADC): the bubble's OWN
                // slot takes the touch at the bubble's CENTER
                // (the click-center law, night-masterclass-1 —
                // the eye aims at the circle, the touch lands
                // at its center). No aim, no settle, no motion
                // frame: the touch lands where it lives, so no
                // swipe can be read from the wire and the aim
                // never jumps (the owner's Free Fire law). The
                // retired one-button/drag-walk branch used to
                // walk the one pointer here — the touchscreen
                // made it obsolete: every bubble is its own
                // finger.
                let (cx, cy) = crate::overlay::scene::click_center(
                    bubble_x,
                    bubble_y,
                    session.config.global.size_px,
                );
                // night-cybergym-3: hold is the only touch
                // behavior — the tap twin (down, the 40 ms
                // schedule pause, up) retired with the mode.
                // The key holds the finger down, realtime;
                // the keyup lifts it below.
                let result = session.touch.press(slot, cx, cy).map(|()| {
                    session.held.insert(key);
                });
                if let Err(e) = result {
                    // Not a shutdown lane: the write hiccup names
                    // itself and the session continues.
                    fail!("the touch for '{key}' failed: {e}");
                }
            }
            session.scene.set_pressed(key, true)?;
        }
    } else {
        // The up half: every bubble lifts its OWN touch slot
        // (the oQs-ZADC law: every bubble's keyup lifts its own
        // finger — the one-button "last held key" law is
        // retired, two held bubbles are two touches and the
        // first to lift never disturbs the other), arrows
        // release their key (independent, no shared law, the
        // echo law riding), every bubble drops its press
        // feedback.
        if let Some(slot) = session.config.slot_for_key(key) {
            let bubble_inject = {
                let bubble = session
                    .config
                    .bubbles
                    .get(slot)
                    .expect("slot_for_key found the bubble in this list");
                bubble.inject
            };
            if let Some(code) = arrow_code(bubble_inject) {
                if session.held_arrows.remove(&key) == Some(code)
                    && let Err(e) = arrow_release(control, session.injector, code)
                {
                    fail!("the arrow release failed: {e}");
                }
            } else {
                session.held.remove(&key);
                if let Err(e) = session.touch.lift(slot) {
                    fail!("the touch lift for '{key}' failed: {e}");
                }
            }
        }
        session.scene.set_pressed(key, false)?;
    }
    Ok(())
}
