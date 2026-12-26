// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The oxyzenQ-77ADC settings store's pins (night-masterzen-2): the
//! house-rolled SHA-512 against coreutils' own answers, the
//! hash-verified round-trip, the tamper refusals (the whole point of
//! the law), the parse vocabulary, the bands, the session layout
//! codec, and the fresh-plant verb's verdicts.

use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use super::{SaveOutcome, Settings, SettingsError, save_unified_at, sha512, unified_toml};
use crate::config::Config;

/// Plant a fixture the way the store's own writer leaves it: mode
/// 0600, never group- or world-writable. The loader's permission
/// fence refuses a loose file, and a bare `std::fs::write` inherits
/// the process umask — a umask of 002 plants 0664 and the fixture
/// refuses itself before the law under test ever runs.
pub(super) fn write_fixture(path: &Path, bytes: impl AsRef<[u8]>) {
    std::fs::write(path, bytes).expect("the fixture write");
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))
        .expect("the fixture mode");
}

pub(super) fn hex(bytes: &[u8; 64]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub(super) fn hex32(bytes: &[u8; 32]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn the_seal_covers_the_whole_file_bubbles_and_all() {
    // night-cybergym-3: the seal is WIDER than the old store's — a
    // tampered BUBBLE byte refuses the run too (the old store could
    // not see the bubbles at all).
    let config = Config::default_config();
    let settings = Settings::default();
    let mut text = unified_toml(&config, &settings);
    let idx = text.find("[[bubbles]]").expect("the bubbles half");
    text.replace_range(idx + 2..idx + 3, "X");
    let verdict = Settings::parse(&text, Path::new("/tmp/zenictra.toml"));
    assert!(
        matches!(verdict, Err(SettingsError::Tampered { .. })),
        "a tampered bubble byte must refuse the run: {verdict:?}"
    );
}

#[test]
fn the_one_writer_round_trips_and_the_legacy_trio_mirrors() {
    // The unified writer: both halves round-trip through the seal,
    // and the [global] legacy trio mirrors the LIVE settings (one
    // truth, one mirror — the file never shows two numbers for one
    // knob).
    let mut config = Config::default_config();
    config.console = Some((300, 200));
    let settings = Settings {
        size_px: 60,
        opacity: 0.4,
        color: crate::config::Rgb::parse("#2eff7b").unwrap(),
        ..Settings::default()
    };
    let text = unified_toml(&config, &settings);
    // The mirror: the [global] trio answers the LIVE values.
    assert!(text.contains("opacity = 0.4"), "the mirror: {text}");
    assert!(text.contains("size_px = 60"), "the mirror: {text}");
    assert!(
        text.contains("gradient_start = \"#2eff7b\""),
        "the mirror: {text}"
    );
    // The console park rides along.
    assert!(text.contains("console_x = 300"), "{text}");
    // The round trip: the settings parse back identical.
    let back =
        Settings::parse(&text, Path::new("/tmp/zenictra.toml")).expect("the unified file verifies");
    assert_eq!(back, settings);
    // The config half parses back too (the config parser skips the
    // settings sections and the seal).
    let config_back = Config::parse(&text).expect("the bubbles parse");
    assert_eq!(config_back.bubbles, config.bubbles);
    assert_eq!(config_back.console, config.console);
    // The read-back save lane: write, read, verify — one command.
    let dir = std::env::temp_dir().join(format!("adc-unified-save-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the fixture dir");
    let path = dir.join("zenictra.toml");
    save_unified_at(&path, &config, &settings).expect("the unified save verifies itself");
    let on_disk = std::fs::read_to_string(&path).expect("the written file");
    assert!(on_disk.contains("hash-sha256 = "), "the seal landed");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_diff_law_skips_the_write_when_no_byte_moved() {
    // night-kafein-1, the owner's law: "if there is no change byte to
    // byte, skip — a user can keep clicking save while nothing
    // moved." The second save of the SAME estate answers Unchanged
    // and the file's bytes stand untouched; a real change answers
    // Written and lands.
    let dir = std::env::temp_dir().join(format!("adc-diff-law-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the fixture dir");
    let path = dir.join("zenictra.toml");
    let config = Config::default_config();
    let settings = Settings::default();
    // The first save: nothing stood — the write lands.
    assert_eq!(
        save_unified_at(&path, &config, &settings).expect("the first save"),
        SaveOutcome::Written,
        "a missing file is written"
    );
    let first_bytes = std::fs::read(&path).expect("the written file");
    // The brute-force lane: the SAME save again — no byte moved, no
    // write (the verdict names the skip, the bytes stand identical).
    assert_eq!(
        save_unified_at(&path, &config, &settings).expect("the identical save"),
        SaveOutcome::Unchanged,
        "an identical estate writes nothing"
    );
    assert_eq!(
        std::fs::read(&path).expect("the standing file"),
        first_bytes,
        "the unchanged save never touched the bytes"
    );
    // A real change (the owner's example: a bigger bubble) — the
    // write lands and the seal covers the new bytes.
    let bigger = Settings {
        size_px: 56,
        ..Settings::default()
    };
    assert_eq!(
        save_unified_at(&path, &config, &bigger).expect("the changed save"),
        SaveOutcome::Written,
        "a moved value is written"
    );
    let changed_bytes = std::fs::read(&path).expect("the rewritten file");
    assert_ne!(changed_bytes, first_bytes, "the change landed on disk");
    assert!(
        std::fs::read_to_string(&path)
            .expect("the rewritten file")
            .contains("size_px = 56")
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_config_parser_skips_the_settings_sections_and_vice_versa() {
    // One file, two readers: the config parser accepts [zxq],
    // [[colors]], [[canvases]], [[sessions]], and the hash line; the
    // settings parser accepts [global] and [[bubbles]]. Both halves
    // read the SAME text without refusals.
    let config = Config::default_config();
    let settings = Settings::default();
    let text = unified_toml(&config, &settings);
    let parsed_config = Config::parse(&text).expect("the config reads the unified file");
    assert_eq!(parsed_config.bubbles, config.bubbles);
    assert_eq!(parsed_config.retired_mode_lines, 0);
    let parsed_settings =
        Settings::parse(&text, Path::new("/tmp/zenictra.toml")).expect("the settings read it");
    assert_eq!(parsed_settings, settings);
    // An unknown table still refuses on BOTH readers.
    assert!(Config::parse(&format!("{text}\n[nonsense]\nx = 1\n")).is_err());
    assert!(
        Settings::parse(
            &format!("{text}\n[nonsense]\nx = 1\n"),
            Path::new("/tmp/zenictra.toml")
        )
        .is_err()
    );
}

#[test]
fn the_seal_names_its_algorithm_in_its_own_key() {
    // night-cybergym-4, the owner's law: "in the config it must
    // say hash-sha256 = explicitly, not just a bare hash =" — a
    // digest names its algorithm. Every seal the product writes
    // carries the explicit key, never the bare `hash` spelling, and
    // the digest is exactly 64 hex chars (a sha256, not a sha512).
    let standalone = Settings::default().to_toml();
    assert!(
        standalone.contains("hash-sha256 = \""),
        "the standalone shape names the algorithm: {standalone}"
    );
    assert!(
        !standalone.contains("\nhash = \""),
        "the bare `hash` key never rides a fresh write"
    );
    let seal = standalone
        .lines()
        .rev()
        .find(|l| l.starts_with("hash-sha256"))
        .expect("the seal line");
    let digest = seal.split('"').nth(1).expect("the quoted digest");
    assert_eq!(
        digest.len(),
        64,
        "a sha256 digest is 64 hex chars (a sha512 is 128 — the wrong width names the wrong hash)"
    );
    let unified = unified_toml(&Config::default_config(), &Settings::default());
    assert!(
        unified.contains("hash-sha256 = \""),
        "the unified shape names the algorithm: {unified}"
    );
}

#[test]
fn a_legacy_sha512_seal_loads_then_reseals_as_sha256() {
    // night-cybergym-4: an install from before the sha256 law
    // carries a bare `hash = "<128 hex>"` line (SHA-512). The load
    // VERIFIES the legacy seal (honest bytes under the older law),
    // then re-seals the same values with sha256 on the spot — the
    // owner sees `hash-sha256 =` in the file after the very next
    // run, and a second load is a plain sha256 load.
    let dir = std::env::temp_dir().join(format!("adc-reseal-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the fixture dir");
    let path = dir.join("zenictra.toml");
    // The legacy file: today's body, yesterday's seal.
    let sealed = unified_toml(&Config::default_config(), &Settings::default());
    let (body, _) = sealed
        .rsplit_once("hash-sha256 = ")
        .expect("the fresh seal line");
    let legacy_text = format!("{}hash = \"{}\"\n", body, hex(&sha512(body.as_bytes())));
    write_fixture(&path, &legacy_text);
    let config = Config::default_config();
    let loaded = Settings::load_unified(&path, &config).expect("the legacy seal verifies");
    assert_eq!(loaded, Settings::default(), "the values ride unchanged");
    let on_disk = std::fs::read_to_string(&path).expect("the re-sealed file");
    assert!(
        on_disk.contains("hash-sha256 = \""),
        "the one-time re-seal landed: {on_disk}"
    );
    assert!(
        !on_disk.contains("\nhash = \""),
        "the legacy line left the file"
    );
    // A second load: the plain sha256 lane, the same values.
    let again = Settings::load_unified(&path, &config).expect("the sha256 reload");
    assert_eq!(again, Settings::default());
    let _ = std::fs::remove_dir_all(&dir);
}
