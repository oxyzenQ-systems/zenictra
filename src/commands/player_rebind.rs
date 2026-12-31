// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The REBIND lane (night-cybermaster-6, the 600-LOC split): the
//! edit mode's key-assignment lane moved whole from player_lanes.rs
//! — the selection-targeted rebind and the free-key ADD lane, the
//! arrow retarget, and the one-writer persistence both ride. One
//! concern one file: the lane decision and the injection lane stay
//! in player_lanes.rs.

use crate::overlay::scene::BubbleError;

use super::*;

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
/// arrows: a retarget trades the letter FOR the arrow in place (the
/// bubble keeps its slot), and the fresh pad owns only a, b, c, d
/// (night-cybermaster-7) — every arrow is free on a fresh install.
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
                            session.config,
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
