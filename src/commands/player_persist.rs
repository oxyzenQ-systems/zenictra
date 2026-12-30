// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The player's PERSIST half (night-cybercryo-3, the 600-LOC split): the settle writes moved whole from player.rs — setting_changes (the verbose ledger's diff), persist_adc, persist_drops, persist_bubble_edits. One concern one file.

use super::Session;
use crate::config::Config;
use crate::overlay::scene::Scene;
use crate::settings::Settings;

/// Space the PRISTINE pad for the live output (night-cybermaster-5,
/// the owner's law: zenictra is adaptive, nothing about the screen
/// size is switched by hand). The pad a first run or
/// `config-setup-new` plants is spaced for the base 1920x1200; the
/// moment the compositor has named the output this lane gives a
/// still-pristine pad that output's canvas — proportionally, every
/// bubble on screen — the scene repaints on the spaced layout and
/// the sealed file is written ONCE with it, so the next boot reads
/// the pad this boot shows (a written layout is no longer pristine;
/// the lane never fires twice for one estate). Three verdicts, each
/// by law: a layout the owner has touched never re-scales; the base
/// canvas rewrites nothing; a compositor that has named no valid
/// output yet leaves the pad to the file's stored canvas. A refused
/// write is named and the pad lives for the session only — the
/// player's own honesty for every save.
pub(crate) fn space_pristine_pad(scene: &mut Scene, config: &mut Config, settings: &Settings) {
    let canvas =
        Config::canvas_for_output(scene.width(), scene.height()).unwrap_or(settings.canvas);
    let Some(spaced) = config.pristine_for(canvas) else {
        return;
    };
    let layout = spaced.bubbles;
    if let Err(e) = scene.replace_layout(layout.clone()) {
        eprintln!("zenictra: the pristine pad could not follow this output: {e}");
        return;
    }
    if let Err(e) = config.set_layout(layout) {
        eprintln!("zenictra: the pristine pad could not be taken: {e}");
        return;
    }
    if let Err(e) = crate::settings::save_unified(config, settings) {
        eprintln!(
            "zenictra: the pristine pad could not be saved for this output ({e}) — it lives \
             for this session only"
        );
    }
}

/// Persist the completed carries: the scene hands out (key, x, y)
/// drops, the config takes the positions, the file is regenerated.
/// A failed save is not fatal — the live session keeps the new
/// position; the file keeps the old one, and the refusal names it.
/// The console bubble's drop rides the same lane
/// (night-masterzen-3): one drop, one save, one banner.
/// The oQs-ZADC persist lane (night-masterzen-2; the ONE writer since
/// night-cybergym-3): the sheet's dirty settings land in the
/// unified zenictra.toml — BOTH halves serialized, the whole file
/// sealed, atomic write, read back, verify — and the oQs-ZADC
/// profile retunes the injector's spin tail realtime. A failed save
/// prints and the live session keeps its changes (the same honesty
/// the drag-save lane carries).
/// Every setting that moved between two snapshots, named old to new
/// (night-cybergym-12, the honest ledger): the engine above all — the
/// owner changed the scheduler from the sheet and the terminal said
/// nothing ("verbose bohong"). Pure over the settings model, so the
/// vocabulary is pinned without a terminal.
pub(crate) fn setting_changes(
    old: &crate::settings::Settings,
    new: &crate::settings::Settings,
) -> Vec<String> {
    let mut out = Vec::new();
    if old.engine != new.engine {
        out.push(format!(
            "engine {} -> {} (spin tail {} us -> {} us)",
            old.engine.as_str(),
            new.engine.as_str(),
            live_tail_us(old.engine),
            live_tail_us(new.engine)
        ));
    }
    if old.style != new.style {
        out.push(format!(
            "style {} -> {}",
            old.style.as_str(),
            new.style.as_str()
        ));
    }
    if old.theme != new.theme {
        out.push(format!(
            "theme {} -> {}",
            old.theme.as_str(),
            new.theme.as_str()
        ));
    }
    if old.opening != new.opening {
        out.push(format!(
            "opening {} -> {}",
            old.opening.as_str(),
            new.opening.as_str()
        ));
    }
    if old.motion != new.motion {
        out.push(format!(
            "bubble animation {} -> {}",
            old.motion.as_str(),
            new.motion.as_str()
        ));
    }
    if old.size_px != new.size_px {
        out.push(format!("size {} px -> {} px", old.size_px, new.size_px));
    }
    if old.opacity != new.opacity {
        out.push(format!("fade {:.1} -> {:.1}", old.opacity, new.opacity));
    }
    if old.color != new.color {
        out.push(format!(
            "color {} -> {}",
            old.color.to_hex(),
            new.color.to_hex()
        ));
    }
    if old.colors != new.colors {
        out.push(format!(
            "color slots {} -> {}",
            old.colors.len(),
            new.colors.len()
        ));
    }
    if old.canvas != new.canvas {
        out.push(format!(
            "canvas {}x{} -> {}x{}",
            old.canvas.0, old.canvas.1, new.canvas.0, new.canvas.1
        ));
    }
    if old.canvases != new.canvases {
        out.push(format!(
            "canvas presets {} -> {}",
            old.canvases.len(),
            new.canvases.len()
        ));
    }
    out
}

/// The profile's LIVE tail, microseconds — the number the click
/// actually lands (night-frontier-Z14, move 4): the adaptive
/// profile rides its boot calibration (the nominal 200 us law
/// when the boot ran another profile), the fixed profiles their
/// own constants. One source for the retune and the verbose
/// diff — the ledger's words can never drift from the landing.
fn live_tail_us(engine: crate::settings::AdcEngine) -> u64 {
    match engine {
        crate::settings::AdcEngine::Adaptive => crate::inject::adaptive_tail_ns() / 1_000,
        _ => engine.spin_us(),
    }
}

pub(super) fn persist_adc(session: &mut Session<'_>) {
    if let Some(changed) = session.scene.take_adc_change() {
        crate::inject::set_spin_tail_ns(live_tail_us(session.scene.adc_engine()) * 1_000);
        // The honest ledger (night-cybergym-12): every changed field,
        // old to new — the verbose lane only, one line a change, the
        // terminal's own answer to the click the sheet just took.
        if session.verbose {
            for change in setting_changes(&session.last_settings, &changed) {
                say!("setting — {change}");
            }
        }
        session.last_settings = changed.clone();
        match crate::settings::save_unified(&*session.config, &changed) {
            // The diff law (night-kafein-1): the bytes already stood
            // — nothing to write, nothing to say.
            Ok(crate::settings::SaveOutcome::Unchanged) => {}
            Ok(crate::settings::SaveOutcome::Written) => {}
            Err(e) => fail!(
                "the settings save failed: {e} — the changes stay live for \
                 this session only"
            ),
        }
    }
}

pub(super) fn persist_drops(session: &mut Session<'_>) {
    // night-cybergym-3, the ONE writer: every drag-save writes the
    // WHOLE estate (the bubbles, the chrome, the settings) under
    // one seal — there is no second file to drift from.
    for (key, x, y) in session.scene.take_drops() {
        // The line discipline (night-cafe): the drop banners close any
        // open letter line before the first one.
        if session.config.set_position(key, x, y) {
            match crate::settings::save_unified(
                &*session.config,
                &session.scene.settings_snapshot(),
            ) {
                Ok(crate::settings::SaveOutcome::Written) => {
                    say!("bubble '{key}' saved at ({x}, {y})")
                }
                // The diff law (night-kafein-1): the file already
                // carried this place — the banner stays silent.
                Ok(crate::settings::SaveOutcome::Unchanged) => {}
                Err(e) => fail!(
                    "the drag-save failed: {e} — '{key}' stays at the new \
                     place for this session only"
                ),
            }
        }
    }
    if let Some((x, y)) = session.scene.take_console_drop() {
        session.config.set_console(x, y);
        match crate::settings::save_unified(&*session.config, &session.scene.settings_snapshot()) {
            Ok(crate::settings::SaveOutcome::Written) => {
                say!("the console bubble saved at ({x}, {y})")
            }
            Ok(crate::settings::SaveOutcome::Unchanged) => {}
            Err(e) => fail!(
                "the console save failed: {e} — it stays at the new place \
                 for this session only"
            ),
        }
    }
    // The oQs-control window's park (night-cybergym-3, the
    // drag-by-header law): the same one-save lane a console drop
    // rides. The scene half (settle_window -> window_drop) and the
    // config half (set_window) have existed since the grip landed —
    // but the player never DRAINED the queue, so the park lived for
    // the session only and the window returned to the canvas's
    // center on the next `on` (the exact half-wired gimmick the
    // completion pass exists to kill). One park, one save, one
    // banner — the window's own words.
    if let Some((x, y)) = session.scene.take_window_drop() {
        session.config.set_window(x, y);
        match crate::settings::save_unified(&*session.config, &session.scene.settings_snapshot()) {
            Ok(crate::settings::SaveOutcome::Written) => {
                say!("the oQs-control window saved at ({x}, {y})")
            }
            Ok(crate::settings::SaveOutcome::Unchanged) => {}
            Err(e) => fail!(
                "the window save failed: {e} — it stays at the new place \
                 for this session only"
            ),
        }
    }
}

/// The bubble-edit persist lane (the deferred lanes gone live): the
/// del pill's key leaves the config, the browser's loaded layout
/// becomes the config's bubbles — each its own immediate save, the
/// same law a drop rides (a failed save names itself; the live
/// scene keeps its state either way).
pub(super) fn persist_bubble_edits(session: &mut Session<'_>) {
    if let Some(key) = session.scene.take_deleted_bubble()
        && session.config.remove_bubble(key)
    {
        match crate::settings::save_unified(&*session.config, &session.scene.settings_snapshot()) {
            Ok(crate::settings::SaveOutcome::Written) => {
                say!("bubble '{key}' removed — the config follows")
            }
            Ok(crate::settings::SaveOutcome::Unchanged) => {}
            Err(e) => fail!(
                "the remove-save failed: {e} — '{key}' stays out only \
                 for this session"
            ),
        }
    }
    if let Some(layout) = session.scene.take_loaded_layout() {
        let count = layout.len();
        // The load's own name (night-cybergym-12, the honest ledger):
        // the old banner said only "the session loaded" — four loads in
        // a row read as one lying line. The pill's name answers here.
        let name = session
            .scene
            .take_loaded_name()
            .map(|n| format!("'{n}' "))
            .unwrap_or_default();
        match session.config.set_layout(layout) {
            Ok(()) => {
                match crate::settings::save_unified(
                    &*session.config,
                    &session.scene.settings_snapshot(),
                ) {
                    Ok(crate::settings::SaveOutcome::Written) => {
                        say!(
                            "the session {name}loaded — {count} bubbles, the \
                                      config follows"
                        )
                    }
                    Ok(crate::settings::SaveOutcome::Unchanged) => {}
                    Err(e) => fail!(
                        "the load-save failed: {e} — the layout lives for \
                             this session only"
                    ),
                }
            }
            Err(e) => fail!("the load refused: {e}"),
        }
    }
    // The window's layout edit (night-masterzen-3): an add-bubble, a
    // del-bubble, or a save-setup — the whole live layout, the same
    // lane a session load rides, its own honest name.
    if let Some(layout) = session.scene.take_layout_edit() {
        let count = layout.len();
        match session.config.set_layout(layout) {
            Ok(()) => {
                match crate::settings::save_unified(
                    &*session.config,
                    &session.scene.settings_snapshot(),
                ) {
                    Ok(crate::settings::SaveOutcome::Written) => {
                        say!(
                            "the setup saved — {count} bubbles, the \
                                      config follows"
                        )
                    }
                    // The diff law (night-kafein-1): the brute-force
                    // save-setup — a user clicking save over and over
                    // while nothing moved — writes nothing, fsyncs
                    // nothing, and the banner names the skip.
                    Ok(crate::settings::SaveOutcome::Unchanged) => {
                        say!("the setup unchanged — nothing to write")
                    }
                    Err(e) => fail!(
                        "the setup-save failed: {e} — the layout lives for \
                             this session only"
                    ),
                }
            }
            Err(e) => fail!("the setup refused: {e}"),
        }
    }
}
