// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The config store (night-cybercryo-3, the 600-LOC split): the
//! persistence and placement lanes moved whole from config/mod.rs —
//! validate, to_toml, path resolution, load/save (the at-path seams
//! the tests ride), the atomic write, the read fence, the stray-file
//! sweep and the XDG root lanes. One concern one file: mod.rs owns
//! the types, this file owns where the file lives and how it moves.

use super::codec::bubbles_body;
use super::*;

impl Config {
    /// The post-parse law: the values the parser accepted are still
    /// checked against the ranges the owner named. Every refusal
    /// names the field, the value, and the band.
    pub fn validate(&self) -> Result<(), ConfigError> {
        let mut problems: Vec<String> = Vec::new();
        if !(MIN_OPACITY..=1.0).contains(&self.global.opacity) {
            problems.push(format!(
                "global.opacity = {} — the band is {MIN_OPACITY}..=1.0",
                self.global.opacity
            ));
        }
        if !(MIN_SIZE_PX..=MAX_SIZE_PX).contains(&self.global.size_px) {
            problems.push(format!(
                "global.size_px = {} — the band is {MIN_SIZE_PX}..={MAX_SIZE_PX}",
                self.global.size_px
            ));
        }
        if self.bubbles.is_empty() {
            problems.push(
                "no [[bubbles]] — a session with zero bubbles has nothing to \
                           render; add at least one"
                    .to_string(),
            );
        }
        if self.bubbles.len() > MAX_BUBBLES {
            problems.push(format!(
                "{} bubbles — the ceiling is {MAX_BUBBLES} (the owner's spec)",
                self.bubbles.len()
            ));
        }
        let mut seen = std::collections::BTreeSet::new();
        for bubble in &self.bubbles {
            // The parse lane already refused every key outside the
            // domain (Key::parse is the gate); the validate lane's
            // own check is the defensive twin — a programmatic path
            // that smuggled an impossible key fails HERE, honestly.
            // The round trip through the keycode table is the
            // membership proof.
            if crate::keys::key_for_keycode(bubble.key.keycode()) != Some(bubble.key) {
                problems.push(format!(
                    "bubble key `{}` — the key domain is a..z, 0..9, the no-shift symbols \
                     -=[]\\;',./ and the four arrows",
                    bubble.key
                ));
            }
            if !seen.insert(bubble.key) {
                problems.push(format!(
                    "bubble key `{}` appears twice — every key maps to ONE bubble",
                    bubble.key
                ));
            }
            if bubble.x < 0 {
                problems.push(format!(
                    "bubble `{}` x = {} — a screen coordinate is >= 0",
                    bubble.key, bubble.x
                ));
            }
            if bubble.y < 0 {
                problems.push(format!(
                    "bubble `{}` y = {} — a screen coordinate is >= 0",
                    bubble.key, bubble.y
                ));
            }
        }
        if problems.is_empty() {
            Ok(())
        } else {
            Err(ConfigError::Validate(problems.join("; ")))
        }
    }

    /// The deterministic TOML text — what `save` writes and what the
    /// drag-save regenerates. Field order and one blank line between
    /// tables are fixed, so a written file diffs cleanly.
    pub fn to_toml(&self) -> String {
        let mut out = String::with_capacity(256 + self.bubbles.len() * 64);
        out.push_str("# zenictra configuration — regenerated on bubble drag-save.\n");
        out.push_str("# Hand-edit freely; comments do not survive a drag-save.\n\n");
        out.push_str("[global]\n");
        out.push_str(&format!("opacity = {}\n", self.global.opacity));
        out.push_str(&format!(
            "gradient_start = \"{}\"\n",
            self.global.gradient_start.to_hex()
        ));
        out.push_str(&format!(
            "gradient_end = \"{}\"\n",
            self.global.gradient_end.to_hex()
        ));
        out.push_str(&format!("size_px = {}\n", self.global.size_px));
        // The console's parked place (night-masterzen-3): written
        // only once it left the reserved corner (a fresh install's
        // file stays lean; the corner is the silent default).
        if let Some((x, y)) = self.console {
            out.push_str(&format!("console_x = {x}\n"));
            out.push_str(&format!("console_y = {y}\n"));
        }
        // The window's parked place (night-cybergym-3, the
        // drag-by-header law): the same lean law — the center is the
        // silent default.
        if let Some((x, y)) = self.window {
            out.push_str(&format!("window_x = {x}\n"));
            out.push_str(&format!("window_y = {y}\n"));
        }
        out.push_str(&bubbles_body(self));
        out
    }

    /// The config path: `$XDG_CONFIG_HOME/zenictra/zenictra.toml`,
    /// else `$HOME/.config/zenictra/zenictra.toml`. The pure shape
    /// (`path_for`) is what the tests pin; this wrapper reads the
    /// environment.
    pub fn path() -> Result<PathBuf, ConfigError> {
        let xdg = std::env::var("XDG_CONFIG_HOME").ok();
        let home = std::env::var("HOME").ok();
        path_for(xdg.as_deref(), home.as_deref()).ok_or(ConfigError::NoHome)
    }

    /// Load the config from [`Config::path`]. A missing file is the
    /// FIRST-RUN shape: the default layout is planted (the directory
    /// is created) and returned, so the first `zenictra on` always
    /// renders bubbles and always names where they live.
    ///
    /// night-cybergym-3, the owner's ask: if the config directory
    /// holds MORE THAN ONE toml file the run still happens, with a
    /// collision warning naming every ignored stray — the owner was
    /// once confused by two files (the edits landing in the one the
    /// player never reads). The law stays ONE file:
    /// `zenictra.toml` runs; everything else with a `.toml`
    /// extension is named and ignored.
    pub fn load() -> Result<Self, ConfigError> {
        let path = Self::path()?;
        let strays = stray_tomls_in(path.parent(), path.file_name());
        if !strays.is_empty() {
            let chosen = path.display();
            eprintln!(
                "zenictra: WARNING: config collision detected — {} runs; {} other toml \
                 file(s) in the same directory are IGNORED: {}. The law is ONE config \
                 file; move or delete the strays (they are never read)",
                chosen,
                strays.len(),
                strays.join(", ")
            );
        }
        Self::load_at(&path)
    }

    /// The load half at an explicit path (the seam the tests use):
    /// the path-security read, then the parse; a missing file is
    /// the first-run shape (the default layout plants itself).
    pub fn load_at(path: &Path) -> Result<Self, ConfigError> {
        match read_config_file(path) {
            Ok(text) => Self::parse(&text).map_err(|e| match e {
                // Re-address parse errors with the real path for the
                // operator's grep.
                ConfigError::Parse { line, detail } => ConfigError::Parse { line, detail },
                other => other,
            }),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let config = Self::default_config();
                config.save_at(path)?;
                Ok(config)
            }
            Err(e) => Err(ConfigError::Read {
                path: path.to_owned(),
                detail: e.to_string(),
            }),
        }
    }

    /// Write the config back to [`Config::path`] (the drag-save
    /// lane). The directory is created if the first run planted
    /// nothing yet.
    pub fn save(&self) -> Result<(), ConfigError> {
        let path = Self::path()?;
        self.save_at(&path)
    }

    /// The save half of [`Config::save`], at an explicit path (the
    /// seam the tests and the first-run plant use). ATOMIC since
    /// night-masterzen-4 (the cosmostrix pattern): the text lands
    /// in a temp file created with O_EXCL (a planted symlink at
    /// the predictable temp name is never written through —
    /// create_new refuses to follow a pre-existing entry), is
    /// fsynced, and is renamed into place. POSIX `rename(2)` is
    /// atomic: a reader — or a crash — sees either the old config
    /// or the new one, never a torn one. A stale temp from a
    /// crashed run whose pid was recycled is unlinked (unlink drops
    /// the link itself, it never follows it) and the create is
    /// retried exactly once; a failed write cleans its own temp
    /// up.
    pub fn save_at(&self, path: &Path) -> Result<(), ConfigError> {
        // Validation gates the writer: an impossible configuration
        // never reaches the disk, even from a bug.
        self.validate()?;
        let parent = path.parent().filter(|p| !p.as_os_str().is_empty());
        if let Some(parent) = parent {
            std::fs::create_dir_all(parent)
                .map_err(|e| ConfigError::Write(format!("{}: {e}", parent.display())))?;
        }
        let text = self.to_toml();
        // 0600: the config belongs to the user alone. The mode is
        // EXPLICIT inside the writer, never the umask's accident
        // (round 1's catch: a runner with umask 002 left the saved
        // config group-writable, and the very next load refused it
        // as a planted file — the product's own save must obey its
        // own law).
        atomic_write(path, &text, 0o600)
            .map_err(|e| ConfigError::Write(format!("{}: {e}", path.display())))
    }
}
/// The estate's ONE atomic writer (night-masterzen-4's cosmostrix
/// pattern, shared by every config-plane file since
/// night-masterzen-2): the text lands in a temp file created with
/// O_EXCL (a planted symlink at the predictable temp name is never
/// written through — create_new refuses to follow a pre-existing
/// entry), is fsynced, and is renamed into place. POSIX `rename(2)`
/// is atomic: a reader — or a crash — sees either the old file or
/// the new one, never a torn one. A stale temp from a crashed run
/// whose pid was recycled is unlinked (unlink drops the link
/// itself, it never follows it) and the create is retried exactly
/// once; a failed write cleans its own temp up. The final mode is
/// the caller's law, set on the temp BEFORE the rename (the config
/// plane's own 0600; the armed read-only posture's 0444 — the
/// rename swaps the entry, the mode rides the inode).
pub(crate) fn atomic_write(path: &Path, text: &str, mode: u32) -> std::io::Result<()> {
    let parent = path.parent().filter(|p| !p.as_os_str().is_empty());
    if let Some(parent) = parent {
        std::fs::create_dir_all(parent)?;
    }
    let pid = std::process::id();
    let tmp_path = parent.unwrap_or_else(|| Path::new(".")).join(format!(
        "{}.tmp.{pid}",
        path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("zenictra.toml")
    ));
    let mut tmp_file = match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp_path)
    {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            // A stale temp (a crashed run, the pid recycled): unlink
            // — the LINK, never its target — and retry the exclusive
            // create once.
            let _ = std::fs::remove_file(&tmp_path);
            std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&tmp_path)?
        }
        Err(e) => return Err(e),
    };
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = tmp_file.metadata()?.permissions();
        perms.set_mode(mode);
        tmp_file.set_permissions(perms)?;
    }
    let outcome: std::io::Result<()> = (|| {
        use std::io::Write;
        tmp_file.write_all(text.as_bytes())?;
        // fsync the SAME handle the write rode (opening the path
        // again would race the entry). A failed sync still lets the
        // rename proceed — the data is in the page cache; only the
        // rename's own failure fails the save.
        let _ = tmp_file.sync_all();
        drop(tmp_file);
        std::fs::rename(&tmp_path, path)
    })();
    if outcome.is_err() {
        // Best-effort cleanup: a failed save never strands a temp
        // file in the config directory.
        let _ = std::fs::remove_file(&tmp_path);
    }
    outcome
}

/// The pure path builder behind [`Config::path`]: XDG wins, HOME is
/// the fallback, neither means no path.
/// The config file's hard size cap (night-masterzen-4, the
/// cosmostrix path-security law): a runaway or planted oversized
/// file never OOMs the loader. One mebibyte is ~10,000 bubbles —
/// the parser's own ceiling is far lower.
pub const CONFIG_FILE_MAX_BYTES: u64 = 1 << 20;

/// Read the config file under the path-security law
/// (night-masterzen-4): owned by the running user, writable by
/// nobody else, and size-capped through `Read::take` (bounded
/// syscalls — no stat-then-read TOCTOU; a file growing past the
/// cap mid-read is still bounded, and MAX+1 is read so "at the
/// cap" and "past the cap" are distinguishable without a second
/// stat). `NotFound` passes through untouched (the first-run
/// shape's own lane).
pub(crate) fn read_config_file(path: &Path) -> std::io::Result<String> {
    // Ownership and mode, BEFORE the bytes: the config belongs to
    // the user alone. A foreign owner (root, another user, a
    // planted file) or a group/world-writable mode is a planted
    // config — refused by name. A missing file falls through to
    // the open (NotFound below), which the first-run lane owns.
    if let Ok(md) = std::fs::metadata(path) {
        use std::os::unix::fs::MetadataExt;
        let euid = nix::unistd::geteuid().as_raw();
        if md.uid() != euid {
            return Err(std::io::Error::other(format!(
                "owned by uid {} — this process runs as {euid}; a config someone \
                 else owns is a planted config",
                md.uid()
            )));
        }
        if md.mode() & 0o022 != 0 {
            return Err(std::io::Error::other(
                "group- or world-writable — the config directory is not a shared \
                 notepad; chmod the file down (go-w)",
            ));
        }
    }
    let file = std::fs::File::open(path)?;
    let mut buf = String::new();
    {
        use std::io::Read;
        file.take(CONFIG_FILE_MAX_BYTES + 1)
            .read_to_string(&mut buf)?;
    }
    if buf.len() as u64 > CONFIG_FILE_MAX_BYTES {
        return Err(std::io::Error::other(format!(
            "the config exceeds the {} byte cap — treating as unreadable (defaults \
             or a hand fix apply)",
            CONFIG_FILE_MAX_BYTES
        )));
    }
    Ok(buf)
}

/// The stray-toml scan (night-cybergym-3, the owner's collision
/// law): every `.toml` file in the config directory BESIDE the one
/// that runs, sorted for a stable warning. A directory that cannot
/// be read answers empty — the scan is a WARNING lane, never a
/// refusal; the run itself never dies on it.
pub(crate) fn stray_tomls_in(dir: Option<&Path>, chosen: Option<&std::ffi::OsStr>) -> Vec<String> {
    let Some(dir) = dir else {
        return Vec::new();
    };
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut strays: Vec<String> = entries
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().is_ok_and(|t| t.is_file()))
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| name.ends_with(".toml") && Some(std::ffi::OsStr::new(name)) != chosen)
        .collect();
    strays.sort();
    strays
}

pub(crate) fn path_for(xdg: Option<&str>, home: Option<&str>) -> Option<PathBuf> {
    if let Some(xdg) = xdg.map(str::trim).filter(|s| !s.is_empty()) {
        // The path-security law (night-masterzen-4): the XDG
        // redirect must be ABSOLUTE — a relative value would move
        // the config, and every drag-save's writes, wherever the
        // current working directory happens to point. Refused.
        if !Path::new(xdg).is_absolute() {
            return None;
        }
        // The oxyzenQ-77ADC OPSEC law (night-masterzen-2): the config root
        // must not live in a world-writable danger lane — /tmp and
        // its kin are where planted files and symlink farms live.
        // The redirect is refused, named.
        if config_root_is_dangerous(xdg) {
            return None;
        }
        return Some(Path::new(xdg).join("zenictra").join("zenictra.toml"));
    }
    home.map(str::trim).filter(|s| !s.is_empty()).map(|home| {
        Path::new(home)
            .join(".config")
            .join("zenictra")
            .join("zenictra.toml")
    })
}

/// The oxyzenQ-77ADC danger-path table (night-masterzen-2, the OPSEC law):
/// the config root (the one zenictra.toml) must
/// never live in a shared scratch lane. `/tmp` and `/var/tmp` are
/// world-writable by design (planted files, symlink farms);
/// `/dev/shm` is the same shape; `/dev`, `/proc`, `/sys`, and
/// `/run` are kernel/pseudo filesystems. The HOME fallback
/// (~/.config) never hits this table; only an XDG redirect can.
pub(crate) fn config_root_is_dangerous(xdg: &str) -> bool {
    const DANGER: &[&str] = &[
        "/tmp", "/var/tmp", "/dev", "/dev/shm", "/proc", "/sys", "/run",
    ];
    DANGER
        .iter()
        .any(|d| xdg == *d || xdg.starts_with(&format!("{d}/")))
}

/// The config ROOT directory (the oxyzenQ-77ADC OPSEC law's shared
/// resolver): the same XDG/HOME rule [`path_for`] carries, minus the
/// file name — the settings store resolves against the
/// SAME root the bubble config does, one law for both files.
pub(crate) fn config_root_for(xdg: Option<&str>, home: Option<&str>) -> Option<PathBuf> {
    path_for(xdg, home).and_then(|p| p.parent().map(Path::to_path_buf))
}
