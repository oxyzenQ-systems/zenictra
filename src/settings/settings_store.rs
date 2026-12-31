// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The settings store (night-cybercryo-3, the 600-LOC split): the persistence lanes moved whole from settings/mod.rs — load, load_unified, settings_body, to_toml, save_at — plus the read fence and its byte cap. One concern one file. (The zen.toml migration lane is RETIRED — night-cybermaster-6, the LTS close.)

use crate::config::Config;
#[cfg(test)]
use crate::config::atomic_write;
use std::path::Path;

use super::codec::fmt_opacity;
use super::hash::to_hex64;
use super::*;

/// The settings half's read cap: 128 KiB covers the FULL legal
/// estate — fifty sessions of fifty bubbles with every look lane
/// ridden along — with headroom. The 64 KiB era died with the
/// 50-slot law (night-cybercryo-3): a full 50x50 estate serializes
/// to ~68 KiB, so the old cap would refuse the very file the law
/// allows the owner to save.
pub(crate) const SETTINGS_FILE_MAX_BYTES: u64 = 128 << 10;

/// The settings half's read: the ONE fence (crate::config::read_guarded
/// — opened once, judged on the open handle, regular files alone) at
/// this half's own cap.
pub(crate) fn read_settings_file(path: &Path) -> std::io::Result<String> {
    crate::config::read_guarded(path, SETTINGS_FILE_MAX_BYTES, "128 KiB")
}

impl Settings {
    pub fn load(config: &Config) -> Result<Self, SettingsError> {
        let path = Config::path().map_err(|e| SettingsError::Path(e.to_string()))?;
        Self::load_unified(&path, config)
    }

    /// The unified load at an explicit path (the seam the tests
    /// use). Since night-cybermaster-6 (the LTS close) there is ONE
    /// lane: the parse's own first verdict judges the seal — a
    /// missing `hash-sha256` and the retired bare `hash` (SHA-512)
    /// both refuse with the recovery named, the legacy re-seal and
    /// the zen.toml migration lanes are gone whole, and a missing
    /// FILE is the first run: the settings' own defaults, planted
    /// as the one unified sealed file (the bubbles-only
    /// intermediate died with the migration that consumed it).
    pub fn load_unified(path: &Path, config: &Config) -> Result<Self, SettingsError> {
        match read_settings_file(path) {
            Ok(text) => {
                // The unified shape: the seal covers the WHOLE
                // file — bubbles and settings together.
                let settings = Self::parse(&text, path)?;
                settings.validate()?;
                Ok(settings)
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                // The first-run shape: seed, plant, seal. The seed
                // is the settings' own default whole — the [global]
                // look trio that once carried a user's size and
                // opacity over is retired (one knob, one home:
                // [zxq] owns the look).
                let settings = Settings::default();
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

    /// Parse the settings subset, verifying the hash line first (the
    /// seal covers the WHOLE unified file's bytes above it).
    /// night-cybergym-4, the owner's law: the seal is SHA-256 under
    /// its own EXPLICIT key — `hash-sha256 = "<64 hex>"` (a digest
    /// names its algorithm; a bare `hash` once left the owner
    /// comparing the seal against `sha512sum` of the whole file).
    /// night-cybermaster-6, the LTS close: `hash-sha256` is the
    /// ONLY kind — a legacy bare `hash` line REFUSES with the
    /// recovery named (the values cannot carry over; a SHA-512
    /// digest is not a SHA-256 one), never verifies an older law.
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
        for session in &self.sessions {
            out.push_str("\n[[sessions]]\n");
            out.push_str(&format!("name = \"{}\"\n", session.name));
            out.push_str(&format!(
                "layout = \"{}\"\n",
                Session::layout_to_string(&session.layout)
            ));
            // The advanced look lanes (night-cybergym-11): the
            // end-to-end session — theme, style, engine, opening —
            // written only where the session carries one (a session
            // without them stays lean, loading with its Nones).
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

    /// The standalone shape: the settings half alone under its own
    /// seal — the tests' fixture grammar (night-cybermaster-6, the
    /// LTS close: the pre-unification `zen.toml` store is retired
    /// whole; the PRODUCT writes the unified shape only,
    /// [`unified_toml`]).
    pub fn to_toml(&self) -> String {
        let mut out = String::new();
        out.push_str("# zenictra oQs-ZADC settings (night-masterzen-2) — generated and\n");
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
