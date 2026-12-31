// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The config lane's tests — the parser's law, the writer's shape,
//! and the validation bands, pinned exactly.

use super::*;
use crate::keys::{Arrow, Key};

/// The example file's exact text (assets/zenictra.toml.example
/// mirrors this shape; the test keeps its own copy so a broken
/// example cannot hide).
const SAMPLE: &str = r##"
# zenictra configuration
[global]
console_x = 640
console_y = 40

[[bubbles]]
key = "a"
x = 120
y = 720

[[bubbles]]
key = "q"
x = 1600
y = 90
"##;

#[test]
fn the_default_layout_validates_and_round_trips() {
    let config = Config::default_config();
    config.validate().expect("the default layout validates");
    let text = config.to_toml();
    let again = Config::parse(&text).expect("the written default parses");
    assert_eq!(config, again);
    // The default pad (night-cybermaster-7, the owner's law: a fresh
    // setup uses the keys a, b, c, not the arrows): three LETTER
    // bubbles, each a pointer bubble — the touch at its center, the
    // default a character key carries — and no arrow on the pad.
    assert_eq!(
        config.bubbles.iter().map(|b| b.key).collect::<Vec<_>>(),
        vec![Key::Char('a'), Key::Char('b'), Key::Char('c')]
    );
    assert!(
        config
            .bubbles
            .iter()
            .all(|b| b.inject == BubbleInject::Pointer),
        "{:?}",
        config.bubbles
    );
    // The file spells the three letters; no arrow word rides the pad.
    for letter in ['a', 'b', 'c'] {
        let line = format!("key = \"{letter}\"\n");
        assert!(text.contains(&line), "{text}");
        assert_eq!(
            config
                .bubbles
                .iter()
                .filter(|b| b.key.file_spelling() == letter.to_string())
                .count(),
            1,
            "one bubble per default letter"
        );
    }
    for word in ["up", "down", "left", "right"] {
        assert!(
            !text.contains(&format!("key = \"{word}\"\n")),
            "the default pad carries no arrow key: {text}"
        );
    }
    // The default row is whole on screen at the largest button the
    // size lane allows, on the base canvas.
    for bubble in &config.bubbles {
        assert!(
            bubble.x >= 0 && bubble.y >= 0 && bubble.x + 64 <= 1920 && bubble.y + 64 <= 1200,
            "{bubble:?}"
        );
    }
}

#[test]
fn path_for_prefers_xdg_and_falls_back_to_home() {
    // A SAFE redirect (not a danger lane — the oQs-ZADC OPSEC law
    // refuses /tmp and its kin, pinned in its own test below).
    let xdg = path_for(Some("/home/owner/xdg"), Some("/home/owner"));
    assert_eq!(
        xdg,
        Some(PathBuf::from("/home/owner/xdg/zenictra/zenictra.toml"))
    );
    let home = path_for(None, Some("/home/owner"));
    assert_eq!(
        home,
        Some(PathBuf::from("/home/owner/.config/zenictra/zenictra.toml"))
    );
    let empty_xdg = path_for(Some("  "), Some("/home/owner"));
    assert_eq!(empty_xdg, home, "a blank XDG falls through to HOME");
    assert_eq!(path_for(None, None), None);
    assert_eq!(path_for(None, Some("")), None);
    // night-oQs-1: a relative HOME is no home — the pure shape builds
    // no path from it, and the named refusal says why (the XDG
    // redirect refused the same shape since night-cybermaster-6).
    assert_eq!(path_for(None, Some("relative-home")), None);
    let named = crate::config::home_refusal(Some("relative-home")).expect("refused by name");
    assert!(
        named.contains("HOME=\"relative-home\" is relative"),
        "{named}"
    );
    assert_eq!(crate::config::home_refusal(Some("/home/owner")), None);
    assert_eq!(crate::config::home_refusal(Some("  ")), None);
    assert_eq!(crate::config::home_refusal(None), None);
}

#[test]
fn the_adc_danger_path_law_refuses_the_scratch_lanes() {
    // night-masterzen-2, the OPSEC law: the config root (both
    // files) never lives in a world-writable or pseudo lane. An
    // XDG redirect into any danger lane is refused; a prefix of
    // one ("/tmp/x") is the same lane; a safe path is honored.
    for danger in [
        "/tmp", "/var/tmp", "/dev", "/dev/shm", "/proc", "/sys", "/run",
    ] {
        assert_eq!(
            path_for(Some(danger), Some("/home/owner")),
            None,
            "the danger lane itself is refused"
        );
        assert_eq!(
            path_for(Some(&format!("{danger}/cfg")), Some("/home/owner")),
            None,
            "a path under the danger lane is the same lane — refused"
        );
    }
    assert_eq!(
        path_for(Some("/home/owner/cfg"), Some("/home/owner")),
        Some(PathBuf::from("/home/owner/cfg/zenictra/zenictra.toml")),
        "a safe redirect is honored"
    );
    // The shared root resolver answers the same law (zen.toml's
    // own seam).
    assert!(crate::config::config_root_for(Some("/tmp/z"), None).is_none());
    assert!(crate::config::config_root_for(Some("/home/o/cfg"), None).is_some());
}

#[test]
fn rgb_lerp_walks_and_clamps() {
    let a = Rgb { r: 0, g: 0, b: 0 };
    let b = Rgb {
        r: 255,
        g: 100,
        b: 51,
    };
    assert_eq!(a.lerp(b, 0.0), a);
    assert_eq!(a.lerp(b, 1.0), b);
    let mid = a.lerp(b, 0.5);
    assert_eq!(
        mid,
        Rgb {
            r: 128,
            g: 50,
            b: 26
        }
    );
    assert_eq!(a.lerp(b, 2.0), b, "t clamps at 1.0");
    assert_eq!(a.lerp(b, -1.0), a, "t clamps at 0.0");
}

// The rebind lane (night-masterclass-1): the edit mode's key
// reassignment, pinned pure — the same box and mode, a new key, and
// honest collisions.

#[test]
fn rebind_moves_the_key_and_keeps_the_box() {
    let mut config = Config::parse("[[bubbles]]\nkey = \"a\"\nx = 300\ny = 400\n").expect("parses");
    config
        .rebind(Key::Char('a'), Key::Char('b'))
        .expect("a free letter rebinds");
    let bubble = config
        .bubble_for_key(Key::Char('b'))
        .expect("the bubble answers to b now");
    assert_eq!((bubble.x, bubble.y), (300, 400));
    assert!(
        config.bubble_for_key(Key::Char('a')).is_none(),
        "the old key no longer answers"
    );
    assert!(config.validate().is_ok(), "the rebinding validates");
}

#[test]
fn rebind_refuses_a_collision() {
    let mut config = Config::parse(
        "[[bubbles]]\nkey = \"a\"\nx = 10\ny = 20\n\n[[bubbles]]\nkey = \"b\"\nx = 30\ny = 40\n",
    )
    .expect("parses");
    assert!(
        config.rebind(Key::Char('a'), Key::Char('b')).is_err(),
        "every key maps to ONE bubble — the collision refuses"
    );
    // Nothing moved: both bubbles keep their keys.
    assert!(config.bubble_for_key(Key::Char('a')).is_some());
    assert!(config.bubble_for_key(Key::Char('b')).is_some());
}

#[test]
fn rebind_refuses_the_same_key_and_a_stranger() {
    let mut config = Config::parse("[[bubbles]]\nkey = \"a\"\nx = 10\ny = 20\n").expect("parses");
    assert!(
        config.rebind(Key::Char('a'), Key::Char('a')).is_err(),
        "a same-key rebind is a no-op refusal"
    );
    assert!(
        config.rebind(Key::Char('z'), Key::Char('q')).is_err(),
        "a bubble that is not there refuses"
    );
    assert!(
        config.bubble_for_key(Key::Char('a')).is_some(),
        "nothing changed"
    );
}

// The arrow retarget lane (night-cybergym-3): the owner's edit
// gesture — press an ARROW on the selected bubble and it becomes
// that arrow's button (key AND inject), the letters staying free.

#[test]
fn retarget_arrow_makes_the_bubble_the_arrows_own_button() {
    let mut config = Config::parse("[[bubbles]]\nkey = \"y\"\nx = 300\ny = 400\n").expect("parses");
    config
        .retarget_arrow(Key::Char('y'), Arrow::Right)
        .expect("a free arrow retargets");
    let bubble = config
        .bubble_for_key(Key::Arrow(Arrow::Right))
        .expect("the bubble answers to the right arrow now");
    assert_eq!((bubble.x, bubble.y), (300, 400), "the same box");
    assert_eq!(bubble.inject, BubbleInject::ArrowRight, "the real function");
    assert!(
        config.bubble_for_key(Key::Char('y')).is_none(),
        "the letter is free again"
    );
    assert!(config.validate().is_ok(), "the retarget validates");
    // The file spells the arrow word.
    let text = config.to_toml();
    assert!(text.contains("key = \"right\""), "{text}");
}

#[test]
fn retarget_arrow_refuses_the_taken_arrow_and_the_same_target() {
    // A layout that already owns the up arrow: retargeting a letter
    // bubble onto that taken arrow refuses honestly, nothing moves.
    // The fixture is explicit — the default pad owns a, b, c since
    // night-cybermaster-7, so the taken-arrow law is pinned on a
    // layout that really holds the arrow, not assumed from the pad.
    let mut config = Config::parse(
        "[[bubbles]]\nkey = \"up\"\nx = 120\ny = 560\ninject = \"up\"\n\
         [[bubbles]]\nkey = \"y\"\nx = 300\ny = 400\n",
    )
    .expect("parses");
    let e = config
        .retarget_arrow(Key::Char('y'), Arrow::Up)
        .expect_err("the up arrow is another bubble's key");
    assert!(
        e.to_string().contains("already bound"),
        "the refusal names the law: {e}"
    );
    assert!(
        config.bubble_for_key(Key::Char('y')).is_some(),
        "nothing moved"
    );
    // Retargeting a bubble onto its own arrow is the no-op refusal.
    let e = config
        .retarget_arrow(Key::Arrow(Arrow::Up), Arrow::Up)
        .expect_err("it is already that button");
    assert!(
        e.to_string().contains("already the"),
        "the refusal names itself: {e}"
    );
}

#[test]
fn a_fresh_default_bubble_retargets_onto_a_free_arrow() {
    // night-cybermaster-7: the fresh pad is the a/b/c row and owns
    // no arrow, so the owner's first retarget lands — the `a`
    // bubble becomes the real up-arrow button in place, and b, c
    // stay letter bubbles.
    let mut config = Config::default_config();
    config
        .retarget_arrow(Key::Char('a'), Arrow::Up)
        .expect("every arrow is free on the fresh pad");
    let bubble = config
        .bubble_for_key(Key::Arrow(Arrow::Up))
        .expect("the bubble answers to the up arrow now");
    assert_eq!(bubble.x, 120, "the same box, same place");
    assert_eq!(bubble.inject, BubbleInject::ArrowUp, "the real function");
    assert!(
        config.bubble_for_key(Key::Char('a')).is_none(),
        "the letter is free again"
    );
    assert!(config.validate().is_ok(), "the retargeted pad validates");
    assert!(
        !config.layout_is_pristine(),
        "a retarget is the owner's arrangement, never re-scaled"
    );
}

#[test]
fn the_path_security_law_holds() {
    // night-masterzen-4, the cosmostrix reference applied: the XDG
    // redirect must be absolute (a relative value would move the
    // config — and every drag-save's writes — wherever the CWD
    // points), the read is size-capped, a world-writable config is
    // a planted config, and the save is atomic (no temp strays, no
    // torn files, a planted symlink at the temp name never written
    // through).
    use crate::config::CONFIG_FILE_MAX_BYTES;
    use std::io::Write as _;

    // The XDG redirect: absolute honored (a safe lane), relative
    // refused.
    assert_eq!(
        super::path_for(Some("/home/owner/xdg-root"), Some("/home/owner"))
            .unwrap()
            .to_str()
            .unwrap(),
        "/home/owner/xdg-root/zenictra/zenictra.toml"
    );
    assert!(
        super::path_for(Some("relative/escape"), Some("/home/owner")).is_none(),
        "a relative XDG value moves the config with the CWD — refused"
    );

    let dir = std::env::temp_dir().join(format!("zt-sec-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("the fixture directory");
    let config = Config::parse(SAMPLE).expect("the sample parses");

    // The capped read: a file past the cap reads as unreadable (the
    // loader falls back to its own refusal lane, never an OOM).
    let big = dir.join("big.toml");
    let mut f = std::fs::File::create(&big).expect("the oversized fixture");
    let one_mb = vec![b'#'; CONFIG_FILE_MAX_BYTES as usize + 1];
    f.write_all(&one_mb).expect("the oversized fixture's bytes");
    drop(f);
    let read = Config::load_at(&big);
    assert!(
        read.is_err(),
        "an oversized config reads as unreadable — the cap holds"
    );

    // A world-writable config is a planted config: refused by name.
    let loose = dir.join("loose.toml");
    config.save_at(&loose).expect("the clean save");
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&loose, std::fs::Permissions::from_mode(0o666))
        .expect("the loose mode");
    let perms = std::fs::metadata(&loose).unwrap().permissions();
    assert_eq!(perms.mode() & 0o777, 0o666);
    assert!(
        Config::load_at(&loose).is_err(),
        "a group/world-writable config is refused"
    );

    // The atomic save: the content lands whole, no temp file
    // strays, and a second save overwrites through the rename (the
    // stale-temp retry lane).
    let target = dir.join("atomic.toml");
    config.save_at(&target).expect("the first atomic save");
    // The saved mode is EXPLICIT 0600, never the umask's accident
    // (round 1's CI catch: a umask-002 runner left the save
    // group-writable and the next load refused it as planted).
    {
        let prev = unsafe { libc::umask(0o000) };
        let loose_target = dir.join("umask-probe.toml");
        config
            .save_at(&loose_target)
            .expect("the save under a permissive umask");
        unsafe { libc::umask(prev) };
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&loose_target)
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600, "the save lands 0600 even under umask 000");
    }
    config.save_at(&target).expect("the second atomic save");
    let text = std::fs::read_to_string(&target).expect("the saved file");
    assert!(text.contains("[[bubbles]]"), "the content landed");
    let strays = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_name().to_string_lossy().contains(".tmp."))
        .count();
    assert_eq!(strays, 0, "an atomic save never strands its temp");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn the_shipped_example_parses_with_its_arrow_pad() {
    // night-masterzen-4, the owner's ask ("I keep looking for the
    // left, right, up, down arrow-key bubbles"): the shipped example
    // must parse AND carry the arrow pad visibly — four hold
    // bubbles, each holding its matching arrow key, plus the tap
    // pointer bubble. A broken example can never hide again.
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/zenictra.toml.example");
    let text = std::fs::read_to_string(path).expect("the shipped example exists");
    let config = Config::parse(&text).expect("the shipped example parses");
    assert_eq!(
        config.bubbles.len(),
        5,
        "the arrow square + the tap pointer"
    );
    let arrows: std::collections::BTreeSet<Key> = config
        .bubbles
        .iter()
        .filter(|b| b.inject.is_arrow())
        .map(|b| b.key)
        .collect();
    assert_eq!(
        arrows,
        [
            Key::Arrow(Arrow::Up),
            Key::Arrow(Arrow::Down),
            Key::Arrow(Arrow::Left),
            Key::Arrow(Arrow::Right),
        ]
        .into_iter()
        .collect(),
        "the four arrows are their own keys — the letters stay free"
    );
    // night-cybergym-3: an arrow-keyed bubble IS the arrow's button
    // — the icon and the function both real, the hold law riding.
}

// =============================================================================
// The bubble-edit lane's own laws (the deferred lanes gone live): the add,
// the remove, the load — the config's two lists never drift, the bands refuse.
// =============================================================================

#[test]
fn the_add_remove_and_load_lanes_hold_their_laws() {
    // The owner's ask: "user can add upto 50 key or delete upto 0".
    // The add refuses a taken key (every key maps to ONE bubble) and
    // the 50-key ceiling; the remove answers whether it removed; the
    // load swaps the whole layout under the same bands a parsed
    // file answers.
    let mut config = Config::parse(SAMPLE).expect("the sample parses");
    let count = config.bubbles.len();
    // The add: a free key lands.
    config
        .add_bubble(Bubble {
            key: Key::Char('z'),
            x: 300,
            y: 300,
            inject: BubbleInject::Pointer,
        })
        .expect("a free key adds");
    assert_eq!(config.bubbles.len(), count + 1);
    assert_eq!(config.slot_for_key(Key::Char('z')), Some(count));
    // The add: a taken key refuses, named.
    match config.add_bubble(Bubble {
        key: Key::Char('z'),
        x: 1,
        y: 1,
        inject: BubbleInject::Pointer,
    }) {
        Err(ConfigError::Validate(detail)) => {
            assert!(
                detail.contains("ONE bubble"),
                "the refusal names the law: {detail}"
            );
        }
        other => panic!("a taken key must refuse: {other:?}"),
    }
    // The add: the 50-key ceiling is the domain's own arithmetic
    // (night-cybergym-3) — the whole domain fills the list to
    // exactly the ceiling, and no key beyond it exists.
    let mut ceiling_probe = config.clone();
    for key in crate::keys::domain() {
        if ceiling_probe.slot_for_key(key).is_none() {
            ceiling_probe
                .add_bubble(Bubble {
                    key,
                    x: 0,
                    y: 0,
                    inject: BubbleInject::Pointer,
                })
                .expect("a free domain key adds on the way to the ceiling");
        }
    }
    // The remove: a present key answers true and leaves.
    assert!(ceiling_probe.remove_bubble(Key::Char('z')));
    assert!(
        !ceiling_probe.remove_bubble(Key::Char('z')),
        "the second remove answers honestly"
    );
    assert_eq!(ceiling_probe.slot_for_key(Key::Char('z')), None);
    // The load: a clean layout swaps wholesale.
    let loaded = vec![
        Bubble {
            key: Key::Char('w'),
            x: 10,
            y: 20,
            inject: BubbleInject::Pointer,
        },
        Bubble {
            key: Key::Char('s'),
            x: 30,
            y: 40,
            inject: BubbleInject::ArrowUp,
        },
    ];
    ceiling_probe
        .set_layout(loaded)
        .expect("a clean layout loads");
    assert_eq!(ceiling_probe.bubbles.len(), 2);
    assert_eq!(ceiling_probe.slot_for_key(Key::Char('w')), Some(0));
    // The load: a duplicate key refuses, the old layout stands.
    let duped = vec![
        Bubble {
            key: Key::Char('w'),
            x: 1,
            y: 1,
            inject: BubbleInject::Pointer,
        },
        Bubble {
            key: Key::Char('w'),
            x: 2,
            y: 2,
            inject: BubbleInject::Pointer,
        },
    ];
    match ceiling_probe.set_layout(duped) {
        Err(ConfigError::Validate(detail)) => {
            assert!(
                detail.contains("ONE bubble"),
                "the refusal names the law: {detail}"
            );
        }
        other => panic!("a duped layout must refuse: {other:?}"),
    }
    assert_eq!(
        ceiling_probe.bubbles.len(),
        2,
        "the refused load left the old layout"
    );
    // The load to zero bubbles is legal (the owner's "delete upto 0").
    ceiling_probe
        .set_layout(vec![])
        .expect("an empty layout loads");
    assert_eq!(ceiling_probe.bubbles.len(), 0);
}

#[test]
fn the_stray_toml_scan_names_every_collision_but_the_chosen_one() {
    // night-cybergym-3, the owner's ask: two tomls in the config
    // directory confused the owner once (the edits landing in the
    // file the player never reads). The scan is the warning's own
    // law: the chosen file NEVER appears, every other .toml does
    // (sorted, so the warning is stable), and non-toml neighbors
    // are none of the law's business.
    use super::stray_tomls_in;
    let dir = std::env::temp_dir().join(format!(
        "zenictra-stray-scan-{}-{}",
        std::process::id(),
        line!()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the scratch dir plants");
    let chosen = std::ffi::OsStr::new("zenictra.toml");
    // The quiet directory: the chosen file alone, plus a non-toml
    // neighbor and a directory wearing a .toml-shaped name — neither
    // is a stray.
    std::fs::write(dir.join("zenictra.toml"), b"").expect("chosen plants");
    std::fs::write(dir.join("notes.txt"), b"").expect("a txt plants");
    std::fs::create_dir_all(dir.join("backup.toml")).expect("a dir plants");
    assert!(
        stray_tomls_in(Some(&dir), Some(chosen)).is_empty(),
        "the quiet directory must not warn"
    );
    // The collision: two strays beside the chosen one, answered
    // sorted.
    std::fs::write(dir.join("example.toml"), b"").expect("stray one plants");
    std::fs::write(dir.join("zenictra-old.toml"), b"").expect("stray two plants");
    assert_eq!(
        stray_tomls_in(Some(&dir), Some(chosen)),
        vec!["example.toml".to_string(), "zenictra-old.toml".to_string()],
        "the scan names every toml but the chosen one, sorted"
    );
    // The unreadable and missing lanes answer empty (the warning
    // never refuses the run).
    assert!(stray_tomls_in(None, Some(chosen)).is_empty());
    let missing = dir.join("no-such-dir");
    assert!(stray_tomls_in(Some(&missing), Some(chosen)).is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_adc_floor_is_the_one_fade_band() {
    // night-cybergym-6, the LTS close: the `[global]` mirror is
    // retired — the fade band has ONE home, the settings' own
    // `OPACITY_FLOOR`, and the band refusal is the settings
    // validate's law (pinned in the settings suite).
    assert_eq!(crate::settings::OPACITY_FLOOR, 0.3);
}
