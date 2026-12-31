// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The config lane's tests, part three (night-cybermaster-5): the
//! adaptive canvas made real — the default pad's proportion and
//! reach on every canvas, the live output's canvas verdict, and the
//! pristine layout's law.

use super::*;
use crate::keys::{Arrow, Key};
#[test]
fn the_default_pad_spaces_by_proportion_and_stays_whole_on_every_canvas() {
    // night-cybermaster-5, the adaptive canvas made real: the pad
    // `default_config_for` spaces for a canvas is the default's
    // own, scaled by the canvas over the base — byte-identical on
    // the base — and every bubble stands WHOLE on screen whatever
    // the canvas, at the largest button the size lane allows (64
    // px): a first-run bubble is reachable on every panel.
    let base = Config::default_config();
    assert_eq!(
        Config::default_config_for(crate::settings::DEFAULT_CANVAS).bubbles,
        base.bubbles,
        "the base canvas plants the default byte for byte"
    );
    for (w, h) in [
        (640, 480),
        (1280, 720),
        (1920, 1080),
        (2560, 1440),
        (3840, 2160),
    ] {
        let spaced = Config::default_config_for((w, h));
        assert_eq!(spaced.bubbles.len(), base.bubbles.len());
        for (bubble, own) in spaced.bubbles.iter().zip(&base.bubbles) {
            assert_eq!(bubble.key, own.key);
            let want_x = f64::from(own.x) * f64::from(w) / 1920.0;
            let want_y = f64::from(own.y) * f64::from(h) / 1200.0;
            let dx = (f64::from(bubble.x) - want_x).abs();
            let dy = (f64::from(bubble.y) - want_y).abs();
            assert!(
                dx <= 1.0 && dy <= 1.0,
                "proportional at {w}x{h}: {bubble:?}"
            );
            assert!(
                bubble.x >= 0
                    && bubble.y >= 0
                    && bubble.x + 64 <= w as i32
                    && bubble.y + 64 <= h as i32,
                "whole on screen at {w}x{h}: {bubble:?}"
            );
        }
    }
}

#[test]
fn the_live_output_names_a_canvas_by_the_one_grammar() {
    // night-cybermaster-5: the compositor's output is a canvas exactly
    // when the canvas grammar says so — a silent seat (0x0, a negative
    // configure) names none, the floor (640x480) names one.
    assert_eq!(Config::canvas_for_output(0, 0), None);
    assert_eq!(Config::canvas_for_output(-1, -1), None);
    assert_eq!(Config::canvas_for_output(639, 480), None);
    assert_eq!(Config::canvas_for_output(1280, 720), Some((1280, 720)));
}

#[test]
fn a_pristine_layout_follows_another_canvas_and_never_the_owner_s() {
    // night-cybermaster-5, the pristine pad's verdicts: the planted
    // pad takes another canvas's spacing on the first ask and
    // nothing on the base; one bubble the owner moved (a drag, a
    // rebind, a carry) ends the pad's pristine state for good —
    // the owner's arrangement never re-scales.
    let mut config = Config::default_config();
    assert!(config.layout_is_pristine());
    assert!(
        config
            .pristine_for(crate::settings::DEFAULT_CANVAS)
            .is_none()
    );
    let spaced = config
        .pristine_for((1280, 720))
        .expect("the pristine pad follows");
    assert_eq!(
        spaced.bubbles,
        Config::default_config_for((1280, 720)).bubbles
    );
    assert!(
        config.set_position(Key::Char('a'), 121, 560),
        "the move lands"
    );
    assert!(
        !config.layout_is_pristine(),
        "a moved bubble ends the pristine state"
    );
    assert!(
        config.pristine_for((1280, 720)).is_none(),
        "the owner's arrangement never re-scales"
    );
}

#[test]
fn the_retired_arrow_square_keeps_its_layout_and_is_no_longer_pristine() {
    // night-cybermaster-7: the default pad became the a/b/c/d row.
    // An install that still carries the arrow-keyed square the
    // earlier default planted (night-cybergym-3) is a valid layout
    // the owner may have been using for weeks: it loads whole, it
    // validates, and it is NOT pristine — so the adaptive canvas
    // never re-spaces it and nothing ever rewrites it into the new
    // default behind the owner's back.
    let retired = Config {
        console: None,
        window: None,
        bubbles: vec![
            Bubble {
                key: Key::Arrow(Arrow::Up),
                x: 120,
                y: 560,
                inject: BubbleInject::ArrowUp,
            },
            Bubble {
                key: Key::Arrow(Arrow::Left),
                x: 120,
                y: 720,
                inject: BubbleInject::ArrowLeft,
            },
            Bubble {
                key: Key::Arrow(Arrow::Down),
                x: 230,
                y: 720,
                inject: BubbleInject::ArrowDown,
            },
            Bubble {
                key: Key::Arrow(Arrow::Right),
                x: 230,
                y: 560,
                inject: BubbleInject::ArrowRight,
            },
        ],
    };
    retired
        .validate()
        .expect("the retired square still validates");
    assert!(
        !retired.layout_is_pristine(),
        "the new default is the a/b/c/d row"
    );
    assert!(
        retired.pristine_for((1280, 720)).is_none(),
        "a layout the owner may have lived with is never re-scaled"
    );
    // And the written form of the retired square still parses back
    // whole — the file on disk is not stranded by the default change.
    let again = Config::parse(&retired.to_toml()).expect("the retired square parses");
    assert_eq!(again, retired);
}

/// night-cybermaster-6, the LTS close's second read: the one-spelling
/// law. The writer spells each key a single time; the old lane let a
/// repeated line win silently as "the last one".
#[test]
fn a_repeated_key_refuses_in_bubbles_and_global() {
    let dup = |text: &str, detail: &str| match Config::parse(text) {
        Err(ConfigError::Parse {
            line,
            detail: found,
        }) => {
            assert_eq!(found, detail);
            assert!(line > 0, "the refusal names its line");
        }
        other => panic!("{detail}: expected a parse refusal, got {other:?}"),
    };
    dup(
        "[[bubbles]]\nkey = \"a\"\nx = 1\nx = 2\ny = 1\n",
        "duplicate `x` — a [[bubbles]] entry names it once; delete the extra line",
    );
    dup(
        "[[bubbles]]\nkey = \"up\"\nx = 1\ny = 1\ninject = \"up\"\ninject = \"down\"\n",
        "duplicate `inject` — a [[bubbles]] entry names it once; delete the extra line",
    );
    dup(
        "[global]\nconsole_x = 1\nconsole_x = 2\nconsole_y = 2\n",
        "duplicate `console_x` — [global] parks it once; delete the extra line",
    );
    dup(
        "[global]\nconsole_x = 1\nconsole_y = 2\n[global]\n",
        "a second [global] table — the file names it once; delete the repeated header",
    );
    // The legal shapes still load.
    Config::parse("[[bubbles]]\nkey = \"a\"\nx = 1\ny = 1\n").expect("one spelling each loads");
    Config::parse(
        "[global]\nconsole_x = 1\nconsole_y = 2\n[[bubbles]]\nkey = \"a\"\nx = 1\ny = 1\n",
    )
    .expect("a parked pair loads");
}

/// night-cybermaster-6, the LTS close's second read: the retired
/// presets table refuses in the bubble codec too (this codec reads the
/// file first), and the unknown-table messages name the live tables
/// alone — never the retired one, never a run of stray spaces.
#[test]
fn the_retired_table_refuses_in_the_bubble_codec_and_the_table_lists_are_live() {
    let dup = |text: &str, detail: &str| match Config::parse(text) {
        Err(ConfigError::Parse {
            line,
            detail: found,
        }) => {
            assert_eq!(found, detail);
            assert!(line > 0, "the refusal names its line");
        }
        other => panic!("{detail}: expected a parse refusal, got {other:?}"),
    };
    let retired = "`[[canvases]]` is retired — the canvas pills are gone (night-cybermaster-5); the active canvas is `canvas` in [zxq]; delete the table";
    dup(
        "[[bubbles]]\nkey = \"a\"\nx = 1\ny = 1\n[[canvases]]\nw = 1920\n",
        retired,
    );
    dup(
        "[[bubbles]]\nkey = \"a\"\nx = 1\ny = 1\n[[foo]]\n",
        "`[[foo]]` — the only array-of-tables this file names are [[bubbles]], [[colors]], [[sessions]]",
    );
    dup(
        "[[bubbles]]\nkey = \"a\"\nx = 1\ny = 1\n[foo]\n",
        "`[foo]` — the only tables this file names are [global] and [zxq]",
    );
}

/// Run one helper test of this binary in a child process under the
/// given environment; `false` when it had to be killed (a hang).
fn in_child(test: &str, env: &[(&str, &str)]) -> (bool, String) {
    let mut cmd = std::process::Command::new(std::env::current_exe().unwrap());
    cmd.args([test, "--exact", "--nocapture", "--test-threads=1"])
        .env("ZENICTRA_PROBE_CHILD", "1");
    for (k, v) in env {
        cmd.env(k, v);
    }
    cmd.stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let mut child = cmd.spawn().unwrap();
    let start = std::time::Instant::now();
    loop {
        if child.try_wait().unwrap().is_some() {
            let out = child.wait_with_output().unwrap();
            return (
                true,
                format!(
                    "{}{}",
                    String::from_utf8_lossy(&out.stdout),
                    String::from_utf8_lossy(&out.stderr)
                ),
            );
        }
        if start.elapsed() > std::time::Duration::from_secs(5) {
            let _ = child.kill();
            let _ = child.wait();
            return (false, String::new());
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

/// The child lanes: one read of a planted path, one path verdict.
#[test]
fn fence_child_read() {
    if std::env::var("ZENICTRA_PROBE_CHILD").is_err() {
        return;
    }
    let path = std::path::PathBuf::from(std::env::var("ZENICTRA_PROBE_PATH").unwrap());
    match super::store::read_config_file(&path) {
        Ok(_) => println!("READ: accepted"),
        Err(e) => println!("READ: {e}"),
    }
}

#[test]
fn fence_child_path() {
    if std::env::var("ZENICTRA_PROBE_CHILD").is_err() {
        return;
    }
    match Config::path() {
        Ok(p) => println!("PATH: accepted {}", p.display()),
        Err(e) => println!("PATH: {e}"),
    }
}

/// night-cybermaster-6, the LTS close's second read: the ONE read
/// fence. A FIFO at the config path parked the old `open` forever
/// (the child is killed at five seconds — the pin reads a refusal
/// instead), a directory refused as a read error instead of by name,
/// the planted directory inherited the umask (group-writable under
/// 002), and a refused XDG redirect read "HOME unset" while HOME
/// stood set. Every lane runs in a child: a hang must fail, never
/// park the suite.
#[test]
fn the_read_fence_opens_once_judges_the_inode_and_names_the_redirect() {
    use std::os::unix::fs::PermissionsExt;
    let fifo = std::env::temp_dir().join(format!("zenictra-fifo-{}", std::process::id()));
    let _ = std::fs::remove_file(&fifo);
    use std::os::unix::ffi::OsStrExt;
    let c = std::ffi::CString::new(fifo.as_os_str().as_bytes()).unwrap();
    assert_eq!(unsafe { libc::mkfifo(c.as_ptr(), 0o600) }, 0);
    let (finished, text) = in_child(
        "config::tests_3::fence_child_read",
        &[("ZENICTRA_PROBE_PATH", fifo.to_str().unwrap())],
    );
    let _ = std::fs::remove_file(&fifo);
    assert!(
        finished,
        "the read of a FIFO parked: the fence must refuse it"
    );
    assert!(text.contains("not a regular file"), "{text}");

    let dir = std::env::temp_dir().join(format!("zenictra-dir-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("zenictra.toml")).unwrap();
    let (finished, text) = in_child(
        "config::tests_3::fence_child_read",
        &[(
            "ZENICTRA_PROBE_PATH",
            dir.join("zenictra.toml").to_str().unwrap(),
        )],
    );
    let _ = std::fs::remove_dir_all(&dir);
    assert!(finished && text.contains("not a regular file"), "{text}");

    let root = std::env::temp_dir().join(format!("zenictra-plant-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    crate::settings::Settings::load_unified(
        &root.join("zenictra").join("zenictra.toml"),
        &Config::default_config(),
    )
    .expect("the first-run plant");
    let mode = std::fs::metadata(root.join("zenictra"))
        .unwrap()
        .permissions()
        .mode()
        & 0o777;
    let file_mode = std::fs::metadata(root.join("zenictra").join("zenictra.toml"))
        .unwrap()
        .permissions()
        .mode()
        & 0o777;
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(mode, 0o700, "a planted directory is private");
    assert_eq!(file_mode, 0o600, "a planted file is private");

    for (value, cause) in [
        ("/tmp", "is a world-writable scratch lane"),
        ("/var/tmp/cfg", "is a world-writable scratch lane"),
        ("relative/dir", "is relative"),
    ] {
        let (finished, text) = in_child(
            "config::tests_3::fence_child_path",
            &[("XDG_CONFIG_HOME", value)],
        );
        assert!(finished, "the path verdict parked");
        assert!(
            text.contains(cause) && text.contains("XDG_CONFIG_HOME"),
            "{value}: {text}"
        );
    }
}

#[test]
fn a_parked_place_is_a_screen_coordinate_and_refuses_a_negative() {
    // night-cybermaster-6, the third read: the drag lane clamps every
    // drop to the canvas (`clamp_pos`, 0 at the low edge), so the
    // writer never lands a negative parked place — a negative in the
    // file is a hand edit the product never wrote, refused the way a
    // bubble's coordinate is, with the key named.
    for (key, other, value) in [
        ("console_x", "console_y", 20),
        ("console_y", "console_x", 10),
        ("window_x", "window_y", 20),
        ("window_y", "window_x", 10),
    ] {
        let text = format!(
            "[[bubbles]]\nkey = \"a\"\nx = 1\ny = 1\n\n[global]\n{key} = -1\n{other} = {value}\n"
        );
        let refusal = Config::parse(&text).expect_err("a negative parked place refuses");
        assert_eq!(
            refusal.to_string(),
            format!(
                "line 7: `{key}` is a screen coordinate, >= 0 — the drag lane never parks a place off the canvas"
            ),
            "{key}"
        );
    }
    // The pair at the canvas's edge is the legal shape (0 is a place).
    let edge = Config::parse(
        "[[bubbles]]\nkey = \"a\"\nx = 1\ny = 1\n\n[global]\nconsole_x = 0\nconsole_y = 0\n",
    )
    .expect("the edge parks");
    assert_eq!(edge.console, Some((0, 0)));
}

#[test]
fn a_relative_home_is_no_home_and_refuses_by_name() {
    // night-oQs-1: the pure shape builds no path from a relative HOME,
    // and the named refusal says why (the XDG redirect refused the same
    // shape since night-cybermaster-6).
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
