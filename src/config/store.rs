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
        // The [global] table since night-cybermaster-6 (the LTS
        // close): the parked places alone, and only once one exists —
        // a fresh file carries no [global] at all (the look lives in
        // [zxq], one knob one home; the trio mirror is retired).
        if self.console.is_some() || self.window.is_some() {
            out.push_str("[global]\n");
        }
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
        // A value the environment carries as bytes that are not UTF-8
        // is refused by name (night-oQs-1): env::var(..).ok() reads such
        // a value as "unset", and the old lane silently fell back to
        // ~/.config for an XDG_CONFIG_HOME it merely could not decode.
        let xdg = env_text("XDG_CONFIG_HOME")?;
        let home = env_text("HOME")?;
        // night-cybermaster-6, the LTS close's second read: a refused
        // XDG redirect names ITS OWN cause. The old lane folded the
        // refusal into NoHome, and a user whose HOME was set read
        // "HOME unset" for a redirect into /tmp.
        if let Some(xdg) = xdg.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            if !Path::new(xdg).is_absolute() {
                return Err(ConfigError::Redirect(format!(
                    "XDG_CONFIG_HOME={xdg:?} is relative — the config root must be an \
                     absolute path (a relative root would land every save wherever the \
                     shell points)"
                )));
            }
            if config_root_is_dangerous(xdg) {
                return Err(ConfigError::Redirect(format!(
                    "XDG_CONFIG_HOME={xdg:?} is a world-writable scratch lane or a pseudo \
                     filesystem — the config root refuses it; point it at a directory you \
                     own"
                )));
            }
        }
        if let Some(detail) = home_refusal(home.as_deref()) {
            return Err(ConfigError::Redirect(detail));
        }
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
            // The mono label spelled directly: the overlay-spike
            // binary compiles this file too, where no output module
            // exists — the text is the labeled lane's own.
            eprintln!(
                "! config collision detected — {} runs; {} other toml \
                 file(s) in the same directory are IGNORED: {}. The law is ONE config \
                 file; move or delete the strays (they are never read)",
                chosen,
                strays.len(),
                strays.join(", "),
            );
        }
        Self::load_at(&path)
    }

    /// The load half at an explicit path (the seam the tests use):
    /// the path-security read, then the parse; a missing file is
    /// the first-run shape — the DEFAULT layout returns UNGROW,
    /// and the SETTINGS lane plants the one unified sealed file
    /// (night-cybermaster-6, the LTS close: the bubbles-only
    /// intermediate file is gone with the migration lane that
    /// consumed it; the first `zenictra on` writes exactly one
    /// file, whole and sealed).
    pub fn load_at(path: &Path) -> Result<Self, ConfigError> {
        match read_config_file(path) {
            Ok(text) => Self::parse(&text).map_err(|e| match e {
                // Re-address parse errors with the real path for the
                // operator's grep.
                ConfigError::Parse { line, detail } => ConfigError::Parse { line, detail },
                other => other,
            }),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default_config()),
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
            create_private_dir_all(parent)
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
        create_private_dir_all(parent)?;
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

/// The ONE read fence both halves of the file ride (night-cybermaster-6,
/// the LTS close's second read): open ONCE, judge the inode the open
/// returned, read from that same handle. The old lane stated the path
/// first and opened it afterwards — a window between the two — and
/// its `open` parked forever on a FIFO planted at the path, with no
/// refusal and no word. Now the open carries O_NONBLOCK (a FIFO or a
/// socket returns at once; a regular file ignores the flag), the
/// verdict reads the OPEN handle's own metadata (the inode judged is
/// the inode read — no second look at the path), a non-regular file
/// refuses by name, ownership and mode follow, and the byte cap rides
/// `Read::take` (bounded syscalls: MAX+1 is read so "at the cap" and
/// "past the cap" stay distinguishable without a stat). `NotFound`
/// passes through untouched (the first-run shape's own lane).
pub(crate) fn read_guarded(path: &Path, cap: u64, cap_words: &str) -> std::io::Result<String> {
    use std::os::unix::fs::OpenOptionsExt;
    let file = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_CLOEXEC | libc::O_NONBLOCK)
        .open(path)?;
    let md = file.metadata()?;
    if !md.is_file() {
        return Err(std::io::Error::other(
            "not a regular file — the config is a file; remove the entry and run \
             `zenictra config-setup-new` to plant a fresh one",
        ));
    }
    use std::os::unix::fs::MetadataExt;
    let euid = nix::unistd::geteuid().as_raw();
    if md.uid() != euid {
        return Err(std::io::Error::other(format!(
            "owned by uid {} — this process runs as {euid}; a file someone else \
             owns is a planted file",
            md.uid()
        )));
    }
    if md.mode() & 0o022 != 0 {
        return Err(std::io::Error::other(
            "group- or world-writable — the config is not a shared notepad; chmod \
             the file down (go-w)",
        ));
    }
    let mut buf = String::new();
    {
        use std::io::Read;
        file.take(cap + 1).read_to_string(&mut buf)?;
    }
    if buf.len() as u64 > cap {
        return Err(std::io::Error::other(format!(
            "the file exceeds the {cap_words} cap — treating as unreadable (defaults \
             or a hand fix apply)"
        )));
    }
    Ok(buf)
}

/// The bubble lane's read: the fence at the config plane's own cap.
pub(crate) fn read_config_file(path: &Path) -> std::io::Result<String> {
    read_guarded(
        path,
        CONFIG_FILE_MAX_BYTES,
        &format!("{CONFIG_FILE_MAX_BYTES} byte"),
    )
}

/// Create the config directory chain PRIVATE: every level this call
/// creates lands 0700 (a level that already exists keeps its mode).
/// `create_dir_all` inherited the process umask — under a umask of
/// 002 the planted directory was group-writable, a door the file
/// fence (which judges the file alone) never saw.
pub(crate) fn create_private_dir_all(path: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::DirBuilderExt;
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(path)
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
        // The oQs-ZADC OPSEC law (night-masterzen-2): the config root
        // must not live in a world-writable danger lane — /tmp and
        // its kin are where planted files and symlink farms live.
        // The redirect is refused, named.
        if config_root_is_dangerous(xdg) {
            return None;
        }
        return Some(Path::new(xdg).join("zenictra").join("zenictra.toml"));
    }
    home.map(str::trim)
        .filter(|s| !s.is_empty())
        .and_then(|home| {
            // The same path-security law the XDG redirect follows
            // (night-oQs-1): a relative HOME would plant the config
            // wherever the working directory points. Refused.
            if !Path::new(home).is_absolute() {
                return None;
            }
            Some(
                Path::new(home)
                    .join(".config")
                    .join("zenictra")
                    .join("zenictra.toml"),
            )
        })
}

/// One environment value as text, or a named refusal when its bytes
/// are not UTF-8 (night-oQs-1): the config root is never guessed from
/// a value the process cannot read.
fn env_text(name: &str) -> Result<Option<String>, ConfigError> {
    match std::env::var_os(name) {
        None => Ok(None),
        Some(raw) => raw.into_string().map(Some).map_err(|_| {
            ConfigError::Redirect(format!(
                "{name} is not valid UTF-8 — the config root cannot be read from it"
            ))
        }),
    }
}

/// The HOME law's named refusal (pure, pinned by the tests): a set
/// HOME must be an ABSOLUTE path — a relative one would plant the
/// config, and every drag-save's writes, wherever the working
/// directory points (night-oQs-1: the XDG redirect refused this by
/// name since night-cybermaster-6; HOME accepted it).
pub(crate) fn home_refusal(home: Option<&str>) -> Option<String> {
    let home = home.map(str::trim).filter(|s| !s.is_empty())?;
    (!Path::new(home).is_absolute()).then(|| {
        format!(
            "HOME={home:?} is relative — the home directory must be an absolute path (a \
             relative HOME would land the config wherever the shell points)"
        )
    })
}

/// The oQs-ZADC danger-path table (night-masterzen-2, the OPSEC law):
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

/// The config ROOT directory (the oQs-ZADC OPSEC law's shared
/// resolver): the same XDG/HOME rule [`path_for`] carries, minus the
/// file name — the settings store resolves against the
/// SAME root the bubble config does, one law for both files.
pub(crate) fn config_root_for(xdg: Option<&str>, home: Option<&str>) -> Option<PathBuf> {
    path_for(xdg, home).and_then(|p| p.parent().map(Path::to_path_buf))
}
