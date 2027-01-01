// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! `zenictra on` — open the gate and run the player in the foreground
//! (the player lives only while `on` runs).
//!
//! The start order is the contract: the control map, the foreign-
//! player check, the config, the scene, the virtual pointer, the
//! virtual touchscreen (oQs-ZADC — every bubble's own touch
//! slot), and the ring buffer all open BEFORE the gate flips — a
//! player that fails to start never leaves the gate open (the exit
//! path always cleans the gate, the task's own acceptance
//! criterion). The scene is a hard requirement (a session without a
//! Wayland compositor cannot host the bubbles) and so are both
//! virtual devices (a session without uinput write access cannot
//! touch or click) — every refusal names the fix.
//!
//! A foreign live player refuses the verb (one player at a time; the
//! replacement lane is `off` first). A stale pid slot (a crashed
//! player) is taken over.

use aya::maps::{Array, Map, MapData, RingBuf};

use super::off::open_control_array;
use super::player;
use crate::cli::COPYRIGHT_LINE;
use crate::config::Config;
use crate::ebpf::loader::control;
use crate::ebpf::pin;
use crate::inject::Injector;
use crate::mtouch::MultiTouch;
use crate::overlay::scene::Scene;

/// Open the pinned overflow ledger (the dropped-event counter,
/// night-masterzen-4). BEST-EFFORT: a tap attached before this map
/// existed carries no pin, and the honest answer is None — the
/// player then runs the pre-ledger shape (the resync simply never
/// fires; the exit resync still holds). A pin that is not an array
/// map refuses honestly.
fn open_dropped_ledger() -> Result<Option<Array<MapData, u64>>, String> {
    // No pin: a tap attached before night-masterzen-4 carries no
    // ledger — the honest answer is None (the resync never fires;
    // the exit resync still holds). A pin that exists but fails to
    // open refuses honestly.
    if !std::path::Path::new(pin::PIN_MAP_DROPPED).exists() {
        return Ok(None);
    }
    let data = MapData::from_pin(pin::PIN_MAP_DROPPED)
        .map_err(|e| format!("cannot open the pinned dropped map: {e}"))?;
    let owned = Map::Array(data);
    Array::try_from(owned)
        .map(Some)
        .map_err(|e| format!("the pinned dropped map is not an array: {e}"))
}

/// Open the pinned events ring buffer (the player's event stream).
fn open_events_ring() -> Result<RingBuf<MapData>, String> {
    let data = MapData::from_pin(pin::PIN_MAP_EVENTS)
        .map_err(|e| format!("cannot open the pinned events ring buffer: {e}"))?;
    let owned = Map::RingBuf(data);
    RingBuf::try_from(owned).map_err(|e| format!("the pinned events map is not a ring buffer: {e}"))
}

/// The pinned tap's own facts (night-cybergym-10's verbose banner):
/// which entries the pin directory holds at `on` time — the program,
/// its link, the control plane, the events ring, the dropped ledger.
/// Honest by construction: the control and events maps already
/// proved themselves (the verb refuses without them), and an entry
/// that does not exist is never named — the line lists exactly what
/// the filesystem holds, nothing the tap wishes it held.
fn ebpf_pin_facts() -> String {
    let pins = [
        ("tap", pin::PIN_PROG),
        ("tap_link", pin::PIN_LINK),
        ("control", pin::PIN_MAP_CONTROL),
        ("events", pin::PIN_MAP_EVENTS),
        ("dropped", pin::PIN_MAP_DROPPED),
    ];
    let live: Vec<&str> = pins
        .iter()
        .filter(|(_, path)| std::path::Path::new(path).exists())
        .map(|(name, _)| *name)
        .collect();
    if live.is_empty() {
        format!("{} holds nothing", pin::PIN_DIR)
    } else {
        format!("{} holds {}", pin::PIN_DIR, live.join(", "))
    }
}

/// The Wayland socket the session rides (night-cybergym-10's verbose
/// banner): WAYLAND_DISPLAY names it; an unset name means the fd
/// handoff (WAYLAND_SOCKET) opened the connection — named honestly,
/// never guessed.
fn wayland_socket() -> String {
    std::env::var("WAYLAND_DISPLAY").unwrap_or_else(|_| "the WAYLAND_SOCKET fd handoff".to_string())
}

/// Run the on verb. Returns the process exit code.
pub fn run(verbose: bool) -> i32 {
    // 0. The kernel line's two-sided contract (night-cafe-5, the
    //    owner's ask): a kernel below the 6.6 LTS minimum is a cold
    //    professional refusal — never a crash, never a degraded run
    //    that pretends — and a kernel beyond the newest TESTED line
    //    (7.4) runs on with the honest warning: too latest, no
    //    smooth-run promise, running with care as tuned. The dragon
    //    knows its limits; it does not sell hope in either
    //    direction.
    let release = crate::ebpf::loader::kernel_release();
    match crate::ebpf::floor::kernel_floor_verdict(release.as_deref()) {
        None => {}
        Some(crate::ebpf::floor::FloorVerdict::TooOld { release: seen }) => {
            crate::output::error(format!(
                "kernel {seen} is below the 6.6 LTS minimum — this build refuses \
                 to run here (the fentry input tap needs the 6.6+ kernel lane)"
            ));
            return 1;
        }
        Some(crate::ebpf::floor::FloorVerdict::Unverifiable { detail }) => {
            crate::output::error(detail);
            return 1;
        }
    }
    if let Some(crate::ebpf::floor::CeilingVerdict::BeyondTested { release: seen }) =
        crate::ebpf::floor::kernel_ceiling_verdict(release.as_deref())
    {
        crate::output::warning(format!(
            "kernel {seen} is newer than the newest tested line (7.4) — too \
             latest: no smooth-run promise at this line, running with care, as tuned"
        ));
    }

    // 1. The control plane: refuse honestly when the tap is not
    //    attached, before anything else happens.
    let mut control = match open_control_array() {
        Ok(map) => map,
        Err(e) => {
            crate::output::error(e);
            return 1;
        }
    };

    // 2. One player at a time. A live foreign pid refuses the verb; a
    //    stale one (a crashed player) is taken over.
    let my_pid = nix::unistd::getpid();
    let my_pid_u32 = u32::try_from(my_pid.as_raw()).unwrap_or(0);
    match control.get(&control::PLAYER_PID, 0) {
        Ok(pid) if pid > 0 => {
            if pid == my_pid_u32 {
                // Impossible (we did not write it yet) — but the
                // honest branch names it rather than unwrapping.
                crate::output::error("the pid slot already holds this process");
                return 1;
            }
            if player::pid_is_alive(pid) {
                crate::output::error(format!(
                    "a player is already running (pid {pid}) — run `zenictra off` first"
                ));
                return 1;
            }
            eprintln!("zenictra: taking over a stale player slot (pid {pid} is gone)");
        }
        Ok(_) => {}
        Err(e) => {
            crate::output::error(format!("the player pid slot is unreadable: {e}"));
            return 1;
        }
    }

    // 2b. The echo lane's startup probe (night-cybergym-3, the
    //     50-key law): the control map must carry the third slot.
    //     A map pinned by an attach from BEFORE the lane existed
    //     has only two — the arrow echo suppression would be
    //     unwritable, and the player's own injected arrows would
    //     loop through the tap forever (uinput's write path IS
    //     input_event()). Refuse honestly, naming the re-attach.
    let zero: u32 = 0;
    if let Err(e) = control.set(control::ECHO_SUPPRESS, &zero, 0) {
        crate::output::error(format!(
            "the pinned control map predates the 50-key echo lane (slot write \
             failed: {e}) — run `zenictra detach` then `zenictra attach` (the pin owner) \
             to re-pin the current control plane"
        ));
        return 1;
    }

    // 3. The config: the bubbles and their places. A missing file is
    //    the first-run shape (the default a/b/c/d pad plants
    //    itself); an unparsable file refuses with the line number.
    //    A missing file means the default layout plants itself; the
    //    pad it plants follows the LIVE output once the scene below
    //    has named it (night-cybermaster-5 — the pristine-layout lane
    //    under the scene's connect).
    let mut config = match Config::load() {
        Ok(config) => config,
        Err(e) => {
            crate::output::error(e.to_string());
            return 1;
        }
    };
    // night-cybergym-3, the owner's ask: "clean, not dumped — verbose
    // but tidy". The run's banner opens with the identity header the
    // owner wrote (the product line, the copyright, the rule), then
    // the run's own facts land one line each — a fact a line, no
    // paragraph walls, no double blank runs. Everything a line says
    // stays true for the whole run; everything transient (warnings,
    // errors) rides the labeled lanes on stderr (`error:`, `!` — the
    // reference's grammar, night-cybermaster-6's third read).
    //
    // night-cybergym-12, the two-modes law (the owner's ask: "separate
    // the 'zenictra on' clean non-debug mode from 'zenictra on
    // -v/--verbose' full depth debug"): the identity header stands in
    // both; the DEPTH facts (build, kernel, Wayland, the live setting
    // ledger) answer only `-v`. Bare `on` says the scene, the bubbles,
    // the opening, and the gate — nothing else.
    println!("zenictra, A realtime setup.");
    // The one copyright literal (the `-V` report's own line), never a
    // second spelled year.
    println!("{COPYRIGHT_LINE}");
    println!("{:-<42}", "");
    // night-cybergym-10, the owner's ask: "the verbose output could
    // be more detailed — the commit id, time, wayland, ebpf, etc,
    // basically like cosmostrix" — the banner leads with the
    // run's identity facts, one line each: the build (the package's
    // version, the commit it was cut from, the build's own UTC
    // stamp — all compile-time truth the info lane already carried
    // for the version report), the target and the commit-signature
    // verdict (the sig ladder's honest degraded states print as
    // themselves — `unsigned` is a fact, not an apology), and the
    // run's own clock and pid (the clock lane's ISO stamp, the
    // pid the control map registered). Same tidy law as
    // night-cybergym-3: a fact a line, no paragraph walls.
    if verbose {
        println!(
            "zenictra: build v{} — commit {}, built {}",
            crate::info::build::VERSION,
            crate::info::build::build_hash(),
            crate::info::build::build_time()
        );
        println!(
            "zenictra: build target {} — commit signature {}",
            crate::info::build::build_label(),
            crate::info::build::vcs_commit_sig()
        );
        println!(
            "zenictra: time {} — pid {}",
            crate::info::clock::iso_utc_millis(),
            my_pid_u32
        );
        println!(
            "zenictra: {} bubbles from {}",
            config.bubbles.len(),
            Config::path()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|_| "the config path".to_string())
        );
    }
    // 4. The scene: the product renderer, opened BEFORE the gate
    //    flips (a player that cannot render never opens the gate).
    // The oQs-ZADC settings (night-masterzen-2): load and VERIFY — a
    // tampered or corrupt file REFUSES TO RUN here (the OPSEC
    // law's own refusal, named, with the fix), and the config plane
    // arms read-only while the player lives.
    let settings = match crate::settings::Settings::load(&config) {
        Ok(s) => s,
        Err(e) => {
            crate::output::error(e.to_string());
            return 1;
        }
    };
    // The oQs-ZADC profile's own law (night-masterzen-2): the
    // injector's spin tail starts from the settings' engine, and
    // retunes realtime on every sheet change (the player's persist
    // lane).
    crate::inject::set_spin_tail_ns(settings.engine.spin_us() * 1_000);
    // night-frontier-Z14, move 4: the ADAPTIVE profile calibrates
    // at boot — the seat's own raw wake jitter (24 absolute waits
    // of 2 ms, no spin, once) sets the tail: worst-plus-margin
    // clamped into the family's own span [50 µs, 600 µs]. The
    // guarantee travels to seats the fixed 200 µs never met, a
    // quiet seat pays less CPU, and the other two profiles keep
    // their fixed tails (their contract is a number). A
    // mid-session switch to adaptive rides this boot's number.
    let mut adc_calibration: Option<String> = None;
    if settings.engine == crate::settings::AdcEngine::Adaptive {
        let (worst, tail) = crate::inject::measure();
        crate::inject::adopt(tail);
        adc_calibration = Some(format!(
            "engine adaptive self-calibrated — the seat's worst raw wake \
             {worst} ns over {} samples, the tail adopted {} µs (the \
             family's own span {}..{} µs)",
            crate::inject::SAMPLES,
            tail / 1_000,
            crate::inject::FLOOR_NS / 1_000,
            crate::inject::CAP_NS / 1_000,
        ));
    }
    let mut scene = match Scene::connect(&config, &settings) {
        Ok(scene) => scene,
        Err(e) => {
            crate::output::error(format!("the Wayland scene cannot start: {e}"));
            return 1;
        }
    };
    // 4b. The pristine pad follows the panel (night-masterzen-3
    //     spaced a first run for the settings' STORED canvas —
    //     always the base 1920x1200 on a first run, whatever the
    //     panel; night-cybermaster-5, the owner's law: zenictra is
    //     adaptive and the canvas pills are retired): the pad a
    //     first run or config-setup-new plants is spaced for the
    //     output the compositor just configured — every bubble on
    //     screen — and the sealed file is written once with it,
    //     so the next boot reads the pad this boot shows. The
    //     file's stored canvas is the fallback for a compositor that
    //     has named no output yet; a bubble the owner moved is the
    //     owner's own truth and never re-scales (the lane's own
    //     law, `player::space_pristine_pad`).
    player::space_pristine_pad(&mut scene, &mut config, &settings);
    // The scene's own fact lines (the tidy lane, night-cybergym-3):
    // the old single-paragraph wall became four facts, one line
    // each — the canvas, the touch lane's law, the play-mode law,
    // the console's parking law. Same facts, readable at a glance.
    //
    // night-cybergym-12: the DEPTH facts answer only `-v` — bare
    // `on` says the scene, the bubbles, and the opening, nothing else
    // (the clean lane the owner asked for).
    if verbose {
        // The adaptive frame law's own fact (night-caffeine-3): the
        // display's refresh, named where the scene facts live — the
        // animation paces follow the display's own interval, never a
        // hardcoded 60. The compositor-silent sessions say so. The
        // multitouch slot count does NOT ride this line anymore: the
        // number the owner reads is the kernel's own armed band, and
        // the touchscreen lane below owns that truth (the scene line
        // used to hardcode the law's ceiling before the device even
        // existed — a number that could already be stale by the time
        // the touchscreen reported its real arm).
        let hz = scene.display_hz();
        if hz == 0 {
            println!(
                "zenictra: scene live — {}x{} canvas, adaptive frame pace (the compositor's \
                 mode is silent — the 60 Hz fallback)",
                scene.width(),
                scene.height()
            );
        } else {
            println!(
                "zenictra: scene live — {}x{} canvas, adaptive frame pace at {hz} Hz",
                scene.width(),
                scene.height()
            );
        }
        // The opening cinematic's own fact (night-cybergym-11): the
        // animation identity the world answers — the owner's verbose
        // law, one fact a line, the setting named where the scene facts
        // it belongs to.
        println!(
            "zenictra: opening cinematic — {}",
            settings.opening.as_str()
        );
        // The bubble animation's own fact (night-cybergym-13): the
        // one motion every pressed bubble and cell rides — named
        // beside the opening it shares the sheet with.
        println!("zenictra: bubble animation — {}", settings.motion.as_str());
        // The engine's own fact (night-frontier-Z14, move 4): the
        // adaptive profile's tail is the seat's own number — the
        // boot's calibration, named where the scene facts live.
        if let Some(fact) = &adc_calibration {
            println!("zenictra: {fact}");
        }
        println!(
            "zenictra: play mode is click-through except the rings and the oQs-control console"
        );
        println!("zenictra: the console parks wherever you drag it in edit mode");
        println!(
            "zenictra: the arrow pad fires on the arrow keys themselves — a..z stay free for \
             your binds (up to 50 bubbles: letters, digits, no-shift symbols, arrows)"
        );
        // The session's own facts (night-cybergym-10's verbose banner,
        // the wayland and ebpf lines the owner asked for): the socket,
        // the negotiated interface versions (the scene's own truth, cut
        // from the bound proxies), and the pinned tap's live entries.
        // One fact a line, beside the scene facts they belong to.
        let (compositor_v, shell_v) = scene.wayland_facts();
        println!(
            "zenictra: wayland — socket '{}', compositor v{}, layer-shell v{}",
            wayland_socket(),
            compositor_v,
            shell_v
        );
        println!("zenictra: ebpf tap — {}", ebpf_pin_facts());
        // The sealed-config fact (night-cybergym-12): the settings
        // load verified the file's hash before this line could print
        // — the honest statement of the OPSEC lane's own verdict.
        println!(
            "zenictra: settings — the sealed config verified at {}",
            Config::path()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|_| "the config path".to_string())
        );
    } else {
        println!(
            "zenictra: scene live — {}x{} canvas, {} bubbles, opening {}",
            scene.width(),
            scene.height(),
            config.bubbles.len(),
            settings.opening.as_str()
        );
    }

    // 5. The virtual pointer: the injection lane, opened BEFORE the
    //    gate flips too (fail-before-start: a player that cannot
    //    click never opens the gate). The axes span the scene's
    //    canvas, so every on-screen bubble is reachable.
    let injector = match Injector::create(
        scene.width().saturating_sub(1),
        scene.height().saturating_sub(1),
    ) {
        Ok(injector) => injector,
        Err(e) => {
            crate::output::error(e.to_string());
            return 1;
        }
    };

    // 5b. The virtual touchscreen: oQs-ZADC's touch lane (one
    //     multitouch slot per bubble), opened BEFORE the gate flips
    //     for the same fail-before-start law — a player that cannot
    //     touch never opens the gate. night-cybergym-5, the realtime
    //     slot law: the device arms the LAW's ceiling
    //     ([`crate::keys::DOMAIN_SIZE`] = 50), not the boot-time
    //     bubble count — a bubble added by the oQs-control mid-session
    //     (the 7th, the 8th) lands on its own slot the very keydown,
    //     no off/on reload. The old lane sized the device to the
    //     bubble count at `on` time, so every live add pushed its
    //     slot past the device's declared band ("slot 7 is outside
    //     0..=5") — the multitouch limit the owner measured on the
    //     browser test page was this sizing bug, not a kernel, KDE,
    //     or hardware limit. The axes span the same canvas, and the
    //     grant is the pointer's own (one `/dev/uinput` node, one
    //     group, two devices).
    let touch = match MultiTouch::create(
        scene.width().saturating_sub(1),
        scene.height().saturating_sub(1),
        crate::keys::DOMAIN_SIZE,
    ) {
        Ok(touch) => touch,
        Err(e) => {
            crate::output::error(e.to_string());
            return 1;
        }
    };
    // The touch lane's own depth fact (night-cybergym-12): the
    // declared slot band is the law the whole multitouch ceiling
    // hangs on — the armed slots, the axes the canvas spans — the
    // number the owner's five-finger question is answered by.
    if verbose {
        let (max_x, max_y) = touch.axes();
        // The kernel-acceptance fact (night-caffeine-3, the adaptive
        // multitouch law): the armed band is the kernel's own word —
        // the domain's ceiling when accepted as declared, the shrunk
        // band when a kernel refused — the number the owner reads is
        // never a hardcoded law, always the kernel's.
        let armed = touch.slots();
        let band_note = if armed == crate::keys::DOMAIN_SIZE {
            "the kernel accepted the domain's ceiling"
        } else {
            "the kernel's own band — the wire follows the kernel's word"
        };
        println!(
            "zenictra: virtual touchscreen — {armed} slots declared ({band_note}), axes \
             0..={max_x}, 0..={max_y}"
        );
        // The kernel's multitouch ceiling, named (night-caffeine-3,
        // the owner's ask: the verbose lane must SHOW what the
        // kernel supports): protocol B carries every slot the
        // device declares — the kernel's uinput core sets no slot
        // ceiling of its own, so the armed band IS the support this
        // kernel gives — and the arm FOLLOWS the kernel's word: a
        // future kernel that accepts a wider band needs no zenictra
        // change, the domain's ceiling rides as declared wherever
        // the kernel takes it.
        println!(
            "zenictra: kernel multitouch support — protocol B carries the declared band \
             ({} slots armed on this kernel; no hardcoded cap below it — a wider band \
             lands by the same declaration)",
            armed
        );
    }

    // 6. The ring opens BEFORE the gate flips as well.
    let mut events = match open_events_ring() {
        Ok(ring) => ring,
        Err(e) => {
            crate::output::error(e);
            return 1;
        }
    };

    // The dropped-events ledger opens BEFORE the gate (night-oQs-1):
    // a failure here used to return with the gate already open and
    // the pid slot filled — the one exit path that skipped the
    // cleanup lane below, leaving the tap forwarding keys to a
    // player that had gone. Opened first, its refusal leaves the
    // gate exactly as it was: closed.
    let mut dropped = match open_dropped_ledger() {
        Ok(ledger) => ledger,
        Err(e) => {
            crate::output::error(e);
            return 1;
        }
    };

    // 7. Open the gate and register this process. The writes are
    //    ordered: the pid first, then the gate — a window where the
    //    gate is open but the pid slot is empty would leave `off`
    //    without a bell. From this point on, EVERY exit path cleans
    //    the gate.
    if let Err(e) = control.set(control::PLAYER_PID, &my_pid_u32, 0) {
        crate::output::error(format!(
            "registering the player pid failed: {e} — the gate stays closed"
        ));
        return 1;
    }
    let one: u32 = 1;
    if let Err(e) = control.set(control::ENABLED, &one, 0) {
        crate::output::error(format!("opening the gate failed: {e}"));
        // The pid write is ours — undo it.
        let zero: u32 = 0;
        let _ = control.set(control::PLAYER_PID, &zero, 0);
        return 1;
    }

    // The broken-pipe-safe writer (night-oQs-1): this line lands with
    // the gate already open, and a raw println! on a dead reader
    // would panic past the cleanup lane below.
    crate::output::print_stdout_line(
        "gate: on — hold a key, its bubble holds the touch (independent fingers); \
         Ctrl+C or `off` stops the player",
    );
    // The OPSEC arming (night-masterzen-2): while the player lives,
    // the config plane (the ONE zenictra.toml — bubbles and settings
    // together) rides 0444 — hand
    // edits want zenictra off. The player's own saves re-arm after
    // each atomic write (the store's save lane).
    crate::settings::arm_readonly();

    let reason = player::run(
        &mut control,
        &mut events,
        &mut dropped,
        &mut scene,
        &injector,
        &touch,
        &mut config,
        my_pid_u32,
        verbose,
    );

    // The disarm: the config plane is the owner's again (0600) —
    // hand edits are legal with zenictra off, the law's own lane.
    crate::settings::disarm_readonly();

    // 8. The cleanup lane: the gate closes and the pid slot clears on
    //    EVERY exit path — signal, `off` from another terminal, a
    //    player failure, or the display server going away. Idempotent
    //    writes: another verb may have written the same zeros already.
    let zero: u32 = 0;
    if let Err(e) = control.set(control::ENABLED, &zero, 0) {
        crate::output::warning(format!(
            "closing the gate on exit failed: {e} — run `zenictra off` by hand"
        ));
    }
    if let Ok(pid) = control.get(&control::PLAYER_PID, 0)
        && pid == my_pid_u32
        && control.set(control::PLAYER_PID, &zero, 0).is_err()
    {
        crate::output::warning(
            "clearing the player pid slot failed — the next `on` handles the stale slot",
        );
    }

    // night-cybercryo-1: the player's writer owns the letter line —
    // its close lands the newline, the stop line starts at column 0.
    crate::commands::player::close_letter_line();
    crate::output::print_stdout_line(&format!("zenictra: player stopped ({reason}) — gate off"));
    0
}
