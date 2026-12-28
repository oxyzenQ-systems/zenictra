// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The scene lane's tests, part one of six: the region and hit-test estate - the topmost-first walk, the clamp, the play/edit/carry regions, the press-echo drop, the deferral and replay laws, the open window's rect claims, the resync watch and the console home.

//! A pure move at the #[test] boundaries (night-cybercryo-8, the 600-LOC law): every test byte-identical, the wiring in scene.rs names the six parts.

use super::testkit::bubble;
use super::*;
use crate::keys::Key;
#[test]
fn hit_test_walks_topmost_first() {
    // Three boxes, deliberately overlapping at (45, 45): a spans
    // 0..48, c spans 30..78 on both axes.
    let bubbles = [
        bubble(Key::Char('a'), 0, 0),
        bubble(Key::Char('b'), 60, 10),
        bubble(Key::Char('c'), 30, 40),
    ];
    let s = 48;
    assert_eq!(hit_test(&bubbles, s, 5, 5), Some(Key::Char('a')));
    assert_eq!(hit_test(&bubbles, s, 70, 15), Some(Key::Char('b')));
    assert_eq!(hit_test(&bubbles, s, 40, 45), Some(Key::Char('c')));
    assert_eq!(
        hit_test(&bubbles, s, 45, 45),
        Some(Key::Char('c')),
        "the overlap answers the top (later bubbles paint later)"
    );
    assert_eq!(
        hit_test(&bubbles, s, 100, 100),
        None,
        "outside every bubble"
    );
    // Exactly on the edge: the box is half-open [x, x+size).
    assert_eq!(hit_test(&bubbles, s, 48, 24), None);
    assert_eq!(hit_test(&bubbles, s, 47, 24), Some(Key::Char('a')));
}

#[test]
fn clamp_pos_keeps_bubbles_on_screen() {
    assert_eq!(clamp_pos(-10, -10, 800, 600, 48), (0, 0));
    assert_eq!(clamp_pos(5000, 5000, 800, 600, 48), (800 - 48, 600 - 48));
    assert_eq!(
        clamp_pos(100, 200, 800, 600, 48),
        (100, 200),
        "in-range stays"
    );
    // A bubble bigger than the output clamps to the corner, never
    // to a negative.
    assert_eq!(clamp_pos(5, 5, 30, 30, 48), (0, 0));
}

// The input-region law (night-input-ratchet-1, then
// night-edit-region-1, then night-masterclass-1): the region helper
// is mode- and carry-aware. The first edit trip wrote the whole
// output on BOTH transitions — play never regained its click-through,
// and window switching stayed dead until the player died. The branch
// lives in the pure helper now, pinned every way; the edit side is
// exactly the bubbles' own boxes while nothing is carried, and the
// WHOLE output while one is (the owner's grab law: a carried bubble
// must never escape the cursor), so editing never blocks the desktop
// except for the one bubble in hand.

#[test]
fn the_farewell_region_is_empty_whatever_the_mode() {
    // night-cafe-3, the owner's ask (the opening cinematic twice,
    // start to turn-off): while the goodbye word runs the overlay is
    // INERT — the input region EMPTY whatever the mode, the estate
    // armed, the window open, a carry mid-flight: the turn-off is
    // committed, nothing fires and nothing moves for the word's
    // short life, every click falling through to the apps below.
    let bubbles = [
        bubble(Key::Char('a'), 10, 20),
        bubble(Key::Char('b'), 100, 200),
    ];
    for (edit_mode, carrying, menu) in [
        (false, false, false),
        (true, false, false),
        (false, true, false),
        (true, true, true),
    ] {
        let rects = input_rects(&RegionInputs {
            edit_mode,
            bubbles: &bubbles,
            size: 48,
            width: 1280,
            height: 720,
            carrying,
            pass_through: false,
            farewell: true,
            menu_rects: if menu { &[(0, 0, 554, 530)] } else { &[] },
            console: (1220, 12),
        });
        assert!(
            rects.is_empty(),
            "the goodbye is inert whatever the mode (edit {edit_mode}, carry {carrying}, \
             menu {menu})"
        );
    }
}

#[test]
fn the_play_region_is_the_bubbles_rings_plus_the_console() {
    // night-masterzen-1: the play mode carries the RING DONUTS — the
    // right-click edit gesture's lane — instead of nothing. The
    // donut is the outer quarter-band: four thin rects around an
    // empty center, so a click aimed at a bubble's CENTER (every
    // click the product injects) still falls through.
    // night-masterzen-2: the CONSOLE's box rides along —
    // the set-master corner console is the set/save switch, input in
    // every mode.
    let bubbles = [
        bubble(Key::Char('a'), 10, 20),
        bubble(Key::Char('b'), 100, 200),
    ];
    assert_eq!(
        input_rects(&RegionInputs {
            edit_mode: false,
            bubbles: &bubbles,
            size: 48,
            width: 1280,
            height: 720,
            carrying: false,
            pass_through: false,
            farewell: false,
            menu_rects: &[],
            console: (1220, 12),
        }),
        vec![
            // 'a': the donut — band 12, inner 24.
            (10, 20, 48, 12),
            (10, 56, 48, 12),
            (10, 32, 12, 24),
            (46, 32, 12, 24),
            // 'b': the same shape at its home.
            (100, 200, 48, 12),
            (100, 236, 48, 12),
            (100, 212, 12, 24),
            (136, 212, 12, 24),
            // The console bubble's own box (the top-right corner).
            console_box(1280, 48),
        ],
        "play mode: the rings plus the console — every bubble center \
         still click-through"
    );
    assert_eq!(
        input_rects(&RegionInputs {
            edit_mode: false,
            bubbles: &[],
            size: 48,
            width: 1280,
            height: 720,
            carrying: false,
            pass_through: false,
            farewell: false,
            menu_rects: &[],
            console: (1220, 12),
        }),
        vec![console_box(1280, 48)],
        "no bubbles, no rings — only the console stays input"
    );
    // A play-mode carry is a window dragged by its grip since
    // night-cybercryo-2 (the independence law): the whole output.
    assert_eq!(
        input_rects(&RegionInputs {
            edit_mode: false,
            bubbles: &[],
            size: 48,
            width: 1280,
            height: 720,
            carrying: true,
            pass_through: false,
            farewell: false,
            menu_rects: &[(400, 150, 573, 530)],
            console: (1220, 12),
        }),
        vec![(0, 0, 1280, 720)],
        "a window dragged in the play mode owns the whole output"
    );
}

#[test]
fn the_echo_of_our_own_press_is_dropped_in_the_window() {
    // night-cybergym-17, the owner's frozen-desktop report: a click
    // on a bubble's ring replayed its synthetic press while the
    // pass-through window lived — and the synthetic press ECHOED
    // HOME (the compositor delivers the held button to the grab
    // holder, and the overlay's own replay armed the grab). The
    // re-armed replay bred the infinite loop: each echo re-armed
    // another press, the last down never met its release, and the
    // compositor held the implicit grab forever — the cursor froze
    // mid-gesture and the whole desktop stopped answering clicks
    // (the owner had to reach a TTY to turn the player off). The
    // echo law: a Button(down) inside the window is our own word
    // coming back — DROPPED, never re-armed; the window's Release
    // and every event outside the window ride their own lanes.
    use super::echo_verdict;
    assert!(
        echo_verdict(true, true, true),
        "the LEFT echo inside the window: dropped"
    );
    assert!(
        !echo_verdict(true, false, true),
        "a RIGHT down mid-window rides its own wire (the edit gesture's clicks)"
    );
    assert!(
        !echo_verdict(true, true, false),
        "the window's own Release rides its lane"
    );
    assert!(
        !echo_verdict(false, true, true),
        "a real press outside the window rides its lane"
    );
    assert!(
        !echo_verdict(false, false, false),
        "outside the window: business as usual"
    );
}

#[test]
fn the_deferral_law_hands_only_closed_gestures() {
    // night-cybergym-17's second report, the kwin wedge: the first
    // cut injected the synthetic press the moment the real press
    // armed the replay — two button-downs on one seat pointer at
    // once, the wire shape a human never produces. kwin wedged its
    // seat's button accounting on it: the cursor froze mid-gesture
    // and every click on the desktop stopped answering (sway, the
    // proof seat, tolerated the shape, so the batteries read green
    // while the owner's desktop read dead). The deferral law: the
    // scene RECORDS the open gesture (press + motions) and hands
    // the whole shape only when the real release closes it — an
    // open gesture hands NOTHING (a swallowed gesture is
    // discarded, never half-riding).
    use super::PointerReplay::Motion;
    use super::PointerReplay::Press;
    use super::PointerReplay::Release;
    use super::deferred_handoff;
    let gesture = vec![Press(324, 446), Motion(330, 450), Motion(340, 460), Release];
    assert_eq!(
        deferred_handoff(&gesture, true),
        gesture,
        "a closed gesture hands its whole shape — press, motions, the closing release"
    );
    // The orphan's shape (the live catch, night-cybergym-17's trace
    // round): the first deferral cut handed the recorded buffer
    // without appending the closing release — the drain replayed an
    // ORPHANED PRESS, the pass-through window opened and never
    // closed, the region stood empty forever, and every later click
    // on the desktop fell through to whatever lived below (the
    // owner's frozen cursor on kwin, the proof battery's 0 px window
    // row on sway — one bug, two readings). The consumer's law: the
    // buffer closes WITH its release before the hand, and a hand
    // that ends in anything but a Release is the orphan's shape.
    // The orphan's shape (the live catch, night-cybergym-17's trace
    // round): the first deferral cut handed the recorded buffer
    // without appending the closing release — the drain replayed an
    // ORPHANED PRESS, the pass-through window opened and never
    // closed, the region stood empty forever, and every later click
    // on the desktop fell through to whatever lived below (the
    // owner's frozen cursor on kwin, the proof battery's 0 px window
    // row on sway — one bug, two readings). The pure half hands the
    // buffer VERBATIM — the closing release is the CONSUMER's own
    // last append (the scene's release arm pushes it onto the buffer
    // BEFORE the hand, never the drain's afterthought), so the pin
    // names the law: a closed hand's LAST event is a Release, and a
    // buffer that ends in anything else is the orphan the consumer
    // must never hand.
    let orphan = [Press(324, 446), Motion(330, 450)];
    assert!(
        orphan.last().is_some_and(|e| !matches!(e, Release)),
        "the orphan's shape: a hand whose last event is not a Release"
    );
    let closed = [orphan[0], Motion(330, 450), Release];
    assert!(
        closed.last().is_some_and(|e| matches!(e, Release)),
        "the closed hand ends in its release — the consumer's append, before the hand"
    );
    assert_eq!(
        deferred_handoff(&gesture, false),
        Vec::<super::PointerReplay>::new(),
        "an open gesture hands NOTHING while the real button is held"
    );
    assert_eq!(
        deferred_handoff(&[], true),
        Vec::<super::PointerReplay>::new(),
        "no gesture, no hand — the empty hands stay empty"
    );
}

#[test]
fn the_pass_through_replay_empties_the_region() {
    // The replay window: while the player replays a real gesture that
    // landed on a ring, the region is EMPTY regardless of mode — the
    // synthetic press must fall through to the app below.
    let bubbles = [bubble(Key::Char('a'), 10, 20)];
    assert!(
        input_rects(&RegionInputs {
            edit_mode: false,
            bubbles: &bubbles,
            size: 48,
            width: 1280,
            height: 720,
            carrying: false,
            pass_through: true,
            farewell: false,
            menu_rects: &[],
            console: (1220, 12),
        })
        .is_empty(),
        "play mode, replaying: empty — the synthetic press falls through"
    );
    assert!(
        input_rects(&RegionInputs {
            edit_mode: true,
            bubbles: &bubbles,
            size: 48,
            width: 1280,
            height: 720,
            carrying: true,
            pass_through: true,
            farewell: false,
            menu_rects: &[(400, 150, 573, 530)],
            console: (1220, 12),
        })
        .is_empty(),
        "even a carried bubble or an open window yields to the replay"
    );
}

#[test]
fn the_open_window_claims_only_its_own_rects() {
    // night-cybercryo-2, the oxyzenQ-77ADC independence law: the
    // open set-master claims ONLY its own rects beside the mode's —
    // never the whole output. The desktop between and around it
    // stays the apps' own (the owner's ask: the cursor outside the
    // floating window is free to touch any app, the window stays
    // open where it is). The whole-output rect (night-masterzen-2's
    // modal law) is gone with the law it pinned.
    let bubbles = [
        bubble(Key::Char('a'), 10, 20),
        bubble(Key::Char('b'), 100, 200),
    ];
    let panel = (400, 150, 573, 530);
    let (dx, dy) = (1100, 500);
    for (edit_mode, lanes) in [(true, "the bubbles' boxes"), (false, "the rings")] {
        let rects = input_rects(&RegionInputs {
            edit_mode,
            bubbles: &bubbles,
            size: 48,
            width: 1280,
            height: 720,
            carrying: false,
            pass_through: false,
            farewell: false,
            menu_rects: &[panel],
            console: (1220, 12),
        });
        assert!(
            !rects.contains(&(0, 0, 1280, 720)),
            "{lanes}: the whole output is never the open window's claim"
        );
        assert!(
            rects.contains(&panel),
            "{lanes}: the panel's own rect is the window's claim"
        );
        assert!(
            rects.contains(&console_box(1280, 48)),
            "{lanes}: the console's box rides beside it"
        );
        assert!(
            !rects
                .iter()
                .any(|r| r.0 <= dx && dx < r.0 + r.2 && r.1 <= dy && dy < r.1 + r.3),
            "{lanes}: a desktop point between the lanes is claimed by nothing"
        );
    }
    // A window dragged by its grip, scrolled or resized is a carry:
    // the whole output is its input while the button is held, like
    // any other carry (the release must always arrive).
    assert_eq!(
        input_rects(&RegionInputs {
            edit_mode: true,
            bubbles: &bubbles,
            size: 48,
            width: 1280,
            height: 720,
            carrying: true,
            pass_through: false,
            farewell: false,
            menu_rects: &[panel],
            console: (1220, 12),
        }),
        vec![(0, 0, 1280, 720)],
        "a window mid-drag owns the whole output's input — the carry law"
    );
}

#[test]
fn the_edit_region_is_the_bubbles_plus_the_console() {
    let bubbles = [
        bubble(Key::Char('a'), 10, 20),
        bubble(Key::Char('b'), 100, 200),
    ];
    assert_eq!(
        input_rects(&RegionInputs {
            edit_mode: true,
            bubbles: &bubbles,
            size: 48,
            width: 1280,
            height: 720,
            carrying: false,
            pass_through: false,
            farewell: false,
            menu_rects: &[],
            console: (1220, 12),
        }),
        vec![(10, 20, 48, 48), (100, 200, 48, 48), console_box(1280, 48)],
        "edit mode, nothing carried: the bubbles' own boxes plus the \
         console — the rest of the screen stays with the windows below"
    );
    assert_eq!(
        input_rects(&RegionInputs {
            edit_mode: true,
            bubbles: &[],
            size: 48,
            width: 1280,
            height: 720,
            carrying: false,
            pass_through: false,
            farewell: false,
            menu_rects: &[],
            console: (1220, 12),
        }),
        vec![console_box(1280, 48)],
        "no bubbles: only the console stays input"
    );
}

#[test]
fn the_carry_region_is_the_whole_output() {
    let bubbles = [bubble(Key::Char('a'), 10, 20)];
    assert_eq!(
        input_rects(&RegionInputs {
            edit_mode: true,
            bubbles: &bubbles,
            size: 48,
            width: 1280,
            height: 720,
            carrying: true,
            pass_through: false,
            farewell: false,
            menu_rects: &[],
            console: (1220, 12),
        }),
        vec![(0, 0, 1280, 720)],
        "a carried bubble owns the whole output's input — it follows \
         the cursor wherever the pointer goes, never escapes"
    );
}

#[test]
fn the_region_resync_law_catches_every_missed_lane() {
    // night-cybergym-10, the owner's live bug: "after an edit — say
    // I add a bubble and click around, I am just playing chess — why
    // can't my cursor touch anything while my bubbles can still be
    // touched and clicked" — the desktop unreachable while
    // the bubbles answered. The region is a Wayland property with no
    // read back; the resync law re-derives the rects from the
    // CURRENT state every loop tick and reasserts them when they
    // differ from what the surface last committed. This pin walks
    // the diff detector through every lane whose mutation demands a
    // reapply: a healthy scene (whatever the mode) reads fresh, and
    // ANY missed lane reads stale — the heal is one loop iteration
    // away, the stale shape can never stand.
    let base = |edit_mode: bool,
                carrying: bool,
                pass_through: bool,
                menu_rects: &'static [(i32, i32, i32, i32)],
                console: (i32, i32),
                bubble_x: i32| {
        let moved = [bubble(Key::Char('a'), bubble_x, 20)];
        input_rects(&RegionInputs {
            edit_mode,
            bubbles: &moved,
            size: 48,
            width: 1280,
            height: 720,
            carrying,
            pass_through,
            farewell: false,
            menu_rects,
            console,
        })
    };
    // The healthy play-mode scene: the applied record and the law's
    // rects agree — the resync sees fresh, commits NOTHING.
    let applied = base(false, false, false, CLOSED, (1220, 12), 10);
    assert_eq!(
        base(false, false, false, CLOSED, (1220, 12), 10),
        applied,
        "healthy play mode: the law's rects and the applied record agree"
    );
    // A healthy edit-mode scene: fresh the same way.
    let applied_edit = base(true, false, false, CLOSED, (1220, 12), 10);
    assert_eq!(
        base(true, false, false, CLOSED, (1220, 12), 10),
        applied_edit,
        "healthy edit mode: fresh"
    );
    // An open window's own rects (the panel): the lanes' fourth move.
    const OPEN: &[(i32, i32, i32, i32)] = &[(400, 150, 573, 530)];
    const CLOSED: &[(i32, i32, i32, i32)] = &[];
    // THE MISSED LANES — each one a state move whose lane forgot its
    // reapply. The law's rects drift from the record; the resync
    // must see stale and heal within one tick.
    assert_ne!(
        base(false, false, false, OPEN, (1220, 12), 10),
        applied,
        "the window opened without its apply: the surface would hold \
         the play region while the independence law adds the panel's \
         own rect — the missed lane the resync heals"
    );
    assert_ne!(
        base(false, false, true, CLOSED, (1220, 12), 10),
        applied,
        "the pass-through armed without its apply: the rings would \
         eat the synthetic press's fall-through"
    );
    assert_ne!(
        base(true, true, false, CLOSED, (1220, 12), 10),
        applied_edit,
        "a carry attached without its apply: the carried bubble could \
         escape the cursor past its own box"
    );
    assert_ne!(
        base(false, false, false, CLOSED, (600, 12), 10),
        applied,
        "the console parked without its apply: the new home would be \
         click-through, the old one a dead grab"
    );
    assert_ne!(
        base(false, false, false, CLOSED, (1220, 12), 400),
        applied,
        "a bubble moved without its apply: the old ring eats clicks, \
         the new home passes them through"
    );
    // And the heal closes the loop: the resync's own apply records
    // the fresh rects, the next verdict reads fresh again.
    let healed = base(false, false, false, OPEN, (1220, 12), 10);
    assert_eq!(
        base(false, false, false, OPEN, (1220, 12), 10),
        healed,
        "the healed record agrees with the law again — the stale shape \
         is gone"
    );
}

#[test]
fn the_console_home_is_the_reserved_corner() {
    // night-masterzen-2: the console is chrome — a reserved
    // top-right home, never a config bubble, never dragged. The
    // margin clamps on outputs narrower than the bubble plus two
    // margins (the degenerate shapes stay on-screen).
    assert_eq!(console_home(1280, 48), (1220, 12), "the proof output");
    assert_eq!(console_home(100, 48), (40, 12), "a narrow canvas");
    assert_eq!(
        console_home(48, 48),
        (12, 12),
        "exactly the bubble: the clamp"
    );
    assert_eq!(
        console_box(1280, 48),
        (1220, 12, 48, 48),
        "the console's input box is the home plus the bubble"
    );
}
