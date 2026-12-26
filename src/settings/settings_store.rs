// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The settings store (night-cybercryo-3, the 600-LOC split): the persistence lanes moved whole from settings/mod.rs — load, load_unified, migrate, seeded_from, settings_body, to_toml, save_at — plus the read fence and its byte cap. One concern one file.

use crate::config::Config;
#[cfg(test)]
use crate::config::atomic_write;
use std::path::Path;

use super::codec::fmt_opacity;
use super::codec::read_settings_file;
use super::hash::to_hex64;
use super::seal::{carries_the_seal, seal_is_legacy};

use super::*;

impl Settings {
    pub fn load(config: &Config) -> Result<Self, SettingsError> {
        let path = Config::path().map_err(|e| SettingsError::Path(e.to_string()))?;
        Self::load_unified(&path, config)
    }

    /// The unified load at an explicit path (the seam the tests
    /// use): the seal's verdict decides the lane.
    pub fn load_unified(path: &Path, config: &Config) -> Result<Self, SettingsError> {
        match read_settings_file(path) {
            Ok(text) => {
                if carries_the_seal(&text) {
                    // The unified shape: the seal covers the WHOLE
                    // file — bubbles and settings together (a wider
                    // seal than the old store ever had).
                    let settings = Self::parse(&text, path)?;
                    settings.validate()?;
                    // night-cybergym-4, the one-time re-seal: a file
                    // whose seal is the LEGACY bare `hash` (SHA-512)
                    // verified honestly, but the owner's law names
                    // sha256 under its explicit `hash-sha256` key.
                    // The same values re-seal now (best-effort: a
                    // read-only plane keeps its legacy seal and its
                    // run — the next successful save re-seals it).
                    if seal_is_legacy(&text) {
                        match save_unified_at(path, config, &settings) {
                            Ok(SaveOutcome::Written) => eprintln!(
                                "zenictra: {} re-sealed with sha256 (the hash-sha256 line — \
                                 the legacy sha512 seal verified first)",
                                path.display()
                            ),
                            // The diff law cannot answer Unchanged here
                            // (the legacy seal's bytes differ by
                            // construction) — the arm stays total anyway.
                            Ok(SaveOutcome::Unchanged) => {}
                            Err(e) => eprintln!(
                                "zenictra: the sha256 re-seal did not land ({e}) — the \
                                 legacy seal stays, the run continues"
                            ),
                        }
                    }
                    Ok(settings)
                } else {
                    // The legacy shape: a pre-unification
                    // zenictra.toml (or the first-run's bubbles-only
                    // plant) — the migration lane owns it.
                    Self::migrate(path, config)
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                // The first-run shape: seed, plant, seal.
                let settings = Self::seeded_from(config);
                settings.validate()?;
                save_unified_at(path, config, &settings)?;
                Ok(settings)
            }
            Err(e) => Err(SettingsError::Read {
                path: path.to_owned(),
                detail: e.to_string(),
            }),
        }
    }

    /// The migration (night-cybergym-3, the one-file law): the
    /// values come from the old `zen.toml` when it exists — its own
    /// seal verified FIRST (the tamper law rides the migration; a
    /// tampered old file refuses the run with the fix named, never
    /// silently defaults) — else from the legacy `[global]` seed.
    /// The unified write lands both halves under the new whole-file
    /// seal, and the old file renames itself out of the `.toml`
    /// lane (`zen.toml.migrated`) so the collision warning never
    /// fires on zenictra's own retired store.
    fn migrate(path: &Path, config: &Config) -> Result<Self, SettingsError> {
        let legacy = path
            .parent()
            .map(|dir| dir.join(LEGACY_FILE_NAME))
            .ok_or_else(|| SettingsError::Path("the config root has no parent".to_string()))?;
        let from_legacy = match read_settings_file(&legacy) {
            Ok(text) => Some(Self::parse(&text, &legacy)?),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => {
                return Err(SettingsError::Read {
                    path: legacy,
                    detail: e.to_string(),
                });
            }
        };
        let settings = from_legacy.unwrap_or_else(|| Self::seeded_from(config));
        settings.validate()?;
        save_unified_at(path, config, &settings)?;
        // The old store's retirement: renamed away (best-effort — a
        // refused rename leaves the file as a stray, and the
        // collision warning names it honestly on the next load).
        if legacy.exists() {
            let retired = legacy.with_file_name(format!("{LEGACY_FILE_NAME}.migrated"));
            let mut target = retired.clone();
            let mut serial = 0;
            while target.exists() {
                serial += 1;
                target = legacy.with_file_name(format!("{LEGACY_FILE_NAME}.migrated.{serial}"));
            }
            if let Err(e) = std::fs::rename(&legacy, &target) {
                eprintln!(
                    "zenictra: WARNING: the retired {} could not be renamed away ({e}) — it \
                     stays as a collision the next load will warn about; remove it by hand",
                    legacy.display()
                );
            }
        }
        Ok(settings)
    }

    /// The first-run defaults, seeded from the legacy bubble config:
    /// a user's existing size and opacity carry over (the settings
    /// file OWNS them live from here on — the legacy keys in
    /// zenictra.toml were the migration seed, never a second source).
    pub(crate) fn seeded_from(config: &Config) -> Self {
        Settings {
            size_px: config.global.size_px,
            opacity: config.global.opacity,
            ..Settings::default()
        }
    }

    /// Parse the settings subset, verifying the hash line first (the
    /// seal covers the WHOLE unified file's bytes above it).
    /// night-cybergym-4, the owner's law: the seal is SHA-256 under
    /// its own EXPLICIT key — `hash-sha256 = "<64 hex>"` (a digest
    /// names its algorithm; a bare `hash` once left the owner
    /// comparing the seal against `sha512sum` of the whole file).
    /// The legacy `hash = "<128 hex>"` (SHA-512) line still VERIFIES
    /// on read — an old install is honest bytes under an older
    /// seal — and the next write re-seals it as sha256 (see
    /// [`seal_is_legacy`]).
    pub(crate) fn settings_body(&self) -> String {
        let mut out = String::new();
        out.push_str("[zxq]\n");
        out.push_str(&format!("style = \"{}\"\n", self.style.as_str()));
        out.push_str(&format!("size_px = {}\n", self.size_px));
        out.push_str(&format!("opacity = {}\n", fmt_opacity(self.opacity)));
        out.push_str(&format!("engine = \"{}\"\n", self.engine.as_str()));
        out.push_str(&format!("opening = \"{}\"\n", self.opening.as_str()));
        out.push_str(&format!("motion = \"{}\"\n", self.motion.as_str()));
        out.push_str(&format!("theme = \"{}\"\n", self.theme.as_str()));
        out.push_str(&format!("color = \"{}\"\n", self.color.to_hex()));
        out.push_str(&format!("canvas = \"{}\"\n", canvas_to_string(self.canvas)));
        for slot in &self.colors {
            out.push_str("\n[[colors]]\n");
            out.push_str(&format!("hex = \"{}\"\n", slot.to_hex()));
        }
        for preset in &self.canvases {
            out.push_str("\n[[canvases]]\n");
            out.push_str(&format!("size = \"{}\"\n", canvas_to_string(*preset)));
        }
        for session in &self.sessions {
            out.push_str("\n[[sessions]]\n");
            out.push_str(&format!("name = \"{}\"\n", session.name));
            out.push_str(&format!(
                "layout = \"{}\"\n",
                Session::layout_to_string(&session.layout)
            ));
            // The advanced look lanes (night-cybergym-11): the
            // end-to-end session — theme, style, engine, opening —
            // written only where the session carries one (a legacy
            // session stays lean, loading with its Nones).
            if let Some(theme) = session.theme {
                out.push_str(&format!("theme = \"{}\"\n", theme.as_str()));
            }
            if let Some(style) = session.style {
                out.push_str(&format!("style = \"{}\"\n", style.as_str()));
            }
            if let Some(engine) = session.engine {
                out.push_str(&format!("engine = \"{}\"\n", engine.as_str()));
            }
            if let Some(opening) = session.opening {
                out.push_str(&format!("opening = \"{}\"\n", opening.as_str()));
            }
            if let Some(motion) = session.motion {
                out.push_str(&format!("motion = \"{}\"\n", motion.as_str()));
            }
        }
        out
    }

    /// The old standalone shape (the pre-unification `zen.toml`):
    /// the settings half alone under its own seal. The migration
    /// reads this grammar; the tests pin it; the PRODUCT writes the
    /// unified shape only ([`unified_toml`]).
    pub fn to_toml(&self) -> String {
        let mut out = String::new();
        out.push_str("# zenictra oxyzenQ-77ADC settings (night-masterzen-2) — generated and\n");
        out.push_str("# hash-verified. Hand edits are legal only while zenictra is\n");
        out.push_str("# off (the file rides read-only while the player lives); every\n");
        out.push_str("# change the product writes re-hashes the file, and a load that\n");
        out.push_str("# does not verify refuses to run (zenictra config-setup-new\n");
        out.push_str("# plants a fresh one).\n\n");
        out.push_str(&self.settings_body());
        // The seal: SHA-256 under its explicit key, over every byte
        // above this line's own start (night-cybergym-4).
        let hash = sha256(out.as_bytes());
        out.push_str(&format!("hash-sha256 = \"{}\"\n", to_hex64(&hash)));
        out
    }

    /// The RETIRED standalone save (the pre-unification lane): kept
    /// for the tests' seam only — the product's every write is the
    /// unified lane ([`save_unified_at`]), the one file the owner
    /// asked for.
    #[cfg(test)]
    pub fn save_at(&self, path: &Path) -> Result<(), SettingsError> {
        self.validate()?;
        let text = self.to_toml();
        atomic_write(path, &text, 0o600)
            .map_err(|e| SettingsError::Write(format!("{}: {e}", path.display())))?;
        let back = read_settings_file(path).map_err(|e| {
            SettingsError::Write(format!("{}: the read-back failed: {e}", path.display()))
        })?;
        Self::parse(&back, path).map_err(|e| match e {
            tampered @ SettingsError::Tampered { .. } => SettingsError::Write(format!(
                "{}: the read-back did not verify: {tampered}",
                path.display()
            )),
            other => other,
        })?;
        Ok(())
    }
}
