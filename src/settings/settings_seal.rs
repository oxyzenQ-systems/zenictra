// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The settings seal (night-cybercryo-3, the 600-LOC split): the unified writer moved whole from settings/mod.rs — carries_the_seal, seal_is_legacy, unified_toml, save_unified_at, save_unified, plant_fresh, and the arm/disarm mode lanes. One concern one file: the hash-verified envelope and its write verbs.

use crate::config::{Config, atomic_write};
use std::path::{Path, PathBuf};

use super::codec::{fmt_opacity, read_settings_file};
use super::hash::{sha256, to_hex64};

use super::*;

/// True when the file's last meaningful line is the hash seal — the
/// unified shape's own marker (a seal-less file is the legacy shape
/// or the first-run plant, the migration lane's business). Both the
/// sha256 seal and the legacy sha512 one carry it.
pub(crate) fn carries_the_seal(text: &str) -> bool {
    text.lines()
        .rev()
        .find(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#'))
        .is_some_and(|l| l.trim_start().starts_with("hash"))
}

/// True when the file's seal is the LEGACY one — a bare `hash =
/// "<128 hex>"` line (SHA-512, the pre-cybergym-4 spelling). The
/// load's one-time re-seal reads this: honest bytes under the older
/// seal, re-sealed as sha256 on the first successful write.
pub(crate) fn seal_is_legacy(text: &str) -> bool {
    text.lines()
        .rev()
        .find(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#'))
        .is_some_and(|l| {
            let line = l.trim_start();
            line.starts_with("hash") && !line.starts_with("hash-sha256")
        })
}

/// The unified save's verdict (night-kafein-1, the owner's diff
/// law: "if there is no byte-to-byte change, skip — a user can
/// keep clicking save while nothing moved"): `Written` when the
/// atomic write landed, `Unchanged` when the file already carried
/// the exact bytes the writer would have produced — no temp file,
/// no fsync, no rename, no read-back (the energy and the disk
/// both stay untouched; the banners name the skip honestly).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveOutcome {
    /// The bytes differed — the atomic write landed and verified.
    Written,
    /// The file already stood byte-for-byte identical — nothing was
    /// written (the brute-force save lane's own block).
    Unchanged,
}

/// The ONE writer (night-cybergym-3): the whole estate in one file
/// — the bubbles and their `[global]` chrome, the settings' own
/// `[zxq]` family — sealed by one SHA-256 hash over every byte
/// above the seal line (night-cybergym-4: the owner's
/// simpler-and-faster law, the key explicit — `hash-sha256`). The
/// `[global]` legacy trio (opacity,
/// gradient pair, size) mirrors the LIVE settings values, so the
/// file never shows two numbers for one knob: `[zxq]` owns them,
/// the `[global]` block is the old-file seed kept in sync at every
/// write.
pub fn unified_toml(config: &Config, settings: &Settings) -> String {
    let mut out = String::new();
    out.push_str("# zenictra configuration — ONE file (night-cybergym-3): the\n");
    out.push_str("# bubbles, the chrome, and the oxyzenQ-77ADC settings, sealed by the\n");
    out.push_str("# hash-sha256 line at the bottom (night-cybergym-4: sha256, the\n");
    out.push_str("# owner's simpler-and-faster law, the key explicit). The seal\n");
    out.push_str("# covers EVERY byte above it — hand edits are legal only while\n");
    out.push_str("# zenictra is off; a load that does not verify refuses to run;\n");
    out.push_str("# `zenictra config-setup-new` plants a fresh one. NOTE: sha256sum\n");
    out.push_str("# of the WHOLE file will not match the seal BY DESIGN — a line\n");
    out.push_str("# cannot hash itself; verify the bytes ABOVE the seal line.\n\n");
    out.push_str("[global]\n");
    // The legacy trio, mirrored from the live settings: one truth,
    // one mirror, never two numbers for one knob.
    out.push_str(&format!("opacity = {}\n", fmt_opacity(settings.opacity)));
    out.push_str(&format!(
        "gradient_start = \"{}\"\n",
        settings.color.to_hex()
    ));
    out.push_str(&format!(
        "gradient_end = \"{}\"\n",
        settings.theme.pair().1.to_hex()
    ));
    out.push_str(&format!("size_px = {}\n", settings.size_px));
    // The console chrome's parked place: written only once it left
    // the reserved corner (a fresh install's file stays lean).
    if let Some((x, y)) = config.console {
        out.push_str(&format!("console_x = {x}\n"));
        out.push_str(&format!("console_y = {y}\n"));
    }
    // The window's parked place (night-cybergym-3, the
    // drag-by-header law): the same lean law — the center is the
    // silent default.
    if let Some((x, y)) = config.window {
        out.push_str(&format!("window_x = {x}\n"));
        out.push_str(&format!("window_y = {y}\n"));
    }
    out.push_str(&crate::config::bubbles_body(config));
    out.push('\n');
    out.push_str(&settings.settings_body());
    // The seal: over every byte above this line's own start.
    let hash = sha256(out.as_bytes());
    out.push_str(&format!("hash-sha256 = \"{}\"\n", to_hex64(&hash)));
    out
}

/// The unified save at an explicit path: validate BOTH halves, then
/// the DIFF LAW (night-kafein-1) — read the standing file and
/// compare its bytes against the text the writer would land; equal
/// bytes answer [`SaveOutcome::Unchanged`] and the write never
/// runs (no temp file, no fsync, no rename, no read-back — the
/// repeated save-click the owner flagged wastes nothing). A
/// missing file (the first-run plant), a refused read (the path
/// law's own verdict — the write lane reports its own error), or
/// differing bytes rides the atomic write (0600), then the file is
/// READ BACK and the seal verified — the settings that run are the
/// settings that verified on the disk, not the ones in memory (the
/// OPSEC law's read-back, widened to the whole estate).
pub fn save_unified_at(
    path: &Path,
    config: &Config,
    settings: &Settings,
) -> Result<SaveOutcome, SettingsError> {
    config
        .validate()
        .map_err(|e| SettingsError::Validate(e.to_string()))?;
    settings.validate()?;
    let text = unified_toml(config, settings);
    // The diff law: the exact bytes already on disk mean the save
    // is a no-op. `read_settings_file` is the path-security read —
    // a planted file is refused there and falls through to the
    // write lane below, which names its own refusal.
    if let Ok(standing) = read_settings_file(path)
        && standing == text
    {
        return Ok(SaveOutcome::Unchanged);
    }
    atomic_write(path, &text, 0o600)
        .map_err(|e| SettingsError::Write(format!("{}: {e}", path.display())))?;
    let back = read_settings_file(path).map_err(|e| {
        SettingsError::Write(format!("{}: the read-back failed: {e}", path.display()))
    })?;
    Settings::parse(&back, path).map_err(|e| match e {
        tampered @ SettingsError::Tampered { .. } => SettingsError::Write(format!(
            "{}: the read-back did not verify: {tampered}",
            path.display()
        )),
        other => other,
    })?;
    Ok(SaveOutcome::Written)
}

/// The unified save to the config's own path (the player's every
/// persist lane — a bubble drop, a sheet change, an add, a remove —
/// rides this one writer).
pub fn save_unified(config: &Config, settings: &Settings) -> Result<SaveOutcome, SettingsError> {
    let path = Config::path().map_err(|e| SettingsError::Path(e.to_string()))?;
    save_unified_at(&path, config, settings)
}

/// The `zenictra config-setup-new` verb's core: plant a fresh ONE
/// file (night-cybergym-3) — the default settings AND the default
/// layout, sealed together. A HEALTHY existing file refuses
/// (accidental overwrite protection — deleting a good estate by
/// reflex is the mistake the refusal names); a tampered, broken, or
/// missing file is exactly the state the fresh plant fixes. The
/// fresh plant is a FULL reset: a file that does not verify cannot
/// have its bubbles trusted either — the seal is the whole file's
/// now, and the reset is whole with it.
pub fn plant_fresh() -> Result<PathBuf, SettingsError> {
    let path = Config::path().map_err(|e| SettingsError::Path(e.to_string()))?;
    let fresh_settings = Settings::default();
    let fresh_config = Config::default_config();
    let verdict = match read_settings_file(&path) {
        // A readable file: healthy refuses, broken plants.
        Ok(text) => match Settings::parse(&text, &path).and_then(|s| s.validate()) {
            Ok(()) => Err(format!(
                "the current settings file is healthy — delete {} by hand first if \
                 you mean to replace it",
                path.display()
            )),
            Err(e) => {
                eprintln!("zenictra: {e} — planting the fresh estate");
                Ok(())
            }
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => {
            eprintln!(
                "zenictra: {} is unreadable ({e}) — planting the fresh estate",
                path.display()
            );
            Ok(())
        }
    };
    match verdict {
        Err(refusal) => {
            eprintln!("zenictra: {refusal}");
            Err(SettingsError::Validate(refusal))
        }
        Ok(()) => {
            save_unified_at(&path, &fresh_config, &fresh_settings)?;
            Ok(path)
        }
    }
}

/// The read-only arming (the OPSEC posture): chmod 0444 the ONE
/// config file (night-cybergym-3 — the bubbles and the settings
/// ride the same zenictra.toml, so one fence covers the whole
/// estate) — while the player lives, the config plane is read-only
/// for every user (root can force past a chmod; the hash is the
/// detector, this is the fence). Best-effort by design: a mode the
/// filesystem refuses (a read-only mount, a foreign-owned file the
/// load already refused) prints and plays on.
pub fn arm_readonly() {
    if let Ok(path) = Config::path() {
        set_mode(&path, 0o444);
    }
}

/// The disarm (the player's exit lane): restore 0600 so the owner
/// can hand-edit with zenictra off — the law's own lane.
pub fn disarm_readonly() {
    if let Ok(path) = Config::path() {
        set_mode(&path, 0o600);
    }
}

/// One chmod, honestly reported on failure.
fn set_mode(path: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    match std::fs::metadata(path) {
        Ok(md) => {
            let mut perms = md.permissions();
            perms.set_mode(mode);
            if let Err(e) = std::fs::set_permissions(path, perms) {
                eprintln!(
                    "zenictra: could not set mode {mode:o} on {} ({e}) — the hash \
                     verification stays the tamper detector",
                    path.display()
                );
            }
        }
        Err(_) => {
            // A file that does not exist is not armed; the plant or
            // the first run owns it.
        }
    }
}
